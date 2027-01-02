# CI provider

Decision record for where this repo's CI runs.
Decision:
the workflows are GitHub Actions workflows,
and since 2026-12-26 the jobs that save twelve minutes or more of a run somebody may wait for
[run on Namespace machines](#since-2026-12-26-the-jobs-people-wait-for-run-on-namespace-machines).
Every other job stays on GitHub's standard hosted runners.
Providers that would replace GitHub Actions itself stay rejected below,
so they do not get re-proposed.

## Since 2026-12-26: the jobs people wait for run on Namespace machines

The owner,
on 2026-12-26:

> I just bought Namespace.so "Business" plan and logged in to nsc.
> Run everything that can save >=12min per run AND people/agents may wait for on nsc instead of gh.

> And namespace has better caching capabilities.
> Use them well.

On 2026-12-28 at about 01:49 (-05:00) the owner said what the twelve minutes are counted over:

> On "per run" - that always applies to the entire run,
> not per job/step.

And at about 01:50:

> And "could be waiting on it" is loose,
> so release jobs probably should get namespace.

So a job belongs on a Namespace machine when the whole run is over at least twelve minutes sooner with it,
and a release counts as a run somebody may wait for.
Not every job of a release goes there:
"I only said most of them probably should be",
the owner added,
so each one is judged by that measure.
For the push checks,
`whichChecksTakeNamespace` in `package/monorepo-task/core-exec/src/ci-push-checks-which-checks-take-namespace.ts`
gets every selected check's end on GitHub's machines (its longest shard and setup included) and on Namespace machines,
and moves the smallest set of checks that ends the whole run at least twelve minutes sooner.
The run ends with its last check;
checks whose machine is fixed count with the time they end,
and after each move the check that now ends last is asked about:
it moves too when the run then ends another twelve minutes sooner.
The plan decides once,
hands the answer to each shard matrix,
and logs the run's end on GitHub's machines,
its end with the moved checks,
the checks that moved,
and any time it could not know with what it assumed.

Decided by Claude on 2026-12-28,
open to the owner's veto:
a check with an item that is known,
or has been seen,
not to end inside its task's limit on a GitHub machine takes a Namespace machine whatever the twelve minutes say.
A task stopped at its limit is recorded as stopped and counts as longer than the limit there,
not as no time,
so an unmeasured crate that was stopped is no 30-second assumption either.
The reason:
in run 52285001172 the plan kept the Rust tests on GitHub's 8 shards,
where `package/git-policy/cli` was stopped at its 1,200 s task limit,
because the 12-minute rule only looked at the run's end and the crate's older 846,986 ms measurement was below the limit.
The usual limit stays at 1,200 s,
because raising it for every crate would let a hung test hold a machine longer.
A run that cannot take a Namespace machine
(the nightly run,
a fork,
or the variable that sends everything to GitHub's machines) gives such a crate a longer limit of its own,
and only when the crate's own test configuration ends a hung test:
`package/git-policy/cli` took 2,028.6 s there in run 52299716029,
and its limit is 3,000 s.
A time measured on a Namespace machine carries that word in the log and never renews the list of GitHub times,
because it would send the crate back to the machine it does not finish on.

A job asks for such a machine in its `runs-on`,
and the workflow,
its actions and its records stay as they are.
Why it saves time:
GitHub runs 20 jobs of this account at once and the rest wait,
over 15 minutes for the first job of run 51943912178,
where a Namespace machine comes in about ten seconds and a Mac in 29 (run 51940339228).

What runs there:

- The plan and the last job of `push-checks.yml`,
  because every other job waits for the first and the run is not over before the second.
  The plan keeps its checkout on a cache volume and takes 8 to 10 seconds with it,
  85 without
  (run 51948310189).
- Clippy,
  the closure rule and the tests over the Rust crates,
  whenever the whole run is over at least twelve minutes sooner with them on Namespace machines.
  Each takes one machine of 16 processors,
  which keeps what the last run built.
  The Rust lint and Rust tests checks run up to six crates beside each other there,
  as many as its processors and memory hold,
  where a GitHub machine runs one after another.
  With an empty cache the Rust tests over all crates took 1,537 seconds there with six at once
  (run 51985617526) and 2,179 one crate after another
  (run 51965926356);
  with the last run's build in the cache they took 849
  (run 51989568214).
  A smaller selection stays on GitHub,
  because twelve minutes is what the owner named and the month's minutes are limited.
- The tests and the x64 build of every release of the source navigator:
  the release takes 22 minutes where it took 38
  (dry runs 52009287708 and 51938422124).
  Its arm64 build stays on GitHub,
  which is as fast
  ([its releases](ide-releases.md)).
- The Mac file of every release of the music player
  ([the player's decision](music-player-releases.md)).
- The release tests of the Git wrapper
  (`monochromatic-git-policy-cli`).
  They run on the Namespace machine with the kept build cache of the Rust tests,
  because their release waits for them and the whole run is over at least twelve minutes sooner there:
  run 52260156210 on GitHub was stopped after 23 minutes 18 seconds while it still compiled and before one test ran,
  and its tests take over six minutes more;
  run 52270655341 on Namespace finished the same task in 8 minutes and the whole run in 11 minutes 32 seconds.
  The registry field `testsOnNamespaceMachine` picks that machine for this crate alone;
  other crates' release tests stay on GitHub's `ubuntu-latest`.
  A branch can write that cache,
  and these tests may read it all the same:
  they only say whether the release goes on,
  as the push checks do for `main` with the same cache.
  The archives of the release are built in jobs of their own,
  without a cache.

What stays on GitHub's machines:

- The daily run,
  because nobody waits for it.
- A pull request from a fork,
  as our files write it.
  The fork brings its own copy of the files,
  so what keeps it off the machines is GitHub's question to the owner before it runs one.
  GitHub asks for everybody outside the project since 2026-12-26
  (`all_external_contributors`,
  the owner's choice that day);
  before,
  it asked only for people who never had a change accepted here.
- The TypeScript and Oxlint checks of a push.
  They can run on a Namespace machine since 2026-12-27
  (all legs passed there in run 52137260163),
  and a run started by hand sends them there with `--field machines=namespace`.
  A push does not,
  because a move cannot save the twelve minutes the owner named.
  Replayed over the 20 last push runs of `main` before 2026-12-27T16:12Z,
  with the length of each job and every other run of the repository at that moment,
  sending the waiting legs to Namespace would have ended a run at most 6 minutes sooner,
  and in 10 of the 20 not at all.
  The forecast was more than 5 minutes off in 8 of them,
  so the waits themselves count as well:
  no leg waited longer than 11.8 minutes for a machine,
  except in run 52107348207,
  where the nightly run held the machines,
  which it no longer can since 2026-12-27T09:31-05:00.
  A plan that chooses by the length of GitHub's queue was built and not taken for that reason:
  over four thousand lines that would never have moved a leg
  (branch `feat/push-checks-checks-take-namespace-when-githubs-machines-are-taken`).
  Legs that wait longer than twelve minutes on ordinary pushes would change the answer.
  Decided here,
  by the owner's rule.
- The Android app checks.
  Each of their two legs took 8 minutes on a Namespace machine of 16 processors with an empty cache
  and 8 on one of 8 processors with a full one
  (runs 51966338478 and 51967463857),
  because Gradle does not use more processors there;
  GitHub's take 12 to 21 minutes and 16 in the middle,
  so a move saves about eight minutes and not twelve.
- The release of a Rust crate,
  except its Mac archive and the Git wrapper's release tests,
  whose saving is recorded in the bullet naming that wrapper.
  Its jobs waited for a machine for most of the 33 minutes of run 51943652747
  while the Rust tests held up to twelve of GitHub's twenty;
  run 52026225487 took 19 minutes on 2026-12-26,
  17 of them work,
  so a move cannot save the twelve minutes the owner named.
  The Mac archive of a release now builds on `nscloud-macos-sequoia-arm64-6x14`,
  because GitHub gave its job no machine:
  in run 52129105227,
  the release of `monochromatic-chromapm` 0.3.0-alpha.18,
  `build-binary (…, aarch64-apple-darwin)` waited 15 minutes and then 17,
  was cancelled both times with "The job was not acquired by Runner of type hosted even after multiple attempts",
  and only the third attempt got a GitHub machine,
  in 3.6 minutes.
  A dry run of `cargo-publish.yml` on a branch (`monochromatic-chromapm`,
  run 52140768102) built and verified the same archive on `nsc-runner-9b66l4mqt797u`.
  Its build job holds `contents: read` alone and names no secret;
  it takes no cache label and uses no cache volume,
  because a release reads nothing a branch can write.
  The job that signs every archive holds `id-token: write` and `attestations: write`
  and stays on GitHub's `ubuntu-latest`,
  as every job that holds a secret does.
- A job that holds a secret,
  until the owner has said that the secret may go there.
  The quick checks hold the list of the string scanner.
- Every run,
  while the repository variable `PUSH_CHECKS_ON_GITHUB_MACHINES` is `true`.
  That is the way back when Namespace is down or the month's minutes are used up:
  `gh variable set PUSH_CHECKS_ON_GITHUB_MACHINES --body true`.
  When the plan is nearly used up,
  a timer sets it by itself.
  The music player's Windows and Mac test workflow follows it too:
  Windows takes GitHub's `windows-2025`,
  the Mac takes GitHub's arm64 `macos-15` when started by hand,
  and the Mac job does not start on the nightly schedule.
  A release of the player takes GitHub's arm64 `macos-15` for its Mac leg too.
  The nightly check records no pass for the skipped Mac,
  so the first night after the variable is cleared runs both systems.

## The machines stop when the plan is used up

On 2026-12-31,
the sixth day of the billing period,
60% of the unit minutes and 88% of the cache GB-hours were used.
Everything beyond the plan is charged
($0.0015 a unit minute, $0.002 a GB-hour),
and by Namespace's own projection that was about $930 for the period.
The owner said:

> And please set my namespace to just stop when overaging.

> There might be no ready made switch,
> but we can emulate one.

So `package/monorepo-task/core-exec/src/namespace-plan-limit.ts` asks Namespace every ten minutes what the period has used,
from a timer on the owner's computer.
Shortly before either amount runs out it sets `PUSH_CHECKS_ON_GITHUB_MACHINES`
and notes in `NAMESPACE_STOPPED_UNTIL` the day the next period starts,
when it takes the stop back.
A stop somebody set by hand has no such day and is never taken back.
What is kept free for the jobs that still run stands in `namespace-plan-limit-rules.ts`.

The two amounts run out at different times:
on 2026-12-31 the cache was to run out within the night and the unit minutes about 5 January.
Shown that the cache alone costs about $5 a day beyond the plan,
and that a stop makes agents wait,
the owner chose in the question tool:

> 1. Let only the cache run over (Recommended)

So the machines go on until $25 of cache are used beyond the plan or the unit minutes run out,
whichever comes first
(`ALLOWED_BEYOND` in the rules).

- Install the timer from the main checkout:
  `node package/monorepo-task/core-exec/src/namespace-plan-limit-install.ts`.
- See what it would do now:
  `node package/monorepo-task/core-exec/src/namespace-plan-limit.ts --look-only`.
- Use the machines beyond the plan all the same:
  `systemctl --user disable --no-reload --now namespace-plan-limit.timer`,
  then `gh variable set PUSH_CHECKS_ON_GITHUB_MACHINES --body false`.

Namespace can enforce a limit of its own (`usageLimits` of a `UsagePolicy`),
but only for a token with administrator rights:
the owner's sign-in may read that policy and was refused when it tried to set it on 2026-12-31.
That limit knows only unit minutes and not the cache.

What it costs:
the plan holds 160 Linux processors at once and 250,000 unit minutes a month,
one for each processor with 2 GB and minute
([Namespace's prices](https://namespace.so/pricing)).
The push checks used 4,339 minutes on GitHub's machines of four processors in 161 runs of one day,
43% of them for Clippy,
the Rust tests and the closure rule,
which would use up the month within two weeks,
so a job moves when it has become cheap enough,
and not all at once.
Counted from the jobs that ran on 2026-12-26 between 05:05 and 20:25 UTC,
the plan's first day in use,
27,922 units were used:
1,102 by 15 runs of the push checks on `main`,
11,476 by push checks that sessions started for their branches,
and 14,804 by trials and by the music player's runs of a branch.
A minute of a Mac counts ten times and one on an Apple machine with Linux seven times.
From 20:25 UTC to 02:40 UTC the next day it was 7,392 more,
without three Windows jobs:
2,812 by `main`,
1,586 by branches,
2,073 by the releases and tests of the source navigator and the music player,
and 921 by trials.
Without the trials and the player's branch runs of the first count that is about 21,800 in a day,
at which the month's units last between eleven and twelve days.
A unit beyond the plan costs $0.0015
([Namespace's prices](https://namespace.so/pricing)),
so a month of such days would cost about $610 more.
Usage beyond the plan is charged,
and the page names no limit that would stop the machines
([what happens beyond the plan](https://namespace.so/docs/workspaces/billing-and-limits#what-if-i-go-over-my-plan-limits)).
The owner,
on 2026-12-26:
"The plan includes a lot of cache storage."
So the size of a cache volume is no reason to make one smaller.
Namespace also [sponsors the CI of open-source projects](https://namespace.so/oss) that apply for it.
It was a day of many landings,
and most Rust jobs of its last hours found an empty cache,
which makes one take 300 units in place of 50;
the count of 2026-12-28 says what a usual day needs.
So a trial nobody waits for runs on GitHub's machines,
and trials on Namespace are few and planned together
(decided here,
open to the owner's veto).
A machine of 32 processors ran the Rust tests in 640 seconds with a full cache
(run 52001634392),
where one of 16 took 1,002
(run 51989568214),
for a quarter more units.
Six minutes are less than the twelve the owner named,
so the Rust checks stay on 16.

## The first decision: GitHub's standard hosted runners

It held from 2026-06-11 until 2026-12-26,
and still holds for every job the section before this one does not name.
Its words were:
stay on GitHub Actions standard hosted runners;
no migration is scheduled or anticipated;
the only option kept open is adding GitHub self-hosted runners for ubuntu x86
if deliberately heavy per-push jobs ever exceed the hosted concurrency budget.

## Superseded in part on 2026-10-18, withdrawn on 2026-11-01

[The Depot CI adoption decision](depot-ci-adoption.md) replaced the provider decision above for
this repository from 2026-10-18 until the owner withdrew it on 2026-11-01:
"Delete .depot as a whole and update relevant docs.
We've decided to not adopt depot after all."
The decision above is in force again:
this repository stays on GitHub Actions standard hosted runners,
and no Depot runner or Depot CI workflow is used or planned.
The rest of this section records what the withdrawn decision said.
It replaced the "stay on GitHub Actions standard hosted runners" choice at lines 4 to 9,
including its "no migration is scheduled or anticipated" and "non-GitHub providers are rejected" clauses.
It kept GitHub-hosted runners as the default executor and the only executor
for untrusted pull-request source,
and admitted Depot-managed GitHub runners and selected native Depot CI workflows as bounded
additional capacity under a Developer no-overage baseline and an advisory-only model.
The original 2026-06-11 measurements and the "Kept open:
GitHub self-hosted runners" section were retained unchanged as history.
The rejections of OSS-Fuzz,
GitLab CI,
Woodpecker CI,
Forgejo Actions and Buildkite remained in force;
only the Depot replacement was affected by that note.

Measurements in this file were taken on 2026-06-11 from the live repo
(`gh run list`,
`git log`) and current GitHub documentation.

## Findings

### Billing: no monthly minute limit exists for this repo

`Aquaticat/Monochromatic` is public.
GitHub Actions standard hosted runners are free for public repositories with no minute quota:
"GitHub Actions usage is free for self-hosted runners and for public repositories
that use standard GitHub-hosted runners"
([GitHub billing docs](https://docs.github.com/en/billing/concepts/product-billing/github-actions)).
Every workflow in `.github/workflows/` runs on `ubuntu-latest`,
a standard hosted runner.
Noted 2026-12-15T17:41:49-05:00:
the workflows also select other standard GitHub-hosted runner labels
(`ubuntu-24.04`,
`ubuntu-24.04-arm`,
`macos-latest`,
`macos-15`,
`macos-26-intel`,
`windows-latest` and `windows-11-arm`),
including through matrices;
every runner they select is still a standard GitHub-hosted runner,
so the billing conclusion stands.
Noted 2026-12-17T03:36:00-05:00:
`macos-26-intel` is no longer selected ([No Intel Macs](no-intel-mac.md)).
There is no monthly budget to run out of;
question one of the original assessment ("will we hit monthly limits") is moot for minutes.
Noted 2026-12-15T17:41:49-05:00:
that quoted question appears in no tracked document,
including `doc/audit/2026-05-14-repo-assessment.md`.

### Measured usage (week ending 2026-06-11)

- 800 workflow runs totaling about 1,058 runner-minutes (about 4,500 minutes/month pace).
- 483 commits in 7 days,
   1,799 in 30 days,
   auto-pushed per commit.
- Peak burst:
   51 commits in one hour (2026-06-05 22:00 local),
  59 workflow-run starts in one hour.
- Per-workflow averages over the recent window:
  `forbidden-strings` and `scorecard` under one minute each (about 223 to 225 runs/week),
  `toml-edit-fuzz` about 3 minutes (19 runs/week,
   path-filtered).

### Limits that actually apply

From [GitHub Actions limits](https://docs.github.com/en/actions/reference/limits):

- 20 concurrent jobs on the Free plan;
   this table applies to GitHub-hosted runners only.
  Excess jobs queue rather than fail.
- 6 hours per job on hosted runners;
   5 days per job on self-hosted runners.
- Queue caps:
   500 workflow runs per 10 seconds,
   100 runs per concurrency group,
  1,500 trigger events per 10 seconds per repository.

At measured peak (59 run-starts/hour at 3 minutes or less per job),
average occupancy is about 3 of the 20 concurrent slots.
The cap binds only if individual jobs become long.
A run GitHub lists as queued can have most of its jobs running;
count jobs,
not runs.

## Scaling plan for fuzz and mutation workflows

The repo has about 106 packages (101 `package.json`,
5 `Cargo.toml`);
fuzz plus mutation coverage of 50%+ of them means about 55 new workflows.
Noted 2026-12-15T17:41:49-05:00:
the tree holds 258 `package.json` files under `package/`
(275 tracked `package.json` files in all) and 44 tracked `Cargo.toml` files;
the 106-package census and the 55-workflow estimate are the 2026-06-11 measurement.
This stays within hosted-runner limits if the workflows follow three rules:

- **Path-filter every per-package workflow**,
   as `.github/workflows/toml-edit-fuzz.yml` already does.
  A push then triggers only the workflows whose package it touched,
  so total run count scales with files changed per push,
   not with workflow count.
- Run mutation testing on `schedule:` cron (nightly or weekly),
   not per-push.
  Mutation runs execute the test suite once per surviving mutant,
   so they are structurally long,
  and long jobs colliding with per-commit auto-push is the one path to saturating the 20-concurrent-job cap.
  When mutation feedback is wanted on PRs,
   use incremental modes
  (`cargo-mutants --in-diff`,
   Stryker incremental) so the per-push job stays short.
- Put `concurrency:` groups with `cancel-in-progress: true` on per-push workflows
  so a burst of auto-pushes cancels stale runs instead of queueing them.
  (Amended 2026-12-06:
   the one workflow that runs the push checks,
   `.github/workflows/push-checks.yml`,
   is the exception.
   Its quick job takes no concurrency at all,
   because it makes the one checkout that decides what the push needs,
   and its heavy jobs keep one running and one waiting under `cancel-in-progress: false`,
   so a pushed run loses nothing:
   the next run covers its range
   (owner's answer of 2026-12-06,
   the plan's round five).
   The rule above still stands for every other per-push workflow.)
  (Amended again 2026-12-18:
   measured over the 48 hours to 2026-12-18T15:36Z,
   799 push runs of that workflow started on `main`,
   737 were cancelled by a newer push,
   the 60 that finished were all red,
   and the cancelled runs used 7,356 of its 8,784 billed minutes
   (`doc/planning/push-runs-on-main-finish.md`).
   Asked which shape the push checks take,
   the owner chose "One at a time",
   whose text was:
   "One whole run on main at a time,
   plus one newer run waiting;
   a newer push replaces only the waiting run,
   before it starts."
   So the workflow's concurrency moves from its jobs to the workflow,
   one running and one waiting,
   and a run that starts finishes every job it selected;
   commits pushed while a run goes get no run of their own,
   and the newest push is checked by the next run.
   The toml-edit fuzz step that hung for 90 minutes is fixed and bounded first.)
  (`cargo-publish.yml` deliberately sets `cancel-in-progress: false`
  because publishes must not race;
   that exception stands.
  )

## The large Rust jobs are to rent spot machines

When the plan of Namespace is used up,
the owner did not want to pay for more of it and said on 2026-12-31:

> My current thinking is to use mvm to route stuff to spot for gh CI.

`mvm sizes` named these prices for 16 processors and 32 GB that day:
$0.065 an hour on Google Cloud,
$0.091 on Amazon,
$0.144 on Beam,
all spot,
and $0.056 to $0.21 on Hetzner.
Namespace takes $1.44 for the same hour beyond the plan.
About 21 such hours a day were used on the two days before,
85% of the counted ones by the Rust tests and 14% by Clippy.

The owner was shown three ways in the question tool and chose:

> 1. The job rents it (Recommended)

A small job on a GitHub machine calls `mvm`,
which rents the spot machine,
runs the tests there and gives it back.
GitHub gets no stored key for that,
only a sign-in that is valid for one job.
When no spot machine is free or it is taken away,
the job asks the next provider or does the work itself.

The other two were machines that sign in at GitHub as our own runners for one job each,
which needs a key that can also change the repository's settings,
and to use GitHub's machines alone.
The question called the last one free.
The owner corrected that:

> yes,
> gh doesn't bill this,
> but I believe this is cheaper still when "counted your way",
> because we're counting gh as if it has no free tier.

At $0.006 a minute the waiting GitHub machine counts for about $7.50 a day and the spot machine for $1.50 to $3.
The same tests on GitHub's machines would count for about $45 a day,
because they take six times as long there
(`RUST_TESTS_TIMES_FASTER_ON_NAMESPACE` in `ci-push-checks-rust-tests-shards.ts`).

> And you should have counted agents' time spent on waiting for gh.

A main agent counts for $5 an hour,
and a run without the large machines ends at least twelve minutes later,
which is $1 for each run an agent waits for.
On 2026-12-31 about 60 runs with large jobs were started by hand
(29 were counted in runs that used about half of the day's units),
so the waiting counts for up to $60 a day,
twice what Namespace charges beyond the plan.
It is less where agents do other work meanwhile,
which nobody has measured.
So each minute a spot machine takes to be ready counts for up to $5 a day,
more than its rent,
and the time until it is ready decides between the providers before the price does.

The owner named what the way has to do:

> 1. We on average don't wait for spot machines for a long time.
> 2. gh often has no mac/win
> 3. gh runners' perf are bad
> 4. a job should be able to request non-spot.
> Example:
> Releases.

So a job that finds no spot machine asks the next provider,
then takes a machine that is not spot,
and only then a GitHub machine.
A Mac cannot be rented as spot,
and Windows can.
The owner has two machines of their own for both,
reached over SSH from the owner's computer,
which `mvm` knows as the backends `utm` and `hyper-v`:
an M1 with 16 GB,
whose work belongs on its external drive (`/Volumes/MacData`),
and a Windows 11 computer with 16 threads and 32 GB.
A job at GitHub cannot reach them,
only the owner's computer can.

### What the trial on Google Cloud measured

On 2026-12-31 `mvm run-commit` ran three packages there
(`package/chromapm/cli`,
`package/folder-variables/cli` and `package/fy/cli-rust`) on a spot machine with 16 processors and 64 GB.

- Every test passes there,
  but only as a normal user and after the preparation the job on GitHub does first
  (`ci-push-checks-rust-tests-prepare-runner.ts` and the steps after it).
  `mvm` runs a command as `root`,
  and 29 of the 81 failures of `chromapm` were due to that alone.
- From the moment `mvm` asks for the machine until the tests begin:
  133 s without a prepared disk,
  101 s with one,
  of which 27 s were the trial's own copy of the checkout for the normal user.
  Four jobs on Namespace took 90 to 118 s from being queued.
- The tests took 131 s without a prepared disk and 89 s with one.
- `mvm` gave the cost of a run as $0.002 to $0.006.
- A machine that Google takes away
  (`gcloud compute instances simulate-maintenance-event`) is noticed within 42 s,
  and `mvm` ends with status 121,
  so a job can tell it from a failed test and rent the next one.
- On a prepared disk the second run failed at first,
  because a step of the job appends to `~/.cargo/config.toml` and expects a new machine.
- Before its first line `mvm` took between 6 s and 113 s on the owner's computer,
  which had a load above 100.
  Nobody has measured that on a GitHub machine.

Each of these was measured once,
so small differences between them say nothing.

### The first run from GitHub, and what moves when

On 2026-12-31 a job on a GitHub machine signed in to Google,
rented a spot machine and tested the same three packages there,
all green.
Its tests began about 240 s after the job did,
of which 172 s were the renting and the preparation there.
`mvm` stood 35 s of those while it looked for a region with a router.

Asked which jobs go first,
the owner answered:

> 1,
> and namespace is gonna be used up very soon and I'm not renewing.

The first answer was "Branch runs first":
runs started by hand for a branch go to spot machines,
and `main` stays on Namespace until the plan is used up and then goes to spot too.
The plan ends on 2027-01-26,
so by then no job may need a Namespace machine,
the small ones and those of the music player included.

### How a branch run rents its machine

Three checks can go to a rented machine:
the Rust tests,
Clippy and the closure rule.
Over all 106 packages the closure rule took 15.8 minutes there on 2027-01-01,
setup included,
for 0.041 USD,
with six families of packages at once on 32 processors.
Twelve at once took 22.1 minutes,
on a slower kind of machine of the same size,
so that number says only that more at once is not needed.
The prices of rented runs on this page are what `mvm` printed for the machine.
Until 2027-01-01 each run at Google also paid for what its machine fetched
([what that came to](a-rented-machine-that-stays-for-a-task-is-not-a-spot-machine.md#what-it-costs)).
The check chooser decides it
(`ci-push-checks-rents-the-rust-tests.ts`) for a run started by hand for a branch,
while the repository variable `RENT_MACHINES_FOR_BRANCH_RUNS` is `true`.
A branch reads it with its own state of the workflow.
So when a change makes older states unfit to rent,
the variable gets a new name,
and older branches stay on the other machines.
Pushes to `main` stay on Namespace while its plan lasts,
and rent as well once `PUSH_CHECKS_ON_GITHUB_MACHINES` is `true`,
which is set when the plan is used up.
The input `rented-machines` of such a run says `yes` or `no` for that run alone,
so a trial or a comparison of times leaves everybody else's runs as they are.
Each check keeps its one job.
That job then has one leg,
waits for the workflow `rust-checks-on-rented-machines.yml` and takes over its result.

The workflow rents the machine with `mvm`,
and the program `ci-rented-machine-leg.ts` runs there.
What it does for which check stands in one table,
`ci-rented-checks.data.ts`.
The workflow is a file of its own so that Google can take the sign-in from it alone,
and it runs no test on its own machine.
An earlier draft gave the sign-in to the job that also tests on the usual machines,
where every test could have fetched it.

When Google takes a machine back,
`mvm` starts the command again on another spot machine in another zone,
and after a second loss on one that nobody takes back.
It is told to stay at Google:
left to itself it would ask the computer it runs on first,
and here that is the one with the sign-in.

When no machine is to be had,
the check's own job does the work after all,
on the GitHub machine it waits on.
That takes longer,
but a full Google never turns a run red.
Tried on 2027-01-01 with a request that Google had to refuse:
`mvm` ended with 120 after nine seconds,
and the job ran its 226 tests on GitHub's machine
(run 53130128946).

### What the end of the plan still changes

Looked through on 2027-01-01.
These jobs still name a Namespace machine,
and each of them leaves it by itself once `PUSH_CHECKS_ON_GITHUB_MACHINES` is `true`:

- The Rust tests,
  Clippy and the closure rule of `main` rent machines then,
  as the runs of branches do already.
- The job that chooses the checks and the job that gives the one status go to GitHub's machines.
  In 24 runs of that day they worked for 11 and 6 seconds in the middle.
- `oxlint` and the TypeScript package tests can go to Namespace when the chooser expects to save time.
  In the same 24 runs it sent none of them there.
- Two jobs of the IDE release,
  the tests and the build for x64,
  go to GitHub's machines and get no rented one.
  The release waits for the ARM parts,
  which run on GitHub's machines today and take 29 and 18 minutes;
  the x64 parts take 7.5 and 6.3 minutes on Namespace.
- The player's tests on Windows and macOS go to GitHub's machines.

So nothing has to be built for that day.
After it,
the steps and variables that exist only for Namespace go.

Since 2027-01-02 the two x64 legs of the IDE release stay on GitHub's own machines,
and `.github/workflows/ide-release.yml` names no Namespace machine and no switch.
**Written by Claude** on 2027-01-02;
the owner has not accepted or rejected it.
Measured on 2027-01-02 in run 53298066909 on GitHub's machines:
the x64 tests leg took 32 min 39 s,
the x64 build leg 26 min 20 s,
and the arm64 tests leg 21 min 7 s.
A try that rents the x64 legs through `mvm` is on branch `ci/ide-release-the-x64-legs-rent-through-mvm`:
659 lines and one more right at Google,
to save about eleven minutes of a rare release,
so it was decided against.
The player's tests and its release stay with the session that works on the player.
Everything else on this list belongs to
[the work against waste](../handover/what-is-open-in-the-work-against-waste.md#away-from-namespace-by-2027-01-26).

### What a rented machine has to have

`mvm` prepares a machine for a developer.
The crates' tests expect what a machine of GitHub has,
and the first run of all crates on a rented one showed each difference as a red test.
`ci-rented-machine-keeps-ubuntus-programs.ts` takes these away before the check starts:

- `mvm`'s own Git and Podman,
  with Podman's helpers and settings.
  Some programs of ours look in the usual folders without a search path and found those,
  while their tests name Ubuntu's.
- The setting with which Google's Ubuntu asks for packages for newer processors.
  The source of the newer Git has none of those.

Four things are put right the other way around:

- Cargo is called through `rustup`,
  because the driver of the closure rule learns its toolchain from it.
- `git-lfs` stays the one `mvm` brings.
  Ubuntu 26.04 has 3.7.1,
  which hangs once a server has refused a login;
  GitHub's machines have a newer one.
- The container programs a GitHub machine has on board are installed.
- Its user may watch as many places for changes as on a GitHub machine.
  Ubuntu allows 128,
  and the tests of several crates at once reached that:
  "Too many open files".

### How large the machine is

A leg gets 16 processors and 64 GiB,
and twice that once it has more crates than the small machine tests at once.
Never more than six crates run at once,
however large the machine is:
each of them starts as many compilers and tests as there are processors.

Measured on 2027-01-01 with the tests of all 107 crates:

- 16 processors,
  six crates at once:
  38 minutes,
  $0.054,
  at most 44 GiB of memory and 61 GB of disk.
- 32 processors,
  twelve at once:
  27 minutes,
  $0.081,
  and twice as many tests red,
  most of them at a time limit.
- 32 processors,
  six at once:
  24.5 minutes,
  $0.074.

The last one is what large runs get.
It costs two cents more than the small machine and saves an agent a quarter of an hour of waiting.
Clippy over the same crates took 19 minutes on the small machine,
at most 32 GiB of memory,
and $0.030.

### How many processors may run at Google at once

512,
since 2027-01-01.
The limit had been 128 since 2026-12-25,
and in the first night of large test runs 112 were in use when another run asked for 32.
The owner chose 512 from 512,
256 and staying at 128.
Google approved it within a minute of the request,
which it takes from the command line only with a contact address;
the owner allowed the address of the Google account for that.
A full limit does not cost anything,
only what runs does:
512 spot processors cost about two dollars an hour.

### How a job signs in to Google

No key is stored at GitHub.
GitHub gives a running job a signed note,
and Google takes it only from this repository and only from two workflows
(`ci-google-sign-in.ts`):

- `rust-checks-on-rented-machines.yml`,
  for a push or a run started by hand.
- `git-wrapper-zfs-worktree-tests-on-rented-machines.yml`,
  for a push,
  a run started by hand or the nightly run.

Each of them only rents machines and collects the logs:
no test runs on the machine at GitHub that holds the note.
A pull request from a stranger gets nothing.
The access runs out within an hour,
and the job renews it while it runs.
The job may create and delete machines,
reach them through Google's tunnel,
and set up the routers `mvm` uses,
and nothing else.
A rented machine itself carries no account at Google,
and `ci-rented-machine-leg.ts` refuses to test on one that does.

Asked whether CI should get a Google project of its own,
the owner answered on 2026-12-31:

> A project of its own if limit problem swap.

> There's nothing I care about that isn't by mvm on my gcp anyway.

A new project may rent 32 processors at once,
and the one `mvm` uses could rent 128 that day.
One large run takes up to four machines of 16,
so CI uses the project `mvm` uses,
and the new one was deleted again.
Since 2027-01-01 that project may rent 512,
shared with the machines of the agents.

### The ZFS worktree tests take one place at GitHub

Written by Claude.

GitHub runs at most 20 jobs at once for us.
In the early morning of 2027-01-01 all of them were taken in more than half of the minutes looked at,
and about half belonged to the ZFS worktree tests,
which ran each part in a job of its own.
Other checks waited 283 minutes in all within less than three hours.

Since then one job (`git-wrapper-zfs-worktree-tests-on-rented-machines.yml`) rents every machine these tests need:
one that compiles,
and one for each part of the tests.
The machines for the parts are made while the first one still compiles.
The same tests took 64 minutes on GitHub's machines (run 53128294082) and 14 on rented ones (run 53161438941),
with all 191 tests green.

When Google refuses the sign-in or has no machine for the compile,
the parts run on GitHub's machines as before.
When Google has no machine for one of the parts later on,
the run is red and says so.
A release asks for machines that Google does not take back (`rental: on-demand`).

### A rented machine ends with the job that rented it

**Written by Claude** on 2027-01-01.
The owner has not accepted or rejected it.

Two runs for a branch were cancelled that day,
and six machines of 32 processors stood idle behind them for more than an hour and a half,
until another session saw them.
Google would have kept each for a day.
They held 192 of the 512 processors,
and at twice the spot price of 16 processors,
$0.15 an hour each,
the day would have cost $22.

`mvm` gives its machine back when it is interrupted,
but it never heard of the cancel.
GitHub interrupts only the shell a step runs in,
and ten seconds later it kills that shell with all it started
([step 4 of a cancellation][cancel-steps]):
the log of job 164637530197 names three `node` and one `ssh` under "Terminate orphan process".

So a job that signs in at Google ends its machines in two ways:

- Its last step ends every machine made under the one name the job gives them,
  unless the job is green,
  because a green one has given them back.
- `MVM_GCLOUD_ONE_COMMAND_DELETE_AFTER` is the time limit of the job itself.
  Google ends the machine then,
  also when the GitHub machine dies and no step runs any more.
  Left out,
  `mvm` asks for a day.

`rented-machines-end-with-their-job.unit.test.ts` holds every job that runs `ci-google-sign-in.ts` to both.

Tried the same day:
run 53188617281 was cancelled while its machine worked,
74 seconds later the machine was gone,
and `mvm` listed none of that run.

The ZFS worktree tests have a program of their own for that step,
`ci-zfs-suite-ends-its-machines.ts`:
their guests are made with `mvm create`,
and `mvm destroy --by run-name` ends only what `mvm run-commit` made.
Run 53189163048 was cancelled with 16 guests,
and none was left when the run had ended,
2 minutes and 53 seconds later.

A cancelled job has five minutes for such a step.

[cancel-steps]: https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-cancellation#:~:text=For%20steps%20that%20need%20to%20be%20canceled

Handing the interrupt on from the shell (`exec node …`) was not chosen:
ten seconds are less than Google takes to end a machine,
which was between 33 and 53 seconds for these six.

## Kept open: GitHub self-hosted runners for ubuntu x86

If the repo ever deliberately wants heavy per-push jobs
(for example,
full mutation runs on every push during a hardening sprint),
the escape valve is registering self-hosted ubuntu x86 runners,
not migrating:

- Workflows stay as-is except for `runs-on` labels.
- Free:
   "free to use with GitHub Actions,
   but you are responsible for the cost of maintaining your runner machines"
  ([self-hosted runner docs](https://docs.github.com/en/actions/concepts/runners/self-hosted-runners)).
- The 20-concurrent-job table does not apply to self-hosted runners,
  and jobs may run up to 5 days instead of 6 hours.
- Security caveat to resolve before adoption:
  a public repo running workflows from fork PRs on self-hosted runners needs fork-PR approval settings locked down,
  because fork code executes on the runner machine.

Revisit triggers:
sustained job queueing visible in `gh run list`,
or a deliberate decision to run mutation testing per-push.

## Rejected alternatives

Culled on 2026-06-11;
none were taken through full vendor vetting
because the stay-on-GitHub recommendation made it moot.
If any is ever reconsidered,
run the `choosing-technology` vetting layers first.

- OSS-Fuzz:
   acceptance requires "a significant user base and/or be critical to the global IT infrastructure"
  ([acceptance criteria](https://google.github.io/oss-fuzz/getting-started/accepting-new-projects/)),
  which this repo does not clear today,
   and it covers only fuzzing,
   not CI.
- GitLab CI:
   the Free tier includes 400 compute minutes/month
  ([GitLab pricing](https://about.gitlab.com/pricing/)),
  far below the measured 4,500 minutes/month pace;
  the 50,000 minutes/month open-source program is application-and-renewal gated;
  migration would rewrite every workflow and lose `merge_group` and `gh`-based tooling.
- Woodpecker CI / Forgejo Actions:
   self-hosted platforms require bringing compute anyway,
  so versus GitHub self-hosted runners they add a full workflow rewrite
  and lose marketplace actions and GitHub-native integration,
   for no compute gain.
- Buildkite:
   closed-source SaaS;
   same bring-your-own-compute shape as above,
  so it is strictly behind GitHub self-hosted runners for this repo
  and fails the open-source-default rule with no offsetting capability.
