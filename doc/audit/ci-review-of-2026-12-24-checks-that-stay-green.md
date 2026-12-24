# Push checks that can be green without having checked

A record of 2026-12-24,
kept as the reviewing agent wrote it.
Written by a Pi run on the reviewer or writer pool,
asked for by the Claude Code session "CI setup coverage and rule enforcement".
What became of each finding stands in [the CI defect register](../handover/ci-defects-and-the-work-that-fixes-them.md).
Paths under `~/temp/agent` are gone.

Audit of `.github/workflows/push-checks.yml` and `package/monorepo-task/core-exec/src/ci-push-checks*.ts` at `bd48e209779ed87155b6917fb5eb276576778788`,
2026-12-24.
Read-only;
no files changed,
no workflow started,
nothing written to GitHub.
Report,
filtered logs and probes are in `~/temp/agent/ci-audit-checks-that-stay-green-scratch/keep/`.

## Measured run evidence (2026-12-23 and 2026-12-24)

`gh run list --workflow push-checks.yml --branch main --status failure` returned 69 failed runs from 2026-12-23T00:23Z through 2026-12-24T21:23Z.
Of those,
**39 had no red job except `one status for this commit`**;
every check step sat in a job that concluded `success`.
The remaining 30 had a red job elsewhere:
27 Oxlint shard jobs,
1 heavy Linux job,
2 fs-id OS jobs,
2 semantic-bridge OS jobs,
1 closure shard job.
The 39 status-only runs failed real checks in the quick,
heavy-linux and host-evidence-linux jobs;
for example run `51248878509` names `cargo-shadow-suite, env-local-json-host, lint, plugin-bundles, pnpr-config-drift, unit-container-limit-core, unit-git-policy-cli, unit-monochromatic-lint` only in the last job's log.

## Defects, worst first

### 1. fs-id checks ignore all dependency changes outside `package/fs-id/`

- **What is wrong:**
  `fs-id-linux`,
  `fs-id-macos` and `fs-id-windows` declare `reads: ['package/fs-id/']` (`ci-push-checks-catalogue.data.ts:679-681`).
  `folderOfPattern` only treats a three-part `package/<category>/<name>` path as a graph node (`ci-push-checks-paths.ts:397-430`),
  so `package/fs-id/` gets no dependency closure (`ci-push-checks-coverage.ts:71-86`).
  The fs-id crates and host check have dependencies outside that folder:
  `package/fs-id/core-rust/Cargo.toml` has a path dependency on `package/mounted-volumes/core-rust`,
  `package/fs-id/cli/Cargo.toml` on `package/terminal-recording/recorder`,
  and `package/fs-id/core/package.json` has workspace dependencies including `package/logger/core`,
  `package/caught-value/core` and `package/config/typescript`.
- **Shown by:**
  coverage probe in `keep/measurements.md` returns `changeCount = 0` for a change to `package/mounted-volumes/core-rust/src/lib.rs` for all three fs-id checks,
  and 0 for `package/terminal-recording/recorder/src/index.ts`.
- **What it lets through:**
  a push that breaks or changes `mounted-volumes`,
  `terminal-recording/recorder` or any other fs-id dependency selects no fs-id check:
  on `main` the check is carried as `passed=<head>` (`ci-push-checks-carry.ts:67-70`),
  and the daily macOS/Windows decision uses the same coverage (`ci-push-checks-decision.ts:459-506`),
  so the day can also skip them.
  The broken dependency change gets a green push and no fs-id evidence.
- **Rule:**
  No exact `AGENTS.md` CI-coverage rule;
  this breaks the check catalogue and coverage module's own contract that a folder named in `reads` brings in every package and crate folder its manifests declare (`ci-push-checks-catalogue.data.ts` module doc,
  `ci-push-checks-coverage.ts` module doc).
  `AGENTS.md` `PKG` (tests cover every exported code path) applies to adding the control.
- **Smallest fix:**
  list the four fs-id package/crate folders explicitly in `reads` (`package/fs-id/core/`,
  `package/fs-id/cli/`,
  `package/fs-id/core-rust/`,
  `package/fs-id/c-library/`) so each closes over its own graph,
  or make `folderOfPattern`/`coveredFoldersOf` expand a two-part `package/<category>/` prefix into every package folder beneath it.
  Add a pin test with a changed `package/mounted-volumes/core-rust/src/lib.rs`.

### 2. Oxlint's decision drops the shared inputs the plan says select every check

- **What is wrong:**
  the plan's shared inputs include `.github/workflows/`,
  `.github/actions/`,
  `package/monorepo-task/` and the root configuration files (`ci-push-checks-catalogue.data.ts:95-100`),
  but the special Oxlint decision never uses `coverageOf`;
  it uses `OXLINT_SHARED_READ_PATTERNS` (`ci-push-checks-oxlint-record-state.ts:60-71`),
  which omits `.github/workflows/`,
  `.github/actions/`,
  `package/monorepo-task/` as a whole (only `oxlint-*` and `ci-push-checks-oxlint-*` files are named),
  and root files such as `package.json`,
  `bunfig.toml`,
  `clippy.toml`,
  `dprint.json`,
  `chromapm.lock.json`,
  etc. `decideOxlintCheck` then calls `selectOxlintPackages` (`ci-push-checks-oxlint-package-selection.ts:199-206, 406-442`).
- **Shown by:**
  `coverageOf` for Oxlint on `.github/workflows/push-checks.yml` or root `package.json` returns `changeCount = 1`,
  while `decideOxlintCheck` with a found `state=0` record returns `run:false, record:'always'`,
  and `carryTokenOf` writes `state=0 passed=<head>` (`ci-push-checks-carry.ts:67-70`).
  Probe output is in `keep/measurements.md`.
- **What it lets through:**
  a push that only changes a workflow,
  a composite action,
  or a root shared file never runs Oxlint and records Oxlint as passed at the new head.
  Editing the Oxlint step in `push-checks.yml` to break its invocation is therefore green for Oxlint;
  the next package push has no earlier package change to force a re-run unless a package is edited.
  Also,
  a change to `pants-task-invocation.ts` or `github-actions-step-support.ts` selects only `package/monorepo-task/core-exec` instead of every package if that package is not the only one affected.
- **Rule:**
  Breaks the plan's documented shared-input rule (`ci-push-checks-coverage.ts:38-47`,
  `catalogue.data.ts:95-100`);
  `AGENTS.md` `EC4` (never build something that cannot do what it is for) and `PKG` are the closest.
- **Smallest fix:**
  build `OXLINT_SHARED_READ_PATTERNS` from `SHARED_INPUT_PATTERNS` plus the lint-specific patterns (`oxlint.config.ts`,
  `package/config/oxlint/`,
  `package/oxlint-plugin/`,
  `package/config/typescript/`,
  and the core-exec Oxlint sources),
  exactly as the closure selection already does (`ci-push-checks-closure-package-selection.ts:41-44`).
  Add a probe for a workflow-only change.

### 3. Shared root inputs omit the pnpm hook files; a stale shared pattern also remains

- **What is wrong:**
  `ROOT_CONFIGURATION_FILES` (`ci-push-checks-catalogue.data.ts:61-85`) lists `pnpm-lock.yaml` and `pnpm-workspace.yaml` but not `.pnpmfile.mjs` or `.pnpmfile.policies.json`,
  even though `.pnpmfile.mjs` is the pnpm `readPackage` hook that rewrites dependency resolution for every install.
  It also lists `playwright.config.ts` (`line 76`),
  which is not tracked;
  the tracked files are `playwright.browser.config.ts` and `playwright.e2e.config.ts`.
- **Shown by:**
  `coverageOf` probes in `keep/measurements.md` return `changeCount = 0` for `.pnpmfile.mjs` and `.pnpmfile.policies.json` on `build-logger-core`,
  `unit-monochromatic-lint` and `lint`;
  `git ls-files` has no `playwright.config.ts`.
- **What it lets through:**
  a push that changes only pnpm dependency substitution/platform policy selects no package check;
  every non-always-run check is carried as a pass at that head,
  so a package whose install/runtime dependency was silently replaced is never built/tested by the push.
  The always-run checks run,
  but they do not exercise the affected package tests/builds.
  The stale `playwright.config.ts` entry selects nothing.
- **Rule:**
  Breaks `ci-push-checks-catalogue.data.ts:55-60`:
  "These are files,
  not folders ... a new root configuration file belongs in this list beside the checks it reaches."
  `AGENTS.md` `EL4` (usage/config audit) and `PKG` are the closest.
- **Smallest fix:**
  add `.pnpmfile.mjs` and `.pnpmfile.policies.json` (and other tracked root build inputs still used by tasks,
  such as `BUILD` and `unit_test_exempt_packages.json`) to `ROOT_CONFIGURATION_FILES`;
  remove `playwright.config.ts`;
  add a control that every literal pattern in `SHARED_INPUT_PATTERNS` exists in `git ls-files`.

### 4. Empty task lists and zero linted packages are successes and write `state=0` or a pass record

- **What is wrong:**
  three independent "selected nothing" paths return success and establish a pass:
  - `runCheckTasks` calls `taskLinesOf({text: requiredEnvironment('TASKS')})`;
    blank/whitespace input gives `tasks=[]`,
    `runTasks` returns `[]`,
    `failed.length === 0`,
    and the step exits 0 (`ci-push-checks-check-tasks.ts:84-107`,
    `ci-push-checks-task-list-logic.ts:95-140`).
    Its record step in the workflow then writes a pass at head (`push-checks.yml:844-846`,
    `871-873`,
    `904-906`,
    `1006-1008`,
    `1035-1037`,
    `1047-1049`).
    No current TASKS block is empty,
    so this is a latent "empty/comment-only list" hole rather than a live failing run.
  - `oxlintChangedPackages` treats `lintedPackages.length === 0` as pass 0 and calls `onRecord({redPackages: []})` (`ci-push-checks-oxlint-packages.ts:363-367`).
    A changed package with no `lint.oxlint` target (30 tracked package folders with `.ts` files currently have no `lint.oxlint` target,
    such as `package/chromapm/cli`,
    `package/fs-id/cli`,
    `package/file-enforcer/cli`) or a commit that deletes a package's `lint.oxlint` target makes the job print "No changed TypeScript package has a lint:oxlint task",
    write `state=0`,
    and pass;
    if the package was previously red,
    the empty red list clears that state.
  - `closureChangedPackages` has the same `folders.length === 0` branch:
    prints "No Rust package selected" and writes `state=0` and returns 0 (`ci-push-checks-closure-packages.ts:450-458`).
- **What it lets through:**
  an empty/blank TASKS value or a package losing its lint target can turn a check green and advance its record without running anything;
  a previously red Oxlint package can be cleared by an empty selection.
- **Rule:**
  `AGENTS.md` `EC4` ("Never build a feature that cannot do what it is for") and `PKG`/`TCV` (tests cover branch paths);
  the README says a package with no Pants target is named as not looked at and fails,
  while these zero-selection branches do the opposite.
- **Smallest fix:**
  fail (`throw`/non-zero) when `tasks.length === 0` in `runCheckTasks`;
  in `oxlintChangedPackages` fail when a non-empty plan selection resolves to zero lint tasks (or `packages === '*'` resolves to zero packages) and do not clear a non-empty red state on an empty selection;
  in `closureChangedPackages` fail when `packages` is non-empty and the shard has zero folders (keep the placeholder shard only for the job-skipped empty-selection case).

### 5. Only Oxlint and closure jobs have a red gate; every other check job stays green and only the last job is red

- **What is wrong:**
  check steps carry `continue-on-error: true` so the record step and later checks run,
  but the quick,
  heavy-linux,
  host-evidence-linux,
  semantic-bridge-macos/windows and fs-id-macos/windows jobs have no final gate step that fails the job on a check failure.
  Only `oxlint-packages` (`push-checks.yml:597-599`) and `closure-rust` (`665-667`) have `End this shard red ...`.
  In the quick job (`lines 432-548`) and heavy-linux/host/OS jobs (`lines 668-1149`),
  a failed check step ends as a success conclusion for the jobs API and the job stays green,
  as the README's own record-contract note explains (`package/monorepo-task/core-exec/README.md`,
  "The check's own step conclusion is not a usable record").
  The last job then reports the red.
- **Shown by:**
  the 39 status-only red runs of 2026-12-23/24 measured above,
  e.g. run `51248878509` (`lint`,
  `unit-container-limit-core`,
  `unit-git-policy-cli`,
  `cargo-shadow-suite`,
  `env-local-json-host`,
  `plugin-bundles`,
  `pnpr-config-drift`,
  `unit-monochromatic-lint` all failed in quick/heavy/host jobs that concluded `success`);
  run `51328736509`;
  run `51657487373` (`cargo-shadow-suite` and `unit-container-limit-core` failed while `heavy Linux checks` and `quick checks` concluded `success`).
  This is 39 of 69 failures in the two-day window (21 of 34 in the brief's earlier window).
- **What it costs:**
  the place a person looks first (the check's job) is green;
  finding the failing check requires opening the last job's log.
  A run whose job is red for a setup/cancel reason also gets attributed wrongly (see defect 8).
- **Rule:**
  `AGENTS.md` `VHI` (handoffs state purpose,
  changes,
  what to inspect,
  and how to respond) and `DGT` (user-facing diagnostics name the affected input and explain every valid way to fix it) are the closest;
  the README says "a red check would otherwise end a green run" and the last job compares them (`ci-push-checks-status-logic.ts:1-15`).
- **Smallest fix:**
  add one final `End this job red when a check failed` step to each job (quick,
  heavy-linux,
  host-evidence-linux,
  semantic-bridge-macos/windows,
  fs-id-macos/windows) conditioned on any planned check step outcome not `success` (or on the job's published outcome map),
  exiting 1 with the failing check id(s);
  keep `continue-on-error` so later checks and record steps still run.
  This mirrors the existing Oxlint/closure gates.

### 6. The closure-rust skip carry omits the required `state=` token, so every skipped push poisons the next

- **What is wrong:**
  `carryTokenOf` adds `state=0` for `decision.record === 'always'` only when the check id is `oxlint-packages` (`ci-push-checks-carry.ts:67-70`);
  `closure-rust` is a sharded check with a state token too,
  and `decideClosureRustCheck` rejects a record with no `state` token (`decodeClosureRecordState` returns `{present:false, reason:"its record step carries no state= token"}` in `ci-push-checks-closure-record-state.ts`).
- **Shown by:**
  simulation in `keep/measurements.md`:
  skipped closure decision -> carry token only `passed=bbbb...`;
  `recordEntriesInJobsOf` reads the mark with no state;
  next plan with no changes returns `run:true, reason:"its record step carries no state= token, so it checks every Rust package"`.
- **What it costs:**
  after any push that did not need closure-rust (docs-only pushes),
  the next push treats its record as malformed and runs all selected Rust packages instead of only changed ones.
  The skip/full-run pattern alternates,
  spending the expensive Rust toolchain/closure job on every other docs push.
- **Rule:**
  `AGENTS.md` `BG1`/`BG2` (conserve resources,
  rerun only for a failing check) and the README record contract that every closure record carries a state token.
- **Smallest fix:**
  in the `decision.record === 'always'` branch push `state=0` for `CLOSURE_RUST_CHECK_ID` as well as `OXLINT_PACKAGES_CHECK_ID` (or derive "needs state token" from one place).
  Add a record-chain case where closure-rust skips and the next plan does not run.

### 7. Any single jobs-read failure marks every unfound check unreadable, including the macOS/Windows checks that never record

- **What is wrong:**
  `tableOf` (`ci-push-checks-records-table.ts:50-62`) turns every check not in `stateOf` into `{kind:'unreadable'}` if `note.failure !== ''`,
  regardless of which run failed.
  `readRecordsOf` sets `note.failure` when any one run's jobs read fails (`ci-push-checks-records.ts` `recordsInRun`),
  even if newer runs settled other checks and even if the failed run is older.
  The macOS/Windows checks have no record on `push-main` (their record steps only run inside OS jobs,
  which never start on push;
  schedule's `recordInstructionOf` is `never`),
  so they are always "not found";
  a transient API failure on any of the 19 ancestor runs turns all six into `unreadable`.
  `decideOtherSystemOnPush` then returns `fail:true, record:'never'` (`ci-push-checks-decision.ts:399-455`),
  and status marks them `unreadable` and red.
- **What it costs:**
  a failed read was meant to fail only checks whose absence it could hide;
  this makes a transient `gh api` 5xx on a run that held no OS record fail the whole push with six "must not run blind" checks,
  even though OS checks were deliberately not selected.
  It also mislabels a check with no record (e.g. a new heavy check's first push) as a failed record read if some old run read failed.
- **Rule:**
  README record contract:
  "A run whose read fails is reported as unreadable for the checks it was still needed for,
  and the checks already found keep their record";
  `AGENTS.md` `WGH`/`FIS` (limit each fault to work it can make unsafe,
  continue independent work).
- **Smallest fix:**
  track per-run/read-scope failure (only checks still unresolved when that run read failed should become unreadable),
  or at least keep checks known to be "not needed on push-main" (other-platform checks) `absent` rather than `unreadable`;
  and do not let a failed read of an older run taint checks already answered by a newer read.
  Test with a failed jobs read of a run while other-platform checks have no record.

### 8. The last job attributes a multi-check job's failure to every check in that job

- **What is wrong:**
  `reportOf` checks `jobResultOf` against the whole job for every check in it (`ci-push-checks-status-logic.ts:346-365`,
  `jobResultOf` at 280-292).
  Quick,
  heavy-linux and host-evidence-linux each carry several checks.
  If one check fails (or a setup step fails),
  every other planned check in the same job whose own outcome is `success` is reported `failed` with "The job that carries it ended \"failure\",
  so one of its steps or shards did not carry it through",
  even though its own step passed.
  Also `THROUGH_JOB_RESULTS` includes `''` (`lines 48-52`):
  a missing job-result environment value is treated as a pass;
  the same `''` is returned by `jobResultOf` when no job answer names the check.
- **What it costs:**
  the red run's check list names passing checks as failed (a red that does not say why,
  and misdirects a fix);
  a new job whose result variable is not wired could pass its checks on outcomes alone.
- **Rule:**
  `AGENTS.md` `DGT` (diagnostics name the affected input and explain uncertainty) and `VHI`;
  `WGH`/`RSN`.
- **Smallest fix:**
  apply the job-conclusion check only to jobs that carry one check (matrix Oxlint/closure jobs,
  where one shard's output overwrites the job output) or only to checks whose own outcome is missing;
  let `failedJobs` report the job failure separately.
  Remove `''` from `THROUGH_JOB_RESULTS` (a missing job answer is not a success) and add cases for a multi-check job with one failed step and one passed check,
  and for a missing result variable.

### 9. Pull-request and merge-group runs never get a comparison base

- **What is wrong:**
  `decideRun` reads `baseCommit` only from the test-only `CI_PUSH_CHECKS_BASE` (`ci-push-checks-run.ts:574`);
  the workflow's plan step env has no `CI_PUSH_CHECKS_BASE` and no `github.event.pull_request.base.sha`/`github.event.merge_group.base_sha` expression.
  So `baseCommit === ''`,
  `requestChanged` is `NO_RANGE` (`ci-push-checks-plan.ts:182-185`),
  `evidenceOf` returns no coverage for `request`,
  and `decideRequestCheck` runs every check over the whole tree (`ci-push-checks-decision.ts:256-262`,
  reason "no comparison base was usable").
  The README says a pull request and merge group compare against the base the workflow gives them.
- **What it costs:**
  every PR and merge-group run runs the whole Linux profile and both Oxlint/closure whole selections (four Oxlint shards,
  all Rust packages) instead of only changed checks,
  even when the change is one file.
  It does not let a broken change through,
  but it burns the billed minutes this plan was built to save.
- **Rule:**
  `AGENTS.md` `BG1` (cut waste unasked;
  justify extra work by what it catches),
  `QIV` (check what inputs the generator reaches),
  and the README "plan decides request cumulative comparison" contract.
- **Smallest fix:**
  wire the base SHA into the plan step env,
  e.g. `CI_PUSH_CHECKS_BASE: ${{ github.event.pull_request.base.sha || github.event.merge_group.base_sha }}` (and/or read `GITHUB_BASE_SHA`),
  with a fallback to whole-tree when the event has no base;
  add an entry test that a PR range with a base is not whole-tree.

### 10. plugin-bundles returns green when it finds no bundles at all

- **What is wrong:**
  when `committedPluginBundlesOf` returns zero bundles,
  `checkCommittedPluginBundles` prints "No committed plugin bundle is tracked in this checkout;
  nothing to build."
  and returns `AGREEMENT_STATUS` 0 (`ci-push-checks-plugin-bundles.ts:172-181`).
  Today it finds nine bundles (verified in `keep/measurements.md`);
  if the bundle folder convention changes,
  all bundles are deleted,
  or discovery stops matching (the marker is a hardcoded `/bundle/node/` or `/dist/`),
  the check passes and its record step writes a pass at head (`push-checks.yml:520-522`).
- **What it lets through:**
  a commit that removes or relocates every plugin bundle,
  or a future plugin output path the discovery no longer matches,
  is recorded as "every committed plugin bundle matches its source" without building anything.
- **Rule:**
  `AGENTS.md` `EC4` (never build a feature that cannot do what it is for) and `PKG`/`TCV` (tests cover every branch,
  including empty selection).
- **Smallest fix:**
  treat zero discovered bundles as a failure in CI (or pin at least one expected bundle/plugin mapping from configuration);
  keep the current no-bundles message for a deliberate non-plugin repository only if the caller passes an explicit opt-out.

## Suspicions not confirmed

- **Other-system daily-only checks can lose a change if a daily run is skipped or misses its 24-hour window.**
  `decideOtherSystemOnPush` never marks a pending run or advances an anchor for macOS/Windows when something they read changed (`ci-push-checks-decision.ts:399-455`),
  and the daily schedule only compares `dayStart = now - 24h` (`ci-push-checks-run.ts` `dayMoment`).
  A change whose daily run is cancelled/replaced or whose timing crosses >24h would never be checked while the push run is green (not-needed).
  Settle it by running a scratch plan for a change followed by a skipped daily run and a later daily run,
  or by checking a real cancelled schedule run.
- **`decideOtherSystemOnPush` has a dead `unreadable` branch and a mismatch in record instruction:**
  other-platform checks never write records on push-main because their record steps live in OS jobs that do not start,
  yet `decideOtherSystemOnPush` returns `record:'always'` for absent coverage;
  `carryTokenOf` returns `''` for absent records,
  so the `always` instruction is never carried.
  Settle by reading the intended record contract or running a schedule with a seeded record.
- **`readRecordsOf` deepens history to the 100th run in the page,
  not the 19th run it may read** (`ci-push-checks-records.ts`:
  `oldest = mayRead.at(-1)` with `RUN_LIST_PAGE_SIZE=100` while `RUNS_READ_LIMIT=20`).
  This is extra fetch bytes/time only;
  settle with a shallow fixture timing run.
- **A reason containing a newline breaks `GITHUB_OUTPUT` lines** (`ci-push-checks-records-table.ts` `note.failure` can include `gh` stderr;
  `outputLinesOf` writes plain `name=value` lines without a heredoc).
  This would cause a red plan,
  not a green pass;
  settle by running a fixture with multi-line API stderr through the runner's output parser.

## Places named in the brief not reached

- I did not audit every one of the 34 catalogue checks' individual task bodies (for example `ci-push-checks-oxlint-build-needs.ts`,
  the `closure-*` install/prepare steps,
  `forbidden-strings-cli-scan.ts` scope/baseline logic,
  or the plugin-bundle build comparison details) to the same depth;
  I stopped at their entry points and the plan/records/coverage/shard/status seams named in the brief.
  I did not inspect the daily schedule run history or non-`push-checks` workflows beyond what the plan reads.
  I did not run any tests or workflows;
  all findings are from source,
  `git ls-files`,
  and read-only `gh` run/job/log reads.
