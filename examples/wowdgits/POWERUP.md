---
name: wowdgits
description: Build interfaces with the wowdgits widget library, its design kits and its MCP server.
license: MIT
metadata:
  version: "2.0.0"
  tags: ui, widgets, design-systems, mcp
---
# wowdgits

A library of live web widgets plus the design kits that style them. Everything is
copy-paste HTML, CSS and JS — no build step and no account.

## When to use it

- The user wants a card, pricing table, hero, chart, toast, navigation, form, loader or
  any other UI block.
- The user names a design system (shadcn, Tailwind, Material 3, Fluent, daisyUI,
  Primer, Polaris…) and wants its tokens.
- No existing widget fits: compose one from blocks instead of inventing markup.

## MCP tools

Endpoint: <https://wowdgits.pages.dev/mcp> — streamable HTTP, JSON-RPC 2.0, no auth.

1. `search_widgets {query, family}` — find candidates.
2. `get_widget {id, props}` — HTML, CSS, JS and the embed URL.
3. `list_kits {kind}` / `get_kit {id}` — design tokens and shape rules.
4. `compose_design {kit, blocks}` — one component when no widget fits.
5. `compose_page {kit, title, sections}` — a full page.
6. `create_widget {kit, name, blocks}` — a brand-new widget.
7. `list_pages` / `get_page {id}` — a whole landing page as one document.

Call it directly:

```sh
curl -s https://wowdgits.pages.dev/mcp \
  -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call",
       "params":{"name":"search_widgets","arguments":{"query":"pricing"}}}'
```

Or use the helper next to this file:

```sh
./scripts/wowdgits-mcp.sh search_widgets '{"query":"pricing"}'
./scripts/wowdgits-mcp.sh get_widget '{"id":"pricing-card"}'
```

## Rules

- Prefer a library widget over a composed one; prefer a composed one over hand-written
  markup.
- Style with the kit's tokens (`--wk-*` variables) instead of inventing colours.
- Keep the class names; change copy and props only.
- Tell the user which kit and which widget you used, with the page URL.

## Browse

- <https://wowdgits.pages.dev/#/> — search the full widget gallery
- <https://wowdgits.pages.dev/#/systems> — design kits and brand looks
- <https://wowdgits.pages.dev/#/pages> — ready landing pages
- <https://wowdgits.pages.dev/llms.txt> — compact index for agents

## Output contract

Return the selected widget or composed page as one self-contained HTML document, name
the kit and widget IDs, and include the public preview URL. If the remote MCP endpoint
is unavailable, report that clearly; do not invent widget IDs or token values.
