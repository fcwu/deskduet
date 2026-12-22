## ADDED Requirements

### Requirement: Observations
vncd SHALL keep every screenshot it hands to an agent as an observation: the MCP `screenshot` tool, `GET /api/screenshot` and `wait` with `screenshot: true`. Each observation SHALL get an id `obs_N`, N counting up from 1, and SHALL hold the screen and the active window with its geometry at that moment. vncd SHALL keep the 32 newest. The MCP `screenshot` result SHALL say `observation obs_N` in its text and carry `structuredContent.observation_id`; `GET /api/screenshot` SHALL send it in `X-Observation-Id`; `wait` SHALL carry `observation_id` next to its picture.

#### Scenario: Screenshot id
- **WHEN** an MCP client calls `screenshot` twice
- **THEN** the second result carries an `observation_id` greater by one than the first

### Requirement: Observation check
vncd SHALL read `OBSERVATION_CHECK`: `off`, `implicit` or `strict`, `implicit` when unset with `MODE=agent` and `off` otherwise; any other value SHALL stop vncd with an error naming the variable. `GET /api/state` SHALL report it as `data.config.observationCheck`.

Unless it is `off`, input from the MCP tools `click`, `move`, `drag`, `scroll`, `key` and `type`, and every action list of `POST /api/input` that holds an action other than `wait`, SHALL be bound to an observation: the one its optional `observation_id` names, or else the latest. Before any of the input runs vncd SHALL refuse it when:
- `observation_id` names no kept observation;
- the control state changed since the observation;
- the screen size changed;
- the active window, or its position or size, differs from the observation's;
- around any point the input aims at, a 48x48 square centered on the point, the screen differs from the observation by more than the cursor-sized allowance `wait` uses. A drag aims at both ends; a click or scroll without x and y, a key and text aim at no point.

With `strict`, input SHALL also be refused when no screenshot was taken yet. With `implicit` it SHALL run unchecked then.

A refused MCP tool SHALL return a result with `isError: true` whose text starts with `Stale observation`, with `structuredContent` `{"error":"stale_observation","observation_id":ID,"reason":R}`. A refused `POST /api/input` SHALL answer `409` with `{"code":409,"errorMessage":M,"error":"stale_observation","observationId":ID,"reason":R}`. Nothing of the refused input SHALL run.

#### Scenario: Dialog under the click
- **WHEN** an agent takes a screenshot, a dialog opens where it is about to click, and it clicks there without `observation_id`
- **THEN** the click is refused as a stale observation naming the screenshot's id and the point, and nothing is clicked

#### Scenario: Change elsewhere
- **WHEN** the screen changed only far from the point of the next click
- **THEN** the click runs

#### Scenario: New screenshot
- **WHEN** a refused agent takes a new screenshot and clicks at the same point
- **THEN** the click runs

#### Scenario: Hand back
- **WHEN** an agent took a screenshot, the person took over and handed back, and the agent clicks
- **THEN** the click is refused as a stale observation

#### Scenario: Strict without a screenshot
- **WHEN** `OBSERVATION_CHECK=strict` and an agent posts a click to `/api/input` before any screenshot
- **THEN** the response is 409 and nothing is clicked

#### Scenario: Off
- **WHEN** `OBSERVATION_CHECK=off`
- **THEN** input runs whatever changed on the screen
