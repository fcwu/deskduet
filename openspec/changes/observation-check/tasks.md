## 1. vncd

- [x] 1.1 `observe.rs`: observations, binding, the check around target points and of the active window
- [x] 1.2 `OBSERVATION_CHECK` in `Config`, `config.observationCheck` in `/api/state`
- [x] 1.3 Screenshots from MCP, `/api/screenshot` and `wait` are kept and return their id
- [x] 1.4 MCP input tools and `/api/input` accept `observation_id` and refuse stale input
- [x] 1.5 A take over or hand back makes observations stale
- [x] 1.6 `cargo fmt`, `clippy -D warnings`, `cargo test`

## 2. Docs

- [x] 2.1 README and README.zh-TW: observations, `OBSERVATION_CHECK`

## 3. Check

- [x] 3.1 On a built xfce4 image: a click aimed at a spot a new window covered after the screenshot is refused; after a new screenshot it runs
