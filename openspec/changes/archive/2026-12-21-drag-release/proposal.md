## Why

On the X11 flavors a `drag` can leave the mouse button held down (#375). `XAgent::run` opens an X connection per request and drops it right after the last step. A drag ends with a pause and then the button release, which is flushed but not synced, so the connection can close before Xvnc handles the release and Xvnc drops it. The next click then only releases the button: the application never sees that click, and the next move paints or selects as if dragging. An agent drawing in a paint program had to click every color twice to get by.

## What Changes

- The X backend waits for the X server to handle every request before it closes its connection, after an error too, so the last release of a drag or click is never lost.
- The Input API requirement states that every button and key an action list presses is released by the time the response is sent.

## Capabilities

### Modified Capabilities
- `web-gateway`: the Input API releases every button and key it pressed before it answers.

## Impact

- `vncd/src/xagent.rs`: `XAgent::run` syncs before the connection closes.
- labwc already does a round trip in `close()`; no change there.
