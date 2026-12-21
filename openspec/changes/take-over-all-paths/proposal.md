## Why

In `MODE=agent` a take over refuses desktop input and the MCP tools that change the desktop, but the Browser API keeps working and a command the agent started with `exec` keeps running. The person thinks they have the desktop to themselves while the agent can still click, type and read pages in the same Chromium over CDP, or keep a script running. An agent misled by a web page would look for exactly that way around a take over.

## What Changes

- New setting `TAKE_OVER_STRICT`, on unless set false. It matters only in `MODE=agent`.
- With it on, while the person has taken over:
  - Browser API requests (`/api/browser`, `/json`, `/devtools`) are refused with 423, WebSocket upgrades too.
  - Browser API WebSockets that are open when the person takes over are closed.
  - A command that `exec` is running when the person takes over is killed with its process group, and the tool returns `Taken over by the user`.
- With it off the Browser API and running commands behave as before; the top bar and the dock say that the Browser API keeps working while taken over.
- `/api/state` reports the setting as `config.takeOverStrict`.
- README lists every way an agent can change the desktop and what a take over stops.

## Capabilities

### Modified Capabilities
- `web-gateway`: the control state also covers the Browser API and running `exec` commands; the web client tells the person when it does not.

## Impact

- `vncd/src/config.rs`: `TAKE_OVER_STRICT`.
- `vncd/src/control.rs`: the control state can be watched.
- `vncd/src/browser.rs`, `vncd/src/web.rs`: refuse and close Browser API connections.
- `vncd/src/exec.rs`, `vncd/src/mcp.rs`: stop a running command.
- `vncd/src/state.rs`: `config.takeOverStrict`.
- `frontend/static/vncd-bar.js`, `frontend/static/vncd-dock.js`: the warning when the setting is off.
- README, README.zh-TW.
- Agents using Playwright MCP or agent-browser lose their CDP connection on a take over and must reconnect after the hand back. Programs that a command left running in the background with `setsid` or `nohup` are outside its process group and keep running.
