## ADDED Requirements

### Requirement: Action journal
vncd SHALL write every MCP call of `click`, `move`, `drag`, `scroll`, `key`, `type`, `exec`, `write_file` and `clipboard_set`, and every `POST /api/input` accepted by the control state, into an action journal before it runs, with an id `act_N`, the tool (`input` for `POST /api/input`), an MD5 of its arguments without `note`, its observation id if any, and the state `dispatched`. The record SHALL be synced to `journal.jsonl` in `VNCD_STATE_DIR` (default `/var/lib/deskduet`) before the action runs. When it ends the state SHALL become `confirmed` when it succeeded, `failed` when it returned an error, or `uncertain` when an `exec` timed out or was killed for a take over. When vncd starts, records still `dispatched` SHALL become `uncertain`. vncd SHALL keep the 500 newest records; when the directory cannot be written it SHALL keep them in memory and log a warning.

MCP results of these tools SHALL carry `_meta.action_id`; `POST /api/input` answers SHALL carry `actionId`.

#### Scenario: Restart while running
- **WHEN** an `exec` runs and vncd is restarted before it ends
- **THEN** after the restart the journal lists it as `uncertain`

### Requirement: Idempotency keys
The tools of the action journal SHALL accept an optional `idempotency_key` string of 1 to 200 bytes, as `POST /api/input` SHALL in its body. For a key already in the journal with the same tool and arguments:
- a `confirmed` action SHALL NOT run again; the call SHALL return the first result, with `_meta.replayed` true or `replayed` true, while that result is at most 16 KiB, else a text naming the action;
- a `failed` action SHALL run again as a new action;
- a `dispatched`, `uncertain` or `reconciled` action SHALL be refused, an MCP tool error or a `409` with `error` `idempotency`, saying why.
The same key with other arguments SHALL be refused the same way.

#### Scenario: Retry after a lost answer
- **WHEN** an agent presses Return with `idempotency_key` `submit-1`, loses the answer and sends the same call again
- **THEN** Return is pressed once and both calls return `done` with the same `action_id`

#### Scenario: Retry of an uncertain action
- **WHEN** the action of a key is `uncertain` and the agent sends the call again
- **THEN** nothing runs and the error says to look at the screen and resolve the action

### Requirement: Reading and resolving the journal
The MCP tool `actions` SHALL list records newest first, without results, filtered by an optional `state` and limited by `limit` (default 20, at most 500). `GET /api/journal` with the query parameters `state` and `limit` SHALL answer the same as `{"code":200,"data":{"actions":[...]}}`, and `400` for an unknown state. The MCP tool `resolve_action` with `action_id` and `happened` SHALL turn an `uncertain` record into `reconciled` with `happened` set, and SHALL refuse any other record. Neither tool SHALL be written into the journal.

#### Scenario: Resolve
- **WHEN** an agent calls `resolve_action` for an uncertain action with `happened: true`
- **THEN** the record becomes `reconciled` and a retry with its key is refused as resolved
