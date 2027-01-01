## Why

The workflow referred to every action by a tag or branch that its owner can move, among them `dtolnay/rust-toolchain@stable`. The `release` and `vncd` jobs set no `permissions`, so they got the repository default, which is read and write. A changed action would have run with a token that can write to the repository, and in the publishing jobs with one that can push images.

## What Changes

- Every action in `.github/workflows/` is pinned to a full commit SHA, with the version in a comment.
- The workflow's default token permission is `contents: read`. The jobs that push images or create the monthly release keep the permissions they already ask for.

## Capabilities

### Modified Capabilities
- `image-build`: adds the requirement on pinned actions and token permissions.

## Impact

- `.github/workflows/ci.yml` only. The images do not change.
- Updating an action now means changing its SHA.
