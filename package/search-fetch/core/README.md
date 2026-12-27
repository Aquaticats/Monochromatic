# @monochromatic-dev/search-fetch-core

Host-neutral search and fetch core:
provider fallback,
global host blocklist,
gh URL routing,
shared tool specs,
and guarded valibot to TypeBox conversion.

## Pi dependency trust

PZI:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## Why

The same search and fetch behavior serves the pi extension
(`@monochromatic-dev/search-fetch-pi-plugin`) and the MCP server
(`@monochromatic-dev/search-fetch-mcp`).
Keeping behavior here makes host differences structural only:
tool contracts,
provider routing,
blocklist enforcement,
and output formatting have exactly one implementation.

## Provider routing

Search order is DeepSeek,
then Exa fast,
then Linkup standard.
DeepSeek runs through its dedicated Tools API
(`POST https://api.deepseek.com/v1/tools/search`) with the maximum result count
and page content always requested,
and it reads `DEEPSEEK_API_KEY` from the environment or the encrypted store like the other provider keys.
Filters are sent as DeepSeek query operators while they fit the 128 character query cap,
and every filter is enforced again on the returned results;
results are also deduplicated by host plus path.
A missing or failing DeepSeek key falls through to Exa and Linkup.

Fetch order is the `gh` CLI for mapped GitHub URLs,
then DeepSeek
(`POST https://api.deepseek.com/v1/tools/fetch`),
then Linkup renderJs,
then Exa contents.
DeepSeek fetch failures,
empty page content,
30 second timeouts,
and HTTP errors all fall through to the next provider.

## Contents

- `tool-spec.ts` declares the two tool contracts once in valibot,
  including names,
  descriptions,
  and behavior text.
- `tool-exec.ts` runs search and fetch for every host:
  provider fallback,
  blocklist enforcement,
  ignored-key warnings,
  output formatting.
- `valibot-to-typebox.ts` converts the valibot specs into the TypeBox form pi compiles,
  covering exactly the constructs the specs use and throwing on anything else.
- `config.ts`,
  `client.ts`,
  `exa-client.ts`,
  `deepseek-client.ts`,
  `deepseek-query.ts`,
  `deepseek-filter.ts`,
  and `search-fetch-client.ts` load config and route providers.
- `json-http-transport.ts` owns the one JSON POST transport those clients share,
  including abort classification,
  timeout,
  JSON parsing,
  and HTTP error formatting.
- `gh-client.ts`,
  `gh-*.ts` plan and run gh CLI fetches for mapped GitHub URLs.
- `domain-policy.ts` enforces the global host blocklist.
- `markdown-data-image-filter.ts` strips base64 data-URL images from markdown.
- `tool-output.ts` formats model-visible output with truncation and a full-response temp path.
- `file-mutation-queue.ts` serializes same-path file mutations.

## Pi configuration files

The [shared reader](../../agent-harness-shared/config-file/README.md) looks for
`extensions/pi-search-fetch.json` in Pi's active agent directory.
`--agent-dir` and `PI_CODING_AGENT_DIR` also select the folder checked for the legacy `pi-linkup.json`.
This selection leaves the account home used by the identity resolver unchanged.

## Schema contract

Valibot is the single source for tool parameters.
Parameter schemas are open objects (`v.object`,
never `v.strictObject`) because ignored keys are a behavior:
hosts warn about them instead of rejecting the call.

## Usage

```ts
import {
  executeWebSearchTool,
  loadLinkupConfig,
  webSearchToolSpec,
} from '@monochromatic-dev/search-fetch-core/ts';
```

## Configuration errors

Malformed global config JSON reports the config file name and full path.
The message and its cause omit the file contents and native parser error;
the cause retains only the parser error class name,
because a pre-migration Pi config can contain plaintext keys.

## Credential migration

`pants --no-pantsd export-codegen //:secrets.migrate` runs the one-time move of old provider keys into the encrypted store.
It reads the old Pi config and legacy file,
writes and verifies the store values,
then clears the old key assignments from every existing shell start file in that shell's own syntax:
`~/.bashrc`,
`~/.zshrc` (under `ZDOTDIR` when set),
fish's `config.fish` and every `conf.d/*.fish` under `XDG_CONFIG_HOME` or `~/.config`,
and PowerShell 7's `profile.ps1` and `Microsoft.PowerShell_profile.ps1` there.
Each of those files gets a line pinning `ENV_LOCAL_JSON_PATH` to the store path,
and every file the migration changes is named in its output.
Files it does not change are not rewritten or named.
Every existing source file is copied first into `~/temp/agent/env-local-json-migration-<timestamp>` with its original mode,
and a failure restores them.

The tests use a disposable home per run and start real bash,
zsh,
fish and pwsh to check that each shell loads the pinned path and no old key.

## Tests

- Moved suites cover clients,
  config,
  blocklist policy,
  gh routing plans,
  markdown filtering,
  and output formatting.
- `deepseek-client.unit.test.ts` covers request shape,
  operator composition,
  local filtering,
  deduplication,
  fetch normalization,
  missing-key and HTTP errors,
  and cancellation.
- `search-fetch-client.unit.test.ts` covers both fallback chains and cancellation.
- `json-http-transport.unit.test.ts` covers provider auth headers,
  abort classification,
  HTTP error message extraction,
  and invalid JSON errors through all three clients.
- `valibot-to-typebox.unit.test.ts` proves converter verdicts match valibot and that unsupported constructs fail loud.
- `file-mutation-queue.unit.test.ts` proves same-path serialization and cross-path concurrency.
- `tool-exec.unit.test.ts` covers shared execution branches.
