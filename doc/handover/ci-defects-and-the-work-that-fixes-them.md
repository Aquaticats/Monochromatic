# CI defects found from 2026-12-24T16:47:00-05:00 on

**Written by Claude**,
session "CI setup coverage and rule enforcement".
No review by another vendor has read this page yet.
The owner has accepted nothing in it so far.

## What this page is for

The owner,
on 2026-12-24:

> Currently our CI setup isn't good enough or expansive enough and many violate our own rules.
> Fix it.

> Yes,
> and I can estimate at least 100 big things wrong with our CI right now.

> And many packages don't even have any form of CI,
> which violates multiple rules.

> If the pkg doesn't have tests defined that CI of them would need,
> fix that too.

> Yes,
> and some packages don't have the correct kinds of tests.
> That should be fixed too.

> Coordinate well with other sessions.

Each entry says what is wrong,
what shows it,
and where it stands.
The reviews behind many of them are kept as they were written:
[releases that ship untested](../audit/ci-review-of-2026-12-24-releases-that-ship-untested.md),
[checks that stay green](../audit/ci-review-of-2026-12-24-checks-that-stay-green.md),
[test tasks that test nothing](../audit/ci-review-of-2026-12-24-test-tasks-that-test-nothing.md)
and [which missing tests are real](../audit/ci-review-of-2026-12-24-which-missing-tests-are-real.md).
Only confirmed defects are listed.
An entry leaves this page when its fix is on `main` and a run there shows it.

## Where the work stands

Open branches,
each with its own worktree under `.claude/worktrees/ci-*`,
as of 2026-12-26T22:47:10-05:00.
Runs on GitHub and landings go through user units,
`ci-gate-<name>` and `ci-landing-queue-<number>`,
which outlive the session that started them;
their logs are `gate-<name>.log` and `queue-<number>.log` in the evidence folder of the session.

Being worked on:

- **The long checks people wait for move to Namespace machines.**
  The owner,
  on 2026-12-26:
  "I just bought Namespace.so "Business" plan and logged in to nsc.
  Run everything that can save >=12min per run AND people/agents may wait for on nsc instead of gh."
  and
  "And namespace has better caching capabilities.
  Use them well."
  What the trials show so far:
  - A Linux machine comes in about ten seconds and a Mac in 29 (run 51940339228),
    where a job on GitHub waited over 15 minutes for its first machine that morning (run 51943912178).
  - The plan holds 160 Linux processors at once and 250,000 unit minutes a month,
    one for each processor with 2 GB and minute,
    ten times that on a Mac and seven times on Apple machines with Linux.
    161 push-check runs of one day used 4,339 machine-minutes on GitHub's machines of four processors,
    43% of them for Clippy,
    the Rust tests and the closure rule.
    Moved as they are they would use the month's units within two weeks,
    so a check moves when it needs less for each run.
  - With a full cache the closure rule over all packages takes 8 minutes 20 seconds on one machine,
    15 minutes 29 with an empty one,
    and the Rust tests take 18 and 14 minutes on two
    (runs 51938695857 and 51942160373).
    The machines of 32 processors were 14% and 19% busy,
    because our programs take one crate after another.
  - Clippy over all 91 crates takes 6 minutes 16 seconds on one machine of 16 processors
    with six crates at once and a full cache,
    12 minutes with an empty one
    (runs 51948528397 and 51946926452),
    where it held six of GitHub's machines for 117 machine-minutes.
    Pants gives Cargo only `PATH`,
    `HOME`,
    `CARGO_HOME` and `RUSTUP_HOME`,
    so a build folder set in the job's environment does not reach Clippy;
    a `.cargo/config.toml` one folder above the checkout does.
    On GitHub's machines of four processors two crates at once save nothing
    (115 machine-minutes against 117,
    run 51952473669).
  - Clippy and the closure rule take one machine of 16 processors
    when that saves twelve minutes of GitHub's machines,
    since 2026-12-26T11:24-05:00.
    All 91 crates took 12 and 17 minutes there on the first runs
    (runs 51965926356 and 51970761269),
    where GitHub took six and three machines and up to 25 and 30 minutes.
    Since 2026-12-26T12:29-05:00 the IDE's Clippy needs no container there
    and takes 168 seconds where it took 1,212.
    Since 2026-12-26T14:03:12-05:00 the closure rule checks six package families at once:
    10 minutes over all packages where it took 14
    (runs 51983480556 and 51970761269).
  - The plan expected too little from Clippy in a part run,
    so it stayed on GitHub in the two longest runs of the evening of 2026-12-26:
    1,487 and 1,669 seconds for 26 and 22 crates
    (runs 52046965297 and 52038703240).
    The listed times come from runs over every crate,
    where an earlier crate has compiled what a later one shares.
    Since that evening the plan counts them twice,
    and the same 26 crates took 288 seconds on Namespace
    (run 52050844474).
    The closure rule built its library again for every family of packages,
    about 33 seconds each,
    also where a machine checks one family at a time;
    there all families share one folder now,
    and the same crates took 848 seconds where they had taken 1,447.
    A new package has no listed time until a night has run,
    and `package/system-monitor/app` alone took 333 seconds where the plan expected 20.
  - The Rust tests take one machine there too since 2026-12-26T14:03:12-05:00,
    six crates at once,
    the longest first.
    All crates took 17 minutes with the last run's build in the cache and 28 with an empty one
    (runs 51989568214 and 51985617526),
    where GitHub's nine legs took up to 33
    (run 51985899427).
  - Since 2026-12-26T18:37:51-05:00 a Namespace machine builds only what changed:
    in a second run over all crates it compiled 77 crates where the first compiled 8,164,
    and took 9.5 minutes
    (runs 52023140444 and 52019543841),
    where a run with a full cache had taken 17.
    Since 2026-12-26T19:02:22-05:00 the window apps' Slint is not built again either:
    their tests took 163 seconds at most where they had taken 387 with an empty volume
    (runs 52027759717 and 52026220416).
    A volume lies on one of Namespace's computers and spreads to the others with each job,
    so a machine on one that has none yet starts with an empty volume.
    The rename of these volumes at 2026-12-26T18:37:51-05:00 began that anew:
    10 of the 14 Rust jobs until 20:44 found an empty one,
    where 3 of 18 had under the old names,
    and the Rust tests of push run 52037593476 took 19 minutes for it.
    Count them again on 2026-12-28,
    and the units of that day with them
    (about 21,800 on the first day without the trials,
    where the plan has 8,300 for each);
    if more than one in five is still empty,
    try a compiler cache that lies on no single computer (`nsc cache sccache`).
  - Tests that only fail beside others on a busy machine show up now,
    and each is mended where it goes wrong.
    The player's session took elapsed time out of the tests of the desktop app,
    the Android crate and eleven packages
    (a84bb32c485),
    so such a red there is a finding from now on;
    in `cargo-shadow/cli` the Git tool's session did the same
    (7a3a5676c97)
    and still looks for the cause of a red of its test with a namespaced Cargo
    (run 52042551878),
    and `starting-and-watching-programs` waits for a run that meets it
    (issue 7329).
    The tests of `before-enter/cli` wait for the shell's own mark since 2026-12-26T22:18-05:00,
    where a quarter second of silence had counted as done.
    Mended before that:
    a speed comparison that one misread turn decided
    (run 51993448963 has the mended one),
    a Ctrl-C between the start of a step and its record in the Git wrapper's guest runner,
    with its session,
    a comparison that called an unsteady control "nothing learned" where the verdict was certain,
    and a picker test that asked for the end of a server a moment early.
    Nobody knows why the Orca test of a Slint window fell silent beside other crates twice
    (runs 51985617526 and 52003101050):
    it did not in six runs on a rented machine under heavy load and one of all crates.
    Its crate is tested alone,
    which costs 25 seconds,
    and since 2026-12-26T18:31:25-05:00 a silent test prints the session's log,
    Orca's log and the processes,
    so the next one shows the cause.
  - The jobs for the scanner and linter and for the Git wrapper are gone since 2026-12-26T12:10-05:00:
    the Rust checks run what they ran.
    The job "heavy Linux checks" is three jobs of at most eight minutes since 2026-12-26T14:03:12-05:00,
    where it was one of 20
    (run 51982897923).
  - The Android checks stay on GitHub.
    Each of their two legs took 8 minutes on a Namespace machine of 16 processors with an empty cache
    and 8 on one of 8 processors with a full one
    (runs 51966338478 and 51967463857),
    because Gradle does not use more processors there.
    GitHub's take 12 to 21 minutes and 16 in the middle,
    so a move saves about eight minutes and not twelve.
  - A checkout that stays on the cache volume makes the plan 10 to 12 seconds long where it took 85
    (runs 51949702422 and 51948310189).
    A volume reaches the next job about a minute after the one that wrote it;
    a job before that starts with an empty one.
    The plan and the last job of a run are there since 2026-12-26T09:59-05:00;
    on `main` the plan of run 51965270788 was over within a minute of the push run's start.
  - The machine runs a job in a container.
    Without `container.privileged=true` neither `bwrap` nor a container build works in it
    (run 51946432103);
    with it all but two of the crates' tests pass there that failed without:
    `orca_firefox_browser` of `nested-wayland-session/cli` and `du_total` of `search-shadow/cli`
    (run 51947658861).
    `.github/actions/namespace-machine-setup` prepares such a machine.
    It has no `XDG_RUNTIME_DIR`,
    no `pwsh`,
    no Podman and no systemd.
    The image `ubuntu-24.04-systemd` has a user manager
    (run 51938253248);
    only `cargo-shadow/cli` and `pi-shared/subagent-driver` ask for one.
  - A cache volume is saved only when the job ends green,
    so a red crate must not end the job that fills it.
  - `namespacelabs/nscloud-cache-action` is not among the actions the repository allows.
    Bind mounts of folders below `/cache` do the same.
  - A job on such a machine gets a token for the owner's Namespace account.
    A runner profile limits what it may do
    (`access_level`,
    set with `nsc github profile update --spec_file`),
    a label cannot.
  - [An unknown feature name is ignored](../troubleshooting/namespace-features-in-github-jobs-have-other-names-than-in-nsc-and-an-unknown-one-is-ignored.md),
    so a job checks for what it asked for.
  Decided here,
  open to the owner's veto:
  a run of somebody else's fork stays on GitHub's machines,
  and a release reads no cache a branch can write.
  `music-player-release.yml` is with the music player's session;
  the owner chose Namespace for the Mac file of every release of the player
  (D186 in `package/music-player/design/decisions.md`).
- **The closure rule,
  Oxlint and the TypeScript tests have narrow lists of what they read** since 2026-12-25T21:41-05:00.
  For the range of run 51848198654 they choose 4 of 75 crates,
  116 of 227 packages for Oxlint and 121 of 233 for the tests,
  where each chose everything.
  Run 51897793452 is the first of `main` they made smaller:
  9 crates,
  3 packages for Oxlint and 7 for the tests.
  It took 37 minutes all the same,
  because one leg of the Rust tests took 33.5 (the next item).
- **Runs started by hand that a newer commit overtook used 669 machine-minutes in the same time**,
  twelve of them.
  Some prove a planted fault beside the mended state and are wanted,
  so nothing ends them by itself:
  each writer's brief now says to end an older run it no longer needs.
- **Changes of the CI programs land together**,
  because each landing of one sends the next run of `main` over every package,
  235 to 350 machine-minutes.
- **The night's container and fuzz tasks were red and no push showed it**
  (run 51937708363,
  the first whole night with fuzz runs):
  - The nine container tasks that lacked helper crates,
    the coverage checks of `deepmerge-ts.fuzz` and `conf.fuzz` and the container task of `forbidden-strings/cli.fuzz`
    are mended on `main`;
    the next night shows it.
    Every push names a crate a container task forgets to mount.
  - Two tests of `git-policy/cli:native.test.container` failed by themselves;
    the wrapper's session mended one and is checking the other.
- **Lint tasks that no job ran are going into jobs**
  (issue 1023).
  Since 2026-12-26T16:02:31-05:00 the quick checks are red for a lint or inspection task that no job runs and no list names,
  and a crate's type check that its Clippy covers counts as run.
  Since 2026-12-26T17:24:27-05:00 a package's lint tasks that need only Node run with its tests,
  and since 2026-12-26T17:25:58-05:00 five of the root's run in the quick checks:
  and since 2026-12-26T18:30:26-05:00 the lint tasks with a tool of their own and eight inspections of the nested session run too:
  jobs run 1,244 of the 1,483 test,
  lint and inspection tasks.
  What is left stands in `ci-push-checks-lint-inspect-tasks-no-job-runs.data.ts`:
  - 21 inspections of `ide/app` that use a container or a window.
    Each of those was tried once on a machine with no graphics card,
    and none can go into a job as it is
    ([what each did, and what to try next](../planning/which-inspections-of-the-source-navigator-can-run-in-the-push-checks.md)).
    Since 2026-12-26 the guard inspections start again on every computer,
    with a graphics card or without,
    and `inspect.theme-guards` ran whole;
    but 64 of their cases named a line the source no longer had,
    so those safeguards were watched by nobody.
    The 23 of the annotations are mended on `main`,
    and every one of those safeguards was still there.
    `test/ide-app-each-guard-case-still-finds-its-line-and-its-test` keeps the list of the others on every push,
    and three branches mend them:
    `fix/ide-app-the-view-guard-cases-find-their-safeguards-again`,
    `fix/ide-app-the-tile-guard-cases-find-their-safeguards-again`
    and `fix/ide-app-the-language-guard-cases-find-their-safeguards-again`.
- **A whole run over every package took 36 minutes**
  (run 51981811494),
  up to 13 of them waiting for one of GitHub's 20 machines.
  The first run with the Rust tests on one Namespace machine,
  which went over every crate but not over the Android app,
  took 22 and was green
  (run 51994114428).
  The longest left are the Android unit tests,
  12 to 14 minutes,
  of which the tests take 7 to 8 and the build before them 3 to 4
  ([where the time goes, and what would shorten it](../planning/where-the-android-unit-tests-leg-spends-its-time.md)):
  its session takes four test processes in place of two,
  and has made the Rust parts of the build cacheable,
  which `main` keeps between runs since 2026-12-26T18:34:43-05:00.
  In two runs of a branch the three legs took 756,
  717 and 771 seconds with an empty cache and 696,
  681 and 426 with a full one
  (runs 52017248542 and 52018980984);
  whether the split by task still fits is the next question.
  A usual run of a few packages ends with the TypeScript tests.
  Since 2026-12-26 it takes up to six shorter legs,
  which changed nothing by itself:
  the longest leg took 636 seconds where it had taken 640
  (runs 52035899599 and 52022474361),
  because core-exec alone took 547,
  214 of them compiling two Rust programs,
  and `music-player/design` 197 for 95 seconds of work,
  because Pants started once for each small task.
  Since 2026-12-26T22:15-05:00 a package's small tasks share one start of Pants:
  the design package takes 96 seconds
  (run 52047707721).
  Since 2026-12-26T22:43-05:00 the tests of core-exec compile the notification library no more;
  the scanner goes with
  `perf/monorepo-task-core-exec-the-scans-tests-use-the-released-scanner`,
  whose tests then run the released one as the check does.
  A run with neither took 232 seconds for the package
  (run 52047406210).
  In a run over everything come after the Android checks the TypeScript tests,
  whose legs took 9 to 12 minutes in run 52014726012 with the times renewed that day,
  where they had taken 7 to 14 in run 52008228071.

Since 2026-12-26T10:04-05:00 every crate has a format check,
and `package-test-kinds` is red for one without.

Since 2026-12-26T07:42-05:00 every job of the push checks prints its measured times in one form,
and the daily update renews five lists of them from the three newest nightly runs.
On 2026-12-26 they were renewed with the same program from runs 52008228071 and 51981811494:
65 of 236 packages had had a time,
and one of those was listed with 14 seconds where it takes 184.
No night has done it yet.

Since 2026-12-26T07:20-05:00 a changed program of the Oxlint,
browser,
closure,
Clippy or Rust test check is tried on one package for each way the check treats packages,
as the TypeScript tests have it
([the decision](../decision/a-changed-program-that-runs-the-tests-is-tried-on-a-sample.md)).

Since 2026-12-26T07:24-05:00 the growth test of the browser picker stays inside the processor's cache.
It was red on GitHub and on Namespace because copying memory alone takes 9 to 12 times as long at 16 MiB as at 4.

Since 2026-12-26T06:32-05:00 the source navigator is built once for its tests and its window test:
773 seconds on GitHub where the two took 1,768
(run 51933942151).

Since 2026-12-26T05:07-05:00 a pull request that only raises versions starts the checks that always run and one that compares versions
(it started 37 of 48,
102 to 104 machine-minutes each time),
and a new entry in a package list starts only what runs that package
(two new packages started 39 of 48,
342 to 445 machine-minutes in each of four runs).
Before 2026-12-26T02:47-05:00 pull requests had used 1,822 machine-minutes in 23 hours.
No pull request has run with it yet.

Since 2026-12-26T04:10-05:00 a changed program that runs the TypeScript tests calls for the packages the push reaches
and ten packages at most,
one for each way the tests run:
four of five recorded pushes that tested about 230 packages test 19 to 60 with it.
The limit for a crawling download can be turned off for a connection that is always slow
(`--field no-enforce-download-speed=true`,
or the repository variable `NO_ENFORCE_DOWNLOAD_SPEED`).

Since 2026-12-26T03:33-05:00 window tests take the nested compositor from GitHub's cache,
where each job built it for 2 to 3.5 minutes:
one job took 138 seconds with it and 377 without.

Since 2026-12-26T03:16-05:00 `mvm/cli` runs its tests in parts of about 165 seconds each,
where they took 97 to 191 before,
and a test file no run has measured counts as the average of its package.

Since 2026-12-26T02:16-05:00 the daily update reports a package only while the newest push run still has it red,
and closes its own open reports once a run passes the package,
with a comment that names the run.

Since 2026-12-26T01:55-05:00 the plan of a run names the files that made it go over every package,
the first three by path and how many more there are,
and for a lock file what in it changed.

Since 2026-12-26T01:30-05:00 a push tests what it reaches:
the TypeScript tests follow the files a package really imports
(before,
one new helper file in `test-harness/core` ran those of 248 of 265 packages),
a `package.json` with only a new version chooses nothing,
a step that only reads out a job's results does not count like the programs that judge a package,
a list with one entry for each package chooses the packages of its changed entries,
and a list of measured times chooses none.
Fourteen recorded pushes of `main` choose 5,
32,
54,
79 and 221 packages of about 230 with it,
and all of them nine times:
in five of these only because a program the test job loads changed,
and in four because the rest of the push reaches nearly every package by itself.

Since 2026-12-26T00:19-05:00 the daily update takes the plugin bundles GitHub built for its commit,
builds none on the owner's computer,
and leaves a plugin with newer or uncommitted changes alone.
The update of that night is its first real run.
`task-take-plugin-bundles` takes them by hand,
from Pants too since 00:07.

Since 2026-12-25T23:46-05:00 a change of `push-checks.yml` counts for a check only when it touches the check's own job
or a setting at the top that reaches every job.
Since 2026-12-25T23:12-05:00 a `package.json` that changed only its version chooses no package for Oxlint.
Alone that narrows little:
in nine of ten recorded ranges that chose more than a few packages something else chose them too.

Since 2026-12-25T13:55-05:00 a unit test task builds what its tests read,
in 125 packages,
and a guard names the next one that does not.
Run 51833298502 tested all of them with it:
only `mvm/cli` is red,
for causes it had before.
The package tests check built each of them twice after that,
until 2026-12-25T15:02-05:00.
Since then runs started by hand on one branch work at the same time as well,
where the second waited and a third cancelled it.
Of 123 packages 95 got faster with it,
the median by 14%,
while their sum grew from 32.7 to 34.5 minutes (runs 51833298502 and 51836043664):
the packages were divided over the machines in another way,
and two costly builds that several packages need,
the test compositor (about 140 s) and a native library (about 45 s),
were made on two machines instead of one.
Nothing keeps packages that share such a build together yet.
In `main`'s first whole run with it (51843381525) the TypeScript tests took 102.4 machine-minutes,
against 97.8 in the one before (51828763379),
so it shows no gain there.
That run took 49.6 minutes from its first job to its last,
against 34.5:
a shared library had changed,
which selected nearly every Rust crate
(148.6 machine-minutes of Rust tests and Clippy against 34.7),
and jobs waited up to 23 minutes for one of the 20 machines,
which the runs of our branches use as well.

Since 2026-12-25T15:04-05:00 the fuzz and smoke runs of every `.fuzz` package have a job:
each night runs the tasks that read something changed and those that were red
([how](../../package/monorepo-task/core-exec/README.md)).
Before,
no job ran them but for two short ones.
In the first whole run (51808412880) no property and no campaign failed.
The night leaves out two,
each with its reason beside it:
the endless campaign over `deepmerge-ts`,
in whose place it runs one that ends after ten rounds
(175 seconds in run 51843612031),
and the Git wrapper's smoke run,
whose instrumented build needs more memory than a hosted machine has
(with its session).
No night has run yet.

Since 2026-12-25T14:28-05:00 the limit of a check ends a task with everything it started
(before,
it killed Pants alone and the task ran on),
and all 1,745 tests of `cargo-shadow/cli` run in CI.
A container that a stopped task started still runs until its job ends.

A crate release publishes the commit it names,
whatever `main` does meanwhile,
since 2026-12-25T06:21-05:00
([how, and the rescue](../decision/releases-run-in-ci.md)).
The first real one,
an alpha of `before-enter`,
went through whole.
An alpha goes to GitHub alone,
so an upload to crates.io from a release branch has not been seen yet.

Both this computer and GitHub are full
(load 96 on 30 threads and all 20 machines running with 12 jobs waiting,
2026-12-25T00:49-05:00),
because most landings change what selects every package,
and then `main`'s run tests nearly everything for about 48 minutes.
So finished branches land in bundles:
one round of checks here and one run on GitHub for all of them.
A run that GitHub lists as queued can have most of its jobs running;
count jobs,
not runs.
Checks of one branch run on GitHub for the packages it changes only:
`gh workflow run push-checks.yml --ref <branch> --field checks=package-tests --field packages='<folders>'`.
A landing that finds `main` moved in the same area merges and checks again before it pushes.
A landing that changes a file other tests import runs every test that imports it:
on 2026-12-24 a landing broke `pants-setup.unit.test.ts` through a shared fixture and nobody had run it.

## Main is red and does not say why

- **The checks `main` had on the afternoon of 2026-12-24 are repaired**:
  run 51699631507 passed all of them but the lint of one research page,
  whose 287 links are mended since (`git log -- doc/research/prior-art-for-a-local-secret-store-2026-12-24.md`).
  Run 51706823465 is the first with this evening's new checks,
  the tests of every TypeScript package and Clippy and rustfmt of every crate among them,
  and shows the packages listed on this page red.
- **What is red on `main`**:
  every cause of run 51928558014 (commit of 2026-12-26T04:30-05:00) is mended since,
  and run 51933087344 is the first with all of it.
  Two tests are red now and then,
  each with its session:
  `MediaIndexListingHeapTest` of `music-player/android-app`,
  about once in four runs,
  which counts right:
  a list made on the way stays held after a listing;
  and one test of `mvm/cli` of an interrupted request to Google,
  red once on GitHub and green on this computer.
  Run 51928558014 took 42 minutes and 392 machine-minutes,
  with 39 for the TypeScript tests where the run before took 92,
  the first with the sample for a changed test program.
  Clippy with 117,
  the closure rule with 65 and Oxlint with 34 still went over everything.
  Run 51918901939 is the cheapest so far:
  34 minutes and 242 machine-minutes.
- **Two container tests have no measured time**:
  `test.gate-image` of the ZFS request crate,
  a target of its own since 301ba7642c1 (2026-12-26T06:22-05:00),
  and its `test.tooling`,
  which holds the time from before.
  The first run on GitHub that has them gives both
  (`ci-push-checks-container-tests-times.data.ts`).
  The crate's own tests no longer build that image,
  which took about seven minutes.
- **A crawling download holds a machine for minutes**.
  Run 51904811099 took 74 minutes from its first job to its last,
  589 minutes of machine time,
  and its longest job was the source navigator's (`ide/app`) with 45 minutes:
  11 of them downloading the repository,
  for which nine other machines took 39 seconds at most,
  16 building the program without optimization,
  3 building the nested compositor,
  9 building the program again with optimization for one window test,
  and one running its 832 tests.
  A limit lets Git end a transfer that stays under 1 MB each second for a minute,
  after which the checkout action starts it again,
  three times at most:
  run 51915183329 shows it with a limit no connection can meet.
  The four jobs that ask for their files only after the fetch have no limit,
  because the action tries that part only once.
  In run 51928558014 that part crawled for 654 seconds in the quick checks.
  So the plan and the quick checks,
  which take every file that way,
  get a first try with the limit and a second one without it:
  run 51931179259 shows the second one finish after a first one that could not
  (on `main` since 2026-12-26T05:09-05:00).
  The other two take a few folders only.
  On `main` since 2026-12-26T03:16-05:00.
  The same double build in the browser picker was measured and left as it is
  ([why](../planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md)).
- **A whole push run of `main` takes 25 to 39 minutes** from its first job to its last
  (25 in run 51895578045 with 269 machine-minutes,
  30 in 51872324308),
  where the one before those took 52 (51858781061),
  the others of that day 35 to 50,
  and those of the night before 60 to 80.
  Run 51872324308 is the first with the plan as a job of its own:
  21 of its 25 jobs started within a minute and all within seven,
  where jobs of the run before waited up to 18.
  How long a run waits also hangs on what else runs:
  all sessions share the account's 20 machines.
  What that run spent,
  309 machine-minutes in all:
  - the TypeScript tests,
    107 in six jobs,
    the longest 21 minutes,
    of which `mvm/cli` takes about 15 by itself;
  - the closure rule,
    59,
    and Oxlint,
    32,
    both over every package,
    which the narrow lists end;
  - the Android checks,
    28 in one job,
    the last to end;
    on `main` since 2026-12-25T19:47-05:00 they are two of 14 and 17.
  Pushes that arrive meanwhile wait,
  and only the newest of them gets a run:
  193 of the newest 200 runs were replaced that way without starting.
  Since 2026-12-25T13:35-05:00 the suite of `core-exec` no longer waits for one file
  (144 s became 16,
  107 became 45),
  and its job fetches no history,
  which took 76 to 110 s and which no test read any more.
  Smaller checkouts were measured and dropped
  ([why](../planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md)).
- **A lock file can be written without anyone asking for the age or the publisher of a crate**,
  on this computer:
  an agent's shell finds `/usr/bin/cargo` before our shadow of it,
  and `cargo metadata --offline` writes a missing or stale lock file with the newest version the local index holds:
  so three lock files took crates that were hours old on 2026-12-25.
  The lock check on GitHub finds them,
  but only after the push.
  With the session of the Git wrapper:
  the shadow comes first,
  and judges every command that changes a lock file.
- **The account's hourly limit of GitHub calls was used up from about 04:40 to 04:49** on 2026-12-25,
  mostly by one script that read 3,300 logs.
  One program asks for all sessions since.
- **Four of 38 finished push runs passed** in that window (360 more were replaced while waiting,
  which is intended:
  [push runs on main finish](../planning/push-runs-on-main-finish.md)).

- **A push run took 65 minutes because of one job of 61.**
  On `main` since 2026-12-25T05:55-05:00 that job is three.
  The first run of `main` with it (51775608627) had its work done after 46 minutes,
  up to 23 of them waiting for machines other runs held;
  the seven runs before it took 48 to 80.
  Its longest job is now Clippy with 30 minutes.
  The closure check took a quarter of its machine time,
  because it compiled the rule's own library again for every crate;
  since 2026-12-25T10:27-05:00 it takes half,
  54 job minutes for 104 and 113.

- **The package store of this computer holds 92,402 entries of checkouts that are gone**,
  of 100,778
  ([which, and why](../troubleshooting/pnpm-global-virtual-store-keeps-an-entry-for-every-checkout-behind-a-link-override.md)).
  No build step reads them since 2026-12-25T06:59-05:00.
  They are not removed yet:
  each new worktree writes its own again,
  so the growth ends first.

## Packages that CI does not test

Counted on 2026-12-24 over 309 package folders,
by comparing each `BUILD` file with the tasks the workflows and the push-checks catalogue name
([the counts](../audit/ci-package-and-job-counts-of-2026-12-24.md)).

- **Three TypeScript packages were red in run 51733266028**:
  `config/pnpr`,
  mended on `main` since 01:28,
  `crate-release/cli`,
  whose table of crates lacked the secret store,
  mended on `main` since 2026-12-25T03:13-05:00,
  and `mvm/cli`,
  which hangs until its time limit and has a writer in its own session.
- **Every Rust crate passed its tests,
  Clippy and rustfmt on `main`** in run 51733266028 (2026-12-25T00:37-05:00),
  for the first time,
  with every package's Oxlint,
  the closure rule and the browser tests.
  The Git wrapper's own check `unit-git-policy-cli` was red there
  (`accepted_cases_match_evidence_and_cleanup`),
  with the wrapper's session.
- **Some crates have no format check yet.**
  `unit_test_exempt_packages.json` names each with its reason (`rust-format-check`),
  and `package-test-kinds.ts` fails for one that has neither the check nor a reason.
- **The Android app's device tests did not compile**
  (`PeakSweepWorkerTest.kt:271`),
  which its new job in the push checks found on its first run.
  Fixed;
  the job is green in run 51690219096.
- **That job downloads what only the tests need on every run.**
  Saved with the rest,
  the Gradle cache entry is about 1.2 GB,
  against the 650 MB that [the caching decision](../decision/ci-caching.md) allows for one.
  [Measured](../audit/gradle-downloads-of-the-android-checks-what-fills-them-2026-12-24.md):
  what only the checks need is 727 MB,
  151 MB of it a second Gradle distribution for the Kotlin linter's build.
  Without that,
  an entry of its own is 576 MB and fits the rule.
  Not built:
  it would save about 27 seconds of a run of about 20 minutes,
  by the audit's estimate.
  Issue 1024.
- **Code that only macOS or Windows compiles is not linted in every crate.**
  The three firewall programs have a Clippy target for Windows and always had;
  every other crate had none,
  and macOS code was never read.
  On `main` since 2026-12-25T05:08-05:00 the Rust lint reads it for each crate whose dependencies allow it from Linux.
  The rest are named with their reason in `unit_test_exempt_packages.json`
  (`rust-windows-clippy`,
  `rust-macos-clippy`);
  `file-manager/app`,
  `chromapm`,
  `monochromatic-lint` and the music player on macOS need a runner of that system.
- **Twelve tasks are named by hand** in `ci-push-checks-catalogue.data.ts`.
  A test task that no job runs is red since 2026-12-25T07:22-05:00 unless an entry gives the reason,
  so coverage grows with the repository now.

## Packages without the right kinds of tests

First count,
by a script that reads file names and text,
so each gap is confirmed before a test is written.
263 packages need tests;
13 have every kind.

- **Four packages still need a speed test** (rule `HFM` in `AGENTS.md`),
  counted at 2026-12-25T23:24-05:00,
  all in the work of other sessions:
  `chromapm/cli`,
  `git-policy/cli`,
  and `music-player/design` and `music-player/search-core`.
  On 2026-12-24 there were 249.
  Since 2026-12-25T09:50-05:00 a package without one is refused unless `speed_test_entries.json` says why:
  the test is still to be written,
  another package's test covers it (58),
  or nothing in it takes time (39).
  Which package needs which test is in [the audit](../audit/ci-speed-tests-which-packages-need-one-2026-12-24.md).
  The entries "covered by" come from what imports what,
  and nobody has followed each through a run.
  Written one package at a time.
- **`no-arrow-function` reads a file again for arrow functions inside each other.**
  Three rules like it are mended since 2026-12-25;
  this one is known and held by its test.
- **Nested phrases of `i18n-compose/core` take the square of their depth**,
  because the joined text is copied whole at each level to read its last character.
  Its test of 2026-12-25 measures a depth no page reaches
  and holds the known behavior,
  so it says when that changes.
- **Three commands load modules at each start that they do not use**
  (15 to 23 times an empty Node program,
  by their tests of 2026-12-25).
  `music-player/desktop-e2e` and `music-player/readme-gallery` load those of every subcommand,
  which is with the music player's session;
  `terminal-recording/windows-desktop-video` loads every backend of `mvm`,
  which ends when `mvm` loads only the one a command uses.
- **Two commands start slowly for a known reason**,
  found by the start-time tests of 2026-12-25:
  `dependency-catalog/cli-cube` bundles its page's program with Rolldown on every run
  (17 to 24 times the processor time of an empty Node program),
  which belongs in its build;
  and `llm/token-count` loads the whole Anthropic library
  (10 to 12 times),
  which every count needs,
  so loading it later would only make `--help` faster.
  Neither is being changed:
  each costs under a second of a command a person starts now and then.

## Security

- **One checkout leaves its token for every later step**,
  the one in `npm-release.yml`,
  because that job pushes.
  Not a defect;
  28 others were repaired on 2026-12-24.
- **zizmor sees no program a step starts**,
  so a write to `GITHUB_PATH` or a download inside one is not among its findings.
  Its check runs in the push checks since 2026-12-24 and finds nothing in `.github/`.
  Not a defect of ours;
  those programs have tests.
- **CodeQL reads no `package/git-policy`**,
  the largest crate.
  Its extractor fills the machine's memory and GitHub shuts the machine down,
  with the crate's test files left out too
  (run 51705971074;
  [the investigation](../audit/codeql-loses-its-machine-on-the-rust-crates-2026-12-24.md)).
  All other Rust is read every night in two parts since 2026-12-24T22:06-05:00
  (until then none was).
  The first night (run 51772185611,
  2026-12-25T05:41-05:00) read 6,065 files without an error and 15 with one;
  the longer part took 58.5 of its 90 minutes.

## Workflows that break the repository's own rules

- **75 jobs had no time limit** on the afternoon of 2026-12-24.
  None is left,
  and `every-job-of-a-workflow-has-a-time-limit.unit.test.ts` keeps it so.
  A run on `main` has not shown the test yet.

## Releases that no test ran against

Found by a review on 2026-12-24 and confirmed at the source.

- **A crate is tested before it is published,
  and no real release has shown it.**
  On `main` since 2026-12-24T22:34-05:00;
  a dry run passed (51714064672).
  Alphas wait for no tests by the owner's rule of 2026-11-11.
  Their two jobs,
  `publish-crate-alpha` and `create-release-alpha`,
  passed in a real release on 2026-12-25
  (run 51730315635,
  `git-policy-cli` 0.6.1-alpha.143,
  published from its own release branch).
  No crate has gone to crates.io from such a branch yet.
- **The two product releases run their own tests before publishing**
  ([the decision](../decision/a-product-release-runs-its-own-tests.md)).
  Still open:
  nobody runs the IDE's tests that need a graphics card or the `gui` feature,
  or its `bin/` tests,
  the player's `test.e2e`,
  `test.release` and Android device tests,
  or any test on ARM64 Linux with glibc,
  though both releases ship ARM64 Linux files.
  No real release has passed the new tests job yet.
- **No single dry run of the music player has passed on every platform at one commit.**
  The test that failed on macOS is mended:
  a dry run of macOS alone passed all 2,374 tests on 2026-12-25 (run 51770634398);
  the other platforms passed the day before,
  at an earlier commit (run 51723983874).
  A release proves it,
  and the owner wants no rehearsal of everything as a routine.
- **The private registry takes a package once the push checks passed its tests**,
  on `main` since 2026-12-25T01:28-05:00.
  The first one (run 51748270337) sent out 105 versions
  and held 4 for red tests of theirs or of what they need.
  It ended 89 minutes after the push:
  65 of them were the push checks,
  which tested nearly every package,
  and 12 a wait for a machine.
  On 2026-12-25 at 12:22 it held `mvm/cli` back for its red tests,
  and with it a package that depends on it,
  and named the reason and the commit (run 51820875334).
- **On Windows,
  Node is checked against a list from the server it came from**,
  because the lock file records no Windows archive.
  chromapm cannot record one yet:
  its list of platforms has Linux and macOS only
  (`package/chromapm/cli/src/toolchain/update_resolve.rs`).
  Open.

## Tests that pass without testing

Found by a review on 2026-12-24 and confirmed at the source or by the session that owns the package.

- **`test.unit` of the Android app runs its TypeScript tests only.**
  `test.unit.app` runs the Kotlin ones.
  To join them,
  whatever runs every package's `test.unit` must first be able to install the Android toolchain or leave this package out.
  Open.
- **`test.hetzner`,
  `test.gcloud` and `test.ovh` of `package/mvm/cli` pass when the credential is missing.**
  In work by the session that owns them.
- **Five test files of `package/pi-shared/subagent-driver` pass without a user manager or Podman.**
  In work by the session that owns them.

Not a defect:
`test.push-check` of `package/cargo-shadow/cli` leaves tests out and ends with success by the owner's decision of 2026-11-15,
and names each one it left out.

## Tools that say yes without looking

- **The push lint reads only changed files**,
  so a rule that starts to apply to an unchanged file showed up in the daily run alone.
  On `main` since 2026-12-25T05:08-05:00 a push that changes a rule lints the whole tree;
  no run there has shown it yet.

## Left over

- **Most packages that `npm-publish.yml` offers cannot publish yet.**
  It offers every public package,
  and `npm-publish-offers-every-public-package.unit.test.ts` keeps the list so.
  The [decision record](../decision/npm-publishing.md) names it as the trusted publisher
  of `logger/core` and `fs-path/core` only;
  each other one first needs [a first publish by hand](../runbook/publish-npm-package-first-time.md).
  The install check of its workflow failed for 19 packages on 2026-12-25:
  16 need a package of this repository that npm does not hold at that version,
  and `config/dprint`,
  `ownership-marker/foreign-borrowed` and `pnpm-override/stub-throwing` fail it as they are built.
  Open.

- **Two commands of `package/pi-shared/subagent-driver` answer bad input badly**,
  found by their new tests on 2026-12-25.
  `check-a-start-after-a-merge-to-the-drivers-source` ends with a `NotAnOrdinaryFileError` stack
  and no "no round started" lines when the driver dies before it writes anything
  (`what-a-run-folder-without-a-turn-holds.ts` reads the `bin/` folder as a file).
  `hold-the-write-and-sync-probe` ends with an uncaught stack and status 1 on a bad command line
  (its status 2 is never reached),
  refuses `--help`,
  and its `--print-the-start-line` does not quote a word that holds a space.
  Open.

- **The root's own aggregate tasks can read a file that a build beside them removes**
  (`//:test.unit`,
  `//:lint` and their steps),
  when an older build is still there and the name of a chunk changed.
  No build empties its folder any more since 2026-12-25T05:18-05:00,
  and a fresh checkout as in CI does not meet this.
  Open.

- **215 of 664 test tasks run in no workflow**,
  each with its reason in `ci-push-checks-test-tasks-no-job-runs.data.ts`
  (2026-12-25;
  [what they were a day before](../audit/test-tasks-that-no-workflow-runs-2026-12-24.md)).
  Most need arguments,
  a rented machine,
  a person's hardware or hours:
  the long fuzz runs,
  the benchmarks and the mutation campaigns have no schedule yet.
  Two short fuzz runs are push checks (`logger-fuzz` and `toml-edit-fuzz`);
  `git-policy-cli-fuzz` only type-checks its package.
- **Three programs outside `core-exec` still download once**,
  so a lost connection ends them:
  `crate-release/cli`,
  `test-container/core` and one program of `terminal/app`.
  Every download of `core-exec` tries again since 2026-12-25T10:00-05:00.
  In work.
- **Every start of a built command reads its own sources again**,
  to notice that it is stale:
  23 files before `terminal-exec` opens a terminal,
  counted on 2026-12-25.
  And a command built from many modules opens each:
  56 of one library for one `backup-path`.
  `launcher` starts from one bundled file since 2026-12-25T08:49-05:00;
  if that holds,
  the other small commands can follow it.
