## ADDED Requirements

### Requirement: Browser runs
The MCP endpoint SHALL offer `browser_run` with up to 50 `steps`, an optional `run_id`, `from`, `approval_id` and `page`. Steps SHALL be `goto` a URL, `wait_for` text or a role and name, `click` or `fill` an element by role and name, `extract` matching lines or the whole snapshot, `assert` that text or an element is present or `absent`, and `handoff` with a reason. A run without `page` SHALL start in a new blank tab when Chromium has no open tab, so that a first `goto` step can load its URL. `click`, `fill`, `wait_for` and `assert` SHALL look the element up in a fresh snapshot, by equal name ignoring case, else by names containing it. `click` and `fill` SHALL take new snapshots until exactly one element matches or more than one does, and `assert` until its condition holds, for up to the step's `timeout_ms`, 5 seconds by default; `wait_for` SHALL wait up to its `timeout_ms`, 10 seconds by default. No step SHALL wait longer than 120 seconds.

The `steps` schema in `tools/list` SHALL describe each kind of step as its own object, with its fields, defaults and the optional `note` and `ask`. The description of `browser_run` SHALL tell the agent to add a `wait_for` step for a result the page shows some time after a click.

The run SHALL stop and report the step index, the reason and a snapshot of the page when no element matches once the wait is over or more than one matches, when after a step the page's origin is neither the origin it started on nor that of a `goto` step, when an assertion fails, or when a step that acts fails. It SHALL stop with `taken_over` when the person takes over.

Steps that act (`goto`, `click`, `fill`) SHALL be journaled with the idempotency key `<run_id>:<step index>`. Running the same steps with the same `run_id` SHALL skip steps that were confirmed and refuse to go past one that is uncertain.

#### Scenario: Resume without repeating
- **WHEN** a run fills a form, saves it and stops at a later step, and the agent runs the same steps again from step 0 with the same `run_id`
- **THEN** the form is not saved a second time and the run goes on from where it stopped

#### Scenario: Another site
- **WHEN** a run's click follows a link to a site the run did not `goto`
- **THEN** the run stops at a checkpoint naming the new origin

#### Scenario: Result shown later
- **WHEN** a click makes the page show a button two seconds later and the next step clicks that button
- **THEN** the second click waits for the button and runs, and the run does not stop

#### Scenario: No open tab
- **WHEN** Chromium has no open tab and a run without `page` starts with `goto` a URL
- **THEN** the run opens a tab, loads the URL and goes on with the next step

### Requirement: Approvals and handoffs in runs
Which steps need the person SHALL be the agent's judgement: a step the agent marks `"ask": true`, and a `click` or `fill` that `APPROVAL_REQUIRED` names through `browser_click_ref` or `browser_fill_ref`, SHALL stop with `needs_approval` and an approval bound to the run id, step index, step and page URL. Running again with that `approval_id` SHALL let that step run once. The description of `browser_run` SHALL tell the agent to mark every step that cannot be undone, such as one that submits, pays, deletes or publishes.

When an element is missing or a wait times out on a page that shows a password field or a captcha, and at a `handoff` step, the run SHALL stop with `waiting_human` and a handoff the page lists in `/api/state`, with reason and URL. The handoff SHALL end as done when the person hands control back or posts `{"done": true}` to `/api/handoffs/{id}`, and as cancelled with `{"done": false}`; agent tokens SHALL be refused with `403`. `browser_wait` SHALL return a handoff once it ended or the wait, at most 10 minutes, passed. A `handoff` step whose handoff the person finished SHALL pass when the run is resumed.

#### Scenario: Step marked ask
- **WHEN** a run reaches a click on "Delete account" that the agent marked `"ask": true`
- **THEN** it stops with `needs_approval`, and after the person approves, running again with the approval clicks it once

#### Scenario: Sign-in page
- **WHEN** a run looks for an element missing from a page with a password field
- **THEN** it stops with `waiting_human`, the page shows a card, and Done on the card ends `browser_wait` with done
