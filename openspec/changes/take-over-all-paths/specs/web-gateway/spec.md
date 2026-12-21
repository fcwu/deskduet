## MODIFIED Requirements

### Requirement: Control state
In `MODE=agent` vncd SHALL hold one control state in memory, `agent` or `person`, and SHALL start as `agent`. In `MODE=person` there SHALL be no control state: `/api/control` SHALL answer 404, `data.control` SHALL be `null`, and agent input SHALL never be refused for it. While it is `person`, `POST /api/input`, `POST /api/type` without `X-Vncd-Client: page`, and the MCP tools `click`, `move`, `drag`, `scroll`, `key`, `type`, `exec`, `write_file` and `clipboard_set` SHALL do nothing; the HTTP endpoints SHALL answer `423` with `{"code":423,"errorMessage":"Taken over by the user"}` and the MCP tools SHALL return a result with `isError: true` whose text starts with `Taken over by the user`. `/api/screenshot`, `/api/wait`, `/api/windows` and the MCP tools that only read SHALL keep working. The Browser API and commands that `exec` is running SHALL be stopped as the requirement "Take over stops every path" says.

In `MODE=agent`, `GET /api/control` SHALL answer `{"code":200,"data":{"by":B}}`. `PUT /api/control` with `{"by":"person"}` or `{"by":"agent"}` SHALL set the state and answer the same. Both SHALL be served whether or not `AGENT_API` is enabled and SHALL be subject to the web password and `RELATIVE_URL_ROOT`. `PUT` SHALL refuse with 403 a request whose `Sec-Fetch-Site` is neither `same-origin` nor `none`, with 415 a body that is not `application/json`, and with 400 a body without a known `by`. No MCP tool SHALL read or change the state. `GET /api/state` SHALL carry `data.control` (`agent` or `person`), and a change SHALL end a waiting long poll.

#### Scenario: Start in agent mode
- **WHEN** vncd starts with `MODE=agent`
- **THEN** `GET /api/control` answers `by` `agent` and agent input is served

#### Scenario: Person mode has no control state
- **WHEN** vncd starts with `MODE=person` and a client sends `PUT /api/control {"by":"person"}`
- **THEN** the response is 404 and agent input is still served

#### Scenario: Taken over
- **WHEN** the page sends `PUT /api/control {"by":"person"}` and an agent posts a click to `/api/input`
- **THEN** the response is 423 with `Taken over by the user`, nothing is clicked, and `/api/screenshot` still answers 200

#### Scenario: Taken over over MCP
- **WHEN** the state is `person` and an MCP client calls `exec`
- **THEN** the result has `isError: true` with text starting `Taken over by the user`, and nothing runs

#### Scenario: Browser API while taken over
- **WHEN** the state is `person` and an agent requests `/api/browser/json/version`
- **THEN** the response is 423 with `Taken over by the user`

#### Scenario: Handed back
- **WHEN** the page sends `PUT /api/control {"by":"agent"}` and the agent posts the click again
- **THEN** the response is 200 and the click is performed

#### Scenario: Bad value
- **WHEN** a client sends `PUT /api/control {"by":"robot"}`
- **THEN** the response is 400 and the state does not change

#### Scenario: No MCP tool
- **WHEN** an MCP client lists the tools
- **THEN** no tool reads or sets the control state

## ADDED Requirements

### Requirement: Take over stops every path
In `MODE=agent`, while the control state is `person`:
- requests to the Browser API under `/api/browser`, `/json` and `/devtools`, WebSocket upgrades included, SHALL answer `423` with `{"code":423,"errorMessage":"Taken over by the user"}` and SHALL NOT reach Chromium;
- every Browser API WebSocket that is open when the state becomes `person` SHALL be closed;
- a command that the MCP `exec` tool is running when the state becomes `person` SHALL be killed with its process group, and the tool SHALL return a result with `isError: true` whose text starts with `Taken over by the user`, with `structuredContent.taken_over` true and the output captured so far.

No setting SHALL turn this off.

#### Scenario: CDP client cut off
- **WHEN** a client holds a Browser API WebSocket and the page sends `PUT /api/control {"by":"person"}`
- **THEN** the WebSocket is closed and a new upgrade answers 423 until the page hands back

#### Scenario: Running command stopped
- **WHEN** an agent runs `exec` with `sleep 60` and the person takes over after one second
- **THEN** the command's process group is killed and the tool returns `Taken over by the user` within a few seconds

#### Scenario: Person mode has no control state
- **WHEN** vncd starts with `MODE=person` and a client sends `PUT /api/control {"by":"person"}`
- **THEN** the response is 404 and agent input is still served

#### Scenario: Taken over
- **WHEN** the page sends `PUT /api/control {"by":"person"}` and an agent posts a click to `/api/input`
- **THEN** the response is 423 with `Taken over by the user`, nothing is clicked, and `/api/screenshot` still answers 200

#### Scenario: Taken over over MCP
- **WHEN** the state is `person` and an MCP client calls `exec`
- **THEN** the result has `isError: true` with text starting `Taken over by the user`, and nothing runs

#### Scenario: Browser API while taken over
- **WHEN** the state is `person` and an agent requests `/api/browser/json/version`
- **THEN** the response is 423 with `Taken over by the user`

#### Scenario: Handed back
- **WHEN** the page sends `PUT /api/control {"by":"agent"}` and the agent posts the click again
- **THEN** the response is 200 and the click is performed

#### Scenario: Bad value
- **WHEN** a client sends `PUT /api/control {"by":"robot"}`
- **THEN** the response is 400 and the state does not change

#### Scenario: No MCP tool
- **WHEN** an MCP client lists the tools
- **THEN** no tool reads or sets the control state

## ADDED Requirements

### Requirement: Take over stops every path
In `MODE=agent`, while the control state is `person`:
- requests to the Browser API under `/api/browser`, `/json` and `/devtools`, WebSocket upgrades included, SHALL answer `423` with `{"code":423,"errorMessage":"Taken over by the user"}` and SHALL NOT reach Chromium;
- every Browser API WebSocket that is open when the state becomes `person` SHALL be closed;
- a command that the MCP `exec` tool is running when the state becomes `person` SHALL be killed with its process group, and the tool SHALL return a result with `isError: true` whose text starts with `Taken over by the user`, with `structuredContent.taken_over` true and the output captured so far.

No setting SHALL turn this off.

#### Scenario: CDP client cut off
- **WHEN** a client holds a Browser API WebSocket and the page sends `PUT /api/control {"by":"person"}`
- **THEN** the WebSocket is closed and a new upgrade answers 423 until the page hands back

#### Scenario: Running command stopped
- **WHEN** an agent runs `exec` with `sleep 60` and the person takes over after one second
- **THEN** the command's process group is killed and the tool returns `Taken over by the user` within a few seconds

#### Scenario: Person mode
- **WHEN** vncd starts with `MODE=person`
- **THEN** the Browser API is never refused for the control state

