## ADDED Requirements

### Requirement: Agent tokens
With `WEB_PASSWORD` set, vncd SHALL accept agent tokens of the form `ddt_<id>_<secret>` wherever it accepts the web password from a script: `Authorization: Bearer`, `Authorization: Basic` with any user name, and `token` in the query of the Browser API. A token SHALL be refused, like a wrong password and counted with them, when its id is unknown, its secret is wrong or it expired. A valid token SHALL open only `/api/screenshot`, `/api/input`, `/api/journal`, `/api/windows`, `/api/wait`, `/api/mcp` and the Browser API; any other path SHALL answer `403`.

Each token SHALL carry a set of scopes:
- `desktop:observe`: `/api/screenshot`, `/api/windows`, `/api/wait`, `/api/journal`, and the MCP tools `screenshot`, `list_windows`, `wait`, `actions`;
- `desktop:act`: `/api/input` and the MCP tools `click`, `move`, `drag`, `scroll`, `key`, `type`, `resolve_action`;
- `browser:cdp`: the Browser API;
- `exec`, `file:read`, `file:write`, `clipboard:read`, `clipboard:write`: the MCP tools `exec`, `read_file`, `write_file`, `clipboard_get`, `clipboard_set`.
An HTTP request outside the token's scopes SHALL answer `403` naming the missing scope. An MCP `tools/call` outside them SHALL return a tool error naming it, and `tools/list` SHALL list only the tools within them. The web password and a login session SHALL keep opening everything.

#### Scenario: Observe-only token
- **WHEN** an agent with a token holding only `desktop:observe` takes a screenshot, posts a click and calls `exec` over MCP
- **THEN** the screenshot is served, the click answers 403 naming `desktop:act` and nothing is clicked, and `exec` returns a tool error naming `exec`

#### Scenario: Token outside the agent API
- **WHEN** a token is sent to `/api/state` or `PUT /api/control`
- **THEN** the response is 403

### Requirement: Managing agent tokens
`GET /api/tokens` SHALL list the tokens with id, label, scopes, creation, expiry and last use, never their secrets, and the names of all scopes. `POST /api/tokens` with `{"label":L,"scopes":[...],"expires_in_hours":H}` SHALL make a token and answer it once in `data.token`; the label SHALL have 1 to 80 characters, at least one known scope SHALL be given, and there SHALL be at most 100 tokens. `DELETE /api/tokens/{id}` SHALL revoke the token, close the connections it opened, and answer `204`, or `404` for an unknown id. These endpoints SHALL answer `409` without `WEB_PASSWORD`, `403` to an agent token, and SHALL refuse cross-site requests and bodies that are not JSON like `/api/control`. Expired tokens SHALL stop working at once and be removed, with their connections closed, within an hour.

vncd SHALL keep tokens in `tokens.json` in `VNCD_STATE_DIR` with mode 0600, holding an MD5 of each secret and never the secret. The action journal SHALL record the label of the token behind each action. The page `tokens.html` SHALL list, make and revoke tokens, and the dock settings SHALL open it while a web password is set. Next to each scope the page SHALL show, as text on the page and not only in a tooltip, what the scope opens and the MCP tools that need it.

#### Scenario: Revoke
- **WHEN** the person revokes a token an agent is using
- **THEN** the agent's next request answers 401 and its open Browser API connections close

#### Scenario: No web password
- **WHEN** vncd runs without `WEB_PASSWORD` and the page posts to `/api/tokens`
- **THEN** the response is 409

### Requirement: Saying when tokens cannot limit an agent
vncd SHALL warn the person when an agent token can reach the web password through the desktop: the desktop runs as root, or as another user whose `PASSWORD` is the default and so opens `sudo`. The token API SHALL report the reason as `limit` with a `limit_warning` text, `tokens.html` SHALL show it, and vncd SHALL log it when a token is made and at start when tokens exist. While `limit` is set, `tokens.html` SHALL tag `desktop:act`, `browser:cdp`, `exec` and `file:write` as able to act as the person: typing reaches a terminal, raw CDP reaches every signed-in site and local files, and writing files reaches startup scripts such as `.bashrc`.

#### Scenario: Root desktop
- **GIVEN** `WEB_PASSWORD` is set and `USER` is root
- **WHEN** the person opens the Agent tokens page
- **THEN** the page warns that a token that can type, run commands, write files or use raw CDP can act as the person
- **AND** `desktop:act`, `browser:cdp`, `exec` and `file:write` carry a "can act as you here" tag

#### Scenario: Separate user with its own sudo password
- **GIVEN** `USER` is another account and `PASSWORD` is not the default
- **WHEN** the person lists tokens
- **THEN** `limit` is null and the page shows no warning and no scope tags
