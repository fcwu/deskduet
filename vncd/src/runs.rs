//! `browser_run`: declarative browser steps that stop at checkpoints, and
//! handoffs, where the agent waits for the person to do a step itself.
//!
//! A run finds elements by role and name in a fresh snapshot before each
//! step. It stops, saying why and at which step, when an element is
//! missing or ambiguous, when the page moved to another site, when a step
//! needs the person's approval, or when the page asks for the person: a
//! sign-in, a captcha, or an explicit `handoff` step. Steps that act are
//! journaled under the key `<run_id>:<step>`, so running the same steps
//! again from an earlier step does not repeat what already happened.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::watch;

use crate::mcp::InputGate;
use crate::state::AppState;

pub const HANDOFF_PREFIX: &str = "hnd_";
const KEEP: usize = 32;
pub const MAX_STEPS: usize = 50;
const WAIT_DEFAULT_MS: u64 = 10_000;
const LOAD_WAIT: Duration = Duration::from_secs(20);

/// Names of steps that change something and so need care: they ask the
/// person before they run.
const DESTRUCTIVE: &[&str] = &[
    "delete",
    "remove",
    "pay",
    "purchase",
    "buy",
    "place order",
    "confirm order",
    "checkout",
    "transfer",
    "send money",
    "unsubscribe",
    "close account",
    "刪除",
    "移除",
    "付款",
    "購買",
    "結帳",
    "轉帳",
];

const CAPTCHA: &[&str] = &["captcha", "i'm not a robot", "verify you are human"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HandoffStatus {
    Waiting,
    Done,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Handoff {
    pub id: String,
    pub run_id: String,
    pub reason: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    pub status: HandoffStatus,
    pub created_ms: u64,
}

#[derive(Default)]
struct Inner {
    next: u64,
    list: VecDeque<Handoff>,
}

pub struct Handoffs {
    inner: Mutex<Inner>,
    changed: watch::Sender<u64>,
}

impl Default for Handoffs {
    fn default() -> Self {
        Self {
            inner: Mutex::default(),
            changed: watch::Sender::new(0),
        }
    }
}

impl Handoffs {
    pub fn request(&self, run_id: &str, reason: &str, url: &str, agent: Option<&str>) -> Handoff {
        let mut inner = self.inner.lock().unwrap();
        inner.next += 1;
        let h = Handoff {
            id: format!("{HANDOFF_PREFIX}{}", inner.next),
            run_id: run_id.to_string(),
            reason: reason.to_string(),
            url: url.to_string(),
            agent: agent.map(String::from),
            status: HandoffStatus::Waiting,
            created_ms: crate::record::now_ms(),
        };
        inner.list.push_back(h.clone());
        while inner.list.len() > KEEP {
            inner.list.pop_front();
        }
        drop(inner);
        self.changed.send_modify(|n| *n += 1);
        h
    }

    /// The person finished, or will not do, a waiting handoff.
    pub fn finish(&self, id: &str, done: bool) -> Result<Handoff, String> {
        let mut inner = self.inner.lock().unwrap();
        let h = inner
            .list
            .iter_mut()
            .find(|h| h.id == id)
            .ok_or_else(|| format!("unknown handoff {id}"))?;
        if h.status != HandoffStatus::Waiting {
            return Err(format!("handoff {id} is already over"));
        }
        h.status = if done {
            HandoffStatus::Done
        } else {
            HandoffStatus::Cancelled
        };
        let h = h.clone();
        drop(inner);
        self.changed.send_modify(|n| *n += 1);
        Ok(h)
    }

    /// Handing control back finishes every waiting handoff.
    pub fn handed_back(&self) {
        let mut inner = self.inner.lock().unwrap();
        let mut any = false;
        for h in inner.list.iter_mut() {
            if h.status == HandoffStatus::Waiting {
                h.status = HandoffStatus::Done;
                any = true;
            }
        }
        drop(inner);
        if any {
            self.changed.send_modify(|n| *n += 1);
        }
    }

    pub fn waiting(&self) -> Vec<Handoff> {
        let inner = self.inner.lock().unwrap();
        inner
            .list
            .iter()
            .filter(|h| h.status == HandoffStatus::Waiting)
            .cloned()
            .collect()
    }

    pub fn get(&self, id: &str) -> Option<Handoff> {
        let inner = self.inner.lock().unwrap();
        inner.list.iter().find(|h| h.id == id).cloned()
    }

    /// Wait until `id` is over or `timeout` passes.
    pub async fn wait(&self, id: &str, timeout: Duration) -> Option<Handoff> {
        let mut rx = self.changed.subscribe();
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let h = self.get(id)?;
            if h.status != HandoffStatus::Waiting {
                return Some(h);
            }
            if tokio::time::timeout_at(deadline, rx.changed())
                .await
                .is_err()
            {
                return self.get(id);
            }
        }
    }
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Done,
    Checkpoint,
    NeedsApproval,
    WaitingHuman,
    TakenOver,
    Failed,
}

pub struct Outcome {
    pub status: Status,
    pub run_id: String,
    /// The step the run stopped at; the number of steps when done.
    pub step: usize,
    pub reason: Option<String>,
    pub extracted: Vec<Value>,
    pub approval_id: Option<String>,
    pub handoff_id: Option<String>,
    /// The page when the run stopped short.
    pub snapshot: Option<String>,
}

impl Outcome {
    pub fn to_value(&self) -> Value {
        let mut text = match self.status {
            Status::Done => format!("{} done: {} steps", self.run_id, self.step),
            _ => format!(
                "{} stopped at step {}: {}",
                self.run_id,
                self.step,
                self.reason.as_deref().unwrap_or("")
            ),
        };
        let next = match self.status {
            Status::Done | Status::Failed => None,
            Status::Checkpoint => Some(format!(
                "Look at the page, then call browser_run again with run_id {} and from {} and the steps you want",
                self.run_id, self.step
            )),
            Status::NeedsApproval => Some(format!(
                "Call wait_approval with approval_id {}, then browser_run again with run_id {}, from {} and approval_id {}",
                self.approval_id.as_deref().unwrap_or(""),
                self.run_id,
                self.step,
                self.approval_id.as_deref().unwrap_or("")
            )),
            Status::WaitingHuman => Some(format!(
                "The person was asked. Call browser_wait with handoff_id {}, then browser_run again with run_id {} and from {}",
                self.handoff_id.as_deref().unwrap_or(""),
                self.run_id,
                self.step
            )),
            Status::TakenOver => Some(format!(
                "Wait until the person hands back, then browser_run again with run_id {} and from {}",
                self.run_id, self.step
            )),
        };
        if let Some(n) = next {
            text.push_str(&format!(".\n{n}."));
        }
        if !self.extracted.is_empty() {
            text.push_str(&format!(
                "\nExtracted: {}",
                serde_json::to_string(&self.extracted).unwrap_or_default()
            ));
        }
        if let Some(s) = &self.snapshot {
            text.push_str(&format!("\n{s}"));
        }
        let mut v = json!({
            "content": [{"type": "text", "text": text}],
            "structuredContent": {
                "status": self.status, "run_id": self.run_id, "step": self.step,
                "reason": self.reason, "extracted": self.extracted,
            },
        });
        if let Some(a) = &self.approval_id {
            v["structuredContent"]["approval_id"] = json!(a);
        }
        if let Some(h) = &self.handoff_id {
            v["structuredContent"]["handoff_id"] = json!(h);
        }
        if self.status == Status::Failed {
            v["isError"] = json!(true);
        }
        v
    }
}

fn origin(url: &str) -> String {
    match url.split_once("://") {
        Some((scheme, r)) => format!(
            "{scheme}://{}",
            r.split(['/', '?', '#']).next().unwrap_or("")
        ),
        None => url.to_string(),
    }
}

fn looks_destructive(name: &str) -> bool {
    let n = name.to_lowercase();
    DESTRUCTIVE.iter().any(|d| n.contains(d))
}

/// What a step aims at: role, when given, and name.
fn target(spec: &Value) -> Result<(Option<String>, String), String> {
    let name = spec["name"]
        .as_str()
        .ok_or("the step needs a name")?
        .to_string();
    Ok((spec["role"].as_str().map(String::from), name))
}

pub struct Run<'a> {
    pub state: &'a Arc<AppState>,
    pub run_id: String,
    pub steps: Vec<Value>,
    pub from: usize,
    pub page: Option<String>,
    /// The DevTools port of the browser the run's tab is in.
    pub port: u16,
    pub approval_id: Option<String>,
    pub agent: Option<&'a str>,
}

enum Stop {
    At(Status, String),
    Approval(String, String),
    Handoff(String, String),
}

impl Run<'_> {
    fn port(&self) -> u16 {
        self.port
    }

    async fn page(&self) -> Result<crate::snapshot::Page, String> {
        let pages = crate::snapshot::pages(self.port())
            .await
            .map_err(|e| format!("{e:#}"))?;
        match &self.page {
            Some(id) => pages.into_iter().find(|p| &p.id == id),
            None => pages.into_iter().next(),
        }
        .ok_or_else(|| "Chromium has no open tab".to_string())
    }

    async fn snap(&self, page: &str) -> Result<crate::snapshot::Taken, String> {
        crate::snapshot::take(&self.state.snapshots, self.port(), Some(page))
            .await
            .map_err(|e| format!("{e:#}"))
    }

    /// The page asks for the person: a reason, or `None`.
    fn needs_person(text: &str, password: bool) -> Option<&'static str> {
        let t = text.to_lowercase();
        if CAPTCHA.iter().any(|c| t.contains(c)) {
            return Some("the page shows a captcha");
        }
        if password || t.contains("(password)") {
            return Some("the page asks to sign in");
        }
        None
    }

    async fn person_needed(&self, text: &str) -> Option<&'static str> {
        let page = self.page.clone().unwrap_or_default();
        Self::needs_person(
            text,
            crate::snapshot::has_password(self.port(), &page).await,
        )
    }

    pub async fn go(mut self) -> Outcome {
        let mut extracted = Vec::new();
        let total = self.steps.len();
        let mut step = self.from;
        let stop = self.steps_from(&mut step, &mut extracted).await;
        let mut out = Outcome {
            status: Status::Done,
            run_id: self.run_id.clone(),
            step,
            reason: None,
            extracted,
            approval_id: None,
            handoff_id: None,
            snapshot: None,
        };
        let Some(stop) = stop else {
            out.step = total;
            return out;
        };
        let (status, reason) = match stop {
            Stop::At(s, r) => (s, r),
            Stop::Approval(id, r) => {
                out.approval_id = Some(id);
                (Status::NeedsApproval, r)
            }
            Stop::Handoff(id, r) => {
                out.handoff_id = Some(id);
                (Status::WaitingHuman, r)
            }
        };
        out.status = status;
        out.reason = Some(reason);
        if !matches!(status, Status::TakenOver)
            && let Ok(p) = self.page().await
            && let Ok(t) = self.snap(&p.id).await
        {
            out.snapshot = Some(format!(
                "{} of tab {} \"{}\" {}\n{}",
                t.id, t.page.id, t.page.title, t.page.url, t.text
            ));
        }
        self.approval_id = None;
        out
    }

    async fn steps_from(&mut self, step: &mut usize, extracted: &mut Vec<Value>) -> Option<Stop> {
        let start = match self.page().await {
            Ok(p) => p,
            Err(e) => return Some(Stop::At(Status::Failed, e)),
        };
        self.page = Some(start.id.clone());
        let mut allowed = vec![origin(&start.url)];
        for s in &self.steps {
            if let Some(u) = s["goto"].as_str() {
                allowed.push(origin(u));
            }
        }
        while *step < self.steps.len() {
            let i = *step;
            if self.state.taken_over() {
                return Some(Stop::At(Status::TakenOver, "the person took over".into()));
            }
            let spec = self.steps[i].clone();
            match self.one(i, &spec, extracted).await {
                Ok(()) => {}
                Err(stop) => return Some(stop),
            }
            // Let what the step started, such as a navigation, finish.
            if spec.get("click").is_some() || spec.get("fill").is_some() {
                crate::snapshot::settle(self.port(), self.page.as_deref().unwrap_or("")).await;
            }
            // A step that left the sites of the run stops it.
            if let Ok(p) = self.page().await
                && !p.url.starts_with("about:")
                && !allowed.contains(&origin(&p.url))
            {
                *step = i + 1;
                return Some(Stop::At(
                    Status::Checkpoint,
                    format!("the page moved to another site: {}", origin(&p.url)),
                ));
            }
            *step = i + 1;
        }
        None
    }

    /// Run a step that acts, once per run and step.
    async fn journaled<F>(&self, i: usize, spec: &Value, act: F) -> Result<(), Stop>
    where
        F: std::future::Future<Output = Result<String, String>>,
    {
        use crate::journal::{Begin, State};
        let key = format!("{}:{i}", self.run_id);
        let j = &self.state.journal;
        let id = match j.begin(
            "browser_run",
            &json!({"step": spec}),
            Some(&key),
            None,
            self.agent,
            crate::record::now_ms(),
        ) {
            Begin::Run(id) => id,
            Begin::Replay(_) => return Ok(()),
            Begin::Refuse(m) => return Err(Stop::At(Status::Checkpoint, m)),
        };
        let r = act.await;
        let (st, summary) = match &r {
            Ok(s) => (State::Confirmed, s.clone()),
            Err(e) => (State::Failed, e.clone()),
        };
        j.finish(
            &id,
            st,
            &summary,
            &json!({"text": summary}),
            crate::record::now_ms(),
        );
        r.map(drop).map_err(|e| Stop::At(Status::Checkpoint, e))
    }

    /// The one ref of the latest snapshot that matches, or why there is
    /// none.
    async fn find(&self, spec: &Value) -> Result<(String, String, crate::snapshot::Ref), Stop> {
        let (role, name) = target(spec).map_err(|e| Stop::At(Status::Failed, e))?;
        let page = self.page.clone().unwrap_or_default();
        let t = self
            .snap(&page)
            .await
            .map_err(|e| Stop::At(Status::Failed, e))?;
        let found = self.state.snapshots.matching(&t.id, role.as_deref(), &name);
        match found.len() {
            1 => {
                let (r, target) = found.into_iter().next().expect("one");
                Ok((t.id, r, target))
            }
            0 => Err(match self.person_needed(&t.text).await {
                Some(why) => self.handoff(why, &t.page.url),
                None => Stop::At(
                    Status::Checkpoint,
                    format!(
                        "no element {}\"{name}\" on the page",
                        role.map(|r| r + " ").unwrap_or_default()
                    ),
                ),
            }),
            n => Err(Stop::At(
                Status::Checkpoint,
                format!(
                    "{n} elements match \"{name}\": {}; give a role or the full name",
                    found
                        .iter()
                        .map(|(r, t)| format!("{} \"{}\" [{r}]", t.role, t.name))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            )),
        }
    }

    fn handoff(&self, why: &str, url: &str) -> Stop {
        let h = self
            .state
            .handoffs
            .request(&self.run_id, why, url, self.agent);
        self.state.notify();
        Stop::Handoff(h.id, why.to_string())
    }

    async fn one(
        &mut self,
        i: usize,
        spec: &Value,
        extracted: &mut Vec<Value>,
    ) -> Result<(), Stop> {
        let port = self.port();
        let page = self.page.clone().unwrap_or_default();
        let kind = spec
            .as_object()
            .and_then(|o| o.keys().find(|k| *k != "note").cloned())
            .unwrap_or_default();
        let arg = &spec[&kind];
        match kind.as_str() {
            "goto" => {
                let url = arg.as_str().unwrap_or("").to_string();
                if url.is_empty() {
                    return Err(Stop::At(Status::Failed, "goto needs a URL".into()));
                }
                self.journaled(i, spec, async {
                    crate::snapshot::goto(port, &page, &url, LOAD_WAIT)
                        .await
                        .map(|u| format!("loaded {u}"))
                        .map_err(|e| format!("{e:#}"))
                })
                .await
            }
            "click" | "fill" => {
                let (snap, r, target) = self.find(arg).await?;
                let policy = &self.state.cfg.approval_required;
                let needs = (kind == "click" && looks_destructive(&target.name))
                    || policy.contains(if kind == "click" {
                        "browser_click_ref"
                    } else {
                        "browser_fill_ref"
                    });
                if needs {
                    let url = self.page().await.map(|p| p.url).unwrap_or_default();
                    let what = json!({"run_id": self.run_id, "step": i, "spec": spec, "url": url});
                    match self.approval_id.take() {
                        Some(id) => {
                            let used = self.state.approvals.consume(
                                &id,
                                "browser_run",
                                &crate::journal::fingerprint("browser_run", &what),
                                crate::record::now_ms(),
                            );
                            self.state.notify();
                            if let Err(e) = used {
                                return Err(Stop::At(Status::Checkpoint, e.message(&id)));
                            }
                        }
                        None => {
                            let reason = if looks_destructive(&target.name) {
                                format!(
                                    "the step {kind}s \"{}\", which looks destructive",
                                    target.name
                                )
                            } else {
                                format!("APPROVAL_REQUIRED names browser_{kind}_ref")
                            };
                            let asked = self.state.approvals.request(
                                crate::approvals::Ask {
                                    tool: "browser_run".into(),
                                    arguments: what.clone(),
                                    args_md5: crate::journal::fingerprint("browser_run", &what),
                                    targets: vec![],
                                    observation_id: None,
                                    reason: reason.clone(),
                                    note: spec["note"].as_str().map(String::from),
                                    agent: self.agent.map(String::from),
                                },
                                crate::record::now_ms(),
                            );
                            self.state.notify();
                            return Err(match asked {
                                Ok(a) => Stop::Approval(a.id, reason),
                                Err(e) => Stop::At(Status::Checkpoint, e),
                            });
                        }
                    }
                }
                let snaps = &self.state.snapshots;
                if kind == "click" {
                    self.journaled(i, spec, async {
                        crate::snapshot::click(snaps, port, Some(&snap), &r)
                            .await
                            .map_err(|e| format!("{e:#}"))
                    })
                    .await
                } else {
                    let text = arg["text"].as_str().unwrap_or("").to_string();
                    self.journaled(i, spec, async {
                        crate::snapshot::fill(snaps, port, Some(&snap), &r, &text)
                            .await
                            .map_err(|e| format!("{e:#}"))
                    })
                    .await
                }
            }
            "wait_for" => {
                let ms = arg["timeout_ms"]
                    .as_u64()
                    .unwrap_or(WAIT_DEFAULT_MS)
                    .min(120_000);
                let deadline = tokio::time::Instant::now() + Duration::from_millis(ms);
                loop {
                    let t = self
                        .snap(&page)
                        .await
                        .map_err(|e| Stop::At(Status::Failed, e))?;
                    let seen = match arg["text"].as_str() {
                        Some(text) => t.text.to_lowercase().contains(&text.to_lowercase()),
                        None => {
                            let (role, name) =
                                target(arg).map_err(|e| Stop::At(Status::Failed, e))?;
                            !self
                                .state
                                .snapshots
                                .matching(&t.id, role.as_deref(), &name)
                                .is_empty()
                        }
                    };
                    if seen {
                        return Ok(());
                    }
                    if tokio::time::Instant::now() >= deadline {
                        return Err(match self.person_needed(&t.text).await {
                            Some(why) => self.handoff(why, &t.page.url),
                            None => {
                                Stop::At(Status::Checkpoint, format!("still waiting after {ms} ms"))
                            }
                        });
                    }
                    if self.state.taken_over() {
                        return Err(Stop::At(Status::TakenOver, "the person took over".into()));
                    }
                    tokio::time::sleep(Duration::from_millis(250)).await;
                }
            }
            "extract" => {
                let t = self
                    .snap(&page)
                    .await
                    .map_err(|e| Stop::At(Status::Failed, e))?;
                if arg["name"].is_null() && arg["role"].is_null() {
                    extracted.push(json!({"step": i, "text": t.text}));
                } else {
                    let role = arg["role"].as_str();
                    let name = arg["name"].as_str().unwrap_or("");
                    let lines: Vec<String> = t
                        .text
                        .lines()
                        .filter(|l| {
                            let l = l.trim_start();
                            role.is_none_or(|r| l.starts_with(&format!("- {r} ")))
                                && l.to_lowercase().contains(&name.to_lowercase())
                        })
                        .map(|l| l.trim().to_string())
                        .collect();
                    extracted.push(json!({"step": i, "lines": lines}));
                }
                Ok(())
            }
            "assert" => {
                let t = self
                    .snap(&page)
                    .await
                    .map_err(|e| Stop::At(Status::Failed, e))?;
                let present = match arg["text"].as_str() {
                    Some(text) => t.text.to_lowercase().contains(&text.to_lowercase()),
                    None => {
                        let (role, name) = target(arg).map_err(|e| Stop::At(Status::Failed, e))?;
                        !self
                            .state
                            .snapshots
                            .matching(&t.id, role.as_deref(), &name)
                            .is_empty()
                    }
                };
                let absent = arg["absent"] == true;
                if present == absent {
                    return Err(Stop::At(
                        Status::Checkpoint,
                        format!(
                            "assertion failed: {arg} is {}",
                            if present { "on the page" } else { "missing" }
                        ),
                    ));
                }
                Ok(())
            }
            "handoff" => {
                let why = arg
                    .as_str()
                    .unwrap_or("the agent asks for help")
                    .to_string();
                let url = self.page().await.map(|p| p.url).unwrap_or_default();
                // Once the person finished it, a rerun moves on.
                let done = self.state.handoffs.done_for(&self.run_id, &why);
                if done {
                    return Ok(());
                }
                Err(self.handoff(&why, &url))
            }
            other => Err(Stop::At(
                Status::Failed,
                format!(
                    "unknown step {other:?}; use goto, wait_for, click, fill, extract, assert or handoff"
                ),
            )),
        }
    }
}

impl Handoffs {
    /// Whether the person finished a handoff of `run_id` for `reason`.
    pub fn done_for(&self, run_id: &str, reason: &str) -> bool {
        let inner = self.inner.lock().unwrap();
        inner
            .list
            .iter()
            .any(|h| h.run_id == run_id && h.reason == reason && h.status == HandoffStatus::Done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins_and_destructive_names() {
        assert_eq!(origin("https://a.example.com/x?y"), "https://a.example.com");
        assert_eq!(origin("http://localhost:8000"), "http://localhost:8000");
        assert!(looks_destructive("Delete repository"));
        assert!(looks_destructive("Place order"));
        assert!(looks_destructive("確認付款"));
        assert!(!looks_destructive("Continue"));
    }

    #[test]
    fn people_are_asked_for_sign_in_and_captcha() {
        assert!(Run::needs_person("- textbox \"Password\" (password) [e3]", false).is_some());
        assert!(Run::needs_person("- textbox \"Password\" [e3]", true).is_some());
        assert!(Run::needs_person("- Iframe \"reCAPTCHA\" [e9]", false).is_some());
        assert!(Run::needs_person("- button \"Go\" [e1]", false).is_none());
    }

    #[tokio::test]
    async fn handoffs_finish_by_hand_back_or_by_the_person() {
        let h = Handoffs::default();
        let a = h.request("run_1", "the page asks to sign in", "https://x", None);
        assert_eq!(h.waiting().len(), 1);
        let w = h.wait(&a.id, Duration::from_millis(20)).await.unwrap();
        assert_eq!(w.status, HandoffStatus::Waiting);
        h.handed_back();
        assert_eq!(h.get(&a.id).unwrap().status, HandoffStatus::Done);
        assert!(h.done_for("run_1", "the page asks to sign in"));
        assert!(h.finish(&a.id, true).is_err());
        let b = h.request("run_1", "pick an account", "https://x", None);
        h.finish(&b.id, false).unwrap();
        assert_eq!(h.get(&b.id).unwrap().status, HandoffStatus::Cancelled);
        assert!(!h.done_for("run_1", "pick an account"));
        assert!(h.waiting().is_empty());
    }
}
