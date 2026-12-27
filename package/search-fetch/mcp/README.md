# @monochromatic-dev/search-fetch-mcp

MCP server exposing the shared web_search and web_fetch tools over stdio,
with truncated responses delivered as resources.

## Pi dependency trust

PZK:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## Why

The pi extension `@monochromatic-dev/search-fetch-pi-plugin` serves pi hosts.
This server serves every other MCP host with the identical behavior of the [shared core](../core/README.md):
the same [provider routing](../core/README.md#provider-routing)
(DeepSeek first,
then Exa and Linkup,
and `gh` for mapped GitHub URLs),
the global host blocklist,
base64 data-URL image stripping,
and the same tool names and descriptions.
Both surfaces delegate to `@monochromatic-dev/search-fetch-core`,
so behavior has exactly one implementation.

One surface per host:
a host that loads this server should not also load the pi extension.

## Tools

- `web_search` searches with DeepSeek first (up to 50 results with page content)
  and falls back to Exa and then Linkup.
- `web_fetch` fetches one page:
  a mapped GitHub URL through the local `gh` CLI,
  any other through DeepSeek,
  then Linkup,
  then Exa.

[Provider routing](../core/README.md#provider-routing) has the details.

Both keep the shared open parameter schema,
so unsupported keys produce a warning instead of a rejection.

## Truncated responses as resources

Truncated tool output still carries the model-visible head plus a full-response temp path,
identical to the pi surface.
Additionally this server records the full response and adds:

- a text line naming the `search-fetch://response/<id>` resource URI,
  and
- a `resource_link` content block pointing at the same URI.

Hosts read the full text with `resources/read`,
or list what is available with `resources/list`.
The resource index holds at most the 32 most recent responses (`RESPONSE_STORE_CAPACITY` in `src/index.ts`);
recording another response evicts the oldest,
so a host that reads an evicted URI gets a read error.
Hosts without resource support can still use the temp path when their tools can read files.
Hosts that render only text content show one placeholder line for the `resource_link` block;
OpenCodeReview is such a host.

## Registration

### Generic stdio

`search-fetch-mcp` speaks newline-delimited JSON-RPC 2.0 over stdin and stdout,
so any MCP client that launches stdio servers can register it.

Register the built entry (a launcher for the source beside it in this checkout).
Nothing in this workspace depends on this package,
so the bare `search-fetch-mcp` name resolves only where some `node_modules/.bin` on `PATH` links it,
and in a plain checkout it resolves nowhere:

```jsonc
{
  "mcpServers": {
    "search-fetch": {
      "command": "node",
      "args": ["/absolute/path/to/Monochromatic/package/search-fetch/mcp/dist/final/node/index.mjs"]
    }
  }
}
```

Build it first with `pants --no-pantsd export-codegen //package/search-fetch/mcp:build`.
Environments that link the package into a `node_modules/.bin` on `PATH`,
or install it globally,
may keep the bare `"command": "search-fetch-mcp"` form.

The package declares `typebox` though no source of it names the module:
the shared build keeps it out of every built file (`NODE_ALWAYS_EXTERNAL` in `package/config/rolldown/src/index.node.ts`),
so the built server imports it when it starts,
and without the declaration an installed server does not start.

### open-codereview.ai

OpenCodeReview registers MCP servers under `mcp_servers.<name>` in `~/.opencodereview/config.json`,
settable as dotted keys through `ocr config set <key> <value>`.
The registration that works in a checkout,
verified on this machine:

```bash
ocr config set mcp_servers.search-fetch.command node
ocr config set mcp_servers.search-fetch.args \
  '["/absolute/path/to/Monochromatic/package/search-fetch/mcp/dist/final/node/index.mjs"]'
```

Optional allowlist restricting the exposed tools:

```bash
ocr config set mcp_servers.search-fetch.tools '["web_search", "web_fetch"]'
```

## Configuration

Loads the same global config file as the pi extension
(`~/.pi/agent/extensions/pi-search-fetch.json`),
which now holds only the blocklist.
Provider keys come from `EXA_API_KEY`,
`LINKUP_API_KEY`,
and `DEEPSEEK_API_KEY` in the process environment,
or from the repo's sops/age-encrypted `.env.local.json` through `@monochromatic-dev/env-local-json-core`.

The reader finds the store by `ENV_LOCAL_JSON_PATH` or a caller-supplied path first,
then by the nearest repository root and a bounded walk from the working directory
([Discovery](../../env-local-json/core/README.md#discovery)).
Decryption needs `sops` on `PATH` and an age identity from the shared reader chain
([Identity resolution](../../env-local-json/core/README.md#identity-resolution)).
The reader returns only keys the environment did not supply,
and it never mutates `process.env`.

When the store is unavailable,
the server still starts with the blocklist and GitHub-routed `web_fetch` through `gh`,
and only calls that need a missing provider key fail
([Credentials](../pi-plugin/README.md#credentials)).

The old `exaApiKey` and `linkupApiKey` fields are rejected.
A config still carrying them raises `SearchFetchMigrationRequiredError` naming `pants --no-pantsd export-codegen //:secrets.migrate`.

## Tests

`src/index.unit.test.ts` drives the built artifact through its own dispatch surface:
discovery capabilities,
tool listing,
ignored-key warnings,
blocklist failures as tool errors,
and the truncated-response resource round trip
(oversized stub response to `resources/read`).
