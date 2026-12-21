## 1. Fix

- [x] 1.1 Test on a real X server: after a drag the core pointer has no button held
- [x] 1.2 `xagent.rs`: sync before the connection closes, after errors too
- [x] 1.3 `cargo fmt`, `clippy -D warnings`, `cargo test`

## 2. Check

- [x] 2.1 80 drags through `/api/input` on the built xfce4 image leave no button held
