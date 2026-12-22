# Exec, files and clipboard

Tools that let an agent run commands and move data without typing into a terminal.

Specs: web-gateway: MCP command tool, MCP file tools, MCP clipboard tools, File upload API, Clipboard channel, Pause covers the desktop-changing MCP tools. desktop-runtime: Supervised desktop process set, Clipboard bridge.

## Sub-features

- exec: `sh -c` as the desktop user in their home with the desktop's display, runtime dir and session bus; `timeout_ms` 30000, at most 600000; exit code, stdout and stderr cut at 64 KiB; the process group is killed on timeout or take over; background programs are not waited for.
- files: `read_file` and `write_file` in the home, up to 8 MiB, `encoding` `text` or `base64`; paths outside the home refused, symlinks included; written files belong to the desktop user, missing directories created.
- clipboard: `clipboard_get`, `clipboard_set`; text set here also goes to the browsers showing the desktop.
- upload: `POST /api/upload?name=` with `application/octet-stream`; never overwrites, picks `name (k).ext`.
- activity: the dock and bar show "Ran a command", "Wrote notes.txt" or "Set the clipboard", never the content.

## How to reach it

MCP with `exec`, `file:read`, `file:write`, `clipboard:read`, `clipboard:write`, or the web password.

## Driving it

```sh
mcp.sh exec '{"command":"id -un; echo $DISPLAY$WAYLAND_DISPLAY; pwd"}'
mcp.sh exec '{"command":"sleep 5","timeout_ms":500}'
mcp.sh write_file '{"path":"deep/dir/n.txt","content":"中文"}' && mcp.sh read_file '{"path":"deep/dir/n.txt"}'
mcp.sh read_file '{"path":"/etc/shadow"}'                         # refused
mcp.sh exec '{"command":"ln -s /etc ~/etc-link"}' && mcp.sh read_file '{"path":"etc-link/hostname"}'   # refused
mcp.sh clipboard_set '{"text":"from agent"}' && mcp.sh clipboard_get   # the page's clipboard item shows it too
curl -s -H "Authorization: Bearer $(cat $DD_AUTH)" -H 'content-type: application/octet-stream' \
  --data-binary @/etc/hosts "$DD_URL/api/upload?name=hosts.txt"
```

## Gotchas

- On a root desktop `exec` can read the web password from vncd's own process; that is why tokens warn on root.
- The clipboard round trip through `clipboard_set` and `clipboard_get` alone proves little; check that a desktop program or the page sees the text.
- A background program that keeps stdout open makes `exec` wait until the timeout; redirect its output.
