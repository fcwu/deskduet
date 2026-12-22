## ADDED Requirements

### Requirement: Exact-call approvals
vncd SHALL hold an agent's call until the person approves it when `APPROVAL_REQUIRED` names the call's tool, or when the agent asks with the MCP tool `request_approval`. `APPROVAL_REQUIRED` SHALL take a comma-separated list of `click`, `move`, `drag`, `scroll`, `key`, `type`, `exec`, `write_file` and `clipboard_set`, refuse other names at start, and default to empty. For `POST /api/input` it SHALL apply when it names the type of any of the actions.

Without an `approval_id`, a call the policy names SHALL NOT run: MCP SHALL return a tool error with `structuredContent.approval_id` and `status` `pending`, and `POST /api/input` SHALL answer `202` with `approvalId`. vncd SHALL keep at most 8 pending approvals and refuse more.

An approval SHALL bind the tool (`input` for `POST /api/input`), an MD5 of the canonical arguments without `note`, `idempotency_key`, `approval_id` and `observation_id`, and, for input, an observation vncd takes when it asks. A call carrying `approval_id` SHALL run only when that approval is approved, unused and less than 10 minutes old, and its tool and arguments match; it SHALL then be used, whether or not the call succeeds. Input SHALL additionally be refused when the screen at its targets or the active window changed since the bound observation, whatever `OBSERVATION_CHECK` says, and when the control changed hands since.

The note SHALL NOT decide whether a call needs approval.

#### Scenario: Approved for A, used for B
- **WHEN** the person approves `exec` with `rm a.txt` and the agent calls `exec` with `rm b.txt` and that `approval_id`
- **THEN** the call is refused and nothing runs, and the approval still runs `rm a.txt` once

#### Scenario: Screen changed after approval
- **WHEN** the person approves a click and a window opens over its target before the agent clicks
- **THEN** the click is refused, the approval is used, and the agent has to ask again

#### Scenario: Used once
- **WHEN** an approved call has run and the agent repeats it with the same `approval_id`
- **THEN** it is refused

### Requirement: Deciding approvals
`/api/state` SHALL list pending approvals with id, tool, arguments, target points, reason, the agent's note, the agent token's label and expiry. The page SHALL show a card for each with Approve once and Deny, and mark the targets on the desktop. `POST /api/approvals/{id}/decision` with `{"approve": bool}` SHALL decide a pending approval and answer `409` for one that is not pending; it SHALL refuse agent tokens with `403` and cross-site requests and bodies that are not JSON like `/api/control`. `GET /api/approvals/{id}?wait_ms=` and the MCP tool `wait_approval` SHALL return an approval once it is no longer pending or the wait, at most 10 minutes, ends.

#### Scenario: An agent token approves itself
- **WHEN** an agent with a token posts a decision for its own pending approval
- **THEN** the response is 403 and the approval stays pending
