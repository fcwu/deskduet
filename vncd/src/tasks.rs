//! Browser task spaces: an agent task owns the tabs it opened, so two
//! tasks, or a task and the person, do not act on each other's tabs.
//!
//! A task is `shared_profile`, a tab in the browser's own profile with its
//! cookies and sign-ins, or `isolated_context`, a separate browser context
//! that starts with no cookies and is thrown away when the task stops.
//! Neither is a sandbox: both run in the same Chromium, and a shared
//! profile task can use every site the profile is signed in to.

use std::collections::VecDeque;
use std::sync::Mutex;

use serde::Serialize;

pub const TASK_PREFIX: &str = "tsk_";
pub const MAX_ACTIVE: usize = 16;
const KEEP: usize = 32;
const MAX_NAME: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Isolation {
    SharedProfile,
    IsolatedContext,
    /// A tab in a named profile's own Chromium.
    NamedProfile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Active,
    /// The person took this task's tabs over; the agent waits.
    TakenOver,
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub name: String,
    pub isolation: Isolation,
    #[serde(skip)]
    pub context: Option<String>,
    /// The named profile whose Chromium holds the tabs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    pub pages: Vec<String>,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    pub created_ms: u64,
}

/// Where a new task's tab was opened.
pub struct Opened {
    pub isolation: Isolation,
    /// The browser context made for an isolated task.
    pub context: Option<String>,
    pub profile: Option<String>,
    pub page: String,
}

#[derive(Default)]
struct Inner {
    next: u64,
    list: VecDeque<Task>,
}

#[derive(Default)]
pub struct Tasks(Mutex<Inner>);

/// What the person does to a task from the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    TakeOver,
    HandBack,
    Stop,
}

impl Tasks {
    /// Room for one more task, or why not.
    pub fn check_room(&self) -> Result<(), String> {
        let inner = self.0.lock().unwrap();
        let active = inner
            .list
            .iter()
            .filter(|t| t.status != Status::Stopped)
            .count();
        if active >= MAX_ACTIVE {
            return Err(format!(
                "{MAX_ACTIVE} browser tasks are open; stop one with browser_task_stop"
            ));
        }
        Ok(())
    }

    pub fn add(&self, name: &str, opened: Opened, agent: Option<&str>, now_ms: u64) -> Task {
        let mut inner = self.0.lock().unwrap();
        inner.next += 1;
        let t = Task {
            id: format!("{TASK_PREFIX}{}", inner.next),
            name: name.chars().take(MAX_NAME).collect(),
            isolation: opened.isolation,
            context: opened.context,
            profile: opened.profile,
            pages: vec![opened.page],
            status: Status::Active,
            agent: agent.map(String::from),
            created_ms: now_ms,
        };
        inner.list.push_back(t.clone());
        while inner.list.len() > KEEP {
            match inner.list.iter().position(|t| t.status == Status::Stopped) {
                Some(i) => {
                    inner.list.remove(i);
                }
                None => break,
            }
        }
        t
    }

    /// The named profile of task `id`: `None` for an unknown task.
    pub fn profile_of(&self, id: &str) -> Option<Option<String>> {
        let inner = self.0.lock().unwrap();
        inner
            .list
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.profile.clone())
    }

    /// Tasks that are not stopped, for the page.
    pub fn open(&self) -> Vec<Task> {
        let inner = self.0.lock().unwrap();
        inner
            .list
            .iter()
            .filter(|t| t.status != Status::Stopped)
            .cloned()
            .collect()
    }

    /// The task `page` belongs to, if one that is not stopped holds it.
    pub fn holder(&self, page: &str) -> Option<String> {
        let inner = self.0.lock().unwrap();
        inner
            .list
            .iter()
            .find(|t| t.status != Status::Stopped && t.pages.iter().any(|p| p == page))
            .map(|t| t.id.clone())
    }

    /// Change a task's state; returns the task as it was before when the
    /// task stops, so its tabs can be closed.
    pub fn act(&self, id: &str, action: Action) -> Result<Task, String> {
        let mut inner = self.0.lock().unwrap();
        let t = inner
            .list
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| format!("unknown browser task {id}"))?;
        if t.status == Status::Stopped {
            return Err(format!("browser task {id} is already stopped"));
        }
        t.status = match action {
            Action::TakeOver => Status::TakenOver,
            Action::HandBack => Status::Active,
            Action::Stop => Status::Stopped,
        };
        Ok(t.clone())
    }

    /// The tab a call may use. `task` names the caller's task; `page` a
    /// tab it asked for; `open` the tabs Chromium has, newest first.
    pub fn resolve(
        &self,
        task: Option<&str>,
        page: Option<&str>,
        open: &[String],
    ) -> Result<Option<String>, String> {
        let mut inner = self.0.lock().unwrap();
        match task {
            Some(id) => {
                let t = inner
                    .list
                    .iter_mut()
                    .find(|t| t.id == id)
                    .ok_or_else(|| format!("unknown browser task {id}"))?;
                match t.status {
                    Status::Stopped => return Err(format!("browser task {id} was stopped")),
                    Status::TakenOver => {
                        return Err(format!(
                            "the person took over browser task {id}; wait until they hand it back"
                        ));
                    }
                    Status::Active => {}
                }
                // Tabs closed since are no longer the task's.
                t.pages.retain(|p| open.contains(p));
                match page {
                    Some(p) if t.pages.iter().any(|q| q == p) => Ok(Some(p.to_string())),
                    Some(p) => Err(format!("tab {p} is not a tab of browser task {id}")),
                    None => t.pages.last().cloned().map(Some).ok_or_else(|| {
                        format!("browser task {id} has no open tab; stop it and start another")
                    }),
                }
            }
            None => {
                let held = |p: &str| {
                    inner
                        .list
                        .iter()
                        .find(|t| t.status != Status::Stopped && t.pages.iter().any(|q| q == p))
                        .map(|t| t.id.clone())
                };
                match page {
                    Some(p) => match held(p) {
                        Some(t) => Err(format!("tab {p} belongs to browser task {t}; pass task")),
                        None => Ok(Some(p.to_string())),
                    },
                    None if open.is_empty() => Ok(None),
                    None => open
                        .iter()
                        .find(|p| held(p).is_none())
                        .cloned()
                        .map(Some)
                        .ok_or_else(|| {
                            "every tab belongs to a browser task; pass task".to_string()
                        }),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(isolation: Isolation, context: Option<String>, page: String) -> Opened {
        Opened {
            isolation,
            context,
            profile: None,
            page,
        }
    }

    fn open(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn tasks_hold_their_tabs() {
        let ts = Tasks::default();
        let a = ts.add(
            "mail",
            opened(Isolation::IsolatedContext, Some("c1".into()), "P1".into()),
            None,
            1,
        );
        let b = ts.add(
            "shop",
            opened(Isolation::SharedProfile, None, "P2".into()),
            Some("bot"),
            2,
        );
        let all = open(&["P2", "P1", "P0"]);
        // A task gets its own tab, and only its own.
        assert_eq!(ts.resolve(Some(&a.id), None, &all), Ok(Some("P1".into())));
        assert!(ts.resolve(Some(&a.id), Some("P2"), &all).is_err());
        // Calls without a task leave tasks' tabs alone.
        assert_eq!(ts.resolve(None, None, &all), Ok(Some("P0".into())));
        assert!(
            ts.resolve(None, Some("P1"), &all)
                .unwrap_err()
                .contains(&a.id)
        );
        assert_eq!(ts.holder("P2"), Some(b.id.clone()));
        // Taking a task over pauses it; handing back resumes it.
        ts.act(&a.id, Action::TakeOver).unwrap();
        assert!(
            ts.resolve(Some(&a.id), None, &all)
                .unwrap_err()
                .contains("took over")
        );
        assert!(ts.resolve(None, Some("P1"), &all).is_err());
        ts.act(&a.id, Action::HandBack).unwrap();
        assert!(ts.resolve(Some(&a.id), None, &all).is_ok());
        // A stopped task lets go of its tabs.
        let gone = ts.act(&a.id, Action::Stop).unwrap();
        assert_eq!(gone.context.as_deref(), Some("c1"));
        assert!(
            ts.resolve(Some(&a.id), None, &all)
                .unwrap_err()
                .contains("stopped")
        );
        assert_eq!(ts.resolve(None, Some("P1"), &all), Ok(Some("P1".into())));
        assert!(ts.act(&a.id, Action::HandBack).is_err());
        assert_eq!(ts.open().len(), 1);
        assert_eq!(ts.profile_of(&b.id), Some(None));
        assert_eq!(ts.profile_of("tsk_99"), None);
        // A task whose tab was closed says so.
        assert!(ts.resolve(Some(&b.id), None, &open(&["P0"])).is_err());
        // With every tab held, a call without a task is refused.
        let c = ts.add(
            "x",
            opened(Isolation::SharedProfile, None, "P0".into()),
            None,
            3,
        );
        assert!(ts.resolve(None, None, &open(&["P0"])).is_err());
        assert_eq!(ts.resolve(None, None, &[]), Ok(None));
        let _ = c;
    }

    #[test]
    fn active_tasks_are_capped() {
        let ts = Tasks::default();
        for i in 0..MAX_ACTIVE {
            assert!(ts.check_room().is_ok());
            ts.add(
                "t",
                opened(Isolation::SharedProfile, None, format!("P{i}")),
                None,
                0,
            );
        }
        assert!(ts.check_room().is_err());
        ts.act("tsk_1", Action::Stop).unwrap();
        assert!(ts.check_room().is_ok());
    }
}
