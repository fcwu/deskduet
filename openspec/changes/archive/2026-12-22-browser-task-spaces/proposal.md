## Why

Every browser tool acts on "the most recently used tab". Two agent tasks, or an agent and the person, step on each other's tabs, and a task that should not see the person's sign-ins has no way to stay out of them. Taking over is all or nothing: the person cannot pause one task and let another go on.

## What Changes

- MCP `browser_task_start {name, isolation, url}` opens a tab the task holds. `isolated_context`, the default, is a new browser context with no cookies or sign-ins, thrown away when the task stops. `shared_profile` is a tab in the browser's own profile.
- `browser_snapshot`, `browser_click_ref`, `browser_fill_ref` and `browser_run` take `task`: with it they act only in that task's tabs; without it they leave every task's tabs alone.
- `browser_task_stop {task}` closes the task's tabs and its context.
- The page lists open tasks in the dock. The person can take one task over, hand it back, or stop it, through `POST /api/tasks/{id}`; the global take over still stops everything.
- Neither isolation is a sandbox. Both run in the same Chromium; a `shared_profile` task can use every site the profile is signed in to, and the README says so.

## Capabilities

### Modified Capabilities
- `web-gateway`: browser task spaces with tab holding and per-task take over.

## Impact

- New `vncd/src/tasks.rs`; `snapshot.rs`, `mcp.rs`, `state.rs`, `web.rs`, `tokens.rs`, `activity.rs`, `frontend/static/vncd-dock.js`.
- Tabs a task's page opens itself, such as pop-ups, are not held by the task.
