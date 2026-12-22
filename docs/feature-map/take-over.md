# Take over

Who controls a desktop an agent drives, and what changes hands when the person steps in.

Specs: web-gateway: Desktop mode, Control state, Taking over and handing back in the web client, Take over stops every path, Pause covers the desktop-changing MCP tools, Agent pointer only while the agent is in control, Agent activity in the state API, Agent activity in the web client, Per-task take over.

## Sub-features

- mode: `MODE=person` (default) or `MODE=agent`; `MODE` sets defaults for the bar and recording, never `AGENT_API`.
- control: `GET /api/control` answers `{"by":"agent"}` or `{"by":"person"}`; `/api/state` has it as `.data.control`. With `MODE=person`, `/api/control` is 404.
- take over: a click, drag, scroll or any key on the desktop in the page, the dock's Take over, the bar's `control` item, `deskduet:takeover`, or `PUT /api/control {"by":"person"}`. Moving the mouse alone does not.
- hand back: only the dock or bar button, `deskduet:handback`, or `PUT /api/control {"by":"agent"}`. No MCP tool does it.
- what stops: input and `/api/type` get 423 "Taken over by the user"; `exec` is refused and a running one is killed with its process group; `write_file` and `clipboard_set` are refused; the Browser API answers 423 and open CDP connections close; `browser_run`, click and fill refs stop.
- what keeps working: screenshots, `wait`, the window list, `read_file`, `clipboard_get`, `browser_snapshot`.
- agent pointer and "Agent working" in the dock or bar, only while the agent is in control.
- per-task take over: a browser task can be paused from the dock while the rest go on; see [browser](browser.md).

## How to reach it

Run with `MODE=agent`. The bar shows "Agent in control" and Take over.

## Driving it

```sh
mcp.sh click '{"x":100,"y":100}'                                      # works
curl -s -X PUT -H "Authorization: Bearer $(cat $DD_AUTH)" -H 'content-type: application/json' \
  $DD_URL/api/control -d '{"by":"person"}'                           # take over, as the page does
mcp.sh click '{"x":100,"y":100}'                                      # error: Taken over by the user
mcp.sh exec '{"command":"sleep 30"}' &                                # before the take over: killed
curl -s -o /dev/null -w '%{http_code}\n' -H "Authorization: Bearer $(cat $DD_AUTH)" $DD_URL/api/browser/json/version   # 423
mcp.sh screenshot '{"max_width":400}' | jq -r '.result.content[0].type'   # image
```

In the page: click the desktop, the bar changes to "You are in control" and Hand back; press Hand back and the agent's next call works.

## Gotchas

- A lone Shift or Ctrl takes over. A check that types into the page by accident flips control before the step under test.
- A take over makes every screenshot stale and retires every snapshot ref: the agent's first call after hand back is refused by the observation check, which is correct.
- A program started with `setsid` or `nohup` leaves the process group and survives the kill.
- Playwright and other CDP clients have to reconnect after hand back; a check that keeps the old connection reports a false failure.
