## Context

`develop` has #363's pause (`POST /api/agent/pause`, `agentPaused`, a "Pause agent when I take over" dock setting) and #362's recorder (`record::Recorder`, `/api/actions`, `RECORD` defaulting to `agent`, the dock's Activity popover). The web client is two pages: `index.html` with `app.js`, which polls `/api/state` and sizes the desktop to its noVNC `<iframe>`, and noVNC's `vnc.html` inside that frame, where `vncd-hook.js` and the dock (`vncd-dock.js`) run next to the canvas.

## Goals / Non-Goals

**Goals:** a `MODE` that sets defaults for the person use and the agent use without overriding explicit settings; in the agent use, one state for who controls the desktop, taken over by using the desktop and handed back only from the UI; a top bar host pages turn on and trim; a `postMessage` interface; a recording dot that tells the truth.

**Non-Goals:** `MODE` switching `AGENT_API`; per-agent control; stopping an agent that holds the web password from sending `PUT /api/control` over HTTP (a courtesy between the person and their agent, not a security boundary; the bar shows the state); pausing the CDP Browser API; keeping the state across restarts.

## Decisions

- **`control::Mode { Person, Agent }` from `MODE`**, default `person`, an unknown value stops vncd. Its defaults live in two small functions next to it: `default_record()` (`off` for person, `agent` for agent) and `default_top_bar()` (`None` for person, `control,recording,activity` for agent). `Config` applies them only when `RECORD` or `TOP_BAR` is unset, so an explicit setting always wins. `Settings::default()` in `record.rs` keeps `agent` so its own tests do not change; `Config` overrides the mode when `RECORD` is unset.
- **Control exists only in `MODE=agent`.** `AppState` holds `Option<Control>`: `None` in person mode, so `/api/control` answers 404, `/api/state` reports `control: null`, and nothing is ever refused for it. Earlier drafts had a `CONTROL` variable and a `shared` mode; both were dropped because `MODE=person` already is "the person owns the desktop, agents may help".
- **One state, `by: agent | person`**, an `AtomicBool`. It replaces #363's pause entirely: no `/api/agent/pause`, no `agentPaused`. #363 is not released.
- **`PUT /api/control {"by": ...}`** uses the `/api/type` guard (served with `AGENT_API` off, `PUT` must be JSON and not cross-site; `GET` passes without a body). No MCP tool, so an agent that only speaks MCP can neither take control back nor see the endpoint.
- **423 "Taken over by the user"**, one constant, used by `/api/input`, agent `/api/type` and the MCP gate (input tools, `exec`, `write_file`, `clipboard_set`). The MCP text adds that the agent should take a screenshot and wait for the person to hand back.
- **Taking over happens in the page.** The dock module runs in the noVNC frame whether the dock or the bar shows. In `MODE=agent`, on the first trusted `pointerdown`, `wheel` or `keydown` on the desktop while the state is `agent`, it sends `PUT by=person`, with no prompt. A drag starts with a `pointerdown`; a pointer that only moves does not take over, so crossing the desktop to reach the bar does not. vncd also takes over when the page's input method bridge types (`/api/type` with `X-Vncd-Client: page`), in `MODE=agent` only.
- **Recording dot.** `/api/state` gets `recording` from `Recorder::recording()`, true while a window is open. The recorder calls a change callback when a window opens or closes; `AppState` sets it to its `notify` through a `Weak`, so the long poll and the dot follow.
- **The bar lives in the outer page.** `index.html` loads `vncd-bar.js` before `app.js`; the frame is shortened by the bar's height, so `app.js` sizes the desktop below it, and the outer page is the window a host page talks to. `app.js` hands every `/api/state` answer to the bar as a `vncd:state` event, so the bar has no poll of its own.
- **Bar items reuse the dock.** `activity` shows the last agent action and opens the dock's Activity popover; `clipboard` opens the dock's clipboard popover, through `vncdTogglePop(name)` in the same-origin frame. In bar mode the frame hides the dock and its handle and keeps the popovers, the agent pointer and the take over. `fullscreen` makes the outer page full screen; `logout` posts `/api/logout`.
- **Choosing items.** `?bar=` on the page URL wins, then `config.topBar`, which is `TOP_BAR` or the `MODE` default. The value lists item names separated by commas; unknown names are ignored; `all` is every item that applies; `none` shows neither bar nor dock. `control` applies only in `MODE=agent` and is dropped otherwise. Without any of these the dock shows. The outer page loads the frame with `vncd_bar=1` when a bar or `none` is chosen.
- **Tooltips.** Every bar item has a `title` saying what it shows or does, because the item names alone did not tell what each one is.
- **Compact in an iframe.** `window.top !== window` makes the bar 28 pixels high with shorter words; on its own page it is 40 pixels.
- **`postMessage`.** The outer page takes messages from `window.parent` only: `deskduet:takeover` and `deskduet:handback` (ignored in `MODE=person`) and `deskduet:get`. The answer, and every later change, is `{type:"deskduet:state", mode, by, recording, agentAction}`, posted to the origin of the parent's last message and never to `*`. With a web password the session cookie is `SameSite=Strict`, so only a same-site host can embed a logged-in DeskDuet at all.

## Risks / Trade-offs

- `RECORD` now defaults to `off` for a plain container, which #362 shipped as `agent` in `develop`; agent users set `MODE=agent` or `RECORD=agent`. The README says so.
- An agent with the web password can send `PUT /api/control {"by":"agent"}` over HTTP. The bar shows the state.
- A person using a plain VNC client on port 5900 does not take over; only the web page does.
