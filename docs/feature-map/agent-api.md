# Agent API

How an agent sees and drives the desktop over HTTP and MCP, and the check that refuses input aimed at an old screen.

Specs: web-gateway: Screenshot API, Input API, Text input API, Window list API, Wait API, Waiting for a new window to settle, MCP endpoint, Agent API on by default, Observations, Observation check, Input notes, Agent action for tools without input. desktop-runtime: X agent, Wayland agent, GNOME on Wayland agent.

## Sub-features

- screenshot: `GET /api/screenshot?max_width=` (PNG, `X-Screen-Width`/`Height`, `X-Observation-Id`); MCP `screenshot`.
- input: `POST /api/input` with `actions` (`move`, `click`, `down`/`up`, `drag`, `scroll`, `key`, `type`, `wait`), checked as a whole before anything runs; MCP `click`, `move`, `drag`, `scroll`, `key`, `type`.
- typing: `POST /api/type` and MCP `type` take any UTF-8 text.
- windows: `GET /api/windows`, MCP `list_windows`.
- wait: `POST /api/wait` and MCP `wait`, `until` `change` or `idle`, `change_first`, `region`, `since: "now"`, `timeout_ms` (10000, at most 60000).
- MCP: `/api/mcp`, streamable HTTP. `tools/list` reflects the credential's scopes.
- off switch: `AGENT_API=false` removes all of it.
- cross-site refusal: requests from other web sites are refused.
- observation check: `OBSERVATION_CHECK` `implicit` (default with `MODE=agent`), `strict`, `off`. Every screenshot is `obs_N`; input is checked against the latest or the named `observation_id`; refused input answers 409 or a `stale_observation` tool error.
- notes: `note` on any tool or on `/api/input` goes to the activity log and the dock.

## How to reach it

Any credential that opens `/api/`; with tokens, see [agent-tokens](agent-tokens.md) for the scope each call needs.

## Driving it

```sh
curl -s -D - -o /tmp/dd/s.png -H "Authorization: Bearer $(cat $DD_AUTH)" "$DD_URL/api/screenshot?max_width=800" | grep -i x-observation
curl -s -H "Authorization: Bearer $(cat $DD_AUTH)" -H 'content-type: application/json' $DD_URL/api/input \
  -d '{"note":"open menu","actions":[{"type":"click","x":20,"y":10}]}'
mcp.sh exec '{"command":"mousepad >/dev/null 2>&1 &"}'
mcp.sh wait '{"until":"idle","change_first":true,"idle_ms":800}'
mcp.sh list_windows
```

Observation check with `MODE=agent`: screenshot, then open a window with `exec`, then click at a point the new window covers without a new screenshot. Expect 409 or `stale_observation`; take a screenshot and the same click runs.

## Gotchas

- `wait` with `until: idle` returns at once on a still screen; right after launching a program use `change_first`.
- A blinking cursor or the panel clock does not count as a change, and neither does one typed character on the whole screen: watch a `region`.
- Screenshots are shared by all clients. Two agents on one desktop, or a check script plus an agent, make each other's observations stale unless they pass `observation_id`.
- In `labwc`, `/api/windows` has no positions or sizes; that is Wayland, not a bug.
- `MODE=person` turns the observation check off by default; set `OBSERVATION_CHECK=implicit` to test it there.
