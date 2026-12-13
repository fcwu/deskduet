## Why

Two DeskDuet containers on one host name but different ports log each other out (#373). Browsers do not scope cookies by port, so `localhost:6081` and `localhost:6082` share the `deskduet_session` cookie. Each `vncd` keeps its sessions in memory, so a login to one replaces the cookie the other knew, and the other shows its login page again. A NAS running one container per user hits the same.

## What Changes

- The session cookie is named after the port in the request's `Host` header: `deskduet_session_6081` for `localhost:6081`. Without a port in `Host` (80 or 443 through a proxy) the name stays `deskduet_session`.
- `COOKIE_NAME` sets the name instead, for proxies that send the same `Host` for several instances on one host name and path. An invalid name stops the start.
- With several cookies of that name in a request (one per path), every one is tried.
- Log out ends and clears only this instance's cookie.
- `Path` stays the page's root under `RELATIVE_URL_ROOT`, so instances behind one proxy on different sub-paths already keep separate cookies.
- Browsers logged in to a non-default port before the upgrade log in once more.

## Capabilities

### Modified Capabilities
- `web-gateway`: the login cookie's name depends on the port or `COOKIE_NAME`; log out names this instance's cookie.

## Impact

- `vncd/src/auth.rs`: cookie name helpers; `session_cookie` and `set_cookie` take the name.
- `vncd/src/web.rs`: login, logout and the access check use the request's cookie name.
- `vncd/src/config.rs`: `COOKIE_NAME`.
- README.md and README.zh-TW.md.
