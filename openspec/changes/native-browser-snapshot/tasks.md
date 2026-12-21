## 1. Benchmark

- [x] 1.1 Throwaway comparison with Playwright MCP on shared fixtures; results in the proposal

## 2. vncd

- [x] 2.1 `snapshot.rs`: DevTools client, snapshot across frames and OOPIFs, refs kept per snapshot
- [x] 2.2 `browser_click_ref` with hit testing and real mouse events; `browser_fill_ref`
- [x] 2.3 Journal, take over, approvals, activity log, `browser:observe` and `browser:act` scopes
- [x] 2.4 `cargo fmt`, `clippy -D warnings`, `cargo test`

## 3. Docs

- [x] 3.1 README and README.zh-TW

## 4. Check

- [ ] 4.1 On a built xfce4 image with the benchmark page: snapshot without the password value; clicks land in a nested iframe, a cross-site iframe, open and closed shadow roots and a portal after scrolling; a covered button is refused; a fill sets a field; a ref from an older snapshot is refused
