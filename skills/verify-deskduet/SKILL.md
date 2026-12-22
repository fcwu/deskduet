---
name: verify-deskduet
description: Build a DeskDuet image, run it, and drive a feature through the web client, the HTTP API, MCP or the Browser API to prove a change works. Use when checking a pull request, reproducing a bug, or running a regression sweep.
---

# Verify DeskDuet

DeskDuet can drive itself: screenshots, input, MCP and the Browser API are all on the web port, so a check needs `docker`, `curl`, `jq` and, for the web client, a browser you can script. What to drive for each area is in [`docs/feature-map/`](../../docs/feature-map/README.md); this file is how.

## 1. Build what you are checking

```sh
make build TAG=check FLAVOR=xfce4            # BASE_IMAGE=ubuntu:26.04 by default
make test && make lint                       # vncd unit and integration tests
```

- Pick the flavor the change touches. Changes to WebRTC, sound or Wayland input need `labwc` or `gnome` on `ubuntu:26.04`; see [flavors](../../docs/feature-map/flavors.md).
- `make test` keeps cargo's target dir in the `vncd-target` volume. After switching branches, `touch vncd/src/*.rs` first, or the tests can run an old binary.
- A frontend-only change can be copied into a running container instead (see DEVELOPMENT.md); reload the page with the cache bypassed.

## 2. Run a container for the check

Use your own name and port so you do not collide with another check, and keep credentials in files, never on the command line you paste into a report:

```sh
mkdir -p /tmp/dd && printf 'web-%s' "$(openssl rand -hex 6)" > /tmp/dd/web
docker run -d --name dd-check -p 6090:80 --shm-size 1g \
  -e WEB_PASSWORD="$(cat /tmp/dd/web)" -e USER=doro -e PASSWORD="$(openssl rand -hex 8)" \
  -e MODE=agent ghcr.io/fcwu/deskduet:check
export DD_URL=http://localhost:6090 DD_AUTH=/tmp/dd/web
```

Add the environment variables the feature file names. Run as a non-root `USER` with a non-default `PASSWORD` unless the check is about root or the default password: token scopes only hold under those settings.

## 3. Confirm it is healthy and running your build

```sh
until [ "$(docker inspect -f '{{.State.Health.Status}}' dd-check)" = healthy ]; do sleep 2; done
[ "$(docker inspect -f '{{.Image}}' dd-check)" = "$(docker image inspect -f '{{.Id}}' ghcr.io/fcwu/deskduet:check)" ] && echo same-image
curl -s -H "Authorization: Bearer $(cat $DD_AUTH)" $DD_URL/api/state | jq -c '.data | {mode: .config.mode, control}'
```

HTTP answers are wrapped as `{"code": 200, "data": {...}}`; read fields under `.data`. The health check needs about 30 seconds. A container started from an older tag passes every check except the one you changed, so compare the image id before you trust a result.

## 4. Drive the feature

| Surface | How |
|---|---|
| HTTP API | `curl -H "Authorization: Bearer $(cat $DD_AUTH)" $DD_URL/api/...` |
| MCP | `skills/verify-deskduet/mcp.sh <tool> '<json>'`; `mcp.sh --list` shows what the credential may call |
| Agent token | make one in `tokens.html` or with `POST /api/tokens`, save it to a file with `jq -r .data.token > /tmp/dd/tok`, then `DD_AUTH=/tmp/dd/tok` |
| Web client | open `$DD_URL/` in a scripted browser and log in. The top bar `#vncd_bar` is in the page itself; the dock, its popovers and the approval and handoff cards (`#vncd_approvals`) are inside the noVNC iframe: query `document.querySelector('#vncFrame').contentDocument` |
| The desktop itself | `mcp.sh screenshot` to look, `mcp.sh click`/`type`/`key` to act, `mcp.sh exec '{"command":"..."}'` to set up files or start programs |
| Browser API | `curl $DD_URL/api/browser/json/version` with the header, or Playwright `connectOverCDP` |

To act as the person in the web client, use the page's own controls: a click on the desktop canvas takes over, the dock's Take over and Hand back buttons switch control, approval cards have `[data-decide="approve"]` and `[data-decide="deny"]`, handoff cards `[data-finish="done"]` and `[data-finish="cancel"]`. Calling `PUT /api/control` with the web password is the same path the page uses and counts.

## 5. Evidence

- Save screenshots with `curl -o` from `/api/screenshot` or the browser's own screenshot, and JSON answers with `jq`.
- Show the trigger and the end state: the call or click, then the answer, the card, the refusal or the screen it produced.
- Redact before you attach. Tokens are shown once in `tokens.html` and in the `POST /api/tokens` answer; screenshots of either carry the secret.
- Write the PR's test section as "drove `<area>.md`: <paths>, evidence attached", and name every path you could not reach and why.

## 6. Clean up

```sh
docker rm -f dd-check && rm -rf /tmp/dd
```

Remove images you tagged for the check if you will not reuse them.

## Proof bar

- A check exercises the user's path, through the page, the documented HTTP endpoints or MCP tools, and shows the observable result. Reading vncd's state after the path ran is fine; calling something only tests can reach is not proof.
- Read the area's feature file and cover each path the change can affect: success, refusal, timeout, take over in the middle, restart, the person's side and the agent's side.
- A claim about what an agent cannot do is proved with an agent token, since the web password opens everything.
- For a broad regression, walk the feature map's sweep order and finish with [multi-surface journeys](../../docs/feature-map/multi-surface-journeys.md).
