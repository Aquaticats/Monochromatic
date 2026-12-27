# pi-plugin-vercel-token-pass

> **Deprecated** since 2026-12-26.
> The plugin is approved and final.
> Nobody expects to come back to the Vercel Token Pass
> unless there are huge changes at Vercel.
> [What deprecated means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#deprecated).

Pi extension that registers the Vercel Token Pass route as its own provider
beside Pi's built-in Vercel AI Gateway provider.

Status:
approved and final,
by the owner on 2026-12-26.
This page records what the package does,
what was checked,
and what stayed open.

## What it does

- Registers provider `vercel-token-pass`,
  shown as "Vercel Token Pass",
 with provider base URL `https://ai-gateway.vercel.sh` and API
 `anthropic-messages`,
 the same base URL and API as Pi's built-in `vercel-ai-gateway` provider
 (`@earendil-works/pi-ai` 1.10.0 `dist/providers/vercel-ai-gateway.js`).
- Copies each featured Token Pass model row at load time from Pi's installed
 built-in `vercel-ai-gateway` catalog through its declared
 `./providers/vercel-ai-gateway.models` export,
 changing only `provider` to `vercel-token-pass`.
 Context window,
  output limit,
  prices,
  reasoning,
  input modalities,
  compat and image limits therefore always come from the installed Pi release,
 never from a typed copy here.
- Warns loudly at load for every featured id Pi's installed catalog lacks,
 naming the id and the catalog it is absent from,
 instead of silently dropping it.
 Pi 1.10.0's catalog currently lacks `deepseek/deepseek-v4.1-flash-1214`,
 so that id is warned about on every load and the other seven featured rows are
 served.
- Leaves Pi's built-in `vercel-ai-gateway` provider registered on its own
 `AI_GATEWAY_API_KEY` or stored `vercel-ai-gateway` credential,
 and keeps every featured row Pi's catalog carries listed there too,
 per the owner's answer "Under both" of 2026-12-19
 ([owner answers](../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md),
 "Vercel AI Gateway and Vercel Token Pass are two providers in Pi").
- Registers no event handlers,
  commands,
  tools or writes to Pi model stores.

## Featured model source

No machine-readable source publishes the featured list.
The gateway's public `GET /v1/models` carries no Token Pass marker,
`GET /v1/models/{creator}/{model}/endpoints` lists a serving provider such as
Wafer but no Token Pass scope,
and the Vercel CLI setup embeds its list in its own source
(`vercel-labs/fx` commit `cba4c4d`,
`token_pass.zig`) rather than reading an API.
The list therefore lives in one data file,
[`src/featured-models.data.ts`](src/featured-models.data.ts),
which cites both documentation pages and their last-updated date,
2026-12-17.

The documented featured ids are
`moonshotai/kimi-k3`,
`moonshotai/kimi-k3.1-pro`,
`zai/glm-5.3`,
`zai/glm-5.3-flash`,
`deepseek/deepseek-v4.1-flash`,
`deepseek/deepseek-v4.1-flash-1017`,
`deepseek/deepseek-v4.1-flash-1214`,
and `amazon/ergo-1.0`.
Fast variants are not featured and are not listed.

## Credential homes

The credential resolves in this order:

1. Pi's own credential for `vercel-token-pass`:
 the `vercel-token-pass` entry in Pi's `auth.json` (or `--api-key`).
2. `VERCEL_TOKEN_PASS_API_KEY` from the environment Pi hands the auth context.
3. Nothing:
 the provider still registers and lists every model it loaded,
 and logs guidance naming the homes under "Credential homes".

`AI_GATEWAY_API_KEY` is deliberately not a fallback,
so the general gateway key stays on the built-in `vercel-ai-gateway` provider.
No secret value is ever logged.

## Putting the key in

The provider's auth object carries a login method,
so Pi's own `/login` and `pi auth login` store the Token Pass key under the
provider id `vercel-token-pass` in `~/.pi/agent/auth.json`.

In an interactive Pi session:

1. Run `/login vercel-token-pass` (or `/login` and choose "Vercel Token Pass").
2. Paste the Vercel Token Pass-scoped API key at the secret prompt.
3. Pi saves `{"vercel-token-pass": {"type": "api_key", "key": "..."}}` itself.

From a terminal,
without entering Pi:

```sh
# run on the owner machine; paste the key at the prompt
pi auth login vercel-token-pass --api-key
```

The owner may instead export `VERCEL_TOKEN_PASS_API_KEY` in the shell Pi starts
from,
or hand-edit the `vercel-token-pass` entry in `auth.json` without printing
the value.

## Refusals

Checked by driving the provider's own stream over Pi's installed
anthropic-messages adapter with an injected fetch and documented stand-in
responses,
with no real key and no network request:

- A `429` with error type `rate_limit_exceeded` and a `Retry-After` header stays
 a `429` in Pi's terminal error message,
 which Pi's `isRetryableAssistantError` reads as retryable,
 and the adapter exposes the `429` status and `Retry-After` header through
 `onResponse`,
 which is what `package/pi-plugin/rate-limit-fallback` reads for its hold.
- A `403` with error type `no_providers_available` and the allowance-used
 message is read as a non-retryable quota end:
 Pi's retry classifier returns false for it,
 and `package/pi-plugin/rate-limit-fallback` reads `403` as the member's answer
 that ends the request there rather than a rate limit or transient status.
- A `403` `no_providers_available` for a non-featured model is likewise not
 retried by Pi.

## Interaction with model-retirement

`package/pi-plugin/model-retirement` never retires any id of provider
`vercel-token-pass`.
Its catalog is a fixed subscription set whose dated DeepSeek snapshots
(`1017` and `1214`) are separately selectable beside the rolling alias,
so the package's retirement rule skips this provider.
The seven rows present today and the dated snapshot once Pi's catalog carries it
therefore all stay offered.

## Installation

Pi loads this package from `~/.pi/agent/settings.json` through the `packages`
array,
the same seam every other plugin package of this repository uses.
`package/pi-plugin/refresh-before-load` sits separately in that file's
`extensions` array and refreshes built files from `session_start`,
and the `pi-plugins-refresh.path` and `pi-plugins-refresh.service` user units
rebuild every built plugin file when `main` moves.

The exact install step for the coordinating session,
after this branch lands in `main` and its worktree was removed:

```sh
# in the main checkout, build the file Pi loads
pants --no-pantsd export-codegen //package/pi-plugin/vercel-token-pass:build

# add this package directory to the global packages array, leaving other settings alone
pi install ~/Monochromatic/package/pi-plugin/vercel-token-pass
```

The package's `install:global` task applies the same `pi install` with a guard
that refuses any `~/.pi/agent/settings.json` change outside the `packages` array
and any change to unrelated packages:

```sh
pants --no-pantsd export-codegen //package/pi-plugin/vercel-token-pass:install.global
```

Use the global install only;
do not pass `--local` or `-l`.
After installation the owner adds the Token Pass key through the steps in
"Putting the key in".
This repository's `refresh-before-load` and `pi-plugins-refresh` unit keep the
built file current for later `main` moves,
but a session started before the rebuild keeps the code it already imported.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks:

- `build`
- `lint`
- `lint:types`
- `format:oxlint`
- `test:unit`
- `verify:extension`
- `install:global`

## Tests

`src/*.unit.test.ts` covers the load-time catalog projection and its warnings
against the installed Pi provider and catalog,
the credential chain and its trimming rules,
the login prompt that stores a key under this provider id,
registration against the shared fake Pi host
(`@monochromatic-dev/pi-shared-extension-verification`),
and the refusals Pi's retry and `rate-limit-fallback` read.
`src/verify-extension.ts` verifies the built extension registers only
`provider:vercel-token-pass`.
