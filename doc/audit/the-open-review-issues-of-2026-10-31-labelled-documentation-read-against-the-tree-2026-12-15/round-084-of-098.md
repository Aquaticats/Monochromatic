# Round 084 of 098, open documentation review issues read against the tree of 2026-12-15

This file records the reading of the 20 open issues labelled `documentation` that make up round 084 of 098,
each checked against the tree at `origin/main` (`0f342f5639`,
2026-12-15).
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.
Each issue was read from the exported issue text of 2026-12-15;
every issue in this round carries `Comments: 0`,
so no `gh` call was made.
The cited paths,
lines and symbols were read at `origin/main` with `git show` and `git grep`.
The run changed nothing in the repository and posted nothing to GitHub.

## Counts

- `holds`:
  16
- `no longer holds`:
  4
- `cannot tell`:
  0

## Entries

### Issue 5494

Verdict:
`holds`.
Evidence:
`package/search-fetch/dsh-plugin/package.json:3` still describes the bundle:
"so dsh agents get Exa-first web_search and blocklist-enforced web_fetch",
its keyword list at line 26 still carries `"exa"`,
and `package/search-fetch/dsh-plugin/locale/en.json:4` still reads:
"Connects the shared Exa-first web_search and blocklist-enforced web_fetch MCP server".
`package/search-fetch/dsh-plugin/README.md:43` says the tool "searches with DeepSeek first",
and `package/search-fetch/core/src/search-fetch-search.ts:41` reads "Search through DeepSeek first,
then Exa,
then Linkup."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The catalog metadata and locale description state an Exa-first provider order the served search does not use,
so a reader of the plugin listing is told the wrong behavior.

### Issue 5495

Verdict:
`holds`.
Evidence:
`package/search-fetch/dsh-plugin/README.md:67` still reads:
"then walks to `../../mcp/search-fetch/dist/final/node/index.mjs`."
The cited line 69 moved to line 67.
`package/search-fetch/dsh-plugin/cordis.patch.yml:31` resolves the directory of this bundle's own `package.json`,
then appends `../mcp/dist/final/node/index.mjs`,
which lands at `package/search-fetch/mcp/dist/final/node/index.mjs`;
no `package/mcp/search-fetch` path exists in the tree.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The documented path resolves to no location in the tree,
so a reader wiring a variant bundle from the prose lands on a path that is not there.

### Issue 5497

Verdict:
`holds`.
Evidence:
`package/search-fetch/dsh-plugin/package.json:1-36` declares no `license` key,
its `files` array at lines 17-22 lists no `LICENSES` entry,
and `git ls-tree -r --name-only origin/main -- package/search-fetch/dsh-plugin` lists no `LICENSES` file.
`file-enforcer.config.jsonc:343-350` lists `package/*/*/package.json` under the `package-licenses` rule,
and the `package/search-fetch/cli` sibling declares `"license": "LGPL-3.0-or-later"` at line 2 beside its tracked texts.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The package is private and the missing field and texts break the license rule without misleading anyone about a command,
path or served behavior.

### Issue 5499

Verdict:
`no longer holds`.
Evidence:
Commit `bc2d162794021a3eff6f8b94a741fd0a01ec4687` added the license key;
its commit message reads "chore(*):
search-fetch core and cli declare the license their folder carries".
`package/search-fetch/cli/package.json:2` now reads `"license": "LGPL-3.0-or-later",`,
and `package/search-fetch/cli/LICENSES/GPL-3.0-or-later.txt` and `LGPL-3.0-or-later.txt` are tracked.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The manifest now declares its license beside the tracked texts,
so the state the issue describes is gone.

### Issue 5504

Verdict:
`holds`.
Evidence:
`package/cloudflare-worker/rand/src/errors.ts:28` and `:47` still carry the constructor signature:
`constructor(message: string,) {`,
with no `public` modifier,
and neither class nor either constructor carries an `@example` block,
while `random.ts`,
`validate.ts`,
`respond.ts` and `worker.ts` in the same package do.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Only the TSDoc shape of the error classes differs from the package's style,
and no code,
path or instruction is wrong.

### Issue 5506

Verdict:
`no longer holds`.
Evidence:
Commit `20ee878b73b50af7e45d86fd28c9f51c5b3494a5` joined the non-semantic hard wraps,
and commit `fa79f58556` moved top-level lines to the left margin.
`package/android-exempt-unused/cli/README.md:3-4` now reads:
"Interactive CLI to exempt (and un-exempt) third-party Android apps from permission auto-revoke,"
on line 3 and "over adb."
on line 4,
line 7 holds the whole sentence in one line,
and the continuation lines at lines 40,
59 and 61 sit under semantic breaks.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The wraps and stray leading spaces the issue cited are joined now,
and no reader is misled.

### Issue 5647

Verdict:
`holds`.
Evidence:
`doc/agent/domain.md:7-9` still makes this claim about the tree:
"This repo intentionally does **not** maintain `CONTEXT.md`,
`CONTEXT-MAP.md`,
or new `doc/adr/` records."
while two files are tracked in `origin/main`:
`package/music-player/desktop-app/CONTEXT.md` and `package/music-player/android-app/CONTEXT.md`.
The `doc/adr/` half was corrected by commit `8c1c7dca93`,
which added the note naming `doc/adr/0001-module-test-suite-primitive.md` at lines 11-13,
and narrowed the ban at lines 25-28 to "new `doc/adr/` records".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The page tells a reader the repository maintains no `CONTEXT.md` while two are tracked,
so an agent following it can act on a false statement about the tree.

### Issue 5648

Verdict:
`no longer holds`.
Evidence:
Commit `925d1fdf86` repointed Case 4's prompt.
`doc/agent/regression-suite.md:110` now reads the prompt:
"I changed one unit test under package-paused/module/es/src.
Verify it without running the whole monorepo test suite."
and `package-paused/module/es/src` exists in `origin/main` with `index.ts` and tests;
lines 113-114 record the move.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The prompt names an existing tree today,
so the case can run as designed.

### Issue 5649

Verdict:
`holds`.
Evidence:
`doc/agent/triage-labels.md:6-41` still renders the role mapping as an HTML `<table>`,
line 44 still reads "use the corresponding label string from this table.",
and line 46 still reads "Edit the right-hand column to match whatever vocabulary you actually use.";
rule `MD5` in `AGENTS.md` forbids tables.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The label strings match the tracker and the table breaks a Markdown rule without misleading anyone.

### Issue 5650

Verdict:
`holds`.
Evidence:
`doc/agent/self-review.md:1` still reads "# Agent Self-Review Is Not Independent Review",
and `doc/agent/triage-labels.md:1` still reads "# Triage Labels";
rule `MD6` in `AGENTS.md` requires sentence case.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Heading capitalization is style and no reader is misled.

### Issue 5651

Verdict:
`holds`.
Evidence:
`doc/agent/understanding.md:5` is 123 characters and reads:
"“Graceful fallback” and “parallel batch” caused incorrect designs
when their meanings were assumed rather than established.";
line 89 is 121 characters and reads:
"This practice does not create `CONTEXT.md` or a separate vocabulary authority
that can overrule the current code or user."
The issue's cited line 62 moved to line 89.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Two lines exceed the 120-character wrap rule and the prose still reads correctly.

### Issue 5657

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/HANDOVER.peak-sweep-optimization.md:56-57` still reads:
"Opus carries `R128_TRACK_GAIN`;
FLAC and MP3 carry ReplayGain tags that often include `REPLAYGAIN_TRACK_PEAK`",
while line 163 reads "The files carry NO ReplayGain/R128 tags (ffprobe confirmed across Opus,
FLAC,
MP3),"
with no in-place note reconciling them.
The issue's cited lines 66 and 67 moved to 56 and 57.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The Device and library facts section states tags exist which the same document's later measurement proves absent,
so a reader acting on the facts section follows a false instruction.

### Issue 5658

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakMeasurer.kt:111` still reads:
"track NATIVELY with symphonia/libopus via `NativeBridge.nativeMeasureTruePeak`",
lines 121-122 name `measureTrackPeak` and `measureTruePeakBlocking`,
and lines 223-235 document a `measureTrackPeak` function;
the declared entry points are `warmTrack` at line 244 and `warmTrackBlocking` at line 270,
which calls `nativeWarmTrack`.
`NativeBridge.kt` declares no `nativeMeasureTruePeak` external,
while its summary at line 26 still lists it.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader wiring a sweep caller from the comments calls functions that do not exist
instead of `warmTrack` and its fingerprint.

### Issue 5659

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SafTreeSource.kt:99-102`
still describes the import as the "`BatchEmitGate` CLASS" emitting "another sorted-so-far batch",
lines 386-392 describe `BatchEmitGate(LIBRARY_BATCH_SIZE)` with a comparator,
and lines 995-997 say `gate.nextBatch(tracks)` "returns a sorted-so-far `List<Track>?`".
Line 410 constructs `LibraryDeltaGate(LIBRARY_BATCH_SIZE)`,
line 1015 emits through `emitLibraryBatchIfReady`,
and lines 329-332 say batches are "in the order found and NOT sorted".
`MediaStoreSource.kt:267` carries the same `BatchEmitGate` What block.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the comments reconstructs sorted-so-far batches and the `BatchEmitGate` constructor
the current gate and emit helper no longer use.

### Issue 5660

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/Pagination.kt:12-14`
still says root tracks group by "the 26 English letters A-Z (case-insensitive),
plus a single `#` catch-all ... non-English letters",
line 201 says "one of the 26 English letters",
and line 245 says "Everything that is not a plain English letter lands on `#`",
while line 193 folds through `foldedLatinInitial(initial)` and line 217 branches on `letter != null`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the comments expects an accented initial on the `#` page
while the code puts it on its base letter page.

### Issue 5661

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TemplateEditorState.kt:435-436`
still carries two consecutive Why lines for `insertCall`:
"Outside a formula the call is wrapped in dollar signs,
or it would show as literal text."
then "A call written outside a formula would show as literal text,
so the editor adds the delimiters itself."
The issue's cited lines 424 and 425 moved to 435 and 436.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The duplicate rationale is comment wording and no code,
path or instruction is wrong.

### Issue 5662

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/HANDOVER.peak-sweep-optimization.md:124` records:
"`lint:rust` task added to the android-app `mise.toml`"
and line 225 records "`lint:rust` task added and passing (65c54476e);",
with no in-place note.
`package/music-player/android-app/mise.toml` defines no `lint:rust` task
(its tasks are `build:native`,
`build`,
`build:release`,
`notices`,
`install`,
`run:release`,
`test:unit`,
`test:instrumented:build`,
`test:instrumented`,
`test:instrumented:device`,
`lint`,
`lint:detekt`,
`format:clippy`,
`lint:clippy` and `clean`),
and root `mise.toml:1122` says the root linter "replaces the per-package lint:rust tasks".
The issue's cited lines 131 and 259 moved to 124 and 225.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the handover runs a task that no longer exists and gets a no-such-task error.

### Issue 5666

Verdict:
`holds`.
Evidence:
`package/linter/monochromatic-lint-closure/tests/ui/known_gaps.rs:4` still reads:
"`allowed` and the golden output shrinks.
Cases D0 and D3c are controls without a wrapper effect."
The file holds one control at line 19 named `control_unwrapped_generic_parameter`,
and a `git grep` for `D0` or `D3c` over the package finds only that header line.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The header names case labels that do not exist,
so a reader following it looks for controls the file does not have.

### Issue 5669

Verdict:
`no longer holds`.
Evidence:
Commit `9bd54516b0` rewrote the repository URL.
`package/mutation-test/cli-cargo-mutants/package.json:34` now reads:
`"url": "https://github.com/Aquaticats/Monochromatic.git",`,
matching `git remote get-url origin` (`https://github.com/Aquaticats/Monochromatic`).
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The manifest URL now names the real org and matches the remote.

### Issue 5677

Verdict:
`holds`.
Evidence:
`package/hyperscript/core` still carries the suppressions with only an inline rationale:
`src/css/values.constructors.ts:8` carries:
`// oxlint-disable typescript/no-unsafe-type-assertion` with the rationale:
"all constructors cast template literal strings to branded CssValue type",
and `src/css/properties.ts:75` carries:
`/* oxlint-disable no-restricted-syntax/no-optional-escape -- external-boundary mirror`
of csstype's PropertiesHyphen optional-property model,
where a string index signature cannot express a key-dependent value type,
and `src/dom/index.ts:95`,
`:103`,
`:149`,
`:177` and `:186` carry the others.
A search of Markdown files for those rules beside hyperscript names finds no citation,
and rule `LN3` in `AGENTS.md` requires a justified disable comment plus a `.md` doc citing the rule and value.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The code behaves correctly and only the documented suppression convention is unmet.
