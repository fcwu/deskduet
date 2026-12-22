## ADDED Requirements

### Requirement: Browser task spaces
The MCP endpoint SHALL offer `browser_task_start` with a `name`, an `isolation` of `isolated_context` (the default) or `shared_profile`, and a `url`, and SHALL accept the `note` every tool's schema offers. It SHALL open a tab at the URL, in a new browser context for `isolated_context`, and return a task id that holds the tab. At most 16 tasks SHALL be open at once.

`browser_snapshot`, `browser_click_ref`, `browser_fill_ref` and `browser_run` SHALL take an optional `task`. With it they SHALL act only on that task's open tabs, the newest when no tab is named, and refuse a tab or a snapshot of another tab. Without it they SHALL refuse a tab an open task holds and, when no tab is named, use the most recently used tab no task holds.

`browser_task_stop` SHALL close the task's tabs and dispose its browser context; later calls with the task SHALL be refused.

#### Scenario: Isolated context
- **WHEN** the browser profile has a cookie for a site and an agent opens an `isolated_context` task on that site
- **THEN** the task's page has no cookie, and a `shared_profile` task on the same site has it

#### Scenario: Held tabs
- **WHEN** a task holds a tab and an agent calls `browser_snapshot` without `task`
- **THEN** the snapshot is of a tab no task holds, and naming the held tab is refused

### Requirement: Per-task take over
The state SHALL list open tasks with id, name, isolation, tabs, status and agent. `POST /api/tasks/{id}` with `{"action": "take_over"}` SHALL pause a task, so calls with it are refused until `{"action": "hand_back"}`; `{"action": "stop"}` SHALL stop it as `browser_task_stop` does. Agent tokens SHALL be refused with `403`. The page SHALL show open tasks in the dock with these actions.

#### Scenario: Pause one task
- **WHEN** the person takes over one of two tasks
- **THEN** calls with that task are refused and the other task goes on
