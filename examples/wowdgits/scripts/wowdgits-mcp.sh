#!/bin/sh
# Call one wowdgits MCP tool and print the JSON response.
set -eu

tool="${1:-search_widgets}"
args=${2:-'{}'}
base="${WOWDGITS_MCP:-https://wowdgits.pages.dev/mcp}"

case "$tool" in
    ''|*[!a-zA-Z0-9_]*) echo "usage: $0 <tool_name> ['<json arguments>']" >&2; exit 2 ;;
esac
case "$args" in
    \{*) ;;
    *) echo "arguments must be a JSON object, for example '{\"query\":\"pricing\"}'" >&2; exit 2 ;;
esac

if ! command -v curl >/dev/null 2>&1; then
    echo "curl is required to reach the wowdgits MCP endpoint" >&2
    exit 1
fi

printf '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"%s","arguments":%s}}\n' "$tool" "$args" \
    | curl -fsS "$base" -H 'content-type: application/json' --data-binary @-
