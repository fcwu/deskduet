# Multi-surface journeys

Flows that cross areas. Run them last in a sweep, and whenever a change touches control, approvals or the journal, since those meet here.

Specs: the requirements of the areas each journey crosses.

## Agent run, approval, take over, hand back

1. `MODE=agent`, `APPROVAL_REQUIRED=exec`, an agent token with `desktop:*`, `browser:*` and `exec`.
2. The agent runs `browser_run` with an `ask` step: card, approve in the page, resume, done.
3. The agent calls `exec`: card, approve, run with the id.
4. The person clicks the desktop: control moves, the agent's next click, run and CDP call get 423, snapshots still work.
5. Hand back: the first input is refused as stale, a new screenshot, then it runs.

Proof: the cards, the 423 answers, the refusal after hand back, and the journal listing each act with the token.

## Sign-in handoff with a named profile

1. `BROWSER_PROFILES=work`, a token with `browser:profiles`.
2. A task in `work` reaches a page with a password field: handoff card.
3. Take over, sign in, hand back: `browser_wait` returns done, the run resumes.
4. Stop the task, start another in `work`: signed in, no card.

## Cut-off action after restart

1. The agent calls `exec` with `sleep 60` and an `idempotency_key`.
2. `docker restart` the container.
3. `actions` lists it `uncertain`; the same key is refused.
4. The agent takes a screenshot, `resolve_action` with `happened: false`, and the key works again.

## Revoked token mid-session

1. A token with `browser:cdp`; Playwright connected through `/api/browser`.
2. Revoke the token in `tokens.html`: the CDP connection closes, MCP calls fail.
3. The journal still shows which token acted before.

## Embedded host page

1. A host page on the same site embeds `?bar=activity`.
2. It posts `deskduet:takeover`, then `deskduet:handback`, and logs each `deskduet:state`.
3. An agent acting in between shows in `agentAction`.
