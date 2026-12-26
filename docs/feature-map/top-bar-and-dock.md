# Top bar and dock

The controls around the desktop in the page: the floating dock, the top bar that replaces it, and what an embedding page can do.

Specs: web-gateway: Floating dock, Contrast and landmarks, Top bar, Top bar postMessage interface, Web client clipboard sync, Clipboard channel, Live fit-to-window button, Resize with the browser window, Resize API, Web client file drop, File upload API, Taking over and handing back in the web client.

## Sub-features

- dock: floats at the top center, slides away two seconds after the pointer leaves, pin keeps it. Buttons carry `data-action`; popovers are `pop:<name>`, such as `pop:settings`.
- settings popover: Resize desktop with window, scaling, quality, view only, Agent tokens (Manage), browser tasks, Log out.
- sound: the speaker button on WebRTC flavors; starts muted on every load.
- top bar: shown with `?bar=`, `TOP_BAR`, or `MODE=agent` (`control,recording,activity`). Items `control`, `recording`, `activity`, `keys`, `clipboard`, `resize`, `fullscreen`, `settings`, `logout`; `all` and `none`. Buttons carry `data-item`.
- clipboard: both directions; automatic sync needs HTTPS or `localhost`.
- resize: the desktop follows the window unless turned off or `RESOLUTION` is set; `/resize` and the fit button.
- file drop: dropping files on the page uploads them with `POST /api/upload?name=` into the home.
- iframe interface: `deskduet:get`, `deskduet:takeover`, `deskduet:handback` in, `deskduet:state` out, to the origin of the last message.

## Every control on the page

The dock (`#vncd_dock`, inside the noVNC iframe) from left to right, then what the page draws outside it. "Check" is the least a sweep does with each.

| Control | Selector | Check |
|---|---|---|
| connection status | `.vncd_dock_status` first | "Connecting...", then "Connected · <width>×<height>". Without `WEB_PASSWORD`, `docker restart` shows "Reconnecting..." and returns to Connected without a reload; with it, the restart ends the session and the page shows the login page |
| agent status and Take over / Hand back | `.vncd_dock_agent`, `[data-action="control"]` | "Agent idle", "Agent working · <last action>" for 10 s after an action, in either mode while no top bar shows. The pill that switches control is there with `MODE=agent` only; with the default bar the bar's `control` item shows the same; see [take-over](take-over.md) |
| sound | `[data-action="sound"]` | WebRTC flavors only, after the video plays: "Turn sound on" unmutes; reloading mutes again |
| sound-off notice | `#vncd_dock_notice` | WebRTC flavors: "Sound is off" at the bottom with a button that turns it on; gone once sound is on |
| Show keyboard | `[data-action="keyboard"]` | on a touch device opens the on-screen keyboard; typing reaches the desktop |
| Move/Drag viewport | `[data-action="drag"]` | with Scale to window off and a desktop larger than the window, dragging pans instead of sending a drag |
| Extra keys | `[data-action="pop:keys"]` | Ctrl, Alt and Win toggle and stay held until pressed again, so Ctrl on plus a desktop key sends the chord; Tab, Esc and Ctrl+Alt+Del send once |
| Clipboard | `[data-action="pop:clipboard"]` | text copied on the desktop appears; text typed here goes to the desktop |
| Activity | `[data-action="pop:activity"]` | see [recording](recording.md) |
| Fit desktop to window | `[data-action="fit"]` | resizes the desktop to the window once, when it can be resized |
| Full screen | `[data-action="fullscreen"]` | enters and leaves full screen |
| Settings | `[data-action="pop:settings"]` | Scale to window, Resize desktop with window, Quality slider (0–9), View only (input stops reaching the desktop), Agent tokens Manage, Browser tasks (only while a task is open), Log out (only with `WEB_PASSWORD`) |
| pin | `[data-action="pin"]` | the dock stays shown after the pointer leaves |
| handle | `#vncd_dock_handle` | after the dock hides, pointing at it or tapping it brings the dock back; it takes no keyboard focus |
| keyboard | any `#vncd_dock` control | Tab from the browser toolbar shows the hidden dock with a focus ring; it stays while focused; Enter opens a popover, Escape closes it, a second Escape returns to the desktop |
| drop overlay | `#vncd_drop_overlay` | appears while files are dragged over the page |
| upload status | noVNC status line | "Uploading <name> N%", then "Saved to the home directory: <names>", or the error per file |
| fixed size | Resize desktop with window, Fit desktop to window | with `RESOLUTION` set both are disabled with the tooltip "The screen size is fixed by the RESOLUTION environment variable" |
| agent pointer | `#vncd_agent_pointer` in `#vncd_agent_layer` | "Agent" label and a ripple where the agent clicks, only while the agent is in control |
| approval and handoff cards | `#vncd_approvals` | see [approvals](approvals.md) and [browser](browser.md) |
| WebRTC video | `#vncd_webrtc_video` | see [flavors](flavors.md) |
| IME field | `#vncd_ime` | see [flavors](flavors.md) |

The top bar (`#vncd_bar`, in the page itself) shows the items listed under Sub-features; `activity`, `keys`, `clipboard` and `settings` open the dock's popovers in the frame.

## How to reach it

Open the page. With `MODE=person` and no `TOP_BAR` the dock shows; add `?bar=all` to see every bar item. Embed the page in an `<iframe>` on the same site to test `postMessage`.

## Driving it

In a scripted browser, the top bar is in the page and the dock is inside the noVNC iframe:

```js
document.querySelectorAll('#vncd_bar [data-item]');            // bar items
const d = document.querySelector('#vncFrame').contentDocument;
d.querySelector('[data-action="pop:settings"]').click();     // open settings
d.querySelector('[data-action="tokens"]').click();            // Agent tokens
```

- `?bar=activity,logout` shows exactly those two; `?bar=none` shows neither bar nor dock.
- Turn off Resize desktop with window, reload: the choice stays (it is in the browser's storage).
- Drop a file, then `mcp.sh read_file '{"path":"<name>"}'` or `exec ls`: it is in the home; a second drop with the same name gets `name (1).ext`.
- From a host page: post `deskduet:get` and log the `deskduet:state` answer.

## Gotchas

- Dock selectors run against the page find nothing, and bar selectors run inside the iframe find nothing.
- The dock hides itself; a screenshot taken two seconds after the pointer left shows only the handle.
- Automatic clipboard sync silently does nothing on plain HTTP to a non-localhost host.
- With `WEB_PASSWORD`, the cookie is `SameSite=Strict`: an iframe host on another site gets the login page and never a state message.
- `control` appears only with `MODE=agent`.
- The desktop keeps Tab while it has the focus. To reach the dock with the keyboard, start from the browser's address bar; focusing a control from a script does not show whether Tab reaches it.
- The dock does not hide while one of its controls has the focus, while a popover is open, while pinned, while the agent is working, or while the person has taken over; a check of auto-hide needs none of those.
- Show keyboard does nothing visible on a desktop browser without touch; test it with a touch device or the mobile emulation.
