## 1. Feature map

- [x] 1.1 `docs/feature-map/README.md`: preconditions, proof and skip rules, sweep order
- [x] 1.2 Area files: connect-and-login, top-bar-and-dock, take-over, agent-api, action-journal, agent-tokens, approvals, browser, exec-and-files, recording, flavors, multi-surface-journeys

## 2. Skill

- [x] 2.1 `skills/verify-deskduet/SKILL.md` and `mcp.sh`

## 3. Docs

- [x] 3.1 README, README.zh-TW and DEVELOPMENT: a UI change updates its feature file

## 4. Check

- [x] 4.1 Drive `agent-tokens.md`, `approvals.md` and `browser.md` with the skill on a built image, as a redo of the #380–#385 test sections, and attach the evidence to the PR. The run found six places where the files disagreed with vncd (wrapped HTTP answers, the bar outside the iframe, `browser_task_start` needing `name`, task tabs under `pages`, approval reuse order, `/api/state` fields); all were corrected from what the container answered
