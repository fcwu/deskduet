## MODIFIED Requirements

### Requirement: Floating dock
The web client SHALL replace noVNC's side control bar with a dock at the top center of the page. The dock SHALL show the connection state and screen size, and SHALL have controls for: sound (only while the WebRTC picture is shown), the on-screen keyboard (touch devices only), extra keys (Ctrl, Alt, Windows, Tab, Esc, Ctrl+Alt+Del), clipboard, fit desktop to window, full screen, settings, and pin. The settings popover SHALL have "Resize desktop with window", local scaling, quality and view only, and "Log out" when a web password is set; it SHALL NOT have "Disconnect". Each noVNC control SHALL act through noVNC's own button or setting, so its effect and stored value are the same as in noVNC. "Log out" SHALL end the session through `/api/logout` and show the login page.

While the page is not connected, the dock SHALL be shown, its state SHALL read "Connecting..." before the first connection and "Reconnecting..." after it, and the reason of the last failure, when noVNC reported one, SHALL be its tooltip.

The dock SHALL hide 2 seconds after the pointer leaves it and leave a handle at the top center of the page. It SHALL show again only when the pointer touches the handle or the handle is tapped; the pointer elsewhere along the top edge SHALL NOT show it. It SHALL stay shown while the pointer is over the dock or an open popover, including a pointer that came to rest on the dock while it was sliding in, and while a popover is open. The pin SHALL keep the dock shown and SHALL be remembered by the browser.

Keyboard focus on a control of the hidden dock SHALL show the dock, and the dock SHALL stay shown while one of its controls has the focus. The focused control SHALL have a visible focus ring. Escape SHALL close an open popover and return the focus to the control that opened it; with no popover open it SHALL return the focus to the desktop. Keys pressed in the dock SHALL NOT take over from the agent. The handle is for pointer and touch and SHALL be hidden from assistive technology.

While sound is available and off, the sound control SHALL be highlighted, and a notice "Sound is off" with a "Turn sound on" action SHALL show at the bottom of the page once per page load, for 15 seconds or until the sound is turned on. Clicking a dock control SHALL NOT take keyboard focus from the desktop.

#### Scenario: Dock hides and comes back
- **WHEN** the page has connected and the pointer stays over the desktop for 2 seconds
- **THEN** the dock slides out and a handle remains at the top center; moving the pointer onto the handle shows the dock again, and moving it along the top edge away from the handle does not

#### Scenario: Pointer resting on the dock
- **WHEN** the pointer moves onto the dock while it slides in and then stops moving
- **THEN** the dock stays shown until the pointer leaves it

#### Scenario: Pinned dock
- **WHEN** the user pins the dock and reloads the page
- **THEN** the dock stays shown and does not hide

#### Scenario: Sound reminder
- **WHEN** a labwc container's page shows the WebRTC picture with the sound off
- **THEN** the sound control is highlighted and the "Sound is off" notice shows; clicking "Turn sound on" turns the sound on and removes the notice

#### Scenario: Settings through noVNC
- **WHEN** the user turns on view only in the dock's settings
- **THEN** noVNC's view only setting is on, the desktop ignores mouse and keyboard, and the setting survives a reload

#### Scenario: X11 image
- **WHEN** an `xfce4` container's page is open
- **THEN** the dock has no sound control and no sound notice shows

#### Scenario: Log out only with a password
- **WHEN** the container runs without a web password
- **THEN** the dock settings have no "Log out"

#### Scenario: Reconnecting
- **WHEN** the connection drops
- **THEN** the dock slides in with "Reconnecting..." and stays shown until the desktop is back

#### Scenario: Dock with the keyboard
- **WHEN** the dock is hidden and the user presses Tab from the browser's toolbar into the page
- **THEN** the dock slides in with a focus ring on its first control and stays until the focus leaves it

#### Scenario: Escape
- **WHEN** the user opens Settings with Enter and presses Escape twice
- **THEN** the first Escape closes the popover with the focus back on Settings, and the second gives the focus to the desktop

## ADDED Requirements

### Requirement: Contrast and landmarks
Text on the login page, the Agent tokens page, the dock, the top bar, and the approval and handoff cards SHALL have a contrast of at least 4.5:1 against a solid background behind it, in the light and the dark theme where a page has both. Disabled controls are exempt. The login page, the desktop page and the Agent tokens page SHALL each have one main landmark.

#### Scenario: Log-in button
- **WHEN** the login page is open
- **THEN** the white label on the log-in button has a contrast of at least 4.5:1

#### Scenario: Agent tokens in the dark theme
- **WHEN** the browser prefers the dark theme and the Agent tokens page shows a warning
- **THEN** the warning text has a contrast of at least 4.5:1
