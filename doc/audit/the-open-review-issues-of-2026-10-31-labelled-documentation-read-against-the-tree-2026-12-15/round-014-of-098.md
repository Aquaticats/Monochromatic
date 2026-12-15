# Round 014 of 098: twenty open documentation issues read against the tree of 2026-12-15

This file reads the twenty open `documentation` issues 2416,
2417,
2418,
2419,
2420,
2421,
2422,
2423,
2424,
2426,
2427,
2428,
2429,
2430,
2431,
2432,
2434,
2435,
2436 and 2437 of round 014 of 098 against `origin/main` `b029a30ef9` on 2026-12-15.
It records for each issue its verdict,
its evidence,
whether a real run met the state it describes,
and what is lost while it stays.
This document is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.
The issue texts were read from the export file the brief named,
and only issue 2417,
whose export line says `Comments: 2`,
was read with `gh issue view --comments`;
no other GitHub query was made.

## Counts

- Verdict:
  20 `holds`,
  0 `no longer holds`,
  0 `cannot tell`.
- Real run:
  0 `met by a run`,
  20 `a reader's observation`.
- Lost while it stays:
  10 `a wrong result`,
  5 `time`,
  5 `nothing a user meets`,
  0 `work`.

## Entries

### Issue 2416

Verdict:
`holds`.
Evidence:
`doc/audit/introduced-defect-probe-false-negatives.md:97` still reads
"and `window-gates.mjs` already does exactly that by deriving repeated phrases.".
No file named `window-gates.mjs` stands in `origin/main`,
and `git log --all -S 'window-gates.mjs'` finds only prose citations of that name,
while the handover records a scratch script at `~/temp/agent/window-gates.mjs`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document names a repo script as an existing prototype and no such file stands in the tree,
so a reader told the derivation is already written is given a file that is not there.

### Issue 2417

Verdict:
`holds`.
Evidence:
`doc/audit/introduced-defect-probe-false-negatives.md` still carries ALL-CAPS emphasis,
for example line 53 "`saurikissa` SLICE 7 IS AN IN-SCOPE FALSE NEGATIVE.",
line 60 "`lintong` IS OUT OF SCOPE BY CONSTRUCTION,",
line 105 "TWO CASES ARE TWO CASES."
and line 144 "TWO FINDINGS NOBODY HAD,".
The two comments on the issue repeat the same 2026-10-31 finding and add no later state.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The prose breaks the ALL-CAPS ban of rule `WR3` and no reader is misled.

### Issue 2418

Verdict:
`holds`.
Evidence:
`doc/audit/let.md:826` still reads
"`package/figma/to-penpot` is one such package and still holds a module-root `let uuidCounter` in `src/index.ts`.".
`git grep --line-number uuidCounter origin/main -- package/figma/to-penpot` finds nothing,
`package/figma/to-penpot/mise.toml` defines `lint` and `lint:oxlint` at lines 19 and 22,
and commit `57a374033101` (2026-06-01,
"refactor(figma-to-penpot):
split converter into modules and make it lint-clean") removed the declaration.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The audit asserts a module-root declaration and a lint-coverage gap that the tree does not have,
so a maintainer acting on it opens work for a package that already lints and holds no such `let`.

### Issue 2419

Verdict:
`holds`.
Evidence:
`doc/audit/let.md:254` still carries the pattern:
"(matched by `}\s*)\s*(\s*)`,".
That pattern has an unmatched closing parenthesis after `}\s*` and cannot compile or match anything.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader reproducing the IIFE count with the printed pattern gets a syntax error instead of matches.

### Issue 2420

Verdict:
`holds`.
Evidence:
`doc/audit/let.md:263` still cites
"`eslint/prefer-const: 'warn'` (in `package/config/oxlint/src/rule/restriction.ts:112`).",
while `package/config/oxlint/src/rule/restriction.ts:236` now holds `'eslint/prefer-const': 'warn',`
and line 112 holds another rule's comment about `no-optional-escape`.
No in-place note records the move.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader verifying the citation lands on unrelated content in the right file and must search for the setting.

### Issue 2421

Verdict:
`holds`.
Evidence:
`doc/audit/let.md:619` and `:636` still cite `src/rules/no-function-root-let.ts` and `src/rules/no-module-root-let.ts`,
while the files stand at `package/oxlint-plugin/no-restricted-syntax/src/rule/no-function-root-let.ts` and
`package/oxlint-plugin/no-restricted-syntax/src/rule/no-module-root-let.ts`,
and `package/config/oxlint/src/` holds only the singular `rule/` directory.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Both citations name `src/rules/`,
a directory that does not exist,
instead of `src/rule/`.

### Issue 2422

Verdict:
`holds`.
Evidence:
`doc/audit/let.md:836` still reads:
"- `/tmp/let-audit.txt`:",
in the appendix whose line 828 says the files are "stored under `/tmp/`".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The historical appendix records a scratch path that rule `XTD` forbids,
and it calls the files regenerable from the queries beside them,
so no reader is misled.

### Issue 2423

Verdict:
`holds`.
Evidence:
`doc/audit/let.md:507` still estimates Option B as
"~250 catches based on the typed-undefined plus accumulator-then-return pattern counts.",
while `:569` states "Touches ~150 declarations."
for the same option,
and the file never derives or reconciles the two figures.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A planner sizing Option B is given two conflicting reaches for one option and no basis to choose.

### Issue 2424

Verdict:
`holds`.
Evidence:
`doc/audit/let.md` still carries ALL-CAPS emphasis in the cited places:
line 404 "the algorithm IS mutation.",
line 492 "- Does NOT catch `let` inside `for`,",
line 635 "`return total * 2` or `return { a, b }` does NOT match."
and line 808 "NO REPORT (helper shape,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The prose breaks the ALL-CAPS ban of rule `WR3` and no reader is misled.

### Issue 2426

Verdict:
`holds`.
Evidence:
`doc/audit/line-structure-loss-when-a-replacement-ships.md` still carries ALL-CAPS lines well beyond the one a scan reported,
for example line 46 "THE TWO ARE COUNTED APART because they want opposite responses.",
line 48 "A LOST PARAGRAPH BREAK CHANGES THE DOCUMENT.",
line 134 "THREE THINGS ARE NOW MEASURED RATHER THAN ASSUMED."
and line 412 "A FAILING GROUP HIDES EVERY LATER GROUP IN THE SAME FILE.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The prose breaks the ALL-CAPS ban of rule `WR3` and no reader is misled.

### Issue 2427

Verdict:
`holds`.
Evidence:
`doc/audit/mise-keep-vs-build-own.md:155-157` still prescribes
"Solve the rust-component reconcile gap at our boundary with a small reconcile task:
a `mise.<action>.ts` that diffs declared `components` against `rustup component list --installed`".
The supersession note at line 3 is general and no in-place note at the Decision section records rule `SCR`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader seeking where the reconcile landed must search past a superseded prescription to find it in the toolchain providers behind `toolchain:sync`.

### Issue 2428

Verdict:
`holds`.
Evidence:
`doc/audit/music-player-release-build-measurements-2026-10-15.md:20` still reads
"The release APK is not minified (`isMinifyEnabled = false` in `package/music-player/android-app/app/build.gradle.kts`),"
and line 854 says "The release build is not minified,",
while `package/music-player/android-app/app/build.gradle.kts:124` now reads `isMinifyEnabled = true`
after commit `38f5c46e85` (2026-10-22,
"build(music-player-android-app):
shrink the release APK with R8 and drop the unused Turso cdylibs,
unmeasured") and no in-place note records the flip.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader re-running the logcat method on a current release build meets stripped `Log` calls after being told none are stripped.

### Issue 2429

Verdict:
`holds`.
Evidence:
`doc/audit/music-player-release-build-measurements-2026-10-15.md:1169` still reads
"`RustEngine.kt` (line 812) and `PeakSweep.kt` (line 257).",
while `TrackFingerprint.of` stands at line 862 of
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/RustEngine.kt`,
and `TrackMeasures.kt:169` and `PeakSweep.kt:257` still match.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the call site lands on the wrong line of `RustEngine.kt` and must search the file for `TrackFingerprint.of`.

### Issue 2430

Verdict:
`holds`.
Evidence:
`doc/audit/oxlint-unused-disable-directives.md:42-43` cites `package/config/oxlint/src/index.ts:40` and `:39`,
line 54 cites `configuration_schema.json:2925`,
line 60 cites `index.ts:62` and line 61 cites `mise.toml:222`,
while `package/config/oxlint/src/config-base.ts:31-32` now holds `denyWarnings: true,` and `reportUnusedDisableDirectives: 'warn',`,
`index.ts` has 62 lines ending `export default config;`,
`git grep --line-number type-aware origin/main -- mise.toml` finds nothing,
and the installed `node_modules/oxlint/configuration_schema.json:17472-17479` holds the `reportUnusedDisableDirectives` note.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
All five citations send a verifier to moved or removed text,
so the reader must search for each setting.

### Issue 2431

Verdict:
`holds`.
Evidence:
`doc/audit/oxlint-unused-disable-directives.md:155-158` still reads
"`package/config/tofu` is an OpenTofu/Terraform package with `.tf` files plus a couple of
root-level TypeScript scripts and no `mise.toml` and no `src/`.
It has no per-package lint task,
so `mise run //package/config/tofu:lint:oxlint` does nothing",
while `package/config/tofu/mise.toml` exists and defines `lint` at line 13 and `lint:oxlint` at lines 152-153,
and the scripts stand under `package/config/tofu/src/`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The audit says a per-package lint command does nothing and the package has no `mise.toml`,
`src/` or lint task,
all contradicted by the tree,
so a reader skipping that package's lint gets a wrong result.

### Issue 2432

Verdict:
`holds`.
Evidence:
`doc/audit/oxlint-unused-disable-directives.md:134` still reads
"72 of the 301 are `/* oxlint-enable ... */` lines (232 are `oxlint-disable` lines).",
and 72 plus 232 is 304 rather than 301,
while the remediation split at lines 186-191 (231,
63 and 7) sums to 301 and implies 70 flagged enables.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The same paragraph gives totals that cannot all be right,
so a reader checking the breakdown reaches a contradiction.

### Issue 2434

Verdict:
`holds`.
Evidence:
`doc/audit/music-player-truepeak-quarter-measure-answer.md:275-276` still reads
"On the branch `truepeak-quarter-answer`,"
and "in `package/music-player/truepeak-core.bench`:",
while the ref `truepeak-quarter-answer` no longer exists in `git for-each-ref`,
the branch predates the packages-to-package rename so it would hold `packages/music-player/truepeak-core.bench`,
and the `--zoom`,
`--buckets` and `--proportional` modes stand on `origin/main` at
`package/music-player/truepeak-core.bench/src/main.rs:141`,
`:147` and `:153`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Following the reproduction literally names a branch and path combination that matches no tree or existing ref.

### Issue 2435

Verdict:
`holds`.
Evidence:
`doc/audit/music-player-truepeak-quarter-measure.md:227` still states the bound
"no more than half a decibel too loud,",
while line 239 records "plus an eight-tenths-of-a-decibel margin.",
line 246 records the worst missed crest "and two and a quarter at the very worst;"
and lines 247-249 record
"and forty-three songs,
some one in a hundred,
are clipped on first hearing.",
and `doc/audit/music-player-truepeak-quarter-measure-answer.md:265` records
"worst first-play overshoot 1.14 dB above the ceiling under the decided table".
Neither document reconciles the bound with those figures or scopes it to after background warming.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stated half-decibel bound contradicts the ledger's own margin and missed-crest and clamp figures,
so a reader cannot tell whether any recorded policy meets the letter's bound.

### Issue 2436

Verdict:
`holds`.
Evidence:
`doc/audit/music-player-truepeak-quarter-measure.md:47` still writes
"it is nine hundred sixteen thousand eight hundred sixty-one seconds of sound,",
line 218 repeats the same count in words and line 241 writes:
"it hears twenty-one hundredths of all the seconds,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Exact counts are spelled in prose words against rule `WR4`,
while the values stay exact and readable,
so nobody is misled.

### Issue 2437

Verdict:
`holds`.
Evidence:
`doc/audit/pitchfork-jdx.md:44-61` enumerates the Pitchfork docs and source read and ends at line 61 "and `mise.toml`.",
while the body relies on `settings.toml` for the `proxy.auto_trust` default at line 350
and on `src/watch_files.rs` for the watch path at line 469.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader re-auditing from the Method must search the body to learn that two further source files were inspected.
