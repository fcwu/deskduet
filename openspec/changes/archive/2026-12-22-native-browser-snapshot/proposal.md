## Why

Agents read web pages in DeskDuet through screenshots, or through an outside Playwright MCP attached to the Browser API. Screenshots cost many tokens and miss what is off screen. The outside tool knows nothing of take over, the action journal, approvals or agent tokens, and it is slower and leakier than it needs to be.

A throwaway benchmark settled whether vncd should build its own. On the same Chromium in the xfce4 image, on a page with a plain form, nested same-site iframes, a cross-site iframe, open and closed shadow roots, a portal, a virtualized list and a labelled canvas, three runs of nine snapshots each:

| | Native CDP snapshot | Playwright MCP 0.0.87 `browser_snapshot` |
|---|---|---|
| Targets found | 8 of 8 | 7 of 8: misses the closed shadow root |
| Size | 969 characters, about 242 tokens | 1,878 characters, about 470 tokens |
| Median time | 9 ms | 237 to 253 ms |
| Password field value | not shown | shown in clear text |

The native version does not lose on any count, so it goes into vncd.

## What Changes

- MCP `browser_snapshot`: the accessibility tree of the most recently used tab, or a named one, as indented text with a ref per element, across same-process frames, out-of-process frames, shadow roots and portals. It names the snapshot, the tab and the other tabs. Password fields show `(password)` and no value. Output stops at 60,000 characters.
- MCP `browser_click_ref` and `browser_fill_ref`. A ref acts only while its snapshot is the latest of its tab, control has not changed hands since, and the element still has the same role and name. A click scrolls the element into view, refuses when something else is on top of it, and sends real mouse events. A fill focuses the field, selects its text and inserts the new text as typed input.
- Both go through the action journal and idempotency keys, stop on a take over, can be named in `APPROVAL_REQUIRED`, and show in the activity log.
- Agent token scopes `browser:observe` for snapshots and `browser:act` for clicks and fills, apart from `browser:cdp`.
- Chromium starts on demand for snapshots as for the Browser API.

## Capabilities

### Modified Capabilities
- `web-gateway`: native browser snapshot and ref actions.

## Impact

- New `vncd/src/snapshot.rs`; `mcp.rs`, `state.rs`, `browser.rs`, `tokens.rs`, `approvals.rs`, `activity.rs`, `frontend/tokens.html`.
- `tokio-tungstenite` becomes a direct dependency; it was already in the tree through axum, so `Cargo.lock` does not change.
