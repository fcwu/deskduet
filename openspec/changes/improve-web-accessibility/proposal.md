## Why

With only a keyboard, the dock could not be used once it hid: Tab still moved through its buttons, but they were transparent and nothing showed where the focus was. White text on the accent orange `#e95420` has a contrast of 3.65:1, below the 4.5:1 of WCAG 2.2 AA, on the log-in button and other controls. On the Agent tokens page the muted text (3.54:1, light theme) and the warnings (3.44:1, dark theme) were too faint as well. None of the pages had a main landmark.

## What Changes

- Keyboard focus shows the hidden dock and keeps it shown, with a visible focus ring. Escape closes an open popover, and from the dock returns to the desktop. The handle is for pointer and touch only and is hidden from assistive technology, since the dock's buttons are reachable themselves.
- Orange behind white text becomes `#cc4413` (4.77:1) on the login page, the dock, the top bar, the approval cards and the agent's pointer label. Dots, borders, icons and switches keep `#e95420`.
- Buttons in the settings popover, such as Manage and a browser task's Take over, get the dock's own style instead of the browser's default, and a held key in Extra keys shows white text.
- The Agent tokens page uses colors of at least 4.5:1 in the light and dark theme.
- The login page, the desktop page and the Agent tokens page have a `<main>`.

## Capabilities

### Modified Capabilities
- `web-gateway`: the floating dock works with the keyboard; new requirement on contrast and landmarks.

## Impact

- `frontend/index.html`, `frontend/tokens.html`, `frontend/static/vncd-dock.js`, `frontend/static/vncd-bar.js`, `vncd/src/login.html`.
- The desktop keeps Tab while it has the focus, so the dock is reached from the browser's own toolbar. A shortcut to leave the desktop is not part of this change.
