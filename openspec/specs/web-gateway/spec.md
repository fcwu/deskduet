# web-gateway Specification

## Purpose
Defines the HTTP and HTTPS interface of the container: the browser VNC client, the API it uses for health, state and resizing, the WebRTC stream with sound on Wayland, and access control.

## Requirements

### Requirement: Web client
The gateway SHALL serve the web client on port 80 (`HTTP_PORT` overrides it). It SHALL serve HTTP on no other port. Opening `/` SHALL show the remote desktop in the browser and connect automatically, using the noVNC client against the `websockify` endpoint relative to the page path.

The web client SHALL NOT show noVNC's connect dialog, transition overlay, status popups or credentials dialog at any time. When the VNC connection drops or a connection attempt fails, the page SHALL connect again by itself, without a reload and without a click, waiting 1, 2 and 4 seconds before the first three attempts and 5 seconds before each later one, and SHALL keep trying until a connection succeeds; a successful connection SHALL reset the waits. When the noVNC frame itself fails to load, the page SHALL load it again. While `vncd` is unreachable, the page SHALL keep asking `/api/state` with the same waits and SHALL NOT give up, so that once it is back the desktop follows the window size again. When the web session has ended, the page SHALL show the login page.

#### Scenario: Open in a browser
- **WHEN** a browser opens `http://host:6080/` on a container published with `-p 6080:80`
- **THEN** the desktop is visible and responds to mouse and keyboard input

#### Scenario: Container restart without a web password
- **WHEN** the page is connected and the container is stopped for 20 seconds and started again
- **THEN** the page shows the desktop again without a click, at the size of the browser window, and no noVNC dialog, overlay or error message appears during the outage

#### Scenario: VNC server restart
- **WHEN** the page is connected and the VNC server process is killed, so that `vncd` restarts it
- **THEN** the page shows the desktop again without a click, and no noVNC dialog or overlay appears

#### Scenario: Session ended by a restart
- **WHEN** a web password is set, the page is connected, and the container is restarted
- **THEN** the page shows the login page

#### Scenario: One web port
- **WHEN** a container runs with the default settings
- **THEN** vncd listens for HTTP on port 80 only, and nothing listens on ports 6079 and 6081

### Requirement: VNC over WebSocket
A WebSocket upgrade on any path ending in `/websockify` SHALL be bridged to the VNC server on 127.0.0.1:5900. The gateway SHALL select the `binary` subprotocol when the client offers it. The gateway SHALL complete the RFB security handshake with the VNC server itself: it SHALL use the None security type when the server offers it, otherwise VNC authentication with `VNC_PASSWORD`, otherwise Apple Remote Desktop authentication with the desktop user's name and `VNC_PASSWORD`. To the browser it SHALL offer RFB 3.8 with only the None security type, and after both handshakes it SHALL pass binary frames both ways unchanged. When the handshake with the VNC server fails, the gateway SHALL send the browser an RFB security failure with a reason and close the connection. Closing either side SHALL close the other.

#### Scenario: noVNC connects
- **WHEN** noVNC connects to `ws://host:6080/websockify`
- **THEN** it completes the RFB handshake and shows the desktop

#### Scenario: No VNC password prompt in the browser
- **WHEN** the container runs with `VNC_PASSWORD=secret` in the `xfce4`, `labwc` or `gnome` flavor and the web client connects
- **THEN** the desktop shows without noVNC asking for a password or a user name

### Requirement: State API
`GET /api/state` SHALL return `{"code":200,"data":{"id":N,"width":W,"height":H,"config":{"fixedResolution":bool,"sizeChangedCount":C,"webrtcAvailable":bool,"webPassword":bool}}}`, where `webrtcAvailable` is true in the Wayland flavors (`labwc`, and `gnome` on `ubuntu:26.04`) when the WebRTC UDP socket is bound, and `webPassword` is true when a web password is set. `config` SHALL NOT carry `videoAvailable` or `vncUsername`. When the query parameter `id` is greater than or equal to the current state id, the request SHALL wait up to 30 seconds for a state change (health, size or restart) before answering. The query parameter `video` SHALL be accepted and ignored.

#### Scenario: Long polling
- **WHEN** a client requests `/api/state?id=<current id>` and nothing changes
- **THEN** the response arrives after about 30 seconds with the same id

#### Scenario: Immediate answer for stale id
- **WHEN** a client requests `/api/state?id=-1`
- **THEN** the response arrives immediately

#### Scenario: WebRTC flag
- **WHEN** a client requests `/api/state?id=-1` from a `labwc` container or a `gnome` container on `ubuntu:26.04`
- **THEN** `config.webrtcAvailable` is `true` and `config` has no `videoAvailable`

#### Scenario: Password-only login on labwc
- **WHEN** a `labwc` container runs with `VNC_PASSWORD` and a browser opens the web client
- **THEN** the web client connects without asking for a user name or a password, and `config` has no `vncUsername`

### Requirement: Health API
`GET /api/health` SHALL return status 200 with body `success` when every supervised program is running, and status 503 otherwise. It SHALL need no credentials when a web password is set, so the image health check, which asks `HTTP_PORT` on 127.0.0.1, works. vncd SHALL NOT listen on a port of its own for it, and no listener SHALL serve any other API path without the web password when one is set.

#### Scenario: Docker health
- **WHEN** the desktop has been up for 30 seconds
- **THEN** `docker inspect` reports the container health as `healthy`

#### Scenario: Health with a web password
- **WHEN** a container runs with `WEB_PASSWORD` and a client without credentials requests `/api/health` and `/api/state`
- **THEN** the first answers `success` and the second 401, and nothing listens on port 6079

#### Scenario: Another web port
- **WHEN** a container runs with `HTTP_PORT=8080` and `WEB_PASSWORD`
- **THEN** `docker inspect` reports the container as `healthy`

### Requirement: Resize API
`GET /api/reset?w=W&h=H` SHALL change the screen size to WxH without restarting the desktop: it sets the size of the running X screen through RANDR, checks that the screen has that size and sets it again when the desktop changed it back, at most 3 times. If the size is still wrong or RANDR fails, it SHALL restart the X group (Xvnc and the desktop session) at WxH instead. It SHALL increment `sizeChangedCount`, wait up to 40 seconds for all programs to be running, and return `{"code":200}`; on timeout it SHALL return `{"code":500,"errorMessage":...}`. Without `w` and `h` it SHALL restart the X group at the current size. Sizes outside 1..8192 SHALL return `{"code":400,...}`. `GET /resize` SHALL reset `sizeChangedCount` to 0 and redirect the browser to the client page, so the client resizes the screen to the window again.

#### Scenario: Adaptive resolution
- **WHEN** the web client opens in a 1400x900 browser viewport without `RESOLUTION`
- **THEN** the X screen becomes 1400x900 and the page shows the desktop at that size

#### Scenario: Re-fit after a window resize
- **WHEN** the user opens `/resize` after enlarging the browser window
- **THEN** the screen is resized to the new window size

#### Scenario: Live resize keeps the connection
- **WHEN** noVNC is connected, a terminal window is open, and `api/reset?w=1600&h=900` is called
- **THEN** noVNC shows a 1600x900 desktop over the same connection, without a disconnect, and the terminal window is still open

#### Scenario: Fallback restart
- **WHEN** the RANDR resize fails
- **THEN** the X group restarts at the requested size and the response is `{"code":200}`

### Requirement: Relative URL root
When `RELATIVE_URL_ROOT=prefix` is set, every path SHALL also be served under `/prefix/`, including the API and the WebSocket endpoint, so the container can sit behind a reverse proxy that forwards a sub-path unchanged.

#### Scenario: Sub-path deployment
- **WHEN** the container starts with `RELATIVE_URL_ROOT=approot` and a browser opens `/approot/`
- **THEN** the desktop is shown and the WebSocket connects to `/approot/websockify`

### Requirement: Clipboard channel
A WebSocket upgrade on `/api/clipboard` SHALL carry the desktop clipboard as UTF-8 text in JSON text frames. On connect the gateway SHALL send `{"text": T, "initial": true}` with the current desktop clipboard text (empty when there is none). When the desktop clipboard changes, it SHALL send `{"text": T, "initial": false}` to every connected client except the one the change came from. A client message `{"text": T}` SHALL set the desktop clipboard to `T`. Text larger than 1 MiB of UTF-8 and malformed messages SHALL be ignored without closing the connection. The endpoint SHALL be subject to the web password and `RELATIVE_URL_ROOT` like the other API paths.

#### Scenario: Initial text
- **WHEN** the desktop clipboard holds `你好` and a client connects to `/api/clipboard`
- **THEN** the first message is `{"text":"你好","initial":true}`

#### Scenario: Browser sets the clipboard
- **WHEN** a client sends `{"text":"中文 hello"}`
- **THEN** the desktop clipboard holds `中文 hello` and every other connected client receives `{"text":"中文 hello","initial":false}`

#### Scenario: Oversized text
- **WHEN** a client sends text larger than 1 MiB
- **THEN** the desktop clipboard is unchanged and the connection stays open

#### Scenario: Authentication
- **WHEN** `WEB_PASSWORD` is set and a client opens `/api/clipboard` without credentials
- **THEN** the upgrade is refused with 401

### Requirement: Web client clipboard sync
The web client SHALL exchange clipboard text with the desktop only through `/api/clipboard`, never through the RFB cut-text messages, so text outside Latin-1 survives both ways. When the async Clipboard API is available (a secure context: HTTPS or `localhost`):
- when the VNC view gains focus, the client SHALL read the browser clipboard and send it if it differs from the text last synced with the desktop;
- when the desktop clipboard changes, the client SHALL write the text to the browser clipboard, at once if the page has focus or else on the next focus, in which case it SHALL NOT read the browser clipboard on that focus;
- the initial text SHALL NOT be written to the browser clipboard.
In every context the noVNC clipboard panel SHALL show the latest desktop text, and editing it SHALL set the desktop clipboard.

#### Scenario: Copy in the desktop, paste in the browser
- **WHEN** the user selects `桌面 desktop` in a desktop application and presses Ctrl+C in Chrome on `http://localhost:6080/`
- **THEN** the browser clipboard holds `桌面 desktop` and pasting into a page outside the VNC view shows it unchanged

#### Scenario: Copy in the browser, paste in the desktop
- **WHEN** the user copies `瀏覽器 browser` outside the VNC view, clicks into the VNC view and presses Ctrl+V in a desktop text editor
- **THEN** the editor shows `瀏覽器 browser`

#### Scenario: Insecure context
- **WHEN** the page is opened over plain HTTP on a host other than `localhost`
- **THEN** typing `中文` into the noVNC clipboard panel sets the desktop clipboard to `中文`, and desktop copies appear in the panel

### Requirement: Reverse proxy
The gateway SHALL work behind a reverse proxy that terminates TLS and forwards requests, including WebSocket upgrades, to `HTTP_PORT` over plain HTTP. The web client SHALL derive the WebSocket scheme, host, port and path from the page URL, so that a page loaded over `https://` connects to `wss://` on the same origin. Together with `RELATIVE_URL_ROOT`, the gateway SHALL work when the proxy forwards a sub-path unchanged.

#### Scenario: Caddy with an internal certificate
- **WHEN** Caddy with `tls internal` proxies `https://localhost:8443/` to the container's HTTP port and Chrome opens that URL
- **THEN** the desktop is shown, noVNC connects over `wss://localhost:8443/websockify`, and the clipboard syncs both ways

#### Scenario: Sub-path behind a proxy
- **WHEN** a proxy forwards `https://example.test/desk/` unchanged to a container started with `RELATIVE_URL_ROOT=desk`
- **THEN** the desktop is shown and the WebSocket connects to `wss://example.test/desk/websockify`

### Requirement: Live fit-to-window button
The dock of the web client SHALL have an icon button with the tooltip "Fit desktop to window", placed before the full screen button. Clicking it SHALL make the client page send `GET api/reset?w=W&h=H` with the size of the VNC view and show "Resizing the desktop to WxH..." until the request returns, without asking for confirmation. The client SHALL NOT reload the page or the noVNC frame afterwards: noVNC keeps its connection and shows the desktop at the new size with its windows. When `RESOLUTION` is set, the button SHALL be disabled and its tooltip SHALL say that the screen size is fixed by `RESOLUTION`. When noVNC is opened without the client page around it, the button SHALL be hidden. The tooltip strings SHALL go through noVNC's localization function.

#### Scenario: Resize to the window
- **WHEN** the desktop is 1024x768 with a terminal window open, the browser's VNC view is 1400x900, and the user clicks the button
- **THEN** `api/reset?w=1400&h=900` is sent, the desktop becomes 1400x900, the terminal window is still open, and noVNC shows it without reconnecting or reloading

#### Scenario: Fixed resolution
- **WHEN** the container runs with `RESOLUTION=1920x1080`
- **THEN** the button is disabled and its tooltip says the size is fixed by `RESOLUTION`

### Requirement: Text input API
`POST /api/type` with a JSON body `{"text": T}` SHALL type `T` into the desktop's focused window as key presses, including characters that are not on the desktop keyboard map such as Chinese. It SHALL respond 200 once every character has been typed. The endpoint SHALL be served whether or not `AGENT_API` is enabled. It SHALL be subject to the web password and `RELATIVE_URL_ROOT` like the other API paths, SHALL refuse with 403 a request whose `Sec-Fetch-Site` is neither `same-origin` nor `none`, without comparing `Origin` with `Host`, and SHALL refuse a body that is not `application/json` with 415. A body that is not valid JSON, has no string `text`, or holds more than 4096 characters SHALL be refused with 400 without typing anything. Typing any number of distinct characters SHALL NOT exhaust the desktop keyboard map.

#### Scenario: Chinese text
- **WHEN** a desktop text editor has focus and a client posts `{"text":"中文輸入"}` to `/api/type`
- **THEN** the response is 200 and the editor shows `中文輸入`

#### Scenario: Many distinct characters
- **WHEN** a client posts 200 different CJK characters, one request per character
- **THEN** every request returns 200 and the editor shows all 200 characters in order

#### Scenario: Agent API disabled
- **WHEN** `AGENT_API` is not set and a client posts `{"text":"a"}` to `/api/type`
- **THEN** the response is 200

#### Scenario: Cross-site request
- **WHEN** a request to `/api/type` carries `Sec-Fetch-Site: cross-site`
- **THEN** the response is 403 and nothing is typed

#### Scenario: Behind a reverse proxy
- **WHEN** the page is served as `https://desk.example/`, the proxy forwards with `Host: localhost:6080`, and the page posts to `/api/type` with `Sec-Fetch-Site: same-origin`
- **THEN** the response is 200

#### Scenario: Too long
- **WHEN** a client posts a `text` of 4097 characters
- **THEN** the response is 400 and nothing is typed

### Requirement: Web client input method bridge
On devices without touch input, the web client SHALL let the browser's own input method type into the desktop. Key presses that are not part of an input method composition SHALL reach the desktop over RFB as before, including shortcuts with Ctrl, Alt or Cmd. While the input method composes, the client SHALL show the composition text and the browser's candidate window near the last pointer position in the view, and SHALL NOT send the composing keys to the desktop. Text the input method commits SHALL be sent to `/api/type`. Key events that arrive while committed text is being typed SHALL be sent after it, in the order they were pressed. In view-only mode the client SHALL send nothing.

#### Scenario: Cangjie on macOS
- **WHEN** the macOS Cangjie input method is active, a desktop text editor has focus, and the user types the radicals `日` `十` (keys A and J) and Space in the VNC view
- **THEN** the editor shows `早`, and no Latin letters of the radicals appear in it

#### Scenario: Keys without an input method
- **WHEN** the macOS ABC input source is active and the user types `ls -la` and Return in a desktop terminal
- **THEN** the terminal receives the same key events as before this change

#### Scenario: Order after a commit
- **WHEN** the user commits `中` with the input method and presses Space immediately after
- **THEN** the editor shows `中 ` with the space after the character

#### Scenario: View-only
- **WHEN** the view is in view-only mode and the user commits text with the input method
- **THEN** nothing is sent to `/api/type`

### Requirement: Screenshot API
`GET /api/screenshot` SHALL return the current screen as `image/png` with headers `X-Screen-Width` and `X-Screen-Height` holding the screen size. With `max_width` and/or `max_height` the image SHALL be scaled down, keeping the aspect ratio, to fit those bounds; it SHALL never be scaled up.

#### Scenario: Scaled screenshot
- **WHEN** the screen is 1920x1080 and a client requests `/api/screenshot?max_width=1280`
- **THEN** the response is a 1280x720 PNG with `X-Screen-Width: 1920` and `X-Screen-Height: 1080`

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

### Requirement: Window list API
`GET /api/windows` SHALL return `{"code":200,"data":{"active":A,"windows":[...]}}` with one entry per window in the window manager's `_NET_CLIENT_LIST`: `id`, `title` (UTF-8), `class`, and `x`, `y`, `width`, `height` in screen pixels. `active` is the id of `_NET_ACTIVE_WINDOW` or `null`.

#### Scenario: Open terminal
- **WHEN** a terminal titled `終端機` is open and focused
- **THEN** `windows` contains an entry with title `終端機` and `active` is its id

### Requirement: MCP endpoint
`POST /api/mcp` SHALL implement the MCP Streamable HTTP transport without sessions: each request carries one JSON-RPC 2.0 message; requests get an `application/json` response, notifications get 202 with no body, and `GET` gets 405. It SHALL support `initialize`, `ping`, `tools/list` and `tools/call` with the tools `screenshot`, `click`, `move`, `drag`, `scroll`, `key`, `type`, `list_windows` and `wait`, which behave like the HTTP API. `screenshot` SHALL return an image content item and a text item with the screen size. `wait` SHALL return a text item with the answer, structured content with the same fields, and an image content item when a screenshot was asked for. Tool failures SHALL be returned as results with `isError: true`; unknown methods as JSON-RPC error -32601.

#### Scenario: Tool discovery
- **WHEN** an MCP client sends `initialize` and then `tools/list`
- **THEN** the result lists the nine tools with JSON Schema input schemas

#### Scenario: Screenshot tool
- **WHEN** an MCP client calls `screenshot` with `{"max_width":1024}`
- **THEN** the result holds a PNG image at most 1024 pixels wide and the text `screen 1920x1080` for a 1920x1080 screen

#### Scenario: Wait tool
- **WHEN** an MCP client calls `wait` with `{"until":"change","since":"now","timeout_ms":1000}` on an idle desktop
- **THEN** the result says `timed_out` true and holds no image

### Requirement: File upload API
`POST /api/upload?name=N` SHALL store the request body as a file in the desktop user's home directory and return `{"code":200,"data":{"name":S}}`, where `S` is the stored file name. When a file named `N` exists, the gateway SHALL store the body under the first free name of the form `stem (k).ext` (k = 1, 2, ...) and SHALL never overwrite an existing file. The file SHALL appear under its final name only after the whole body was received, owned by the desktop user with mode 0644. The request SHALL be refused with 400 when `N` is missing, empty, `.` or `..`, contains `/` or NUL, or is longer than 255 bytes; with 415 when `Content-Type` is not `application/octet-stream`; and with 403 when a `Sec-Fetch-Site` header is present and is neither `same-origin` nor `none`. The body size SHALL not be limited by the gateway. The endpoint SHALL be subject to the web password and `RELATIVE_URL_ROOT` like the other API paths.

#### Scenario: Upload into the home directory
- **WHEN** `USER=doro` and a client posts `hello` with `name=notes.txt`
- **THEN** `/home/doro/notes.txt` contains `hello`, is owned by `doro`, and the response names `notes.txt`

#### Scenario: Name taken
- **WHEN** `/home/doro/notes.txt` exists and a client posts with `name=notes.txt`
- **THEN** the body is stored as `/home/doro/notes (1).txt` and `notes.txt` is unchanged

#### Scenario: Path in the name
- **WHEN** a client posts with `name=../etc/passwd`
- **THEN** the response is 400 and no file is written

#### Scenario: Cross-site form
- **WHEN** a page on another site posts a form to `/api/upload`
- **THEN** the response is 415 or 403 and no file is written

### Requirement: Web client file drop
Dropping files from the local file manager onto the VNC view SHALL upload each file to `/api/upload`, one after another. While files are dragged over the view, the client SHALL show an overlay saying the files go to the home directory. During an upload the noVNC status bar SHALL show the file name and the percentage; afterwards it SHALL show the stored names or the error. Folders in a drop SHALL be skipped with a message naming them.

#### Scenario: Drop from Finder
- **WHEN** the user drags `report.pdf` from Finder onto the desktop in the browser
- **THEN** `report.pdf` appears in the desktop user's home directory and the status bar says it was saved there

### Requirement: WebRTC streaming
In the Wayland flavors (`labwc`, and `gnome` on `ubuntu:26.04`) `vncd` SHALL stream the screen as H.264 and the `vncd` sink as Opus to browsers over WebRTC. All peers SHALL share one UDP port, `WEBRTC_PORT` (default 8443). The ICE candidate SHALL use `WEBRTC_HOST` when set, and otherwise the host of the signaling request, resolved when it is a name. Encoders SHALL run only while at least one peer is connected and SHALL stop within 10 seconds after the last peer leaves. A new peer SHALL receive a decodable picture within 3 seconds after the connection is up. When the screen size changes, peers SHALL receive the new size without reconnecting. When the UDP port cannot be bound, `vncd` SHALL log a warning and report `webrtcAvailable: false`, and the desktop SHALL keep working over VNC.

#### Scenario: Low-delay picture
- **WHEN** a browser on the same host opens the web client of a `labwc` container, or a `gnome` container on `ubuntu:26.04`, started with `-p 6080:80 -p 8443:8443/udp`
- **THEN** the page shows the desktop through WebRTC, and a window moved through VNC appears in its new place in the video within 300 ms

#### Scenario: Sound
- **WHEN** the user turns sound on in the web client and a desktop application plays a sound
- **THEN** the browser plays it

#### Scenario: Encoder cleanup
- **WHEN** the last browser tab with a WebRTC view is closed
- **THEN** no ffmpeg process remains 15 seconds later

#### Scenario: Port in use
- **WHEN** `WEBRTC_PORT` is already bound inside the container
- **THEN** the log says so, `/api/state` reports `webrtcAvailable: false` and VNC works

### Requirement: WebRTC signaling
`GET /api/webrtc` SHALL upgrade to a WebSocket on which the browser sends an SDP offer for receive-only video and audio and `vncd` answers with an SDP answer. The path SHALL follow the web password and `RELATIVE_URL_ROOT` like the other API paths, SHALL answer 403 when `Sec-Fetch-Site` is `cross-site`, and SHALL answer 404 in the X11 flavors. The UDP socket SHALL drop datagrams that do not belong to a peer created through signaling.

#### Scenario: Cross-site page
- **WHEN** a page on another site opens a WebSocket to `/api/webrtc`
- **THEN** the upgrade is refused with 403

#### Scenario: Password
- **WHEN** the container runs with `WEB_PASSWORD` and a client opens `/api/webrtc` without credentials
- **THEN** the response is 401

### Requirement: Web client WebRTC view
When `api/state` reports `webrtcAvailable`, the web client SHALL show the WebRTC video over the noVNC canvas, scaled the same way, while keyboard and mouse still go through VNC. Sound SHALL start muted and a control SHALL turn it on. When no WebRTC connection is up after 5 seconds, or it drops, the client SHALL remove the video so the VNC picture shows, and SHALL try WebRTC again on the next VNC reconnect. `?webrtc=0` in the URL query or fragment SHALL keep the client on the VNC picture.

#### Scenario: UDP blocked
- **WHEN** the container runs without publishing the UDP port and a browser opens the web client
- **THEN** the desktop shows through VNC within 6 seconds and can be used

#### Scenario: Opt out
- **WHEN** a browser opens `/?webrtc=0` on a `labwc` container
- **THEN** no peer connection is created and the desktop shows through VNC

### Requirement: Resize with the browser window
When the browser window of the client page changes size, the client SHALL send `GET api/reset?w=W&h=H` with the size of the VNC view once the size has not changed for 500 ms, if all of these hold: automatic resize is on, `RESOLUTION` is not set, noVNC is connected, the page is visible, and W x H differs from the screen size the client last asked for or saw. It SHALL NOT reload the page or the noVNC frame, and SHALL NOT show the "Resizing the desktop" message for an automatic resize; a failure SHALL be shown as with the button. At most one resize request SHALL run at a time; a size change during a request SHALL be applied after it returns. When a hidden page becomes visible at a new size, the client SHALL resize then.

noVNC's Settings panel SHALL have a toggle "Resize desktop with window", on by default. The client SHALL keep the choice in the browser's local storage and apply it to later page loads. Turning it on SHALL resize to the current view at once when the sizes differ. When `RESOLUTION` is set, the toggle SHALL be disabled. The label SHALL go through noVNC's localization function. The "Fit desktop to window" button SHALL keep working with the toggle on or off.

#### Scenario: Desktop follows the window
- **WHEN** the toggle is on, the desktop is 1400x900 and the user makes the browser window smaller so the VNC view is 1200x800
- **THEN** about half a second after the window stops changing, the desktop becomes 1200x800 over the same noVNC connection

#### Scenario: Toggle off
- **WHEN** the user turns the toggle off and resizes the browser window
- **THEN** the desktop keeps its size, and after a page reload the toggle is still off

#### Scenario: Fixed resolution
- **WHEN** the container runs with `RESOLUTION=1920x1080` and the browser window changes size
- **THEN** no resize request is sent and the toggle is disabled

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

### Requirement: Web password
`WEB_PASSWORD` SHALL be the password of the web side. An empty value SHALL count as unset. `HTTP_PASSWORD`, its former name, SHALL NOT be read as a password: when `HTTP_PASSWORD` is set to a non-empty value and `WEB_PASSWORD` is not, `vncd` SHALL exit at start with an error that names `WEB_PASSWORD`, before starting any program, so a container that relied on the old name does not come up without a password. When both are set, `WEB_PASSWORD` SHALL be used and `HTTP_PASSWORD` SHALL be ignored without a warning. When a web password is set, every request on the web port SHALL be served only with a valid session or valid password credentials, except `POST /api/login`, `GET /api/health` and the login page; this covers the web client and its static files, the VNC WebSocket, and every other `/api/` path including the agent endpoints and `/api/mcp`. The password SHALL be compared over its full length in constant time. A request without access SHALL get the login page with status 401 when it is a `GET` for a page path outside `/api/` and other than the WebSocket endpoints, and status 401 with no body otherwise. No response SHALL carry `WWW-Authenticate: Basic`.

#### Scenario: Login page instead of the browser popup
- **WHEN** the container runs with `WEB_PASSWORD=secret` and a browser opens `/`
- **THEN** the DeskDuet login page is shown and the browser shows no credentials popup

#### Scenario: Paths without a session
- **WHEN** the container runs with `WEB_PASSWORD=secret` and a client without a session or credentials opens `/websockify`, `/api/state`, `/api/upload` or `/api/mcp`
- **THEN** each request gets status 401

#### Scenario: Alias
- **WHEN** the container starts with only `HTTP_PASSWORD=secret`
- **THEN** `vncd` exits with an error that names `WEB_PASSWORD`, and nothing listens on the web port

#### Scenario: Both set
- **WHEN** the container runs with `WEB_PASSWORD=a` and `HTTP_PASSWORD=b`
- **THEN** the password `a` logs in and `b` is refused

#### Scenario: No web password
- **WHEN** neither `WEB_PASSWORD` nor `HTTP_PASSWORD` is set
- **THEN** the page and the API are served without a login, as before

### Requirement: Login page and sessions
With a web password set, the login page SHALL have one password field and a log-in button, in the visual style of the dock, and SHALL work without loading other files from the gateway. It SHALL send the password to `POST /api/login` with a JSON body `{"password": P}`. A correct password SHALL answer 204 and set the session cookie holding a new random session token of at least 128 bits, with `HttpOnly`, `SameSite=Strict`, `Path` set to the page's root path (including `RELATIVE_URL_ROOT`), `Max-Age` of 7 days, and `Secure` when the request arrived with `X-Forwarded-Proto: https`. The page SHALL then load the desktop with no further password prompt. A wrong password SHALL answer 401 and the page SHALL say the password is wrong. `POST /api/login` SHALL refuse a body that is not `application/json` with 415, SHALL refuse with 403 a request whose `Sec-Fetch-Site` is present and is neither `same-origin` nor `none`, and SHALL answer 404 when no web password is set.

The session cookie's name SHALL be `COOKIE_NAME` when set, else `deskduet_session_<port>` with the port of the request's `Host` header, else `deskduet_session` when `Host` carries no port, so instances on different ports of one host name keep separate logins. `COOKIE_NAME` SHALL be an RFC 6265 token; any other value SHALL stop the start with an error naming `COOKIE_NAME`. When a request carries several cookies with that name, each SHALL be tried and the request SHALL be served if any is a live session. Cookies with other names SHALL be ignored.

Sessions SHALL be kept only in `vncd`'s memory. A session SHALL end when it has not been used for 7 days, when it is logged out, and when `vncd` restarts. Each request made with a session SHALL renew its 7 days.

#### Scenario: Log in
- **WHEN** the user types the correct password on the login page
- **THEN** the desktop opens with no further prompt, also when `VNC_PASSWORD` is set

#### Scenario: Wrong password
- **WHEN** the user types a wrong password
- **THEN** the login page stays and says the password is wrong

#### Scenario: Container restart
- **WHEN** a logged-in browser reloads the page after the container restarted
- **THEN** the login page is shown

#### Scenario: Idle expiry
- **WHEN** a session has not been used for 7 days
- **THEN** requests with its cookie get 401 and the page shows the login page

#### Scenario: Two instances on one host
- **WHEN** one browser logs in to `http://localhost:6081` and then to `http://localhost:6082`, two containers with `WEB_PASSWORD`
- **THEN** both stay logged in, with cookies `deskduet_session_6081` and `deskduet_session_6082`

#### Scenario: Cookie name set
- **WHEN** the container runs with `COOKIE_NAME=desk_alice`
- **THEN** login sets `desk_alice` whatever the port

#### Scenario: Invalid cookie name
- **WHEN** the container runs with `COOKIE_NAME="a b"`
- **THEN** `vncd` exits at start with an error naming `COOKIE_NAME`

### Requirement: Password credentials for scripts
With a web password set, a request carrying `Authorization: Bearer <password>` SHALL be served like a request with a session. A request carrying HTTP basic credentials with any user name and the web password SHALL also be served. Neither SHALL create a session or set a cookie.

#### Scenario: MCP client with bearer
- **WHEN** `AGENT_API=true` and `WEB_PASSWORD=secret` are set and an MCP client sends `Authorization: Bearer secret` to `/api/mcp`
- **THEN** the MCP calls work, and the same calls without the header get 401

#### Scenario: Existing basic-auth script
- **WHEN** a script calls `/api/state` with basic credentials `anyname:secret`
- **THEN** the response is 200

### Requirement: Login throttling
Each wrong password, whether sent to `/api/login` or in an `Authorization` header, SHALL be answered no sooner than 1 second after it arrived. After 10 wrong passwords from one client address within 15 minutes, `vncd` SHALL answer every further password attempt from that address with 429 and without checking the password, until 15 minutes have passed since the first of those 10. The client address SHALL be the TCP peer address.

#### Scenario: Repeated wrong passwords
- **WHEN** one client sends 10 wrong passwords within a minute and then the correct one
- **THEN** each wrong attempt takes at least 1 second to answer and the 11th attempt gets 429

### Requirement: Log out
`POST /api/logout` SHALL end the sessions named by the request's cookies with this instance's cookie name, close every WebSocket opened with them, answer 204, and clear that cookie only. It SHALL refuse with 403 a request whose `Sec-Fetch-Site` is present and is neither `same-origin` nor `none`.

#### Scenario: Log out from the dock
- **WHEN** the user chooses "Log out" in the dock settings
- **THEN** the page shows the login page, the desktop connection closes, and a request with the old cookie gets 401

#### Scenario: Log out of one instance
- **WHEN** one browser is logged in to `localhost:6081` and `localhost:6082` and logs out of `6081`
- **THEN** `6081` shows the login page and `6082` stays logged in

### Requirement: Warning when the web side is open
When no web password is set, `vncd` SHALL log a warning at start that the web page and API need no password. When the agent API is also on, the warning SHALL say that anyone who reaches the port can control the desktop through the agent API, and SHALL name `WEB_PASSWORD`.

#### Scenario: Agent API without a password
- **WHEN** the container starts with no `AGENT_API` setting and no web password
- **THEN** the log has a warning that names `WEB_PASSWORD` and says agents can control the desktop without a password

#### Scenario: Agent API off without a password
- **WHEN** the container starts with `AGENT_API=false` and no web password
- **THEN** the log has a warning that the web page and API need no password

### Requirement: Browser API
`vncd` SHALL serve every path under `/api/browser/` as a proxy to Chromium's DevTools endpoint on 127.0.0.1:9222, with the `/api/browser` prefix removed: plain HTTP requests (such as `GET /api/browser/json/version` and `PUT /api/browser/json/new`) and WebSocket upgrades (such as `/api/browser/devtools/browser/<id>`). The proxy SHALL send Chromium `Host: 127.0.0.1:9222`, no `Origin` header and none of the client's `Authorization` or `Cookie` headers. In JSON answers it SHALL rewrite every `ws://127.0.0.1:9222/` URL to the same path under `/api/browser/` on the host, scheme and `RELATIVE_URL_ROOT` the client used, with `wss` when the request carries `X-Forwarded-Proto: https`.

When nothing accepts connections on 127.0.0.1:9222, `vncd` SHALL start Chromium as the desktop user on the desktop, wait until the port accepts connections, and then answer the request. Only one start SHALL run at a time. If the port does not open within 15 seconds, the answer SHALL be 503 with a message saying that Chromium did not open its DevTools port.

`/api/browser` SHALL be served only when the agent API is on and SHALL answer 404 otherwise. It SHALL require the web password like the other API paths and refuse requests whose `Origin` names another host with 403. A WebSocket opened with a web session SHALL be closed when that session ends.

#### Scenario: Discovery through the web port
- **WHEN** `WEB_PASSWORD=secret`, Chromium runs with CDP, and a client requests `http://localhost:6080/api/browser/json/version` with `Authorization: Bearer secret`
- **THEN** the answer is Chromium's version JSON, and its `webSocketDebuggerUrl` starts with `ws://localhost:6080/api/browser/devtools/browser/`

#### Scenario: Playwright MCP drives the desktop browser
- **WHEN** Playwright MCP runs with `--cdp-endpoint http://localhost:6080/api/browser` and `--cdp-header "Authorization: Bearer secret"` and is asked to open `https://example.com`
- **THEN** the page opens in the Chromium window on the desktop, visible over VNC, and the tool returns an accessibility snapshot of it

#### Scenario: Chromium not running
- **WHEN** the agent API is on, no Chromium runs, and a client requests `/api/browser/json/version`
- **THEN** a Chromium window appears on the desktop and the answer is the version JSON

#### Scenario: Without the agent API
- **WHEN** the container runs with `AGENT_API=false` and a client requests `/api/browser/json/version`
- **THEN** the answer is 404 and no Chromium is started

#### Scenario: Without the password
- **WHEN** `WEB_PASSWORD` is set and a client requests `/api/browser/json/version` with no credentials
- **THEN** the answer is 401 and nothing reaches Chromium

#### Scenario: Behind a reverse proxy with a URL root
- **WHEN** `RELATIVE_URL_ROOT=desk` and a TLS proxy forwards `https://example.com/desk/api/browser/json/list` with `X-Forwarded-Proto: https`
- **THEN** every `webSocketDebuggerUrl` in the answer starts with `wss://example.com/desk/api/browser/devtools/page/`

### Requirement: Agent API on by default
The agent endpoints `/api/screenshot`, `/api/input`, `/api/windows` and `/api/mcp` SHALL be served unless `AGENT_API` is `false` (also `0` or `no`); when it is, they SHALL answer 404. They SHALL be subject to the web password and `RELATIVE_URL_ROOT` like the other API paths. A request whose `Origin` header names a host other than the `Host` header SHALL be refused with 403, and a `POST` whose `Content-Type` is not `application/json` SHALL be refused with 415.

#### Scenario: Enabled by default
- **WHEN** the container runs without `AGENT_API` and a client requests `/api/screenshot`
- **THEN** the response is a PNG of the screen

#### Scenario: Turned off
- **WHEN** the container runs with `AGENT_API=false` and a client requests `/api/screenshot`
- **THEN** the response is 404

#### Scenario: Cross-site request
- **WHEN** the agent API is on and a request to `/api/input` from `http://localhost:6080` carries `Origin: https://evil.example`
- **THEN** the response is 403 and no input is sent to the desktop

#### Scenario: Authentication
- **WHEN** the agent API is on, `WEB_PASSWORD` is set and a client posts to `/api/mcp` without credentials
- **THEN** the response is 401

### Requirement: Browser API at the root
When the agent API is on, `vncd` SHALL also serve `/json`, every path under `/json/` and every path under `/devtools/` as the Browser API serves the same path under `/api/browser/`, under `RELATIVE_URL_ROOT` like the other paths, with the same password, cross-site refusal and end of WebSocket with the session. JSON answers SHALL carry WebSocket URLs under `/api/browser/`. When the agent API is off these paths SHALL answer 404.

#### Scenario: Client that drops the path
- **WHEN** the container runs with no `WEB_PASSWORD` and `agent-browser --cdp http://localhost:6080 open https://example.com` runs
- **THEN** the page opens in the Chromium window on the desktop

#### Scenario: Password still required
- **WHEN** `WEB_PASSWORD` is set and a client requests `/json/version` with no credentials
- **THEN** the answer is 401 and nothing reaches Chromium

#### Scenario: Agent API off
- **WHEN** `AGENT_API=false` and a client requests `/json/version`
- **THEN** the answer is 404

### Requirement: Browser API password in the URL
The Browser API paths, under `/api/browser` and at the root, SHALL also accept the web password as the query parameter `token`, with the same rate limit as a password in a header. `vncd` SHALL remove `token` from the query before forwarding the request to Chromium. No other path SHALL accept `token`.

#### Scenario: agent-browser with a password
- **WHEN** `WEB_PASSWORD=secret` is set and `agent-browser --cdp "ws://localhost:6080/api/browser/devtools/browser/<id>?token=secret" open https://example.com` runs
- **THEN** the page opens in the Chromium window on the desktop

#### Scenario: Token kept from Chromium
- **WHEN** a client sends `PUT /api/browser/json/new?about:blank&token=secret`
- **THEN** Chromium gets `/json/new?about:blank`

#### Scenario: Other paths
- **WHEN** a client requests `/api/state?token=secret` with no other credentials
- **THEN** the answer is 401

### Requirement: Agent activity in the state API
`GET /api/state` SHALL carry `data.agentPaused` (bool) and `data.agentAction`, which is `null` until an agent acts and then `{"seq":N,"text":T,"x":X,"y":Y,"click":bool,"agoMs":MS}`. `seq` SHALL grow with every recorded action, `text` SHALL be a short English summary of the last action in the request (typed text SHALL be summarized as a character count, never shown), `x` and `y` SHALL be the agent's last known pointer position in screen pixels or `null` when no agent action has placed the pointer, `click` SHALL be true when the request pressed a mouse button, and `agoMs` SHALL be the milliseconds since the action. Actions from `/api/input`, the MCP input tools and agent calls to `/api/type` SHALL be recorded once they succeed. A recorded action and a change of `agentPaused` SHALL end a waiting long poll.

#### Scenario: Click shows up in the state
- **WHEN** an agent posts `{"actions":[{"type":"click","x":512,"y":300}]}` to `/api/input` while a page waits on `/api/state`
- **THEN** the long poll answers at once with `agentAction.x` 512, `agentAction.y` 300, `agentAction.click` true and a `text` naming the click

#### Scenario: Typed text stays hidden
- **WHEN** an agent types `hunter2` through `/api/input`
- **THEN** `agentAction.text` says 7 characters were typed and does not contain `hunter2`

### Requirement: Agent activity in the web client
The web client SHALL draw the agent's pointer over the desktop at `agentAction.x`/`y`, scaled to the shown desktop, while the last action is less than 10 seconds old, and a ripple of about half a second at the pointer for each new action with `click` true. The pointer and ripple SHALL NOT take mouse events. The dock status SHALL read "Agent working" with the last action's text while the last action is less than 10 seconds old, and "Agent paused" while paused. The dock SHALL show a "Pause agent" control once an agent has acted or while paused, and a "Resume" control in its place while paused; both SHALL use `/api/agent/pause`.

The dock settings SHALL have "Pause agent when I take over", off by default and remembered by the browser. When it is on, the agent is not paused and an agent acted in the last 30 seconds, the person's pointer movement, click, scroll or key press on the desktop SHALL pause the agent. After a resume, only a newer agent action SHALL let the person's input pause it again.

#### Scenario: Watching the agent click
- **WHEN** an agent clicks at 512, 300 through `/api/input` while the page is open
- **THEN** the page shows the agent pointer and a ripple at that spot and the dock reads "Agent working" with the click

#### Scenario: Pause and resume from the dock
- **WHEN** the person clicks "Pause agent" in the dock
- **THEN** the dock reads "Agent paused", shows "Resume", and agent input gets 423 until "Resume" is clicked

#### Scenario: Take over
- **WHEN** "Pause agent when I take over" is on, an agent clicked 5 seconds ago, and the person moves the mouse over the desktop
- **THEN** the agent is paused and the dock reads "Agent paused"

#### Scenario: Take over off by default
- **WHEN** the setting was never changed and the person moves the mouse while an agent works
- **THEN** the agent is not paused

### Requirement: Wait API
`POST /api/wait`, part of the agent API, SHALL accept a JSON object with `until` of `change` or `idle`, `timeout_ms` (default 10000, 1 to 60000), `idle_ms` (default 1000, 100 or more and below `timeout_ms`, only for `idle`), `since` of `screenshot` or `now` (default `screenshot`, only for `change`), an optional `region` of `x`, `y`, `width`, `height` in screen pixels, `screenshot` (default false) and optional `max_width` and `max_height` for that picture. Invalid requests SHALL get 400 with an error message.

With `until: "change"` the call SHALL return as soon as the screen, or the region, differs from the reference: the last screenshot the agent API returned when `since` is `screenshot` and there was one of the current screen size, otherwise the screen at the start of the call. With `until: "idle"` the call SHALL return once the screen, or the region, has not changed for `idle_ms`. Otherwise it SHALL return at `timeout_ms`.

The answer SHALL be `{"code":200,"data":{...}}` with `timed_out`, `changed` (whether a change was seen), `elapsed_ms`, `screen_width` and `screen_height`, and with `screenshot: true` also `image` (a base64 PNG) with its `width` and `height`. A screenshot returned this way or through `screenshot` SHALL become the reference for the next `change`.

Changes SHALL be detected from the damage the display server reports, not by reading the screen in a loop, where the display server supports it. A change SHALL be measured on 8x8 pixel cells of gray values, so that a blinking text cursor or a changing clock does not count as a change of the whole screen.

#### Scenario: Page settles
- **WHEN** an agent opens a page in Chromium and posts `{"until":"idle","idle_ms":1000,"timeout_ms":15000}`
- **THEN** the answer comes after the page stopped changing for one second, with `timed_out` false

#### Scenario: Nothing happens
- **WHEN** the desktop is idle and an agent posts `{"until":"change","since":"now","timeout_ms":2000}`
- **THEN** the answer comes after about two seconds with `timed_out` true and `changed` false

#### Scenario: Dialog after a screenshot
- **WHEN** an agent took a screenshot, then a dialog opened, then the agent posts `{"until":"change"}`
- **THEN** the answer comes at once with `timed_out` false

#### Scenario: Blinking cursor
- **WHEN** a terminal with a blinking cursor is the only thing moving and an agent posts `{"until":"idle","idle_ms":500}`
- **THEN** the answer comes after about half a second with `timed_out` false

#### Scenario: Agent API off
- **WHEN** `AGENT_API=false` and a client posts to `/api/wait`
- **THEN** the answer is 404

### Requirement: MCP command tool
The MCP endpoint SHALL offer a tool `exec` with arguments `command` (string, required) and `timeout_ms` (integer, default 30000, at most 600000). It SHALL run `sh -c <command>` as the desktop user, in a new session and process group, with the desktop user's home as working directory, no standard input, and the environment of the desktop's programs: `HOME`, `USER`, `XDG_RUNTIME_DIR`, `DISPLAY` and in the Wayland flavors `WAYLAND_DISPLAY` and the session bus. The result SHALL carry the exit code, stdout and stderr as text, each limited to its first 64 KiB with a flag that says whether it was cut, and whether the command timed out. When the shell has not exited by the timeout `vncd` SHALL kill its process group and return what it collected with `isError: true`. Once the shell exits the result SHALL be returned without waiting more than a short moment for output from processes it left in the background.

#### Scenario: Who runs the command
- **WHEN** the container runs with `USER=doro` and an MCP client calls `exec` with `{"command":"id -un; pwd"}`
- **THEN** the result has exit code 0 and stdout `doro\n/home/doro\n`

#### Scenario: Large output
- **WHEN** a command writes 100 KiB to stdout
- **THEN** stdout holds the first 64 KiB and is marked as truncated

#### Scenario: Timeout
- **WHEN** an MCP client calls `exec` with `{"command":"sleep 100","timeout_ms":500}`
- **THEN** the result comes back after about half a second with `isError: true`, marked as timed out, and the `sleep` process is gone

#### Scenario: Program left running
- **WHEN** an MCP client calls `exec` with `{"command":"mousepad &"}`
- **THEN** the result comes back at once and the window stays open

### Requirement: MCP file tools
The MCP endpoint SHALL offer `read_file {"path", "encoding"}` and `write_file {"path", "content", "encoding"}`, where `encoding` is `text` (UTF-8, the default) or `base64`. A relative `path` SHALL be taken from the desktop user's home. A path that is not inside the home, also after following symlinks, SHALL be refused. Files larger than 8 MiB SHALL be refused for reading and writing. `read_file` with `text` SHALL fail on content that is not UTF-8 and say to use `base64`. `write_file` SHALL create missing parent directories and replace an existing file. Files and directories SHALL be accessed with the desktop user's file system identity, so files it creates belong to that user and files that user cannot read or write are refused.

#### Scenario: Round trip
- **WHEN** an MCP client calls `write_file` with `{"path":"a/b.bin","content":"AAEC","encoding":"base64"}` and then `read_file` with `{"path":"a/b.bin","encoding":"base64"}`
- **THEN** the second result holds `AAEC` and `~/a/b.bin` belongs to the desktop user

#### Scenario: Outside the home
- **WHEN** an MCP client calls `read_file` with `{"path":"/etc/shadow"}`, or with a path in the home that is a symlink to `/etc/shadow`
- **THEN** the result has `isError: true` and nothing is read

### Requirement: MCP clipboard tools
The MCP endpoint SHALL offer `clipboard_get`, which returns the desktop clipboard as text, and `clipboard_set {"text"}`, which makes `text` the desktop clipboard in every flavor, as text pasted from a browser does, and shows it to connected browsers. Text over 1 MiB SHALL be refused.

#### Scenario: Set then paste on the desktop
- **WHEN** an MCP client calls `clipboard_set` with `{"text":"你好"}` and then a desktop program reads the clipboard, such as `wl-paste` on labwc or `xclip -o -selection clipboard` on X11
- **THEN** it reads `你好`

#### Scenario: Copied on the desktop
- **WHEN** a desktop program copies `hello` and an MCP client calls `clipboard_get`
- **THEN** the result is `hello`

### Requirement: Pause covers the desktop-changing MCP tools
While the user has paused the agent, `exec`, `write_file` and `clipboard_set` SHALL do nothing and answer the same tool error as the MCP input tools, starting with "Paused by the user". `read_file` and `clipboard_get` SHALL keep working, like screenshots and the window list.

#### Scenario: Paused
- **WHEN** the agent is paused and an MCP client calls `exec`, `write_file` or `clipboard_set`
- **THEN** the result has `isError: true`, its text starts with "Paused by the user", and the command does not run, the file is not written and the clipboard keeps its text

#### Scenario: Reading while paused
- **WHEN** the agent is paused and an MCP client calls `read_file` or `clipboard_get`
- **THEN** the result is the same as when not paused

### Requirement: Recording mode in the state API
`GET /api/state` SHALL carry `data.config.recordMode`, the current recording mode, `off`, `agent` or `all`. A change of the mode through `/api/record` SHALL end a waiting long poll.

#### Scenario: Recording mode
- **WHEN** a client waits on `/api/state?id=<current id>` and someone puts `{"mode":"off"}` to `/api/record`
- **THEN** the wait ends with a new id and `config.recordMode` is `off`

### Requirement: Recording switch
`GET /api/record` SHALL return `{"code":200,"data":{"mode":M}}` with the current recording mode. `PUT /api/record` with `{"mode":M}`, `M` being `off`, `agent` or `all`, SHALL change the mode at once, in memory, and answer like `GET`; `RECORD` only gives the mode at start. Turning recording off SHALL close an open window: its sampling stops and the inputs not yet attached to a frame are stored in a settled record without a frame. Both SHALL be served whether or not `AGENT_API` is on, SHALL be subject to the web password and `RELATIVE_URL_ROOT` like the other API paths, and `PUT` SHALL refuse with 403 a request whose `Sec-Fetch-Site` is neither `same-origin` nor `none`, with 415 a body that is not `application/json`, and with 400 an unknown mode. No MCP tool SHALL change the mode, so an agent cannot turn off the record of its own actions.

#### Scenario: Turning recording off during a window
- **WHEN** an agent clicks and, while the window is open, a client puts `{"mode":"off"}` to `/api/record`
- **THEN** `/api/actions` reports `recording` false and `mode` `off`, the click is listed in a settled record, and later agent input adds no records

#### Scenario: Turning recording on
- **WHEN** a container started with `RECORD=off` gets `PUT /api/record` with `{"mode":"agent"}`
- **THEN** the next agent input is recorded

#### Scenario: Unknown mode
- **WHEN** a client puts `{"mode":"sometimes"}`
- **THEN** the response is 400 and the mode is unchanged

### Requirement: Action recording
The gateway SHALL record the screen around input according to `RECORD`: `off` records nothing, `agent` (the default) opens recording windows on agent input only, `all` also on the person's input. Agent input is `POST /api/input`, the MCP input tools, the MCP tools `exec`, `write_file` and `clipboard_set`, and agent calls to `POST /api/type`; person input is key presses, mouse button presses and wheel turns on `/websockify`, and `POST /api/type` from the web client's input method bridge. Pointer motion alone SHALL NOT be recorded.

Input that arrives while no window is open SHALL open one; the frame captured before agent input is performed SHALL be kept as the window's first frame. A window SHALL stay open `RECORD_AFTER_MS` (default 5000) after the last input that may open windows; such input extends it. While a window is open the screen SHALL be sampled every `RECORD_INTERVAL_MS` (default 500) and a sample SHALL be kept only when more than `RECORD_THRESHOLD` percent (default 0.1) of the pixels of its downscaled grayscale picture differ from the last kept frame. The sample taken when the window closes SHALL always be kept and marked settled.

Each kept frame SHALL record its sequence number, time, the inputs since the previous kept frame with who did each (`agent` or `person`), and the `note` given with the input. Typed text, `exec` commands and `clipboard_set` text SHALL be stored only when `RECORD_TEXT` is true; otherwise only their number of characters. A `write_file` input SHALL hold the path and the number of bytes written, never the content. A tool call refused for invalid arguments or while the agent is paused SHALL NOT be recorded. Browser API clients connecting and disconnecting SHALL be recorded as records without a frame. Records SHALL be kept in memory, at most 500 records and 64 MiB of frames, dropping the oldest; when `ACTION_LOG_DIR` is set each record SHALL also be written there as `<seq>.json` and its frame as `<seq>.jpg`. An invalid `RECORD`, `RECORD_AFTER_MS`, `RECORD_INTERVAL_MS`, `RECORD_THRESHOLD` or `RECORD_TEXT` SHALL stop the start with an error naming the variable.

#### Scenario: Agent click
- **WHEN** an agent posts a click on a desktop icon with `"note":"open the terminal"` and a terminal window appears 1 second later
- **THEN** `/api/actions` lists a frame without inputs from before the click, a frame showing the terminal whose inputs hold the click with `who` `agent` and the note, and a settled frame about 5 seconds after the click

#### Scenario: Unchanged screen
- **WHEN** an agent moves the pointer over an empty part of the desktop and nothing else changes
- **THEN** the window keeps only the before frame and the settled frame

#### Scenario: Typed text is not stored by default
- **WHEN** an agent types `secret` with `RECORD_TEXT` unset
- **THEN** the record's input is `{"action":"type","chars":6}` and holds no `secret`

#### Scenario: MCP exec
- **WHEN** an MCP client calls `exec` with `{"command":"xdg-open notes.txt"}` and `RECORD_TEXT` unset
- **THEN** a window opens and its records list `{"action":"exec","chars":18}` with `who` `agent`, without the command

#### Scenario: MCP write_file
- **WHEN** an MCP client writes `secret` to `notes.txt` with `RECORD_TEXT=true`
- **THEN** the recorded input is `{"action":"write_file","path":"notes.txt","bytes":6}`

#### Scenario: Person input with the default mode
- **WHEN** `RECORD` is unset and the person clicks in the web client while no window is open
- **THEN** no record is added

#### Scenario: Person input with RECORD=all
- **WHEN** `RECORD=all` and the person presses Return in the web client
- **THEN** a window opens and its records list a `key` input `Return` with `who` `person`

#### Scenario: Recording off
- **WHEN** `RECORD=off` and an agent clicks
- **THEN** `/api/actions` lists no records and no screen is captured

#### Scenario: Log directory
- **WHEN** `ACTION_LOG_DIR=/var/log/actions` and an agent clicks
- **THEN** that directory holds `<seq>.json` for each record and `<seq>.jpg` for each kept frame

### Requirement: Actions API
`GET /api/actions` SHALL return `{"code":200,"data":{"mode":M,"recording":R,"records":[...]}}` with the records in the buffer oldest first; with `since=N` only those with `seq` greater than `N`. Each record SHALL have `seq`, `time` (Unix milliseconds), `kind` (`before`, `change`, `settled` or `event`), `inputs`, and for frames `width`, `height` and `changed` (percent). `GET /api/actions/<seq>.jpg` SHALL return that frame as `image/jpeg`, or 404 when there is none. Both SHALL be served whether or not `AGENT_API` is on and SHALL be subject to the web password and `RELATIVE_URL_ROOT` like the other API paths.

#### Scenario: Incremental listing
- **WHEN** a client has seen records up to 12 and requests `/api/actions?since=12`
- **THEN** only records 13 and later are returned

#### Scenario: Password
- **WHEN** `WEB_PASSWORD` is set and a client requests `/api/actions` without credentials
- **THEN** the response is 401

### Requirement: Input notes
`POST /api/input` SHALL accept an optional string `note` next to `actions`, and every MCP tool SHALL accept an optional string argument `note`. The note SHALL NOT change what the input does and SHALL be stored with the recorded inputs of that request.

#### Scenario: Note through MCP
- **WHEN** an MCP client calls `click` with `{"x":10,"y":10,"note":"focus the editor"}`
- **THEN** the click is performed and its recorded input carries the note `focus the editor`

### Requirement: Activity panel
The dock SHALL have an "Activity" control that opens a popover with the recorded actions, newest first, each with a thumbnail of its frame, its time, who acted, its inputs and note. While open the popover SHALL show new records within 2 seconds. Clicking a thumbnail SHALL open the full frame. The popover SHALL have a control showing the recording mode, `off`, `agent` or `all`, that changes it through `PUT /api/record`, and SHALL follow changes made elsewhere. When recording is off the popover SHALL say so.

#### Scenario: Watching an agent
- **WHEN** the Activity popover is open and an agent clicks through `/api/input`
- **THEN** within a few seconds the popover shows the new frames with the click and `agent`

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

### Requirement: Action journal
vncd SHALL write every MCP call of `click`, `move`, `drag`, `scroll`, `key`, `type`, `exec`, `write_file` and `clipboard_set`, and every `POST /api/input` accepted by the control state, into an action journal before it runs, with an id `act_N`, the tool (`input` for `POST /api/input`), an MD5 of its arguments without `note`, its observation id if any, and the state `dispatched`. The record SHALL be synced to `journal.jsonl` in `VNCD_STATE_DIR` (default `/var/lib/deskduet`) before the action runs. When it ends the state SHALL become `confirmed` when it succeeded, `failed` when it returned an error, or `uncertain` when an `exec` timed out or was killed for a take over. When vncd starts, records still `dispatched` SHALL become `uncertain`. vncd SHALL keep the 500 newest records; when the directory cannot be written it SHALL keep them in memory and log a warning.

MCP results of these tools SHALL carry `_meta.action_id`; `POST /api/input` answers SHALL carry `actionId`.

#### Scenario: Restart while running
- **WHEN** an `exec` runs and vncd is restarted before it ends
- **THEN** after the restart the journal lists it as `uncertain`

### Requirement: Idempotency keys
The tools of the action journal SHALL accept an optional `idempotency_key` string of 1 to 200 bytes, as `POST /api/input` SHALL in its body. For a key already in the journal with the same tool and arguments:
- a `confirmed` action SHALL NOT run again; the call SHALL return the first result, with `_meta.replayed` true or `replayed` true, while that result is at most 16 KiB, else a text naming the action;
- a `failed` action SHALL run again as a new action;
- a `dispatched`, `uncertain` or `reconciled` action SHALL be refused, an MCP tool error or a `409` with `error` `idempotency`, saying why.
The same key with other arguments SHALL be refused the same way.

#### Scenario: Retry after a lost answer
- **WHEN** an agent presses Return with `idempotency_key` `submit-1`, loses the answer and sends the same call again
- **THEN** Return is pressed once and both calls return `done` with the same `action_id`

#### Scenario: Retry of an uncertain action
- **WHEN** the action of a key is `uncertain` and the agent sends the call again
- **THEN** nothing runs and the error says to look at the screen and resolve the action

### Requirement: Reading and resolving the journal
The MCP tool `actions` SHALL list records newest first, without results, filtered by an optional `state` and limited by `limit` (default 20, at most 500). `GET /api/journal` with the query parameters `state` and `limit` SHALL answer the same as `{"code":200,"data":{"actions":[...]}}`, and `400` for an unknown state. The MCP tool `resolve_action` with `action_id` and `happened` SHALL turn an `uncertain` record into `reconciled` with `happened` set, and SHALL refuse any other record. Neither tool SHALL be written into the journal.

#### Scenario: Resolve
- **WHEN** an agent calls `resolve_action` for an uncertain action with `happened: true`
- **THEN** the record becomes `reconciled` and a retry with its key is refused as resolved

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

### Requirement: Exact-call approvals
vncd SHALL hold an agent's call until the person approves it when `APPROVAL_REQUIRED` names the call's tool, or when the agent asks with the MCP tool `request_approval`. `APPROVAL_REQUIRED` SHALL take a comma-separated list of `click`, `move`, `drag`, `scroll`, `key`, `type`, `exec`, `write_file` and `clipboard_set`, refuse other names at start, and default to empty. For `POST /api/input` it SHALL apply when it names the type of any of the actions.

Without an `approval_id`, a call the policy names SHALL NOT run: MCP SHALL return a tool error with `structuredContent.approval_id` and `status` `pending`, and `POST /api/input` SHALL answer `202` with `approvalId`. vncd SHALL keep at most 8 pending approvals and refuse more.

An approval SHALL bind the tool (`input` for `POST /api/input`), an MD5 of the canonical arguments without `note`, `idempotency_key`, `approval_id` and `observation_id`, and, for input, an observation vncd takes when it asks. A call carrying `approval_id` SHALL run only when that approval is approved, unused and less than 10 minutes old, and its tool and arguments match; it SHALL then be used, whether or not the call succeeds. Input SHALL additionally be refused when the screen at its targets or the active window changed since the bound observation, whatever `OBSERVATION_CHECK` says, and when the control changed hands since.

The note SHALL NOT decide whether a call needs approval.

#### Scenario: Approved for A, used for B
- **WHEN** the person approves `exec` with `rm a.txt` and the agent calls `exec` with `rm b.txt` and that `approval_id`
- **THEN** the call is refused and nothing runs, and the approval still runs `rm a.txt` once

#### Scenario: Screen changed after approval
- **WHEN** the person approves a click and a window opens over its target before the agent clicks
- **THEN** the click is refused, the approval is used, and the agent has to ask again

#### Scenario: Used once
- **WHEN** an approved call has run and the agent repeats it with the same `approval_id`
- **THEN** it is refused

### Requirement: Deciding approvals
`/api/state` SHALL list pending approvals with id, tool, arguments, target points, reason, the agent's note, the agent token's label and expiry. The page SHALL show a card for each with Approve once and Deny, and mark the targets on the desktop. `POST /api/approvals/{id}/decision` with `{"approve": bool}` SHALL decide a pending approval and answer `409` for one that is not pending; it SHALL refuse agent tokens with `403` and cross-site requests and bodies that are not JSON like `/api/control`. `GET /api/approvals/{id}?wait_ms=` and the MCP tool `wait_approval` SHALL return an approval once it is no longer pending or the wait, at most 10 minutes, ends.

#### Scenario: An agent token approves itself
- **WHEN** an agent with a token posts a decision for its own pending approval
- **THEN** the response is 403 and the approval stays pending

### Requirement: Browser snapshot
The MCP endpoint SHALL offer `browser_snapshot`, which SHALL return the accessibility tree of the most recently used Chromium tab, or of the tab `page` names, as indented lines of role, name, value and states, each with a ref. The snapshot SHALL include same-process frames and out-of-process frames under their `<iframe>`, and elements in open and closed shadow roots. A field whose value Chromium masks, or that it marks protected, SHALL show `(password)` and no value. The text SHALL name the snapshot id, the tab id, title and URL, and the other tabs, and SHALL stop at 60,000 characters with a note. vncd SHALL start Chromium first when it is not running.

#### Scenario: Password field
- **WHEN** a page has a password field holding a value and the agent takes a snapshot
- **THEN** the line for the field shows `(password)` and the value appears nowhere in the result

### Requirement: Acting on snapshot refs
`browser_click_ref` and `browser_fill_ref` SHALL take a `ref` and an optional `snapshot_id`, the latest snapshot by default. They SHALL refuse when that snapshot is not the latest of its tab, when control changed hands since it was taken, when the element is gone, or when its role or name changed. `browser_click_ref` SHALL scroll the element into view, refuse when the topmost element at its centre is neither it nor inside it, and send mouse move, press and release events at that point. `browser_fill_ref` SHALL accept only text fields, focus the field, select its content and insert the text as typed input.

Whether a click needs the person SHALL be the agent's judgement: the description of `browser_click_ref` SHALL tell the agent to get the person's approval with `request_approval` before a click that cannot be undone, such as one that submits, pays, deletes or publishes. `APPROVAL_REQUIRED` SHALL stay the way to make every click wait.

Both SHALL be side-effect tools: written to the action journal, accepting idempotency keys, refused while taken over, allowed in `APPROVAL_REQUIRED`, and shown in the activity log. Agent tokens SHALL need `browser:observe` for `browser_snapshot` and `browser:act` for the other two.

#### Scenario: Ref from an older snapshot
- **WHEN** the agent takes two snapshots of a tab and clicks a ref with the first one's id
- **THEN** the click is refused and nothing is clicked

#### Scenario: Covered element
- **WHEN** a transparent element lies over a button and the agent clicks the button's ref
- **THEN** the click is refused, naming what covers it

### Requirement: Browser runs
The MCP endpoint SHALL offer `browser_run` with up to 50 `steps`, an optional `run_id`, `from`, `approval_id` and `page`. Steps SHALL be `goto` a URL, `wait_for` text or a role and name, `click` or `fill` an element by role and name, `extract` matching lines or the whole snapshot, `assert` that text or an element is present or `absent`, and `handoff` with a reason. A run without `page` SHALL start in a new blank tab when Chromium has no open tab, so that a first `goto` step can load its URL. `click`, `fill`, `wait_for` and `assert` SHALL look the element up in a fresh snapshot, by equal name ignoring case, else by names containing it. `click` and `fill` SHALL take new snapshots until exactly one element matches or more than one does, and `assert` until its condition holds, for up to the step's `timeout_ms`, 5 seconds by default; `wait_for` SHALL wait up to its `timeout_ms`, 10 seconds by default. No step SHALL wait longer than 120 seconds.

The `steps` schema in `tools/list` SHALL describe each kind of step as its own object, with its fields, defaults and the optional `note` and `ask`. The description of `browser_run` SHALL tell the agent to add a `wait_for` step for a result the page shows some time after a click.

The run SHALL stop and report the step index, the reason and a snapshot of the page when no element matches once the wait is over or more than one matches, when after a step the page's origin is neither the origin it started on nor that of a `goto` step, when an assertion fails, or when a step that acts fails. It SHALL stop with `taken_over` when the person takes over.

Steps that act (`goto`, `click`, `fill`) SHALL be journaled with the idempotency key `<run_id>:<step index>`. Running the same steps with the same `run_id` SHALL skip steps that were confirmed and refuse to go past one that is uncertain.

#### Scenario: Resume without repeating
- **WHEN** a run fills a form, saves it and stops at a later step, and the agent runs the same steps again from step 0 with the same `run_id`
- **THEN** the form is not saved a second time and the run goes on from where it stopped

#### Scenario: Another site
- **WHEN** a run's click follows a link to a site the run did not `goto`
- **THEN** the run stops at a checkpoint naming the new origin

#### Scenario: Result shown later
- **WHEN** a click makes the page show a button two seconds later and the next step clicks that button
- **THEN** the second click waits for the button and runs, and the run does not stop

#### Scenario: No open tab
- **WHEN** Chromium has no open tab and a run without `page` starts with `goto` a URL
- **THEN** the run opens a tab, loads the URL and goes on with the next step

### Requirement: Approvals and handoffs in runs
Which steps need the person SHALL be the agent's judgement: a step the agent marks `"ask": true`, and a `click` or `fill` that `APPROVAL_REQUIRED` names through `browser_click_ref` or `browser_fill_ref`, SHALL stop with `needs_approval` and an approval bound to the run id, step index, step and page URL. Running again with that `approval_id` SHALL let that step run once. The description of `browser_run` SHALL tell the agent to mark every step that cannot be undone, such as one that submits, pays, deletes or publishes.

When an element is missing or a wait times out on a page that shows a password field or a captcha, and at a `handoff` step, the run SHALL stop with `waiting_human` and a handoff the page lists in `/api/state`, with reason and URL. The handoff SHALL end as done when the person hands control back or posts `{"done": true}` to `/api/handoffs/{id}`, and as cancelled with `{"done": false}`; agent tokens SHALL be refused with `403`. `browser_wait` SHALL return a handoff once it ended or the wait, at most 10 minutes, passed. A `handoff` step whose handoff the person finished SHALL pass when the run is resumed.

#### Scenario: Step marked ask
- **WHEN** a run reaches a click on "Delete account" that the agent marked `"ask": true`
- **THEN** it stops with `needs_approval`, and after the person approves, running again with the approval clicks it once

#### Scenario: Sign-in page
- **WHEN** a run looks for an element missing from a page with a password field
- **THEN** it stops with `waiting_human`, the page shows a card, and Done on the card ends `browser_wait` with done

### Requirement: Browser task spaces
The MCP endpoint SHALL offer `browser_task_start` with a `name`, an `isolation` of `isolated_context` (the default) or `shared_profile`, and a `url`, and SHALL accept the `note` every tool's schema offers. It SHALL open a tab at the URL, in a new browser context for `isolated_context`, and return a task id that holds the tab. At most 16 tasks SHALL be open at once.

`browser_snapshot`, `browser_click_ref`, `browser_fill_ref` and `browser_run` SHALL take an optional `task`. With it they SHALL act only on that task's open tabs, the newest when no tab is named, and refuse a tab or a snapshot of another tab. Without it they SHALL refuse a tab an open task holds and, when no tab is named, use the most recently used tab no task holds.

`browser_task_stop` SHALL close the task's tabs and dispose its browser context; later calls with the task SHALL be refused.

#### Scenario: Isolated context
- **WHEN** the browser profile has a cookie for a site and an agent opens an `isolated_context` task on that site
- **THEN** the task's page has no cookie, and a `shared_profile` task on the same site has it

#### Scenario: Held tabs
- **WHEN** a task holds a tab and an agent calls `browser_snapshot` without `task`
- **THEN** the snapshot is of a tab no task holds, and naming the held tab is refused

### Requirement: Per-task take over
The state SHALL list open tasks with id, name, isolation, tabs, status and agent. `POST /api/tasks/{id}` with `{"action": "take_over"}` SHALL pause a task, so calls with it are refused until `{"action": "hand_back"}`; `{"action": "stop"}` SHALL stop it as `browser_task_stop` does. Agent tokens SHALL be refused with `403`. The page SHALL show open tasks in the dock with these actions.

#### Scenario: Pause one task
- **WHEN** the person takes over one of two tasks
- **THEN** calls with that task are refused and the other task goes on

### Requirement: Named browser profiles
`BROWSER_PROFILES` SHALL name up to 8 profiles of lowercase letters, digits and `-`, up to 32 characters each; other values SHALL stop vncd with an error. Each profile SHALL be a Chromium of its own, started when a task first needs it, with its user data in `~/.config/deskduet/profiles/<name>` of the desktop user and DevTools on 127.0.0.1 only.

`browser_task_start` SHALL take a `profile` from `BROWSER_PROFILES` and open the task's tab in that profile's Chromium, with isolation `named_profile`; an unknown profile SHALL be refused with the configured names. Browser tools called with the task SHALL act in that Chromium. Stopping the task SHALL close its tabs and keep the profile's data. When vncd shuts down it SHALL close each running profile's Chromium so that recent sign-ins are written to disk.

An agent token SHALL need the scope `browser:profiles`, besides the tool's own scope, to start a task with `profile` or to call a browser tool with a profile task.

#### Scenario: Sign-ins stay
- **WHEN** a task in profile `work` signs in to a site and stops, and a later task opens the site in `work`
- **THEN** the later task is signed in, and the default browser is not

#### Scenario: Token without the scope
- **WHEN** a token with `browser:act` but not `browser:profiles` starts a task with `profile`
- **THEN** the call is refused, naming `browser:profiles`

### Requirement: Contrast and landmarks
Text on the login page, the Agent tokens page, the dock, the top bar, and the approval and handoff cards SHALL have a contrast of at least 4.5:1 against a solid background behind it, in the light and the dark theme where a page has both. Disabled controls are exempt. The login page, the desktop page and the Agent tokens page SHALL each have one main landmark.

#### Scenario: Log-in button
- **WHEN** the login page is open
- **THEN** the white label on the log-in button has a contrast of at least 4.5:1

#### Scenario: Agent tokens in the dark theme
- **WHEN** the browser prefers the dark theme and the Agent tokens page shows a warning
- **THEN** the warning text has a contrast of at least 4.5:1

### Requirement: URLs an agent token may open
With an agent token, a `goto` step of `browser_run` and the `url` of `browser_task_start` SHALL be an `http://` or `https://` URL or `about:blank`. Any other URL, such as `file:`, `javascript:`, `view-source:` or `chrome:`, SHALL be refused with an error before a tab opens or any step of the run acts. Callers with the web password, or any caller when none is set, SHALL NOT be limited.

#### Scenario: File of the desktop user
- **WHEN** an agent with a token of only `browser:observe` and `browser:act` starts a task or runs a `goto` with `file:///home/doro/private.txt`
- **THEN** the call is refused and no page opens

#### Scenario: Script URL
- **WHEN** that agent runs the steps `click` and then `goto` a `javascript:` URL
- **THEN** the run is refused before the click

#### Scenario: Web password
- **WHEN** a client with the web password runs a `goto` with a `file://` URL
- **THEN** the page opens
