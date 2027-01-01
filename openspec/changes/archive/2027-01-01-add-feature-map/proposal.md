## Why

DeskDuet's surface has grown to a web client with a dock and a top bar, take over, approval and handoff cards, tokens, about forty MCP tools, the Browser API, recording and five image flavors. Checking a change means rebuilding the image and remembering which paths to drive and what counts as proof; each PR's test section is written from scratch, and nothing tells an agent or a reviewer which other surfaces a change can reach. The specs say what must hold, not how to reach a feature, drive it, or what makes a check pass falsely.

## What Changes

- `docs/feature-map/README.md`: baseline preconditions, proof and skip rules, and the areas in sweep order.
- One file per area under `docs/feature-map/`, each with the same four sections: sub-features, how to reach them, how to drive them, gotchas, and the OpenSpec requirements it exercises.
- `skills/verify-deskduet/SKILL.md`: build, run, health check, drive through the agent API, collect evidence and clean up, with a small `mcp.sh` helper.
- README and DEVELOPMENT say that a change to a user-facing surface updates its feature file in the same PR.

Follows Lauren Tan's verification skill and feature map pattern (fcwu/deskduet#386).

## Capabilities

### New Capabilities
- `verification`: the feature map and the verification skill that contributors and agents use to check changes.

## Impact

- New `docs/feature-map/`, `skills/verify-deskduet/`; README, README.zh-TW and DEVELOPMENT get a short pointer.
- No code or image change.
