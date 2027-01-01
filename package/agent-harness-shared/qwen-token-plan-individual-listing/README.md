# @monochromatic-dev/agent-harness-shared-qwen-token-plan-individual-listing

Harness-neutral Qwen Token Plan individual listing core shared by the DSH and pi qwen-token-plan-individual plugins:
the curated facts table,
listing-to-models mapping with sibling-facts fallback,
thinking-level expansion,
the checked-in listing snapshot,
and the bounded listing fetch.
It lives under `package/agent-harness-shared/` because two agent harnesses consume it
(the DSH plugin `package/dsh-plugin/qwen-token-plan-individual`
and the pi plugin `package/pi-plugin/qwen-token-plan-individual`),
and it carries no Pi types and no DSH types:
each harness projects the same facts onto its own model profile shape.
The design record is
[`doc/planning/qwen-token-plan-individual-provider.md`](../../doc/planning/qwen-token-plan-individual-provider.md),
whose "Shared core export surface" pins the names below.

## Pi dependency trust

This package keeps its Pi dependencies as few as possible
(rule `PJM` in the README of [`neuralwatt-listing`](../neuralwatt-listing/README.md)).

This package takes the rule at its strongest reading:
it has zero runtime dependencies,
zero Pi peers,
and zero DSH peers.

It does read Pi when it builds,
which is the one thing that trust note costs.
Rule `OLR` of `AGENTS.md` forbids typing a limit someone else owns:
the catalog rows of the facts table,
the image-input limits every image row carries,
and the window and output cap Pi gives a model that declares neither.
All three come from the installed Pi,
written by `src/generate-pi-owned-facts.ts` into the Git-ignored file
`src/generated/pi-owned-model-facts.generated.ts`.
No Pi type reaches this package's declarations,
because the read runs through the module the plugin serving the route carries
(`package/pi-plugin/qwen-token-plan-individual/src/installed-pi-facts.ts`),
imported by absolute path.
An ES module resolves an exports map against the importing file's own URL,
which is why that module sits where the workspace installs Pi.

## Exports

The package root exports the built core;
workspace consumers use `/ts` for their source
(`doc/decision/workspace-ts-source-imports.md`).

- `qwenTokenPlanIndividualFacts`:
 the facts table,
 one row per id the table knows
 (display name,
 kind,
 context window,
 max output,
 input modalities,
 reasoning state,
 efforts dict,
 image-input limits,
 wire-compat pins).
 The catalog rows take every limit and capability from the generated
 file this package's build step writes out of the installed Pi.
 The ids,
 their order,
 the effort maps and the wire-compat pins stay typed,
 in `src/model-facts.catalog-rows.ts`,
 and so does the one row no catalog carries,
 `qwen4-max-preview`,
 with its audit citation in `src/model-facts.data.ts`.
- `qwenTokenPlanIndividualFactsFrom`:
 the same assembly from facts a caller hands in.
 It is the seam a test uses,
 to put a stand-in catalog through the path a build takes,
 which is how every stand-in control in its tests runs.
- `readQwenCatalogFacts`,
 `writePiOwnedFactsFile`,
 `renderPiOwnedFactsFile` and `readInstalledPiFacts`:
 the build step itself.
 It takes one row per id the table names,
 reports and leaves out an id Pi adds,
 fails with a line naming an id Pi drops,
 and puts the generated file in place with one rename,
 so a bundle running beside it reads the old file or the new one,
 never half of either.
- `mapQwenTokenPlanIndividualModels`:
 listing entries to `QwenTokenPlanResolvedModelFacts`,
 applying the media skip rule,
 the sibling fallback walk,
 and pi's schema defaults,
 in listing order.
- `expandQwenTokenPlanThinkingLevelMap`:
 one efforts dict to the fully decided `QwenTokenPlanThinkingLevelMap`,
 declared levels carrying their wire spelling,
 declared `null` staying absent ("send nothing"),
 undeclared levels pinning `null`,
 matching the builtin catalog's `thinkingLevelMap` value for value.
- `fetchQwenTokenPlanIndividualListing`:
 the bounded `GET {baseUrl}/models` with the bearer key,
 caller-abort aware,
 with `QwenTokenPlanListingError` as its one failure shape.
- `qwenTokenPlanIndividualListingSnapshot`:
 the checked-in membership snapshot
 (`{ fetchedAt, entries }`),
 the offline fallback the mount fetch keeps serving.
- `qwenTokenPlanModelFamilyKey`,
 `qwenTokenPlanModelAgeKey`,
 `compareQwenTokenPlanModelAgeKeys`:
 the family normalization and age ordering the sibling walk uses.
- Constants:
 `QWEN_TOKEN_PLAN_INDIVIDUAL_ROUTE`,
 `QWEN_TOKEN_PLAN_INDIVIDUAL_API`,
 `QWEN_TOKEN_PLAN_INDIVIDUAL_CREDENTIAL_NAME`,
 `QWEN_TOKEN_PLAN_INDIVIDUAL_LISTING_TIMEOUT_MS`,
 `QWEN_TOKEN_PLAN_THINKING_LEVELS`,
 `QWEN_TOKEN_PLAN_MEDIA_NAME_MARKERS`,
 `QWEN_TOKEN_PLAN_COMPAT_PINS_WITH_EFFORTS`,
 `QWEN_TOKEN_PLAN_COMPAT_PINS_WITHOUT_EFFORTS`,
 `QWEN_TOKEN_PLAN_DEFAULT_CONTEXT_WINDOW`,
 `QWEN_TOKEN_PLAN_DEFAULT_MAX_TOKENS`.
- Types:
 `QwenTokenPlanModelKind`,
 `QwenTokenPlanEffortsDict`,
 `QwenTokenPlanThinkingLevel`,
 `QwenTokenPlanThinkingLevelMap`,
 `QwenTokenPlanCompatPins`,
 `QwenTokenPlanModelInput`,
 `QwenTokenPlanModelFacts`,
 `QwenTokenPlanResolvedModelFacts`,
 `QwenTokenPlanListingEntry`,
 `QwenTokenPlanListingFetcher`,
 `QwenTokenPlanListingResponse`,
 `QwenTokenPlanModelAgeKey`,
 `QwenTokenPlanListingError`.

## Facts table and fallbacks

Membership comes from the live listing;
facts come from the table,
then the fallback chain the owner chose
("Serve with fallback facts.
For a newer model,
check its older siblings,
newer to older"):

- A facts row whose kind is not chat never serves:
 the seven media rows exist so the skip rule is data driven.
 An id with no row whose name carries a media marker
 (`image`,
  `video`,
  `audio`,
  `tts`,
  `asr`,
  `realtime`) is skipped rather than served as chat.
- An id with no row walks its older siblings
 (same family key,
 nearest older first,
 ordering by the listing's `created` when present else parsed versions),
 and each empty field fills from the first sibling that has it:
 an understating floor.
 Media rows never join the walk.
- What no sibling discloses falls to pi's schema defaults
 (128,000 context,
 16,384 max output,
 text input,
 reasoning without selectable efforts),
 as used for `auto`.
 When there is no matching facts row or older sibling,
 omit both the selectable reasoning effort and the thinking token budget.
 The `auto` router rejects requests with `thinking_budget`.
- A rowless id's display name is its id verbatim:
 names are identity and never inherited from a sibling.
 A rowless id serves with kind `chat`.
 A facts row's absent fields are deliberate
 (`qwen3.7-max` offers no efforts),
 so the walk covers only ids with no row.

## Snapshot

The snapshot is the listing membership fetched from
`https://token-plan.maas.qwencloudapi.com/compatible-mode/v1/models` at 2026-11-11T05:00:34-05:00,
keeping each id and its `created` stamp.
The `refresh-snapshot` task re-fetches the live listing and the models.dev `alibaba-token-plan` slice,
rewrites `src/snapshot.ts`,
and prints the drift it would change
(new ids without facts rows,
retired ids,
facts the models.dev slice contradicts).
It reads `QWEN_TOKEN_PLAN_INDIVIDUAL_API_KEY` from the environment when set,
otherwise from the repository's SOPS-encrypted `.env.local.json` through `@monochromatic-dev/env-local-json-core`,
without adding the key to the task's process environment.

## Test fixtures

`src/test-fixtures/fixture.pi-ai-qwen-token-plan-individual-catalog.ts`
holds the 10 builtin `qwen-token-plan-individual` rows copied verbatim from pi-ai 1.5.2
`dist/providers/data/qwen-token-plan-individual.json`
(extracted 2026-11-11),
every field included
(`inputLimits`,
`cost`,
`type`,
`api`,
`baseUrl`,
`provider`,
...).
Workspace consumers reach it through the `test-fixtures` subpath
(`@monochromatic-dev/agent-harness-shared-qwen-token-plan-individual-listing/test-fixtures`),
so a harness that cannot see the installed Pi can still compare against Pi's rows.

The same module carries `thinkingLevelMapSincePiMovedIt`,
which applies what later pi-ai releases moved in those rows' levels,
read from each release's `dist/providers/data/qwen-token-plan-individual.json`.
In 1.8.0,
`low` went from `null` to `"low"` on `deepseek-v4-flash-0731`,
and on `deepseek-v4-pro-0813`.
In 1.10.0,
`off` stopped being `null` on the DeepSeek and `qwen3.8` rows,
so Pi offers it there.
A comparison against the verbatim 1.5.2 rows applies that overlay,
so a projection built from this workspace's facts is compared with Pi's current values,
and the frozen record stays a record.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen <target>`,
or from the repository root as `pants --no-pantsd export-codegen //package/agent-harness-shared/qwen-token-plan-individual-listing:<task>`.

Unit tests import package behavior from the built `dist` entry,
so run `build`
before `test:unit` after source changes,
or run `buildAndTest` for both.

`build` starts with `build:generate`:
that step writes the generated module out of the installed Pi,
at `src/generated/pi-owned-model-facts.generated.ts`,
and prints one line saying how many rows came from which version.
The line also names every catalog id the table leaves out.
Its consumers (`build`,
`build:js`,
`build:js:node`,
`watch:build:js`,
`watch:build:js:node`,
`lint:types`,
`lint:oxlint`,
`format:oxlint` and `refresh-snapshot`) take it through their execution dependency,
so a fresh checkout builds and type-checks without a missing-import trace;
`check:generated` still refuses a checkout that has no file,
naming `build:generate` in one line.
It runs in the checkout and reads the file there,
because Pants is given no generated file.
When the installed Pi cannot answer (it is not installed,
its exported catalog module moved,
or a row states no fact the table needs),
the step exits with one plain line naming what to run,
and never falls back to a typed number.
`refresh-snapshot` stays in `BUILD` alone
so no CI path runs its live fetch.
