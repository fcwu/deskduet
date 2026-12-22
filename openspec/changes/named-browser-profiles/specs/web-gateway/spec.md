## ADDED Requirements

### Requirement: Named browser profiles
`BROWSER_PROFILES` SHALL name up to 8 profiles of lowercase letters, digits and `-`, up to 32 characters each; other values SHALL stop vncd with an error. Each profile SHALL be a Chromium of its own, started when a task first needs it, with its user data in `~/.config/deskduet/profiles/<name>` of the desktop user and DevTools on 127.0.0.1 only.

`browser_task_start` SHALL take a `profile` from `BROWSER_PROFILES` and open the task's tab in that profile's Chromium, with isolation `named_profile`; an unknown profile SHALL be refused with the configured names. Browser tools called with the task SHALL act in that Chromium. Stopping the task SHALL close its tabs and keep the profile's data. When vncd shuts down it SHALL close each running profile's Chromium so that recent sign-ins are written to disk.

An agent token SHALL need the scope `browser:profiles`, besides the tool's own scope, to start a task with `profile` or to call a browser tool with a profile task.

#### Scenario: Sign-ins stay
- **WHEN** a task in profile `work` signs in to a site and stops, and a later task opens the site in `work`
- **THEN** the later task is signed in, and the default browser is not

#### Scenario: Token without the scope
- **WHEN** a token with `browser:act` but not `browser:profiles` starts a task with `profile`
- **THEN** the call is refused, naming `browser:profiles`
