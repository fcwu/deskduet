## Context

`vncd` sets `deskduet_session=<token>; Path=<root>; HttpOnly; SameSite=Strict` on login and keeps tokens in memory. Cookies are scoped by host name and path, never by port, so every instance on one host name and path shares the one cookie name.

## Goals / Non-Goals

**Goals:** instances on one host name stay logged in side by side with no setting; logout touches only its own instance; the Browser API, `/api/*` with the cookie and the iframe flow keep working.

**Non-Goals:** sessions that survive a restart; sharing one login between instances.

## Decisions

### Name from the port the browser used, by default
The name is `deskduet_session_<port>`, the port taken from the request's `Host` header, or `deskduet_session` when `Host` carries no port. The browser sends the same `Host` on every request to an origin, so login, later requests and logout agree on the name. Two instances reached on different ports of one host name get different names, which is the reported case, with no configuration.

`Host` is client-controlled, but the name only picks which cookie to read; a token is still checked against this `vncd`'s sessions.

Without a port the name stays `deskduet_session`, so a single instance on 80, or behind a proxy on 443, keeps its logins across the upgrade.

Alternatives:
- `COOKIE_NAME` only: fixes nothing until each user sets it, and the reported setup (several `docker run -p`) is the common one.
- A random name per `vncd` start: no clash anywhere, but every restart leaves a dead cookie in the browser for 7 days, sent with every request.
- The container's host name in the name: stable per container, but differs from what the user sees and changes on re-create.

### `COOKIE_NAME` overrides
A proxy may rewrite `Host` to the same value for several instances, for example two ports of one public host name forwarded with the same upstream `Host`. `COOKIE_NAME` names the cookie outright for those. It must be an RFC 6265 token (letters, digits and ``!#$%&'*+-.^_`|~``); anything else stops the start with an error naming the variable.

### Path stays the base path
`Path` is already `/<RELATIVE_URL_ROOT>/`, so instances on different sub-paths of one proxy keep separate cookies even under one name. Unchanged.

### Try every cookie with the name
A browser sends one cookie per matching path, for example one for `/` and one for `/desk/` if both exist. The access check tries each value with this instance's name until one is a live session, instead of the first only; logout ends each of them.

## Risks / Trade-offs

- Browsers logged in on a non-default port lose their login once after the upgrade; the old `deskduet_session` cookie stays until it expires and is ignored.
- A proxy that rewrites `Host` per request differently would change the name between login and later requests; set `COOKIE_NAME` there.
