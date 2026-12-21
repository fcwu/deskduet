## 1. vncd

- [x] 1.1 `TAKE_OVER_STRICT` in `Config`, on by default, parsed like other booleans
- [x] 1.2 `Control` can be watched; setting it notifies watchers only on a change
- [x] 1.3 Browser API HTTP and upgrades answer 423 while taken over with the setting on
- [x] 1.4 Open Browser API WebSockets close when the person takes over with the setting on
- [x] 1.5 `exec` kills the running command's process group on a take over with the setting on and returns `Taken over by the user`
- [x] 1.6 `config.takeOverStrict` in `/api/state`
- [x] 1.7 `cargo fmt`, `clippy -D warnings`, `cargo test`

## 2. Web client

- [x] 2.1 Top bar control item and dock say the Browser API keeps working while taken over when the setting is off

## 3. Docs

- [x] 3.1 README and README.zh-TW: `TAKE_OVER_STRICT`, the table of ways an agent changes the desktop and what a take over stops

## 4. Check

- [x] 4.1 On a built xfce4 image in `MODE=agent`: a CDP client is cut off on take over and refused until the hand back; `exec sleep 60` ends when the person takes over
