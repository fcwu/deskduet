## 1. vncd

- [x] 1.1 `journal.rs`: records, idempotency keys, uncertain after a restart, resolve, file in `VNCD_STATE_DIR`
- [x] 1.2 MCP side-effect tools and `/api/input` go through the journal; results carry the action id
- [x] 1.3 MCP `actions` and `resolve_action`, `GET /api/journal`
- [x] 1.4 `cargo fmt`, `clippy -D warnings`, `cargo test`

## 2. Docs

- [x] 2.1 README and README.zh-TW

## 3. Check

- [ ] 3.1 On a built xfce4 image: an `exec` cut off by `docker restart` is uncertain afterwards, its key is refused, and it can be resolved; a confirmed action's key replays
