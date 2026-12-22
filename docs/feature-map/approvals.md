# Approvals

Steps that wait for the person, the cards that ask, and the binding that lets one approval run exactly one call.

Specs: web-gateway: Exact-call approvals, Deciding approvals, Approvals and handoffs in runs, Acting on snapshot refs.

## Sub-features

- required tools: `APPROVAL_REQUIRED` lists tools whose every agent call waits: any of `click`, `move`, `drag`, `scroll`, `key`, `type`, `exec`, `write_file`, `clipboard_set`, `browser_click_ref`, `browser_fill_ref`. Default none.
- asked by the agent: MCP `request_approval` before any step, and `"ask": true` on a `browser_run` step. Which steps to ask about is the agent's judgement; vncd matches no words.
- card: the page shows what the agent wants, the points circled on the desktop, and its note marked as the agent's words; Approve once or Deny.
- binding: an approval `apr_N` runs exactly that call, once, within 10 minutes. Other arguments are refused, and so is input after the screen changed where it aims.
- waiting: MCP `wait_approval`, then repeat the call with `approval_id`. HTTP: `POST /api/input` answers 202 with `approvalId`; `GET /api/approvals/<id>?wait_ms=60000`; decide with `POST /api/approvals/<id>/decision`.
- self-approval: only an agent token is kept from deciding; with the web password an agent can answer its own card.

## How to reach it

Run with `APPROVAL_REQUIRED=exec` (or the tool under test) and `WEB_PASSWORD`. Use an agent token for the agent and the page for the person.

## Driving it

```sh
DD_AUTH=/tmp/dd/tok mcp.sh exec '{"command":"date","note":"check the clock"}'          # needs approval, apr_1
# the page shows the card; click its [data-decide="approve"] inside the noVNC iframe
DD_AUTH=/tmp/dd/tok mcp.sh wait_approval '{"approval_id":"apr_1"}'
DD_AUTH=/tmp/dd/tok mcp.sh exec '{"command":"date","approval_id":"apr_1"}'              # runs
DD_AUTH=/tmp/dd/tok mcp.sh exec '{"command":"date","approval_id":"apr_1"}'              # refused: already used
curl -s -o /dev/null -w '%{http_code}\n' -X POST -H "Authorization: Bearer $(cat /tmp/dd/tok)" \
  -H 'content-type: application/json' $DD_URL/api/approvals/apr_1/decision -d '{"approve":true}'   # 403: no self-approval
DD_AUTH=/tmp/dd/tok mcp.sh exec '{"command":"date"}'                                     # apr_2; approve it in the page
DD_AUTH=/tmp/dd/tok mcp.sh exec '{"command":"id","approval_id":"apr_2"}'                 # refused: for another call
```

- `request_approval {"tool":"click","arguments":{"x":..,"y":..},"note":"..."}`: approve, click with those arguments and the id; then click elsewhere with the same id: refused.
- `browser_run` with `"ask": true` on a Publish step: the run stops `needs_approval`, approve, resume the same `run_id`: done. See [browser](browser.md).
- Deny: the call answers with the denial and does not run.

## Gotchas

- A card answered by a script holding the web password proves the HTTP path, not the agent limit. The self-approval claim needs the token.
- An approval for a click goes stale when the screen changes around the point. A check that scrolls or opens a window between approve and run sees a refusal, which is correct.
- `APPROVAL_REQUIRED` on a click does not cover `browser_click_ref`; list both.
