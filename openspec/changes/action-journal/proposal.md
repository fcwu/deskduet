## Why

When an agent's call to submit a form, send a message or run a command is cut off, by a dropped connection, a vncd restart or a timeout, the agent cannot tell whether it happened. Retrying may do it twice. The activity log is for people to look back on; it has no id an agent can use, no record that survives a restart, and no state for "this may or may not have happened".

## What Changes

- vncd keeps an action journal. Every MCP call that changes the desktop (`click`, `move`, `drag`, `scroll`, `key`, `type`, `exec`, `write_file`, `clipboard_set`) and every `POST /api/input` gets an `action_id` (`act_N`) and is written down, synced to disk, before it runs; its end state follows: `confirmed`, `failed` or `uncertain`.
- An optional `idempotency_key` on those calls. A retry with the key of a confirmed action returns the first result and runs nothing; the same key with other arguments is refused; the key of a failed action may run again; the key of an uncertain action is refused until the agent resolves it.
- An action still running when vncd stops is `uncertain` when it starts again. An `exec` that timed out or was killed by a take over is `uncertain` too.
- MCP tools `actions` (list, filter by state) and `resolve_action` (`action_id`, `happened`); `GET /api/journal`.
- The journal lives in `VNCD_STATE_DIR` (default `/var/lib/deskduet`), 500 records.

## Capabilities

### Modified Capabilities
- `web-gateway`: an action journal with idempotency keys and uncertain actions.

## Impact

- New `vncd/src/journal.rs`; `config.rs`, `state.rs`, `mcp.rs`, `web.rs`, `agent.rs`.
- One synced file write before each action that changes the desktop.
- Results carry `_meta.action_id` (MCP) or `actionId` (HTTP).
- The activity log stays as it is; it is not generated from the journal yet.
