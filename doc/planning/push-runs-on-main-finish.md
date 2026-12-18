# Push runs on main finish

Status:
unapproved and non-final,
written by the round of 2026-12-18T15:57:00+00:00,
built by the round of 2026-12-18T16:16:17+00:00:
Option A's workflow-level concurrency,
the toml-edit fuzz step bound and the status job without job-level replacement.
Checked:
the workflow runs and jobs of `push-checks.yml` on `main` from 2026-12-16T15:36:00+00:00 to 2026-12-18T15:36:00+00:00
through the GitHub Actions API,
read at 2026-12-18T15:57:00+00:00;
`.github/workflows/push-checks.yml` at `81d3d942b3c`;
the push-checks planning programs in `package/monorepo-task/core-exec/src/`;
the decision and planning pages named under "What was read".
After the build:
the push-checks status,
many-pushes,
workflow and heavy Linux loop tests,
`task-run //package/monorepo-task/core-exec:lint:types`,
and the repository workflow lint
`mise run lint:monochromatic-lint -- .github/workflows/push-checks.yml` at the built commit `8ae8fb683f8`.
No other-vendor review has read this page.
Open:
no workflow run was dispatched from this branch;
the coordinating session merges it and watches the first runs on `main`,
and no issue number appeared in the brief.

## What was read

- `.github/workflows/push-checks.yml`,
  whole.
- `doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md`,
  its owner answers and its measurements.
- `doc/decision/ci-provider.md`,
  `doc/decision/ci-caching.md`,
  `doc/troubleshooting/simultaneous-cargo-publish-rehearsals-cancelled-before-any-job-starts.md`.
- `package/monorepo-task/core-exec/README.md`,
  especially "The push-checks plan",
  "A replaced waiting job",
  "A push every minute" and "The carried record chain".
- `package/monorepo-task/core-exec/src/ci-push-checks-status-logic.ts`,
  `ci-push-checks-status-annotations.ts`,
  `ci-push-checks-status-replaced-quick.ts` and `ci-push-checks-status.ts`.
- GitHub Actions runs and jobs of `push-checks.yml` on `main` in the 48-hour window,
  through `gh api` for each run's jobs;
  and the annotations of selected cancelled jobs through the check-runs annotations endpoint.

## The owner's counting rule

`rg --ignore-case 'as if billed' doc/` finds
`doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md:367`:

> with every runner minute counted as if billed.

The same page records the owner's answer that it reads (lines 194 to 196):

> "We have to prepare for a future where runner minutes aren't."
> Read here as:
> count runner minutes as if they were billed,

The comment in `.github/workflows/scorecard.yml:10` repeats the rule:
"the owner counts runner minutes as if billed".
Every runner minute below is therefore reported with GitHub's rounding to whole minutes per job
and the raw runner time beside it.

## Measured over the 48-hour window

Window:
2026-12-16T15:36:00+00:00 to 2026-12-18T15:36:00+00:00.

- `push-checks.yml` had 801 runs on `main`:
  799 started by a push and 2 by the daily schedule.
- Of the 799 push runs,
  737 were cancelled,
  60 completed without cancellation
  (all 60 concluded `failure`),
  and 2 were still in progress at the snapshot.
  No push run concluded `success` in the window.
- Pushes came a median 57 s apart,
  p90 292 s apart,
  with a mean gap of 193 s.
- The 60 non-cancelled runs took,
  from creation to update:
  minimum 147 s,
  median 1,470 s (24.5 min),
  p90 2,649 s (44.2 min),
  maximum 4,238 s (70.6 min),
  mean 1,353 s.
  44 of those 60 had a heavy Linux job with a runner;
  their median run was 1,597 s (26.6 min).
- Successful job durations in the window:
  quick checks median 140 s (p90 1,115 s),
  heavy Linux checks median 1,078 s (18.0 min,
  p90 1,441 s),
  Oxlint package lint median 378 s (p90 1,526 s),
  Linux host evidence checks median 148 s,
  one status for this commit median 8 s.
  A run with a selected heavy check therefore takes about 20 to 27 minutes.
- All 797 completed push runs spent 7,413 raw runner minutes and 8,784 billed runner minutes.
  The 60 finished runs spent 1,274 raw and 1,428 billed minutes,
  an average of 23.8 billed minutes each.
  The 737 cancelled runs spent 6,139 raw and 7,356 billed minutes,
  84 percent of the workflow's billed minutes,
  an average of 10.0 billed minutes each,
  with minimum 1,
  median 6,
  p90 26,
  maximum 122 billed minutes.
- Cancelled runs by billed minutes:
  1 minute:
  179 runs;
  2 to 5:
  178;
  6 to 9:
  168;
  10 to 19:
  57;
  20 to 39:
  147;
  40 to 59:
  3;
  60 or more: 5.
- The 7,356 billed minutes inside cancelled push runs were spent by:
  quick checks 3,483,
  heavy Linux checks 1,200,
  Oxlint package lint 1,018,
  one status for this commit 737,
  Linux host evidence checks 504,
  env-local-json reader against real sops and age 135,
  env-local-json reader container matrix 111,
  readonly semantic bridge host evidence (linux) 88,
  filesystem identity host evidence (linux) 80.
- In those 737 cancelled runs,
  558 quick jobs concluded `success`,
  179 quick jobs were cancelled while waiting with no runner,
  and the last status job concluded `success` in 176 runs
  and `failure` in 561 runs.
  The 176 green cancelled runs are the "moved to a later run" and
  replaced-quick-job case described under "What a cancelled run leaves".
- Every completed push run ran the status job:
  797 billed minutes for 797 jobs,
  8 s median duration.

### The heavy job stopped finishing at 06:58

From 2026-12-18T06:58:27+00:00 the heavy Linux job's runner slot has been occupied by jobs that never ended:
five push runs and one schedule run reached the job's 90-minute timeout
(`timeout-minutes: 90`,
`.github/workflows/push-checks.yml:567`) inside the step "Run the toml-edit fuzz smoke,
the conformance suite and the coverage gate" (`.github/workflows/push-checks.yml:704`),
after printing `fuzzing src/emit.property.unit.test.ts`
(run 50289034291,
job 155116904728,
2026-12-18T13:15:54+00:00;
cancelled at 14:30:16+00:00).

- The five push runs with a timed-out heavy job:
  50242452448 (06:58:27 to 08:28:41),
  50255047808 (08:28:47 to 09:59:01),
  50257554979 (09:59:08 to 11:29:23),
  50276284680 (11:29:25 to 12:59:42),
  50289034291 (13:00:04 to 14:30:20).
  Each billed 91 minutes for the heavy job alone,
  455 billed minutes for nothing.
  The schedule run 50276460644 repeated the same timeout
  (10:32:09 to 12:02:24),
  another 91 billed minutes.
  The job annotations are "The job has exceeded the maximum execution time of 1h30m0s",
  which is not GitHub's replacement message,
  so each run stays red for those checks.
- The last completed non-cancelled push run is 50241008589,
  created 2026-12-18T06:34:02+00:00 and updated 06:58:35+00:00,
  conclusion `failure`.
  The first push run created after it was 50242452448 at 07:01:11,
  whose heavy job hit the timeout.
  After the last finish:
  40 push runs,
  of which 38 are cancelled and 2 were in progress at the snapshot.
- Between 2026-12-18T10:29:00+00:00 and 15:24:59+00:00,
  the interval named in the brief:
  11 push runs started.
  At 15:24,
  10 were cancelled and 1 was still in progress
  (50324670951,
  later cancelled at 15:41:11).
  Of the 10 cancelled runs,
  5 ended red on quick checks
  (50288989331,
  50289034291,
  50325026259,
  50325611520, 50326125991) and 5 ended green because their quick job was replaced
  (50324965463,
  50325215018,
  50325543928,
  50325774328,
  50325802179).
- Checked against GitHub:
  `branches/main/protection` reports no required status checks
  (`required_status_checks.checks: []`,
  `contexts: []`).
  A red or absent status therefore blocks no merge on its own.

## How the current design came to cancel

- `9a0ae23e0fb` (2026-12-06T10:43:36-05:00) created `push-checks.yml`:
  the quick job took no concurrency,
  with the comment "No concurrency on this job:
  a push must never lose the checkout that decides what it needs";
  every heavy job got one running and one waiting
  (`cancel-in-progress: false`,
  group `${{ github.workflow }}-<job>-${{ github.event_name }}-${{ github.ref }}`).
  The reason recorded in the commit and package README is
  that a push queues behind the push before it instead of billing two runners for the same work,
  and a replaced waiting job loses nothing because the next run covers its range.
- `7a33ffe772` (2026-12-06T12:42:44-05:00) added the owner's "Not red (Recommended)" answer of 2026-12-06T17:28Z:
  a cancelled job is green only when its check-run annotation is exactly
  `Canceling since a higher priority waiting request for <group> exists`
  (`ci-push-checks-status-logic.ts:232` to `:253`,
  `replacementOf` at `:320`);
  its planned checks print as `moved`,
  and a replaced quick job prints one sentence that the later run covers every check
  (`ci-push-checks-status-replaced-quick.ts:16`).
- `bf52c8ed7a1` (2026-12-16T16:55:05-05:00) moved package lint into its own
  `oxlint-packages` job with its own one-running-one-waiting group
  (`.github/workflows/push-checks.yml:529` to `:531`).
- `63f25325028` (2026-12-16T20:11:20-05:00) merged the four Linux host-evidence jobs into one job with one group
  (`.github/workflows/push-checks.yml:804` to `:806`).
- `71090837127` (2026-12-16T23:35:17-05:00) gave the quick job its own one-running-one-waiting group
  (`.github/workflows/push-checks.yml:46` to `:48`),
  after measuring a day of 392 pushes:
  all 392 quick jobs got runners and took 68 percent of the minutes,
  while 361 of 392 heavy jobs and 217 of 234 Oxlint jobs were cancelled
  while waiting.
  The replay estimated that replacing waiting quick jobs saves 1,260 to 1,464 billed minutes a day.
- GitHub's `concurrency` queue default is one pending request per group.
  An arriving run replaces the pending one;
  `cancel-in-progress: false` protects only the running job
  (`doc/troubleshooting/simultaneous-cargo-publish-rehearsals-cancelled-before-any-job-starts.md:15`).

The arithmetic of pushes a median 57 s apart against a job that takes 18 minutes:
a waiting heavy job is replaced by every newer push before the running heavy job ends,
so only the newest wait can start when a slot frees.
While the heavy job hangs for its 90-minute timeout,
it holds the only running slot,
and every waiting job and every waiting quick job behind it is replaced,
one push after another.
The Oxlint job has a separate one-running-one-waiting group,
but the same push rate replaces its waiting request too.
A run is reported `cancelled` as soon as any one of its jobs is cancelled,
even when its quick job and status job completed.

## What a cancelled run leaves a commit with

All cases were observed in the window's job lists and annotations:

- A replaced waiting job:
  GitHub writes the higher-priority annotation on that job's check run.
  The status job reads it with `actions: read` and `checks: read`,
  prints `moved` for each check of that job,
  and ends green when nothing else failed;
  `moved` checks are counted as planned in the summary line
  (`ci-push-checks-status.ts:72`).
  The commit has no result for those checks at its own head.
  The plan's carried pass keeps its range anchored at an older passing ancestor,
  so the next run still starts the check from there.
  Example:
  run 50326125991 (2026-12-18T15:24:44) printed
  `31 check(s) planned, 4 not needed at this commit, 18 moved to a later run`
  and still ended red because quick `lint` failed.
- A replaced waiting quick job:
  the quick job ran no step and wrote no plan;
  the status job prints the sentence "The quick job was replaced by a later run of this workflow,
  ... this commit's status is green" (`ci-push-checks-status-replaced-quick.ts:16`) and ends green.
  No check of that commit ran at all.
  This was 5 of the 10 cancelled runs between 10:29 and 15:25
  (50324965463,
  50325215018,
  50325543928,
  50325774328,
  50325802179).
- A quick check that failed:
  the run ends red with the failed quick check named
  and the replaced heavy and Oxlint checks still counted as moved.
  That was the other 5 of those 10 runs.
- A timed-out job:
  its annotation is the maximum-execution message,
  not the replacement one,
  so its checks stay red and its partial records are the only passes written before the cancellation.
- No finished run in the window was green:
  all 60 non-cancelled runs concluded `failure`.
  The green statuses of 176 cancelled runs rest on later runs
  that were themselves cancelled or replaced.

## Options that let a run finish within the current runner-minute budget

The current budget,
measured over the window:
8,784 billed minutes per two days for 799 push runs.
Every option below also needs the toml-edit fuzz hang fixed
and a step-level bound on that fuzz step,
because otherwise the heavy slot hangs for 90 minutes under any queue shape.
The time estimates below are estimates from the measured job durations,
marked as such,
not live measurements of a changed workflow.

### Option A: one running and one waiting at workflow level

How it works:
move `concurrency` from every job to the workflow:
one group `push-checks-<event>-<ref>`,
`cancel-in-progress: false`,
`queue` left at its default.
GitHub then allows one whole run to execute
and one newer run to wait;
a newer push replaces the waiting run before any of its jobs start,
while the running run keeps its group through every job
and finishes all of them.
Keep the plan,
the carried record chain and the status job from the finished run.

- Pros:
  a run that starts finishes every job it selected;
  no job of a running run is replaced while a newer run waits;
  replaced waiting runs cost zero runner minutes;
  the measured full run takes a median 24.5 min and billed 23.8 min,
  so two days hold about 108 to 117 completed runs at roughly 2,600 to 2,800 billed minutes,
  or up to about 3,600 if a separate one-minute-per-push status job is kept;
  both are well under 8,784;
  it is the smallest workflow change that makes a whole run finish.
- Cons:
  commits pushed while a run is running get no status check run
  unless a small per-commit status workflow is kept
  (at 799 billed minutes per two days,
  still under budget);
  feedback arrives 20 to 27 minutes after a run starts;
  a hung step blocks every run until its timeout,
  so the fuzz hang and the step bound are prerequisites;
  the job-level groups become redundant and must not compete with the workflow group.
- What it gives up:
  the per-commit quick status and the "moved to a later run" green sentence
  for overtaken commits,
  and the fast planning result that every individual push used to get.
- Ranked first.
  It meets the finish and budget requirements directly,
  spends well under the current budget,
  and keeps the one-workflow plan and record design.

### Option B: keep a per-push quick and status workflow, serialize the heavy workflow

How it works:
split the checks into two workflows on `push` to `main`:
one runs the quick job and the status job for every push,
and one runs the heavy,
Oxlint and host-evidence jobs under a workflow-level one-running-one-waiting group.
The heavy workflow either recomputes the plan from the checkout
or reads it from an artifact the quick workflow wrote.

- Pros:
  every commit keeps a quick status and its record-writing quick work;
  the heavy workflow runs one whole set of heavy jobs at a time,
  so the heavy run finishes instead of having its waiting jobs replaced;
  the quick work's carried records still cover all changes since the previous pass.
- Cons:
  two workflows must agree on the plan and its outputs;
  the quick and status work for 799 pushes alone cost
  about 799 × (4.7 billed quick + 1 billed status) = about 4,550 billed minutes,
  and 108 to 117 serialized heavy runs at the measured 1,428 minus quick 259 minus status 60 over 60 runs,
  about 18.5 billed minutes each,
  add about 2,000 to 2,200;
  the estimated total of 6,600 to 7,000 billed minutes is under the 8,784 budget but leaves less margin,
  and a plan repeat or artifact adds more;
  a second workflow can drift from the first.
- What it gives up:
  the single workflow that decides and compares everything in one place,
  and some of the runner-minute saving.
- Ranked third.
  It keeps per-commit status and still fits the budget,
  but it costs nearly as much as today and adds a second workflow
  and a plan handoff.

### Option C: run on a schedule every 30 minutes instead of on every push

How it works:
trigger the workflow on a 30-minute `schedule` and on `workflow_dispatch`,
not on push.
One running and one waiting run are allowed by a workflow-level group.
Each run checks the newest `main` commit over the whole profile,
using carried records for the ranges where it can.

- Pros:
  no run is cancelled by a push at all;
  every run finishes and checks one tree completely;
  about 96 runs in two days at the measured 23.8 billed minutes per finished run is about 2,300 billed minutes,
  or about 3,400 if every scheduled run selects the whole Linux profile at about 35 billed minutes,
  both far under 8,784;
  it removes almost all the cancelled-run minutes and the moved-check logic from the active path.
- Cons:
  a red commit can stay undiscovered for up to 30 minutes or longer
  when a run is slow or GitHub delays the schedule;
  intermediate commits between runs are never checked at their own head;
  there is no status check run per commit;
  scheduled runs run the whole Linux profile instead of the plan's changed-only selection,
  so each run is more expensive;
  the record contract says only a push to `main` writes a record,
  so the scheduled run cannot advance the carried record chain the way a push run does.
- What it gives up:
  per-commit checks and statuses,
  the push-triggered feedback loop,
  and the plan's changed-only selection on most runs.
- Ranked second.
  It is the cheapest and simplest way to finish every run,
  but it loses the per-push trigger and delays detection by up to half an hour.

### Option D: keep the job-level design, fix the hang and bound the timeout

How it works:
leave every job's one-running-one-waiting group as it is;
fix the toml-edit fuzz hang and give that step its own timeout.
This is the current design with the 90-minute waste removed.

- Pros:
  smallest possible change and no new workflow shape;
  every commit keeps a quick status and the "moved" green sentence;
  it keeps the owner's "Not red" decision and the per-job queue exactly as recorded;
  it removes 455 billed minutes per two days of push timeouts
  (546 including the schedule run).
- Cons:
  it does not make a run finish:
  in the window before the hang the same design finished 60 of 799 push runs (7.5 percent),
  and its 176 green statuses were on cancelled runs;
  pushes a median 57 s apart still replace waiting heavy and Oxlint
  jobs long before their 18-minute and 6-minute runs end;
  total billed minutes stay near 8,329 per two days with little saving;
  a green commit still rests on a later run that may itself be replaced.
- What it gives up:
  any guarantee that the checks of a recent commit ran,
  and the budget improvement the other options get.
- Ranked fourth.
  It is safe and small but leaves the failure the brief names in place.

### Option E, rejected: `queue: max` on the heavy and Oxlint groups

How it works:
set `queue: max` on the job-level concurrency groups
(the key the troubleshooting page names for
`simultaneous-cargo-publish-rehearsals-cancelled-before-any-job-starts.md:24`),
so every waiting job waits instead of being replaced.

- Pros:
  no waiting job is ever replaced,
  every queued job eventually gets a runner,
  and runs finish in order.
- Cons:
  every one of the 799 push runs would eventually run its heavy job at about 19 billed minutes each,
  at least 15,200 billed minutes in two days for heavy alone,
  plus the current quick,
  Oxlint and status work,
  far above the 8,784 budget.
- What it gives up:
  the runner-minute budget.
- Rejected without a rank because it does not meet the "no more runner minutes than now" constraint.

### Ranking

Ranking:
A > C > B > D,
because:

- A over C:
  A keeps the push trigger and the changed-only plan selection,
  so the newest push is checked within about a full run,
  where C loses the push trigger and can wait up to 30 minutes or more
  and checks the whole profile.
- C over B:
  C finishes every run and spends about 2,300 to 3,400 billed minutes with no cancelled runs,
  while B keeps per-commit quick status at about 6,600 to 7,000
  billed minutes and adds a second workflow and plan handoff.
- B over D:
  B makes the heavy work finish and stays under the budget,
  where D keeps the replacements and the 7.5 percent finish rate.

## What this page does not do

It changes no workflow,
no workflow program and no test.
It does not diagnose why `src/emit.property.unit.test.ts` does not end under the toml-edit fuzz smoke;
it records the observed 90-minute timeouts and their cost.
It does not propose a new status convention for commits skipped by workflow-level cancellation beyond Option A's note
on keeping a small per-commit status workflow.
