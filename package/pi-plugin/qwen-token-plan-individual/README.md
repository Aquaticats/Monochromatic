# pi-plugin-qwen-token-plan-individual

Pi extension that registers the Qwen Token Plan Individual route as a first-class pi provider,
replacing the builtin catalog while it is loaded.

It serves the checked-in listing snapshot immediately,
then refreshes the catalog from the bounded live listing fetch at session start,
projecting each model through the shared listing core so pi sees the same ids,
effort wire values,
and limits the DSH plugin reports.
Once this extension registers,
the builtin provider's static 13-row catalog stops serving,
and `unregisterProvider` restores it on removal.

Design,
measurements,
and every rejected alternative:
[`doc/planning/qwen-token-plan-individual-provider.md`](../../../doc/planning/qwen-token-plan-individual-provider.md).
The mapping facts live in
[`package/agent-harness-shared/qwen-token-plan-individual-listing`](../../agent-harness-shared/qwen-token-plan-individual-listing/README.md).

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

- Registers provider `qwen-token-plan-individual` (API `openai-completions`) at
 extension load and lists the projected snapshot right away,
 so the model picker shows the full live set before any network.
- On `session_start` with reason `startup` or `reload`,
 asks pi's model registry to refresh the route with network access;
 every other reason,
 and `allowNetwork: false`,
 leaves the catalog untouched.
- On `session_shutdown`,
 aborts the in-flight refresh and keeps the served catalog.
- Projects each mapped listing entry into pi's `Model`:
 the facts table's context and output limits (pi schema defaults where no family covers an id),
 input modalities,
 the zero cost rates the builtin rows carry,
 reasoning as the three recorded states,
 and the efforts dict as pi's `thinkingLevelMap`.
- Pins the OpenAI-compatible dispatch the builtin rows pin:
 `thinkingFormat: "qwen"`,
 `supportsStore: false`,
 `supportsStrictMode: true`,
 and `supportsReasoningEffort` true exactly when the model offers efforts.
 No `supportsDeveloperRole` pin is among them:
 the installed 1.8.0 rows carry none,
 and Pi resolves the role from its own detection
 (section "The pi-ai 1.8.0 catalog move").
- Skips the media ids the listing carries (image,
 video,
 TTS,
 ASR,
 realtime),
 which refuse chat completions.

## Credential homes

The credential resolves in this order:

1. Pi's own credential (passed key,
 `--api-key`,
 or the `qwen-token-plan-individual` entry in pi's `auth.json`,
 which keeps resolving because the override keeps the provider id).
2. `QWEN_TOKEN_PLAN_INDIVIDUAL_API_KEY` from the environment pi hands the auth context.
3. `QWEN_TOKEN_PLAN_API_KEY` from the same environment,
 the builtin provider's own name kept as a fallback.
4. Nothing:
 the provider registers anyway,
 lists every model,
 serves the snapshot,
 and logs guidance naming the homes above.

There is no encrypted store in this chain (owner decision,
`doc/planning/qwen-token-plan-individual-provider.md`,
"Install and credential seams"),
unlike `package/pi-plugin/neuralwatt`.
No secret value is ever logged.

## The pi-ai 1.8.0 catalog move

Recorded 2026-12-04T13:24:37-05:00,
the review this package's tripwire exists to force.
Every claim here is read from the installed package.
`@earendil-works/pi-ai` 1.8.0 ships no changelog,
so the record is its manifest,
`dist/providers/data/.manifest.json`:
schema 6,
generated 2026-12-03T12:16:54.054Z,
with `qwen-token-plan-individual.json` beside it,
read together with `dist/providers/qwen-token-plan-individual.js`,
`dist/models.js`,
`dist/api/openai-completions.js`,
and `dist/types.d.ts`.

### New rows

Three rows are new:
all image-input,
and all priced at zero on all four rates.
They are `deepseek-v4.1-flash`,
`deepseek-v4.1-flash-1017`,
and `qwen4-max`.

### Rows that changed

All ten rows the pinned table already held changed in two ways.
Each moved its `baseUrl` between two hosts:
`token-plan.ap-southeast-1.maas.aliyuncs.com` was the old one,
and `token-plan.maas.qwencloudapi.com` is the installed one.
Each also dropped `compat.supportsDeveloperRole`.
Two of them moved `thinkingLevelMap.low` from `null` to `"low"`:
`deepseek-v4-flash-0731`,
and `deepseek-v4-pro-0813`.

### What each difference did at run time

- `baseUrl`:
  `dist/api/openai-completions.js:500` builds the request client with `model.baseUrl`,
  so every round on this member streamed to an address Pi itself no longer names;
  the listing fetch read the same constant through `refreshModels`'s `context.baseUrl`,
  and `dist/models.js:177` is where Pi hands that value to the refresh.
- `compat.supportsDeveloperRole`:
  nothing on the wire.
  `getCompat` resolves the role from `detectCompat`,
  which is `dist/api/openai-completions.js:1284` and `:1232`,
  and which answers false for any host that is not OpenAI's.
  `:840` reads that resolved value.
  The withdrawn pin changed the row's shape,
  not the dispatch.
- `thinkingLevelMap.low`:
  `getSupportedThinkingLevels` offers a level unless its entry is `null`,
  and `dist/models.js:717` is that function.
  So `low` was unavailable on those two ids,
  and `clampThinkingLevel` (`dist/models.js:729`) moved a request for it up to `high`.
  A session asking for `low` sent `reasoning_effort: "high"` where Pi sends `"low"`,
  which is more thinking than asked for,
  and a level the builtin offers that this route did not.

### One request at the installed address before the rows moved

At 2026-12-04T14:19:16-05:00,
while this route's rows still named the old host,
one request went through Pi's own builtin provider with no extension loaded:
`pi --print --no-extensions --no-session --no-tools --model qwen-token-plan-individual/deepseek-v4.1-flash-1017`.
Every builtin row names `token-plan.maas.qwencloudapi.com`,
so that request went there with the account's stored key.
The answer was HTTP 429 with type `insufficient_quota`:
the plan's quota for its period was spent.
So the installed host accepts the key,
and its answer is one the writer pool passes to its next member,
where a 401 or a 404 ends the request at the member that gave it
(`package/pi-plugin/rate-limit-fallback/src/member-failure-decision.ts`,
the last `return` of the function that decides what one attempt does next).
The request shows nothing about a served answer,
because none was served.
The service's own page for client tools gives the same host for the individual plan:
[More tools, Token Plan (Individual)][qwencloud-more-tools].

[qwencloud-more-tools]: https://docs.qwencloud.com/developer-guides/clients-and-developer-tools/other-tools#:~:text=token%2Dplan.maas.qwencloudapi.com

### What stayed different until 2026-12-15

`qwen4-max` was left out of the facts table,
on the owner's answer of 2026-11-30 that it "is not picked up unless the owner says so"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The Qwen facts table of thirteen rows").
The owner said so on 2026-12-15
(`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`,
"The review pool runs qwen4-max"),
so the table takes every row of Pi's catalog,
and the golden suite names no builtin id as left unserved.
A row pi-ai adds still fails there until a person decides on it.

## The pi-ai 1.10.0 catalog move

Recorded 2026-12-15.
The daily dependency update of 2026-12-13 installed `@earendil-works/pi-ai` 1.10.0,
and this package's tripwire failed on its Qwen catalog.
The owner's answer that day was "Accept 1.10".
No row was added or dropped.

- `thinkingLevelMap.off`:
  the five DeepSeek rows and the two `qwen3.8` rows no longer map it to `null`,
  so Pi offers `off` for them.
  Choosing it sends `enable_thinking: false` and no effort,
  because a row with `thinkingFormat: "qwen"` sets that field from whether a level was chosen
  (`dist/api/openai-completions.js:578`).
  The two GLM rows still refuse `off`.
- `compat.thinkingTokenBudgetField`:
  `qwen3.6-flash`,
  `qwen3.7-max` and `qwen3.7-plus`,
  the rows that offer no efforts,
  now name `thinking_budget`,
  the request field Pi caps reasoning tokens with.
  The `auto` router rejects this field.
  Models without their own facts or an older sibling omit the field even when a thinking level is set.

A model this package serves with a sibling's facts follows its sibling:
`deepseek-v4.1-flash-1214`,
which Pi's catalog does not name yet,
offers `off` as `deepseek-v4.1-flash-1017` does.

## Parity and settings invariants

- Provider id `qwen-token-plan-individual`,
 model ids,
 and effort wire values stay byte-identical to the DSH plugin's and to the builtin rows',
 so `qwen-token-plan-individual/<model>` slugs keep working and a user sees one catalog spelling in both harnesses.
- For every id the builtin catalog also serves,
 the projected row equals the builtin row value for value
 (id,
 name,
 contextWindow,
 maxTokens,
 input,
 reasoning,
 thinkingLevelMap,
 compat,
 cost,
 type,
 api,
 baseUrl,
 provider,
 inputLimits).
 Two tests hold that.
 `src/builtin-catalog.characterization.unit.test.ts` pins the installed catalog's
 rows in `src/builtin-catalog.fixture.json`,
 which the `fixture:builtin-catalog` task rewrites;
 and the golden suite in `src/projection.unit.test.ts` compares each projected
 row with the installed row of the same id.
 A builtin id the facts table leaves unserved is named there,
 in one list beside the owner answer that keeps it out,
 so a row pi-ai adds fails the suite until a person reviews it.
- Every limit the route serves is Pi's own.
 It is read at build time (`OLR`) from the generated file
 the shared listing core's build step writes out of the installed Pi
 ([what the core takes from Pi][core-pi-limits]).
 `src/installed-pi-facts.ts` takes the route's catalog,
 through pi-ai's declared `./providers/*` export,
 and asks Pi's own `ModelRuntime` what window and cap it gives a model,
 one that declares neither limit,
 with an in-memory credential store,
 no network refresh and a disposable models file.
 Nothing else imports that module,
 so no line of it reaches this plugin's bundle.
 A missing install,
 a moved export or a missing generated file fails a build with one line,
 and that line names what to run.
- The plugin never writes `models-store.json`,
 `models.json`,
 or `enabledModels`,
 and never auto-enables a model:
 its registry publications carry an `update` and no `persist`.
- A failed,
 empty,
 or media-only refresh keeps the last served catalog;
 it never demotes the snapshot.
- The `install:global` task is the only settings seam:
 it runs `pi install` and fails on any `~/.pi/agent/settings.json` change outside the `packages` array,
 so nothing else the owner configured is touched.

[core-pi-limits]: ../../agent-harness-shared/qwen-token-plan-individual-listing/README.md#pi-dependency-trust

## Installation

Add this package to global pi settings at `~/.pi/agent/settings.json`:

```json
{
  "packages": [
    "~/Monochromatic/package/pi-plugin/qwen-token-plan-individual"
  ]
}
```

Then supply the credential through one of the homes in [credential homes](#credential-homes):
pi's `auth.json`,
`--api-key`,
`QWEN_TOKEN_PLAN_INDIVIDUAL_API_KEY`,
or `QWEN_TOKEN_PLAN_API_KEY`.
The `install:global` task applies the same settings edit with a guard that
refuses to touch unrelated settings or packages.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks:

- `build`,
 `lint`,
 `lint:types`,
 `format:oxlint`
- `test:unit`
 (builds first,
 runs every `src/*.unit.test.ts` against the built entry)
- `verify:extension`
 (imports `dist/final/node/index.mjs`,
 registers against a fake Pi API,
 and checks the expected registrations)
- `verify:host`
 (gated by `QWEN_TOKEN_PLAN_INDIVIDUAL_VERIFY_HOST=1`,
 boots pi RPC and `pi --list-models` in throwaway homes and asserts the served set,
 the never-persist guard,
 and the projection facts)
- `fixture:builtin-catalog`
 (regenerates `src/builtin-catalog.fixture.json` from the installed pi-ai catalog)
- `install:global`
 (pi CLI install plus a settings guard)

## Tests

`src/*.unit.test.ts` covers the projection
(golden equality with the builtin rows,
the three reasoning states,
the compat pins,
and the ids the builtin lacks),
the credential chain and its trimming rules,
the provider refresh lifecycle and its listing credential,
the serialized dispatch payload
(including a positive control that pins the developer role on a projected row
and sees it travel),
registration and session lifecycle,
the never-persist byte-identity guard over `models-store.json`,
`models.json`,
and `enabledModels`,
and the characterization fixture over the installed builtin rows.
