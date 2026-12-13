## ADDED Requirements

### Requirement: Desktop mode
`MODE` SHALL be `person` or `agent`, default `person`; any other value SHALL stop vncd with an error naming `MODE`. It SHALL only pick defaults: when `RECORD` is unset, recording SHALL default to `off` in `MODE=person` and `agent` in `MODE=agent`; when `TOP_BAR` is unset, the top bar SHALL default to none in `MODE=person` and `control,recording,activity` in `MODE=agent`. An explicit `RECORD` or `TOP_BAR` SHALL win in either mode. `MODE` SHALL NOT change `AGENT_API`. `GET /api/state` SHALL carry `data.config.mode` and `data.config.topBar`, the top bar value in effect or `null`.

#### Scenario: Person by default
- **WHEN** vncd starts without `MODE`, `RECORD` or `TOP_BAR`
- **THEN** `config.mode` is `person`, `config.topBar` is `null`, recording is off, and the agent API is served as `AGENT_API` says

#### Scenario: Agent defaults
- **WHEN** vncd starts with `MODE=agent` and without `RECORD` or `TOP_BAR`
- **THEN** `config.topBar` is `control,recording,activity` and agent input is recorded

#### Scenario: Explicit settings win
- **WHEN** vncd starts with `MODE=agent`, `RECORD=off` and `TOP_BAR=none`
- **THEN** nothing is recorded and `config.topBar` is `none`

### Requirement: Control state
In `MODE=agent` vncd SHALL hold one control state in memory, `agent` or `person`, and SHALL start as `agent`. In `MODE=person` there SHALL be no control state: `/api/control` SHALL answer 404, `data.control` SHALL be `null`, and agent input SHALL never be refused for it. While it is `person`, `POST /api/input`, `POST /api/type` without `X-Vncd-Client: page`, and the MCP tools `click`, `move`, `drag`, `scroll`, `key`, `type`, `exec`, `write_file` and `clipboard_set` SHALL do nothing; the HTTP endpoints SHALL answer `423` with `{"code":423,"errorMessage":"Taken over by the user"}` and the MCP tools SHALL return a result with `isError: true` whose text starts with `Taken over by the user`. `/api/screenshot`, `/api/wait`, `/api/windows` and the MCP tools that only read SHALL keep working. The Browser API under `/api/browser` SHALL NOT be refused for it.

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
- **WHEN** the state is `person` and an agent uses the Browser API
- **THEN** the request is served as usual

#### Scenario: Handed back
- **WHEN** the page sends `PUT /api/control {"by":"agent"}` and the agent posts the click again
- **THEN** the response is 200 and the click is performed

#### Scenario: Bad value
- **WHEN** a client sends `PUT /api/control {"by":"robot"}`
- **THEN** the response is 400 and the state does not change

#### Scenario: No MCP tool
- **WHEN** an MCP client lists the tools
- **THEN** no tool reads or sets the control state

### Requirement: Taking over and handing back in the web client
In `MODE=agent`, while the state is `agent`, the person's first trusted button press, wheel or key press on the desktop in the web client SHALL send `PUT /api/control {"by":"person"}` at once, with no prompt; pointer movement alone SHALL NOT. Input on the bar or the dock SHALL NOT take over. Text that the input method bridge sends to `/api/type` with `X-Vncd-Client: page` SHALL set the state to `person` in vncd before it is typed. In `MODE=person` the web client SHALL neither take over nor show "Take over" or "Hand back". Handing back SHALL only happen from the UI: the dock and the bar SHALL show "Hand back" while the state is `person`, which sends `PUT /api/control {"by":"agent"}`, and "Take over" while it is `agent`, which sends `{"by":"person"}`. The dock SHALL read "Taken over" while the state is `person`.

#### Scenario: Click on the desktop
- **WHEN** the state is `agent` and the person clicks on the desktop
- **THEN** the state becomes `person` and the agent's next input gets 423

#### Scenario: Moving the mouse does not take over
- **WHEN** the state is `agent` and the person only moves the mouse over the desktop
- **THEN** the state stays `agent`

#### Scenario: Typing through the input method bridge
- **WHEN** the state is `agent` and the page posts text to `/api/type` with `X-Vncd-Client: page`
- **THEN** the text is typed and the state becomes `person`

#### Scenario: Hand back
- **WHEN** the state is `person` and the person clicks "Hand back"
- **THEN** the state becomes `agent`

### Requirement: Recording in the state API
`GET /api/state` SHALL carry `data.recording`, true while the action recorder has a recording window open. A window opening or closing SHALL end a waiting long poll.

#### Scenario: Agent input is recorded
- **WHEN** recording is on for agent input and an agent clicks
- **THEN** `/api/state` reports `recording` true until the window closes, and false after

### Requirement: Top bar
The web client SHALL show a top bar above the desktop when the page URL has a `bar` parameter, or else when `data.config.topBar` is set; the URL SHALL win. The value SHALL list item names separated by commas: `control` (who is in control, with "Take over" or "Hand back"; only in `MODE=agent`, dropped in `MODE=person`), `recording` (a dot lit while `recording` is true), `activity` (the last agent action and a button that opens the Activity panel), `clipboard`, `fullscreen` and `logout` (only with a web password). The bar SHALL show exactly the chosen items. `all` SHALL show every item that applies, unknown names SHALL be ignored, and `none` SHALL show neither bar nor dock. Every item SHALL have a tooltip saying what it shows or does. While a bar or `none` is chosen the dock SHALL NOT show; the agent pointer overlay and taking over SHALL still work. With no bar chosen the dock SHALL show as before. The desktop SHALL fit in the space below the bar. Inside an `<iframe>` the bar SHALL be compact.

#### Scenario: Agent mode default
- **WHEN** vncd runs with `MODE=agent` and the page is opened without `bar`
- **THEN** the bar shows control, recording and activity, and the dock does not show

#### Scenario: Person mode default
- **WHEN** vncd runs with `MODE=person` and the page is opened without `bar`
- **THEN** the dock shows without "Take over", and no bar shows

#### Scenario: Every item in person mode
- **WHEN** vncd runs with `MODE=person` and the page is opened with `?bar=all`
- **THEN** the bar shows recording, activity, clipboard, fullscreen, and logout when a web password is set, but not control

#### Scenario: A bar without control
- **WHEN** vncd runs with `MODE=agent`, the page is opened with `?bar=activity`, and the person clicks on the desktop
- **THEN** the state becomes `person`, the bar shows no "Hand back", and the state returns to `agent` only through `deskduet:handback` or `PUT /api/control {"by":"agent"}`

#### Scenario: Tooltips
- **WHEN** the person points at a bar item
- **THEN** a tooltip says what it shows or does

#### Scenario: No controls at all
- **WHEN** the page is opened with `?bar=none`
- **THEN** neither the bar nor the dock shows

### Requirement: Top bar postMessage interface
The web client page SHALL accept messages from its parent window only. In `MODE=agent`, `{"type":"deskduet:takeover"}` and `{"type":"deskduet:handback"}` SHALL set the state as "Take over" and "Hand back" do; in `MODE=person` they SHALL be ignored. `{"type":"deskduet:get"}` SHALL be answered with `{"type":"deskduet:state","mode":M,"by":B,"recording":R,"agentAction":A}`, where `by` is `null` in `MODE=person`. After a parent sent a message, every change of these values SHALL be posted to it as `deskduet:state`, addressed to the origin of its last message and never to `*`.

#### Scenario: Host takes over
- **WHEN** the host page posts `{"type":"deskduet:takeover"}` to the DeskDuet frame
- **THEN** the state becomes `person` and the host receives `deskduet:state` with `by` `person`

#### Scenario: Host is told about a take over
- **WHEN** the host has asked for the state and the person clicks on the desktop
- **THEN** the host receives `deskduet:state` with `by` `person`

## REMOVED Requirements

### Requirement: Agent pause API
**Reason**: The pause is now the `person` control state; one state, not two.
**Migration**: run with `MODE=agent`; `POST /api/agent/pause {"paused":true}` becomes `PUT /api/control {"by":"person"}`, `{"paused":false}` becomes `{"by":"agent"}`, and `agentPaused` in `/api/state` becomes `control == "person"`.
