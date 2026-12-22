//! Exact-call approvals: the person agrees to one call with these
//! arguments, on this screen, once.
//!
//! An approval is asked for when a call's tool is in `APPROVAL_REQUIRED`
//! or when the agent asks with `request_approval`. It binds the tool, an
//! MD5 of the arguments, and for input aimed at the screen an observation
//! vncd takes when it asks. The call runs only when it names an approved,
//! unused, unexpired approval with the same tool and arguments, on a
//! screen that still matches.

use std::collections::{BTreeSet, VecDeque};
use std::sync::Mutex;

use anyhow::{Result, bail};
use serde::Serialize;
use serde_json::Value;
use tokio::sync::watch;

pub const PREFIX: &str = "apr_";
/// How long an approval can be decided and used.
pub const TTL_MS: u64 = 10 * 60 * 1000;
const KEEP: usize = 64;
/// Pending approvals at once; more are refused.
const MAX_PENDING: usize = 8;

/// The tools `APPROVAL_REQUIRED` may name.
pub const TOOLS: [&str; 11] = [
    "click",
    "move",
    "drag",
    "scroll",
    "key",
    "type",
    "exec",
    "write_file",
    "clipboard_set",
    "browser_click_ref",
    "browser_fill_ref",
];

/// Words in the name of a control that changes something hard to undo.
/// A click on one waits for the person even when no policy asks.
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

/// Whether a control's name holds one of the destructive words, ignoring case.
pub fn looks_destructive(name: &str) -> bool {
    let n = name.to_lowercase();
    DESTRUCTIVE.iter().any(|d| n.contains(d))
}

/// Parse `APPROVAL_REQUIRED`: tool names separated by commas.
pub fn parse_policy(s: &str) -> Result<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    for t in s.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        if !TOOLS.contains(&t) {
            bail!(
                "APPROVAL_REQUIRED: unknown tool {t:?}; use {}",
                TOOLS.join(", ")
            );
        }
        out.insert(t.to_string());
    }
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pending,
    Approved,
    Denied,
    Used,
    Expired,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Approval {
    pub id: String,
    pub tool: String,
    /// The arguments, for the person to read.
    pub arguments: Value,
    #[serde(skip)]
    pub args_md5: String,
    /// Points on the screen the call aims at, to mark for the person.
    pub targets: Vec<[i64; 2]>,
    /// The observation vncd took when it asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observation_id: Option<String>,
    /// Why vncd asks: the policy, or the agent asked.
    pub reason: String,
    /// The agent's words; shown as such, never trusted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The agent token's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    pub status: Status,
    pub created_ms: u64,
    pub expires_ms: u64,
}

/// What `consume` found.
#[derive(Debug, PartialEq)]
pub enum Refused {
    Unknown,
    NotApproved(Status),
    Other { tool: String },
}

impl Refused {
    pub fn message(&self, id: &str) -> String {
        match self {
            Refused::Unknown => format!("unknown approval {id}"),
            Refused::NotApproved(Status::Pending) => {
                format!("approval {id} is still pending; call wait_approval")
            }
            Refused::NotApproved(Status::Used) => {
                format!("approval {id} was already used; each approval runs one call")
            }
            Refused::NotApproved(s) => format!(
                "approval {id} is {}; ask again",
                serde_json::to_value(s)
                    .ok()
                    .and_then(|v| v.as_str().map(String::from))
                    .unwrap_or_default()
            ),
            Refused::Other { tool } => format!(
                "approval {id} is for another call ({tool} with other arguments); ask for this one"
            ),
        }
    }
}

#[derive(Default)]
struct Inner {
    next: u64,
    list: VecDeque<Approval>,
}

pub struct Approvals {
    inner: Mutex<Inner>,
    /// Bumped on every change, for waiters.
    changed: watch::Sender<u64>,
}

impl Default for Approvals {
    fn default() -> Self {
        Self {
            inner: Mutex::default(),
            changed: watch::Sender::new(0),
        }
    }
}

/// What a request for approval carries.
pub struct Ask {
    pub tool: String,
    pub arguments: Value,
    pub args_md5: String,
    pub targets: Vec<[i64; 2]>,
    pub observation_id: Option<String>,
    pub reason: String,
    pub note: Option<String>,
    pub agent: Option<String>,
}

impl Approvals {
    fn bump(&self) {
        self.changed.send_modify(|n| *n += 1);
    }

    fn expire(inner: &mut Inner, now: u64) -> bool {
        let mut any = false;
        for a in inner.list.iter_mut() {
            if matches!(a.status, Status::Pending | Status::Approved) && now >= a.expires_ms {
                a.status = Status::Expired;
                any = true;
            }
        }
        any
    }

    /// Ask the person; returns the pending approval.
    pub fn request(&self, ask: Ask, now: u64) -> Result<Approval, String> {
        let mut inner = self.inner.lock().unwrap();
        Self::expire(&mut inner, now);
        let pending = inner
            .list
            .iter()
            .filter(|a| a.status == Status::Pending)
            .count();
        if pending >= MAX_PENDING {
            return Err(format!(
                "{MAX_PENDING} approvals are already waiting for the person"
            ));
        }
        inner.next += 1;
        let a = Approval {
            id: format!("{PREFIX}{}", inner.next),
            tool: ask.tool,
            arguments: ask.arguments,
            args_md5: ask.args_md5,
            targets: ask.targets,
            observation_id: ask.observation_id,
            reason: ask.reason,
            note: ask.note,
            agent: ask.agent,
            status: Status::Pending,
            created_ms: now,
            expires_ms: now + TTL_MS,
        };
        inner.list.push_back(a.clone());
        while inner.list.len() > KEEP {
            inner.list.pop_front();
        }
        drop(inner);
        self.bump();
        Ok(a)
    }

    /// The person's answer to a pending approval.
    pub fn decide(&self, id: &str, approve: bool, now: u64) -> Result<Approval, String> {
        let mut inner = self.inner.lock().unwrap();
        let expired = Self::expire(&mut inner, now);
        let found = inner.list.iter_mut().find(|a| a.id == id).map(|a| {
            if a.status == Status::Pending {
                a.status = if approve {
                    Status::Approved
                } else {
                    Status::Denied
                };
                Ok(a.clone())
            } else {
                Err(Refused::NotApproved(a.status).message(id))
            }
        });
        drop(inner);
        let r = found.unwrap_or_else(|| Err(Refused::Unknown.message(id)));
        if r.is_ok() || expired {
            self.bump();
        }
        r
    }

    /// Spend an approval on the call it was given for.
    pub fn consume(
        &self,
        id: &str,
        tool: &str,
        args_md5: &str,
        now: u64,
    ) -> Result<Approval, Refused> {
        let mut inner = self.inner.lock().unwrap();
        let expired = Self::expire(&mut inner, now);
        let r = match inner.list.iter_mut().find(|a| a.id == id) {
            None => Err(Refused::Unknown),
            Some(a) if a.status != Status::Approved => Err(Refused::NotApproved(a.status)),
            Some(a) if a.tool != tool || a.args_md5 != args_md5 => Err(Refused::Other {
                tool: a.tool.clone(),
            }),
            Some(a) => {
                a.status = Status::Used;
                Ok(a.clone())
            }
        };
        drop(inner);
        if r.is_ok() || expired {
            self.bump();
        }
        r
    }

    pub fn get(&self, id: &str, now: u64) -> Option<Approval> {
        let mut inner = self.inner.lock().unwrap();
        if Self::expire(&mut inner, now) {
            self.bump();
        }
        inner.list.iter().find(|a| a.id == id).cloned()
    }

    /// Approvals waiting for the person.
    pub fn pending(&self, now: u64) -> Vec<Approval> {
        let mut inner = self.inner.lock().unwrap();
        if Self::expire(&mut inner, now) {
            self.bump();
        }
        inner
            .list
            .iter()
            .filter(|a| a.status == Status::Pending)
            .cloned()
            .collect()
    }

    /// Wait until `id` is decided or expires, or `timeout` passes.
    pub async fn wait(&self, id: &str, timeout: std::time::Duration) -> Option<Approval> {
        let mut rx = self.changed.subscribe();
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let a = self.get(id, crate::record::now_ms())?;
            if a.status != Status::Pending {
                return Some(a);
            }
            let left = a
                .expires_ms
                .saturating_sub(crate::record::now_ms())
                .min(u64::MAX / 2);
            let until =
                deadline.min(tokio::time::Instant::now() + std::time::Duration::from_millis(left));
            tokio::select! {
                _ = rx.changed() => {}
                _ = tokio::time::sleep_until(until) => {
                    if tokio::time::Instant::now() >= deadline {
                        return self.get(id, crate::record::now_ms());
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ask(tool: &str, md5: &str) -> Ask {
        Ask {
            tool: tool.into(),
            arguments: json!({"path": "a.txt"}),
            args_md5: md5.into(),
            targets: vec![],
            observation_id: None,
            reason: "policy".into(),
            note: None,
            agent: None,
        }
    }

    #[test]
    fn destructive_names() {
        assert!(looks_destructive("Delete repository"));
        assert!(looks_destructive("Place order"));
        assert!(looks_destructive("確認付款"));
        assert!(!looks_destructive("Continue"));
    }

    #[test]
    fn policy() {
        let p = parse_policy("exec, write_file,,click").unwrap();
        assert_eq!(p.len(), 3);
        assert!(parse_policy("rm").is_err());
        assert!(parse_policy("").unwrap().is_empty());
    }

    #[test]
    fn approve_then_use_once() {
        let a = Approvals::default();
        let p = a.request(ask("exec", "A"), 0).unwrap();
        assert_eq!(p.id, "apr_1");
        assert_eq!(
            a.consume("apr_1", "exec", "A", 1),
            Err(Refused::NotApproved(Status::Pending))
        );
        a.decide("apr_1", true, 2).unwrap();
        // Approved for A, used for B: refused, and A is still usable.
        assert!(matches!(
            a.consume("apr_1", "exec", "B", 3),
            Err(Refused::Other { .. })
        ));
        assert!(matches!(
            a.consume("apr_1", "write_file", "A", 3),
            Err(Refused::Other { .. })
        ));
        assert_eq!(
            a.consume("apr_1", "exec", "A", 4).unwrap().status,
            Status::Used
        );
        assert_eq!(
            a.consume("apr_1", "exec", "A", 5),
            Err(Refused::NotApproved(Status::Used))
        );
        assert!(a.decide("apr_1", true, 6).is_err());
        assert_eq!(a.consume("nope", "exec", "A", 6), Err(Refused::Unknown));
    }

    #[test]
    fn deny_and_expire() {
        let a = Approvals::default();
        a.request(ask("exec", "A"), 0).unwrap();
        a.decide("apr_1", false, 1).unwrap();
        assert_eq!(
            a.consume("apr_1", "exec", "A", 2),
            Err(Refused::NotApproved(Status::Denied))
        );
        a.request(ask("exec", "A"), 0).unwrap();
        assert_eq!(a.pending(1).len(), 1);
        assert!(a.pending(TTL_MS).is_empty());
        assert!(a.decide("apr_2", true, TTL_MS).is_err());
        a.request(ask("exec", "A"), 0).unwrap();
        a.decide("apr_3", true, 1).unwrap();
        assert_eq!(
            a.consume("apr_3", "exec", "A", TTL_MS + 1),
            Err(Refused::NotApproved(Status::Expired))
        );
    }

    #[test]
    fn too_many_pending() {
        let a = Approvals::default();
        for _ in 0..MAX_PENDING {
            a.request(ask("exec", "A"), 0).unwrap();
        }
        assert!(a.request(ask("exec", "A"), 0).is_err());
    }

    #[tokio::test]
    async fn waiters_see_the_decision() {
        let a = std::sync::Arc::new(Approvals::default());
        let now = crate::record::now_ms();
        a.request(ask("exec", "A"), now).unwrap();
        let b = a.clone();
        let w =
            tokio::spawn(async move { b.wait("apr_1", std::time::Duration::from_secs(5)).await });
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        a.decide("apr_1", true, now).unwrap();
        assert_eq!(w.await.unwrap().unwrap().status, Status::Approved);
        // A short wait returns it still pending.
        a.request(ask("exec", "A"), now).unwrap();
        let got = a.wait("apr_2", std::time::Duration::from_millis(30)).await;
        assert_eq!(got.unwrap().status, Status::Pending);
    }
}
