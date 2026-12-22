## ADDED Requirements

### Requirement: Browser runs
The MCP endpoint SHALL offer `browser_run` with up to 50 `steps`, an optional `run_id`, `from`, `approval_id` and `page`. Steps SHALL be `goto` a URL, `wait_for` text or a role and name, `click` or `fill` an element by role and name, `extract` matching lines or the whole snapshot, `assert` that text or an element is present or `absent`, and `handoff` with a reason. A run without `page` SHALL start in a new blank tab when Chromium has no open tab, so that a first `goto` step can load its URL. `click`, `fill`, `wait_for` and `assert` SHALL look the element up in a fresh snapshot, by equal name ignoring case, else by names containing it.

The run SHALL stop and report the step index, the reason and a snapshot of the page when no element or more than one matches, when after a step the page's origin is neither the origin it started on nor that of a `goto` step, when an assertion fails, or when a step that acts fails. It SHALL stop with `taken_over` when the person takes over.

Steps that act (`goto`, `click`, `fill`) SHALL be journaled with the idempotency key `<run_id>:<step index>`. Running the same steps with the same `run_id` SHALL skip steps that were confirmed and refuse to go past one that is uncertain.

#### Scenario: Resume without repeating
- **WHEN** a run fills a form, saves it and stops at a later step, and the agent runs the same steps again from step 0 with the same `run_id`
- **THEN** the form is not saved a second time and the run goes on from where it stopped

#### Scenario: Another site
- **WHEN** a run's click follows a link to a site the run did not `goto`
- **THEN** the run stops at a checkpoint naming the new origin

#### Scenario: No open tab
- **WHEN** Chromium has no open tab and a run without `page` starts with `goto` a URL
- **THEN** the run opens a tab, loads the URL and goes on with the next step

### Requirement: Approvals and handoffs in runs
A `click` on an element whose name contains one of the destructive words that `browser_click_ref` waits for, and a step that `APPROVAL_REQUIRED` names through `browser_click_ref` or `browser_fill_ref`, SHALL stop with `needs_approval` and an approval bound to the run id, step index, step and page URL. Running again with that `approval_id` SHALL let that step run once.

When an element is missing or a wait times out on a page that shows a password field or a captcha, and at a `handoff` step, the run SHALL stop with `waiting_human` and a handoff the page lists in `/api/state`, with reason and URL. The handoff SHALL end as done when the person hands control back or posts `{"done": true}` to `/api/handoffs/{id}`, and as cancelled with `{"done": false}`; agent tokens SHALL be refused with `403`. `browser_wait` SHALL return a handoff once it ended or the wait, at most 10 minutes, passed. A `handoff` step whose handoff the person finished SHALL pass when the run is resumed.

#### Scenario: Destructive click
- **WHEN** a run reaches a click on "Delete account"
- **THEN** it stops with `needs_approval`, and after the person approves, running again with the approval clicks it once

#### Scenario: Sign-in page
- **WHEN** a run looks for an element missing from a page with a password field
- **THEN** it stops with `waiting_human`, the page shows a card, and Done on the card ends `browser_wait` with done
