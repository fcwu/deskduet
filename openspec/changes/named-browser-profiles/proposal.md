## Why

An `isolated_context` task starts signed out every time, and a `shared_profile` task uses every sign-in of the person's own browsing. Agents that work on a few sites signed in need a middle ground: a browser that keeps only the sign-ins made for it, and that a token must be allowed to use.

## What Changes

- `BROWSER_PROFILES` names up to 8 profiles. Each is its own Chromium, started on demand, with its data in `~/.config/deskduet/profiles/<name>` and its DevTools on a port from 9230 that the Browser API does not expose.
- `browser_task_start` takes `profile`: the task opens a tab in that profile's Chromium, with isolation `named_profile`. Other browser tools find the profile through the task.
- Token scope `browser:profiles`: starting a profile task, or using one, needs it on top of the tool's own scope.
- Sign-in expiry needs nothing new: a run that reaches a sign-in page hands the step to the person, who signs in in the profile's window.

## Capabilities

### Modified Capabilities
- `web-gateway`: named browser profiles for tasks.

## Impact

- `config.rs`, `programs.rs`, `browser.rs`, `state.rs`, `tasks.rs`, `runs.rs`, `mcp.rs`, `tokens.rs`, `frontend/tokens.html`.
- Each profile in use is a Chromium process of its own, so memory grows with the profiles in use.
- One scope covers every profile; a token cannot be limited to one profile.
