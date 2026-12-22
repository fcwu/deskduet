# Action journal

Every action that changes the desktop gets an id and a state, so an agent can retry safely and find out what a cut-off action did.

Specs: web-gateway: Action journal, Idempotency keys, Reading and resolving the journal.

## Sub-features

- ids: `act_N` in `_meta.action_id` of MCP results and `actionId` of HTTP answers, for `click`, `move`, `drag`, `scroll`, `key`, `type`, `exec`, `write_file`, `clipboard_set`, ref clicks and fills, and `POST /api/input`.
- idempotency: `idempotency_key` returns the first result for the same call; the same key with other arguments is refused; a key whose action failed may be reused.
- uncertain: an action cut off by a vncd restart, an `exec` timeout or a take over during `exec`. Its key is refused until settled.
- reading: MCP `actions` (`state`, `limit`), `GET /api/journal?state=uncertain&limit=20`.
- resolving: MCP `resolve_action` (`action_id`, `happened`).
- storage: the newest 500 in `journal.jsonl` under `VNCD_STATE_DIR` (`/var/lib/deskduet`).

## How to reach it

Any agent credential; `actions` needs `desktop:observe`, `resolve_action` needs `desktop:act`.

## Driving it

```sh
mcp.sh write_file '{"path":"a.txt","content":"1","idempotency_key":"k1"}' | jq '.result._meta'
mcp.sh write_file '{"path":"a.txt","content":"1","idempotency_key":"k1"}' | jq '.result._meta'   # same act_N, not run again
mcp.sh write_file '{"path":"a.txt","content":"2","idempotency_key":"k1"}'                         # refused
mcp.sh exec '{"command":"sleep 5","timeout_ms":1000}'                                             # uncertain
mcp.sh actions '{"state":"uncertain"}'
mcp.sh resolve_action '{"action_id":"act_N","happened":false}'
```

Restart: start an `exec '{"command":"sleep 60"}'`, run `docker restart` on the container, and list `uncertain` after it is healthy again.

## Gotchas

- The journal survives a restart only while `VNCD_STATE_DIR` survives; `docker rm` and a new container start empty.
- Typed text and file contents are kept only in results of actions with a key, at most 16 KiB; a check that expects the content in every journal entry is wrong.
- A call refused as a stale observation or during a take over ran nothing, so the same key works on the retry.
