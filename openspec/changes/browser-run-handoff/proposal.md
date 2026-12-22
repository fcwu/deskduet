## Why

With snapshots and refs an agent spends one model turn per click. Routine web flows, such as filling a form and saving it, need many of them, and every turn is a chance to act on a page that changed. Some steps the agent should not do at all: signing in, solving a captcha, choosing an account. Today it either tries or stops without telling the person.

## What Changes

- MCP `browser_run`: declarative steps that find elements by role and name in a fresh snapshot: `goto`, `wait_for`, `click`, `fill`, `extract`, `assert`, `handoff`, each with its own schema in `tools/list`. `click`, `fill` and `assert` wait a few seconds for their element, so a page that updates after a click needs no extra step.
- A run stops at a checkpoint, with the step index, the reason and the page as a snapshot, when an element is missing or more than one matches, when the page moved to a site the run did not name, or when an assertion fails.
- A step the agent marks `"ask": true`, or one `APPROVAL_REQUIRED` names, stops for an exact-call approval bound to the run, step, step text and URL.
- A sign-in page, a captcha, or a `handoff` step asks the person: the run returns `waiting_human` with a handoff id, the page shows a card, and the person finishes by handing back control or pressing Done, or refuses with "I will not". MCP `browser_wait` waits for that.
- Steps that act are journaled under `<run_id>:<step>`; running the same steps again with the same `run_id` does not repeat steps that already acted. Hand back retires every ref, so runs find elements again after it.

## Capabilities

### Modified Capabilities
- `web-gateway`: declarative browser runs with checkpoints and handoffs.

## Impact

- New `vncd/src/runs.rs`; `snapshot.rs`, `mcp.rs`, `state.rs`, `web.rs`, `tokens.rs`, `activity.rs`, `frontend/static/vncd-dock.js`.
- Approval and handoff are kept apart: a handoff is the person doing a step; an approval is the person agreeing to a step the agent does.
