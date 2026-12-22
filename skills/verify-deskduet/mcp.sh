#!/bin/sh
# Call one MCP tool on a running DeskDuet and print the JSON-RPC answer.
#
#   mcp.sh <tool> '<arguments json>'      e.g. mcp.sh screenshot '{"max_width":800}'
#   mcp.sh --list                         tools/list, as the credential sees it
#
# DD_URL   base URL of the desktop, default http://localhost:6080
# DD_AUTH  file holding the web password or an agent token (sent as a Bearer);
#          leave unset for a desktop without WEB_PASSWORD
set -eu
url="${DD_URL:-http://localhost:6080}/api/mcp"
if [ "${1:-}" = --list ]; then
  body='{"jsonrpc":"2.0","id":1,"method":"tools/list"}'
else
  tool="$1"; args="${2:-}"; [ -n "$args" ] || args="{}"
  body=$(printf '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"%s","arguments":%s}}' "$tool" "$args")
fi
if [ -n "${DD_AUTH:-}" ]; then
  exec curl -sS -H "Authorization: Bearer $(cat "$DD_AUTH")" -H 'content-type: application/json' \
    -H 'accept: application/json, text/event-stream' "$url" -d "$body"
fi
exec curl -sS -H 'content-type: application/json' -H 'accept: application/json, text/event-stream' "$url" -d "$body"
