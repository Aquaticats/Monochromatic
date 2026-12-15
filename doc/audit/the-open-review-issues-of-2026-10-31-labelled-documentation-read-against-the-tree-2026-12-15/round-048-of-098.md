# Round 048 of 098 open documentation issues, read against `origin/main`

Unapproved and non-final.
This file records the verdict,
evidence,
run status and lost class of the 20 `documentation` issues of round 048 of 098,
as read on 2026-12-15 against `origin/main` at `6c9b1fce7c`.
A Pi run on the project's writer wrote it,
and nobody has checked it.
Each verdict states what the tree holds at `origin/main`;
each lost class is the one the owner closes on,
chosen as the larger cost where two fit.
Measurements the entries cite are in `keep/` beside this file:
`unit-test-files-origin-main.txt`,
`setTimeout-unit-files-origin-main.txt` and `useFakeTimers-unit-files-origin-main.txt`.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 3981

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/rust/Cargo.toml:44` still reads "# `audio` feature is off by default and pulls api-level-26 (the app targets 35).",
while `package/music-player/android-app/app/build.gradle.kts:88` reads "targetSdk = 37",
and line 74 reads "compileSdk = 37".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment names a target level five below the app's,
so a reader reasoning about API-gated behavior from it uses the wrong level.

### Issue 3982

Verdict:
`holds`.
Evidence:
`package/test-harness/core-sandbox/src/sinon-named-exports.d.ts:1` still reads "// `@types/sinon` 22.0.1 publishes an `index.d.mts` that only default-exports",
and lines 5-6 read `// invisible to named imports; add them as the test harness names more.`,
while `pnpm-workspace.yaml:105` pins `'@types/sinon': '>=22.0.2'`,
the installed 22.0.2 `index.d.mts` exports `createSandbox` (line 26),
`match` (line 27),
`SinonMatcher` (line 54),
`SinonSandbox` (line 58),
`SinonSpy` (line 63) and `SinonStub` (line 68),
and `doc/troubleshooting/sinon-types-esm-named-imports.md:1` still reads "# `@types/sinon` 22.0.1 `index.d.mts` breaks named `sinon` imports for ESM TypeScript consumers".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A maintainer following the maintenance instruction re-declares names upstream already exports and checks a premise that is stale.

### Issue 3984

Verdict:
`holds`.
Evidence:
`package/mutation-test/cli/src/engine/operator/chain-method.ts:20` reads `Method name swap pairs, mirroring Stryker's MethodExpression table.`,
and lines 38-39 read `Method names whose whole call collapses to its receiver, mirroring Stryker's MethodExpression removal list.`;
the table at lines 22-35 has twelve swaps and none of the date setters,
the set at lines 41-49 has seven removals and no `charAt`,
and `package/mutation-test/cli/README.md` names no method.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The two "mirroring" claims lead a reader auditing parity to believe the lists complete and to miss the absent operators.

### Issue 3991

Verdict:
`holds`.
Evidence:
the module header at `package/dependency-catalog/cli-cube/src/deck-geometries.ts:8` reads "Three geometries:",
lines 15-16 name `{@link coneGeometry}` and tell the reader to rotate via `getOrientation` to align the cone with the axes,
and the file exports `sphereGeometry` (line 165),
`octahedronGeometry` (line 325),
`coneGeometryX` (line 334),
`coneGeometryY` (line 344) and `coneGeometryZ` (line 354),
with no `coneGeometry`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The doc link names an absent export and the text instructs a rotation the pre-rotated cones no longer need.

### Issue 3993

Verdict:
`holds`.
Evidence:
the module-header example at `package/dependency-catalog/cli-cube/src/deck-layers.ts:26` reads "const shaft = buildAxisShaftLayer({ bounds });",
while the signature at lines 242-250 takes both `bounds` and `chrome` (line 248 `readonly chrome: ChromeColors;`),
and the function's own example at lines 236-239 passes both.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the example gets a call that does not type-check.

### Issue 3994

Verdict:
`holds`.
Evidence:
`package/dependency-catalog/cli-cube/src/deck-textures.ts:348` reads `Octahedron variant: paints the name once inside the face triangle`,
while the octahedron branch paints upright (line 500) then rotated 180 (line 508),
and its comment at lines 496-497 reads `regardless of how the texture` and `winds up oriented on the sphere.`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A maintainer of the octahedron layout must read the code to learn the stamp count and which mesh the comment describes.

### Issue 3995

Verdict:
`holds`.
Evidence:
`package/hyperscript/core/README.md:26` reads "Both entry points expose the same named exports:"
and its table lists only `hHtml`,
`hCss`,
`hDom` and `hXml`,
while `package/hyperscript/core/src/index.ts:69-70` also exports `escapeHtml` and `VOID_ELEMENTS`;
the Color section at `README.md:143-146` lists only `cssOklch` and `cssColorFn`,
and Reference at lines 148-154 omits `cssRandom`,
both exported at `package/hyperscript/core/src/css/index.ts:90,92`;
`README.md:256` still reads "Type errors fire on the leaf literal (`$({ rule: 'x', decls: { foo: 'bar' } })`)".
The two catalog omissions were confirmed by reading;
the type-error claim was not re-probed.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader cannot find two exported names in the export table or the catalog and may rely on a type error the documented example does not show.

### Issue 3996

Verdict:
`holds`.
Evidence:
`doc/planning/test-harness-execution-architecture.md:82` reads "17 default-run unit files call `setTimeout`,",
line 83 reads "and two default-run files install fake timers,",
line 484 reads "heavy for 1081 files;",
and line 529 reads "rewrites authoring for 1081 files and 137 consumers;";
on `origin/main`,
`git grep --line-number setTimeout origin/main -- '*.unit.test.ts'` names 131 distinct unit test files,
`useFakeTimers` names 16,
and `git ls-tree -r --name-only origin/main` lists 3871 `*.unit.test.ts` files.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader sizing the migration from the document must recount the tree before any figure can be trusted.

### Issue 3997

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-runs-6-and-7-read.md:72` reads "`wrapReplacementText` is called from exactly two places,",
and lines 77-78 read "Nothing in production is wrong today,"
and "because consolidation is not wired.";
on `origin/main` seven non-test calls stand across six files:
`package/translation-repair/assembly/src/repair-wrap.ts:126`,
`package/translation-repair/translate-lane/src/translate-wrap.ts:122`,
`package/translation-repair/consolidate/src/consolidate-wrap.ts:193` and `:332`,
`package/translation-repair/consolidate/src/consolidation-polish-round.ts:358`,
`package/translation-repair/translate-floor/src/wording-key.ts:131` and
`package/translation-repair/corpus-pass/src/corpus-run/pass-consistency-carry-candidates.ts:201`,
and `consolidate-wrap.ts` is imported by `consolidate-settle-gate.ts:23`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The passage says only two call sites exist and that production ships no unwrapped consolidation,
and both statements are false today.

### Issue 3998

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-runs-6-and-7-read.md:531` still reads "every one of them written on 2026-08-20 between 17:34 and 19:29.",
with no later note:
the issue's recorded 2026-10-31 measurement puts `pairfix-20260820/attempts.json` at 17:03:18 -0400.
The two replay folders named at line 530 have expired from `~/temp/agent` and do not exist today,
so the mtime was not re-measured.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the replay window must re-measure the artifacts or search the record to learn the real span.

### Issue 3999

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-settled-artifact-consumers-and-what-would-ship.md:64` reads "and `repair-record.ts:351` is its only writer.",
line 102 reads "`probe-telemetry-report.ts:120` prints it and `score-probe.ts:180` sums it,",
line 183 reads "`comparison[].verdict` is `SliceLaneVerdict` from `lane-comparison.ts:39`,",
and line 253 reads "`score-probe.ts:147` already carries the idea the port needs.";
today `package/translation-repair/assembly/src/repair-record.ts:351` reads "&& outcome.changed",
`package/translation-repair/probe/src/corpus-run/probe-telemetry-report.ts` prints the figure at lines 128-129,
`package/translation-repair/probe/src/corpus-run/score-probe.ts` carries no shipped-records or `refinedIssueIds` code and says at lines 10-11 that it is `Wiring only` and that `the report itself is score-probe-run.ts`,
and `package/translation-repair/lane-contest/src/lane-comparison.ts:42` exports `SliceLaneVerdict`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following each cite must search the moved code for the text it names.

### Issue 4000

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-settled-artifact-consumers-and-what-would-ship.md:34` reads "THE PATH MOVED,",
line 381 ends "since the instrument was built for output that has no BEFORE text.",
and line 607 reads "It was computed AFTER `writeFileAtomic`,";
all three are prose ALL CAPS,
against rule `WR3`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The capitals are emphasis style and mislead no reader about behaviour.

### Issue 4001

Verdict:
`holds`.
Evidence:
`doc/planning/translation-pipeline-redesign.md:3` reads "Written 2026-08-13 for `#70`.",
while commit `f6f22fa963` added the file at 2026-08-12T22:23:19-04:00,
and the doc's own section at line 475 carries "Added 2026-08-12,"
at line 477.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader dating the proposal must check git history or the internal stamp to correct the header.

### Issue 4002

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-calibration-driver-2026-09-11.md:42` reads "That final round appends the exported `RECOVERY_NUDGE`.",
while the export today is `RECOVERY_NUDGES` at `package/translation-repair/stage/src/recovery-nudge.ts:98`,
no singular `RECOVERY_NUDGE` export exists,
and the doc records only the move of `stage-quorum.ts` at line 39.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader searching for `RECOVERY_NUDGE` must work out which current export the sentence meant.

### Issue 4003

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-carena-reading-2026-09-02.md:188` reads "Tracked as task 26:"
with no ledger named,
while `doc/audit/translation-repair-continuous-repair-invariant.md:5` reads "This audit closes task 26 at code and scripted-integration level.",
`doc/planning/translation-repair-archive-evidence-design-2026-09-10.md:3` reads "Task 26 designs the generic implementation after the successful",
and `doc/handover/translation-repair-handover-2026-08-29.md:263` also uses the number.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the bare number must search several records to learn which task 26 the page means.

### Issue 4004

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-corpus-overlap-measurement.md:179` still reads "- TALLY status and wall milliseconds;"
with the token unbackticked,
while sibling records put it in a code span,
as `doc/planning/translation-repair-entry-time-to-complete.md:18` does with "through terminal `TALLY`".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The token reads as emphasis rather than code,
and its meaning stays clear.

### Issue 4005

Verdict:
`no longer holds`.
Evidence:
`.github/workflows/push-checks.yml:718`,
`:746` and `:771` each give `run: node package/fs-id/core/src/host-evidence.ts`,
in jobs `fs-id-linux` (`ubuntu-latest`),
`fs-id-macos` (`macos-latest`) and `fs-id-windows` (`windows-latest`);
commit `23344eba5e` moved those checks into this workflow from `.github/workflows/fs-id.yml`,
which already ran the same command on the three runners at the issue's date.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The README claim that cross-platform CI exercises the script matches the workflow today and misleads nobody.

### Issue 4008

Verdict:
`holds`.
Evidence:
`doc/audit/flagged-slice-replacement-rate.md:108-110` reads "which needs a human and is what `relocation-sheet.md` asks:",
"30 items,"
and "15 flagged against 15 unflagged controls,",
with no revision note,
while `doc/handover/two-lane-outcome-vocabulary.md:200` records "The generator overwrites `relocation-sheet.md` wholesale,"
and lines 205-206 name the current `~/translation-repair-runs-flagged-20260818/relocation-sheet.md` as "items 8 to 21";
that folder no longer exists on this machine,
so the 21-item sheet was not re-read today.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must find the graded-v1 sheet or the handover note to learn which items the audit meant.

### Issue 4009

Verdict:
`holds`.
Evidence:
`doc/audit/generalize-ssg-plan.md:114` and `:175` still cite `src/templates/head.ts` and line 180 cites `src/styles/tokens.ts:120-121`,
and lines 40 and 65 cite `doc/planning/module-i18n-compose.md:1104` and `:322-328`;
today the files are `package/ssg/aquati.cat/src/template/head.ts` and `package/ssg/aquati.cat/src/style/tokens.ts`,
the quoted line sits at `doc/planning/module-i18n-compose.md:1346` and the locale example near line 512,
and the two moved-notes at the audit's top name only package moves.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following each path and line cite must search the tree for the moved file or quote.

### Issue 4010

Verdict:
`holds`.
Evidence:
`doc/audit/git-usage.2026-06-05.md:42` reads `### 1. 71 commits live on exactly one disk`,
line 64 reads `### 2. The branch graveyard`,
line 125 reads `### 3. Commit message bodies get mangled into one line`,
and lines 267-273 head "## Do these four things" and list all three with no resolution note;
today `git rev-list --left-right --count origin/main...main` prints `0	0`,
no remote branch matches `refactor(vitest)` or `_reserve`,
and `git log --format=%s -2000 | grep -c '\\n'` prints 0 against 3 over full history.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the closing list re-checks or repeats actions already done.
