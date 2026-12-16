# Round 094 of 098: the documentation review issues read against the tree

Note 2026-12-15T19:44:05-05:00:
`package/hall-monitor/daemon` is now `package-paused/hall-monitor/daemon`
(paused 2026-11-16).

This file records the verdict,
evidence,
real-run status and user-cost class for the 20 `documentation` review issues of round 094 of 098,
read against the repository tree at `origin/main` (`0f342f5639`).
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- 18 `holds`
- 2 `no longer holds`
- 0 `cannot tell`

Total: 20.

## Entries

### Issue 6063

Verdict:
`holds`.
Evidence:
The bold-label bullets remain in the cited files.
`doc/planning/monorepo-manager-route-research/from-scratch-inputs.md:17` reads `- **Verified** means a cited file and line range (repository),`,
`:20` reads `- **Unverified** means inference,`,
and `:204` reads ``- **Source freshness is `stat` size plus `mtimeMs`,``.
`doc/planning/monorepo-manager-route-research/stack-others.md:19` reads `- **verified**:`,
`doc/planning/monorepo-manager-route-research/stack-kotlin.md:26` reads `- **Verified**:`,
`doc/planning/linter-selective-anonymous-functions.md:262` reads `- **Test sidecars:**`,
`doc/planning/file-manager.md:183` reads ``- **Slint UI layer**:``
and `doc/planning/monorepo-manager-route-research/stack-rust.md:34` reads `- **Verified** means one of:`.
A count of lines matching `^\s*[-*] \*\*` still finds 73 in `from-scratch-inputs.md`,
34 in `stack-others.md`,
5 in `stack-kotlin.md`,
8 in `linter-selective-anonymous-functions.md`,
5 in `file-manager.md` and 7 in `stack-rust.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The bold-label bullets break rule `MD6` layout only,
and the same facts remain readable without misleading anyone.

### Issue 6064

Verdict:
`holds`.
Evidence:
Two of the four pointers in `doc/planning/ide-gpu-snapshot-harness.md` remain.
`:65` reads `and then confirmed by running the code below.`,
and `:400` reads `Those reasons are below.`.
The three file-manager pointers were rewritten by commit `8634c8a98c`
and the other two ide-gpu pointers by commit `62b239ee6f`,
but these two were left untouched.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The remaining pointers break rule `WR5` wording only,
and the passages they name follow directly under the next headings,
so no fact or instruction is wrong.

### Issue 6066

Verdict:
`holds`.
Evidence:
Prose lines at 120 characters or more remain in the cited documents.
`doc/planning/music-player-production-implementation.md:53` is 120 characters and reads
`The human gave the authority (2026-10-10) to elevate to Sonnet 5.5 whenever its results show Haiku is not good enough;`,
`doc/planning/rust-dependency-catalog.md:285` is 122 characters and reads
`Dependabot has open bugs for many roots in one repo ([dependabot-core#11861][]) and for files that are both package and`,
`doc/planning/replace-prefer-readonly-parameter-types.md:41` is 120 characters and reads
`Commit `c0b403dc6` isolates the independent-process persistent-cache test from concurrently changing fixture projects.`,
and `doc/planning/monorepo-manager-route-research/stack-typescript.md:141` reads
`systemd attaches the PID through `cgroup.procs` (`src/shared/cgroup-setup.c:143-173`,` at 120 characters.
A line-length count still finds 3,
4,
9,
6 and more such lines across the cited planning documents.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The over-long lines break rule `MD1` wrapping only,
and every statement remains accurate and readable.

### Issue 6067

Verdict:
`no longer holds`.
Evidence:
Commit `8c22918dea` rewrote all four cited pointers to name their targets.
`doc/planning/music-player-production-implementation.md:40` now reads:
``as the numbered packages under the `Work packages` heading.``,
`:287` now reads:
``and three keyboard behaviours needed the decisions recorded in the `Keyboard wiring (D102) on the host` entry.``,
`:302` now reads:
``the "Final state on `main` (2026-10-11)" entry overstated what was checked.``,
and `:781` now reads:
``(see the "RELEASED `music-player-v0.1.4` on 2026-10-15" entry under `Log`):``.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The present text names each target by its heading or entry,
so no reader must search by relative position.

### Issue 6072

Verdict:
`holds`.
Evidence:
`package/hall-monitor/daemon/README.md:35` still lists `- [Bun][]:` with `runtime and bundler` at `:36`,
and its Setup section at `:57` still instructs `bun install`.
`package/hall-monitor/daemon/package.json:9-13` declares `workspace:*` and `catalog:` dependencies,
while the repository root holds `pnpm-workspace.yaml` and `pnpm-lock.yaml`,
and `package/hall-monitor/daemon/mise.toml:16` runs the app with `node src/index.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows the Setup step runs `bun install` inside a pnpm workspace
and gets a second resolution path and an untracked Bun lockfile instead of the pinned dependency set,
while the Requirements list Bun as a runtime the app does not need.

### Issue 6073

Verdict:
`no longer holds`.
Evidence:
Commit `a04f0a54c6` replaced the literal truncation sentence with the `truncation_marker` helper.
`package/ide/app/src/search_io.rs:33-35` now reads:
`fn truncation_marker(retained: usize) -> String { return format!("\nRipgrep diagnostic output was truncated after {retained} bytes."); }`,
and the test at `package/ide/app/src/search_io_tests.rs:70` now asserts
`captured.ends_with(&truncation_marker(MAX_DIAGNOSTIC_BYTES))`,
with no `65536` literal left in the message or its test.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The message now follows the constant,
so no reader is told a limit the code no longer has.

### Issue 6078

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/core/TrackMenuActionsTest.kt:33` still reads:
`// Why:      The menu must show the seven actions in exactly the order the decision lists them.`,
`:39` still reads `/** Confirms the action list follows the seven D7 actions in display order. */`,
and `:94` still says `The six actions each have one lowercase access letter`,
while the assertion at `:42-50` lists six actions and `TrackMenuAction` at `TrackMenuAction.kt:10` declares six.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The two comments state a count of seven while the tested menu has six,
so a reader who trusts them gets the wrong action count.

### Issue 6079

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/SearchPageWiringTest.kt:324` still reads:
``// What:     `@Test fun dividerIsOutlineVariantInBothSchemes()` checks the divider role.``,
while the function below it at `:333` is `fun dividerIsOutlineVariantInLight() {`
and the dark case at `:343` is `fun dividerIsOutlineVariantInDark() {` with no What line of its own.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The What line names a test that does not exist,
so a reader searching for the documented function is sent to the wrong place.

### Issue 6081

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/README.md:114` still reads:
`It also runs the Compose wiring tests described below,`,
while the heading it means stands at `:125` as `### Compose wiring tests`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The bullet breaks rule `WR5` wording only,
and the named heading sits farther down the same short section,
so no reader is misled about what the task runs.

### Issue 6083

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/BrainPlayer.kt:64` still begins
`// What:     `import android.os.Looper`. A `Looper` is the object that OWNS a`,
followed at `:66` by `import android.util.Log`,
and the comment resumes at `:67` with `//           thread's message loop (the forever-running "take next message,`,
while `import android.os.Looper` stands at `:77`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The split note is comment placement only,
and neither the Log import nor the Looper import changes behavior or meaning.

### Issue 6084

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderPickerPane.kt:174` still reads:
``// What:     `private val NAME_TARGET_MIN: Dp = 48.dp` is the minimum width and height of one folder name target.``,
`:182` is `private const val NAMES_PAGE: Int = 10`
and `:185` is `private const val RAIL_PAGE_CELLS: Int = 8`,
each preceded only by a one-line KDoc,
while the declaration the block names sits at `:188` as `private val NAME_TARGET_MIN: Dp = 48.dp`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The block sits above the wrong declarations,
but every value and behavior it describes is still correct in the file.

### Issue 6086

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-ungap-structured-clone/README.md:12` still cites:
`PHILOSOPHY.browser-support.md`,
a root filename that does not exist;
the document lives at `doc/philosophy/browser-support.md`.
Line `:30` also still cites `TROUBLESHOOTING.dependencies.md`,
which no tracked file carries.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The reader following the baseline citation is sent to a path that is not there.

### Issue 6088

Verdict:
`holds`.
Evidence:
`package/pnpm-override/stub-silent/README.md:34-37` still says shape-probing code runs without throwing,
and the README names no ESM named-import limitation;
`package/pnpm-override/stub-silent/index.cjs:16` still assigns `module.exports = new Proxy(...)`
and `package.json:6` declares `"type": "module"` with only a `default` export condition.
A real Node invocation importing `{ serialize }` from `index.cjs` failed at link time with
`SyntaxError: Named export 'serialize' not found. The requested module ... is a CommonJS module`.
Real run:
`a reader's observation`.
The Node link-time import failure confirms the documented no-throw promise breaks for named imports.
Lost while it stays:
`a wrong result`.
An ESM consumer with a named import gets a hard SyntaxError instead of the silent no-throw behavior the README promises.

### Issue 6094

Verdict:
`holds`.
Evidence:
`package/test-fixture/data-sequence/src/array.0to999.ts:67` still declares `for (let loopIndex = 0; ...)`
while `:68` still reads `*   chunks.push(array0to999.slice(i, i + 100));`,
using an undeclared `i`;
the earlier loop was renamed to `loopIndex` in commit `6ebc837617` but the slice was not.
At `:49` the comment still reads:
`* // Test all-falsy predicate (subtracts 999 to make only 999 truthy)`,
while `n - 999` makes only 999 falsy and all other values truthy.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who runs the example gets a `ReferenceError` and no chunks,
and a reader who trusts the truthiness comment asserts the opposite falsy value.

### Issue 6097

Verdict:
`holds`.
Evidence:
`package/test-fixture/toml-edit/src/valid/table-sample04-with-spaces-input.toml:3-5` still reads:
`[d.e.f] # same as [d.e.f]`,
`[g.h.i] # same as [g.h.i]`,
and `[j."ʞ".'l'] # same as [j."ʞ".'l']`,
with no whitespace inside any header;
`keys-sample06-dotted-keys-input.toml:3-4` still reads:
`fruit.color = "yellow" # same as fruit.color`,
and `fruit.flavor = "banana" # same as fruit.flavor`.
No valid TOML fixture under `package/test-fixture/toml-edit/src/valid/` has a header with whitespace inside the brackets.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The comments restate their own headers and the fixtures no longer exercise spacing,
but no reader is given a wrong instruction or result.

### Issue 6099

Verdict:
`holds`.
Evidence:
The five cited records still carry the single-s owner link:
`doc/troubleshooting/performance.logging.md:5` reads
`[Issue #130](https://github.com/Aquaticat/Monochromatic/issues/130) proposed changing function-entry`,
`doc/troubleshooting/pi-ask-user-question-startup.md:589` reads `[issue]: https://github.com/Aquaticat/Monochromatic/issues/581`,
`doc/troubleshooting/pi-goal-stale-tool-call-block.md:27` reads
`The incident that led to [issue #360](https://github.com/Aquaticat/Monochromatic/issues/360)`,
`doc/troubleshooting/pnpm-stale-node-modules-detection.md:3` reads
`Investigated for issue [#570](https://github.com/Aquaticat/Monochromatic/issues/570) (handover:`,
and `doc/troubleshooting/pnpm-update-no-save-strict-release-age.md:544` reads
`[issue-557]: https://github.com/Aquaticat/Monochromatic/issues/557`.
No move note stands beside them.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Each link names an org that does not match the remote,
so a reader following it does not reach the named issue without finding the current org.

### Issue 6106

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/bench-compile-vs-match.md:662` still reads:
`Ruleset compile parallelizes near-linearly (the same 259 rules under resharp Default in a bare rig:`,
followed at `:663-666` by `17.0 s on 1 thread,`,
`9.97 s on 2,`,
`3.24 s on 8,`,
`2.49 s on 16),`
and `:667` still concludes `so the table's cold starts are parallel numbers`.
Those figures give 43 percent efficiency at 16 threads,
not near-linear scaling.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who trusts the near-linear claim underestimates the 16-thread compile cost and gets the wrong scaling picture.

### Issue 6109

Verdict:
`holds`.
Evidence:
`package/rss/app/src/types.ts:8` still reads:
`only when it is deeply readonly. The feed, outline, and item values this`,
an opening clause with no subject after the first paragraph ends at `:6` with `Recursively marks every property and array element of `T` readonly.`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The dangling clause is a wording defect in TSDoc,
and the type declaration and example below remain accurate and usable.

### Issue 6111

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/README.md:87` still teaches:
``via `alwaysBundle: [/^@monochromatic-dev\//]`,``,
while `package/config/rolldown/src/index.node.ts:91` declares `readonly alwaysBundle: readonly string[];`
and its example at `:87` passes string glob patterns ``[\@monochromatic-dev/**, \@optique/**]``.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who copies the regex-literal form gets a type error against the glob-string API.

### Issue 6120

Verdict:
`holds`.
Evidence:
`package/music-player/design/decisions.md:868` still reads:
`### D21. Command bar: global hotkey, configurable, off by default` with no superseded marker at the entry heading,
while D47's supersession paragraph at `:1361` reads
`D21's user-facing command-bar surface is superseded by this page.`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader rebuilding from D21 alone builds a command bar that D47 rejected.
