## MODIFIED Requirements

### Requirement: Input API
`POST /api/input` SHALL accept `{"actions": [...]}` and perform the actions in order. Supported actions: `move` (`x`, `y`), `click` (optional `x`, `y`, `button` of `left`, `middle` or `right`, `count`), `down` and `up` (`button`), `drag` (`from`, `to` as `[x, y]`; the pointer SHALL pass through intermediate points with the button held, so window managers and toolkits recognise the drag), `scroll` (optional `x`, `y`, `dx`, `dy` in wheel clicks), `key` (`keys` in xdotool syntax such as `ctrl+shift+t`), `type` (`text`), `wait` (`ms` up to 10000). Coordinates are screen pixels. The gateway SHALL validate the whole list before performing any action and answer 400 with an error message for unknown actions, unknown key names, coordinates outside the screen, more than 100 actions or more than 10000 characters of text.

The display server SHALL have handled every action by the time the response is sent, so a button or key that the list presses and releases is up when the client gets the answer. Only a `down` without a later `up` leaves a button held.

#### Scenario: Type Chinese text
- **WHEN** a text editor has focus and a client posts `{"actions":[{"type":"type","text":"中文 hello"}]}`
- **THEN** the editor shows `中文 hello`

#### Scenario: Invalid list
- **WHEN** a client posts a `click` followed by `{"type":"key","keys":"ctrl+nosuchkey"}`
- **THEN** the response is 400 naming `nosuchkey` and the click is not performed

#### Scenario: Drag ends with the button up
- **WHEN** a client posts `{"actions":[{"type":"drag","from":[300,300],"to":[400,400]}]}` and the response arrives
- **THEN** no mouse button is held, and the next `click` reaches the application as a click
