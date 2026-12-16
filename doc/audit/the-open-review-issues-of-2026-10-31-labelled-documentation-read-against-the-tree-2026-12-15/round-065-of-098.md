# Review of the round 065 of 098 documentation issues

This file is a read-only review of the twenty documentation-labelled issues of round 065 of 098 against `origin/main` of this repository.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds`:
  18
- `no longer holds`:
  2
- `cannot tell`:
  0

## Entries

### Issue 4615

Verdict:
`holds`.
Evidence:
`package/ide/app/src/language/confine/recipe.rs:56` reads "/// all nine ended about 3 s after start with a pid namespace and stayed alive without one.",
and `package/ide/app/src/language/confine/recipe.rs:57` opens `pub const NO_PID_NAMESPACE` whose entries run to line 69
and list eleven server names,
the last two being `docker-langserver` at line 67 and `docker-compose-langserver` at line 68.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader deciding which servers the measurement covered must check other records and the test,
because the comment names nine and the list holds eleven.

### Issue 4616

Verdict:
`holds`.
Evidence:
`package/ide/app/src/language/toolchain.rs:95` still reads "///  the run it replaces took 25 to 600 ms in the measurements of",
citing `doc/troubleshooting/mise-servers-for-the-confined-ide.md`.
That document measures `24 ms (4)` at line 105 and `179 to 639 ms over four runs` at line 113,
and no measurement there reads 25 or 600.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who wants the range the comment cites must open the cited doc and search its measurements for the real values.

### Issue 4617

Verdict:
`holds`.
Evidence:
`package/ide/app/design/README.md:938` still reads "Every frame comes from the package's native inspection task on `feat/ide-hint-rows` at `BUILD_COMMIT`,",
leaving the literal placeholder `BUILD_COMMIT` unfilled where other applied-frames sections name their build commit.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader asking which build produced the hint-rows frames must search the git history because the document does not name it.

### Issue 4618

Verdict:
`holds`.
Evidence:
`package/ide/app/design/soft-wrap-shots.ts:41` still reads "// Drag a selection from the middle of the first long row to the middle of the third long line,
across wrapped rows.",
while lines 45 through 49 press Shift,
click and release Shift,
and `package/ide/app/design/README.md:1725` records "so the selection frames use the Shift+click path instead."
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the script comment must read the code and the README to learn how the selection is actually made.

### Issue 4619

Verdict:
`holds`.
Evidence:
`package/ide/app/design/screenshots/2026-10-06-ui-batch-3b/capture-record.json:1536` names `"target": "zone-width-a-dark-outside.png"`,
and the file names eight `outside.png` targets at lines 1536,
1569,
1602,
1635,
1668,
1701,
1734 and 1767 under a session whose `"passed"` reads `true`.
`package/ide/app/design/screenshots/2026-10-06-ui-batch-3b/` holds 176 PNG files and none with `outside` in its name.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows the record to one of those eight targets finds no file where the record says one is.

### Issue 4624

Verdict:
`no longer holds`.
Evidence:
`package/learning/rust/reference/aquascope-decoder.html:1244` still reads "Ordinary Rust code cannot name it without opting into unstable compiler features.",
and that sentence is true on today's tree:
compiling `use std::ptr::Unique;` with stable `rustc 1.100.1 (20ddd0171 2026-11-25)` fails with
`error[E0658]: use of unstable library feature 'ptr_internals'`.
The cited `toolchain.lock.json:467` no longer exists;
`chromapm.lock.json:421` pins `"version": "nightly-2026-12-15"`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The entry states the true status of `std::ptr::Unique` and misleads no reader about the type.

### Issue 4625

Verdict:
`holds`.
Evidence:
`package/rolldown-plugin/import-attributes/src/transform.ts:187` calls `transformImportAttributes(` with two positional arguments,
while the declaration at line 194 takes one destructured object `{ code, id }`.
The example output at line 191 and the `Replacement` example at `package/rolldown-plugin/import-attributes/src/transform-helpers.ts:19`
both spell the query key `?attr=text`,
while `package/rolldown-plugin/import-attributes/src/patterns.ts:15` defines `ATTR_QUERY_KEY = '__importattr'`
and `package/rolldown-plugin/import-attributes/README.md:53` documents `'./file.sql?__importattr=text'`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying either example gets a type error and a specifier key the implementation never writes.

### Issue 4627

Verdict:
`holds`.
Evidence:
`package/runtime-error/bun/package.json:4` still reads `"description": "Reproducible Bun runtime error fixtures: abort, infinite loop, null deref, OOM, stack overflow, and unhandled rejection.",`,
while `package/runtime-error/bun/README.md:15` lists `not-a-function.ts`,
line 23 lists `uncaught-throw.ts`,
`package/runtime-error/bun/src` holds all eight fixtures and `package/runtime-error/bun/mise.toml` carries a run task for each.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader looking for the not-a-function or uncaught-throw fixture in the manifest description must open the README to find it.

### Issue 4632

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-production-implementation.md:2695` reads "Eight committed desktop gallery images still show the old bar and are due a retake:",
naming `desktop-two-pane-light.png` and seven further files at lines 2696 through 2702,
and line 2705 reads "- Stale docs:"
with "the gallery images in the \"Desktop folder names scrollbar removed\" entry" on line 2706.
The retake landed in commit `7fc9f01026` (2026-10-14T16:59:57-04:00,
"docs(music-player):
retake eight desktop gallery images without the folders panel scrollbar"),
and the planning document records no retake commit beside that bullet.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader planning gallery work must check the commit history and the current gallery to learn the retake already happened.

### Issue 4634

Verdict:
`holds`.
Evidence:
`doc/planning/lfs-readme-image-rendering.md:372` still reads "git show HEAD:package/music-player/asset/readme/android-page-controls.png | head --lines 3",
and line 375 names `desktop-wide-empty.png`;
`git ls-tree origin/main:package/music-player/asset/readme` holds neither file today,
and the command block at lines 371 through 379 gives them no rename note while line 376 keeps the in-place note for the `an1298` host.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader running the `git show` command gets a missing-path failure and the URL names no tracked file.

### Issue 4636

Verdict:
`holds`.
Evidence:
`package/mvm/cli/package.json:4` still reads `"description": "CLI tool for creating and managing ephemeral KVM virtual machines.",`,
while `package/mvm/cli/README.md:3` reads "Ephemeral VM manager with pluggable backends."
and `package/mvm/cli/src/backend/hetzner/` holds a backend that provisions Hetzner Cloud servers.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader seeking the non-KVM cloud backend must open the README or source to learn the package supports it.

### Issue 4637

Verdict:
`holds`.
Evidence:
`package/mvm/cli/src/backend/hetzner/api.ts:176` still reads "@mutates body - `JSON.stringify` may invoke `toJSON`,
getters,
or proxy traps.",
in the TSDoc of `hcloud`,
whose `body?: unknown` callers in `api-resources.ts` and `api.ts` build plain object literals.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The annotation is a contract-style rule violation on an internal helper and changes no caller's result or data.

### Issue 4642

Verdict:
`holds`.
Evidence:
`package/mvm/cli/src/domain-xml.ts:60` still reads "   OS family,
boot device,
and additional CDROMs",
an orphaned fragment between the prose and the `@param` list.
The `@param` entries at lines 68 through 78 document `bootDev`,
`cdroms`,
`diskBus`,
`diskPath`,
`name`,
`network`,
`osFamily` and `seedIsoPath`,
but not `sharedDir`,
which is a destructured option at line 117,
typed at line 170 and consumed at line 257.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A caller who wants to know what `sharedDir` does must read the signature and implementation because the doc block omits it.

### Issue 4661

Verdict:
`holds`.
Evidence:
`package/page-weight/cli/src/types.ts:8` still reads "only when it is deeply readonly.
The hast nodes this package walks are plain",
after the summary at line 6,
so the paragraph opens with a subordinate clause whose main clause is missing.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The rest of the paragraph still states that a mutable hast node is sound because the body only reads,
so the broken wording misleads no reader about behavior.

### Issue 4663

Verdict:
`holds`.
Evidence:
`package/pi-plugin/spawn/rolldown.node.config.ts:13` opens `@example`,
and line 15 holds only `export default config;`,
the same statement the module exports at line 25,
with no call to `nodeConfig` or use of the produced config.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example demonstrates nothing and misleads no reader about the config.

### Issue 4664

Verdict:
`holds`.
Evidence:
`package/pi-plugin/spawn/README.md:121` reads "it writes the first assistant result into the spawn state."
and line 132 reads "- Result forwarding is first-result forwarding.",
while `package/pi-plugin/spawn/src/state.ts:288` checks only `if (state.sessionId !== sessionId)` and returns,
then lines 294 through 298 overwrite `lastMessage` and `status` on every call without a first-result guard.
The parent monitor polls on a 1000 ms interval (`package/pi-plugin/spawn/src/index.ts:60`),
so a later child `agent_end` inside that interval replaces the earlier result before consumption.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A parent whose child finishes two agent loops within the poll interval receives the later result although the README promises the first one.

### Issue 4669

Verdict:
`holds`.
Evidence:
`package/pi-plugin/model-retirement/README.md:171` still reads "A provider is skipped only when pi exposes neither a configuration nor a composed provider",
while `package/pi-plugin/model-retirement/src/provider-filter.ts:377` pushes a provider to `skippedProviders` with `reason: planned.gap` at line 379
when it has an incumbent configuration whose plan is a gap and no composed provider exists to wrap.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader relying on the README expects a configured provider to be kept,
and the tool skips it instead.

### Issue 4671

Verdict:
`no longer holds`.
Evidence:
commit `5fc2b2c3f5` (2026-12-06T09:47:20-05:00,
"refactor(pi-plugin-model-retirement):
the verification calls the shared fake host and keeps its two registry cases")
deleted the duplicate TSDoc block that stood before `fixtureStream`.
Today `package/pi-plugin/model-retirement/src/mise.verify-extension.ts:212` opens the stream block attached to `fixtureStream` at line 217,
and the only remaining "Build the composed provider the fixture registry returns."
sits at line 222 directly above `fixtureComposedProvider` at line 226.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The orphaned duplicate is gone and only the correctly attached block remains,
so no reader is misled.

### Issue 4676

Verdict:
`holds`.
Evidence:
Eleven TSDoc blocks still open with `/**` followed by a blank line and close with a blank line before `*/`:
five in `package/pi-plugin/statusline/src/synthetic-quota-headers.ts` at lines 343,
355,
383,
441 and 469,
four in `package/pi-plugin/statusline/src/rate-limit-parse-helpers.ts` at lines 103,
143,
183 and 707,
one in `package/pi-plugin/statusline/src/anthropic-rate-limit-headers.ts` at line 140
and one in `package/pi-plugin/statusline/src/codex-rate-limit-headers.ts` at line 502.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The deviation is formatting inside doc comments and changes neither rendering nor behavior.

### Issue 4677

Verdict:
`holds`.
Evidence:
`package/pi-plugin/terminal-title/README.md:20` reads "pi install ./packages/pi-plugin/terminal-title",
line 27 reads `"packages": ["./packages/pi-plugin/terminal-title"]`,
and line 34 reads "pi -e ./packages/pi-plugin/terminal-title/src/index.ts".
The plural path also stands in `package/pi-plugin/terminal-title/src/index.ts:15` and line 188,
`package/pi-plugin/statusline/src/index.ts:171` and `package/pi-plugin/spawn/src/index.ts:78`,
while `package/pi-plugin/spawn/README.md:19` correctly reads `pi install ./package/pi-plugin/spawn`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user copying an install or load instruction from the terminal-title README gets a path that does not exist.
