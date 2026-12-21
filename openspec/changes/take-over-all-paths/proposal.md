## Why

In `MODE=agent` a take over refuses desktop input and the MCP tools that change the desktop, but the Browser API keeps working and a command the agent started with `exec` keeps running. The person thinks they have the desktop to themselves while the agent can still click, type and read pages in the same Chromium over CDP, or keep a script running. An agent misled by a web page would look for exactly that way around a take over.

## What Changes

- In `MODE=agent`, while the person has taken over:
  - Browser API requests (`/api/browser`, `/json`, `/devtools`) are refused with 423, WebSocket upgrades too.
  - Browser API WebSockets that are open when the person takes over are closed.
  - A command that `exec` is running when the person takes over is killed with its process group, and the tool returns `Taken over by the user`.
- There is no setting to turn this off: a way to keep the Browser API or a command going through a take over is the way around it that a misled agent would use.
- README lists every way an agent can change the desktop and what a take over stops.

## Capabilities

### Modified Capabilities
- `web-gateway`: the control state also covers the Browser API and running `exec` commands; with no setting to turn it off.

## Impact

- `vncd/src/control.rs`: the control state can be watched.
- `vncd/src/browser.rs`, `vncd/src/web.rs`: refuse and close Browser API connections.
- `vncd/src/exec.rs`, `vncd/src/mcp.rs`: stop a running command.
- README, README.zh-TW.
- Agents using Playwright MCP or agent-browser lose their CDP connection on a take over and must reconnect after the hand back. Programs that a command left running in the background with `setsid` or `nohup` are outside its process group and keep running.
