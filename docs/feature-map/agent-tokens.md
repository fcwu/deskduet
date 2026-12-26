# Agent tokens

Keys that open only part of the agent API, so an agent does not hold the web password.

Specs: web-gateway: Agent tokens, Contrast and landmarks, Managing agent tokens, Saying when tokens cannot limit an agent.

## Sub-features

- page: `tokens.html`, from the dock settings → Agent tokens → Manage. Lists tokens, makes one with a label, scopes and an expiry, shows the token once, revokes.
- page elements: Label, the scope list with a description under each, Expires after (hours), Make token; the new token in `#secret` with Copy; the list with Revoke per token; `#limit` for the root and default-password warning; `#error` for a refused request.
- scopes: `desktop:observe`, `desktop:act`, `browser:observe`, `browser:act`, `browser:profiles`, `browser:cdp`, `exec`, `file:read`, `file:write`, `clipboard:read`, `clipboard:write`. Each has an inline description in the page; the README has the table.
- HTTP: `GET /api/tokens`, `POST /api/tokens` (`label`, `scopes`, `expires_in_hours`), `DELETE /api/tokens/<id>`, with the web password only.
- enforcement: `tools/list` shows only allowed tools; other calls get an error naming the missing scope, HTTP 403.
- limits: a token cannot open the page, take over, hand back or manage tokens.
- revoke: cuts the agent off at once, open CDP connections included.
- journal: records which token acted.
- warnings: on a root desktop or with `PASSWORD` left at `ubuntu`, making a token logs a warning and the page shows it, marking the scopes that can reach the web password.
- storage: hashed in `tokens.json` under `VNCD_STATE_DIR`; tokens need `WEB_PASSWORD`.

## How to reach it

`WEB_PASSWORD` set. Open the page and use the dock, or call `/api/tokens` with the web password.

## Driving it

```sh
curl -s -H "Authorization: Bearer $(cat /tmp/dd/web)" -H 'content-type: application/json' $DD_URL/api/tokens \
  -d '{"label":"check","scopes":["desktop:observe","browser:observe"],"expires_in_hours":1}' | jq -r .data.token > /tmp/dd/tok
DD_AUTH=/tmp/dd/tok mcp.sh --list | jq -r '.result.tools[].name'      # only the observe tools
DD_AUTH=/tmp/dd/tok mcp.sh exec '{"command":"id"}'                    # error naming the exec scope
curl -s -o /dev/null -w '%{http_code}\n' -H "Authorization: Bearer $(cat /tmp/dd/tok)" $DD_URL/api/tokens   # 403
curl -s -o /dev/null -w '%{http_code}\n' -H "Authorization: Bearer $(cat /tmp/dd/tok)" $DD_URL/          # 403: a token cannot open the page
```

- Warning: run once with `USER` unset (root) and once with `PASSWORD` unset; make a token in the page each time and screenshot the warning.
- Revoke while a CDP client holds a `browser:cdp` token connection: the connection drops.

## Gotchas

- The make answer and the page show the token once. Screenshots of the page right after making one carry the secret; redact or make tokens over HTTP into a file.
- The warnings appear only for root or the default password. A check on a clean non-root container sees none, which is correct.
- A scope check done with the web password proves nothing; use the token.
