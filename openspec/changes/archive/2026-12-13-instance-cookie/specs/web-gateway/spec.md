## MODIFIED Requirements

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

### Requirement: Log out
`POST /api/logout` SHALL end the sessions named by the request's cookies with this instance's cookie name, close every WebSocket opened with them, answer 204, and clear that cookie only. It SHALL refuse with 403 a request whose `Sec-Fetch-Site` is present and is neither `same-origin` nor `none`.

#### Scenario: Log out from the dock
- **WHEN** the user chooses "Log out" in the dock settings
- **THEN** the page shows the login page, the desktop connection closes, and a request with the old cookie gets 401

#### Scenario: Log out of one instance
- **WHEN** one browser is logged in to `localhost:6081` and `localhost:6082` and logs out of `6081`
- **THEN** `6081` shows the login page and `6082` stays logged in
