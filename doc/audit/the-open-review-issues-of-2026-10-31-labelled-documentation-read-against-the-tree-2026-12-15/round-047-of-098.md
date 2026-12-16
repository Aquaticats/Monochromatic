# Round 047 of 098 documentation review, with classes

This file records the verdict,
the evidence,
the real-run status and the lost-class of the 20 open `documentation` issues of round 047 of 098,
each read against `origin/main` at commit `6c9b1fce7c` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody else has checked it;
only the repository's Markdown linter checked its form.
No repository file was changed and nothing was posted to GitHub.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 3906

Verdict:
`holds`.
Evidence:
`package/done/app/PLAN.md:1692` and `package/done/app/PLAN.md:1761` still open `<table>` blocks,
and `:1703` reads `<td>**validated**</td>`;
`package/done/app/FRAMEWORK_EVALUATION.md:105` opens a third `<table>`,
with `<td>**Reactivity**</td>` at `:114`;
`AGENTS.md` rule `MD5` still bans pipe and HTML tables.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The tables break `MD5` and render literal asterisks in place of bold,
with no reader misled about the content.

### Issue 3908

Verdict:
`holds`.
Evidence:
`package/open-code-review-issue/cli/src/publication-error.ts:123` still reads
"Position active or next when publication stopped.",
and `:132` reads "@param position - Input position active or next at stop boundary.";
`package/open-code-review-issue/cli/src/publisher.ts:129` checks `shouldStop()` after the issue was
created at `:107` and pushed to the list at `:114`,
and `:132` passes `position: issue.position`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer trusting the field's doc handles the last confirmed issue's position as the active or next one.

### Issue 3913

Verdict:
`holds`.
Evidence:
`package/dependency-catalog/core-pnpm/README.md:1` still reads `# module-pnpm-workspace-catalog`,
while `package/dependency-catalog/core-pnpm/package.json:3` names `@monochromatic-dev/dependency-catalog-core-pnpm`;
the README body names the package correctly at `:29`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The title names a module that exists nowhere,
so a reader taking it as the module name gets a name that is not there.

### Issue 3918

Verdict:
`holds`.
Evidence:
`package/music-player/design/md3-tokens.md:5` reads "Everything below was read from a source.",
`:257` reads "Everything above is verbatim from the source.",
`:359` ends `verified" above.`,
and `:368` reads `see "Outlined text field and baseline menu" below;`;
`AGENTS.md` rule `WR5` still bans pointing by relative position.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Two of the references name their headings and the rest mislead nobody;
the wording breaks `WR5` only.

### Issue 3921

Verdict:
`holds`.
Evidence:
`package/music-player/design/material-3-compliance.md:732` still reads
`package/music-player/design/evidence/gboard-geometry.md` records the separate real-keyboard states,
among package-relative references such as `questions/evidence/dark-dynamic-contrast.json` at `:588`;
the named file exists at that path in `origin/main`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The fully-qualified path resolves from the repository root,
so only the reference base style differs from its neighbours.

### Issue 3924

Verdict:
`holds`.
Evidence:
`package/music-player/design/HANDOFF.md:3905` still reads
"and the round faces native folded geometry (411 × 923dp,",
and `:3971` reads "resets to 411 × 923 inside 466 × 977,",
both with no in-place note;
`:4481` says "The original 411 × 923dp cover estimate was not measured on the AVD"
and `:4563` gives the "about 443 × 994dp" correction,
as does `package/music-player/design/decisions.md:1400`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader rebuilding or scaling cover candidates from the cover-round section alone works at the superseded dp scale.

### Issue 3925

Verdict:
`no longer holds`.
Evidence:
`package/ssg/aquati.cat/src/client/tags.ts:8` still says "Mirrors the mapping used by editord",
and `editord` exists in the tree:
`package-paused/desktop-daemon/editord/src/client/highlight/tags.ts:29` declares the same
`HIGHLIGHT_GROUPS` list and `:70` maps the same tags to the same classes.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The referenced mapper is in the repository with the same mapping,
so the cross-reference is verifiable.

### Issue 3933

Verdict:
`holds`.
Evidence:
`.agents/skills/dum-dum-non-ts/SKILL.md` still holds 22 em-dashes,
including the headings at `:48` "### Rule 1 — Simplest possible constructs"
and `:93` "### Rule 2 — Comments on every concept-introducing line",
and prose at `:289` and `:426`;
`AGENTS.md` rule `WR2` still bans em-dashes in prose.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The prose breaks `WR2` and no reader is misled.

### Issue 3936

Verdict:
`holds`.
Evidence:
`.agents/skills/source-audited-report/SKILL.md:22` reads "The Verge longform) -- sourced,",
`:34` reads "not equal -- say so";
`.agents/skills/testing-practices/SKILL.md:84` reads "`{name}.unit.test.ts` -- co-located alongside source",
`:162` reads "invisible in output -- the filename";
`.agents/skills/project-code-review/PHILOSOPHY.md:23` reads
"The alternative -- referencing `AGENTS.md` sections by name",
all outside code fences.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The double hyphens break `WR2` and mislead nobody.

### Issue 3939

Verdict:
`holds`.
Evidence:
the ordered lists still use a one-space marker:
`.agents/skills/troubleshooting-doc/SKILL.md:100` reads `1. **Title (`#`)**:`,
`.agents/skills/choosing-technology/SKILL.md:66` reads `1. **Discovered**:`,
`.agents/skills/runbook/SKILL.md:253` reads `1. Open the PR as a draft`,
and `.agents/skills/runbook/copilot-review-draft-pr.md:22` reads `1. Open the PR as draft;`,
while `AGENTS.md` rule `MD2` requires `1.` then two spaces.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Marker padding is layout only and the lists render as intended.

### Issue 3942

Verdict:
`holds`.
Evidence:
`.agents/skills/project-code-review/SKILL.md:286` reads
`function fetchUser(id: string, signal: AbortSignal): Promise<User> { ... }`
and `:289` reads `function fetchUser({ id, signal }: { id: string; signal: AbortSignal }): Promise<User> { ... }`,
without the trailing commas the clamp example two lines above uses at `:278`,
`{ value, min, max, }: { value: number; min: number; max: number; },`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A formatter rewrites the trailing commas and the example teaches the same signature either way.

### Issue 3953

Verdict:
`holds`.
Evidence:
`PeakSweepWorker.kt:18` reads "an already-measured track is a cheap `PeakCacheStore` hit",
`:363` reads "(each flush rewrites the whole `peaks.json`).";
`PeakSweepService.kt:290` reads "a stop here loses at most one unflushed batch",
`:304` reads "enough that the full-file JSON rewrite stays cheap (the cache is about 120 KB).";
`PeakSweepWorkerTest.kt:6` reads "remember that number in a shared cache file (`peaks.json`)",
while `TruePeakGain.kt:53` says "it replaces the old Kotlin `peaks.json`"
and `PeakSweepWorker.kt:287` passes `onFlush = { }` because the native cache commits each write.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comments describe a batch-flush and file-rewrite mechanism that no longer exists,
so a maintainer reasoning from them about kill loss and batch size gets a wrong account.

### Issue 3959

Verdict:
`holds`.
Evidence:
`AudioEngine.kt:105` reads "It is the counterpart to `play()` above.",
`:224` reads "signal delivered through `setOnPlayingChanged` (declared just below).";
`EngineFactory.kt:87` and `Permissions.kt:120` read "the TypeScript-oriented notes above explain";
a grep for `above|below|earlier` hits 93 of the 166 Kotlin files under `package/music-player/android-app/app/src/main`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Most instances name the symbol as well,
so the wording breaks `WR5` without misleading a reader.

### Issue 3962

Verdict:
`holds`.
Evidence:
`FirstRunPane.kt:90` reads "The study keeps 24dp to the top,
bottom,
and right edges.",
`:100` reads "The study spaces every section by 24dp",
`:110` reads "The study leaves the left half of the inner panel blank only on layouts at least this wide.",
and `FirstRunStateTest.kt:309` reads "The study sentence is the approved explanation";
none names a path,
while the study sits at `package/music-player/design/questions/first-run-access.template.html`
and is named only as "the first-run study" in `package/music-player/design/HANDOFF.md:137`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search the design documents for which study set those paddings and copy,
and whether it still governs them.

### Issue 3963

Verdict:
`holds`.
Evidence:
`package/wg/core-allowedips/src/asn-network.unit.test.ts:38` and
`package/wg/core-allowedips/src/asn-networks.unit.test.ts:110` still pass `name: ''`,
while sibling `asn-cache-directory.unit.test.ts:71` passes `name: defaultAsnCacheDirectory.name`;
the child suites still name `normalizeAsn.name`,
`validateNetwork.name` and `lookupAsnNetworks.name`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The child suites still name their subjects,
so the test output misleads nobody.

### Issue 3970

Verdict:
`holds`.
Evidence:
`PlayerController.kt:899` reads "the engine has not applied the async seek yet,
so saving now would write position 0",
while `RustEngine.kt:1058` records `load.seekSec = positionSec` during a pending load
and `:1125` returns `pendingLoad?.let { load -> load.seekSec ?: 0.0 } ?: NativeBridge.nativeEnginePositionSec(handle)`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment states a false premise about the pending seek and what `positionSec` reports,
so a reader reasoning about the restore path gets a wrong account.

### Issue 3971

Verdict:
`holds`.
Evidence:
`PlaybackService.kt:843` to `:847` reads "Read UP FRONT,
synchronously on the main thread,
BEFORE anything could save over it" and "not blanks an early repaint might otherwise have written",
while `saveSession` returns at `:1368` on `if (!sessionRestored) return` before `SessionStore.save` at `:1378`,
and the flag flips only after the session is consumed at `:975` and `:1104`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment justifies the main-thread read by a clobber hazard the gate already prevents,
leaving the real reason unstated,
so a reader following it can move the read and lose the early settings application.

### Issue 3975

Verdict:
`holds`.
Evidence:
`TrackListPane.kt:484` to `:498` holds the What/Why block for `folderScrollIndexFor`
directly above the KDoc at `:499` to `:500` "Runs one list command of the key table on the track
list" of `private fun trackListCommand` at `:516`,
while `folderScrollIndexFor` is declared at `:604` behind the one-line KDoc at `:603`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader studying `trackListCommand` meets another function's explanation and must read on to `:603` for the right one.

### Issue 3976

Verdict:
`holds`.
Evidence:
`Queue.kt:151` reads "`OFF`/`WITHIN_PAGE`,
or the whole queue for `ALL`",
`:713` reads "`OFF` enum constant",
`:1187` reads "anchor's page for `WITHIN_PAGE`,
the whole queue for `ALL`",
`:1405` reads "`OFF` builds the FULL sequential page scope up front",
and `:712` reads "the `shuffle` field",
while `PlaybackMode.kt:29` to `:38` declares only `REPEAT`,
`IN_ORDER`,
`SHUFFLE_PAGE` and `SHUFFLE_ALL`,
the field is `mode` at `Queue.kt:198`,
and `:724` compares `IN_ORDER` and `REPEAT`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comments name enum constants and a field that do not exist,
so a maintainer mapping them onto the real enum is misled until they re-derive it.

### Issue 3978

Verdict:
`holds`.
Evidence:
`SearchPageModel.kt:84` to `:90` holds the What/Why block naming `SEARCH_EMPTY_INVENTORY_TITLE`
above the KDoc at `:91` and declaration at `:92` of `SEARCH_SCANNING_TITLE`,
then `SEARCH_SCANNING_DETAIL` at `:95`,
and `SEARCH_EMPTY_INVENTORY_TITLE` only at `:98` behind its shorter KDoc at `:97`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader takes the block for the scanning headline's explanation and must read past two declarations
to find the constant it names.
