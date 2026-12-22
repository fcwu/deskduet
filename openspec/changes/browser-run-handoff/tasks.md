## 1. vncd

- [x] 1.1 `runs.rs`: steps, checkpoints, site check, journaled steps keyed by run and step
- [x] 1.2 Steps marked `"ask": true` and `APPROVAL_REQUIRED` stop for an approval; resume with `approval_id`
- [x] 1.3 Handoffs: sign-in, captcha, `handoff` steps; finished by hand back, Done or refused; `browser_wait`
- [x] 1.4 `POST /api/handoffs/{id}` for the person; handoffs in `/api/state`
- [x] 1.5 A run without `page` opens a blank tab when Chromium has none
- [x] 1.6 `click`, `fill` and `assert` wait for their element up to `timeout_ms`; one JSON Schema per step kind in `tools/list`; the description says when to add `wait_for` and which steps to mark `ask`
- [x] 1.7 `cargo fmt`, `clippy -D warnings`, `cargo test`

## 2. Web client

- [x] 2.1 Handoff cards with Done and I will not

## 3. Docs

- [x] 3.1 README and README.zh-TW, with `browser_run` and `browser_wait` in the scope tables; the same on `tokens.html`

## 4. Check

- [x] 4.1 On a built xfce4 image: a run fills and saves a form, stops for approval at a Delete account step marked `ask`, and resumed from step 0 with the approval does not save twice; a link to another site stops at a checkpoint; an ambiguous name stops; a sign-in page hands off and the card's Done ends `browser_wait`; with no tab open, a run that starts with `goto` opens one; a click on a button the page shows two seconds after the previous click waits for it
