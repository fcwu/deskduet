## 1. vncd

- [x] 1.1 `tokens.rs`: make, check, revoke, expire, keep hashed in `VNCD_STATE_DIR`
- [x] 1.2 Tokens accepted by the web password guard for agent paths only
- [x] 1.3 Scope checks for HTTP agent endpoints, MCP `tools/call`, and a filtered `tools/list`
- [x] 1.4 Token API for the person; refused for tokens and without `WEB_PASSWORD`
- [x] 1.5 The journal records the token label
- [x] 1.6 Warn in the log, the token API and `tokens.html` when the desktop runs as root or `PASSWORD` is the default
- [x] 1.7 `cargo fmt`, `clippy -D warnings`, `cargo test`

## 2. Web client

- [x] 2.1 `tokens.html` and the dock settings entry

## 3. Docs

- [x] 3.1 README and README.zh-TW, including the `USER` and `PASSWORD` a limited token needs

## 4. Check

- [x] 4.1 On a built xfce4 image with `WEB_PASSWORD`: make an observe-only token on `tokens.html`, see screenshots work and clicks, `exec` and CDP refused; revoke it and see it refused
