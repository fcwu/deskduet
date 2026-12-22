## 1. vncd

- [x] 1.1 `approvals.rs`: request, decide, consume once, expire, wait
- [x] 1.2 `APPROVAL_REQUIRED` policy; MCP gate, `request_approval`, `wait_approval`, `approval_id` on side-effect tools
- [x] 1.3 Input approvals bound to an observation vncd takes; refused when the screen changed
- [x] 1.4 HTTP: `/api/input` with `approval_id`, `GET /api/approvals/{id}`, `POST /api/approvals/{id}/decision` for the person only
- [x] 1.5 Pending approvals in `/api/state`
- [x] 1.6 `cargo fmt`, `clippy -D warnings`, `cargo test`

## 2. Web client

- [x] 2.1 Approval cards with Approve once and Deny; targets marked on the desktop

## 3. Docs

- [x] 3.1 README and README.zh-TW

## 4. Check

- [x] 4.1 On a built xfce4 image with `APPROVAL_REQUIRED=exec,click`: an `exec` waits, shows a card, runs once after Approve once; approved for one command and used for another is refused; a click approved and then a window opening over the target is refused
