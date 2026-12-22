## 1. vncd

- [x] 1.1 `tasks.rs`: registry, tab holding, per-task take over and stop, at most 16 open tasks
- [x] 1.2 `browser_task_start` and `browser_task_stop` over CDP: new browser context or shared profile tab; close tabs and dispose the context
- [x] 1.3 `task` on `browser_snapshot`, `browser_click_ref`, `browser_fill_ref`, `browser_run`; calls without it skip held tabs
- [x] 1.4 `POST /api/tasks/{id}` for the person; open tasks in `/api/state`
- [x] 1.5 `browser_task_start`, `actions`, `resolve_action` and `wait_approval` accept `note`, which every tool's schema offers
- [x] 1.6 `cargo fmt`, `clippy -D warnings`, `cargo test`

## 2. Web client

- [x] 2.1 Browser tasks in the dock with Take over, Hand back and Stop

## 3. Docs

- [x] 3.1 README and README.zh-TW, saying neither isolation is a sandbox, with `browser_task_start` and `browser_task_stop` in the scope tables; the same on `tokens.html`

## 4. Check

- [x] 4.1 On a built xfce4 image: an isolated task does not see a cookie the shared profile has and a shared task does; calls without a task get a tab no task holds; a ref from one task's tab is refused for another; taking one task over pauses it and Stop closes its tabs
