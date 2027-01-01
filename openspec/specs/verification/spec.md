# verification Specification

## Purpose
How DeskDuet's user-facing behavior is described in the feature map and verified against a running container.

## Requirements

### Requirement: Feature map
The repository SHALL keep a behavior-level feature map under `docs/feature-map/`. `README.md` SHALL state the baseline preconditions for a check, the rules for what counts as proof and how to report a path that cannot be reached, and list every area file in the order of a full sweep, ending with the journeys that cross areas. Each area file except the journeys SHALL have the sections "Sub-features", "How to reach it", "Driving it" and "Gotchas"; the journeys file SHALL list numbered steps and the proof for each journey. Every file SHALL name the OpenSpec requirements it exercises by capability and requirement name instead of restating them.

#### Scenario: Every area is listed
- **WHEN** a reviewer lists the files in `docs/feature-map/`
- **THEN** each file appears in the sweep order of `README.md` and has a Specs line, and every area file but the journeys has the four sections

### Requirement: Verification skill
The repository SHALL keep `skills/verify-deskduet/SKILL.md`, which SHALL say how to build an image, start a container for a check, confirm it is healthy and runs the code under test, drive features through the web client, the HTTP API, MCP and the Browser API, collect evidence, and remove what the check started. It SHALL point to the feature map for what to drive and state the proof bar.

#### Scenario: An agent checks a change
- **WHEN** an agent is asked to verify a change to approvals
- **THEN** the skill and `approvals.md` are enough to build, run, drive the approval paths and report evidence without reading the source

### Requirement: Keeping the map current
README and DEVELOPMENT SHALL say that a change to a user-facing surface, an environment variable, an endpoint or an MCP tool updates the matching feature file in the same pull request.

#### Scenario: A new environment variable
- **WHEN** a pull request adds an environment variable
- **THEN** the feature file of its area names the variable and how to drive it
