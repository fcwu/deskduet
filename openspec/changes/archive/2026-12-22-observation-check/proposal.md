## Why

An agent takes a screenshot, thinks for a few seconds, then clicks at coordinates from that screenshot. In those seconds a dialog can open under the point, a window can move or the person can switch windows, and the click lands on whatever is there now. `wait` helps an agent see that the screen settled, but nothing ties the click to the screen the agent decided on.

## What Changes

- Every screenshot an agent is shown (MCP `screenshot`, `GET /api/screenshot`, `wait` with `screenshot: true`) is kept as an observation with an id: `obs_N`. The 32 newest are kept.
- Input is bound to an observation: the one its optional `observation_id` names, or else the latest. Before it runs, vncd compares the screen now with the observation in a 48x48 square around every point the input aims at, and the active window and its geometry with the ones it had. If they differ, or the person took over or handed back since, the input is refused as a stale observation and nothing runs.
- New setting `OBSERVATION_CHECK`: `off`, `implicit` (input before any screenshot runs unchecked) or `strict` (input before any screenshot is refused). `implicit` with `MODE=agent`, `off` otherwise.
- MCP input tools accept `observation_id`; a refusal is a tool error starting `Stale observation` with `structuredContent.error` `stale_observation`. `POST /api/input` accepts `observation_id` and answers 409.

## Capabilities

### Modified Capabilities
- `web-gateway`: screenshots carry an observation id and input aimed at a changed screen is refused.

## Impact

- New `vncd/src/observe.rs`; `config.rs`, `state.rs`, `mcp.rs`, `web.rs`, `wait.rs`, `agent.rs`.
- Each checked input reads the screen and the window list once more before it runs.
- An agent that chains clicks without a screenshot in between, for example opening a menu and clicking an item, gets the second click refused when the first changed the screen there; it takes a screenshot and clicks again. Keys and typing only check the active window.
- Observations are shared by every client. Two agents driving one desktop bind to each other's screenshots unless they name `observation_id`.
