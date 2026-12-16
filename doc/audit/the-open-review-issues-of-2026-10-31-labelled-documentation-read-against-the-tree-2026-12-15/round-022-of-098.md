# Round 022 of 098 documentation review issues, verdicts and lost classes

This file records a reading of the open `documentation` issues 2772,
2773,
2774,
2776,
2777,
2779,
2780,
2781,
2782,
2783,
2784,
2785,
2793,
2801,
2802,
2803,
2809,
2811,
2812 and 2815 against `origin/main` at `ab3492243abad446265856bbf73c8c88f28647fc`,
one verdict,
one evidence line,
one real-run class and one lost class per issue.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

`holds`: 20.
`no longer holds`: 0.
`cannot tell`: 0.

## Entries

### Issue 2772

Verdict:
`holds`.
Evidence:
`package/music-player/design/HANDOFF.md:2582` starts the cover-c item,
and `:2583` through `:2585` carry `It still carries the old connected button group and the left-hugging transport.` twice,
separated only by `:2584` "(unf-j is done.)".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The repeated sentence is a duplicate in a planning note that misleads nobody into lost work,
extra time or a wrong result.

### Issue 2773

Verdict:
`holds`.
Evidence:
`package/music-player/design/HANDOFF.md:2668` reads `candidates/           ~45 exploratory Design Components`
and `:843` reads "inventory of the ~45 exploratory files in candidates/.",
while `git ls-tree origin/main -- package/music-player/design/candidates/` lists 100 entries:
96 `.dc.html` components,
`artists.js`,
`buckets.js`,
`support.js`,
and the `_ds` directory.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A newcomer who trusts the file map is given a count less than half the directory's real contents,
a wrong statement about the inventory used to resolve filenames.

### Issue 2774

Verdict:
`holds`.
Evidence:
`package/music-player/design/HANDOFF.md:1124` opens the glossary entry "- **cover screen**:",
and `:1126` reads "used when the device is folded (411×923dp).",
with no in-place note,
while `package/music-player/design/device-metrics.md:59` reads `Measured Pixel_9_Pro_Fold AVD cover:     1080 / 2.4375 × 2424 / 2.4375 ≈ 443 × 994dp at 390dpi.`
and `:63` calls 411 × 923dp "the original" published-ppi estimate.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader sizing cover layouts from the glossary uses a retracted measurement about 7 percent off in each axis.

### Issue 2776

Verdict:
`holds`.
Evidence:
`package/music-player/design/README.md:27` is "## Active design continuation",
`:29` reads `` The D46 folded-cover picker revisit is in [`questions/cover-picker-revisit.html`](questions/cover-picker-revisit.html): ``,
`:30` reads "P4 beside the agent's P5,",
and the README never mentions D104,
while `package/music-player/design/decisions.md:2752` is `### D104. The folded-cover picker is P5 without its container (2026-10-10)`
and `:2777` to `:2778` read `D46 stays a provisional baseline that the human has said they will revisit in another major version; the before-1.x revisit is closed by this answer.`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The active-section entry presents a closed and declined round as still open,
so a reader gets the wrong state of the design queue.

### Issue 2777

Verdict:
`holds`.
Evidence:
`package/music-player/design/HANDOFF.md:1149` reads `` The self-contained-form requirement remains standing rule 9 in `review-notes.md`; ``
and `:1152` reads "that is standing rule 10.",
while `package/music-player/design/review-notes.md:813` is "## Standing standards for this project"
with items 9 and 10 at `:895` and `:920`;
the rest of `HANDOFF.md` cites them as standing standard 9 and 10.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who greps `review-notes.md` for "standing rule 9" finds nothing and must search again for the list's own name.

### Issue 2779

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-keyboard-map.md:63` reads `` Desktop `package/music-player/desktop-app/ui/app.slint` contains local `key-pressed` handlers on page disclosure, ``
and `:65` to `:66` read `At lines 1099, 1356 and 1461,`;
`doc/planning/music-player-light-settings.md:62` reads "Desktop `app.slint:1786` renders the same page-control chooser.";
`doc/planning/music-player-light-context-menu.md:39` reads "The inspected selected-page desktop row in `package/music-player/desktop-app/ui/app.slint:1961`";
`package/music-player/desktop-app/ui/app.slint` holds 20 lines and `:1` says the window and its components live in `app_window.slint`,
with the `key-pressed` handlers now in `app_window.slint`,
`focus.slint` and `menu.slint`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Each audit cites lines that cannot exist in the 20-line file,
so anyone verifying the claimed current-source evidence is sent to nothing.

### Issue 2780

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-light-settings.md:56` reads "Android `MainActivity.kt:2635` declares `settingsPage`.",
`:59` reads "`showingSettings` at line 2140 opens it,",
`:60` reads "`BackHandler` at line 2148 returns on system Back,",
and `:61` reads "and line 2220 swaps it with the track pager while the surrounding chrome stays.";
`doc/planning/music-player-light-context-menu.md:32` cites `MainActivity.kt:3578`;
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/MainActivity.kt` holds 1981 lines,
so every cited line is past end of file.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Both documents present the pins as current executable-source audits,
yet none of the cited lines exists in the 1981-line file,
so verification lands on nothing.

### Issue 2781

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-light-settings.md:455` reads "One follow-up is recorded and not done:"
and `:456` reads "the published first-run study still says `After opening a library, choose whether to analyse it.`,",
while `package/music-player/design/questions/first-run-access.html:70` reads `True-peak analysis is automatic and not optional (D84), so these states offer no choice about analysis;`,
and `doc/planning/music-player-first-run-access.md:220` to `:228` records "## Rebuild after D84 (2026-10-05)"
with prototype `61e2cf7764f627d40a77bdf6039143e229ad36ea` changing that paragraph.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A next session following the recorded not-done status repeats a rebuild that already landed in the published page.

### Issue 2782

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-shared-truepeak-core.md:17` to `:20` read `Stages three through seven (the full shared service, desktop migration, Android migration, and cleanup) are not started.`,
while `:1492` is "### Revised staging",
`:1518` reads "- Stage three (shared surface done):",
`:1530` reads "- Stage four (done):",
`:1538` reads "- Stage five (done):",
`:1552` reads "- Stage six (done):",
and `:1560` reads "This supersedes the stage list under `Suggested implementation stages`.".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The opening status contradicts the file's own superseding record and tells a reviewer that the shared service and both migrations do not exist.

### Issue 2783

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-shared-truepeak-core.md:775` reads `` 5.  Retune window seconds and margin until decoded seconds are at or below `221974.46657878053`. ``,
with no in-place note,
while `:928` to `:930` record the finer-bin corpus and read `tracks                 = 4114`,
`full decodable seconds = 916861` and `corrected target (/4)  = 229215`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
An implementer following step 5 tunes against a superseded 3,991-track budget instead of the current 4,114-track target.

### Issue 2784

Verdict:
`holds`.
Evidence:
`.agents/skills/runbook/SKILL.md:67` reads `` See `AGENTS.md` "Before claiming inability" and "Handing off manual actions" lead paragraph ``,
while `origin/main:AGENTS.md` holds "### Before claiming inability" at line 603
and no heading matching "Handing off manual actions".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader sent to the missing section finds nothing in `AGENTS.md` and must search for the actual handoff rule.

### Issue 2785

Verdict:
`holds`.
Evidence:
`.agents/skills/project-code-review/PHILOSOPHY.md:69` reads "The structured output (BLOCKER/WARNING/NIT/NON-ACTIONABLE with file:"
and `:70` reads "line references) exists because unstructured review output is difficult to act on.",
splitting `file:line` mid-token across the wrap.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The broken wrap is a formatting and wording defect that misleads nobody into lost work,
extra time or a wrong result.

### Issue 2793

Verdict:
`holds`.
Evidence:
`package/electron-infra/app-counter/mise.toml:22` reads `description = "Compile renderer-side TypeScript to browser ESM"`,
`:23` runs `tsc --project tsconfig.build.json`,
`package/electron-infra/app-counter/tsconfig.build.json:4` to `:5` include `src/counter.ts` and `src/renderer.ts`,
and `package/electron-infra/app-counter/src/main.ts:28` imports from `./counter.js`;
`src/counter.unit.test.ts:24` imports the emitted `counter.js`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The task description states only renderer-side output while the same tsc step emits the shared `counter.js` the main bundle and tests rely on.

### Issue 2801

Verdict:
`holds`.
Evidence:
`package/electron-infra/core/README.md:1` reads "# electron-infra",
while `package/electron-infra/core/package.json:3` reads `"name": "@monochromatic-dev/electron-infra-core",`,
and the sibling `package/electron-infra/app-counter/README.md:1` reads "# Electron counter".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The title uses the family name instead of the package name,
a wording defect that misleads nobody into lost work,
extra time or a wrong result.

### Issue 2802

Verdict:
`holds`.
Evidence:
`package/electron-infra/core/src/wayland-state.ts:6` reads `await waitForObservedState({ statePath: '/tmp/state.json', expected: { count: 1 } });` inside its TSDoc example,
`atomic-json.ts:6` reads `await writeJsonFileAtomically({ filePath: '/tmp/state.json', value: { count: 1 } });`,
`wayland-process.ts:157` reads `const child = spawnNestedWaylandElectron({ appDir: '/tmp/app', fixture, nestedWaylandBinary: '/bin/nws', statePathEnvironmentVariable: 'STATE' });`,
`package/electron-infra/core/src/wayland-constants.ts:91` reads `export const boundaryFixtureRootParent: string = scratchRoot();`,
and `AGENTS.md:836` to `:840` hold rule `XTD`,
reading `` Never use `/tmp` for scratch, fixtures, or caches ``.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The TSDoc examples work as written and break only the repository's placement rule,
so no user meets lost work,
extra time or a wrong result.

### Issue 2803

Verdict:
`holds`.
Evidence:
`package/wg/core-allowedips/src/generate-with-lookup.ts:37` reads "This is a built-artifact test seam and is not exported through the package export map.",
while `package/wg/core-allowedips/src/generate.ts:23` reads `export { generateAllowedIpsWithLookup, } from './generate-with-lookup.ts';`
and `package/wg/core-allowedips/package.json:10` to `:12` map the `.` export's default to `./dist/final/node/generate.mjs`,
the bundle that re-exports the seam.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The TSDoc states the opposite of the package's real export surface,
so a consumer gets a false answer about whether the seam is public API.

### Issue 2809

Verdict:
`holds`.
Evidence:
`package/wg/core-allowedips/README.md:4` to `:7` give the input grammar as `` Inputs may contain IPv4 or IPv6 addresses, CIDRs, domains, and autonomous system numbers in `AS<number>` form. ``
with no mention of comments,
blank lines or warn-skipping;
`package/wg/core-allowedips/src/networks.ts:430` to `:431` filter entries with `return (line !== '') && (!line.startsWith('#',));`,
`:301` warns and skips an unresolvable domain with `` fl.warn(`DNS lookup returned ENOTFOUND for ${entry}; skipping domain`,); ``
and `:366` warns and skips an empty ASN.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search the source and tests to learn that `#` comments,
blank lines and unresolvable entries are accepted and skipped.

### Issue 2811

Verdict:
`holds`.
Evidence:
`package/jsonc-edit/core-rust/Cargo.toml:4` reads `authors = ["Aquaticat"]`,
while `:8` reads `homepage = "https://github.com/Aquaticats/Monochromatic/tree/main/package/jsonc-edit/core-rust"`
and `:20` reads `repository = "https://github.com/Aquaticats/Monochromatic.git"`;
the crate is publishable with version `0.1.3` at `:3`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The authors field is a stale pre-rename name string and misleads nobody into lost work,
extra time or a wrong result when using the crate.

### Issue 2812

Verdict:
`holds`.
Evidence:
`package/jsonc-edit/core-rust/README.md:77` reads "Version 0.1.1 is being built out in this package."
and `:78` reads "It differs from 0.1.0 in two fixes found by fuzzing:",
while `package/jsonc-edit/core-rust/Cargo.toml:3` reads `version = "0.1.3"`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search `Cargo.toml` and the repository log for the current version and what changed after 0.1.1.

### Issue 2815

Verdict:
`holds`.
Evidence:
`package/jsonc-edit/core-rust/src/navigate.rs:250` reads "Existence checks must not be expressed as a caught error,"
and `:251` reads "which would hide shape failures.";
`:257` to `:261` define `jsonc_has` with `return resolve(root, path).is_ok();`,
and `resolve` returns `Err(JsoncEditError::Type { .. })` for a shape failure at `:208` to `:211`,
which `is_ok()` collapses into `false`,
indistinguishable from an absent address.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The doc comment describes the opposite of the function's behavior,
and a reader relying on it treats a wrong-shaped target as a missing member.
