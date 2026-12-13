## Why

DeskDuet has two uses: a desktop for a person, and a desktop that an AI agent drives while a person watches. Issue #361 asks for a `MODE` that picks sensible defaults for each, and, for the agent use, one clear answer to "who is driving right now": the person takes over just by using the desktop and hands back from a top bar that pages embedding DeskDuet can turn on and trim. #363's pause already stops agent input; it becomes that state instead of a second one.

## What Changes

- **`MODE=person|agent`, default `person`.** It picks defaults only; explicit settings win, and it does not touch `AGENT_API`.

  | | `MODE=person` | `MODE=agent` |
  |---|---|---|
  | Control | no take over or hand back | take over and hand back |
  | Top bar | none; the dock as today | `control,recording,activity` |
  | Recording when `RECORD` is unset | `off` | `agent` |

- **Control in `MODE=agent`:** one state, `agent` or `person`, starting as `agent`. The page takes over with `PUT /api/control {"by":"person"}` as soon as the person clicks, drags, scrolls or types on the desktop; typing through the page's input method bridge takes over in vncd too. Agent input (`/api/input`, agent `/api/type`, MCP `click`, `move`, `drag`, `scroll`, `key`, `type`, `exec`, `write_file`, `clipboard_set`) then answers `423 Locked` "Taken over by the user", a tool error over MCP; screenshots, `wait` and reads keep working. Only "Hand back" in the bar or the dock sends `{"by":"agent"}`. `GET /api/control` and `/api/state` report the state; no MCP tool touches it.
- **In `MODE=person` the state does not exist:** `/api/control` answers 404 and agent input is never refused for it.
- **BREAKING (unreleased):** #363's pause is removed: `POST /api/agent/pause`, `agentPaused` and the dock setting "Pause agent when I take over" go away; Pause is "Take over" and Resume is "Hand back", in `MODE=agent` only.
- **Recording default depends on `MODE`** when `RECORD` is unset. `/api/state` reports `recording`, true while a recording window is open, and a window opening or closing ends the long poll.
- **Top bar** with the items `control` (only in `MODE=agent`), `recording`, `activity`, `clipboard`, `fullscreen`, `logout`. `?bar=` on the URL, then `TOP_BAR`, then the `MODE` default pick them; `all` shows every item that applies, `none` shows neither bar nor dock. Each item has a tooltip. Inside an `<iframe>` the bar is compact, and in `MODE=agent` the host page can send `takeover` and `handback` with `postMessage` and receives state changes.

## Capabilities

### New Capabilities

### Modified Capabilities
- `web-gateway`: `MODE`, the control state and its API replacing the agent pause, recording in the state API, the top bar and its `postMessage` interface.

## Impact

- `vncd/src/control.rs` (new), `vncd/src/config.rs`, `vncd/src/activity.rs`, `vncd/src/state.rs`, `vncd/src/web.rs`, `vncd/src/mcp.rs`, `vncd/src/record.rs` (recording state and change callback).
- `frontend/index.html`, `frontend/static/app.js`, `frontend/static/vncd-bar.js` (new), `frontend/static/vncd-dock.js`.
- README.md and README.zh-TW.md: `MODE` next to `AGENT_API`, taking over, a table of bar items, an `<iframe>` example; the pause text is replaced. `RECORD`'s default now depends on `MODE`.
