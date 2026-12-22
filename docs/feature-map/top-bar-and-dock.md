# Top bar and dock

The controls around the desktop in the page: the floating dock, the top bar that replaces it, and what an embedding page can do.

Specs: web-gateway: Floating dock, Top bar, Top bar postMessage interface, Web client clipboard sync, Clipboard channel, Live fit-to-window button, Resize with the browser window, Resize API, Web client file drop, File upload API, Taking over and handing back in the web client.

## Sub-features

- dock: floats at the top center, slides away two seconds after the pointer leaves, pin keeps it. Buttons carry `data-action`; popovers are `pop:<name>`, such as `pop:settings`.
- settings popover: Resize desktop with window, scaling, quality, view only, Agent tokens (Manage), browser tasks, Log out.
- sound: the speaker button on WebRTC flavors; starts muted on every load.
- top bar: shown with `?bar=`, `TOP_BAR`, or `MODE=agent` (`control,recording,activity`). Items `control`, `recording`, `activity`, `keys`, `clipboard`, `resize`, `fullscreen`, `settings`, `logout`; `all` and `none`. Buttons carry `data-item`.
- clipboard: both directions; automatic sync needs HTTPS or `localhost`.
- resize: the desktop follows the window unless turned off or `RESOLUTION` is set; `/resize` and the fit button.
- file drop: dropping files on the page uploads them with `POST /api/upload?name=` into the home.
- iframe interface: `deskduet:get`, `deskduet:takeover`, `deskduet:handback` in, `deskduet:state` out, to the origin of the last message.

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
