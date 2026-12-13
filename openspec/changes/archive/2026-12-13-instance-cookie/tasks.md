## 1. Cookie name

- [x] 1.1 Tests: name from `Host` with and without port, IPv6, `COOKIE_NAME` wins; parsing finds every value with the name; `Set-Cookie` carries the name and path
- [x] 1.2 `auth.rs`: `cookie_name`, `session_cookies`, `set_cookie` with the name
- [x] 1.3 `config.rs`: `COOKIE_NAME` with validation and tests

## 2. Wiring

- [x] 2.1 Tests: two instances on two ports of one host stay logged in with one browser's cookie jar; logout of one leaves the other; a stale cookie under the same name does not hide a live one
- [x] 2.2 `web.rs`: login, logout and the access check use the request's name
- [x] 2.3 `cargo fmt`, `clippy -D warnings`, `cargo test` as root and as uid 1000

## 3. Check and docs

- [x] 3.1 Two containers of the built image on two ports with `WEB_PASSWORD`: log in to both, both stay logged in, logout of one leaves the other
- [x] 3.2 README.md and README.zh-TW.md
