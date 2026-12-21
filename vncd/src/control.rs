//! `MODE`, and who controls the desktop in `MODE=agent`.
//!
//! `MODE` picks defaults for the two uses of DeskDuet; explicit settings
//! win. In `MODE=agent` the desktop is controlled by the agent or by the
//! person who took over. It starts as `agent`. The web page takes over as
//! soon as the person clicks, scrolls or types on the desktop; only the
//! page's "Hand back" gives control back. There is no MCP tool for either.

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

/// `MODE`: what the desktop is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// A desktop for a person: no take over, no top bar, no recording.
    Person,
    /// A desktop an agent drives while a person watches.
    Agent,
}

/// The top bar `MODE=agent` shows when `TOP_BAR` is unset.
pub const AGENT_TOP_BAR: &str = "control,recording,activity";

impl Mode {
    pub fn parse(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "person" => Ok(Mode::Person),
            "agent" => Ok(Mode::Agent),
            other => bail!("MODE must be person or agent, not {other:?}"),
        }
    }

    /// Recording when `RECORD` is unset.
    pub fn default_record(self) -> crate::record::Mode {
        match self {
            Mode::Person => crate::record::Mode::Off,
            Mode::Agent => crate::record::Mode::Agent,
        }
    }

    /// The top bar's items when `TOP_BAR` is unset; `None` keeps the dock.
    pub fn default_top_bar(self) -> Option<&'static str> {
        match self {
            Mode::Person => None,
            Mode::Agent => Some(AGENT_TOP_BAR),
        }
    }
}

/// The answer to agent input while the person has taken over.
pub const TAKEN_OVER: &str = "Taken over by the user";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum By {
    Agent,
    Person,
}

impl By {
    pub fn as_str(self) -> &'static str {
        match self {
            By::Agent => "agent",
            By::Person => "person",
        }
    }
}

/// Who controls the desktop; `agent` at start. Watchers see `true` while
/// the person has taken over.
pub struct Control {
    person: watch::Sender<bool>,
}

impl Default for Control {
    fn default() -> Self {
        Self {
            person: watch::Sender::new(false),
        }
    }
}

impl Control {
    pub fn by(&self) -> By {
        if self.taken_over() {
            By::Person
        } else {
            By::Agent
        }
    }

    /// The person took over: agent input is refused.
    pub fn taken_over(&self) -> bool {
        *self.person.borrow()
    }

    /// Follow the take over: `true` while the person has taken over.
    pub fn watch(&self) -> watch::Receiver<bool> {
        self.person.subscribe()
    }

    /// Set who controls the desktop; true when it changed.
    pub fn set(&self, by: By) -> bool {
        let person = by == By::Person;
        self.person
            .send_if_modified(|p| std::mem::replace(p, person) != person)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_and_their_defaults() {
        assert_eq!(Mode::parse("person").unwrap(), Mode::Person);
        assert_eq!(Mode::parse(" Agent ").unwrap(), Mode::Agent);
        let e = Mode::parse("shared").unwrap_err().to_string();
        assert!(e.contains("MODE"), "{e}");
        assert_eq!(Mode::Person.default_record(), crate::record::Mode::Off);
        assert_eq!(Mode::Agent.default_record(), crate::record::Mode::Agent);
        assert_eq!(Mode::Person.default_top_bar(), None);
        assert_eq!(
            Mode::Agent.default_top_bar(),
            Some("control,recording,activity")
        );
        assert_eq!(serde_json::to_string(&Mode::Agent).unwrap(), r#""agent""#);
    }

    #[test]
    fn starts_with_the_agent() {
        let c = Control::default();
        assert_eq!(c.by(), By::Agent);
        assert!(!c.taken_over());
    }

    #[test]
    fn take_over_and_hand_back() {
        let c = Control::default();
        assert!(c.set(By::Person));
        assert!(!c.set(By::Person), "already taken over");
        assert!(c.taken_over());
        assert_eq!(c.by(), By::Person);
        assert!(c.set(By::Agent));
        assert!(!c.set(By::Agent));
        assert_eq!(c.by(), By::Agent);
    }

    #[tokio::test]
    async fn watchers_see_changes_only() {
        let c = Control::default();
        let mut w = c.watch();
        assert!(!*w.borrow_and_update());
        c.set(By::Agent);
        assert!(!w.has_changed().unwrap(), "no change, no wake up");
        c.set(By::Person);
        assert!(w.has_changed().unwrap());
        assert!(*w.borrow_and_update());
    }

    #[test]
    fn names() {
        assert_eq!(serde_json::to_string(&By::Person).unwrap(), r#""person""#);
        assert_eq!(serde_json::from_str::<By>(r#""agent""#).unwrap(), By::Agent);
        assert!(serde_json::from_str::<By>(r#""shared""#).is_err());
        assert_eq!(By::Person.as_str(), "person");
    }
}
