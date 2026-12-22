# Recording

What the screen showed around each input, kept so the person can see afterwards what an agent did.

Specs: web-gateway: Recording mode in the state API, Recording switch, Action recording, Actions API, Activity panel, Activity panel in the web client, Recording in the state API, Input notes.

## Sub-features

- modes: `RECORD` `off`, `agent` (default with `MODE=agent`) or `all`; changed at run time with the Off, Agent and All buttons in the Activity panel or `PUT /api/record`. No MCP tool changes it.
- window: the screen before the input, a frame every 500 ms when it changed, and the screen 5 s after the last input. Tunable with `RECORD_AFTER_MS`, `RECORD_INTERVAL_MS`, `RECORD_THRESHOLD`.
- records: each frame lists the inputs since the one before, who made them, and the agent's `note`. `exec`, `write_file` and `clipboard_set` count as agent input.
- text: typed text, commands and clipboard text are stored only with `RECORD_TEXT=true`; otherwise only their length.
- API: `GET /api/actions?since=0`, `GET /api/actions/<seq>.jpg`, `GET /api/record`.
- panel: the Activity button in the dock or the bar's `activity` item. Off, Agent and All mode buttons; "Nothing recorded yet." when empty; the 20 newest records, newest first; a click on a frame opens it full size in `#vncd_act_view`, a click or Escape closes it.
- storage: 500 records, 64 MiB of frames in memory; `ACTION_LOG_DIR` also writes `<seq>.json` and `<seq>.jpg`.
- bar: the `recording` item shows a red dot while a window is open.

## How to reach it

`MODE=agent`, or `RECORD=agent` with `MODE=person`.

## Driving it

```sh
mcp.sh type '{"text":"secret123","note":"type the code"}'
sleep 6
curl -s -H "Authorization: Bearer $(cat $DD_AUTH)" "$DD_URL/api/actions?since=0" | jq '.[-1]'
curl -s -X PUT -H "Authorization: Bearer $(cat $DD_AUTH)" -H 'content-type: application/json' $DD_URL/api/record -d '{"mode":"off"}'
```

- Expect the note and a typed length of 9, not the text. Repeat with `RECORD_TEXT=true` to see the text.
- Turn recording off while a window is open: it ends at once.
- `RECORD=all`: a click in the page is recorded as the person's.

## Gotchas

- The last frame arrives 5 s after the last input; read the log too early and it looks incomplete.
- `MODE=person` records nothing by default.
- `tools/list` never has a recording tool; a check that finds one has found a bug.
