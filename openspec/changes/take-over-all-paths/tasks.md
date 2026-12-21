## 1. vncd

- [x] 1.1 `Control` can be watched; setting it notifies watchers only on a change
- [x] 1.2 Browser API HTTP and upgrades answer 423 while taken over
- [x] 1.3 Open Browser API WebSockets close when the person takes over
- [x] 1.4 `exec` kills the running command's process group on a take over and returns `Taken over by the user`
- [x] 1.5 `cargo fmt`, `clippy -D warnings`, `cargo test`

## 2. Docs

- [x] 2.1 README and README.zh-TW: the table of ways an agent changes the desktop and what a take over stops

## 3. Check

- [x] 3.1 On a built xfce4 image in `MODE=agent`: a CDP client is cut off on take over and refused until the hand back; `exec sleep 60` ends when the person takes over
