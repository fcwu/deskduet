//! The action journal: every agent action that changes the desktop, with
//! an id, written down before it runs.
//!
//! A client may give an action an idempotency key. Sending the same key
//! with the same arguments again returns the first result instead of
//! acting twice; the same key with other arguments is refused. An action
//! that was running when vncd stopped is `uncertain` when it starts
//! again: it may or may not have happened, so it is never run again for
//! its key. The agent looks at the screen and resolves it.

use std::collections::VecDeque;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing::warn;

/// Records kept, in memory and in the file.
pub const KEEP: usize = 500;
/// Results bigger than this, as JSON, are not kept for replays.
pub const MAX_RESULT: usize = 16 * 1024;
pub const MAX_KEY: usize = 200;
pub const FILE: &str = "journal.jsonl";
pub const PREFIX: &str = "act_";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// Written down, then sent to the desktop.
    Dispatched,
    Confirmed,
    Failed,
    /// It was cut off while it ran, by a vncd restart, a timeout or a
    /// take over: it may or may not have happened.
    Uncertain,
    /// An uncertain action the agent resolved after looking.
    Reconciled,
}

impl State {
    pub fn parse(s: &str) -> Option<Self> {
        serde_json::from_value(Value::String(s.to_ascii_lowercase())).ok()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub action_id: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub idempotency_key: Option<String>,
    /// The MCP tool, or `input` for `POST /api/input`.
    pub tool: String,
    /// The agent token's label; `None` for the web password or no password.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub agent: Option<String>,
    /// MD5 of the arguments as canonical JSON.
    pub args_md5: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub observation_id: Option<String>,
    pub state: State,
    pub dispatched_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub completed_ms: Option<u64>,
    /// The result in a few words.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub summary: Option<String>,
    /// For a reconciled action: whether it had happened.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub happened: Option<bool>,
    /// The whole result, returned again for the same key.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub result: Option<Value>,
}

/// What to do with an action.
#[derive(Debug, PartialEq)]
pub enum Begin {
    /// Run it; finish it with this id.
    Run(String),
    /// It ran before for the same key: answer with its result.
    Replay(Box<Record>),
    /// Do not run it.
    Refuse(String),
}

/// MD5 of `v` as JSON with object keys sorted.
pub fn fingerprint(tool: &str, v: &Value) -> String {
    fn canonical(v: &Value) -> Value {
        match v {
            Value::Object(o) => {
                let mut keys: Vec<_> = o.keys().collect();
                keys.sort();
                let mut m = serde_json::Map::new();
                for k in keys {
                    m.insert(k.clone(), canonical(&o[k]));
                }
                Value::Object(m)
            }
            Value::Array(a) => Value::Array(a.iter().map(canonical).collect()),
            v => v.clone(),
        }
    }
    use md5::Digest;
    let mut h = md5::Md5::new();
    h.update(tool.as_bytes());
    h.update([0]);
    h.update(canonical(v).to_string().as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Default)]
struct Inner {
    next: u64,
    records: VecDeque<Record>,
}

impl Inner {
    fn find(&mut self, id: &str) -> Option<&mut Record> {
        self.records.iter_mut().find(|r| r.action_id == id)
    }
}

pub struct Journal {
    inner: Mutex<Inner>,
    /// Where records go; `None` keeps them in memory only.
    path: Option<PathBuf>,
}

/// Open a file only root can read: results may hold command output.
/// `truncate` empties it, else writes go to its end.
fn private_file(path: &Path, truncate: bool) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut o = std::fs::OpenOptions::new();
    o.create(true).mode(0o600);
    if truncate {
        o.write(true).truncate(true);
    } else {
        o.append(true);
    }
    o.open(path)
}

fn id_number(id: &str) -> u64 {
    id.strip_prefix(PREFIX)
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

impl Journal {
    #[cfg(test)]
    pub fn memory() -> Self {
        Self {
            inner: Mutex::default(),
            path: None,
        }
    }

    /// The journal in `dir`. Actions that were running when vncd stopped
    /// become `uncertain`. Kept in memory only when the file cannot be
    /// written.
    pub fn open(dir: &Path) -> Self {
        let path = dir.join(FILE);
        let mut inner = Inner::default();
        if let Ok(text) = std::fs::read_to_string(&path) {
            // Every change of a record is a line; the last one wins.
            for line in text.lines() {
                let Ok(rec) = serde_json::from_str::<Record>(line) else {
                    continue;
                };
                inner.next = inner.next.max(id_number(&rec.action_id));
                match inner.find(&rec.action_id) {
                    Some(old) => *old = rec,
                    None => inner.records.push_back(rec),
                }
            }
        }
        for r in inner.records.iter_mut() {
            if r.state == State::Dispatched {
                r.state = State::Uncertain;
            }
        }
        while inner.records.len() > KEEP {
            inner.records.pop_front();
        }
        let ok = std::fs::create_dir_all(dir).and_then(|()| {
            let mut tmp = path.clone();
            tmp.set_extension("tmp");
            let mut f = private_file(&tmp, true)?;
            for r in &inner.records {
                writeln!(f, "{}", serde_json::to_string(r).unwrap_or_default())?;
            }
            f.sync_all()?;
            std::fs::rename(&tmp, &path)
        });
        if let Err(e) = &ok {
            warn!(
                "action journal {}: {e}; kept in memory only",
                path.display()
            );
        }
        Self {
            inner: Mutex::new(inner),
            path: ok.ok().map(|()| path),
        }
    }

    /// Append a record's new state to the file. `sync` waits until it is
    /// on disk, for records written before an action runs.
    fn write(&self, rec: &Record, sync: bool) {
        let Some(path) = &self.path else { return };
        let line = match serde_json::to_string(rec) {
            Ok(l) => l,
            Err(_) => return,
        };
        let done = private_file(path, false).and_then(|mut f| {
            writeln!(f, "{line}")?;
            if sync { f.sync_data() } else { Ok(()) }
        });
        if let Err(e) = done {
            warn!("action journal {}: {e}", path.display());
        }
    }

    /// Write an action down before it runs, or say why it must not run.
    pub fn begin(
        &self,
        tool: &str,
        args: &Value,
        key: Option<&str>,
        observation_id: Option<&str>,
        agent: Option<&str>,
        now_ms: u64,
    ) -> Begin {
        if let Some(k) = key
            && (k.is_empty() || k.len() > MAX_KEY)
        {
            return Begin::Refuse(format!("idempotency_key must have 1 to {MAX_KEY} bytes"));
        }
        let md5 = fingerprint(tool, args);
        let mut inner = self.inner.lock().unwrap();
        if let Some(k) = key
            && let Some(old) = inner
                .records
                .iter()
                .rev()
                .find(|r| r.idempotency_key.as_deref() == Some(k))
        {
            if old.args_md5 != md5 {
                return Begin::Refuse(format!(
                    "idempotency_key {k:?} was used by {} with other arguments",
                    old.action_id
                ));
            }
            match old.state {
                State::Confirmed => return Begin::Replay(Box::new(old.clone())),
                // It did not change the desktop as far as vncd knows: the
                // key may be used again.
                State::Failed => {}
                State::Dispatched => {
                    return Begin::Refuse(format!(
                        "{} with idempotency_key {k:?} is still running",
                        old.action_id
                    ));
                }
                State::Uncertain => {
                    return Begin::Refuse(format!(
                        "{} with idempotency_key {k:?} is uncertain: it was cut off while it ran. Take a screenshot to see whether it happened and resolve it with resolve_action; it is not run again",
                        old.action_id
                    ));
                }
                State::Reconciled => {
                    return Begin::Refuse(format!(
                        "{} with idempotency_key {k:?} was resolved as {}; use a new key to act again",
                        old.action_id,
                        if old.happened == Some(true) {
                            "done"
                        } else {
                            "not done"
                        }
                    ));
                }
            }
        }
        inner.next += 1;
        let rec = Record {
            action_id: format!("{PREFIX}{}", inner.next),
            idempotency_key: key.map(String::from),
            tool: tool.to_string(),
            agent: agent.map(String::from),
            args_md5: md5,
            observation_id: observation_id.map(String::from),
            state: State::Dispatched,
            dispatched_ms: now_ms,
            completed_ms: None,
            summary: None,
            happened: None,
            result: None,
        };
        let id = rec.action_id.clone();
        self.write(&rec, true);
        inner.records.push_back(rec);
        while inner.records.len() > KEEP {
            inner.records.pop_front();
        }
        Begin::Run(id)
    }

    /// The action ended as `state`: `Confirmed` when the desktop did it,
    /// `Failed` when it did nothing, `Uncertain` when it was cut off part
    /// way. The result is kept for replays when the action had a key and
    /// it is small.
    pub fn finish(&self, id: &str, state: State, summary: &str, result: &Value, now_ms: u64) {
        let mut inner = self.inner.lock().unwrap();
        let Some(rec) = inner.find(id) else { return };
        rec.state = state;
        rec.completed_ms = Some(now_ms);
        rec.summary = Some(summary.chars().take(200).collect());
        if rec.idempotency_key.is_some() && result.to_string().len() <= MAX_RESULT {
            rec.result = Some(result.clone());
        }
        let rec = rec.clone();
        drop(inner);
        self.write(&rec, false);
    }

    /// The newest records first, without their results.
    pub fn list(&self, state: Option<State>, limit: usize) -> Vec<Record> {
        let inner = self.inner.lock().unwrap();
        inner
            .records
            .iter()
            .rev()
            .filter(|r| state.is_none_or(|s| r.state == s))
            .take(limit)
            .map(|r| Record {
                result: None,
                ..r.clone()
            })
            .collect()
    }

    /// Settle an uncertain action after looking at the desktop.
    pub fn resolve(&self, id: &str, happened: bool, now_ms: u64) -> Result<Record, String> {
        let mut inner = self.inner.lock().unwrap();
        let Some(rec) = inner.find(id) else {
            return Err(format!("no action {id}"));
        };
        if rec.state != State::Uncertain {
            return Err(format!(
                "{id} is {}, not uncertain",
                serde_json::to_value(rec.state)
                    .unwrap_or_default()
                    .as_str()
                    .unwrap_or("")
            ));
        }
        rec.state = State::Reconciled;
        rec.happened = Some(happened);
        rec.completed_ms = Some(now_ms);
        let rec = rec.clone();
        drop(inner);
        self.write(&rec, false);
        Ok(Record {
            result: None,
            ..rec
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(j: &Journal, args: Value, key: Option<&str>) -> Begin {
        j.begin("click", &args, key, Some("obs_1"), None, 10)
    }

    #[test]
    fn fingerprint_ignores_key_order() {
        assert_eq!(
            fingerprint("t", &json!({"a": 1, "b": {"x": 1, "y": 2}})),
            fingerprint("t", &json!({"b": {"y": 2, "x": 1}, "a": 1}))
        );
        assert_ne!(
            fingerprint("t", &json!({"a": 1})),
            fingerprint("u", &json!({"a": 1}))
        );
    }

    #[test]
    fn same_key_replays_and_other_arguments_are_refused() {
        let j = Journal::memory();
        let Begin::Run(id) = run(&j, json!({"x": 1}), Some("k1")) else {
            panic!()
        };
        assert_eq!(id, "act_1");
        assert!(
            matches!(run(&j, json!({"x": 1}), Some("k1")), Begin::Refuse(m) if m.contains("still running"))
        );
        j.finish(
            &id,
            State::Confirmed,
            "done",
            &json!({"content": "done"}),
            20,
        );
        let Begin::Replay(r) = run(&j, json!({"x": 1}), Some("k1")) else {
            panic!()
        };
        assert_eq!(r.action_id, id);
        assert_eq!(r.result, Some(json!({"content": "done"})));
        assert!(
            matches!(run(&j, json!({"x": 2}), Some("k1")), Begin::Refuse(m) if m.contains("other arguments"))
        );
        // A failed action may run again for its key.
        let Begin::Run(again) = run(&j, json!({"y": 1}), Some("k2")) else {
            panic!()
        };
        j.finish(&again, State::Failed, "refused", &json!("no"), 20);
        assert!(matches!(run(&j, json!({"y": 1}), Some("k2")), Begin::Run(id) if id != again));
        // Without a key every call runs.
        assert!(matches!(run(&j, json!({"x": 1}), None), Begin::Run(_)));
        assert!(matches!(run(&j, json!({"x": 1}), None), Begin::Run(_)));
        assert!(matches!(run(&j, json!({}), Some("")), Begin::Refuse(_)));
    }

    #[test]
    fn running_actions_are_uncertain_after_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let j = Journal::open(dir.path());
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(dir.path().join(FILE))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        let Begin::Run(done) = run(&j, json!({"x": 1}), Some("a")) else {
            panic!()
        };
        j.finish(&done, State::Confirmed, "done", &json!("ok"), 20);
        let Begin::Run(cut) = run(&j, json!({"x": 2}), Some("b")) else {
            panic!()
        };
        drop(j);

        let j = Journal::open(dir.path());
        let uncertain = j.list(Some(State::Uncertain), 10);
        assert_eq!(uncertain.len(), 1);
        assert_eq!(uncertain[0].action_id, cut);
        // The cut action is not run again; the finished one is replayed.
        assert!(
            matches!(run(&j, json!({"x": 2}), Some("b")), Begin::Refuse(m) if m.contains("uncertain"))
        );
        assert!(matches!(
            run(&j, json!({"x": 1}), Some("a")),
            Begin::Replay(_)
        ));
        // New ids continue after the old ones.
        assert!(matches!(run(&j, json!({"x": 3}), None), Begin::Run(id) if id == "act_3"));

        let r = j.resolve(&cut, true, 30).unwrap();
        assert_eq!(r.state, State::Reconciled);
        assert_eq!(r.happened, Some(true));
        assert!(j.resolve(&cut, true, 30).is_err(), "only uncertain actions");
        assert!(j.resolve("act_99", true, 30).is_err());
        assert!(
            matches!(run(&j, json!({"x": 2}), Some("b")), Begin::Refuse(m) if m.contains("resolved as done"))
        );
        drop(j);
        let j = Journal::open(dir.path());
        let uncertain: Vec<_> = j
            .list(Some(State::Uncertain), 10)
            .into_iter()
            .map(|r| r.action_id)
            .collect();
        // act_3 was never finished, so it is uncertain now; the resolution
        // of the cut action is kept.
        assert_eq!(uncertain, ["act_3"]);
    }

    #[test]
    fn keeps_a_bounded_number_and_lists_newest_first() {
        let j = Journal::memory();
        for i in 0..KEEP + 5 {
            run(&j, json!({ "i": i }), None);
        }
        let all = j.list(None, usize::MAX);
        assert_eq!(all.len(), KEEP);
        assert_eq!(all[0].action_id, format!("act_{}", KEEP + 5));
        assert_eq!(j.list(None, 3).len(), 3);
    }

    #[test]
    fn big_results_are_not_kept() {
        let j = Journal::memory();
        let Begin::Run(id) = run(&j, json!({}), Some("k")) else {
            panic!()
        };
        j.finish(
            &id,
            State::Confirmed,
            "done",
            &json!("x".repeat(MAX_RESULT + 1)),
            20,
        );
        let Begin::Replay(r) = run(&j, json!({}), Some("k")) else {
            panic!()
        };
        assert_eq!(r.result, None);
    }

    #[test]
    fn unwritable_directory_keeps_memory() {
        let j = Journal::open(Path::new("/proc/nope"));
        assert!(matches!(run(&j, json!({}), None), Begin::Run(_)));
    }
}
