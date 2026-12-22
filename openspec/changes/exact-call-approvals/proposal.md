## Why

Some agent steps should not run until the person agrees: a command that deletes, a click on Pay. Asking in chat does not bind anything: the agent can be told yes about one file and delete another, or click where a dialog has just appeared. vncd itself has to hold the call until the person approves exactly that call, on that screen.

## What Changes

- `APPROVAL_REQUIRED`: tools whose every call waits for the person (`click`, `move`, `drag`, `scroll`, `key`, `type`, `exec`, `write_file`, `clipboard_set`). Default empty.
- A call that needs approval returns an error with an `approval_id`; MCP `request_approval` lets the agent ask for any other side-effect call it judges risky. `wait_approval` waits for the answer.
- An approval binds the tool, an MD5 of the arguments (without the note, keys and observation), and for input an observation vncd takes when it asks. It runs one call, within 10 minutes, and only while the screen still matches at the call's targets.
- The page shows a card per pending approval: what the agent wants to do, its targets marked on the desktop, the reason vncd asks, and the agent's note labelled as the agent's words. Approve once or Deny.
- HTTP: `POST /api/input` answers `202` with `approvalId` when the policy names one of its actions and takes `approval_id`; `GET /api/approvals/{id}?wait_ms=`; `POST /api/approvals/{id}/decision` for the person. Agent tokens cannot decide.

## Capabilities

### Modified Capabilities
- `web-gateway`: exact-call approvals for agent actions.

## Impact

- New `vncd/src/approvals.rs`; `mcp.rs`, `web.rs`, `state.rs`, `config.rs`, `observe.rs`, `agent.rs`, `frontend/static/vncd-dock.js`.
- Approvals keep a hostile agent from approving itself only when agents use agent tokens; with the web password or no password an agent can call the decision endpoint like the page does.
- vncd decides by tool. Deciding by target element, such as the button's role and name, needs the native browser snapshot.
