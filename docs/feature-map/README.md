# DeskDuet feature map

A behavior-level inventory of what DeskDuet does, one file per area. Contributors and agents use it to decide what to drive when they check a change and what counts as evidence; reviewers use it as the regression checklist. How to build, run and drive a container is in [`skills/verify-deskduet`](../../skills/verify-deskduet/SKILL.md).

The OpenSpec specs under `openspec/specs/` say what must hold. These files say how to reach each feature, how to drive it and what makes a check pass falsely, and name the requirements they exercise by capability and requirement name.

Each area file has four sections:

- **Sub-features**: what exists in the area.
- **How to reach it**: the page, dock entry, environment variable, endpoint or MCP tool.
- **Driving it**: the `docker run` settings and calls that exercise it.
- **Gotchas**: what makes a check lie.

## Baseline preconditions

- A container from the image you built for the change, healthy, with its image id compared to the build; see the skill.
- `WEB_PASSWORD` set, a non-root `USER` and a non-default `PASSWORD`, unless the area is about those settings.
- `MODE=agent` for anything about control, take over, the top bar or recording defaults; `MODE=person` to check the defaults most people run.
- One container per check, on its own port and name. Cookies are per port, but a stale tab of another check on the same port logs you into the wrong container.
- Credentials and tokens in files, never in a report, a screenshot or a shell line you paste.

## Proof and skip reporting

- Exercise every path the change can affect: success, refusal, timeout, a take over in the middle, a restart, and both the person's side in the page and the agent's side over HTTP or MCP.
- Record the trigger and the end state.
- A claim about what an agent cannot do is shown with an agent token that lacks the scope, since the web password opens everything.
- When a path is out of reach, such as WebRTC sound in a headless browser or arm64 on an amd64 host, name it, say what blocks it and cover the closest path that remains.

## Keeping it current

A pull request that adds or changes a user-facing surface, an environment variable, an endpoint or an MCP tool updates the matching file here. A new area gets a new file and a line below.

## Full sweep

Walk the areas in this order; each builds on the ones above it.

1. [connect-and-login](connect-and-login.md): the noVNC page, `WEB_PASSWORD` login and sessions, cookies, `RELATIVE_URL_ROOT`, reverse proxies, health.
2. [top-bar-and-dock](top-bar-and-dock.md): the floating dock and its popovers, the top bar and its items, clipboard, sound, resize, file drop, the iframe `postMessage` interface.
3. [take-over](take-over.md): `MODE`, take over and hand back, what a take over stops.
4. [agent-api](agent-api.md): screenshots, input, typing, windows, wait, MCP, the observation check.
5. [action-journal](action-journal.md): `act_N`, idempotency keys, uncertain actions, `resolve_action`.
6. [agent-tokens](agent-tokens.md): `tokens.html`, scopes, the root and default-password warnings.
7. [approvals](approvals.md): `APPROVAL_REQUIRED`, `request_approval`, cards, exact-call binding.
8. [browser](browser.md): snapshots and refs, `browser_run`, handoffs, browser tasks, named profiles, the Browser API.
9. [exec-and-files](exec-and-files.md): `exec`, `read_file`, `write_file`, the clipboard tools, file upload.
10. [recording](recording.md): record modes, the activity log, notes.
11. [flavors](flavors.md): xfce4, gnome, labwc, GNOME on Wayland, WebRTC, the IME bridge, extra programs.
12. [multi-surface-journeys](multi-surface-journeys.md): flows that cross areas.
