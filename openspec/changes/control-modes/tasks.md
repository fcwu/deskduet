## 1. Backend

- [x] 1.1 Tests: `MODE` parsing and its defaults; explicit `RECORD` and `TOP_BAR` win; `/api/control` 404 in person mode, GET/PUT, guard and password in agent mode; 423 "Taken over by the user" for `/api/input`, agent `/api/type`, MCP input tools, `exec`, `write_file`, `clipboard_set`; reads still work; the page's `/api/type` takes over in agent mode only; hand back; `/api/state` reports `config.mode`, `control`, `recording`, `config.topBar`; changes end the long poll; `/api/agent/pause` is gone; no MCP tool
- [x] 1.2 `control.rs`: `Mode` and its defaults, `By`, `Control`, `TAKEN_OVER`
- [x] 1.3 Drop the pause: `activity.rs`, `state.rs`, `web.rs`, `mcp.rs`
- [x] 1.4 `record.rs`: `recording()` and a change callback; `config.rs` applies the `RECORD` default from `MODE`
- [x] 1.5 `cargo fmt`, `clippy -D warnings`, `cargo test`, as root and as `--user 1000:1000`

## 2. Web client

- [x] 2.1 `vncd-bar.js`: items, `all`, `none`, `control` only in agent mode, tooltips, compact, `postMessage`
- [x] 2.2 `app.js`: hand states to the bar, `vncd_bar=1` for the frame
- [x] 2.3 `vncd-dock.js`: in agent mode take over on click, drag, scroll or type and show Take over / Hand back; in person mode neither; drop the take over setting; bar mode hides the dock but keeps its popovers

## 3. Docs and check

- [x] 3.1 README.md and README.zh-TW.md: `MODE` near `AGENT_API`, taking over, a table of bar items, an `<iframe>` example, `RECORD` default
- [x] 3.2 xfce4 image, both modes: person with no bar and no control buttons; agent with the bar, taken over by a click on the desktop, handed back; person with `?bar=all`; embedded

## 4. Walkthrough fixes

- [x] 4.1 Activity panel: Off / Agent / All labels with tooltips; 20 records; opens and stays at the newest; pictures in a lightbox in the page
- [x] 4.2 Bar items `keys`, `resize`, `settings`, in `all`, with tooltips
- [x] 4.3 Agent pointer only while the agent is in control
- [x] 4.4 `exec`, `write_file`, `clipboard_set` set `agentAction` without their content; test
- [x] 4.5 README: the bar items, any key including a lone modifier takes over, All is `RECORD=all`
- [x] 4.6 Tests as root and uid 1000; xfce4 check of the bar items, the pointer, the panel and the lightbox

## 5. Second walkthrough fixes

- [x] 5.1 Bar popovers under their own buttons, kept inside the page; dock popovers unchanged
- [x] 5.2 `wait` `until` `idle` with `change_first`: tests in `wait.rs`; MCP `wait` and `exec` descriptions; README
- [x] 5.3 Tests as root and uid 1000; xfce4 check of the keys and settings popovers, and of `exec` `xdg-open` followed by `wait` with `change_first`
