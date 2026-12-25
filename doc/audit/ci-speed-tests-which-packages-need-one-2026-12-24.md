# Speed tests: which packages need one, and what is there already

A record of 2026-12-24,
kept as the investigating agent wrote it.
Written by a Pi run on the writer pool,
asked for by the Claude Code session "CI setup coverage and rule enforcement".
Nothing in it is decided.
What is done about it stands in
[the CI defect register](../handover/ci-defects-and-the-work-that-fixes-them.md).
Files it names under `keep/` are gone.

## How 249 packages could get the speed tests rule HFM asks for

Investigation only:
no repository file was changed and no workflow was started.
Evidence files sit beside the report in `~/temp/agent/ci-investigate-speed-tests-scratch/keep/`:
`report.md` (this text),
`classification.json` (the sort of every package),
`package-lists.md` (the same list in Markdown),
`pkg_meta.tsv` (folder,
languages,
task count,
bin/main marker,
README first line),
`counts.txt` (counts from the audit evidence file),
`nospeed249.txt`,
and `async-prompt-speed-runs.txt` (GitHub run list and SPEED lines).

Notation:
**confirmed** means I read the file or ran the command and cite it.
**inferred** means a judgement I could not settle by reading a record.

## 0. Correction to the count before answering anything

Confirmed:
the evidence file `doc/audit/ci-package-and-job-counts-of-2026-12-24.evidence.json` lists 309 package folders,
and 249 carry `speed` in `kindsOfTestsNotFound` (counted in `counts.txt`;
`doc/handover/ci-defects-and-the-work-that-fixes-them.md:189` quotes the same 249).
The sentence "263 packages need tests" at `doc/handover/ci-defects-and-the-work-that-fixes-them.md:179` cannot be reproduced from the evidence file:
277 entries have `testTasks > 0`,
and 51 of those have an empty `kindsOfTestsNotFound`.
I did not find the script that produced 263.

Confirmed:
the 249 is already stale for eight packages.
The audit counted "at about 16:52 -05:00" (`doc/audit/ci-package-and-job-counts-of-2026-12-24.md:11`),
and at 17:29 to 17:30 -05:00 the eight plugin packages listed in answer 1 gained a ratio-asserting speed test (`git log` of `package/claude-code-plugin/*/src/committed-hook-bundle.unit.test.ts`,
e.g. commit `4b733186772` at `2026-12-24T17:30:08-05:00`).
So at least 8 of the 249 are no longer without one.

Confirmed:
the `kindsOfTestsFound` list is a text guess,
as the audit itself warns (`doc/audit/ci-package-and-job-counts-of-2026-12-24.md:19-20`).
Of the 21 packages it marks as having a speed test,
only a few have something a reader would call one:
`package/async-prompt/cli`;
`package/music-player/android-app`;
`package/git-policy/cli` (a by-hand `native.perf` measure with bounds);
and the `.bench` sidecars.
`package/music-player/desktop-app` is not even in the 21,
though it has asserting scale tests (`src/scale_tests.rs`,
`src/search_scale_tests.rs`).
The rest matched the word "speed" or "benchmark" in prose:
`package/agent-harness-shared/model-selection` ranks models by a speed heuristic (`README.md:95-100`);
`package/oxlint-plugin/no-restricted-syntax` holds a `.benchmark.html` documentation page;
`package/file-manager/variant-qt` has a `bench/` folder of crash repros (`src/bench_scroll_tests.rs:1`);
`package/windows-firewall/command-app`,
`package/music-player/desktop-e2e` and `package/css/core-edit` have none.

## 1. Which speed tests exist, how they decide pass or fail, and how they hold up

I found four shapes.
Two fail a build;
two only print.

### 1a. The per-shell prompt test (fails on a ratio to the last release)

Files:
`package/async-prompt/cli/tests/how_fast_a_prompt_is.rs`,
target `//package/async-prompt/cli:test.speed` (`package/async-prompt/cli/BUILD:156-173`,
`tags=["manual"]` at `:172`),
workflow `.github/workflows/async-prompt-speed.yml`.

Confirmed:
- Times bash,
  zsh,
  fish and PowerShell in a pseudo-terminal from Enter until the next prompt waits for typing,
  and until every late prompt part is on screen (`how_fast_a_prompt_is.rs:397-451`).
- Four arms take turns:
  last release,
  this build,
  last release again,
  this build again (`:588-596`);
  the first arm changes each round and odd rounds count down (`:471-490`);
  25 counted rounds after 3 warm-up rounds (`:120`,
  `:124`).
- Verdict is the median (called middle) of each arm,
  reported as a ratio (`:511-530`,
  `:554-577`).
  It fails when both this-build arms over both last-release arms exceed `SLOWEST_ALLOWED_RATIO = 1.25` (`:161`,
  `:625-637`).
- The limit carries its evidence beside it:
  two shells with the same program differed by up to 4 percent in bash and zsh and up to 15 percent in fish and PowerShell over five GitHub runs;
  with the same source on both sides this build took 3 to 8 percent longer in zsh (`:143-160`).
  That is `QNB` and `LQM` done by hand.
- It carries a positive control:
  an arm whose kernel name is forced to `"0"` must come out slower than 1.25 or the test fails as blind (`:688-740`,
  assertion at `:737`).
- It is ignored in ordinary runs;
  only the dedicated workflow runs it on GitHub's runners (`:17-20`;
  `.github/workflows/async-prompt-speed.yml:26`,
  `:72-76`),
  the `TRW` rule's answer to noisy local timing (`AGENTS.md:447-449`).

History,
confirmed from `keep/async-prompt-speed-runs.txt` and the GitHub logs:
- 12 runs exist (introduced 2026-12-23T21:43 -05:00,
  commit `d0b154ce9fd`),
  7 green,
  5 red.
- None of the 5 red runs failed the ratio assertion.
  Two (`51495336895`,
  `51495543820`) were Rust compile errors.
  Three (`51494033973`,
  `51494276239`,
  `51496534839`) panicked in the screen fixture with `timed out waiting for every late part` (`package/async-prompt/cli/tests/screen_reading_fixtures/mod.rs:2182`),
  because the baseline release's fish or bash never painted a late part.
  The fix was in the fixture (commit `11f158bcc1a`),
  not the threshold.
- So in one day:
  no failure without cause in the ratio itself,
  and it has not yet caught an outside slowdown.
  It was built after a real slowdown (`:7-13`:
  alpha.9 to alpha.11 painted each late part half a second late while every functional test passed).
  That it can see one is on record in run `51496534839`:
  last-release late parts had middle 2030.9 ms,
  this-build 18.8 ms,
  ratio 0.009.
  The newest green run `51504287345` printed ratio 1.023 (bash),
  1.038 (fish) and a positive control of 26.746 for `nothing-known` against `do_select`.

### 1b. Hook answer time against a Node hook that does nothing (fails on a ratio, in ordinary unit tests)

Files:
`package/claude-code-plugin/source/src/running-committed-hooks-in-tests/answer-time-against-a-hook-that-does-nothing.ts`,
called from eight `committed-hook-bundle.unit.test.ts` files.

Confirmed:
- Runs the plugin's committed bundle as its manifest starts it,
  in a disposable home (`hook-fixture-with-its-own-home.ts`,
  `command-the-manifest-runs.ts`,
  `hook-process-run.ts`).
- Takes 5 turns (`:31`,
  `:110-126`);
  each round runs a Node hook that only reads stdin and writes `{}` first,
  then the hook under test (`:37-42`,
  `:112-126`).
  Compares the fastest of each side (`:139-145`) and logs the ratio (`:147-153`).
- Each caller sets its own threshold,
  2x the highest measured ratio over 7 runs on 2026-12-24,
  including one with other test files running beside it and one through the Pants task:
  `bash-output-filter` 4 (`committed-hook-bundle.unit.test.ts:39-43`),
  `claude-spawn` 6 (`:55-59`),
  `correction-reminder` 3 (`:33-37`),
  `cost-dismissal` 3 (`:46-50`),
  `guardrail` 7 (`:34-38`),
  `prompt-time` 4 (`:41-45`),
  `session-start-housekeeping` 6 (`:61`),
  `terminal-title` 4 (`:46`).
  Measured ranges across them:
  0.85 to 3.04.

History,
confirmed:
written today 17:29 to 17:30 -05:00,
so no failure and no caught slowdown exist yet.
Confirmed limit:
these tests sit in each package's `test.unit` target (e.g. `package/claude-code-plugin/bash-output-filter/BUILD:179-182`,
which runs the root unit-test discovery),
and the push-checks catalogue has no entry that runs them;
its `plugin-bundles` check only builds and compares bundles (`package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts:474-499`).
So today they fail only when someone runs the package's test task.

How it holds up on a busy machine (inferred from the code):
comparing the fastest of 5 is robust to a busy moment,
but the control always runs before the hook in every round (`:110-126`),
whereas `how_fast_a_prompt_is.rs` alternates the order;
and the thresholds are wide (3 to 7) because a process start dominates a hook that does almost nothing.

### 1c. The Android cost and speed tests (fail on a ratio and a budget, inside ordinary unit tests)

- `package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/PackedTracksBuildSpeedTest.kt`:
  today's way and the packed way take turns for 100 rounds at the small library and 3 at the sort (`:39`,
  `:118`);
  the best round of each counts;
  the packed side may stand at most `SMALL_NOISE_PERCENT = 50` percent over today's (`:33`,
  `:128`);
  the doc comment records the measured spread (2.8 to 3.7 ms today,
  3.4 to 3.8 ms packed) and the regression before it (17 ms).
  `PackedTracksCostTest.kt` asserts a find-advantage ratio of 2 (`:122`) and bytes per track.
- `package/music-player/desktop-app/src/scale_tests.rs:1-20`,
  `search_scale_tests.rs:140-147`,
  `refresh_scale_tests.rs:1-10`,
  `ui_picker_cost_tests.rs:290`:
  debug and release bars that fail when a stage grows with the library instead of the page (`scale_tests.rs:64-95`,
  bars at `:71-90`).

History:
I read no CI runs for these.
Inferred:
they run in the debug suite,
so their bars are wide (`VIEW_BAR_DEBUG` 2000 ms at `scale_tests.rs:95`;
150 microseconds per row in debug at `:84`).

### 1d. Bench and measurement sidecars (print numbers, never fail on a slowdown)

Confirmed:
- `.bench` sidecars:
  `css/core-edit.bench` (`README.md:1-14`;
  its `bench` target runs mitata);
  `jsonc-edit/core-ts.bench` (`src/parse.bench.ts:189` prints ops/s;
  its `test.unit` checks input builders);
  `jsonc-edit/core-rust.bench`;
  `forbidden-strings/core.bench` (`README.md:25-46`:
  `run` prints lines/s and MB/s,
  `test` pins kernels);
  `music-player/truepeak-core.bench` (evaluation and search,
  not a timing gate);
  `git-policy/cli.bench` (`README.md:1-20`:
  a latency measure whose tests compare recorded fixture numbers exactly;
  `latency_statistics.rs:284-632` holds median,
  p95,
  MAD and paired-round maths).
- 61 Rust tests are `#[ignore]`d with a reason such as "a measurement,
  not a control" (rg over `package` for `#[ignore = ".*(measur|timing|slow|speed|perf)`),
  for example `package/music-player/desktop-app/src/values_of_tracks_tests.rs:398-411`,
  `package/ide/app/src/native/refresh_latency_tests.rs:1-6`,
  and most of `package/git-policy/cli/src/**/*_measurement_tests.rs`.
- `package/git-policy/cli/BUILD:889-894` target `native.perf` runs the measure binary with 30 samples and a bounds verdict (`package/git-policy/cli.bench/src/latency_verdict.rs:1-6`),
  by hand only.

### 1e. What the `interleav|taking turns|ratio` grep found

Confirmed:
run as written it matches about 700 files,
because `ratio` occurs inside ordinary test names and WCAG contrast ratios (e.g. `package/syllable-break-demo/app/src/styles.unit.test.ts:22-27`).
Narrowed to `interleav` and `taking turns`,
it finds the tests above plus interleaved-input tests that have nothing to do with timing (e.g. `package/forbidden-strings/core/src/dfa/batch_tests.rs`).
The only real turn-taking speed tests are `how_fast_a_prompt_is.rs` and `package/music-player/desktop-app/src/values_of_tracks_tests.rs:398-403` (ignored,
print only),
plus the recorded timing tests in `git-policy/cli.bench`.

### 1f. Which shape holds up on a shared, busy machine

Confirmed by the records above:
- Strongest is 1a:
  alternating direction of the arms,
  median of 25 rounds,
  measured spread beside the threshold,
  a positive control,
  runs on a CI runner (`AGENTS.md:447-449`).
- 1b is sound in shape (ratio to a same-machine control,
  fastest of turns,
  measured basis beside the threshold) but has never failed and is not run by CI.
- 1c is sound but wide in debug builds.
- 1d cannot catch anything,
  by design.

## 2. The sort of the 249 packages

Sorts,
as asked:
A command a person waits for;
B a hook;
C a function over large input;
D a window's first picture;
E a library whose callers are timed already;
F nothing at all.
Every one of the 249 is in exactly one sort (`keep/classification.json`;
counts sum to 249).

### Counts per sort

- A,
  command a person waits for:
  53
- B,
  hook or on-call process:
  41
- C,
  function over large input:
  21
- D,
  window's or page's first picture:
  17
- E,
  library whose cost is its caller's:
  89
- F,
  nothing at all to time:
  28

The packages of each sort are listed in full in the appendix below.

### How I assigned a package

Confirmed basis:
each package's `README.md` first description,
whether it ships a bin (`package.json` `bin` or `src/main.rs`,
in `keep/pkg_meta.tsv`),
and its file names.
Inferred:
the borderline choices.

- **A** is a shipped command whose start and answer a person or a check waits for.
  Includes the wrapper in front of every command (`environment/launcher`,
  `cargo-shadow/cli`,
  `pnpm-shadow/cli`),
  build-time generators (`ssg/aquati.cat`,
  `music-player/readme-gallery`),
  and long-running commands a person starts and watches (`mutation-test/cli`,
  `mvm/cli`,
  `vmsync/cli`).
- **B** is code that runs in front of an agent call,
  a prompt or a keystroke:
  every Claude Code,
  Pi and DSH plugin,
  the MCP servers,
  `before-enter/cli` (runs on every Enter in the shell),
  `codex-plugin/bash-limit`,
  `kwin/key-helper` (sees key events),
  and `claude-code-plugin/source` (the runtime every plugin imports).
  The eight Claude Code plugins already carrying 1b are in this sort;
  the rest have none.
- **C** is a function whose cost grows with the input:
  parsers and editors (`figma/kiwi`,
  `figma/to-penpot`,
  `toml-edit/core`,
  `xml-edit/core-rust`,
  `zip-writer/core`),
  scanners and linters (`forbidden-strings/cli`,
  `linter/monochromatic-lint`,
  `linter/kotlin`,
  `linter/monochromatic-lint-closure`),
  text helpers over whole tool outputs (`agent-harness-shared/text-scan`,
  `agent-harness-shared/truncate`,
  `claude-code-plugin/session-transcript`),
  and the music indexer `music-player/search-core`.
- **D** is an app or page whose first drawn picture a person waits for:
  `terminal/app`,
  `file-manager/app` and its three variants,
  `music-player/desktop-app`,
  the single-page generators (`doodle-widget/app`,
  `syllable-break-demo/app`,
  `wc/app`),
  the web apps (`done/app`,
  `rss/app`),
  `windows-firewall/pop-up-app`,
  the design pages (`music-player/design`),
  `electron-infra/app-counter`.
- **E** is a library,
  helper,
  daemon or test tool whose cost only appears inside a caller:
  the shared tiny cores (`array-at/core`,
  `caught-value/core`,
  `or-throw/core`,
  `fs-path/core`, ...),
  the eight `upstream-fork/*` packages,
  the provider listings,
  the dependency shims (`pnpm-override/shim-readable-stream`,
  `pnpm-override/shim-ungap-structured-clone`),
  the test tooling (`test-harness/core-expect`,
  `pi-shared/extension-verification`,
  `imitated-storage/core`),
  and the background daemons (`claude-cpu-cap/daemon`,
  `hardware-error/watch`).
  Confirmed caveat:
  for most of E the caller is *not* timed yet.
- **F** has nothing to time,
  with a reason per package:
  types only (`claude-code-plugin/hook-type`,
  `llm/llm-type`,
  `ownership-marker/foreign-borrowed`);
  configuration or data (`config/cosign`,
  `config/dotfiles`,
  `config/dprint`,
  `config/oxlint`,
  `config/pnpr`,
  `config/rolldown`,
  `config/tofu`,
  `config/typescript`,
  `cachyos-image/core`,
  `intellij-plugin/islands-black`,
  `typeface/aquaticat`,
  `advisor/reviewer-prompt`,
  `claude-code-plugin/research-agent`);
  no code or abandoned (`claude-code-plugin/verbose-tool-output` holds only `WONTFIX.md`;
  `learning/rust`;
  `pi-plugin/auto-mode` exports nothing;
  `pi-plugin/cost-dismissal` registers no handlers per `README.md:3-4`;
  `mutation-test/cli.fixture`);
  stubs and error fixtures (`pnpm-override/stub-silent`,
  `pnpm-override/stub-throwing`,
  `pnpm-override/shim-katex`,
  `runtime-error/bun`,
  `search-fetch/dsh-plugin`);
  deployed network workers whose time is R2,
  Cloudflare and the wire (`cloudflare-worker/rand`,
  `config/lfs-r2-worker`);
  and a containerised test matrix (`dependency-catalog/cli-tighten.matrix`).

## 3. The cheapest test that would catch a real slowdown, per sort

What the rules demand,
confirmed (`AGENTS.md`):
a ratio to a control timed in turns (`TVC` `:442-443`,
`TRW` `:447-449`);
the run-to-run spread measured before a threshold is set (`QNB` `:435-437`);
a shipped limit that cites a measurement (`LQM` `:1636-1638`);
a test that makes purposeful waiting happen and times it (`FBW` `:1662-1663`);
and on this host counts of opens,
stats,
reads and fsyncs rather than a time because enterprise SSDs hide disk cost (`DSK` `:457-459`).

### A. A command a person waits for (53)

In order of preference:
1. **Count the operations when that is what costs**:
   start the built command on a fixture and count files opened,
   child processes started and reads,
   through a counting fake or `strace --summary`.
   Precedents:
   `package/linter/monochromatic-lint/src/run_check_cost_tests.rs:1-12` counts parses,
   text scans and extractions instead of timing,
   with counters in `src/counted_work.rs:1-10`;
   `package/music-player/desktop-app/src/looking_for_the_saved_drive_tests.rs:57-62`,
   `:169`,
   `:353` counts identity questions,
   mount listings and searches;
   `package/ide/app/bin/strace-summary.ts` already parses `strace` summary rows.
   Right for disk-blind costs (`DSK`):
   `environment/launcher`,
   `cargo-shadow/cli`,
   `pnpm-shadow/cli`,
   `fy/cli`,
   `backup-path/cli`,
   `fs-id/cli`,
   `env-local-json/core`.
2. **A ratio to the last release,
   timed in turns**,
   where the cost is code time:
   the shape of `how_fast_a_prompt_is.rs`.
   Correct for `dependency-catalog/cli-tighten`,
   `git-clone-size/cli`,
   `wg/cli-allowedips`,
   `rgffplay/cli`,
   `page-weight/cli`,
   `ssg/aquati.cat`.
3. **A ratio to a control within one run** where no last release exists:
   the command against `node -e ''` of the same runtime,
   or the same command over two fixture sizes.
   Inferred:
   for long-running commands (`mutation-test/cli`,
   `mvm/cli`,
   `vmsync/cli`,
   `chromapm/cli`,
   `vm-builder/cli`,
   `repository-move/cli`,
   `search-shadow/cli`,
   `terminal-recording/*`) a live timing test is not worth its cost;
   the cheap reaching test is a count of processes started and files read,
   with a by-hand ratio for the one a person waits on most.

### B. Hook or on-call process (41)

Cheapest test:
the existing `timeAgainstDoingNothing` shape (ratio to a no-op Node hook,
fastest of 5 turns,
threshold with the measured range beside it) for every Node plugin,
with the turn order alternated each round as `how_fast_a_prompt_is.rs:471-490` does so the control does not always run first.
- For the 8 Claude Code plugins that have it:
  nothing to write;
  the gap is that no CI check runs it.
- For the other Pi and DSH plugins:
  the harness does not exist (they have `pi-shared/extension-verification` and the fake Pi host,
  not a process-time helper).
  Cheapest first test:
  a ratio over a fake host call,
  or a process-start ratio for the ones that are processes (`pi-plugin/statusline`,
  `terminal-title`,
  `guardrail`,
  `bash-poke`,
  `pi-plugin/spawn`).
- For `before-enter/cli`,
  `codex-plugin/bash-limit`,
  `kwin/key-helper`:
  a ratio against a stand-in program timed in turns,
  because the person feels the wait on every Enter or key.
- For the MCP servers (`advisor/claude-code-mcp`,
  `mcp/mvm`,
  `search-fetch/mcp`):
  one stdio request timed against a stub MCP server that answers `{}`;
  ratio,
  threshold from measured spread.

### C. Function over large input (21)

Cheapest test,
also fitting `RG2` (one linear pass):
- **Two sizes,
  one run,
  ratio**:
  `measureTwoSizeRatio` and `expectLinearTimeGrowth` already exist at `package/test-harness/core-expect/src/two-size-ratio.ts:384` and `:646` (`README.md:17-52`:
  thread CPU clock by default so another process cannot stretch one arm;
  alternating rounds;
  trimmed paired ratio;
  nine rounds;
  measured one-pass 1.80 to 2.31 against quadratic 3.31 to 4.62 on this host).
  It has no caller outside its own test yet.
  Right for `advisor/evidence-size`,
  `agent-harness-shared/text-scan`,
  `agent-harness-shared/truncate`,
  `claude-code-plugin/session-transcript`,
  `css/cli`,
  `toml-edit/core`,
  `xml-edit/core-rust`,
  `zip-writer/core`,
  `figma/kiwi`,
  `figma/to-penpot`,
  `oxlint-plugin/prefer-readonly-parameter-type`,
  `dependent-version-bump-check/core-rust`,
  `file-read-ahead/core-rust`,
  `file-enforcer/core-rust`.
- **Counts of work** where the cost is disk or parsing,
  as `run_check_cost_tests.rs:1-12` does:
  `linter/monochromatic-lint`,
  `linter/kotlin`,
  `linter/monochromatic-lint-closure`,
  `forbidden-strings/cli`,
  `music-player/search-core`.
- Inferred:
  each test needs an input that reaches the path;
  `two-size-ratio.ts`'s README (`:21-27`) says the caller owns the exposing shape,
  so it lands beside a test that shows the path runs.

### D. Window's or page's first picture (17)

Cheapest test:
time from starting the built app to a named first-frame marker,
against the same count of frames for a stand-in window,
or operation counts where disk dominates.
Precedents:
`package/music-player/desktop-app/src/scale_tests.rs` measures first and middle page view of a million-track library with debug and release bars (`:64-95`);
`package/ide/app/src/native/refresh_latency_tests.rs:1-90` measures write-to-tree-row time with a deterministic write schedule;
`package/electron-infra/app-counter/src/wayland-boundary-test.ts` already starts the built Electron app in the nested compositor.
Inferred:
`terminal/app` and `file-manager/app` already have launch tests in work (`doc/audit/ci-review-of-2026-12-24-which-missing-tests-are-real.md:50-76`),
so the first-picture timing belongs in that test,
not a second one.

### E. Library whose cost is its caller's (89)

Cheapest test:
none of its own;
the caller's test from A,
B,
C or D is the test,
and the library's name goes in that test's comment.
Confirmed:
only a handful of the 89 have a caller with a speed test today (`agent-harness-shared/terminal-title`,
`config-file`,
`current-time-context`,
`agent-spawn`,
`claude-code-plugin/source`,
and the 8 plugin bundles' runtime plus `agent-harness-shared/shell-command-analyzer`-adjacent hooks).
Inferred:
for the rest the caller is a package in A,
B,
C or D that still has no test,
so they are covered in the caller's piece.
Exception worth its own test:
`pnpm-override/shim-ungap-structured-clone` replaces `structuredClone` for the whole workspace,
so one ratio test (shim against `structuredClone` in turns) covers every caller.

### F. Nothing at all (28)

Reason,
not a test;
reasons are per package in answer 2.
Inferred:
the honest edit is to record the exemption where the other written exemptions live (`doc/audit/ci-review-of-2026-12-24-which-missing-tests-are-real.md`,
"Nothing to test (written exemptions)"),
not to add a placeholder speed test;
`HFM` (`AGENTS.md:1658-1659`) says "everything we build has automatic tests of how fast it is",
and a package with no runtime or a network-bound worker has no speed of ours to test.

## 4. Which shared helper is missing, and what is already there

Confirmed,
what exists:
- **Ratio of two sizes and linear growth,
  TypeScript**:
  `package/test-harness/core-expect/src/two-size-ratio.ts` (`measureTwoSizeRatio` `:384`,
  `expectLinearTimeGrowth` `:646`,
  exported at `src/index.ts:16-17`).
  Thread CPU clock by default,
  alternating rounds,
  trimmed paired ratio,
  spread cited at `README.md:38-45`.
  No callers outside its own test.
- **Turn-taking ratio against a control process,
  TypeScript**:
  `timeAgainstDoingNothing` at `package/claude-code-plugin/source/src/running-committed-hooks-in-tests/answer-time-against-a-hook-that-does-nothing.ts:77`,
  with its process runner and manifest reader beside it (`index.ts:19-42`).
  Fixed 5 rounds,
  minimum of each side,
  control always first,
  no threshold inside (callers set it).
- **Turn-taking ratio against a last release,
  Rust**:
  `take_turns` (`:467`),
  `middle` (`:511`) and `ratio` (`:554`) are private functions inside `package/async-prompt/cli/tests/how_fast_a_prompt_is.rs`;
  nothing else can import them.
  Positive-control pattern at `:688-740`.
- **Latency statistics and bounds verdict,
  Rust**:
  `package/git-policy/cli.bench/src/latency_statistics.rs` (median,
  p95,
  MAD,
  paired rounds,
  paired deltas) and `latency_verdict.rs:1-6` (fail on a bound).
  Private to that bench binary.
- **Work counters instead of time,
  Rust**:
  `package/linter/monochromatic-lint/src/counted_work.rs:1-10` (thread-local counters for parses,
  scans,
  extractions,
  bytes),
  copied per module rather than shared.
- **Syscall counting**:
  `package/ide/app/bin/strace-summary.ts` parses `strace --summary-only` rows;
  `package/git-policy/cli.bench/src/measure_git_git.rs:338-406` builds `strace` arguments.

Missing,
confirmed by the absence above:
1. **A cross-vendor turn-based ratio helper for two programs or two hooks** (old vs new,
   or hook vs no-op control) with alternating arm order per round,
   median as the statistic,
   the measured spread printed beside the ratio,
   a positive-control arm,
   and the threshold carried by the caller as `LQM` asks.
   Today `timeAgainstDoingNothing` has no alternation and no threshold,
   and the Rust version is trapped in one package's test file.
2. **A shared operation-count helper for `DSK`**:
   no package starts a command and returns counts of opens,
   stats,
   reads or child process starts through one API.
   The two precedents (`counted_work.rs`,
   the drive counting fake) are hand-written per package,
   and `strace-summary.ts` reads rows without such a wrapper.

Natural homes per `UTL` (reuse before writing a helper) and `XPK` (a useful piece becomes its own package as you work there):
- TypeScript:
  extend `package/test-harness/core-expect` with the process-turn ratio helper (it already owns the timing assertion and its measured basis);
  `timeAgainstDoingNothing` would be its first caller.
- Rust:
  the `take_turns`/`middle`/`ratio` trio needs a test-support crate.
  The repository has `package/starting-and-watching-programs/core-rust` for process handling and `package/git-policy/cli.bench` for statistics,
  but neither is a general timing crate today.
  Inferred:
  a new `package/speed-test/core-rust` (or moving `git-policy/cli.bench`'s statistics into their own crate) is needed before the Rust commands in sort A can get cheap ratio tests.
- The operation-count helper has no owner;
  inferred home is beside `strace-summary.ts` in a test-support package,
  or `package/test-container/core` for the container side.

## 5. The order to do it in, as pieces one writer finishes within an hour

First the ones a person feels,
and first the smallest set that turns a written test into a CI failure.

1. **Wire the eight existing hook speed tests into a push check** (one hour,
   no new test code).
   Confirmed:
   `package/claude-code-plugin/*/src/committed-hook-bundle.unit.test.ts` exist and sit in each `test.unit` (`bash-output-filter/BUILD:179-182`);
   the push-checks catalogue has no entry for them (`ci-push-checks-catalogue.data.ts:474-499` only builds bundles).
   One catalogue entry or one `plugin-bundles` step turns 8 packages from "wrote a test" into "CI catches a slowdown".
   No measurement needed.
2. **`before-enter/cli` and `kwin/key-helper`** (in front of every Enter or key press):
   one ratio test each against a stand-in program in turns,
   threshold from the spread printed beside it (`LQM`).
   `before-enter/cli` is Rust,
   so write it against `git-policy/cli.bench`'s statistics or wait for piece 6.
3. **The six hooks that dominate an agent's latency and have no time test yet**:
   `pi-plugin/guardrail`,
   `pi-plugin/statusline`,
   `pi-plugin/terminal-title`,
   `dsh-plugin/cost-dismissal`,
   `codex-plugin/bash-limit`,
   `mcp/mvm`.
   Each is one test file in the 1b shape (copy from `bash-output-filter/src/committed-hook-bundle.unit.test.ts:213-234`),
   threshold measured the same day and cited beside it.
4. **Fix the two weaknesses in the shared hook helper** at `package/claude-code-plugin/source/src/running-committed-hooks-in-tests/answer-time-against-a-hook-that-does-nothing.ts`:
   alternate the arm order per round (`:110-126`) and take the threshold as an argument so the eight callers stop repeating the comparison.
   One file,
   verified by the 8 existing tests.
5. **The `DSK` operation-count helper plus its first three callers**:
   `environment/launcher`,
   `cargo-shadow/cli`,
   `pnpm-shadow/cli` (each sits in front of every command a person runs here),
   counting child processes and files opened.
   Precedents:
   `run_check_cost_tests.rs:1-12` and `ide/app/bin/strace-summary.ts`.
6. **Give `take_turns`/`ratio` a home and move `how_fast_a_prompt_is.rs` onto it**:
   one Rust test-support crate with its own tests,
   the prompt test unchanged in behaviour.
   This unlocks every Rust command in sort A and the Rust hooks in sort B.
7. **The large-input group (sort C) using `expectLinearTimeGrowth`**,
   starting with the ones whose input is everyday-sized and whose old cost is written down:
   `linter/monochromatic-lint` (add a speed test that cites `run_check_cost_tests.rs:1-12`),
   `forbidden-strings/cli` (its bench exists and prints;
   turn one row into a bound),
   `css/cli` (the review at `doc/audit/ci-review-of-2026-12-24-which-missing-tests-are-real.md:132-145` already asks for a growth test for `expandCssMixins`),
   `toml-edit/core`,
   `music-player/search-core`.
   One package per hour.
8. **The first-picture group (sort D) inside the launch tests already in work**:
   `terminal/app` and `file-manager/app` (`doc/audit/ci-review-of-2026-12-24-which-missing-tests-are-real.md:50-76`),
   then `music-player/desktop-app` (measure the first frame against the library already built),
   then `windows-firewall/pop-up-app` (time from receiving the question to the window showing).
   Each is one assertion added to a test that already starts the window.
9. **The single HTML-page generators and web apps (rest of D)**:
   one ratio test each comparing the generated page against a fixed fixture page,
   or a count of DOM nodes built before first paint.
10. **A written exemption list for sort F** (28 packages) where the other exemptions live,
    and **a caller note for sort E** (89) naming which sorted package's test covers it,
    so the count stops being 249 and becomes a list of tests to write with reasons for the rest.

Inferred:
pieces 1 to 4 are one session each and touch one or two files;
pieces 5 and 6 are the two new helpers and are the riskiest;
pieces 7 to 9 are 20 or 30 one-hour pieces mapping one-to-one onto sorts C and D.

## What I did not get to

- I ran no test and no workflow (the brief forbids it),
  so no number here is a new measurement of my own;
  every millisecond,
  ratio and count is quoted from a file or a GitHub log.
- I did not read the CI history of the Android or desktop-app scale tests,
  so I cannot say whether they ever failed without cause or caught a slowdown.
- I did not open the 89 sort E packages one by one to name each one's caller;
  the caller is inferred from folder name and README first line only.
- I did not reproduce the "263 packages need tests" or "13 have every kind" counts from `doc/audit/ci-package-and-job-counts-of-2026-12-24.md`.
- I did not run the eight hook speed tests through Pants on this host (their thresholds were measured today on this workstation per their comments,
  but I ran nothing).
- Borderline sorts I would re-check with the owner:
  `pi-plugin/spawn` and `claude-code-plugin/source` (library versus hook),
  `windows-firewall/service-app` (command versus library),
  and the single-page generators in D versus A.

## Corrections after the 2026-12-24 sort

Added 2026-12-25T08:43:33-05:00 by Claude when writing the `HFM` check.
The sort above stays as the investigating agent wrote it.
Where the check now sees otherwise,
`speed_test_entries.json` holds the corrected entry.

- `package/config/rolldown` (sort F) has a shared speed test in its own unit tests,
  so it needs no entry.
- 45 packages the audit sorted A to E now use a shared speed-test helper and need no entry.
  They are the judged packages in those sorts absent from `speed_test_entries.json`.
- `package/music-player/asset`,
  `package/music-player/changelog`,
  `package/music-player/help` and
  `package/upstream-fork/deepmerge-ts.fuzz` are newer than the audit and are `nothing-takes-time`.
- The audit's two sidecars `package/dependency-catalog/cli-tighten.matrix` and
  `package/mutation-test/cli.fixture` are not judged packages and have no entry.
- The packages the audit sorted E whose caller has no speed test yet are `test-still-to-be-written` rather than
  `covered-by`:
  `package/agent-harness-shared/neuralwatt-listing`,
  `package/agent-harness-shared/qwen-token-plan-individual-listing`,
  `package/array-at/core`,
  `package/async-iter/core`,
  `package/claude-cpu-cap/daemon`,
  `package/dependency-catalog/core-pnpm`,
  `package/dependency-catalog/core-rust`,
  `package/dom/core`,
  `package/electron-infra/core`,
  `package/fix-packages-after-copying-a-folder/core-rust`,
  `package/fs-id/c-library`,
  `package/fs-id/core`,
  `package/function-arity/core`,
  `package/fuzz/coverage-gate`,
  `package/hardware-error/watch`,
  `package/i18n-compose/core`,
  `package/imitated-storage/core`,
  `package/kv-store/core`,
  `package/kv-store/memoize`,
  `package/observable/core`,
  `package/oxlint-plugin/stylistic`,
  `package/oxlint-plugin/test-import`,
  `package/oxlint-plugin/tsdoc`,
  `package/pi-shared/model-pool`,
  `package/pi-shared/model-review`,
  `package/pipe/core`,
  `package/pnpm-override/shim-node-domexception`,
  `package/pnpm-override/shim-proper-lockfile`,
  `package/pnpm-override/shim-readable-stream`,
  `package/pnpm-override/shim-ungap-structured-clone`,
  `package/test-container/core`,
  `package/throws/core`,
  `package/upstream-fork/conf`,
  `package/upstream-fork/make-asynchronous`,
  `package/upstream-fork/matcher`,
  `package/upstream-fork/p-map`,
  `package/upstream-fork/p-memoize`,
  `package/upstream-fork/pify`,
  `package/upstream-fork/quick-lru`,
  `package/wg/core-allowedips`,
  `package/windows-firewall/rule-core-rust`,
  `package/windows-firewall/service-messages-rust`,
  `package/windows-firewall/windows-access-rust`,
  `package/zfs/request-to-openzfs-kernel-device`.

## Appendix: the packages of each sort

### A. A command a person waits for (53)

- `package/android-exempt-unused/cli`
- `package/backup-path/cli`
- `package/browserslist/core-rust`
- `package/cargo-shadow/cli`
- `package/chromapm/cli`
- `package/config/opensnitch-ebpf-module-rebuild`
- `package/cpu-temperature/cli`
- `package/crate-release/cli`
- `package/dependency-catalog/cli-cube`
- `package/dependency-catalog/cli-tighten`
- `package/deps-update/cli`
- `package/env-local-json/core`
- `package/environment/launcher`
- `package/file-enforcer/cli`
- `package/firewall/ivpn-ipv6-rule-repair`
- `package/fs-id/cli`
- `package/fy/cli`
- `package/fy/cli-rust`
- `package/garage-file-sync/linux-client`
- `package/git-clone-size/cli`
- `package/llm/image-diff`
- `package/llm/token-count`
- `package/monorepo-task/core-exec`
- `package/monorepo-task/pants-build`
- `package/music-player/readme-gallery`
- `package/mutation-test/cli`
- `package/mutation-test/cli-cargo-mutants`
- `package/mutation-test/cli-unused-export`
- `package/mvm/cli`
- `package/nested-wayland-session/cli`
- `package/open-code-review-issue/cli`
- `package/page-weight/cli`
- `package/pi-plugin/spawn`
- `package/pi-shared/subagent-driver`
- `package/pnpm-shadow/cli`
- `package/repository-link/check`
- `package/repository-move/cli`
- `package/rgffplay/cli`
- `package/search-fetch/cli`
- `package/search-shadow/cli`
- `package/ssg/aquati.cat`
- `package/terminal-exec/cli`
- `package/terminal-recording/readme-images`
- `package/terminal-recording/recorder`
- `package/terminal-recording/windows-desktop-video`
- `package/test-harness/core-matrix`
- `package/vm-builder/cli`
- `package/vmsync/cli`
- `package/watch-restart/cli`
- `package/wg/cli-allowedips`
- `package/wg/cli-quicker`
- `package/wg/cli-quicker-exempt`
- `package/windows-firewall/service-app`

### B. A hook or on-call process (41)

- `package/advisor/claude-code-mcp`
- `package/advisor/dsh-plugin`
- `package/advisor/pi-plugin`
- `package/agent-harness-shared/agent-spawn`
- `package/agent-harness-shared/shell-command-analyzer`
- `package/before-enter/cli`
- `package/claude-code-plugin/bash-output-filter`
- `package/claude-code-plugin/claude-spawn`
- `package/claude-code-plugin/correction-reminder`
- `package/claude-code-plugin/cost-dismissal`
- `package/claude-code-plugin/guardrail`
- `package/claude-code-plugin/prompt-time`
- `package/claude-code-plugin/session-start-housekeeping`
- `package/claude-code-plugin/source`
- `package/claude-code-plugin/statusline`
- `package/claude-code-plugin/stop-reminder`
- `package/claude-code-plugin/terminal-title`
- `package/codex-plugin/bash-limit`
- `package/dsh-plugin/cost-dismissal`
- `package/dsh-plugin/neuralwatt`
- `package/dsh-plugin/qwen-token-plan-individual`
- `package/kwin/key-helper`
- `package/mcp/mvm`
- `package/pi-plugin/agent-settled-notification`
- `package/pi-plugin/ask-user-question`
- `package/pi-plugin/bash-poke`
- `package/pi-plugin/current-time-context`
- `package/pi-plugin/goal`
- `package/pi-plugin/guardrail`
- `package/pi-plugin/model-retirement`
- `package/pi-plugin/neuralwatt`
- `package/pi-plugin/openai-fast`
- `package/pi-plugin/qwen-token-plan-individual`
- `package/pi-plugin/rate-limit-fallback`
- `package/pi-plugin/refresh-before-load`
- `package/pi-plugin/statusline`
- `package/pi-plugin/terminal-title`
- `package/pi-plugin/thinking-default`
- `package/pi-plugin/vercel-token-pass`
- `package/search-fetch/mcp`
- `package/search-fetch/pi-plugin`

### C. A function over large input (21)

- `package/advisor/core`
- `package/advisor/evidence-size`
- `package/agent-harness-shared/session-discovery`
- `package/agent-harness-shared/text-scan`
- `package/agent-harness-shared/truncate`
- `package/claude-code-plugin/session-transcript`
- `package/css/cli`
- `package/dependent-version-bump-check/core-rust`
- `package/figma/kiwi`
- `package/figma/to-penpot`
- `package/file-enforcer/core-rust`
- `package/file-read-ahead/core-rust`
- `package/forbidden-strings/cli`
- `package/linter/kotlin`
- `package/linter/monochromatic-lint`
- `package/linter/monochromatic-lint-closure`
- `package/music-player/search-core`
- `package/oxlint-plugin/prefer-readonly-parameter-type`
- `package/toml-edit/core`
- `package/xml-edit/core-rust`
- `package/zip-writer/core`

### D. A window's or page's first picture (17)

- `package/browser-selector/desktop-app`
- `package/done/app`
- `package/done/variant-postcss`
- `package/doodle-widget/app`
- `package/electron-infra/app-counter`
- `package/file-manager/app`
- `package/file-manager/variant-electron`
- `package/file-manager/variant-gtk-sticky`
- `package/music-player/design`
- `package/music-player/desktop-app`
- `package/plasma/systemtray-two-rows`
- `package/rss/app`
- `package/syllable-break-demo/app`
- `package/terminal-recording/player-page`
- `package/terminal/app`
- `package/wc/app`
- `package/windows-firewall/pop-up-app`

### E. A library or helper whose cost is its caller's (89)

- `package/agent-harness-shared/config-file`
- `package/agent-harness-shared/current-time-context`
- `package/agent-harness-shared/neuralwatt-listing`
- `package/agent-harness-shared/qwen-token-plan-individual-listing`
- `package/agent-harness-shared/terminal-title`
- `package/agent-harness-shared/usage-projection`
- `package/array-at/core`
- `package/async-iter/core`
- `package/async-time/core`
- `package/catalog-specifier/core-rust`
- `package/caught-value/core`
- `package/claude-cpu-cap/daemon`
- `package/const/core`
- `package/container-limit/core`
- `package/debounced-folder-watch/core-rust`
- `package/dependency-catalog/core-native`
- `package/dependency-catalog/core-pnpm`
- `package/dependency-catalog/core-rust`
- `package/desktop-notification/core-rust`
- `package/disposable-test-folders/core-rust`
- `package/dom/core`
- `package/drive-answer/core-rust`
- `package/drive-unmount-notice/core-rust`
- `package/electron-infra/core`
- `package/fix-packages-after-copying-a-folder/core-rust`
- `package/fs-id/c-library`
- `package/fs-id/core`
- `package/fs-id/core-rust`
- `package/fs-path/core`
- `package/function-arity/core`
- `package/fuzz/coverage-gate`
- `package/git-executable/core`
- `package/hardware-error/watch`
- `package/hyperscript/core`
- `package/i18n-compose/core`
- `package/imitated-storage/core`
- `package/kv-store/core`
- `package/kv-store/memoize`
- `package/logger/core`
- `package/mcp/stdio`
- `package/mounted-volumes/core-rust`
- `package/music-player/paired-text`
- `package/music-player/sound-output-recovery`
- `package/mvm/guest-name`
- `package/named-error/core`
- `package/null-record/core`
- `package/numeric-format/core`
- `package/observable/core`
- `package/or-throw/core`
- `package/ownership-marker/foreign-borrowed`
- `package/oxlint-plugin/shared`
- `package/oxlint-plugin/stylistic`
- `package/oxlint-plugin/test-import`
- `package/oxlint-plugin/test-support`
- `package/oxlint-plugin/tsdoc`
- `package/parallel-work-within-a-budget/core-rust`
- `package/pi-shared/extension-verification`
- `package/pi-shared/model-pool`
- `package/pi-shared/model-review`
- `package/pipe/core`
- `package/pnpm-override/shim-node-domexception`
- `package/pnpm-override/shim-proper-lockfile`
- `package/pnpm-override/shim-readable-stream`
- `package/pnpm-override/shim-ungap-structured-clone`
- `package/scratch/parent`
- `package/search-fetch/core`
- `package/shell-argument/core`
- `package/starting-and-watching-programs/core-rust`
- `package/test-container/core`
- `package/test-harness/core`
- `package/test-harness/core-diagnostic`
- `package/test-harness/core-expect`
- `package/test-harness/core-sandbox`
- `package/throws/core`
- `package/trash-and-put-back/core-rust`
- `package/type-guard/core`
- `package/upstream-fork/conf`
- `package/upstream-fork/make-asynchronous`
- `package/upstream-fork/matcher`
- `package/upstream-fork/p-limit`
- `package/upstream-fork/p-map`
- `package/upstream-fork/p-memoize`
- `package/upstream-fork/pify`
- `package/upstream-fork/quick-lru`
- `package/wg/core-allowedips`
- `package/windows-firewall/rule-core-rust`
- `package/windows-firewall/service-messages-rust`
- `package/windows-firewall/windows-access-rust`
- `package/zfs/request-to-openzfs-kernel-device`

### F. Nothing at all to time (28)

- `package/advisor/reviewer-prompt`
- `package/cachyos-image/core`
- `package/claude-code-plugin/hook-type`
- `package/claude-code-plugin/research-agent`
- `package/claude-code-plugin/verbose-tool-output`
- `package/cloudflare-worker/rand`
- `package/config/cosign`
- `package/config/dotfiles`
- `package/config/dprint`
- `package/config/lfs-r2-worker`
- `package/config/oxlint`
- `package/config/pnpr`
- `package/config/rolldown`
- `package/config/tofu`
- `package/config/typescript`
- `package/dependency-catalog/cli-tighten.matrix`
- `package/intellij-plugin/islands-black`
- `package/learning/rust`
- `package/llm/llm-type`
- `package/mutation-test/cli.fixture`
- `package/pi-plugin/auto-mode`
- `package/pi-plugin/cost-dismissal`
- `package/pnpm-override/shim-katex`
- `package/pnpm-override/stub-silent`
- `package/pnpm-override/stub-throwing`
- `package/runtime-error/bun`
- `package/search-fetch/dsh-plugin`
- `package/typeface/aquaticat`
