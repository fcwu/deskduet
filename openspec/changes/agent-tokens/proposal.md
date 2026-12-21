## Why

`WEB_PASSWORD` guards the web page and the whole agent API with one secret. Every agent that has it can take screenshots, click, run commands, read and write files, and drive Chromium with all its cookies over CDP. An agent that only needs to look still holds the keys to everything, and a leaked password cannot be withdrawn from one agent without changing it for all.

## What Changes

- Agent tokens: `ddt_<id>_<secret>`, sent as `Authorization: Bearer` or, for the Browser API, as `?token=`. Each has a label, scopes, an optional expiry, and can be revoked.
- Scopes: `desktop:observe`, `desktop:act`, `browser:cdp`, `exec`, `file:read`, `file:write`, `clipboard:read`, `clipboard:write`. HTTP endpoints and MCP tools refuse what the token's scopes do not cover; MCP `tools/list` shows only the tools it may call.
- A token opens only the agent API: never the page, `/api/state`, `/api/control`, uploads or the token API.
- `GET`, `POST /api/tokens` and `DELETE /api/tokens/{id}` for the person, behind the web password; a page `tokens.html`, opened from the dock settings.
- Tokens are kept in `tokens.json` in `VNCD_STATE_DIR`, mode 0600, as MD5 of the 32 random bytes of the secret. Revoking or expiring a token closes its open connections.
- The action journal records the label of the token that acted.
- Tokens need `WEB_PASSWORD`: without it the agent API is open to anyone and the token API answers 409.

## Capabilities

### Modified Capabilities
- `web-gateway`: scoped, revocable agent tokens next to the web password.

## Impact

- New `vncd/src/tokens.rs`, `frontend/tokens.html`; `auth.rs`, `web.rs`, `mcp.rs`, `state.rs`, `journal.rs`, `main.rs`, `frontend/static/vncd-dock.js`.
- Browser profile scopes come with named profiles later.
