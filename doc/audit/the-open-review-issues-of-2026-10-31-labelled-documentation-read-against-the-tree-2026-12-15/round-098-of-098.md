# Round 098 of 098, documentation issues, verdicts and loss classes

This file reads the sixteen open `documentation` issues of round 098 of 098
against today's tree at `origin/main` commit `0f342f5639`.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
Every verdict rests on reading the named paths with `git show origin/main:<path>`
and `git grep` over `origin/main`,
never on a build or a test run.

## Counts

- `holds`:
  16
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 6232

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-xiept2-reading-2026-09-03.md:5` reads:
"launched 02:04 UTC on `4b5c8b438` at overlap 4 into `~/temp/agent/xiept2-rerun5-20260903`",
and `doc/planning/translation-repair-xiept2-reading-2026-09-03.md:7` reads:
"`TALLY XIEPT2 status=SETTLED` at 04:14 after 129 minutes".
The interval between 02:04 and 04:14 is 130 minutes,
and `doc/planning/translation-repair-xiept2-reading-2026-09-03.md:31` reads:
"the first thousand went in 48 minutes",
with line 32 "the launch burst left the window (02:52 to 03:04)".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The page prints an elapsed time that contradicts the two stamps printed beside it,
so a reader who subtracts the stamps for stage time gets a different figure than the page states.

### Issue 6233

Verdict:
`holds`.
Evidence:
`doc/planning/vibe-search-fetch-wiring.md:135` reads:
"- Authoritative top hit on 10 of 10 queries",
and the parenthetical on lines 136 to 144 names:
"modelcontextprotocol.io",
"docs.astral.sh `uv tool update-shell`",
"mise docs",
"cargo-nextest docs",
"`peps.python.org` PEP 779",
"the oxlint `Inline ignore comments` doc",
"the pnpm repository",
"mistral.ai",
"the typebox repository":
nine names for ten queries.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader re-checking the ten queries must search outside the record for the unrecorded tenth winner,
which the rest of the benchmark cannot give.

### Issue 6234

Verdict:
`holds`.
Evidence:
`doc/planning/unified-linter.md:237` reads:
"The differential run of 2026-10-05 measured 1,215 findings in `.rs` files",
line 238 reads "and 207 in Markdown snippets and doc tests.",
and line 555 reads "8.
Fix the 905 snippet findings,".
Nothing between them says the 905 counts a larger rule set or a later run.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader planning the snippet debt must read the whole record to reconcile two figures for one quantity
before deciding which to plan against.

### Issue 6238

Verdict:
`holds`.
Evidence:
`package/ide/app/tests/wrap_rows/row_map_and_pages.rs:143` reads:
"/// A table for a million lines answers a position in a handful of lookups and copies in microseconds.",
and the body of `a_million_lines_stay_cheap` from line 145 asserts only values:
line 156 `assert!(copy == map)`,
line 157 `assert_eq!(map.code_top(2000), 2000.0 * CODE_ROW + 2.0 * 2.0 * CODE_ROW)`,
line 159 `assert_eq!(place.line, 777_000)`,
and line 160 `assert_eq!(map.rows_of(777_000), 3)`;
no assertion measures a bound.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusts the doc comment as a check on lookup and copy cost,
while a regression that made a lookup walk the table would still pass the test.

### Issue 6239

Verdict:
`holds`.
Evidence:
`package/ide/app/bin/inspect-server-watches.ts:11` reads:
"SERVER_WATCH_BEFORE_BINARY names an older ide-language-inspect build to measure as",
and line 12 reads:
`// "before" (case rust-before, which only opens, waits, and closes, since older builds know fewer steps).`,
while lines 184 to 187 add two cases when the variable is set:
line 185 `{ name: 'rust-before', ... }` and line 186 `{ name: 'typescript-before', ... }`,
and line 34 sets `beforeSeconds = Number(process.env.SERVER_WATCH_BEFORE_SECONDS ?? '150')`,
used at line 252 as `{ label: 'load', do: 'sleep', milliseconds: beforeSeconds * 1000 }`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader budgeting a before run from the header plans one case while the script runs two,
the second on the large TypeScript project with a 150 s wait.

### Issue 6240

Verdict:
`holds`.
Evidence:
`package/ide/app/README.md:3899` reads:
"`inspect:source-guards` removes each rule in a disposable copy and checks that its named test fails:",
and the list at `package/ide/app/README.md:3933` and line 3934 names
"`minimap-picture-origin`" and "`minimap-origin-whole-rows`".
`git grep` over `origin/main` finds both names only in `package/ide/app/README.md`;
the picture cases in `package/ide/app/bin/inspect-source-guards.ts` are
`minimap-picture-waits-for-frame` at line 1308 and `minimap-picture-asks-when-idle` at line 1317.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who tries to run either named case finds no case of that name,
and the page's claim that each origin rule has a guard-removal control is unbacked.

### Issue 6241

Verdict:
`holds`.
Evidence:
`package/ide/app/README.md:5363` reads:
"The coverage thresholds that keep the checks from passing without wrapping",
line 5364 reads:
"(more than 100 wrapped lines and a token wider than a row) hold at width 600 only,",
while `package/ide/app/tests/wrap/real_source_sweep.rs:193` defines `COVERAGE_AT_900`
with line 194 `wrapped_lines_over: 100`,
and `every_row_of_real_source_fits_width_900_at_scale_1` at line 252 uses it.
Only `token_excuse_exercised: true` is unique to width 600 at line 187.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who relaxes or removes the width 900 threshold on the strength of that sentence
drops a coverage check the suite still runs.

### Issue 6243

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/PlayerThemeTest.kt:102` reads:
`/** Confirms the chosen-row icon circle pair (secondary on the selected fill) holds 3:1 for a UI part. */`,
and the only assertion at line 109 reads
`dev.monochromatic.musicplayer.core.contrastRatio(set.primary, set.secondaryContainer) >= 4.5,`,
while `package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/core/FocusRingContrastTest.kt:28`
sets `private const val RING_MINIMUM_RATIO: Double = 3.0`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stated pair,
role and bound all differ from the assertion,
so a reader cannot tell whether 3:1 or 4.5:1 is the requirement,
and the case can fail a palette that meets the 3:1 the comment states.

### Issue 6247

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/text_size.rs:28` reads:
"at 32 px a track title still fits the 72 px row pitch with its caption (see the layout checks in",
and line 29 reads "`ui_text_size_tests.rs`).".
No file of that name exists under `package/music-player/desktop-app/src`;
the package holds `text_size_tests.rs` and `ui_text_size_window_tests.rs`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment names a file that is not in the tree,
so a reader sent there to find the check that justifies the 32 px limit finds nothing.

### Issue 6251

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/Cargo.toml:240` reads:
`# Headless UI regression tests (src/ui_binding_tests.rs). ElementHandle locates the`.
`git ls-tree` over `origin/main` holds no `ui_binding_tests.rs`;
the ElementHandle tests sit in the `ui_*_tests.rs` files beside their modules
and `doc/troubleshooting/slint-init-layout-geometry.md:12` records that
`ui_binding_tests.rs` left the tree on 2026-10-11 in `f36cef6b43`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment sends a reader to a source file that is not there
and attaches the reason for the pinned testing backend to a deleted path.

### Issue 6252

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/README.md:264` and line 265 list the symphonia codecs:
"ADPCM,"
and "AIFF.",
and line 272 reads:
"Per-codec decode is covered by one test each over the committed `fixture/` tones.".
`package/music-player/desktop-app/src/decode_tests.rs` holds eight decode tests,
for WAV,
FLAC,
MP3,
Ogg Vorbis,
Opus,
the offset-Opus seek,
AAC and ALAC,
and `package/music-player/desktop-app/fixture/` holds seven tones plus `offset.opus`,
none for ADPCM or AIFF.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The page claims fixture test coverage that does not exist for two codecs it names as handled,
so a reader relying on the claim believes those paths are tested.

### Issue 6254

Verdict:
`holds`.
Evidence:
`package/terminal/app/README.md:191` opens "## Layout",
and the bullets from line 193 to line 226 list `src/lib.rs`,
`src/scroll.rs`,
`src/render.rs`,
`src/engine.rs`,
`src/input.rs`,
`src/pty.rs`,
`src/stderr_filter.rs`,
`src/demo.rs`,
`src/launcher.rs` and `src/main.rs`,
with no entry for `src/error.rs`.
`package/terminal/app/src/lib.rs:43` declares `pub mod error;`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the Layout to find where `TerminalError` lives must open the module root
instead of finding the module in the list.

### Issue 6255

Verdict:
`holds`.
Evidence:
`package/test-fixture/oxlint-stylistic/src/invalid/autofix-repro.ts:1` reads:
`// Repro 1: argument-per-line on call with bracket in callee`,
and line 2 reads:
`// Expected bug: findDelimiter('open') finds [ instead of (`,
with two further `findDelimiter` comments at lines 7 and 14.
`git grep` over `origin/main` finds `autofix-repro` nowhere outside the file itself,
and `findDelimiter` nowhere under `package/oxlint-plugin/stylistic`.
The plugin unit test names its autofix fixtures one by one,
`fixable.ts` at `package/oxlint-plugin/stylistic/src/oxlint-stylistic.unit.test.ts:1221` among them.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The file is a fixture no test consumes and no document points to,
so its stale comments about a removed helper mislead no user and change no result.

### Issue 6256

Verdict:
`holds`.
Evidence:
`package/test-fixture/oxlint-stylistic/README.md:18` ends the valid bullet
"and conforming operator grouping",
line 30 ends the invalid bullet "and autofix convergence cases",
and `git show origin/main:package/test-fixture/oxlint-stylistic/README.md | grep -i indent` finds no line.
Three fixtures are named for it:
`src/valid/indentation.ts`,
`src/invalid/indentation.ts` and `src/invalid/indentation-mixed.ts`.
Lines 32 and 33 describe the configs only as:
`The default fixture config selects never mode.`
and `Dedicated configs select always and verify that omitted or unsupported modes are rejected.`,
naming neither the six `.oxlintrc.*.fixture.json` files nor the `lint-fixture` task
at `package/test-fixture/oxlint-stylistic/mise.toml:14`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must open the package to learn that indentation is one of the covered rules
and how the dedicated configs are run.

### Issue 6257

Verdict:
`holds`.
Evidence:
`package/test-fixture/oxlint-test-import/` holds no `tsconfig.json`
(`git ls-tree -r --name-only origin/main package/test-fixture/oxlint-test-import`),
while the sibling `package/test-fixture/oxlint-no-restricted-syntax/` holds one.
`package/test-fixture/oxlint-test-import/mise.toml:1` records why `lint:oxlint` is omitted
and line 6 why `lint:types` is omitted,
and nothing in the file or the package names type configuration.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The package's lint and type tasks are already omitted with recorded reasons,
so the absent tsconfig changes no result and misleads no reader about behaviour.

### Issue 6258

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-runs-6-and-7-read.md:19` reads:
"a text the reading would prefer to BOTH lanes.",
line 70 reads:
"Every SHIPPED consolidation in this run is one long line per paragraph while both lane texts are semantically wrapped.",
line 492 reads "## Run 7 scored,
and the deletion it did NOT repeat",
line 515 reads "Run 8 does NOT bound it either,",
and line 534 reads "Run 8 therefore replays PRE-WIDENING slices,";
the same ALL-CAPS emphasis stands at many further lines,
including 259 "WHAT WAS WRONG.",
283 "THE CAUSE,",
558 and 559 `WHAT CHANGED BETWEEN THEM IS THE DECISION,` and `NOT THE JUDGEMENT.`,
and 657 and 658 "NOT evidence".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The text breaks rule `WR3` on emphasis,
and the meaning of every sentence is still clear to its reader.
