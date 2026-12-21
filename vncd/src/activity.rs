//! What the agents did last, for the web client's "Agent working" line and
//! pointer. Who controls the desktop is in `control.rs`.

use std::sync::Mutex;
use std::time::Instant;

use serde::Serialize;

use crate::agent::{Action, Button};

/// Longest key chord kept in a summary.
const MAX_KEYS_CHARS: usize = 40;
/// Longest file name kept in a summary.
const MAX_NAME_CHARS: usize = 40;

/// One request's worth of agent input, as the web client shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// The last action in words. Typed text is counted, never shown.
    pub text: String,
    /// Where the request left the pointer, when it moved it.
    pub pointer: Option<(i64, i64)>,
    /// The request pressed a mouse button.
    pub click: bool,
}

/// The last agent action in `/api/state`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentAction {
    pub seq: u64,
    pub text: String,
    pub x: Option<i64>,
    pub y: Option<i64>,
    pub click: bool,
    pub ago_ms: u64,
}

fn at(x: Option<i64>, y: Option<i64>) -> String {
    match (x, y) {
        (Some(x), Some(y)) => format!(" at {x}, {y}"),
        _ => String::new(),
    }
}

fn button_name(b: Button) -> &'static str {
    match b {
        Button::Left => "left",
        Button::Middle => "middle",
        Button::Right => "right",
    }
}

fn words(action: &Action) -> String {
    match action {
        Action::Move { x, y } => format!("Moved to {x}, {y}"),
        Action::Click {
            x,
            y,
            button,
            count,
        } => {
            let n = count.unwrap_or(1);
            let what = match (button, n) {
                (Button::Left, 2) => "Double-clicked".to_string(),
                (Button::Left, 1) => "Clicked".to_string(),
                (b, 1) => format!("{}-clicked", capitalize(button_name(*b))),
                (b, n) => format!("{}-clicked {n} times", capitalize(button_name(*b))),
            };
            what + &at(*x, *y)
        }
        Action::Down { button } => format!("Pressed the {} button", button_name(*button)),
        Action::Up { button } => format!("Released the {} button", button_name(*button)),
        Action::Drag { from, to, .. } => format!(
            "Dragged from {}, {} to {}, {}",
            from[0], from[1], to[0], to[1]
        ),
        Action::Scroll { x, y, dx, dy } => {
            let way = match (dx.signum(), dy.signum()) {
                (_, 1) => "Scrolled down",
                (_, -1) => "Scrolled up",
                (1, _) => "Scrolled right",
                (-1, _) => "Scrolled left",
                _ => "Scrolled",
            };
            way.to_string() + &at(*x, *y)
        }
        Action::Key { keys } => {
            let mut k: String = keys.chars().take(MAX_KEYS_CHARS).collect();
            if keys.chars().count() > MAX_KEYS_CHARS {
                k.push('…');
            }
            format!("Pressed {k}")
        }
        Action::Type { text } => match text.chars().count() {
            1 => "Typed 1 character".into(),
            n => format!("Typed {n} characters"),
        },
        Action::Wait { ms } => format!("Waited {ms} ms"),
    }
}

fn cut(s: &str, max: usize) -> String {
    let mut c: String = s.chars().take(max).collect();
    if s.chars().count() > max {
        c.push('…');
    }
    c
}

/// The last action for an MCP tool that changes the desktop without
/// input: `exec`, `write_file` and `clipboard_set`. The command, the
/// file's content and the clipboard text are never shown; a file shows
/// its name only. `None` for other tools.
pub fn tool_words(name: &str, args: &serde_json::Value) -> Option<String> {
    match name {
        "exec" => Some("Ran a command".into()),
        "clipboard_set" => Some("Set the clipboard".into()),
        "browser_click_ref" => Some("Clicked in the browser".into()),
        "browser_fill_ref" => Some("Filled a field in the browser".into()),
        "browser_run" => Some("Ran browser steps".into()),
        "browser_task_start" => Some("Opened a browser task".into()),
        "browser_task_stop" => Some("Closed a browser task".into()),
        "write_file" => {
            let path = args.get("path").and_then(|p| p.as_str()).unwrap_or("");
            let file = path.trim_end_matches('/').rsplit('/').next().unwrap_or("");
            Some(if file.is_empty() {
                "Wrote a file".into()
            } else {
                format!("Wrote {}", cut(file, MAX_NAME_CHARS))
            })
        }
        _ => None,
    }
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// Summarize a request: the last action that is not a wait, where the
/// pointer ended up and whether a button was pressed. `None` for no actions.
pub fn describe(actions: &[Action]) -> Option<Summary> {
    let last = actions
        .iter()
        .rev()
        .find(|a| !matches!(a, Action::Wait { .. }))
        .or(actions.last())?;
    let mut pointer = None;
    let mut click = false;
    for a in actions {
        match a {
            Action::Move { x, y } => pointer = Some((*x, *y)),
            Action::Click { x, y, .. } => {
                click = true;
                if let (Some(x), Some(y)) = (x, y) {
                    pointer = Some((*x, *y));
                }
            }
            Action::Down { .. } => click = true,
            Action::Drag { to, .. } => {
                click = true;
                pointer = Some((to[0], to[1]));
            }
            Action::Scroll {
                x: Some(x),
                y: Some(y),
                ..
            } => pointer = Some((*x, *y)),
            _ => {}
        }
    }
    Some(Summary {
        text: words(last),
        pointer,
        click,
    })
}

#[derive(Default)]
struct Last {
    seq: u64,
    pointer: Option<(i64, i64)>,
    action: Option<(Summary, Instant)>,
}

/// Shared by every agent: one last action.
#[derive(Default)]
pub struct Activity {
    last: Mutex<Last>,
}

impl Activity {
    /// Note a request that ran; true when it held any action.
    pub fn record(&self, actions: &[Action]) -> bool {
        let Some(s) = describe(actions) else {
            return false;
        };
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        last.seq += 1;
        if s.pointer.is_some() {
            last.pointer = s.pointer;
        }
        last.action = Some((s, Instant::now()));
        true
    }

    /// Note an action that is not input, such as a command the agent ran.
    pub fn note(&self, text: String) {
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        last.seq += 1;
        let s = Summary {
            text,
            pointer: None,
            click: false,
        };
        last.action = Some((s, Instant::now()));
    }

    pub fn last(&self) -> Option<AgentAction> {
        let last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        let (s, when) = last.action.as_ref()?;
        Some(AgentAction {
            seq: last.seq,
            text: s.text.clone(),
            x: last.pointer.map(|p| p.0),
            y: last.pointer.map(|p| p.1),
            click: s.click,
            ago_ms: when.elapsed().as_millis() as u64,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Vec<Action> {
        serde_json::from_str(json).unwrap()
    }

    fn text(json: &str) -> String {
        describe(&parse(json)).unwrap().text
    }

    #[test]
    fn words_for_each_action() {
        assert_eq!(text(r#"[{"type":"move","x":1,"y":2}]"#), "Moved to 1, 2");
        assert_eq!(text(r#"[{"type":"click","x":5,"y":6}]"#), "Clicked at 5, 6");
        assert_eq!(text(r#"[{"type":"click"}]"#), "Clicked");
        assert_eq!(
            text(r#"[{"type":"click","x":5,"y":6,"count":2}]"#),
            "Double-clicked at 5, 6"
        );
        assert_eq!(
            text(r#"[{"type":"click","button":"right"}]"#),
            "Right-clicked"
        );
        assert_eq!(
            text(r#"[{"type":"click","button":"middle","count":3}]"#),
            "Middle-clicked 3 times"
        );
        assert_eq!(text(r#"[{"type":"down"}]"#), "Pressed the left button");
        assert_eq!(
            text(r#"[{"type":"up","button":"right"}]"#),
            "Released the right button"
        );
        assert_eq!(
            text(r#"[{"type":"drag","from":[1,2],"to":[3,4]}]"#),
            "Dragged from 1, 2 to 3, 4"
        );
        assert_eq!(
            text(r#"[{"type":"scroll","x":9,"y":8,"dy":3}]"#),
            "Scrolled down at 9, 8"
        );
        assert_eq!(text(r#"[{"type":"scroll","dx":-1}]"#), "Scrolled left");
        assert_eq!(
            text(r#"[{"type":"key","keys":"ctrl+shift+t"}]"#),
            "Pressed ctrl+shift+t"
        );
        assert_eq!(
            text(r#"[{"type":"type","text":"中"}]"#),
            "Typed 1 character"
        );
        assert_eq!(text(r#"[{"type":"wait","ms":100}]"#), "Waited 100 ms");
    }

    #[test]
    fn typed_text_is_never_shown() {
        let s = text(r#"[{"type":"type","text":"hunter2"}]"#);
        assert_eq!(s, "Typed 7 characters");
        assert!(!s.contains("hunter2"));
    }

    #[test]
    fn last_action_pointer_and_click() {
        let s = describe(&parse(
            r#"[{"type":"click","x":5,"y":6},{"type":"type","text":"ab"},{"type":"wait","ms":10}]"#,
        ))
        .unwrap();
        assert_eq!(s.text, "Typed 2 characters");
        assert_eq!(s.pointer, Some((5, 6)));
        assert!(s.click);
        let s = describe(&parse(r#"[{"type":"key","keys":"Return"}]"#)).unwrap();
        assert_eq!((s.pointer, s.click), (None, false));
        let s = describe(&parse(r#"[{"type":"drag","from":[1,2],"to":[3,4]}]"#)).unwrap();
        assert_eq!((s.pointer, s.click), (Some((3, 4)), true));
        assert_eq!(describe(&[]), None);
    }

    #[test]
    fn tools_in_words() {
        let j = |s: &str| serde_json::from_str::<serde_json::Value>(s).unwrap();
        assert_eq!(
            tool_words("exec", &j(r#"{"command":"cat secret"}"#)).unwrap(),
            "Ran a command"
        );
        assert_eq!(
            tool_words(
                "write_file",
                &j(r#"{"path":"docs/notes.txt","content":"x"}"#)
            )
            .unwrap(),
            "Wrote notes.txt"
        );
        assert_eq!(tool_words("write_file", &j("{}")).unwrap(), "Wrote a file");
        assert_eq!(
            tool_words("clipboard_set", &j(r#"{"text":"hunter2"}"#)).unwrap(),
            "Set the clipboard"
        );
        assert_eq!(tool_words("read_file", &j("{}")), None);
    }

    #[test]
    fn a_note_keeps_the_pointer() {
        let a = Activity::default();
        assert!(a.record(&parse(r#"[{"type":"click","x":1,"y":2}]"#)));
        a.note("Ran a command".into());
        let l = a.last().unwrap();
        assert_eq!((l.seq, l.x, l.y, l.click), (2, Some(1), Some(2), false));
        assert_eq!(l.text, "Ran a command");
    }

    #[test]
    fn activity_keeps_the_pointer() {
        let a = Activity::default();
        assert_eq!(a.last(), None);
        assert!(!a.record(&[]));
        assert!(a.record(&parse(r#"[{"type":"move","x":10,"y":20}]"#)));
        assert!(a.record(&parse(r#"[{"type":"key","keys":"a"}]"#)));
        let l = a.last().unwrap();
        assert_eq!((l.seq, l.x, l.y, l.click), (2, Some(10), Some(20), false));
        assert_eq!(l.text, "Pressed a");
    }
}
