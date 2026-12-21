//! Observations: the screens an agent saw, so that input aimed at a
//! screen that has changed since is refused instead of landing on
//! whatever is there now.
//!
//! Every screenshot handed to an agent is kept as an observation with an
//! id. Input is bound to one: the id the agent names, or else the latest.
//! Before the input runs, the screen is compared with the observation
//! around every point the input aims at, and the active window with the
//! one it had. A take over or hand back makes every observation stale.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use anyhow::{Result, bail};
use serde::Serialize;

use crate::agent::{Action, Agent, Window, WindowList};
use crate::settle::{Region, Thumb};

/// Observations kept for agents that name one.
pub const KEEP: usize = 32;
/// Side of the square around a target point that must look the same, in
/// screen pixels.
pub const TARGET: u32 = 48;
pub const PREFIX: &str = "obs_";

/// `OBSERVATION_CHECK`: how input is checked against what the agent saw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Check {
    /// Input is never checked.
    Off,
    /// Input is checked against the observation it names, or the latest;
    /// input before any screenshot runs unchecked.
    Implicit,
    /// Like `Implicit`, but input that aims at the screen before any
    /// screenshot is refused.
    Strict,
}

impl Check {
    pub fn parse(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "off" => Ok(Check::Off),
            "implicit" => Ok(Check::Implicit),
            "strict" => Ok(Check::Strict),
            other => bail!("OBSERVATION_CHECK must be off, implicit or strict, not {other:?}"),
        }
    }
}

/// What an agent saw.
#[derive(Debug)]
pub struct Observation {
    pub id: String,
    thumb: Thumb,
    active: Option<Window>,
    epoch: u64,
}

/// Why input was refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Stale {
    pub observation_id: Option<String>,
    pub reason: String,
}

impl Stale {
    fn new(obs: Option<&Observation>, reason: impl Into<String>) -> Self {
        Self {
            observation_id: obs.map(|o| o.id.clone()),
            reason: reason.into(),
        }
    }

    /// The message for the agent.
    pub fn message(&self) -> String {
        format!(
            "Stale observation: {}. Take a screenshot and try again.",
            self.reason
        )
    }
}

#[derive(Default)]
struct Inner {
    next: u64,
    /// Bumped on every take over and hand back.
    epoch: u64,
    kept: VecDeque<Arc<Observation>>,
}

#[derive(Default)]
pub struct Observations(Mutex<Inner>);

impl Observations {
    /// Keep what an agent was shown; returns its id.
    pub fn record(&self, thumb: Thumb, windows: Option<&WindowList>) -> String {
        let mut inner = self.0.lock().unwrap();
        inner.next += 1;
        let obs = Arc::new(Observation {
            id: format!("{PREFIX}{}", inner.next),
            thumb,
            active: windows.and_then(active_window).cloned(),
            epoch: inner.epoch,
        });
        let id = obs.id.clone();
        inner.kept.push_back(obs);
        while inner.kept.len() > KEEP {
            inner.kept.pop_front();
        }
        id
    }

    /// The control changed hands: everything seen before is stale.
    pub fn invalidate(&self) {
        self.0.lock().unwrap().epoch += 1;
    }

    /// The observation input is bound to under `check`: the one `id`
    /// names, or else the latest. `Ok(None)` when input runs unchecked.
    pub fn bound(
        &self,
        check: Check,
        id: Option<&str>,
        actions: &[Action],
    ) -> Result<Option<Arc<Observation>>, Stale> {
        if check == Check::Off || !actions.iter().any(aims) {
            return Ok(None);
        }
        let inner = self.0.lock().unwrap();
        let obs = match id {
            Some(id) => match inner.kept.iter().find(|o| o.id == id) {
                Some(o) => o.clone(),
                None => {
                    return Err(Stale {
                        observation_id: Some(id.to_string()),
                        reason: "the observation is unknown or too old".into(),
                    });
                }
            },
            None => match inner.kept.back() {
                Some(o) => o.clone(),
                None if check == Check::Strict => {
                    return Err(Stale::new(None, "no screenshot was taken yet"));
                }
                None => return Ok(None),
            },
        };
        if obs.epoch != inner.epoch {
            return Err(Stale::new(
                Some(&obs),
                "the person took over or handed back since then",
            ));
        }
        Ok(Some(obs))
    }
}

fn active_window(w: &WindowList) -> Option<&Window> {
    let id = w.active?;
    w.windows.iter().find(|w| w.id == id)
}

/// Whether an action depends on what is on the screen.
fn aims(a: &Action) -> bool {
    !matches!(a, Action::Wait { .. })
}

/// The screen points an action aims at, as pairs.
pub fn points(a: &Action) -> Vec<[i64; 2]> {
    targets(a).into_iter().map(|(x, y)| [x, y]).collect()
}

/// The screen points an action aims at.
fn targets(a: &Action) -> Vec<(i64, i64)> {
    match a {
        Action::Move { x, y } => vec![(*x, *y)],
        Action::Click {
            x: Some(x),
            y: Some(y),
            ..
        }
        | Action::Scroll {
            x: Some(x),
            y: Some(y),
            ..
        } => vec![(*x, *y)],
        Action::Drag { from, to, .. } => vec![(from[0], from[1]), (to[0], to[1])],
        _ => vec![],
    }
}

fn around(x: i64, y: i64) -> Region {
    let half = i64::from(TARGET / 2);
    Region {
        x: (x - half).max(0) as u32,
        y: (y - half).max(0) as u32,
        width: TARGET,
        height: TARGET,
    }
}

/// Whether the screen now still matches `obs` where `actions` aim. Every
/// action of a list is checked against the screen before the first runs.
pub fn check(
    obs: &Observation,
    now: &Thumb,
    windows: Option<&WindowList>,
    actions: &[Action],
) -> Result<(), Stale> {
    if (obs.thumb.width, obs.thumb.height) != (now.width, now.height) {
        return Err(Stale::new(Some(obs), "the screen size changed"));
    }
    let active = windows.and_then(active_window);
    if let (Some(then), Some(now)) = (&obs.active, active) {
        if then.id != now.id {
            return Err(Stale::new(
                Some(obs),
                format!(
                    "the active window changed from {:?} to {:?}",
                    then.title, now.title
                ),
            ));
        }
        let geometry = |w: &Window| (w.x, w.y, w.width, w.height);
        if geometry(then) != geometry(now) {
            return Err(Stale::new(
                Some(obs),
                format!("the window {:?} moved or changed size", now.title),
            ));
        }
    } else if obs.active.is_some() != active.is_some() {
        return Err(Stale::new(Some(obs), "the active window changed"));
    }
    for (x, y) in actions.iter().flat_map(targets) {
        if obs.thumb.differs(now, Some(around(x, y))) {
            return Err(Stale::new(
                Some(obs),
                format!("the screen changed near ({x}, {y})"),
            ));
        }
    }
    Ok(())
}

/// Look at the screen now and [`check`] it. Blocks.
pub fn preflight(
    agent: &dyn Agent,
    obs: &Observation,
    actions: &[Action],
) -> Result<Result<(), Stale>> {
    let p = agent.picture()?;
    let now = Thumb::from_rgb(&p.rgb, p.width, p.height);
    let windows = agent.windows().ok();
    Ok(check(obs, &now, windows.as_ref(), actions))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::Button;

    const W: u32 = 320;
    const H: u32 = 200;

    /// A gray screen with a white `w`x`h` box at (`x`, `y`).
    fn screen(boxes: &[(u32, u32, u32, u32)]) -> Thumb {
        let mut rgb = vec![60u8; (W * H * 3) as usize];
        for &(bx, by, bw, bh) in boxes {
            for y in by..(by + bh).min(H) {
                for x in bx..(bx + bw).min(W) {
                    let i = ((y * W + x) * 3) as usize;
                    rgb[i..i + 3].copy_from_slice(&[255, 255, 255]);
                }
            }
        }
        Thumb::from_rgb(&rgb, W, H)
    }

    fn win(id: u32, title: &str, x: i32) -> Window {
        Window {
            id,
            title: title.into(),
            class: "c".into(),
            x: Some(x),
            y: Some(0),
            width: Some(100),
            height: Some(100),
        }
    }

    fn list(active: Window) -> WindowList {
        WindowList {
            active: Some(active.id),
            windows: vec![active],
        }
    }

    fn click(x: i64, y: i64) -> Action {
        Action::Click {
            x: Some(x),
            y: Some(y),
            button: Button::Left,
            count: None,
        }
    }

    #[test]
    fn modes() {
        assert_eq!(Check::parse(" Strict").unwrap(), Check::Strict);
        assert_eq!(Check::parse("off").unwrap(), Check::Off);
        assert!(Check::parse("sometimes").is_err());
    }

    #[test]
    fn a_dialog_under_the_click_is_stale() {
        let o = Observations::default();
        let id = o.record(screen(&[]), Some(&list(win(1, "editor", 0))));
        let obs = o
            .bound(Check::Implicit, None, &[click(100, 100)])
            .unwrap()
            .unwrap();
        assert_eq!(obs.id, id);
        let same = screen(&[]);
        let w = list(win(1, "editor", 0));
        assert!(check(&obs, &same, Some(&w), &[click(100, 100)]).is_ok());
        let dialog = screen(&[(80, 80, 60, 40)]);
        let e = check(&obs, &dialog, Some(&w), &[click(100, 100)]).unwrap_err();
        assert!(e.reason.contains("near (100, 100)"), "{e:?}");
        assert_eq!(e.observation_id.as_deref(), Some(id.as_str()));
        // A change far from the click does not count.
        let far = screen(&[(260, 150, 40, 40)]);
        assert!(check(&obs, &far, Some(&w), &[click(20, 20)]).is_ok());
    }

    #[test]
    fn drag_checks_both_ends() {
        let o = Observations::default();
        o.record(screen(&[]), None);
        let obs = o
            .bound(Check::Implicit, None, &[click(0, 0)])
            .unwrap()
            .unwrap();
        let drag = Action::Drag {
            from: [20, 20],
            to: [200, 150],
            button: Button::Left,
        };
        let changed = screen(&[(190, 140, 30, 30)]);
        assert!(check(&obs, &changed, None, std::slice::from_ref(&drag)).is_err());
    }

    #[test]
    fn focus_and_geometry() {
        let o = Observations::default();
        o.record(screen(&[]), Some(&list(win(1, "editor", 0))));
        let obs = o
            .bound(Check::Implicit, None, &[click(0, 0)])
            .unwrap()
            .unwrap();
        let typing = [Action::Type { text: "hi".into() }];
        let other = list(win(2, "terminal", 0));
        let e = check(&obs, &screen(&[]), Some(&other), &typing).unwrap_err();
        assert!(e.reason.contains("\"editor\" to \"terminal\""), "{e:?}");
        let moved = list(win(1, "editor", 50));
        assert!(check(&obs, &screen(&[]), Some(&moved), &typing).is_err());
        assert!(
            check(
                &obs,
                &screen(&[]),
                Some(&list(win(1, "editor", 0))),
                &typing
            )
            .is_ok()
        );
    }

    #[test]
    fn size_change_is_stale() {
        let o = Observations::default();
        o.record(screen(&[]), None);
        let obs = o
            .bound(Check::Implicit, None, &[click(0, 0)])
            .unwrap()
            .unwrap();
        let other = Thumb::from_rgb(&vec![60u8; 100 * 100 * 3], 100, 100);
        assert!(check(&obs, &other, None, &[click(0, 0)]).is_err());
    }

    #[test]
    fn binding_rules() {
        let o = Observations::default();
        let a = [click(1, 1)];
        // Nothing seen yet.
        assert!(o.bound(Check::Implicit, None, &a).unwrap().is_none());
        let e = o.bound(Check::Strict, None, &a).unwrap_err();
        assert!(e.reason.contains("no screenshot"));
        assert!(o.bound(Check::Off, None, &a).unwrap().is_none());
        // Waiting alone needs nothing.
        let wait = [Action::Wait { ms: 10 }];
        assert!(o.bound(Check::Strict, None, &wait).unwrap().is_none());

        let first = o.record(screen(&[]), None);
        let second = o.record(screen(&[]), None);
        assert_eq!(
            o.bound(Check::Implicit, None, &a).unwrap().unwrap().id,
            second
        );
        assert_eq!(
            o.bound(Check::Implicit, Some(&first), &a)
                .unwrap()
                .unwrap()
                .id,
            first
        );
        assert!(o.bound(Check::Implicit, Some("obs_999"), &a).is_err());
        o.invalidate();
        let e = o.bound(Check::Implicit, None, &a).unwrap_err();
        assert!(e.reason.contains("took over"), "{e:?}");
        let third = o.record(screen(&[]), None);
        assert_eq!(
            o.bound(Check::Implicit, None, &a).unwrap().unwrap().id,
            third
        );
    }

    #[test]
    fn keeps_a_bounded_number() {
        let o = Observations::default();
        let first = o.record(screen(&[]), None);
        for _ in 0..KEEP {
            o.record(screen(&[]), None);
        }
        assert!(
            o.bound(Check::Implicit, Some(&first), &[click(0, 0)])
                .is_err()
        );
    }
}
