## ADDED Requirements

### Requirement: Browser snapshot
The MCP endpoint SHALL offer `browser_snapshot`, which SHALL return the accessibility tree of the most recently used Chromium tab, or of the tab `page` names, as indented lines of role, name, value and states, each with a ref. The snapshot SHALL include same-process frames and out-of-process frames under their `<iframe>`, and elements in open and closed shadow roots. A field whose value Chromium masks, or that it marks protected, SHALL show `(password)` and no value. The text SHALL name the snapshot id, the tab id, title and URL, and the other tabs, and SHALL stop at 60,000 characters with a note. vncd SHALL start Chromium first when it is not running.

#### Scenario: Password field
- **WHEN** a page has a password field holding a value and the agent takes a snapshot
- **THEN** the line for the field shows `(password)` and the value appears nowhere in the result

### Requirement: Acting on snapshot refs
`browser_click_ref` and `browser_fill_ref` SHALL take a `ref` and an optional `snapshot_id`, the latest snapshot by default. They SHALL refuse when that snapshot is not the latest of its tab, when control changed hands since it was taken, when the element is gone, or when its role or name changed. `browser_click_ref` SHALL scroll the element into view, refuse when the topmost element at its centre is neither it nor inside it, and send mouse move, press and release events at that point. `browser_fill_ref` SHALL accept only text fields, focus the field, select its content and insert the text as typed input.

Both SHALL be side-effect tools: written to the action journal, accepting idempotency keys, refused while taken over, allowed in `APPROVAL_REQUIRED`, and shown in the activity log. Agent tokens SHALL need `browser:observe` for `browser_snapshot` and `browser:act` for the other two.

A `browser_click_ref` call SHALL wait for the person's approval, as when `APPROVAL_REQUIRED` names it, when the name of the element it aims at contains one of these words, ignoring case: delete, remove, pay, purchase, buy, place order, confirm order, checkout, transfer, send money, unsubscribe, close account, 刪除, 移除, 付款, 購買, 結帳, 轉帳. The approval's reason SHALL name the element.

#### Scenario: Destructive control
- **WHEN** `APPROVAL_REQUIRED` is empty and the agent clicks the ref of a button named "Delete report"
- **THEN** nothing is clicked, the call returns a pending approval whose reason names "Delete report", and the same call with that approval, once approved, clicks it

#### Scenario: Ref from an older snapshot
- **WHEN** the agent takes two snapshots of a tab and clicks a ref with the first one's id
- **THEN** the click is refused and nothing is clicked

#### Scenario: Covered element
- **WHEN** a transparent element lies over a button and the agent clicks the button's ref
- **THEN** the click is refused, naming what covers it
