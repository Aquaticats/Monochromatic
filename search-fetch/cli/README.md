# @monochromatic-dev/search-fetch-cli

`search-fetch`:
the terminal front door for the shared web search and fetch tools,
writing the shared tools' rendered text to stdout.

## What it does

The recordings use a labelled local stand-in for the search and fetch services,
answering with invented sample data;
no key appears in the repository or a recording,
and no request leaves the machine.
Before each recording's first prompt,
the scenario's sample `.bashrc` creates a fresh certificate and provider keys with `openssl`,
starts the stand-in on loopback,
and points Node's `fetch` at it through the loopback proxy.

Search the web and get one JSONL line per stand-in result:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/search-fetch/cli/asset/readme/search-web-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/search-web-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/search-web-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/search-web-in-zsh-still-light.svg">
<img src="asset/readme/search-web-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: search-fetch search returns stand-in sample results as JSONL.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/search-fetch/cli/asset/readme/search-web-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/search-web-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/search-web-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/search-web-in-bash-still-light.svg">
<img src="asset/readme/search-web-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: search-fetch search returns stand-in sample results as JSONL.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/search-fetch/cli/asset/readme/search-web-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/search-web-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/search-web-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/search-web-in-fish-still-light.svg">
<img src="asset/readme/search-web-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: search-fetch search returns stand-in sample results as JSONL.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/search-fetch/cli/asset/readme/search-web-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/search-web-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/search-web-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/search-web-in-pwsh-still-light.svg">
<img src="asset/readme/search-web-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: search-fetch search returns stand-in sample results as JSONL.">
</picture>
</a>

</details>

Fetch a known URL and get the stand-in page as markdown:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/search-fetch/cli/asset/readme/fetch-page-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/fetch-page-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/fetch-page-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/fetch-page-in-zsh-still-light.svg">
<img src="asset/readme/fetch-page-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: search-fetch fetch prints the stand-in sample deploy checklist as markdown.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/search-fetch/cli/asset/readme/fetch-page-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/fetch-page-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/fetch-page-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/fetch-page-in-bash-still-light.svg">
<img src="asset/readme/fetch-page-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: search-fetch fetch prints the stand-in sample deploy checklist as markdown.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/search-fetch/cli/asset/readme/fetch-page-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/fetch-page-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/fetch-page-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/fetch-page-in-fish-still-light.svg">
<img src="asset/readme/fetch-page-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: search-fetch fetch prints the stand-in sample deploy checklist as markdown.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/search-fetch/cli/asset/readme/fetch-page-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/fetch-page-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/fetch-page-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/fetch-page-in-pwsh-still-light.svg">
<img src="asset/readme/fetch-page-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: search-fetch fetch prints the stand-in sample deploy checklist as markdown.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Known issue:
a provider failure exits 1 through an uncaught error that prints a Node.js stack trace,
and the published bundle prints its minified source line first
([issue 7222](https://github.com/Aquaticats/Monochromatic/issues/7222)).

Known issue:
an ignored fetch parameter prints a warning item on stdout before the page content
([issue 7223](https://github.com/Aquaticats/Monochromatic/issues/7223)).

Known issue:
the deprecated-credential configuration error names `//package/search-fetch/core:secrets.migrate`,
which does not exist,
instead of `//:secrets.migrate`
([issue 7224](https://github.com/Aquaticats/Monochromatic/issues/7224)).

## Pi dependency trust

PZH:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## Why

The pi extension `@monochromatic-dev/search-fetch-pi-plugin` serves pi hosts and
`@monochromatic-dev/search-fetch-mcp` serves MCP hosts.
This package serves humans in a shell and agents invoking it through bash,
with the identical behavior of the [shared core](../core/README.md):
the same [provider routing](../core/README.md#provider-routing) (DeepSeek first,
then Exa and Linkup,
and `gh` for mapped GitHub URLs),
the global host blocklist,
base64 data-URL image stripping,
one whole-call deadline,
and the same response truncation.
All three surfaces delegate to `@monochromatic-dev/search-fetch-core`,
so behavior has exactly one implementation.

One surface per host:
a terminal session should run this command instead of loading an adapter.

## Invocation

Two forms run the same command:

```bash
# Root-linked bin, resolved through node_modules/.bin like mvm
search-fetch --help

# Built entry by absolute path (a launcher for the source beside it in this checkout)
node package/search-fetch/cli/dist/final/node/index.mjs --help
```

Build the artifact first with `pants --no-pantsd export-codegen //package/search-fetch/cli:build`.
The root-linked form works in this checkout because the root `package.json`
depends on `@monochromatic-dev/search-fetch-cli`,
which links the `search-fetch` bin into the root `node_modules/.bin`.

Two verbs run one shared tool each:

- `search-fetch search <query>` runs `web_search`.
- `search-fetch fetch <url>` runs `web_fetch`.

## Grammar

The argument grammar is literal and uniform for both verbs:

- Exactly one positional argument names the query or URL.
- Everything after the first bare `--` is data:
  those words join with single spaces into the one argument,
  so `search-fetch search -- cachyos kernel 2026` builds one query string.
- Tokens after `--` are always data,
  never options:
  `search-fetch search -- --help` searches for the literal text `--help`.
- Supplying both forms together,
  a positional and `--` words at once,
  is unsupported and outside the contract.
  The grammar there is undefined by design,
  the README presents no behavior for it,
  and today's build refuses it as a usage error.
  Pass the argument in exactly one form.

Flags are long-form only,
and the flag grammar is deliberately strict:

- `--include-domains a.com,b.com` takes a comma list in one flag.
  Entries are trimmed and empty entries dropped,
  and a list whose entries are all empty after trimming (`--include-domains ",,"`)
  is the same as the flag being absent.
- `--from-date` and `--to-date` take ISO date strings,
  passed through exactly as the shared tool schema accepts them,
  with no extra validation.
- Repeating any single-valued flag is a usage error,
  not last-wins.
- An unknown flag,
  a missing flag value,
  several positionals before `--`,
  zero arguments,
  and an unknown verb are usage errors.
- A bare `search-fetch` with no verb prints usage on stderr and exits 2.
- `--help` prints global usage from `search-fetch --help`
  and verb usage from `search-fetch search --help`.
  `--version` prints this package's version.
  Both print to stdout and exit 0,
  and `--help` wins when both appear.

Known flags feed the tolerant shared tool schema:
`search-fetch fetch <url> --from-date ...` still fetches,
and the shared tool layer warns about and strips the key its fetch schema does not accept,
exactly as it does for a host surface.

## Output

A data run writes only the shared tools' rendered text to stdout:
JSONL result lines for provider responses shaped like `{"results":[...]}`,
JSON or raw page markdown otherwise,
always ending with the truncation notice naming the full-response temp path when truncated.
There is no pretty mode and no `--json` flag.

No `search-fetch://response/<id>` URIs and no `resource_link` blocks appear in CLI output;
those are MCP transport features.
The truncation notice and its temp path serve the same purpose here,
and the temp file stays readable after the run.

Logger diagnostics and warnings go to stderr through tagged `@monochromatic-dev/logger-core` loggers.
An ignored fetch parameter also prints its warning item on stdout before the result text
([issue 7223](https://github.com/Aquaticats/Monochromatic/issues/7223)).
A failing run leaves stdout empty.

## Exit codes

Exit codes and stream ownership are recorded once in
[doc/decision/cli-output-and-exit-codes.md](../../../doc/decision/cli-output-and-exit-codes.md):

- `0`:
  success,
  and explicit `--help` or `--version` output.
- `1`:
  the operation failed:
  provider failure or deadline expiry.
- `2`:
  the caller or configuration is wrong:
  usage error,
  configuration error,
  or blocklist refusal.

`process.exitCode` is set explicitly only for the non-standard code `2`;
`0` and `1` come from normal return and thrown errors.

Argument parsing follows [doc/decision/cli-arg-validation.md](../../../doc/decision/cli-arg-validation.md):
`node:util` `parseArgs` in strict mode plus the shared Valibot tool specs.

## Configuration

Loads the same global config file as the pi extension
(`~/.pi/agent/extensions/pi-search-fetch.json`),
which now holds only the blocklist.
Provider keys come from `EXA_API_KEY`,
`LINKUP_API_KEY`,
and `DEEPSEEK_API_KEY` in the process environment,
or from the repo's sops/age-encrypted `.env.local.json` through `@monochromatic-dev/env-local-json-core`.
The `pi-` prefixes in the config filename and in the `pi-search-fetch-response-`
temp-dir prefix are historical and intentionally kept.

The reader finds the store by `ENV_LOCAL_JSON_PATH` or a caller-supplied path first,
then by the nearest repository root and a bounded walk from the working directory
([Discovery](../../env-local-json/core/README.md#discovery)).
Decryption needs `sops` on `PATH` and an age identity from the shared reader chain
([Identity resolution](../../env-local-json/core/README.md#identity-resolution)).
The reader returns only keys the environment did not supply,
and it never mutates `process.env`.

When the store is unavailable,
the blocklist and GitHub-routed `web_fetch` through `gh` still work,
and a call that needs a missing provider key says so and exits 1
([Credentials](../pi-plugin/README.md#credentials)).

The old `exaApiKey` and `linkupApiKey` config fields are rejected.
A config still carrying them raises `SearchFetchMigrationRequiredError`,
reported as a configuration error on exit 2;
the error currently names `//package/search-fetch/core:secrets.migrate`,
a Pants target that does not exist,
while the command is `pants --no-pantsd export-codegen //:secrets.migrate`
([issue 7224](https://github.com/Aquaticats/Monochromatic/issues/7224)).

## Tests

`src/run.unit.test.ts` drives the built artifact through `runSearchFetchCli`:
both verbs,
every grammar form,
the furniture cases,
stream separation,
exit-status mapping,
and truncation with its readable temp path.
`src/params.unit.test.ts` covers the shared-schema validation gate.
`src/bin.unit.test.ts` runs the built bin as a real process for the user-boundary cases:
bare invocation,
`--help`,
`--version`,
usage errors,
a blocklist refusal through a disposable config,
and a provider failure in degraded mode.
