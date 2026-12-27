# Where CI wastes runs, cache and checkout time, measured 2026-12-06

Status:
unapproved and non-final.
Written by a Claude Code session on 2026-12-06 while it questions the owner about what to fix.
No review by another vendor has read it.
Nothing here is adopted by this file;
each fix waits for the owner's answers recorded under "Answers".

## What was read

- `gh run list --limit 1000` at 2026-12-06T10:52Z:
  1000 runs from 2026-12-04T15:07:14Z to 2026-12-06T10:50:18Z,
  every one started by a `push`,
  a `schedule`,
  a `workflow_dispatch` or an issue event;
  none by a `pull_request` or a `merge_group`.
- `gh run list --workflow advisory-core.yml --limit 1000`:
  1000 runs from 2026-12-01T10:23:55Z to 2026-12-06T10:53:04Z.
- `gh api repos/{owner}/{repo}/actions/cache/usage` and the cache listing,
  both at 2026-12-06T10:52Z.
- `gh run view --json jobs` for one green run of each per-push workflow,
  and `gh run view --log-failed` for the newest failures of three of them.
- Every file in `.github/workflows/`,
  [the CI provider decision](../decision/ci-provider.md) and [the CI caching policy](../decision/ci-caching.md).

The repository is public,
so standard hosted runner minutes cost nothing
(the CI provider decision quotes GitHub's billing page).
What CI can waste here is a result that never arrives,
a slot of the twenty concurrent jobs,
the 10 GB cache cap,
and the time a person waits on a push.

## Defects found

### The advisory-core gate admits nothing

The `core` job of `advisory-core.yml` ran in none of the 1000 runs.
Corrected 2026-12-06T11:23Z:
an earlier revision of this file said it ran in two,
2026-12-04T01:20:26Z and 2026-12-04T01:21:13Z,
because those runs lasted 218 s and 191 s;
their job lists (`gh run view --json jobs`) show `advisory core` skipped in both,
and the time was the gate job waiting in its own concurrency group
(214 s against a 3 s counting step in run 47242616744).
The cause was already measured and written in
[the hosted runners proposal](github-hosted-runners-for-package-checks-and-a-guest.md),
"What a push does today,
measured":
the gate counts every run of the workflow,
including the runs it refused,
against a window of 8 a day,
so the window never empties while pushes arrive.
That proposal puts the fix to the owner as its question 1a.

The gate reads the list with `gh run list ... 2>/dev/null || echo '[]'`,
so a failed read would count as an empty history and admit;
no run in this window shows that path taken.

### About 7.5 GB of the cache can never be restored

The cache held 10,809,567,457 bytes in 19 entries against the 10 GB cap.
11 entries,
7,524,305,547 bytes,
belong to `refs/heads/build/music-player-desktop-app-the-musl-release-builds-on-the-newest-alpine-stable`.
That branch merged at `ee99e9b4dc` (2026-12-05T03:21:33-05:00),
and `gh api repos/Aquaticats/Monochromatic/branches/<that branch>` answers 404
where the same call for `main` answers 200.
A cache entry is restored only from its own ref and the default branch,
so nothing can read these entries,
and at the cap GitHub evicts the least recently used entry of any workflow,
which can be one of `main`'s 3,285,261,910 bytes.

The caching policy already says what to do,
under "Rules for the music player workflows":
"Delete the entries a feature branch wrote once the branch has merged or been dropped."
`cache-prune.yml` keeps the newest entry of each family on each ref,
and never deletes the entries of a ref that is gone,
so nothing carries that rule out.

### The Scorecard gate fails on GitHub API errors

21 of 223 Scorecard runs failed,
each in the gate step `Count recent analysis runs`,
the newest on `RequestError [HttpError]: <html>` at 2026-12-06T10:31:35Z.
The failures are single runs between green ones,
not a streak,
so they are the API's errors and not a state of the code.
The analysis itself ran 16 times in that window,
the gate's budget of 8 a day working as written.

## Measured, for the questions

### What a push starts

222 pushes to `main` in the window.
Each starts `forbidden-strings`,
`catalog-specifiers`,
`advisory-core` and `Scorecard supply-chain security`,
and path filters add others:

- `forbidden-strings`:
  221 runs,
  260 runner minutes,
  55 cancelled by a newer push.
- `git-policy-cli-fuzz`:
  67 runs,
  267 runner minutes,
  12 cancelled.
- `catalog-specifiers`:
  222 runs,
  153 runner minutes,
  30 cancelled.
- `Scorecard supply-chain security`:
  223 runs,
  119 runner minutes.
- `advisory-core`:
  222 runs,
  34 runner minutes,
  nearly all of it the gate job.

### Checkout is most of each per-push job

One green run each,
so no spread is known yet:

- `forbidden-strings` (run 47640569679):
  checkout 41 s of a 53 s job,
  with `fetch-depth: 0`.
- `catalog-specifiers` (run 47640569603):
  checkout 31 s of a 42 s job at the default depth;
  its log spends 24 s in "Fetching the repository" and then writes 35,000 files.
- `git-policy-cli-fuzz` (run 47639070337):
  checkout 42 s of a 227 s job,
  with `fetch-depth: 0`.

The tree at `HEAD` holds 35,001 files and 649,990,537 bytes (`git ls-tree -r -l HEAD`).
The largest are design question pages under `package/music-player/design/questions/` (about 20 MB each)
and evidence files under `doc/audit/` (up to 18.7 MB).

### Release workflow size

`cargo-publish.yml` is 4,254 lines with 57 jobs,
most of them per-crate copies of the same detect,
publish,
release-state,
build and release jobs.
`music-player-release.yml` is 2,863 lines.
They ran 3 and 5 times in the window.

## Not CI waste

`forbidden-strings` failed 64 times from 2026-12-04T15:12Z to 2026-12-05T00:15Z and passed 102 times after;
the failures name a finding (`rule=ncd-reserved`) in a committed document.
`git-policy-cli-fuzz` failed 39 times from 2026-12-04T15:41Z to 2026-12-05T05:21Z and passed 15 times after;
the failures are its type-check of the sidecar against the wrapper.
Each is one ended streak of a real finding:
a red `main` that was fixed,
not a check that wastes runs.

## Settled by records, adopted here with the owner's veto open

- Standard hosted runners stay
  ([the CI provider decision](../decision/ci-provider.md)).
- Per-push workflows keep `cancel-in-progress: true` (the same decision,
  "Scaling plan").
- No pnpm store cache ([the CI caching policy](../decision/ci-caching.md),
  "pnpm store").
- The dead branch entries are deleted,
  and `cache-prune.yml` gains a pass that deletes the entries of any ref that no longer exists,
  which is the caching policy's own rule carried out by the workflow that already owns pruning.

## Questions put to the owner

Round one,
asked 2026-12-06:

- Which costs count when minutes are free.
- How the advisory-core gate is fixed (the hosted runners proposal's question 1a).
- How Scorecard is triggered.
- Whether restructuring `cargo-publish.yml` is part of this work.

Checkout options wait for a spread over several runs per workflow,
measured next.

## Answers

### Round one, answered 2026-12-06T11:05:57Z

Through the question tool:

- Which costs count:
  "We have to prepare for a future where runner minutes aren't."
  Read here as:
  count runner minutes as if they were billed,
  beside the four costs the question listed.
- The advisory-core gate,
  Scorecard's trigger,
  and whether restructuring `cargo-publish.yml` is part of this work:
  "Can't answer."
  to each.
  The owner gave no reason.
  Every ranking in those three questions assumed free minutes,
  which the first answer withdrew,
  so round two re-derives them.

### What billed minutes would cost

GitHub's runner pricing page:
"GitHub rounds the minutes and partial minutes each job uses up to the nearest whole minute"
([Actions runner pricing](https://docs.github.com/en/enterprise-cloud@latest/billing/reference/actions-runner-pricing)).
GitHub's billing page gives "$0.006 USD per minute" for a standard Linux runner as its guide
([GitHub Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions)).
So a gate job that runs for 6 seconds bills a whole minute.

Billed minutes a day over the 1.82 days measured,
each run's wall time rounded up to a whole minute
(a low estimate for runs with several jobs,
and a high one for runs whose only job was skipped):

- `forbidden-strings`:
  210
- `git-policy-cli-fuzz`:
  166
- `Scorecard supply-chain security`:
  157
- `catalog-specifiers`:
  124
- `advisory-core`:
  122
- `music-player-release`:
  69 by wall time;
  its jobs run in parallel on Linux,
  macOS and Windows,
  so its billed minutes are higher and are being measured by job.

### Adopted from the stated principle, with the owner's veto open

- Scorecard runs on a daily schedule,
  on `branch_protection_rule` and on `workflow_dispatch`;
  the `push` trigger and the gate job go.
  The workflow's own comments justify only the schedule and the branch protection trigger,
  and every push now bills at least one minute for the gate.
  The repository already made the same move for CodeQL:
  "The advanced workflow batches direct-main coverage daily,
  ... and has no `push` trigger"
  ([the CodeQL run amplification record](../troubleshooting/github-codeql-protected-branch-run-amplification.md),
  "Resolution status").
- Withdrawn 2026-12-06T11:52Z,
  see "The gate read of the plan":
  `catalog-specifiers` gains a path filter on what it reads:
  every `package.json`,
  `package.json5`,
  `package.yaml` and `package.yml` (the last three are what it refuses by name),
  `pnpm-workspace.yaml`,
  `monochromatic-git-policy-cli.config.jsonc`,
  `toolchain.lock.json`,
  `.github/actions/repo-tools-setup`,
  its own workflow file and its negative control script.
  The Git wrapper already runs the same check inside every commit it makes
  (`"mono/catalog-specifiers": "error"` in `monochromatic-git-policy-cli.config.jsonc`),
  so this workflow is the backstop for commits made without it.
  7 of the 222 first-parent commits on `main` in the window touched any of them.
  This is the CI provider decision's own rule,
  "Path-filter every per-package workflow".
- Restructuring `cargo-publish.yml` becomes a separate proposal after this work,
  the narrower of the two readings.
- The per-push checkouts fetch only what each check reads.
  `actions/checkout` at the pinned v6.0.2 offers `filter` (a partial clone) and `sparse-checkout`
  (its `action.yml` at `de0fac2e4500dabe0009e67214ff5f5447ce83dd`),
  and its `fetch-depth: 0` is documented there as "all history for all branches and tags":
  1419 refs today,
  where `forbidden-strings` needs `main` alone.
  Across 8 green runs each,
  checkout took 28 to 32 s of 34 to 42 s jobs in `catalog-specifiers`
  and 33 to 49 s of 46 to 63 s jobs in `forbidden-strings`.

### Round two, asked 2026-12-06

- How soon after a push the advisory checks must report,
  against what each schedule bills.
- Whether to write a proposal for moving the largest files out of the tree.

### Round two, answered 2026-12-06T11:17:43Z

- How soon the advisory checks must report:
  "You can do better than every one of these options."
  The four options were points on one line between freshness and billed minutes;
  round three brings options off that line.
- Branch proof runs of a release:
  "Touched only (Recommended)":
  a proof run builds only the platforms the change touches,
  and the release from `main` still builds every platform.
- A proposal to move the largest files out of the tree:
  "Not now (Recommended)".
- A rule in `AGENTS.md` about asking the owner in outcomes:
  "Don't".

### What round three rests on, measured 2026-12-06T11:24Z

- The Git wrapper already runs two of the per-push checks inside every commit it makes:
  `"security/forbidden-strings"` and `"mono/catalog-specifiers"`,
  both at `"error"`
  (`monochromatic-git-policy-cli.config.jsonc`).
- On this machine,
  `file-enforcer check --outputs committed` took 1.04 s,
  0.67 s and 0.75 s,
  and `monochromatic-lint` on two Markdown files took 0.03 s,
  0.02 s and 0.01 s and printed real findings,
  each run in its own capped scope.
- The advisory profile on a runner spends most of its time compiling two Rust tools from source:
  `Build fast subset` took 360 s and 377 s in runs 46257259129 and 46258168787,
  of which `forbidden-strings/cli` took 123 s and 128 s and the linter 236 s and 247 s
  ([the hosted runners proposal](github-hosted-runners-for-package-checks-and-a-guest.md),
  "What the 2026-11-29 runs measured").
  The fast subsets are fixed task lists,
  run whatever a push changed.
- 105 of the 222 first-parent commits in the window touched only `doc/` or Markdown files;
  111 touched something under `package/` other than Markdown;
  4 touched the toolchain plan or lock,
  5 a `Cargo.toml`,
  a `Cargo.lock` or `rust-catalog.toml`,
  and 2 a `package.json` or a pnpm root file.
- A tested path scope program already exists:
  `package/toml-edit/core.fuzz/src/ci-scope.ts`,
  which `git-policy-cli-fuzz.yml` reuses and which fails closed
  ([the toml-edit CI scope decision](../decision/toml-edit-ci-scope.md)).
- GitHub's hardening guide:
  "self-hosted runners should almost never be used for public repositories on GitHub,
  because any user can open pull requests against the repository and compromise the environment"
  ([Secure use reference](https://docs.github.com/en/actions/reference/security/secure-use#hardening-for-self-hosted-runners)).
- Running a check before the push was weighed against the owner's rule of 2026-11-23,
  "Merging to main shouldn't need a gate or a pass."
  ([the merge rule](../decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md)):
  a check inside the commit that only warns never stops a merge.

### Round three, asked 2026-12-06

- Where the advisory checks run:
  inside the commit and after the push,
  after the push only,
  or hourly,
  each running only what changed.
- Whether to rent a machine for the per-push jobs now,
  or only make moving them a one-setting change.

### Round three, answered 2026-12-06T11:27:39Z

- Where the advisory checks run:
  "We're focusing on CI this session."
  So the Git wrapper is not changed,
  and of the options that stay in CI the one ranked first is taken with the owner's veto open:
  one job per push that runs only what the push changed.
- A rented machine for the per-push jobs:
  "We're focusing on gh actions with gh only this session."
  So every job stays on GitHub's hosted runners,
  and no runner setting is added for a later move.

## The plan, as it stands for the owner's confirmation

Ordered by the costs the owner counts:
results that never arrive,
then the cache,
then the wait on a push,
then file upkeep,
with every runner minute counted as if billed.
"Owner" marks the owner's own answer;
"taken,
veto open" marks the session's reading.
Amended 2026-12-06T11:52Z by the gate read under "The gate read of the plan",
and 2026-12-06T12:43Z by the owner's round five answers.

### Step zero

- One manual dispatch of `advisory-core.yml` as it stands,
  to learn whether the profile can pass at all:
  all six dispatches and all eight pull-request runs on record failed,
  the newest (46328522201,
  2026-11-30) in `Unit fast subset`.
  A red found there is fixed before the new workflow relies on a passing baseline.

### One workflow for every push check (owner, round five, "Quick + heavy job (Recommended)")

Amended 2026-12-06T13:11Z by the second gate read under "The second gate read".

- One workflow runs on a push to `main`,
  on pull requests and merge groups for `main`,
  on a daily schedule and on a manual dispatch.
  It replaces `forbidden-strings.yml`,
  `catalog-specifiers.yml`,
  `advisory-core.yml`,
  `logger-fuzz.yml`,
  `toml-edit-fuzz.yml`,
  `git-policy-cli-fuzz.yml`,
  `readonly-semantic-bridge.yml`,
  `env-local-json.yml` and `fs-id.yml`,
  the shape rust-lang/rust and the other prior art under "Prior art" use.
- A quick job makes the one checkout a push needs
  (`main`'s history alone,
  a partial clone where its steps allow,
  and a whole working tree for a check that scans the whole tree)
  and runs a tested Node program of this repository that decides,
  for each check,
  the range since that check's own last passing commit
  and which heavy jobs the push needs.
- Each check keeps its own last passing commit (the `nx-set-shas` idea),
  amending the watermark decision's "a successful `push` run of this exact workflow" (owner,
  round five):
  - Each check is its own step that runs unless the run was cancelled,
    and the program reads past steps' conclusions through the jobs API with `actions: read`,
    the read-only kind the watermark decision accepts;
    statuses and tags stay rejected,
    as that decision rejects them.
    One control run with a deliberately failing step proves what the API reports before anything relies on it.
  - Only a push run on `main` writes a record;
    a candidate must be an ancestor of the head
    and carry the check's own semantics marker,
    bumped in the same commit as any change to what the check covers,
    as `validated-tree-watermark-v1` is today.
  - A record is written after the result is known,
    never from the selection.
    A check the push did not need is recorded as passing at that head,
    because nothing it reads changed since its last pass,
    so an unselected check never ages out of the window read.
  - A failed check stays selected until it passes.
    A check with no record checks everything.
    A failed read of the records is retried,
    and if it still fails the quick checks check everything
    while each heavy check reports the unreadable record as its own failure
    rather than running on another operating system's minutes.
- The quick job runs the `forbidden-strings` scan first,
  before any dependency install or task code runs in the job,
  and deletes its rules file after it;
  then the lint of changed files,
  the four drift checks,
  `catalog-specifiers` when a file it reads changed
  (owner,
  round four,
  "Inputs + daily (Recommended)"),
  and `container-limit/core:test:unit`,
  which reads every tracked file.
  The quick job never fails on a check's result:
  it hands every result to the last job,
  so a red quick check never skips a heavy job.
  Note 2026-12-24T18:02:21-05:00:
  the quick job now ends red when one of its checks fails,
  through its last step,
  and a heavy job still starts because its `if` holds `!cancelled()`
  (`package/monorepo-task/core-exec/README.md`,
  "What a red check shows").
  Note 2026-12-25T16:28:00-05:00:
  the plan has a job of its own now,
  which the quick job and the heavy jobs wait for,
  so a heavy job starts while the quick checks still run
  (in `main`'s run 51828763379 the quick job took about five minutes and the plan needs about two of them).
- Heavy jobs start only when the quick job says so,
  each under `if:` that does not depend on the quick checks' results:
  one Linux job that loops over the selected build and unit tasks of the fast subsets
  (a loop bills one rounded minute where a matrix bills one per leg),
  the Rust frozen-lockfile check when a Cargo file,
  `rust-catalog.toml` or `toolchain.lock.json` changed,
  the Linux fuzz and conformance checks of `logger`,
  `toml-edit` and the Git wrapper,
  `env-local-json`'s host and container jobs,
  and the jobs on other operating systems.
  Each starts when anything it depends on changed
  (`workspace:*` and Cargo `path =` entries followed),
  when anything in the replaced workflow's own `paths:` list changed,
  which a test pins path by path,
  or when a shared input changed
  (root configs,
  lock files,
  the workflow,
  the composite actions,
  `package/monorepo-task`).
- Setup that only heavy jobs need (`pkg-config`,
  the Rust toolchain,
  the trust cache) runs only in them.
  Whether a push that changes only documents bills one minute or two is measured once the quick job exists:
  setup alone took about 50 s in run 46328522201.
- A last job that needs every other job and runs whatever they concluded
  compares the planned jobs with their results and gives one status per commit
  (the `alls-green` shape).
- The daily scheduled run starts the full `catalog-specifiers` check and the whole Linux advisory profile,
  and each macOS or Windows job whose package,
  dependencies or shared inputs changed during the day
  (owner,
  round six,
  "Include other OSes only where relevant.",
  as read under "Round six,
  answered").
- The four `forbidden-strings` scan steps become a tested Node program,
  with every case of `package/forbidden-strings/cli/tests/ci_scan_scope.rs` ported to its tests
  (owner,
  round six,
  "Port to Node (Recommended)").
- The quick job takes no concurrency limit.
  Push runs' heavy jobs keep one running and one waiting,
  and a replaced one loses nothing because the next run covers its range;
  scheduled and dispatched runs take a group of their own,
  so a push never replaces them.
  The CI provider decision's per-push `cancel-in-progress: true` rule is amended to name this workflow.
- The decision and selection logic is a tested Node program,
  not workflow shell (the repository's shell line cap) and not `ci-scope.ts`,
  whose decision keeps push events unscoped.
  The unit tests that pin today's workflows change with it.
  Records that name the old workflows are amended:
  the watermark decision,
  the CI provider decision,
  the toml-edit CI scope decision,
  the two fuzzing decisions,
  the catalog-specifier handover,
  `package/forbidden-strings/cli/README.md`,
  `doc/troubleshooting/forbidden-strings-scan-step-treats-tracked-folder-links-as-files.md`
  and `doc/runbook/forbidden-strings-out-of-band-rules.md`.

### Scorecard (taken, veto open)

- A daily schedule and `branch_protection_rule`,
  the triggers the pinned action supports;
  the push trigger,
  the rate-limit job,
  and the analysis job's `needs` and `if` on it go.

### The cache

- The 11 entries of the merged music player branch are deleted
  (the caching policy's rule,
  "Delete the entries a feature branch wrote once the branch has merged or been dropped.").
- `cache-prune.yml` gains a pass that deletes the entries of a branch only on an exact-ref 404,
  never on an error body,
  never for pull request or tag refs,
  with the dry-run default kept.
- A dispatch of a release workflow from a branch restores `main`'s caches and saves none,
  and the caching policy's "Save only on `main` and on dispatch" becomes saving on `main` alone
  (owner,
  round four,
  "Restore only (Recommended)").
- The trust cache saves only from `main`,
  is measured,
  and joins `FAMILIES` and the caching policy;
  a target cache for the Git wrapper's fuzz compile (165 s uncached) is measured
  and kept with an edit to the caching policy only if it pays for its restore and its share of the cap.

### Release workflows

- `cargo-publish.yml` (owner,
  round five,
  "Merge now (Recommended)"):
  one detect job,
  as in `music-player-release.yml` and `ide-release.yml`,
  replaces the 17 per-crate detect jobs every run starts (17 in each of the four newest runs).
  It is a Node program that reads `package/crate-release/cli/releasable-crates.json`,
  the registry the dispatch choices and the push paths already match,
  and emits every crate's state as outputs;
  one crate's error fails that crate's chain and the last job,
  not every chain.
  `crates-io-label-gate-workflow.unit.test.ts`,
  which pins the per-crate shape,
  is ported first and seen red,
  and a structural test checks that every `needs.detect.outputs` name the jobs read is declared.
  It is tested with a dry-run dispatch sent only when no run of the workflow is queued,
  because the workflow's single concurrency group lets a dispatch replace a pending version-bump run
  (`doc/decision/ci-caching.md`).
  `doc/runbook/publish-crate-first-time.md` and `doc/decision/nested-wayland-session-releases.md`,
  which name per-crate detect jobs,
  are amended.
  The rest of its restructure is a separate proposal after this work (taken,
  veto open).
- `music-player-release.yml` (owner,
  round two,
  "Touched only (Recommended)"):
  a dry-run dispatch takes the platforms to build;
  a change to a shared input selects every platform;
  `checksums` and `release` accept the subset on dry runs only,
  and a real release refuses one;
  [the release runbook](../runbook/release-the-music-player.md) is amended where it says a dry run builds every file.

## Built so far

Each item is committed on `main` and auto-pushed unless it says otherwise;
none is approved by the owner yet.

- 2026-12-06T13:25:30Z:
  step zero dispatched,
  `advisory-core.yml` run 47654892146 from `main`.
- 2026-12-06T13:35:00Z:
  step zero ended red.
  The builds and the drift checks passed;
  2 of the 6 unit tasks failed:
  `//package/container-limit/core:test:unit`
  (its ledger does not list 12 tracked files that name podman or docker) and `//package/linter/monochromatic-lint:test`
  (`run_directive_tests::semantic_findings_follow_the_same_directive_rules`).
  Two Pi fix rounds started at 13:37Z and 13:39Z,
  `fix-container-limit-ledger-lists-every-file-that-names-a-container-program`
  and `fix-monochromatic-lint-semantic-findings-follow-directive-rules-test`.
- 2026-12-06T13:25:52Z:
  the 11 entries of the merged music player branch deleted by their ids;
  the cache listing for that ref answers 0 entries after.
- `d4537c07b3`:
  `scorecard.yml` runs daily and on `branch_protection_rule`,
  with no push trigger and no rate-limit job.
- `e7592c52e7`:
  `cache-prune.yml` deletes every entry of a branch GitHub answers 404 "Branch not found" for,
  before the family pass.
  Its dry-run dispatch,
  run 47655303148,
  passed:
  it listed 9 entries,
  found `refs/heads/main` present,
  and would delete nothing.
  The 404 test was checked by hand first:
  a live branch whose name holds a slash answered 200 raw and encoded,
  and the deleted branch answered 404 "Branch not found".
- `b5755e2e13`:
  `music-player-release.yml` and `npm-release.yml` save caches only on `main`,
  and the caching policy carries the owner's "Restore only (Recommended)".
- `70966173a1`:
  the container start sites ledger lists the 12 files step zero found unlisted
  (Pi round `fix-container-limit-ledger-lists-every-file-that-names-a-container-program`).
- `5a25c325fc`:
  the linter's semantic test was red because the job's Rust toolchain had no `rust-src`;
  `.github/actions/rust-toolchain-setup` gained a `components` input checked against the lock,
  and `advisory-core.yml` asks it for `rust-src`
  (Pi round `fix-monochromatic-lint-semantic-findings-follow-directive-rules-test`,
  record `doc/troubleshooting/a-ci-jobs-rust-toolchain-has-no-rust-src-for-the-linters-semantic-tests.md`).
  The push workflow that replaces `advisory-core.yml` must ask for `rust-src` the same way.
  A second dispatch of `advisory-core.yml`,
  run 47659907688,
  passed both unit tasks
  and found a third red:
  `package/config/pnpr/config.yaml` lacked two workspace packages its generator publishes.
- `4408b398cd`:
  `config.yaml` regenerated with `mise run //package/config/pnpr:generate:config`;
  the diff is those two packages and the count.
  Run 47661484887 checks the whole profile again.
- Run 47661484887 of `advisory-core.yml` passed:
  the whole advisory profile green on GitHub for the first time on record,
  after the three reds above were fixed.
- Merge of `ci/forbidden-strings-scan-steps-become-a-tested-node-program`:
  the five scan steps are one Node program,
  `package/monorepo-task/core-exec/src/forbidden-strings-cli-scan.ts`,
  its baseline lookup behind `BaselineCandidateSource`;
  the 34 cases of the deleted Rust suite live in six TypeScript suites,
  with eight new cases.
  Its first completed run on GitHub,
  run 47662864852 on `b8454d8507`,
  passed in a 61 s job.
  `e77fd98b75` points the watermark decision at the new suites.
  The round reported two red cases in `//package/monorepo-task/core-exec:test:unit` that no file of it touches:
  the Playwright image version against `pnpm-lock.yaml` (`1.65.0` against `1.65.2`),
  and `playwright.Dockerfile` restating Bun `1.4.4` where `toolchain.lock.json` pins `1.4.5`.
  Fixing the Dockerfile starts `playwright-image.yml`,
  which publishes an image,
  so it is left open here.
- `7a499155fa`:
  the selection and per-check record program,
  `package/monorepo-task/core-exec/src/ci-push-checks.ts`,
  for 30 checks,
  with every replaced workflow's `paths:` pinned path by path
  (Pi round `ci-push-checks-selection-and-per-check-records-program`).
  The wiring round,
  `ci-push-checks-workflow-replaces-the-nine-per-push-workflows`,
  started at 15:00Z.
- `8646ea6451`:
  a dry-run dispatch of `music-player-release.yml` from a branch builds only the platforms it is given
  (Pi round `ci-music-player-release-proof-runs-build-chosen-platforms`);
  the merge kept both new entries of `package/monorepo-task/core-exec/rolldown.node.config.ts`,
  and the package's build and type check passed after it.
  Run 47664608533 dispatches one platform,
  `linux-x64`,
  from a throwaway branch at that commit.
- `3e21b43e5b`:
  `cargo-publish.yml` has one detect job,
  `package/crate-release/cli/bin/detect-publish-state.ts`,
  in place of 17,
  and drops from 59 jobs to 43;
  one crate's failure fails that crate and a `detection-result` job;
  each cache restores everywhere and saves on `main` alone
  (Pi round `ci-cargo-publish-one-detect-job-for-every-crate`).
  Its dry-run dispatch for `forbidden-strings`,
  run 47665748353,
  was sent after the listing showed no run queued.
- Run 47665748353,
  the dry run of `cargo-publish.yml` for `forbidden-strings`,
  passed:
  `detect` and that crate's `publish-crate` ran,
  and the other 41 jobs were skipped,
  where a dispatch started 17 or 18 jobs before.
- Run 47664608533,
  the first one-platform dry run of `music-player-release.yml`,
  built `linux-x64` alone as planned
  ("Dry run:
  building linux-x64 (1 of 1 requested)",
  every other build job skipped) and then failed in `checksums` with "Cannot find module":
  a job that only downloads artifacts has no checkout.
  `0af20532b0` checks out `package/monorepo-task/core-exec/src` in `checksums` and `release`,
  with a wiring test that named both jobs before the change and passes after it.
  Run 47666387196 repeats the dry run.
- Run 47666387196 passed:
  `detect` chose `linux-x64` alone,
  only that build ran,
  `checksums` wrote "2 release file(s) of 1 platform(s)",
  and the dry-run release step passed.
  The throwaway branch the two dry runs used is deleted.
- `92e102ade7`:
  `.github/workflows/push-checks.yml` merged beside the nine workflows it replaces
  (the first of the wiring round's two commits,
  `9a0ae23e0f`);
  the round also made the plan program apply its shared inputs,
  which it declared and never used.
  Every run of it then ended at startup with no job:
  GitHub refused the file with "(Line:
  780,
  Col:
  9):
  Unexpected value '',
  (Line:
  783,
  Col:
  5):
  Unexpected value 'CONTAINER_LIMIT_DISK_WEIGHT'" (run 47671110020),
  an `env:` whose variable stood at its own depth,
  which PyYAML read without complaint.
  `1543f57815` puts the variable under `env:`
  and adds a shape-test case that fails any job key GitHub does not accept and any key that opens an empty block;
  it named both before the change and passes after it.
  The second commit,
  `145d767a88`,
  which deletes the nine old workflows,
  waits until this workflow has passed on GitHub.
- `e5a382c689`:
  run 47671491057,
  the first one GitHub accepted,
  ended in its plan step on an unhandled "write EPIPE" (a `git` child that ended before reading its input),
  and in the status job on "Cannot find module",
  because its sparse pattern read `node package/monorepo-task/core-exec/src`.
  Both fixed,
  each with a guard case shown red first.
- Run 47671949236 planned all 30 checks ("0 of 30 checks hold a record",
  as a first run should),
  and its heavy Linux,
  `env-local-json` and Linux host evidence jobs concluded success
  (corrected 2026-12-06T17:30Z:
  under `continue-on-error` a job concludes success when a check step fails,
  and the `env-local-json` container check's own outcome in that run was failure);
  it still ended red:
  the scanner install step had no `GH_TOKEN` for its provenance check,
  which skipped the quick checks after it,
  the heavy job's per-task outcomes did not meet the names the record steps and the status program read,
  and the logger and toml-edit fuzz steps failed.
  `push-checks.yml` is disabled on GitHub (`gh workflow disable`,
  state `disabled_manually`) until those are fixed,
  so a push stops paying for a red run;
  the nine old workflows run as before.
  The wiring round resumed from its own session at 16:26Z as `ci-push-checks-workflow-first-runs-on-github-are-made-green`,
  on a branch from `main` that leaves the deletions out.
- The logger and toml-edit fuzz steps of run 47671949236 failed in their coverage gates,
  not their fuzz tests:
  both logs read "Coverage regressed in 2 file(s)".
  The old workflows carried the same red
  (`logger-fuzz` last passed 2026-09-08,
  `toml-edit-fuzz` 2026-11-09),
  so these are reds of `main` the new workflow ran,
  not defects of its wiring.
  Two Pi rounds started at 16:28Z,
  one per package,
  each to find which lines stopped being reached and why,
  and to refreeze a baseline only for a drop shown to be intended.
  The first resume of the wiring round failed before it began,
  because the session's stored worktree had been removed;
  it was started fresh at 16:28Z with the earlier round's report as its first reading.
- `124b26ae1e`:
  the toml-edit fuzz coverage gate passes again;
  both files stay fully covered,
  the refactor `568f5f6434` had deleted 14 code lines from each a day after the freeze,
  and the baseline is refrozen with the package's own task
  (Pi round `fix-toml-edit-fuzz-coverage-gate-regressed-in-two-files`).
- `2a53cc1058`:
  the logger fuzz coverage gate passes again;
  `src/sink/file.ts` had 23 reachable lines the never-updated driver skipped,
  now covered 267/267,
  and `src/create-logger.ts` lost code to modules split out after the freeze,
  so its count is refrozen
  (Pi round `fix-logger-fuzz-coverage-gate-regressed-in-two-files`).
  Neither drop is a Node counting shift:
  in each package the files whose code did not change keep their counts.
- The three wiring defects of run 47671949236 are fixed on
  `ci/push-checks-workflow-first-runs-on-github-are-made-green`
  (commit `2b69f826cb`),
  each pinned by a case shown red with its fix put back:
  the scanner install carries `GH_TOKEN`,
  which `gh attestation verify` reads,
  and `continue-on-error`,
  and every quick check step starts on the plan's own answer rather than on an earlier step's success,
  so that install's failure fails the scan alone instead of skipping every check behind it;
  the heavy loop publishes one `<check id>-outcome` answer per task,
  which the job's `outputs:`,
  the task's record step and the status program all read
  (the block had published `steps.<id>.outcome` for ten step ids no step carried),
  and the loop's `CHECKS_RUN` and the frozen-lockfile fetch's `SINCE` are expressions,
  where as bare text the runner handed the loop its own source line and it selected no task;
  the heavy job's toolchain carries `clippy`,
  because the wrapper fuzz sidecar's type check is a Clippy run and the replaced `git-policy-cli-fuzz.yml` installed it.
  The status program also reads the quick job's own conclusion,
  which in that run never reached it,
  and the workflow shape test gained cases for the whole job's `outputs:` names and for every value that names a runner
  value.
  A new suite runs the loop program and the status program on one set of outputs.
  The quick job's failure in that run skipped the checks after it,
  and the heavy job's ten task records were skipped for the same reason they read as unreported:
  both are the defects above.
- Run 47671949236's `env-local-json-container` job failed on `Cannot find package 'p-limit'` inside the container's
  `/workspace` mount,
  and the newest run of the replaced `env-local-json.yml` (47671581686,
  16:12Z) failed the same way in the same step;
  it is a red of `main` that both workflows run,
  not a wiring defect,
  and it stays open for its own round.
- `997d5c2ff6` merges the four wiring fixes;
  on the merged tree the core-exec build,
  the six push-checks suites (49 passing cases) and `lint:types` pass.
  `push-checks.yml` is enabled again at 17:07Z,
  so the next push runs it.
- `env-local-json.yml` failed every one of its last 40 runs
  (newest 47676427553,
  2026-12-06T17:00Z),
  and push-checks run 47671949236's container job failed the same way,
  on "Cannot find package 'p-limit'" inside the container's `/workspace` mount.
  A Pi round,
  `fix-env-local-json-container-matrix-cannot-find-p-limit-in-the-workspace-mount`,
  started at 17:07Z to find the first failing run and the cause and to fix it.
- Run 47677572586 (2026-12-06T17:11:14Z),
  the first with the wiring fixes,
  ran every quick check,
  and all passed but `lint`,
  which ended on `Error: spawn E2BIG`:
  with no record,
  its changed-file list is the whole tracked tree,
  and the program hands it to the linter as arguments,
  beyond what the kernel takes in one call.
  The old `advisory-core` passed at the same commit,
  so this is the new step's defect,
  not a red of `main`.
  Its heavy job was cancelled with GitHub's annotation
  "Canceling since a higher priority waiting request for push-checks-heavy-linux-push-refs/heads/main exists",
  the job-level concurrency replacing a waiting job,
  and the status job named all 14 heavy checks red.
- Run 47677233709 (2026-12-06T17:07:59Z) ran the heavy job whole:
  the ten fast-subset tasks,
  the Rust frozen lockfile,
  and the logger,
  toml-edit and wrapper fuzz checks passed,
  and every one of their record steps fired,
  the workflow's first records.
  Its status was red on the `lint` defect and the `env-local-json` container red.
- The plan has never read a record:
  every run so far printed "0 run(s) read".
  The quick job checks out with `fetch-depth: 1`,
  its history fetch only refreshes `origin/main`,
  and `isAncestorOf` answers a missing commit as "not an ancestor",
  so the reader skips every earlier run without a word.
  Measured on blobless,
  no-checkout clones of `main` (2026-12-06T17:25Z):
  `--shallow-since='3 days ago'` added 2,204 commits in 1.2 s,
  `--shallow-since='14 days ago'` 15,821 commits,
  16 MiB,
  in 4.7 s,
  and `--unshallow` 61,804 commits,
  59 MiB,
  in 14.5 s;
  each made the ancestor check of a recorded head answer yes.
  So the fix deepens the history only as far as the oldest run the reader may read,
  and says in the detail line when a run's head is not in the fetched history.
  `push-checks.yml` is disabled again (2026-12-06T17:29Z,
  `disabled_manually`) until that lands,
  because until then every push runs all 30 checks.
- Owner decision,
  2026-12-06T17:28Z,
  asked as "What should a replaced commit's status say?":
  "Not red (Recommended)".
  The status job reads the heavy job's GitHub annotation;
  only GitHub's exact replacement message counts,
  and then the run passes and prints that the heavy checks moved to the run at a later commit.
  A timeout or a manual cancel stays red,
  and the workflow gains the read-only `checks: read` permission.
  It gives up a green commit whose heavy checks never ran at exactly that commit;
  a failure shows on the later run.
  The owner ranked it over keeping the replaced commit red and over a heavy job per push.
- Built on branch `feat/ci-push-checks-status-keeps-a-replaced-heavy-run-green`,
  unapproved and non-final:
  the last job reads the annotation on every cancelled job of its own run
  (`ci-push-checks-status-annotations.ts`,
  matched by the `name:` the workflow gives each job),
  and calls a job replaced only when a message is exactly GitHub's replacement message
  for that job's own concurrency group.
  A replaced job's planned checks print as `moved`,
  the run passes when nothing else failed,
  and every other annotation,
  an empty one,
  and a failed read keep it red with the reason printed;
  `push-checks.yml` gains `checks: read` and the status step's `GH_TOKEN`.
  It covers every job that carries a concurrency group,
  not the heavy Linux job alone.
  Measured against the real API with run 47677572586's plan and job results:
  `14 check(s) planned, 16 not needed at this commit, 14 moved to a later run`,
  exit 0;
  a run id the API refuses and a ref that makes another group both exit 1.
  The line names "a later run",
  never a commit,
  because an annotation names no run.
  The package's README records the rule under "A replaced waiting job".
- `81cac9779e` fixes the `env-local-json` container red:
  pnpm's relative store links climb one `..` per folder to the home folder,
  so a checkout mounted at `/workspace` resolves them to `/.local/share/pnpm/store`,
  which the shared mount helper now also mounts,
  read-only
  (Pi round `fix-env-local-json-container-matrix-cannot-find-p-limit-in-the-workspace-mount`;
  first failing readable run 42371181449,
  after `70af0c823b`).
- `env-local-json.yml` run 47679473669 passed at `81cac9779e` (2026-12-06T17:30:06Z),
  its first green since at least 2026-11-07.
- Three Pi rounds started at 17:31Z to 17:33Z,
  each in its own worktree:
  `ci-push-checks-record-reader-deepens-history-to-the-oldest-run-it-may-read` (records read through a history deepened to the oldest run the reader may read),
  `ci-push-checks-status-keeps-a-replaced-heavy-run-green` (the owner's "Not red" decision),
  and `ci-push-checks-lint-step-lints-a-whole-tree-without-overflowing-one-argument`
  (the root `lint:monochromatic-lint` task forwards its arguments by pasting them into one `node -e` argument,
  and the whole tracked static list is 11,914 paths,
  814,151 bytes,
  past the kernel's limit for one argument).
- Owner decision,
  2026-12-06T18:06Z,
  asked whether the "Not red" rule covers only the heavy job:
  "All grouped jobs (Recommended)".
  Any job with a concurrency group (the heavy job,
  the two `env-local-json` jobs and the six host-evidence jobs)
  is read as replaced only on GitHub's exact message for its own group.
- Merged at 18:05Z to 18:08Z,
  each red-first in its round and checked on the merged tree:
  the record reader's history deepening (Pi round `ci-push-checks-record-reader-deepens-history-to-the-oldest-run-it-may-read`),
  the lint step's three arms (merge `7f240ce04e`),
  and the replaced-run status (merge `e8ffcc6126`).
  The last merge did not build:
  the status round imported `answerOf` from `ci-push-checks-records.ts`,
  which the record round had moved to `ci-push-checks-api-answer.ts`;
  each branch built alone.
  `6ec9def690` moves the import,
  and the core-exec build,
  the nine push-checks suites (66 passing cases) and `lint:types` then pass.
- The lint round measured that the lint check cannot pass on `main` as it stands:
  a whole-tree lint finds 12,689 errors,
  12,424 of them `markdown/semantic-line-breaks` in 237 prose pages,
  and files changed in the last 7 days carry 8,848,
  because the old `advisory-core` lint never ran on a push.
  The quick job also lacks the locked Rust toolchain with `rust-src` that the closure rule's `cargo dylint` needs,
  so a range holding a `.rs` file fails on `core/processing-failure`.
  Both went to the owner at 18:07Z.
- Owner decisions,
  2026-12-06T18:22Z,
  asked at 18:07Z:
  to "What should happen?"
  about the lint debt,
  "Clear the debt (Recommended)":
  one commit runs the whitespace-only `monochromatic-lint --fix` over the affected prose pages,
  skipping any file with someone's uncommitted edits,
  then Pi rounds fix the rest by package,
  and the check stays red until they land;
  and to "Where should the toolchain come from?",
  "Quick job,
  when needed (Recommended)":
  the quick job runs the repository's `rust-toolchain-setup` step with `rust-src`
  only when the plan says the lint range holds a `.rs` file,
  which amends the plan's line that only heavy jobs set up toolchains.
- Run 47684643483 (2026-12-06T18:20:29Z,
  head `edc27681de`),
  the first with the three merged fixes,
  shows them on GitHub:
  the plan printed "16 run(s) read,
  28 of 30 checks hold a record;
  the checkout was deepened to commits since 2026-12-05T16:07:40.000Z";
  all ten build and unit tasks and the logger and toml-edit fuzz checks were "not-needed:
  nothing it reads changed since fe438ff";
  its waiting heavy job was replaced,
  and `rust-frozen-lockfile` and `git-policy-cli-fuzz` printed "moved" with the annotation read word for word;
  the `env-local-json` container check passed in this workflow too.
  The one red was `lint`,
  reading the whole tree for want of a record.
- `68a152c679` is the mechanical part of clearing the lint debt:
  `monochromatic-lint --fix` (whitespace-only) over the 79 tracked pages that carried
  `markdown/semantic-line-breaks` errors (11,603),
  none with uncommitted edits.
  A re-lint finds none of those left;
  a word diff changes no word but 32 `>` markers that keep a broken line inside its blockquote;
  and pandoc renders every page to the same HTML before and after once whitespace is collapsed,
  with a control (one appended word) shown to move the comparison.
  The first control tried,
  a replaced first word,
  did not move it and was discarded as unable to show a difference.
- Four Pi rounds started at 18:28Z for the rest of the debt,
  one per area:
  Markdown outside the wrapper and the linter,
  `package/git-policy/cli`,
  `package/linter/monochromatic-lint`,
  and the Rust of the other crates.
  The lint toolchain round (`ci-push-checks-quick-job-sets-up-the-lint-toolchain-only-when-its-range-holds-rust`) started at 18:23Z.
- Correction,
  2026-12-06T18:53Z,
  of the claim put to the owner at 18:07Z
  that the lint check fails on Rust files because the quick job lacks the Rust toolchain:
  that is only half of it.
  With the toolchain set,
  the closure rule still fails,
  because `dylint_linting` 6.4.0 does not compile on the locked nightly (`error[E0603]: enum ErrorOutputType is private`),
  recorded since 2026-11-29 in `package/linter/monochromatic-lint-closure/README.md`
  and waiting for an upstream `cargo-dylint` release.
- `f5c05d0d33` merges the `package/git-policy/cli` debt round:
  143 of the 192 errors it measured are cleared
  (the doc prose of 42 sources reflowed by the whitespace-only fix with no code line changed,
  one `h1` per record page,
  and a duplicated block of issue 6821's record removed).
  The 53 left were recorded that day in a package page that has since been deleted when the debt was paid:
  38 `rust/folder-uses-links` and 12 `rust/max-lines` findings are held by the shrink-only allow list and the crate split
  (the owner's "Merge red,
  untangle later" of 2026-11-28),
  two `max-lines` files shrink only with the crate split's own moves,
  and one is the Dylint failure.
- Owner decisions,
  2026-12-06T18:54Z,
  asked after that correction:
  to "How should the lint check treat these two?",
  "Exempt the two (Recommended)":
  the lint check stops counting exactly the `core/processing-failure` from `rust/avoidable-closure`
  while Dylint cannot compile on the locked nightly,
  and `package/git-policy/cli`'s `folder-uses-links` and `max-lines` findings until the crate split,
  each exemption citing its record and removal condition and printed in the log every run,
  and everything else must be zero;
  and to whether the quick-job toolchain step is still built now,
  "Keep building (Recommended)".
- `f7cb5ba3d3` merges the Markdown debt round:
  126 errors in 15 pages outside the wrapper and the linter cleared by each rule's intent,
  0 left over the 3,897 files in scope,
  each page rendered before and after.
  One page,
  `doc/troubleshooting/bash-c-started-by-node-reads-bashrc.md`,
  keeps main's copy (`bd75d10e00`),
  because another session holds uncommitted edits to it in the main checkout;
  its nine `markdown/semantic-line-breaks` errors stay until that session commits.
- `fb4c555575` merges the `package/linter/monochromatic-lint` debt round:
  364 errors to 1 (the exempted Dylint processing failure);
  the same whitespace-only fix applied to the doc comments of 32 Rust sources (335 errors),
  three files over `max-lines` split into sibling modules,
  four inline test modules moved to sidecars;
  the package's 1,376 tests,
  Clippy and rustfmt pass.
  Rust doc comments carry `markdown/semantic-line-breaks` errors too,
  which the 79-page fix of `68a152c679` did not cover.
- That round met a commit GitHub refused on push with `treeNotSorted`:
  a tree whose entries stood in the order the commit's pathspecs named new files.
  Filed as issue 6931;
  which program writes the tree is not established.
- Owner decision,
  2026-12-06T19:38Z,
  asked after a second correction
  (on a runner no job installs `cargo-dylint`,
  so the closure rule is skipped with a warning
  whether or not the toolchain is installed):
  "Hold it (Recommended)".
  The branch `feat/ci-push-checks-quick-job-sets-up-the-lint-toolchain-only-when-its-range-holds-rust` stays unmerged;
  when an upstream `cargo-dylint` release compiles on the lock's nightly,
  one round adds the toolchain,
  `cargo-dylint` and `dylint-link` to the quick job together,
  from that branch.
- `b242103dec` merges the lint step's two exemptions (the owner's "Exempt the two" of 18:54Z);
  the merged tree passes the core-exec build,
  `lint:types` and all 13 push-checks suites (79 passing).
  `aba077a693` corrects that round's claim that a runner with no `cargo-dylint` ends with status 3:
  a measured run skipped the rule and ended with status 0.
- Runs 47692380449 and 47693192215 (2026-12-06T19:35Z and 19:43Z) failed only on `lint`:
  "9 error finding(s) are outside the two exemptions",
  all nine `markdown/semantic-line-breaks` in `doc/troubleshooting/bash-c-started-by-node-reads-bashrc.md`,
  whose fix sat uncommitted in the main checkout since 2026-11-28 by another session.
  Owner decision,
  2026-12-06T19:58Z,
  asked whether to commit that edit as it stands:
  "Commit it (Recommended)".
  `eadf14de33` commits it unchanged (16 lines added,
  7 removed,
  no word changed,
  no lint error left on the page).
- 2026-12-06T20:13Z:
  the owner,
  asked why Dylint does not compile,
  heard that upstream's `master` builds on the locked nightly and only the 6.4.0 release fails
  (measured,
  recorded in `doc/troubleshooting/dylint-linting-6-4-0-does-not-compile-on-a-nightly-where-erroroutputtype-is-private.md`),
  and chose to wait for a release:
  no local build of `cargo-dylint` from the fixed commit ("No (Recommended)") and no issue upstream ("Don't").
  The owner's first pick,
  "Use the fixed commit",
  rested on my option text
  that a `[patch.crates-io]` entry would make the rule run again;
  it would not,
  because `cargo-dylint` builds its driver from crates.io,
  and the question was re-asked with that corrected.
- Run 47696000495 (2026-12-06T20:10:54Z,
  head `dd1814f99d`) is the first fully green push-checks run:
  "3 run(s) read,
  30 of 30 checks hold a record",
  only the quick job and the status job ran (every heavy,
  container and host-evidence job skipped,
  nothing they read having changed),
  `lint` linted its range and passed ("17 finding(s),
  none of them an error finding outside the two exemptions"),
  both exemptions printed that they absorbed nothing on that range,
  and the status read "Every planned check passed;
  this commit's status is green."
  That meets the condition the deletion of the nine per-push workflows was held on.
  `145d767a88` is nine hours behind `main`,
  where 12 to 60 tracked files name each of the nine,
  so a Pi round (`ci-the-nine-per-push-workflows-retire-on-todays-main-now-push-checks-passes`) started at 20:15Z to redo it on today's `main`
  and to keep any trigger or job `push-checks.yml` does not carry.
- `be3c0a7270` retires the nine per-push workflows
  (`advisory-core`,
  `catalog-specifiers`,
  `env-local-json`,
  `forbidden-strings`,
  `fs-id`,
  `git-policy-cli-fuzz`,
  `logger-fuzz`,
  `readonly-semantic-bridge`,
  `toml-edit-fuzz`),
  redone on today's `main` by the Pi round `ci-the-nine-per-push-workflows-retire-on-todays-main-now-push-checks-passes`.
  Each was read whole and every trigger and job is carried by `push-checks.yml`,
  except `advisory-core`'s advisory-window `gate` job,
  which the plan replaces with per-check selection and one running,
  one waiting heavy job.
  The round also made the plan apply the shared inputs the catalogue declared and no code used (red first),
  so a change to a workflow,
  an action,
  a root configuration or `package/monorepo-task` selects every check;
  put `fs-id`'s macOS job back on `macos-latest`,
  the label the deleted workflow ran;
  kept `.github/workflows/monochromatic-lint.config.jsonc`,
  which the linter reads for every remaining workflow,
  minus the four ratchet blocks of deleted files;
  re-pointed every test and configuration that read a deleted file;
  and added a dated note to each record that named one as live.
  On the merged tree:
  core-exec build,
  `lint:types`,
  17 push-checks suites (83 passing,
  none failing),
  `test:ci-scan` and the container-limit suites pass.
  Not yet seen on GitHub at the time of this entry.
- Run 47699111456 (2026-12-06T20:40:39Z,
  head `be3c0a7270`),
  the first after the retirement,
  is green:
  at that head only `push-checks` ran,
  and since the merge touched shared inputs it ran every Linux check
  ("26 check(s) planned,
  4 not needed at this commit",
  the four being the macOS and Windows jobs of the daily run) with "19 run(s) read,
  30 of 30 checks hold a record";
  `lint` passed with the wrapper exemption absorbing 38 findings and the closure one none.
- Billed minutes,
  each job rounded up to the minute:
  the docs-only push of run 47696000495 bills 3 (quick job 106 s,
  status job 12 s);
  the full run 47699111456 bills 30,
  of which the heavy Linux job is 21 (1,260 s:
  843 s for the ten fast-subset tasks,
  230 s for the wrapper fuzz sidecar's type check,
  46 s and 32 s for the toml-edit and logger fuzz checks,
  40 s for the frozen-lockfile install).
  The wrapper fuzz type check was 165 s uncached when the plan was written.
- `1933524c8c` closes the trust cache's open item:
  it already saved only from `main`,
  and it now is the `rust-catalog-trust` family of `cache-prune.yml`,
  with the dated amendment in `doc/decision/ci-caching.md` the policy asks for first.
  The pattern matched all seven live trust keys and none of the other eleven,
  and the dispatched dry run 47701908829 kept the newest and would delete the six it supersedes.
- `5c06567512` merges the wrapper fuzz sidecar's target cache (Pi round `ci-push-checks-wrapper-fuzz-compile-cache-is-measured-and-kept-only-if-it-pays`):
  measured on two rented machines sized like `ubuntu-latest`,
  127 and 143 s cold against 44 and 51 s warm,
  an entry well under the policy's 650 MB,
  about 90 percent of fourteen days of `main` commits keyed to an existing entry;
  `doc/decision/ci-caching.md` carries the amendment first,
  the save is `main`-only,
  and `cache-prune.yml` gains the `cargo-v2-cli-git-fuzz` family.
  On GitHub:
  run 47706384048 missed and saved (type check 232 s,
  save 4 s);
  run 47706384048's successor 47707401774 restored 125,521,829 bytes in 2 s
  and the type check took 58 s,
  so the step costs 60 s with its restore where it cost 232 s,
  one cold and one warm sample.
  Every item of the confirmed plan is now built;
  what the plan left for later stays later
  (the `cargo-publish` restructure and wider build and test coverage,
  both owner-decided as later proposals).
- Measured in run 47659907688:
  the jobs API reports `success` for a step with `continue-on-error: true` whose outcome was failure
  (`pnpr config drift`,
  while the enforce step printed "The PNPR_CONFIG_DRIFT step failed").
  So the push workflow's per-check record cannot be a check step's own conclusion;
  it is a separate step that runs only when its check passed or was not needed.
  The selection round was told at 14:31Z.
- Started 2026-12-06T13:32Z to 13:35Z as Pi rounds on the virtual writer,
  each in its own worktree:
  `ci-cargo-publish-one-detect-job-for-every-crate` (which also makes `cargo-publish.yml`'s caches save on `main` alone),
  `ci-forbidden-strings-scan-steps-become-a-tested-node-program`,
  `ci-push-checks-selection-and-per-check-records-program`
  and `ci-music-player-release-proof-runs-build-chosen-platforms`.
  The push workflow itself is wired once the scan program and the selection program have landed.
- The selection program is on branch `ci/push-checks-selection-and-per-check-records-program`
  as `package/monorepo-task/core-exec/src/ci-push-checks.ts` and its modules,
  with three unit suites,
  and its design,
  record contract and semantics markers in that package's README;
  the branch is unapproved and non-final and wires no workflow.
  Its first finding for this plan:
  a check's own step conclusion cannot be the record,
  because `advisory-core.yml` run 47659907688 reports the failing `pnpr config drift` step as `success`
  in the jobs API.
  The store reads a separate `record <id> <marker>` step instead,
  which the wiring round must give its own `if:` on the check's outcome.
- The lint step's `spawn E2BIG` is fixed on branch
  `ci/push-checks-lint-step-lints-a-whole-tree-without-overflowing-one-argument`
  (Pi round,
  unapproved and non-final):
  `ci-push-checks-lint-files.ts` starts `monochromatic-lint` by name instead of through `task-run`,
  a `whole-tree` range passes no path at all and says so,
  and a range whose whole argument list the kernel refuses (`E2BIG`) is linted
  as the whole tree,
  which covers every file it names.
  The limit is never written down:
  the refusal is read from the failed start.
  Its marker is bumped to `ci-push-checks-static-changed-v2`,
  because what the step runs and what a whole-tree range covers both changed.
  Measured 2026-12-06:
  the task route joins 1,900 paths into one 127,511-byte `usage_args` string and starts the linter,
  and refuses 2,000 paths and the whole 11,914-path list with `spawn E2BIG`;
  one argument of 131,071 bytes starts and one of 131,072 bytes does not;
  the linter's whole-tree walk selects 11,847 of the 11,914 tracked static files,
  and the 67 it leaves out are in the trees the linter's own configuration ignores.
  A seven-day commit range named 2,610 static files,
  200,245 bytes of path text,
  which the task route could not have carried (it refused 2,000 paths,
  measured),
  and the step linted every one of them in 22 s.
  `doc/troubleshooting/a-task-runner-joins-forwarded-paths-into-one-argument.md` records the defect and the fix.
  Not verified here:
  no run of `push-checks.yml` on GitHub has taken these commits,
  so the step's whole-tree arm is measured on this checkout alone.
  Its whole-tree arm answered status 2 on this checkout,
  with 12,689 error findings and 133,649 warnings,
  of which 12,424 errors are `markdown/semantic-line-breaks` in 237 long prose pages
  and 28 are `core/processing-failure` from the closure rule,
  so the check cannot be green on a whole-tree range until those pages are formatted
  and the closure rule gets its compiler.
  That compiler is the second thing this round leaves open:
  the closure rule runs `cargo dylint`,
  which needs the locked toolchain in `RUSTUP_TOOLCHAIN` and the `rust-src` component,
  `advisory-core.yml` installed both before its lint step,
  and the `quick` job of `push-checks.yml` installs neither,
  so a range holding a `.rs` file is red for that reason
  (measured on one Rust file:
  `cargo dylint exited with 1`,
  status 2).
  Giving the `quick` job that setup step amends the plan's line that setup only heavy jobs need.

- 2026-12-06T17:55Z,
  Pi round `ci-push-checks-record-reader-deepens-history-to-the-oldest-run-it-may-read`
  (unapproved and non-final):
  the plan reads its own records,
  by giving the quick job's one-commit history the run it has to reach.
  - `19cad13928` moves the stand-in `gh`,
    the two reduced API answers,
    one Git command in a fixture repository and the reader of a run's output into
    `package/monorepo-task/core-exec/src/ci-push-checks-plan-fixture.ts`,
    so the entry suite and the new history suite run one fixture instead of two copies of it.
  - `05cd358608` adds `src/ci-push-checks-history.unit.test.ts`,
    and it was red before the fix:
    a source repository with dated commits,
    `git clone --depth=1 --filter=blob:none` over `file://` with `uploadpack.allowFilter` on the source,
    the workflow's own fetch step read out of `.github/workflows/push-checks.yml` and run as written,
    then the plan run as the workflow runs it.
    Red,
    it measured the defect itself:
    the clone stayed one commit deep,
    the older run's record was not found,
    the line said "0 run(s) read" with nothing about the run behind the boundary,
    and the daily run found no commit to start its day at.
  - `34f459ba1a` adds `src/ci-push-checks-history.ts` and makes the store use it.
    After the run list is read and before any ancestry is asked,
    one `git fetch --no-tags --prune --shallow-since=<the oldest run it may read less a day> origin +refs/heads/main:refs/remotes/origin/main`
    runs,
    and only when `git rev-parse --is-shallow-repository` says the checkout holds less than the whole history.
    A recorded commit is then `ancestor`,
    `elsewhere`,
    or `missing`;
    a missing run is counted and named as "k run(s) skipped:
    head not in the fetched history",
    and the checks read what they would read with no record at all.
    The margin is a day because,
    over the twenty newest push-checks runs on 2026-12-06,
    each head commit was 4 to 8 seconds older than the run that pushed it.
  - The `pull_request` and `merge_group` paths are unchanged:
    they read no record and compare against the base the workflow names,
    so they deepen nothing.
    The daily run is better than it was:
    it deepens to its own day before looking for the commit the day starts at,
    which a depth-one clone answered nothing for,
    so the daily run used to read every macOS and Windows check whole and now starts one only where something it reads
    changed.
  - Cost,
    measured at 2026-12-06T17:52Z against GitHub's copy of `main`,
    each arm on its own depth-one,
    blobless,
    no-checkout clone,
    two rounds interleaved
    (the runs the cut comes from are the twenty newest of `push-checks.yml`,
    oldest created 2026-12-06T15:43:42Z,
    so the cut is 2026-12-05T15:43:42Z):
    the step's own fetch 204 ms and 209 ms for one commit and 1,323,580 bytes of `.git`;
    the deepening 738 ms and 745 ms for 618 commits and 2,539,265 bytes;
    a two-day margin 1,020 ms for 1,574 commits and 4,137,806 bytes;
    `--shallow-since='3 days ago'` 1,157 ms and 1,243 ms for 2,283 commits and 5,189,721 bytes;
    `--unshallow` 12,514 ms and 17,693 ms for 61,884 commits and 79,254,695 bytes.
  - Open:
    no run of `push-checks.yml` has exercised any of this on GitHub yet
    (the workflow is `disabled_manually`),
    so "1 run(s) read" on a real run is unobserved,
    and the coordinating session is the one that enables it and reads that run.
    Nothing here is approved or final.

- 2026-12-06T18:57:30Z,
  Pi round `lint-debt-rust-errors-in-small-crates-are-fixed`
  (unapproved and non-final),
  one of the four rounds the owner's "Clear the debt (Recommended)" started at 18:28Z:
  the Rust files outside `package/git-policy` and `package/linter`.
  Measured with `monochromatic-lint` over the 2,867 such files,
  before:
  402 error findings,
  351 of them `markdown/semantic-line-breaks` in the doc comments of 83 files,
  25 `core/processing-failure`,
  22 `rust/require-rustdoc`,
  2 `rust/max-lines`,
  1 `rust/tests-in-sidecars`
  and 1 `markdown/fenced-code-language`;
  after:
  25 error findings,
  every one of them `core/processing-failure`.
  The whitespace `--fix` ran first,
  over the 83 files' doc comments alone,
  and pandoc renders each of those files' comment text to the same HTML before and after once whitespace is collapsed,
  with three controls shown to move the comparison.
  The round's own commits sit on branch `refactor/lint-debt-rust-errors-in-small-crates-are-fixed`.
  Open,
  and the reason the 25 remain:
  the closure rule's Dylint library still cannot be built on the toolchain the lock names.
  `dylint_linting` 6.4.0 fails on `nightly-2026-12-06` with `error[E0603]`,
  `enum ErrorOutputType is private`,
  the same failure the 2026-11-29 record measured on `nightly-2026-11-29`.
  So every one of the 25 Rust packages reports one `core/processing-failure` error
  and no closure finding,
  and the four packages holding the rule at error severity
  (`ide/app`,
  `terminal/app`,
  `music-player/desktop-app` and the linter) were not checked at all.
  That fix belongs to the linter's own package,
  which this round's scope excludes;
  `package/ide/app` and `package/terminal/app` also skipped the rule for unprepared embedded artifacts.

- 2026-12-06T20:45Z,
  Pi round `ci-the-nine-per-push-workflows-retire-on-todays-main-now-push-checks-passes`
  (unapproved and non-final):
  the nine per-push workflows are deleted.
  The hold this file recorded,
  "the second commit,
  `145d767a88`,
  which deletes the nine old workflows,
  waits until this workflow has passed on GitHub",
  is met:
  run 47696000495 (2026-12-06T20:10:54Z,
  head `dd1814f99d`) printed "planned 30 checks ... 30 of 30 checks hold a record" and "Every planned check passed;
  this commit's status is green."
  Each of the nine was read whole on `main` at `9acd8e7afe` first,
  and every trigger and job it ran is carried by `.github/workflows/push-checks.yml`
  except `advisory-core.yml`'s `gate` job,
  the advisory window of 2 runs a minute,
  4 an hour and 8 a day,
  which the plan's per-check selection and the heavy job's one-running-one-waiting group replace.
  The round is `23344eba5e` and its records follow it;
  the deleted files' last version is readable as `git show 9acd8e7afe:.github/workflows/<file>`.
  Two defects the deletion exposed were fixed with it:
  `SHARED_INPUT_PATTERNS` was documented as the paths that select every check
  and no code applied it,
  and the catalogue named the deleted workflow files in the checks' `reads`.
  The nine files' `paths:` lists are carried in `ci-push-checks-workflow-paths.unit.test.ts`,
  which pins path by path that each one still selects the check that replaced it,
  and fails 8 cases with the `SHARED_INPUT_PATTERNS` line removed.

### The wrapper fuzz sidecar's target cache built 2026-12-06T21:55Z

Status:
unapproved and non-final.
A Pi round built it on 2026-12-06 in its own worktree,
and no review by another vendor has read it.

"The cache" above keeps a target cache for the wrapper's fuzz compile only if it pays.
It pays,
so it is built:

- Two rented OVHcloud `b3-16-flex` machines,
the size closest to a GitHub `ubuntu-latest` runner,
ran the two cargo lines of `//package/git-policy/cli.fuzz:lint:types` on `git archive` of `99f6f62f55`.
Cold,
  `cargo check` took 126 s and 142 s plus 1 s of Clippy;
from the entry restored over an empty build folder,
with a tree unpacked at the run's own moment as a checkout gives it,
it took 44 s and 51 s plus 1 s of Clippy.
- The folder is 747,810,816 and 748,027,904 bytes (713 MiB) in 3,569 files,
and its entry is 265,416,704 bytes (253 MiB) compressed with `actions/cache`'s own words,
  `zstd -T0 --long=30`.
- The restore costs 2 to 15 s,
from this repository's own restore steps
(172 MiB in 2 s,
  530 MiB in 10 s,
  931 MiB in 16 s,
  129 MiB in 7 s,
runs 47687441094,
  47451018990 and 47446746918).
So a run that hits saves 83 to 92 s of 127 to 143 s on that machine,
and about 135 to 145 s of the runner's 230 s step once the measured warm-to-cold ratio is applied.
- Of the 947 first-parent commits of the last 14 days that select the check,
848 would restore the exact entry,
38 the newest entry of the same toolchain,
and 61 no entry of their toolchain.
- The entry is under the 650 MB one-entry limit,
and the family keeps one entry per ref in `cache-prune.yml`.
The measurements and the key are in [the caching policy](../decision/ci-caching.md),
"Amended on 2026-12-06:
  the wrapper fuzz sidecar's build folder is cached".
- `1954aa2797` amends the policy first,
  `0191e9d8b3` adds the restore and save steps
to `.github/workflows/push-checks.yml` and the family to `cache-prune.yml`,
and the shape test's two cases failed before the steps existed
(`expected -1 to be at least +0` and `expected -1 to be above 25`) and pass after them.
On the merged tree the core-exec build,
  `lint:types` and the 14 push-checks suites pass,
and the linter reports no error finding on the changed files.

Open:
- No run of `.github/workflows/push-checks.yml` has restored or saved the entry yet,
so its restore and save on a runner are still estimates from the steps named above,
and the saving on a runner is an inference from the rented machine.
- The 230 s step is the number this plan recorded;
the plan's own 165 s figure was older.
- Nothing here is approved or final.

### The lint check's two exemptions built 2026-12-06T19:11Z

Status:
unapproved and non-final.
A Pi round built it on 2026-12-06 in its own worktree,
and no review by another vendor has read it.

The owner's answers of 2026-12-06T18:54Z are built here:
"Exempt the two (Recommended)" and "Keep building (Recommended)".
`package/monorepo-task/core-exec/src/ci-push-checks-lint-exemptions.ts`
(renamed `package/monorepo-task/core-exec/src/ci-push-checks-lint-judgement.ts` on 2026-12-27,
when the exemption was removed)
holds exactly two families as data,
each with the condition that matches it,
the records that decide it and what removes it,
and the lint step prints every finding the linter wrote and then decides its own status from them.

- `core/processing-failure` whose message starts `rust/avoidable-closure could not check this package:`,
  while `dylint_linting` 6.4.0 does not compile on the nightly `toolchain.lock.json` pins
  (`package/linter/monochromatic-lint-closure/README.md`,
  `package/linter/monochromatic-lint/doc/dylint-on-this-machine-2026-11-29/README.md`);
  removed when an upstream `cargo-dylint` release compiles on that nightly.
- `rust/folder-uses-links` and `rust/max-lines` findings under `package/git-policy/cli/`,
  until the crate split
  (the package debt page of that day,
  since deleted;
  `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`,
  `doc/planning/cli-git-source-layout-target-tree.md`).

The step fails when an error finding outside the two is left,
and passes otherwise.
Five things still fail it with their reason:
output it cannot read as findings,
a linter that ended in any way that is no completed lint,
the linter's status 3,
which means `rust/avoidable-closure` never ran for want of its Dylint driver,
a status 2 with no processing-failure finding printed,
and a status 1 that printed no finding.
Every run prints each family's count,
the condition it matches,
its records and what removes it,
and says when a family absorbed nothing,
which is no failure.
The check's marker is due a bump to `ci-push-checks-static-changed-v3`,
because a pass now means no error finding outside the two families,
where a `v2` pass meant the linter itself ended 0.
This round did not bump it:
the workflow's own record step names `v2` in its `name:`,
the plan refuses a workflow whose record steps disagree with the catalogue,
and the brief keeps the workflow file out of this round.
The coordinating session bumps both together,
or lets it ride,
which costs nothing today:
no `v2` record can exist,
because the check has never passed.

Measured 2026-12-06 on this checkout,
whole tree.
The linter printed 135,379 findings and ended with status 2:
946 error findings and 134,433 warnings.
The two families absorbed 80 of those errors:
28 processing failures from the closure rule,
38 `rust/folder-uses-links` and 14 `rust/max-lines`.
The other 5 `rust/max-lines` findings sit in `package/linter/monochromatic-lint` (3)
and `package/music-player/truepeak-core` (2),
which the exemption leaves alone.
866 error findings are outside the two families,
so the step is red on a whole-tree range until the debt rounds land,
which the plan already expects.
The step's own program,
run as the workflow runs it with `SINCE=whole-tree`,
printed the linter's 135,380 findings,
absorbed 28 and then 52 in the two families,
counted the 866 outside them in its failure line and named the first five,
and ended with status 1.
Run three times on this checkout,
as the code changed and again at the branch's tip,
it took 29 s,
75 s and 57 s,
while other rounds were building,
so the time is what this machine gave and not a claim about the step's cost.
The counted numbers were the same in all three,
and so was its status.

Red first:
before the wiring,
`ci-push-checks-lint-files.unit.test.ts` failed three of its four new cases,
`expected 2 to equal +0` at the exempted-only range and at the exempted-only whole tree,
and `expected undefined to be an instance of Error` where the step now refuses output it cannot read.
The fourth already answered 1 before the change,
because any linter red was a step red,
and it stays as the guard that one error finding outside the families still fails.
With them,
`ci-push-checks-lint-exemptions.unit.test.ts`
(named `ci-push-checks-lint-judgement.unit.test.ts` since 2026-12-27)
holds 13 cases over the reader,
the two families and the judgement.

Open:
- No run of `push-checks.yml` has exercised the step on GitHub.
- The `quick` job's toolchain step is the other round's work.
  Until it lands,
  a `.rs` range passes through the first family
  (removed by the amendment below).
  (Corrected 2026-12-06T19:28Z:
  this entry said a runner with no `cargo-dylint` fails with status 3.
  A run with `cargo-dylint` absent skipped the closure rule with a warning and ended with status 0;
  status 3 is the linter's driver-gap status,
  for a machine that has `cargo-dylint` and no driver.)

Amended on 2026-12-15T22:01-05:00 by the round of issue 6643:
the closure family was removed from the exemptions,
because Dylint 6.6.0 and the library's local fix now compile on the locked nightly,
and because a rule that could not run is no pass.
A `core/processing-failure` from `rust/avoidable-closure` now fails the step,
and the linter prints a closing line on standard error naming every rule it could not run,
its plain cause and what to do.
The measurements above stay as the 2026-12-06 record they are.

## The gate read of the plan

A Claude Sonnet subagent read the plan and every file it rests on on 2026-12-06,
finishing at 11:52Z after 302 tool calls:
a same-vendor second pass,
not an independent review.
Its findings and what became of each:

- High,
  the range had no safe start:
  the record's 998 "successful" runs all skipped the checks,
  and the profile has never passed.
  Taken:
  a passing,
  stamped baseline,
  reds stay selected,
  and step zero.
- High,
  "only when its package changed" misses dependencies and the container ledger's tree-wide input.
  Taken.
- Medium,
  `ci-scope.ts` scopes merge groups only.
  Taken:
  a new tested program.
- Medium,
  scoping the drift checks saves nothing.
  Taken.
- Medium,
  the `catalog-specifiers` path filter contradicts the recorded answer "CI home:
  a separate always-run workflow on push and pull request to main" (`doc/handover/catalog-specifier-policy.md`,
  "Last design round (user answers)"),
  misses the installer files its action runs,
  and skips silently past GitHub's 3,000-file diff limit.
  Withdrawn from the plan and put to the owner in round four.
- Medium,
  a platform subset breaks `checksums` and `release`.
  Taken.
- Medium,
  a documents-only run could bill two minutes.
  Taken:
  setup steps follow the selection.
- Medium,
  the trust cache would be a new unpruned family.
  Taken.
- Low,
  the prune pass needs a fail-safe "gone",
  the concurrency exception is unstated,
  two unit tests and the shell cap constrain the rewrite,
  "Decided" labels overstated the owner's words,
  Scorecard's job wiring and supported triggers,
  and the `forbidden-strings` fetch needs its own command.
  Taken.
- Its better options:
  a daily whole-profile run (taken),
  a dispatch first (taken as step zero),
  scoping only the expensive steps (taken),
  and making branch dispatches of the music player release restore-only,
  which changes the caching policy's "Save only on `main` and on dispatch":
  put to the owner in round four.

### Round four, asked 2026-12-06

- Whether `catalog-specifiers` stays an always-run check or runs on its inputs plus once a day.
- Whether branch dispatches of the music player release stop saving build caches.

### Round four, answered 2026-12-06T12:16:06Z

- How `catalog-specifiers` runs:
  "Inputs + daily (Recommended)":
  it runs when a manifest,
  its settings file,
  the toolchain lock,
  its installer files or its own workflow changes,
  plus one full check a day.
  This replaces the design round's "CI home:
  a separate always-run workflow on push and pull request to main" (`doc/handover/catalog-specifier-policy.md`,
  "Last design round (user answers)").
- Whether branch dispatches of a release save build caches:
  "Restore only (Recommended)":
  a dispatch from a branch restores `main`'s caches and saves none,
  which changes the caching policy's "Save only on `main` and on dispatch" to saving on `main` alone.

### Confirmation asked, answered 2026-12-06T12:31:19Z

"Not yet.
I was also thinking how so many jobs are separate jobs in separate workflows when they can reuse one checkout,
and the like."

### What separate jobs cost, measured 2026-12-06T12:32Z

GitHub bills each job rounded up to a whole minute,
and each job here makes its own checkout and its own setup.

- A push to `main` starts `forbidden-strings`,
  `catalog-specifiers` and the gates of `advisory-core` and Scorecard as four workflows,
  two of them with a checkout of 28 to 49 s,
  and each fuzz or package workflow whose paths changed adds its own job and checkout.
- `cargo-publish.yml` started 17 or 18 detect jobs in each of its 3 runs,
  one per crate,
  each with its own checkout:
  17 or 18 billed minutes per run spent learning which crate changed,
  and 427 to 588 s of checkout per run.
- `site-publish.yml` ran 8 jobs with 7 checkouts in run 47640041787,
  237 s of checkout and 16 billed minutes.
  Its AWS and Fastly jobs each hold their own cloud role,
  a separation that keeps one credential out of the other job.
- The `forbidden-strings` scan keeps its place by "the head of a successful `push` run of this exact workflow"
  ([the watermark decision](../decision/forbidden-strings-ci-scan-watermark.md)),
  so a shared job has to keep each check's last passing commit apart,
  or one check's red would hold the scan's place back.

### Round five, asked 2026-12-06

- Whether the per-push checks share one workflow and one checkout.
- Whether `cargo-publish.yml`'s per-crate detect jobs become one in this work.

### Round five, answered 2026-12-06T12:40:12Z

"Prior art?"
to both questions.

### Prior art, read 2026-12-06T12:41Z

Each quotation was found in the fetched page and again in the page rendered by `agent-browser`.

- rust-lang/rust runs "a single workflow defined in .github/workflows/ci.yml",
  whose first step runs `citool`,
  which "dynamically generates the specific CI jobs that should be executed"
  ([rustc dev guide, "CI workflow"](https://rustc-dev-guide.rust-lang.org/tests/ci.html#:~:text=with%20a%20single%20workflow%20defined%20in)).
- `dorny/paths-filter` sets one output per path filter,
  and later steps and jobs read them:
  "run only if some file in 'src' folder was changed"
  ([its README](https://github.com/dorny/paths-filter#:~:text=run%20only%20if%20some%20file)).
- Nx's `nx-set-shas` takes the base of an affected-only run from "the last successful workflow run on the main branch"
  ([its README](https://github.com/nrwl/nx-set-shas#:~:text=How%20to%20find%20the%20last%20successful%20workflow%20run%20on%20the%20main%20branch)),
  the same idea as this repository's `forbidden-strings` watermark.
- `re-actors/alls-green`:
  "you can make a single `check` job listing all of the other jobs in its `needs` list"
  ([its README](https://github.com/re-actors/alls-green#:~:text=you%20can%20make%20a%20single)).
- cargo-dist starts every release with one `plan` job:
  "dist calculates which builds to run,
  and which platforms to build for"
  ([its CI chapter](https://axodotdev.github.io/cargo-dist/book/ci/index.html#:~:text=dist%20calculates%20which%20builds%20to%20run)).
- release-plz releases a whole Cargo workspace from one job that "publishes the unpublished packages"
  ([its quickstart](https://release-plz.dev/docs/github/quickstart#:~:text=publishes%20the%20unpublished%20packages)).
- In this repository:
  `advisory-core.yml` already runs many checks in one job with `continue-on-error` and a final step that fails it;
  `music-player-release.yml` and `ide-release.yml` each start with one `detect` job.
- The owner's correction of 2026-10-26,
  recorded in `doc/handover/mise-free-ci-migration.md` as "avoid third-party actions where possible",
  points these patterns at a tested Node program of this repository rather than at the actions above.

### Round five, asked again 2026-12-06 with the prior art

### Round five, answered again 2026-12-06T12:43:29Z

- One workflow for the push checks:
  "Quick + heavy job (Recommended)",
  with its stated amendment of the watermark decision.
- One detect job in `cargo-publish.yml`:
  "Merge now (Recommended)".


## The second gate read

A fresh Claude Sonnet subagent read the round five amendments and every file they touch,
finishing 2026-12-06T13:11Z after 373 tool calls:
a same-vendor second pass,
not an independent review.

- High,
  the per-check record had no store,
  and the obvious ones fail or are rejected by the watermark decision.
  Taken:
  step conclusions through the jobs API,
  push-on-`main`-only writes,
  ancestry,
  a semantics marker per check,
  recording after the result,
  re-stamping unselected checks,
  and a control run first.
- High,
  a red quick check would skip every heavy job.
  Taken:
  the quick job never fails on a result;
  the last job turns results into the status.
- Medium,
  one concurrency group lets pushes cancel the daily run,
  and contradicts the CI provider decision.
  Taken.
- Medium,
  a failed record read would start full runs on other operating systems.
  Taken.
- Medium,
  the daily run "starting everything",
  and builds and tests for every changed package,
  went past the owner's words.
  The daily run is narrowed to the full `catalog-specifiers` check and the Linux advisory profile,
  and the builds and tests to the fast subsets' tasks;
  both wider forms are put to the owner in round six.
  The "one billed minute" for a documents push is now a figure to measure.
- Medium,
  the heavy selection dropped paths the replaced workflows watch today.
  Taken:
  their `paths:` lists carry over,
  pinned by a test.
- Medium,
  the `cargo-publish.yml` merge:
  a pinned unit test,
  output names that fail silent,
  failure isolation,
  the shell ratchet,
  the registry as one source,
  and the shared concurrency group.
  Taken.
- Medium,
  the new workflow file starts at the shell cap's default budget,
  while the scan's steps are 58 lines of shell that a 2,996-line Rust suite runs by step name
  (`package/forbidden-strings/cli/tests/ci_scan_scope.rs`).
  Put to the owner in round six.
  The scan's rules file readable by later steps:
  taken (the scan runs first and its file is deleted).
- Low,
  a whole working tree for the whole-tree arm,
  `rust-catalog.toml` as a frozen-lockfile input,
  one looping heavy Linux job instead of a matrix,
  and the records to amend.
  Taken.
  A record keyed by the hash of a check's inputs and kept in the cache was offered as another store;
  it is not taken,
  because cache entries leave after seven idle days and under the cap.
- Corrected:
  the detect jobs number 17 in each of the four newest runs,
  not "17 or 18".

### Round six, asked 2026-12-06

- Whether the scan's shell steps are ported to Node with their Rust suite,
  or keep their shell budget under the new file's name.
- Whether the daily run also starts the jobs on other operating systems.
- Whether the push workflow builds and tests every package a push touches,
  beyond the fast subsets.

### Round six, answered 2026-12-06T13:15:22Z

- The scan's shell steps:
  "Port to Node (Recommended)":
  the four scan steps become a tested Node program,
  the cases of `package/forbidden-strings/cli/tests/ci_scan_scope.rs` are ported to test it,
  and the Rust suite is deleted once every case is shown to live in the new tests.
- The daily run and the jobs on other operating systems:
  "Include other OSes only where relevant."
  Read here,
  for the owner's confirmation,
  as:
  the daily run starts a macOS or Windows job when anything it depends on changed during the day
  (its package,
  the packages it depends on,
  or a shared input),
  and skips it on a day when nothing of that changed.
- Builds and tests of every touched package:
  "Later proposal (Recommended)":
  this work selects among the 11 tasks the fast subsets run today.
  Widened for unit tests by "Amended on 2026-12-24:
  every TypeScript package's unit tests".

### Confirmation, answered 2026-12-06T13:24:40Z

"Yes,
build it (Recommended)",
with the reading of "only where relevant" stated in the question.
The planning file stays unapproved and non-final until the owner approves the outcome.

### Not in this work

- Checks inside the commit through the Git wrapper (round three).
- A rented or self-hosted runner,
  and a setting to move to one (round three).
- Moving the largest files out of the tree (round two,
  "Not now").
- A new `AGENTS.md` rule on asking the owner (round two,
  "Don't").

## Measured again over 241 pushes, recorded 2026-12-16T17:46:38-05:00

The owner,
on 2026-12-16:
"Weed out more waste."

Read:
the newest 1,000 runs GitHub lists,
of which the push checks span 2026-12-16T01:14Z to 22:38Z,
with the step times of every job.
A job that was replaced while it waited for a runner is left out:
those waits add up to 10.2 hours and cost no runner.

The runners worked 62.2 hours,
72.5 as GitHub would bill them.

- The quick job took 68% of it,
  and the Oxlint step alone 1,928 minutes in 108 runs.
  Since the merge of 17:22 that day it is a job of its own that lints what changed and what was red.
- The heavy Linux job took 11%:
  30 runs of about 14 minutes.
- Four small Linux checks took 548 minutes for 122 minutes of work of their own.
  The filesystem identity check needed less than a minute of work in 109 jobs,
  and the semantic bridge 7 minutes in 107.
  The rest is the checkout (median 34 s) and the setup of node (median 19 s) that each job makes for itself.

### The plan started each check at its oldest pass

The reader of the records walks the last 20 runs from the newest to the oldest.
Each older run wrote its commit over the one a newer run had given,
so a check started at the oldest pass among those runs,
and nearly every check counted as changed on nearly every push:
the filesystem identity check was started by 228 of 238 pushes.
It stood so since the plan was built (`55e347484d1`,
2026-12-06).
Mended in `b3bbad68485`,
with a test that fails without the mend.
Eleven pushes with the mend (22:46Z to 22:59Z) started hardly less,
read 2026-12-16T18:02:43-05:00:
the heavy Linux job and the two env-local-json jobs in all eleven,
the filesystem identity and the semantic bridge in seven.
The second cause is how far the plan looks back.
It read 16 to 19 runs and found a pass for 11 to 16 of the 33 checks,
because twenty runs are less than an hour on such a day,
and a heavy job that waits is replaced by the next push before it can pass.
A check without a known pass reads its whole tree,
so it starts.

### `npm-release.yml`

The job compiled the Git wrapper on every run (2 min 55 s with its cache restored);
it fetches the released one in one second now (`17121bcc649`).
A job of its own checked out the repository and set up node,
74 seconds,
to decide in one second whether the next job runs;
that is one job now (`66d0c8a3acf`).

### Left open

- `pnpr-publish.yml` failed on all 14 runs of that day and has not succeeded since 2026-11-20T02:51:44Z.
- Whether the four small checks share one job,
  which the numbers after the mend decide.

## Measured again over 392 pushes, recorded 2026-12-17T04:03:00Z

Status:
unapproved and non-final;
written by the round of 2026-12-17,
with the measurements and the decision in
[the package's push-checks plan](../../package/monorepo-task/core-exec/README.md#a-push-every-minute).

Over the day 2026-12-16T04:03Z to 2026-12-17T04:03Z,
392 push runs of `push-checks.yml` on `main`:

- Quick jobs:
  392 of 392 ran,
  wait p90 856 s and max 1,411 s,
  3,244 runner minutes,
  3,477 billed minutes,
  68 percent of the workflow's runner minutes.
- Heavy Linux:
  361 of 392 cancelled while waiting for a runner,
  30 got a result (all `success`),
  last at commit `fc946f06b5`,
  completed 04:02:24Z.
- Account-wide:
  at most 20 concurrent jobs (the limit),
  118 minutes at that limit,
  7,266 billed minutes that day.

The change built:
the quick job keeps one run and one waiting under `cancel-in-progress: false`,
so a waiting quick job a newer push overtook is replaced before it bills a runner,
and a replaced quick job reads green with its checks moved to the later run.
Replaying the measured push times and quick durations saves about 1,260 to 1,464 billed minutes a day
at the current push rate
(298 in the 5 h 41 m after the Oxlint split;
122 in the newest 2 h),
and `src/ci-push-checks-many-pushes.unit.test.ts` holds sixty pushes and the newest state's result.

## Amended on 2026-12-24: every TypeScript package's unit tests

Status:
unapproved and non-final;
**Written by Claude**.
The owner accepted none of the choices under this heading.

The owner,
on 2026-12-24:

> Currently our CI setup isn't good enough or expansive enough and many violate our own rules.
> Fix it.

and:

> many packages don't even have any form of CI,
> which violates multiple rules.

These words are newer than the answer of 2026-12-06 that chose builds and tests among the fast subsets' tasks,
and widen it for unit tests.
Read here,
taken with the owner's veto open:

- A push tests every TypeScript package it can have changed,
  found from the package's own `BUILD` file,
  never from a list of packages to include.
- Runner minutes are still counted as if billed,
  so a push runs only what it can have changed,
  and the daily run covers the whole tree.

How it is built:
[the package tests check](../../package/monorepo-task/core-exec/README.md#the-package-tests-check).

## Amended on 2026-12-24: every changed TypeScript package's type check

Status:
unapproved and non-final;
**Written by Claude**.
The owner accepted none of the choices under this heading.

- A push type checks every TypeScript package it can have changed,
  the packages that read it through others included,
  and a type error turns the run red and names the package.
- The type check runs in the package tests job,
  before the package's tests,
  so what both need built is built once.
- The Oxlint package check already reports compiler errors for the files it lints (`typeCheck: true`),
  so a changed package is now checked by the compiler twice.
  Whether one of the two stops doing it is open.

How it is built,
and the measurements:
[the package tests check](../../package/monorepo-task/core-exec/README.md#the-package-tests-check).

## Amended on 2026-12-24: every Rust crate's tests

Status:
unapproved and non-final;
**Written by Claude**.
The owner accepted none of the choices under this heading.

The owner's words of 2026-12-24 under "Amended on 2026-12-24:
every TypeScript package's unit tests" widen the tests the push checks run.
Read for Rust,
taken with the owner's veto open:

- A push tests every Rust crate it can have changed,
  by the crate's own `test` target,
  or its `test.unit` target running Cargo where it declares no `test`,
  found from its `BUILD` file and never from a list of crates to include.
- A crate another check already tests is left to that check.
- The daily run tests every crate,
  as it starts every Linux check over the whole tree.

How it is built,
what it measured and what a cache would cost:
[the Rust tests check](../../package/monorepo-task/core-exec/README.md#the-rust-tests-check).

## Measured on 2026-12-25: leaving large files out of a checkout is not worth it

Every job of the push checks downloads the whole tree,
56,231 files and 930 MB of contents,
in 38 to 73 s.
The answer "The per-push checkouts fetch only what each check reads" was built for small jobs only,
so the larger ones were measured next.

A rented machine (2 processors,
4 GB) made the checkout as `actions/checkout` does,
in turns,
two rounds:

- the whole tree:
  44.6 and 43.5 s;
- without the design pages of the music player and the evidence of the audits,
  28.6 percent of the bytes in 1,981 files:
  47.7 and 47.4 s,
  slower than the whole tree;
- without all of `doc/` as well,
  47 percent of the bytes in 12,456 files:
  34.7 and 34.2 s,
  21.8 percent less.

So the time follows the number of files and the extra requests of a partial clone,
not the bytes.
Ten seconds in jobs of 2 to 20 minutes do not pay for a pattern in each of them
that breaks a check whenever it starts to read a file the pattern leaves out.
**Written by Claude**:
the session dropped it at the limit it had set before measuring,
a third of the step.
The owner has not judged it.

## Measured on 2026-12-26: the browser picker's window test without optimization is not worth it

`package/browser-selector/desktop-app` builds its tests in debug and its window test in release.
Letting both use a `test` profile that inherits `release` with `opt-level = 0` made one build of the two:
the job's part of this package took 320 and 421 seconds (runs 51909137867 and 51913045474)
where it took 468 (run 51904811099),
and a cold build on a rented machine with four processors 130 seconds instead of 295.

It was not taken,
because the same target holds the speed test of a link,
which would then time a program nobody uses:
the first link takes 0.94 times the control instead of 0.34,
so the bounds had to grow from 0.51 to 1.41 and from 0.11 to 0.56,
and a delay has to be about three to five times as long before the test sees it.
The package's window test runs a few times a day.
**Written by Claude**:
the session weighed one to two and a half minutes for each such run against that.
The owner has not judged it.
