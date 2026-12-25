# pi-plugin-neuralwatt

Pi extension that registers the NeuralWatt route as a first-class pi provider.

It reads the NeuralWatt live listing inside its asynchronous factory,
which Pi awaits before it resolves `--model`,
so a model the provider added since the last build resolves at this start.
Only when that read fails,
times out or maps to no serviceable model does the recording the listing package's build wrote serve the start,
and one line on standard error says which of the three happened.
The catalog is refreshed again from the same bounded fetch at session start,
projecting each model through the shared listing core,
so pi sees the same ids,
effort wire values,
and limits the DSH plugin reports.

Design,
measurements,
and every rejected alternative:
[`doc/planning/neuralwatt-pi-plugin.md`](../../../doc/planning/neuralwatt-pi-plugin.md).
The mapping facts live in
[`package/agent-harness-shared/neuralwatt-listing`](../../agent-harness-shared/neuralwatt-listing/README.md).

## Pi dependency trust

This package keeps its Pi dependencies as few as possible
(rule `PJM` in the README of [`neuralwatt-listing`](../../agent-harness-shared/neuralwatt-listing/README.md)).

This package takes the rule as two Pi peers and no others:
`@earendil-works/pi-ai` and `@earendil-works/pi-coding-agent`,
both at `"*"`.
Every other dependency is a workspace package,
and the provider is hand-built from pi's `Provider` shape instead of pi's `createProvider`,
which would persist model metadata this plugin refuses to write.

## What it does

- Reads the provider's live listing in the extension factory,
  bounded at `NEURALWATT_LISTING_TIMEOUT_MS` which is 10,000 ms,
  and registers provider `neuralwatt` (API `openai-completions`) with that catalog.
  Pi 1.7.0 awaits an extension's asynchronous factory before startup model selection,
  and before `pi --list-models`,
  as measured 2026-11-30 in a disposable home against a stand-in provider on a local port,
  so `--model neuralwatt/<id>` resolves against the list read now.
- Serves the catalog generated at build only when that read fails,
  times out or maps to no serviceable model,
  and prints one line on standard error naming which:
  `Neuralwatt: the live listing read failed (...), so the catalog generated at build serves this start.` Measured with no network (a network namespace whose positive control was `curl` exit 7),
  a start lists the recording's models and prints that line.
- On `session_start` with reason `startup` or `reload`,
 asks pi's model registry to refresh the route with network access;
 every other reason,
 and `allowNetwork: false`,
 leaves the catalog untouched.
- On `session_shutdown`,
 aborts the in-flight refresh and keeps the served catalog.
- Adds the one model a Pi pool runs that the listing never names,
  the `flex-10` tier of a flex lane,
  with that lane's limits and 0.90 of the standard price
  (`src/flex-10-entry-neuralwatt-serves-and-does-not-list.ts`;
  which model it is comes from `package/pi-shared/model-pool`).
  Pi's `model-retirement` plugin then stops offering that model's plain flex lane in the picker,
  because it reads the tier as a newer version of it.
- Projects each listing entry into pi's `Model`:
  declared context and output limits,
  Pi's own defaults when the listing is silent,
  read from the installed Pi at build,
 input modalities,
 pricing as the four pi cost rates (zero where the listing is silent),
 and reasoning efforts as pi's `thinkingLevelMap`.
- Pins the OpenAI-compatible dispatch:
 the system prompt travels as `system`,
 `reasoning_effort` takes the mapped wire value,
 and a declared `off` spelling is sent when no thinking level is selected.

## Credential homes

The credential resolves in this order:

1. Pi's own credential (passed key,
 `--api-key`,
 or pi's `auth.json`).
2. The sops/age-encrypted `.env.local.json` store through `env-local-json-core`,
 at `ENV_LOCAL_JSON_PATH` when set,
 otherwise the repository store derived from this package's own location.
3. `NEURALWATT_API_KEY` from the environment pi hands the auth context.
4. Nothing:
 the provider registers anyway,
 lists every model,
 and logs guidance naming the homes above.

The store read hides `NEURALWATT_API_KEY` from the reader's environment slice,
so a stored value wins over a stale environment value.
No secret value is ever logged.

## Credential memory

pi resolves the credential once per request and again for each availability check,
so a per-request store read would decrypt the store several times a turn.
[`src/credential-memory.ts`](src/credential-memory.ts) remembers the read instead:

- A request inside `CREDENTIAL_REVALIDATION_INTERVAL_MS` resolves from memory
 and decrypts nothing.
- Once that window passes,
 the remembered key is still served while the store is re-read behind the request,
 so no request waits on sops.
- A store read that fails keeps the last good key and logs that it did.
- Concurrent resolutions share one read.
- A first read in a fresh process retries inside `STORE_READ_DEADLINE_MS`,
 so one stalled sops window delays a request instead of ending a session.
- A store that is absent,
 or that names no key,
 still reports absence and the guidance,
 and a key stored later in the session is picked up.

A rotated key reaches the process within the revalidation window.
pi-ai reports a response only after a successful status,
so a provider cannot observe a rejected key through `onResponse`
(`@earendil-works/pi-ai` 1.5.0 `dist/api/openai-completions.js` calls it after
`client.chat.completions.create(...).withResponse()` returns).

## Parity invariants

- Provider id `neuralwatt`,
 model ids,
 and effort wire values stay byte-identical to the DSH plugin's,
 so a user sees one catalog spelling in both harnesses.
- The plugin never writes `models-store.json`,
 `models.json`,
 or `enabledModels`,
 and never auto-enables a model:
 its registry publications carry an `update` and no `persist`.
- A failed or empty refresh keeps the last served catalog;
it never demotes the recording the build wrote.

## Installation

Add this package to global pi settings at `~/.pi/agent/settings.json`:

```json
{
  "packages": [
    "~/Monochromatic/package/pi-plugin/neuralwatt"
  ]
}
```

Then supply the credential through one of the homes in [credential homes](#credential-homes):
the repository `.env.local.json` store,
pi's `auth.json`,
`--api-key`,
or `NEURALWATT_API_KEY`.
The `install:global` task applies the same settings edit with a guard that refuses
to touch unrelated settings or packages.

## Pi's default model limits

Pi gives a model that declares neither a window nor an output cap a default pair,
and this package used to type both numbers.
They are now read from the installed Pi at build,
through `generate:pi-default-limits` and Pi's public `ModelRuntime`,
into `src/generated/pi-default-limits.ts`,
which Git ignores,
and a build whose installed Pi cannot answer fails with one line naming the task instead of falling back to a typed number.
The owner's answer of 2026-11-30,
"Generate at build",
decided this,
as recorded in [`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`](../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md).

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks:

- `build`,
 `lint`,
 `lint:types`,
 `format:oxlint`
- `test:unit`
 (builds first,
 runs every `src/*.unit.test.ts` against the built entry)
- `generate:pi-default-limits`,
 which writes the Pi default pair from the installed Pi,
 and which the build runs.
- `check:pi-default-limits` (one line naming that task when a checkout has no generated pair)
- `verify:extension`
 (imports `dist/final/node/index.mjs`,
 registers against a fake Pi API,
 and checks the expected registrations;
 run it after `build`,
 which it cannot run itself:
 every build writes the listing recording with the time of the read,
 and Pants would then hold two of them)
- `install:global`
 (pi CLI install plus a settings guard)

## Tests

`src/*.unit.test.ts` covers the projection,
the credential chain and store discovery,
the provider refresh lifecycle,
the serialized dispatch payload
(including a positive control where the role pin is lifted),
registration and session lifecycle,
and a never-persist byte-identity guard over `models-store.json`,
`models.json`,
and `enabledModels`.
