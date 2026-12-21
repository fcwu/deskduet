## 1. vncd

- [x] 1.1 `BROWSER_PROFILES`: names checked, at most 8
- [x] 1.2 A Chromium per profile with its own user data directory and DevTools port, started on demand
- [x] 1.3 `profile` on `browser_task_start`; browser tools, runs and stops use the task's browser
- [x] 1.4 Scope `browser:profiles` for profile tasks
- [x] 1.5 `cargo fmt`, `clippy -D warnings`, `cargo test`

## 2. Docs

- [x] 2.1 README and README.zh-TW: setting, scope, signing in once; `browser:profiles` in the scope tables and on `tokens.html`

## 3. Check

- [x] 3.1 On a built xfce4 image with `BROWSER_PROFILES=work`: a cookie set in a `work` task is there for the next `work` task and after a container restart, and not in the default browser
