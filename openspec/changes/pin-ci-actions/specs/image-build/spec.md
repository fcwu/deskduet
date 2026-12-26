## ADDED Requirements

### Requirement: Pinned actions and least token permissions
Every action a workflow uses SHALL be pinned to a full commit SHA, with its version in a comment. The workflow SHALL give `GITHUB_TOKEN` only `contents: read` by default, and a job that needs more SHALL ask for it in its own `permissions`: `packages: write` to push images, `contents: write` to create the monthly tag and release.

#### Scenario: Moved tag
- **WHEN** the owner of an action moves its version tag to another commit
- **THEN** CI keeps running the pinned commit

#### Scenario: Test job
- **WHEN** the `vncd` job runs on a push to `main`
- **THEN** its `GITHUB_TOKEN` cannot write to the repository or push packages
