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
In `MODE=agent`, while the state is `agent`, the person's first trusted button press, wheel or key press on the desktop in the web client, any key including a lone modifier such as Shift or Ctrl, SHALL send `PUT /api/control {"by":"person"}` at once, with no prompt; pointer movement alone SHALL NOT. Input on the bar or the dock SHALL NOT take over. Text that the input method bridge sends to `/api/type` with `X-Vncd-Client: page` SHALL set the state to `person` in vncd before it is typed. In `MODE=person` the web client SHALL neither take over nor show "Take over" or "Hand back". Handing back SHALL only happen from the UI: the dock and the bar SHALL show "Hand back" while the state is `person`, which sends `PUT /api/control {"by":"agent"}`, and "Take over" while it is `agent`, which sends `{"by":"person"}`. The dock SHALL read "Taken over" while the state is `person`.

#### Scenario: Click on the desktop
- **WHEN** the state is `agent` and the person clicks on the desktop
- **THEN** the state becomes `person` and the agent's next input gets 423

#### Scenario: Moving the mouse does not take over
- **WHEN** the state is `agent` and the person only moves the mouse over the desktop
- **THEN** the state stays `agent`

#### Scenario: A lone modifier key takes over
- **WHEN** the state is `agent` and the person presses only Shift with the desktop focused
- **THEN** the state becomes `person`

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
The web client SHALL show a top bar above the desktop when the page URL has a `bar` parameter, or else when `data.config.topBar` is set; the URL SHALL win. The value SHALL list item names separated by commas: `control` (who is in control, with "Take over" or "Hand back"; only in `MODE=agent`, dropped in `MODE=person`), `recording` (a dot lit while `recording` is true), `activity` (the last agent action and a button that opens the Activity panel), `keys` (the dock's extra keys: Ctrl, Alt, Win, Tab, Esc, Ctrl+Alt+Del), `clipboard`, `resize` (fit the desktop to the window, shown only where noVNC offers it), `fullscreen`, `settings` (the dock's settings: scaling, quality, view only) and `logout` (only with a web password). The bar SHALL show exactly the chosen items. `all` SHALL show every item that applies, unknown names SHALL be ignored, and `none` SHALL show neither bar nor dock. Every item SHALL have a tooltip saying what it shows or does. While a bar or `none` is chosen the dock SHALL NOT show; the agent pointer overlay and taking over SHALL still work. With no bar chosen the dock SHALL show as before. The desktop SHALL fit in the space below the bar. A popover the bar opens SHALL show right under the bar's button that opened it, kept inside the page; popovers opened from the dock SHALL keep their place. Inside an `<iframe>` the bar SHALL be compact.

#### Scenario: Agent mode default
- **WHEN** vncd runs with `MODE=agent` and the page is opened without `bar`
- **THEN** the bar shows control, recording and activity, and the dock does not show

#### Scenario: Person mode default
- **WHEN** vncd runs with `MODE=person` and the page is opened without `bar`
- **THEN** the dock shows without "Take over", and no bar shows

#### Scenario: Every item in person mode
- **WHEN** vncd runs with `MODE=person` and the page is opened with `?bar=all`
- **THEN** the bar shows recording, activity, keys, clipboard, resize where it applies, fullscreen, settings, and logout when a web password is set, but not control

#### Scenario: Dock functions from the bar
- **WHEN** the page is opened with `?bar=all` and the person clicks `keys`, then `settings`
- **THEN** the dock's Extra keys popover opens, then its Settings popover, while the dock itself stays hidden

#### Scenario: Popover under its button
- **WHEN** the bar shows `keys`, `clipboard`, `activity` and `settings` and the person clicks one of them
- **THEN** its popover opens right under that button, left-aligned with it, or right-aligned with it when it would not fit to the button's right, and wholly inside the page

#### Scenario: Dock popovers unchanged
- **WHEN** no bar is chosen and the person opens a popover from the dock
- **THEN** it opens under the dock as before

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

### Requirement: Agent pointer only while the agent is in control
The web client SHALL draw the agent's pointer and its "Agent" label only while the agent is working and the person has not taken over. While the control state is `person` the pointer SHALL NOT show, even where the agent last clicked.

#### Scenario: Pointer hidden after a take over
- **WHEN** the agent clicked at a point and the person then takes over
- **THEN** the agent pointer and its label disappear

#### Scenario: Pointer back after hand back
- **WHEN** the person hands back and the agent acts again
- **THEN** the agent pointer shows where the agent acted

### Requirement: Agent action for tools without input
The MCP tools `exec`, `write_file` and `clipboard_set` SHALL each set `data.agentAction` in `/api/state`, ending a waiting long poll, with text that never holds the command, the file's content or the clipboard text: "Ran a command", "Wrote <file name>" with the path's last component only, and "Set the clipboard". A tool refused because the person took over SHALL NOT change it. The agent pointer position SHALL be kept.

#### Scenario: A command
- **WHEN** an agent calls `exec` with `cat secret`
- **THEN** `agentAction.text` is `Ran a command`

#### Scenario: A file
- **WHEN** an agent calls `write_file` with path `docs/notes.txt`
- **THEN** `agentAction.text` is `Wrote notes.txt`

#### Scenario: Refused while taken over
- **WHEN** the person has taken over and an agent calls `clipboard_set`
- **THEN** `agentAction` does not change

### Requirement: Activity panel in the web client
The Activity panel SHALL label its recording choices Off, Agent and All, where All is `RECORD=all`, with a tooltip on each saying what it records. It SHALL show at most the 20 newest records, newest first. It SHALL open scrolled to the newest record and, while the list is scrolled to the top, keep the newest in view as records arrive. A click on a record's picture SHALL show it full size over the desktop in the same page, without leaving the page; a click or Escape SHALL close it, and that Escape SHALL NOT reach the desktop or take over.

#### Scenario: Labels
- **WHEN** the person opens the Activity panel
- **THEN** the choices read Off, Agent and All, and All's tooltip says it records the person's clicks and keys too

#### Scenario: Twenty records
- **WHEN** more than 20 records exist and the panel opens
- **THEN** it lists the 20 newest

#### Scenario: Opens at the newest
- **WHEN** the panel opens and new records arrive while it is scrolled to the top
- **THEN** the newest record stays in view at the top

#### Scenario: Picture in the page
- **WHEN** the person clicks a record's picture
- **THEN** the picture shows full size over the desktop, the desktop page stays loaded, and Escape closes it

### Requirement: Waiting for a new window to settle
`wait` over MCP and `POST /api/wait` SHALL accept `change_first` (boolean, default `false`) with `until` `idle`. With it, the idle time SHALL only start counting once the screen has changed from the reference, which is the agent's last screenshot, or the screen when the call starts with `since` `now` or when there was no screenshot; `timeout_ms` SHALL still apply, and a wait that saw no change SHALL answer `timed_out` true and `changed` false. Without it `until` `idle` SHALL behave as before, returning on a screen that stays still for `idle_ms`. `change_first` with `until` `change` SHALL be refused with 400, and `since` with `until` `idle` SHALL be accepted only with `change_first`. The descriptions of the MCP `wait` and `exec` tools SHALL tell agents to wait with `until` `idle` and `change_first` after launching an app or opening a page.

#### Scenario: A browser opened by exec
- **WHEN** an agent calls `exec` with `xdg-open https://example.com` and right after it `wait` with `until` `idle` and `change_first` true
- **THEN** the wait returns only after the browser window was drawn and stayed still for `idle_ms`, with `changed` true

#### Scenario: Default idle unchanged
- **WHEN** the screen stays still and an agent waits with `until` `idle` and no `change_first`
- **THEN** the wait returns after `idle_ms` with `changed` false

#### Scenario: No change comes
- **WHEN** an agent waits with `until` `idle`, `change_first` true and `timeout_ms` 2000 and the screen never changes
- **THEN** the wait returns after 2000 ms with `timed_out` true and `changed` false

#### Scenario: Wrong use
- **WHEN** an agent waits with `until` `change` and `change_first` true
- **THEN** the request is refused as a bad request

## REMOVED Requirements

### Requirement: Agent pause API
**Reason**: The pause is now the `person` control state; one state, not two.
**Migration**: run with `MODE=agent`; `POST /api/agent/pause {"paused":true}` becomes `PUT /api/control {"by":"person"}`, `{"paused":false}` becomes `{"by":"agent"}`, and `agentPaused` in `/api/state` becomes `control == "person"`.
