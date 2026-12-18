# The subagent driver's suite failed on a busy host, and its waits were why

Note 2026-12-16T23:25:58-05:00:
`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` left the tree on 2026-11-23 in `f0f870e305`.

The agent that built the overdue-agent watch reported two failed runs of the suite in
`package/pi-shared/subagent-driver` while the host's load average was 106,
with waits of 60 s,
and called them "the known contention behaviour".
No failing test name or output was kept,
and a later run on the same branch passed.
This record enumerates every wait the suite had,
the failures that a capped processor reproduced on 2026-11-09T05:20:00-05:00 and later,
the mechanism each one measured,
and what each fix does not claim.

## The waits the suite had

Every wait in the suite is one of these.
The files that hold only stand-ins (`look-at-pi-runs`,
`running-pi-units`,
`checked-runs`,
`tool-call-times-of-a-feed`,
`parse-*`,
`end-reasons`,
`read-pi-fields`,
`environment-without-credentials`,
`split-pi-output`,
`watch-for-overdue-runs`,
`overdue-limits`) hold no clock and no timer.

### `src/drive-pi-subagent.unit.test.ts`

- `waitForLine` polled every 20 ms for a feed or stand-in log line,
  and gave up after `WALL_SECONDS`,
  which was 60 s:
  the same 60 s as the run's own wall clock.
  On a host slow enough to delay start-up and one event,
  the run reached its wall clock first and the line could no longer be written.
- The run's `--wall-seconds` was 60 by default,
  1 s for the two tests whose subject is the wall clock,
  and 4 s
  for the stalled delivery.
  The 4 s one asked a delivery to happen before a wall clock that start-up alone can spend.
- `--idle-seconds` was 0.2 s by default and 60 s in the tests that keep the run alive while a test acts;
  the 60 s idle sat under a 60 s wall clock,
  so neither could be trusted to outlast the other.
- `stopBounded` waits 120 s for the driver to leave after a SIGKILL,
  and the driver ran under `execFile`'s own 180 s timeout:
  both are safety nets that no working test reaches.

### `src/connection-to-pi.unit.test.ts`

- `GRACE_MILLISECONDS` (1.5 s) bounded each of the four stages of ending Pi:
  its input closing,
  one signal,
  the last signal,
  and the copy of its standard error.
  A starved host delays Pi's own exit,
  and the test then saw a signalled end where it expected `code: 0`.
- `ANSWER_MILLISECONDS` (10 s) bounded an answer that must arrive.
- `SHORT_ANSWER_MILLISECONDS` (50 ms) bounded an answer that must not arrive,
  next to a stand-in that leaves 1 s after starting;
  the test then asserted Pi had not left yet,
  which is two timers racing.
- `REPORT_DEADLINE_MILLISECONDS` (10 s) bounded a report or a log line the connection writes as the event arrives.

### `src/record-of-pi-run.unit.test.ts`

- `FEED_FAILURE_DEADLINE_MILLISECONDS` (5 s) bounded the feed's open failing,
  which is an in-process file open in a folder that is not there.

### `src/run-command.unit.test.ts`

- A 100 ms bound kills `sleep 30`,
  and the test asserts only that the whole call took less than 30 s,
  so no host schedule can decide it.
  Nothing here needed a change.

## What was measured: a capped processor reproduced these failures

Every command ran in its own `systemd-run --user --scope` with `CPUQuota`,
`MemoryMax`,
`TasksMax` and `IOWeight=10`;
a quota is a limit,
never load.

```sh
systemd-run --user --scope --property=CPUQuota=50% --property=MemoryMax=8G \
  --property=TasksMax=1024 --property=IOWeight=10 \
  -- mise run //package/pi-shared/subagent-driver:test:unit
```

The whole package's suite at 50 percent of one processor failed on the stalled delivery:

```text
[drive-pi-subagent] [an inbox answer that stalls ends at the wall clock, not on a delivery that never returns]
  [FAIL] (9.0s) AssertionError: expected undefined to equal false
  @drive-pi-subagent.unit.test.ts:619 expect(run.feed.find((entry,) => entry.kind === 'inbox',)?.success,).toBe(false,);
```

The driver's own file alone at 25 percent failed thirteen tests in one run.
The three that name a measured mechanism:

```text
[a run that never settles ends at the wall clock and is aborted] [FAIL] (18.9s)
  AssertionError: expected [ 'get_session_stats' ] to include 'abort'
[an inbox answer that stalls ends at the wall clock, not on a delivery that never returns] [FAIL] (13.7s)
  AssertionError: expected 'pi-exited' to equal 'wall-clock'
[sends the prompt file and each inbox message whole to Pi] [FAIL] (60.1s)
  Error: the file never showed "kind":"settled","n":1
[a Pi that exits while the watch runs ends it as pi-exited] [FAIL] (60.4s)
  Error: the file never showed "message":"hello"
[a rejected first prompt fails at once instead of waiting for the wall clock] [FAIL] (76.1s)
  AssertionError: expected 'wall-clock' to equal 'prompt-rejected'
```

At 15 percent,
the same file failed the abort assertion alone:

```text
[a run that never settles ends at the wall clock and is aborted] [FAIL] (22.3s)
  AssertionError: expected [ 'get_session_stats' ] to include 'abort'
```

The recovered model error failed once in a run at 15 percent:

```text
[a model error that an automatic retry recovers still ends clean] [FAIL] (25.1s)
  AssertionError: expected 1 to equal +0
```

One failure in that 25 percent run was not this defect:
`an inbox entry that is a named pipe is set aside instead of waiting for a writer` failed with `spawn mkfifo EAGAIN`,
which is the host refusing a fork,
and the same cap did not reproduce it later.

## Cause and fix

- **A run's wall clock and a test's wait were the same 60 s.**
  The driver counts the wall clock from before Pi starts,
  so start-up is inside it;
  a test that waited 60 s for an event was racing the limit that ends the run.
  The runs a test ends itself now allow 300 s,
  and a wait for a line ends as soon as the driver has ended,
  throwing the lines the file did carry instead of a bare "never showed".
  Removal check:
  with 60 s restored and the abort assertion put back,
  the driver's whole file failed at `CPUQuota=15%` with
  `expected [ 'get_session_stats' ] to include 'abort'` (27.3 s) and,
  at 25 percent,
  with the same assertion
  (18.1 s).
  Not claimed:
  that 300 s is enough for every host,
  only that it is far above the events a test
  waits for and that a run which truly hangs still ends either at that bound or at the test's own outer deadline.
- **A stalled delivery was asserted through a wall clock shorter than start-up.**
  The event that matters is the bound the watch asks for when it delivers,
  which is no more than what the run has left.
  A new test in
  `src/watch-pi-run.unit.test.ts` hands `watchUntilEnded` a connection that stalls for exactly the bound it
  was given and a real feed and inbox,
  so the claim is measured with no process starting.
  Removal check:
  the delivery bound restored to `COMMAND_ANSWER_MILLISECONDS` fails it with `expected 30000 to be at most 600`.
  Not claimed:
  that the removed end-to-end test covered the claim elsewhere,
  only that the claim is now measured at the seam and the failure paths around it (a refused message,
  an unreadable entry,
  a named pipe) stay covered end to end.
- **A run whose wall clock ended before Pi's first event was asked to abort.**
  The teardown aborts only a Pi the record holds at work,
  and the wall-clock test could not know Pi had started a turn inside a 1 s limit on a slow host.
  The abort is now asserted on a run the test ends with its stop file after the feed has
  shown Pi's work (`a message dropped between agent_end and agent_settled goes as a steer`),
  where nothing depends on a clock.
  The wall-clock test asserts what a run over its wall clock always ends with:
  the wall clock reason and a recorded Pi exit.
  Not claimed:
  that the composition of the two is the same single test.
- **A recovering retry was written after the settle it answers.**
  The record takes an error as the run's own only when Pi settles on it,
  so a settle between the error and the retry leaves the failure standing until the retry's reply clears it,
  and a watch that looks in that gap ends the run.
  A probe that feeds the record in that order,
  with the retry two looks later,
  ends `model-error` every time.
  The stand-in's recovering retry now answers the error inside the same burst,
  and the post-settle clearing stays covered by `the record of a run`,
  "a later reply that succeeded clears a model error Pi settled on".
  Not claimed:
  that real Pi never settles before an automatic retry;
  no evidence either way was gathered.
- **Pi's leaving got 1.5 s per stage.**
  The tests about Pi leaving on its own terms now leave the bound the driver ships (5 s);
  the 1.5 s bound stays only where the stage bound is the subject (a Pi that ignores its
  input closing or its first signal,
  and a standard-error copy that never finishes).
  Not claimed:
  a reproduced failure.
  The stand-in left within either bound at every cap tried,
  including 10 percent of one processor,
  so this raise is the driver's own shipped bound applied to the tests,
  not a measured defect.
- **An answer that must arrive and a report the connection makes had 10 s.**
  Both are now 60 s;
  they cost nothing unless the connection itself is broken.
  No failure was reproduced for either.
- **The feed's open failure had 5 s.**
  It is an in-process open;
  the wait is now 60 s and names what never appeared.
  No failure was reproduced for it.
- **A killed driver reported a null exit status.**
  `exitOf` now names the signal in the text a failing test prints,
  so a test the outer deadline killed says so.

## Verification

- `mise run //package/pi-shared/subagent-driver:buildAndTest`:
  28 suites pass,
  no failure.
- `mise run //package/pi-shared/subagent-driver:lint`:
  clean.
- The whole suite at `CPUQuota=50%`:
  passes,
  25 s for the driver's file.
- The driver's file alone at `CPUQuota=15%`:
  passes in 276.7 s.
- The connection's file alone at `CPUQuota=10%`:
  passes.

## Two tests that decided their ending on the host's speed, found 2026-11-09

Two tests in the driver's file passed on a quiet host and failed on the one this was written on,
at load average 83 on four processors,
after the retry work of that branch added runs to the file.

- The test that a message dropped during a retry wait goes after the retry prompt
  asserted the message went as a `prompt`.
  The driver chooses `steer` or `prompt` from `record.isRunning()` at the moment the message is delivered,
  and Pi's settle for the retry's own run can be unread while the read of Pi's answer finishes.
  On a loaded host the message then went as a steer to a run Pi had just finished.
  The order of the messages is what the finding was about,
  so the test now reads the messages themselves and not the command that carried each one.
- The test that a retry is held while an inbox-started run is going
  gave the run a 3 s wall clock and let the wall clock end it.
  On that host the stand-in's own start-up spent the 3 s:
  the feed showed `state` at 3003 ms and the first prompt was answered `no answer in 0 ms`.
  The run now has the file's ordinary 300 s backstop,
  and the test ends it with the stop file after waiting out the looks in which a retry that should not go would have gone.

The stop file ending such a run reports `model-error`,
not `stop-file`:
a failure stays until a reply succeeds,
so a run stopped while its failure is unanswered has not finished its task.

## A session note that went missing, seen once in the suite on 2026-11-19

A review of the temporary-folder change ran the whole package suite once and saw one test fail that
this record did not name
(`keep/unit-suite-at-tip.log` in `/home/user/temp/agent/review-of-the-temporary-folder-a-run-gives-pi-2026-11-19/`;
scratch,
deleted on 2026-11-27;
what this record uses from it is stated here):

```text
[drive-pi-subagent] [leaves a session alone that Pi reports and this run did not make]
[FAIL] (3.6s) AssertionError: expected 'undefined' to include 'other-run.jsonl'
@drive-pi-subagent.unit.test.ts:2254 expect(String(noted?.problem,),).toContain('other-run.jsonl',);
```

The test is named here and nowhere by its line,
because the lines move and the name does not:
it is `leaves a session alone that Pi reports and this run did not make` in `src/drive-pi-subagent.unit.test.ts`.

The test resumes a session and has its stand-in Pi report another run's session file,
which a run must refuse and note as `session_at_rest` with the file's name.
The failing line means no such note was written,
which happens when the run decided Pi named no file at all and masked its own copy,
so the answers that should have named the reported file did not.
That mechanism is **inferred** from the source and from what the test needs,
not observed:
no answer of the stand-in was kept from the failing run.

### What each run answered

The same test file was run four times on 2026-11-19 away from the suite,
twice at the branch's tip and twice with `src/supervise-pi-run.ts` put back to `main` in a scratch copy of the package:

- Tip run one and tip run two:
  the whole file passed,
  no `[FAIL]` line
  (`keep/session-flake-tip-run-1.log` and `keep/session-flake-tip-run-2.log`).
- The control's two runs:
  the only failing test was the new folder test,
  which is what `main`'s supervisor is expected to fail,
  and the session test passed in both
  (`keep/session-flake-control-run-1.log` and `keep/session-flake-control-run-2.log`).

The review measured the same test green six times alone at the tip and three times at `main`,
and measured one test taking 3.6 s inside the suite against 1.6 s for the two tests alone,
so the comparison is one test inside the suite against two tests alone,
not a rate for one test in either place.

The test did not reproduce in the four runs in section `What each run answered`,
nor in the review's nine runs outside the suite.
The one failing run was inside the suite,
and what is recorded here is that the same test can fail there while passing alone,
which is the contention this record names rather than a defect a run can be pointed at yet.
A suite run that fails on this test alone is this record's subject,
and a suite run that fails on it should keep the failing run's feed and stand-in log before anything is concluded.

## A store read that is not JSON, seen in the suite on 2026-11-19

Three tests of the package's suite failed this way on 2026-11-19,
each of them building its store with `createSopsFixture`:

```text
SecretEnvironmentUnreadableError: the .env.local.json of … holds values of this machine's secret environment and cannot be read,
so no value of it could be masked before it reached the model, and no run was started:
.env.local.json is not the JSON a sops store is (the read failed with SyntaxError)
```

The three:

- `reads the store, Pi own files, the shell start-up file and the environment, naming each source`
  and `arms an OAuth credential Pi own schema names, a shell value with a comment after it, and a key that begins with a slash`,
  both children of `src/secret-values-of-this-machine.unit.test.ts`,
  at the tip of the temporary-folder branch (`keep/full-suite-at-the-branch-head-b0324ec24b.log`)
  and once at `40e906d6de`,
  an ancestor of `main`
  (`keep/full-suite-at-base-commit-40e906d6de.log`),
  while a later run at that same base passed
  (`keep/full-suite-at-base-with-the-store-probe.log`);
- `refuses to start a run whose secret environment cannot be read, naming the cause and starting no Pi`
  in `src/drive-pi-subagent.unit.test.ts`,
  in the review's one run of the suite at `9f815bc830`
  (`keep/unit-suite.log` in `/home/user/temp/agent/review-answer-at-9f815bc830/`;
  scratch,
  deleted on 2026-11-27;
  what this record uses from it is stated here).

Every one of them reads a store the fixture made,
and the failure is the store's own text not being JSON,
so what is short is the file the fixture wrote,
not anything the run did with it.

It was met again on 2026-11-27T18:19:55-05:00,
by one whole run of the suite in a worktree whose only change was whitespace in five Markdown files,
on `secret-values-of-this-machine.unit.test.ts` with the same message as above,
and the same file passed alone straight afterwards
(issue 6410,
whose newest comment holds the run).

### The mechanism, measured on 2026-11-27

`createSopsFixture` writes its store from what its own `runCommand` captured,
and `runCommand` on `main` awaits the child's `exit` event and then joins the chunks it has
(`package/env-local-json/core/src/fixture.ts:215-234`).
Node may still deliver a child's standard output after `exit`,
so a store built from what had arrived can be short,
and a short store does not parse.

That this failure's text is what a cut store gives,
and that the wait for `exit` is where the cut happens,
was measured by the env-local-json fixture review of 2026-11-18:
four of eighty waits for `exit` captured nothing,
where eighty of eighty waits for `close` captured the whole document
(`~/temp/agent/env-local-json-fixture-waits-for-close-review-2026-11-18/prompt.md`;
scratch,
deleted on 2026-11-27;
what this record uses from it is stated here;
and the entry naming branch `74dbe1200e` under `doc/handover/cli-git-rust-implementation.md`).

A run of the same probe on 2026-11-27T18:35:53-05:00 measured it again,
on the branch `fix/env-local-json-core-issue-6410-the-sops-fixture-joins-a-tools-output-after-its-pipe-closes-inside-a-deadline-and-names-the-failure`,
at load average 8.03 with four other Pi runs and two other Claude runs in the process list,
eighty waits per arm with eight children in flight.
Each child printed the head of a store,
left a subshell holding its standard output open,
and exited;
the two arms differed in the event their join waited for alone:

- joined at `exit`,
  as `main` joins:
  the whole document 0 of 80 waits,
  empty 8 of 80,
  cut 72 of 80;
- joined at `close`,
  as the branch's fixture joins:
  the whole document 80 of 80 waits.

So the mechanism is measured,
not inferred,
and the probe is known able to show it here:
the same stand-in,
the same command shape and the same count,
with the join's event as the only difference.
Nothing in the driver's store reader is implicated:
it parses the file it was given,
and the file was short.

Branch `74dbe1200e` moved the fixture's join to `close`,
and the later branch above adds a deadline that stops the tool's whole process group;
neither is merged here.
A suite run that fails this way should keep the fixture folder the message names before anything is concluded.

From lines 46408 to 46408 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- **Two more runs ended at 16:19.**
  The author of the push of a branch that is not checked out ended its thirteenth run at `a38c6dbcc7` and reports it **incomplete**:
  of the review's findings the first,
  fourth,
  sixth,
  seventh and eighth are fixed and the fifth closed in code;
  a staged `git rm` is still restored,
  `git rm --cached` still makes every command in that worktree exit 2,
  and four of the branch's own reconcile controls fail since its last rule change.
  A thirteenth run that stopped short gets a fresh run on a new branch from its tip.
  The fixture run for `env-local-json` ended at `74dbe1200e` (two files):
  the fixture joined a program's output at `exit` where the pipe closes later,
  the mechanism behind the driver suite's occasional "is not the JSON a sops store is";
  a cut store reproduces that text,
  and 120 rounds cut none,
  so the rate stays unmeasured.
  Its review is to be queued.
  The idle-window review measured the rate on main on 2026-11-18 (its `keep/probes/`):
  that test file alone failed 5 of 6 rounds with 6 of 18 stores empty for their whole life,
  and a probe of the fixture's own shape with eight children in flight captured nothing in 4 of 80 waits for `exit` and the whole document in 80 of 80 waits for `close`.

## The fixture deadline that failed at a small cap, and what sizes it now

`createSopsFixture`,
`encryptJson`,
`decryptStore`
and `createIdentityFile` bound every tool call through `runCommand`
(`package/env-local-json/core/src/fixture.ts`),
and on 2026-11-27 that bound was 2,000 ms.
The round that merged as `25dec7b462` measured it on a host with four other Pi runs and two other Claude runs,
where the slowest whole `createSopsFixture` call took 18.7 ms,
and its own report found the bound failing
when that fixture ran inside this suite:
at `CPUQuota=400%` four `sops --encrypt` calls failed with `did not complete within 2000 ms`,
while the same suite at 700 percent passed every file that loaded.
The bound is a guard against a tool that never closes its output,
and a call that was merely slow under a small cap was failed by it.

### What the two caps measured on 2026-11-27

One run of `mise run //package/pi-shared/subagent-driver:test:unit` was made at each cap,
with the fixture's deadline lifted to 600,000 ms by a `NODE_OPTIONS` loader that rewrote the module as it loaded:
the shipped default was never edited,
and no call was cut short.
Every call inside both runs recorded its own wall-clock duration.
The other-run counts come from `ps -eo args | grep 'drive-pi-subagent.ts --run-folder='`,
which matches its own `grep` process
(a probe at 2026-11-27T19:33:31-05:00 counted 31 that way and 30 with `[d]rive-pi-subagent`),
so the figures in section `What the two caps measured on 2026-11-27` already have that one taken off.

- At `CPUQuota=400%`,
  between 2026-11-27T19:16:30-05:00 and 2026-11-27T19:19:03-05:00:
  36 calls,
  median 104.2 ms,
  slowest 4597.5 ms,
  which is a `sops --encrypt` call and one of the 36 that the 2,000 ms bound would have failed;
  18 `sops --encrypt` calls had a median of 392.8 ms
  and 18 `age-keygen` calls a median of 99.7 ms.
  Load average was 23.23 when the run started and 33.56 when it ended,
  with 10 and then 12 other Pi runs and two Claude runs in the process list.
  The suite passed,
  228 `[PASS]` lines.
- At `CPUQuota=1000%`,
  the cap a Pi round runs under,
  between 2026-11-27T19:20:18-05:00 and 2026-11-27T19:21:57-05:00:
  36 calls,
  median 39.3 ms,
  slowest 513.7 ms,
  and no call came near the old bound.
  Load average was 12.94,
  with 28 other Pi runs and two Claude runs in the process list at the start
  and 12 other Pi runs at the end.
  The suite passed,
  228 `[PASS]` lines.

### The default now, and what it stands to

Since 2026-11-30 this is no longer one figure:
the call is ended by 60,000 ms of showing no sign of work,
and by a 120,000 ms ceiling whatever it prints,
as the section "A fixture call that was slow but working,
and the window that replaced its deadline" records.
What follows is the reasoning of 2026-11-27 for the 15,000 ms it replaced,
kept as it was written.

`FIXTURE_COMMAND_TIMEOUT_MS` is 15,000 ms.
It is 3.3 times the slowest call measured under the 400 percent cap
and 29 times the slowest under 1000 percent,
it is 5.9 times the 2,564 ms stall a 4 KiB write-and-sync probe saw on 2026-11-17,
and it is no stricter than `SOPS_TIMEOUT_MS`,
the deadline the reader gives the same `sops` child,
so a fixture fails no call the shipped reader waits out.
Fifteen seconds is an engineering bound from one run per cap,
not a demonstrated worst case:
it says how long a hang may last,
not that no host will ever make a call slower than it.
A tool that truly hangs now costs 15 s before its process group is stopped,
where it cost 2 s:
that is what a bound large enough for the calls above costs,
and each test of the fixture makes a handful of calls.

The whole suite was then run once more at `CPUQuota=400%` with the shipped default in place and no loader:
between 2026-11-27T19:27:05-05:00 and 2026-11-27T19:29:37-05:00,
load average 6.76 rising to 9.19,
with 10 other Pi runs and two Claude runs in the process list,
it passed every file,
228 `[PASS]` lines,
and no call met the deadline.
That is the cap where the 2,000 ms bound failed four calls on 2026-11-27.

### Why 32 test files ran under a 400 percent cap

The count is decided by this repository's own test runner,
not by a third-party one:
the `test:unit` template in the root `mise.toml` runs every `*.unit.test.ts` through `runTestFiles`,
whose `fileWorkerPlan` sets the worker count to `Math.min(availableParallelism(), fileCount)`.
This package has 76 unit test files,
so the plan was 32 workers,
and `availableParallelism()` reads the affinity mask:
inside a `CPUQuota=400%` scope `nproc` reported 4
and `availableParallelism()` still reported 32,
so 32 files shared four processors' worth of time.
The plan does honour a cgroup pids limit,
through `MONOCHROMATIC_TEST_FILE_TASKS` and the nearest `pids.max`,
but that sizes processes,
not processors.

The quota is readable next to the affinity mask:
inside a `CPUQuota=400%` scope,
the scope's own
`/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p4152182-i96316691.scope/cpu.max`
held `400000 100000`,
`Cpus_allowed_list` still read `0-31`,
`nproc` reported 4,
and `availableParallelism()` reported 32.
So `nproc` from coreutils 9.12 already answers what the runner needs,
and Node asks a different question.

A cure there would walk from the process's own cgroup node up,
as `nearestPidsLimit` already does for `pids.max`,
read the first finite `cpu.max`,
and cap the worker count at its `quota/period`,
so 400 percent planned 4 workers and 1000 percent planned 10.
What it costs:
a fallback for the hierarchy where `cpu.max` is absent (the root of `/sys/fs/cgroup` on this host has none),
another for cgroup v1 hosts and containers,
a floor of one worker,
and more wall-clock time for a suite that finished in about 150 s at 32
workers while most of its files wait on processes rather than burn processors.
This round changes nothing there;
the choice is the owner's.
The runner now reads that cure,
with the wall-clock cost measured rather than predicted:
see "The processors the cgroup allows,
and the worker plan that read the affinity mask,
measured 2026-12-03" below.

## A compaction report that missed its 300 ms bound, seen in the suite on 2026-11-28

One whole-suite run of this package lost one test to a wait that a `300 ms` bound ended,
and the same file passed three runs alone at a load above that of the run the load was recorded for.
This section records the measurement and proposes no fix;
it is unapproved and non-final until the owner says otherwise.

### What was seen

The whole suite ran at `CPUQuota=300%`,
`TasksMax=3072` and `MemoryMax=20G`,
started 2026-11-28T22:38:15-05:00,
and exited 1 after 208.03 s with one failure.
No load average was recorded for that run.

```text
[error] [2026-11-29T03:39:17.076Z] [the connection to Pi] [a compaction under way is not silence, so the wait outlives the bound asked for and still takes the answer] [FAIL] (37.0s) AssertionError: expected 'silence' to equal 'answered'  @connection-to-pi.unit.test.ts:432 expect(answer.ending,).toBe('answered',); at fn (file://package/pi-shared/subagent-driver/src/connection-to-pi.unit.test.ts:432:32)
```

That test sends a prompt with `answerMilliseconds: COMPACTION_BOUND_MILLISECONDS`,
which is `300 ms`,
through a stand-in that reports a compaction before it answers.
The bound stops counting while Pi compacts,
which is what the test proves;
a compaction report that reaches the connection after the bound has expired is indistinguishable from silence,
and that is the ending the test got.

### What was measured either side of it

- The same file run alone three times,
in a scope capped the same way:
exit 0 each time,
including the failing test,
at load averages `16.94`,
`20.38` and `22.38`
(`package/pi-shared/subagent-driver/src/connection-to-pi.unit.test.ts`,
started 22:42:15,
22:42:35 and 22:42:58).
- Two other whole-suite runs of the same tree passed that test:
the baseline run of 2026-11-28T22:11:13-05:00 and the run of 22:26:42-05:00.
- A whole-suite run after it,
started 2026-11-28T22:43:36-05:00 at load average `23.80`,
exited 0 in 207.17 s with all 241 suite lines passing.

### What this does not prove

The record cannot say which side of the race lost:
whether the stand-in reported the compaction late,
whether the report reached the connection late,
or whether the read of it was descheduled.
No fix follows,
and the `300 ms` bound is unchanged.
Reading the suite as green therefore still depends on the host,
which is what this document says at its top.

### What lost the race, and the clock the four controls were given instead

Recorded 2026-11-29T21:04:08-05:00,
on branch `fix/pi-shared-subagent-driver-the-connections-compaction-control-no-longer-decides-its-ending-on-a-300-ms-race`,
whose fix is `250a9ba21d`.
This subsection answers the open question above and records what was changed;
it is unapproved and non-final,
and the owner declares completion.

#### The chain, and the timestamps taken inside it

The bound a wait is given starts when `send` is called,
before anything is written to Pi.
The report that stops it counting has to travel from there:
Pi's own read of the command,
its write of `compaction_start`,
and the connection's read of that record.
The record in section `The chain, and the timestamps taken inside it` could not say which of those spent the bound.

Two timestamps separate the legs of that chain,
and a probe took both 16 rounds at a time,
the count this file runs tests at once.
The stand-in took its own:
when it read the prompt,
and when the bytes of the report left its write callback,
which is the moment they reached the pipe,
through `stdout.write`'s completion callback in `src/stand-in-pi-compaction-plays-fixture.ts`.
The test's own `onEvent` listener took the other:
when the connection's read of the payload ran over that record.
Every round sent one `get_state` first,
under a bound the stand-in's start-up cannot spend,
because a stand-in that has not started spends the bound before any report exists,
which is a different failure and is measured on its own below.
The probe is `/home/user/temp/agent/pi-shared-subagent-driver-the-connections-compaction-control-no-longer-decides-its-ending-on-a-300-ms-race-scratch/keep/probe/rounds-of-the-compaction-control.ts`;
it is scratch,
deleted a day after its last change,
and what this record uses from it is stated here.
Every figure in section `The chain, and the timestamps taken inside it` is milliseconds after the bound started.

- `CPUQuota=400%`:
  16 of 16 rounds answered,
  command read 0 to 2,
  report read 0 to 3.
- `CPUQuota=50%`:
  16 of 16 answered,
  command read at most 1,
  report read at most 8.
- `CPUQuota=25%`:
  16 of 16 answered,
  command read 1 in the median and 200 at the most,
  report flushed 1 and 201,
  report read 93 in the median and 201 at the most.
- `CPUQuota=15%`:
  16 of 16 answered,
  command read 3 in the median and 97 at the most,
  report read 4 and 97.
- `CPUQuota=10%` and `CPUQuota=5%`:
  0 of 16 first commands answered inside 120 s,
  so the stand-in's start-up is what fails there and nothing about the bound is measured.

The leg that spends the time is Pi's own read of the command,
and the report's write and the connection's read of it are within a millisecond or two of it.
At the tightest cap that still lets a stand-in start,
the bound kept 99 ms of its 300,
which is one period of a throttled control group:
a report one period later ends the wait as silence.

#### The run shape that makes it common, and the bound ending before the report

This repository's rules name a planted delay as a run shape that makes a rare failure common,
and no host load was made.
The stand-in waited two seconds before reporting,
and ran the compaction after that report,
so the report was later than the bound with nothing about the host deciding anything:

- 16 of 16 rounds ended `silence` with `no answer in 300 ms`,
  which the wait builds as `no answer in ${String(answerMilliseconds,)} ms`
  (`src/wait-for-an-answer.ts`,
  `settleAtSilence`),
  the wait settling at 302 ms,
  while the stand-in read the command at 5 to 8 and flushed the report at 2020,
  which the connection read at 2020.
- The same 16 rounds with the delay set to zero answered 16 of 16,
  the report read at 23 in the median and 39 at the most.

With the delay in place the wait ended 1718 ms before the report it never saw was read,
which is the sentence in section `The run shape that makes it common, and the bound ending before the report` measured rather than inferred:
a report that reaches the connection after the bound has expired is indistinguishable from silence.

#### The other way this control lost, and the second reason it was fragile

`sendTo` gave a command with no bound of its own the deadline of `ANSWER_MILLISECONDS` but the silence of
`COMMAND_ANSWER_MILLISECONDS`,
which is the `30 s` the driver ships,
while its own comment says the bound is generous because the bound only matters when the connection failed.
On a capped processor the stand-in's start-up alone can spend 30 s.
At `CPUQuota=30%` that is what the failure was:
the test took 36.9 s and the warm `get_state` reported `no answer in 30000 ms`,
that same template with the shipped `30_000`,
while the four controls of this file all failed in the same run.
The recorded failure took 37.0 s,
which is that shape to within a tenth of a second,
and this round cannot say which of the two shapes the run of 2026-11-28 was,
because that run kept no timestamps either.
So `sendTo` now asks `ANSWER_MILLISECONDS` of silence as well,
which is the bound its own comment already claimed,
and the four controls ask the clock below.

#### The connection does not have this race

Nothing in `src/connection-to-pi.ts` or `src/wait-for-an-answer.ts` decides its ending on how fast the host runs
beyond the bound it was asked for:
a wait stops counting silence when Pi reports a compaction,
and reads Pi's compaction again whenever a bound comes due,
so a report read late pauses the bound just as one read early does.
A real run asks for `COMMAND_ANSWER_MILLISECONDS`,
which is `30_000 ms` in `src/driver-constants.ts`,
and the worst report this round measured at the tightest cap a stand-in starts under was 201 ms,
which is 149 times inside that bound.
The shipped bound is therefore unchanged,
and nothing here says a real Pi's compaction report can lose its bound.

#### The clock the controls now count on

`StartWaitingRequest`,
`ConnectionRequest` and `PiRecordsRequest` take an optional `now`.
Absent,
it is `machineClock` in `src/the-clock-a-connection-reads.ts`,
which reads `Date.now()` on every call,
so a shipped caller keeps the machine's clock and the test that replaces `Date.now` in
`src/wait-for-an-answer.unit.test.ts` still owns the time a wait reads.
The clock moves nothing by itself:
it stamps the silence served,
the moment a compaction's start is reported,
and the deadline a wait may not pass.

Each of the four controls in `src/connection-to-pi.unit.test.ts` hands in a clock it moves itself,
waits until the connection has read the record that moves the bound,
and only then spends that bound in the clock,
so the ending no longer depends on how fast the host carries the report:

- `a compaction under way is not silence` advances a compaction's worth of clock once the report has been read,
  then lets the machine's own clock pass the bound,
  so a wait that counted that time as silence ends on its bound.
- `a compaction that never ends` advances the deadline while the compaction is under way.
- `a compaction Pi reports twice` waits for both reports before advancing,
  so a wait that armed a fresh bound on the second one is caught.
- `a failed compaction` advances a compaction's worth once the connection has read the failure,
  because the silence the bound ends is counted from the compaction's end.

The way not taken:
the stand-in could have reported its compaction before the test asked for the bound,
which needs no change to shipped code,
but the report then arrives by construction and the control stops proving that a report read while the wait runs
moves the bound it is counting.
Two tests already cover that seam from below,
`src/wait-for-an-answer.unit.test.ts` by calling `pauseSilence` itself,
and this file's `a compaction Pi reports twice` by sending its second report into a wait that is already armed.
The cost of the way taken is a field on three shipped types that only a test passes.

Removal check,
run 2026-11-29T20:52:33-05:00,
20:54:27-05:00 and 20:55:24-05:00 with the file alone at `CPUQuota=300%`:
the guard lives in two places,
`silence` answering none for a compaction and `arm` arming the deadline while one runs,
and the first two runs in section `The clock the controls now count on` took one out each and left this control green,
so the third took both out.
It then fails with `expected 'silence' to equal 'answered'` in 6.1 s,
which is the assertion the recorded failure made,
and `a compaction Pi reports twice` fails with the same text.
The guards were put back and both pass again.
Not claimed:
that this control says which of the two places does the work,
only that the pair stops the bound counting.

#### The arms, as counts

Every run is the one file,
`package/pi-shared/subagent-driver/src/connection-to-pi.unit.test.ts`,
in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=20G`,
`TasksMax=3072` and `IOWeight=1`,
and every count is of the four compaction controls of that file,
not of one of them.
Three rounds per arm,
interleaved,
a round being one run of the file:

- Before the fix at `CPUQuota=30%`,
  this control failed 3 of 3 rounds,
  the other three failed 3 of 3,
  and the file scored 7 in the first round,
  7 in the second and 6 in the third,
  out of the 17 `[PASS]` lines a whole file gives.
- Before the fix at `CPUQuota=300%`,
  all four passed 3 of 3,
  and the file scored 15 in the first round,
  17 in the second and 17 in the third.
- After the fix at `CPUQuota=30%`,
  all four passed 3 of 3,
  and the file scored 14 in the first round,
  17 in the second and 17 in the third.
- After the fix at `CPUQuota=300%`,
  all four passed 3 of 3,
  and the file scored 17 in all three rounds.

The one run after the fix at 30% lost three other tests:
`a Pi that ignores SIGTERM is ended with SIGKILL`,
`a standard error copy that cannot finish is reported, and ending the run still returns`,
and `a tool still holding the output open does not keep the driver waiting`,
each of them a stage bound of `1_500 ms` or `5_000 ms` in the file,
and none of them this control.

#### What this subsection does not prove

- It does not show the connection itself failing on a real Pi.
  No real Pi was run with a compaction,
  so what a real report costs is the `30_000 ms` bound above,
  compared against a stand-in.
- It does not say which shape the suite run of 2026-11-28 was.
  Both shapes fail this control the same way,
  and the start-up of a stand-in has no timestamps in that run to say which it was.
- It does not claim the harness's own starved shapes are gone:
  at `CPUQuota=30%` the file still loses tests to its stage bounds,
  and `sops --encrypt` still meets the fixture deadline at a high load,
  which section `What this subsection does not prove` on the fixture deadline at a small cap measures and sizes.

## A killed child a suite found still there, 2026-11-29

The control this section is about is
`names a real child a shell started the way the process tool starts one, through the run own process tree`
in `package/pi-shared/subagent-driver/src/work-the-run-left-running.unit.test.ts`,
and the failure is issue 6319:
one run of the whole package suite at `4811e9edf6`,
whose own commit time is 2026-11-19T15:44:42-05:00,
ended that control after 41.6 s with `<pid> is still there after the test ended it`,
and the same file passed alone straight afterwards.
This section says what the look reads,
what was measured about who ends the child and when,
what the test's ending did with the name it had taken,
the cause of the message,
and the fix.
It is unapproved and non-final:
the owner declares completion.

### What the look reads, from the kernel's own source

The look is `cgroupShownByMachine`,
which is `cgroupOf` from the package entry,
reading `<processFolder>/<pid>/cgroup` (`package/pi-shared/subagent-driver/src/work-the-run-left-running.ts:174-203`)
and answering empty text for `ENOENT`,
`ESRCH`,
`EACCES` and `EPERM` only
(`PROCESS_ENDED_CODES`,
`package/pi-shared/subagent-driver/src/process-ended-codes.ts`).
So it answers empty text exactly when the number names nothing this account can read a control group of,
and that is not the same as "the process ended":

- A process that was killed and not yet reaped is `EXIT_ZOMBIE`
  (`kernel/exit.c:754`,
  read at `fe6ff8d5d675c01793b9f051d16055dd4aa75244` of `torvalds/linux`),
  it keeps its entry in the process folder,
  and its control group record keeps answering:
  `kernel/cgroup/cgroup.c:6796-6804` writes of the default hierarchy that a zombie cannot be migrated,
  but its `/proc/PID/cgroup` "keeps reporting the cgroup it belonged to before exiting".
  The entry goes when `release_task` runs
  (`kernel/exit.c:243`),
  which is the reaping,
  not the ending.
- When a parent exits,
  its children go to another thread of its own group,
  else to "the first ancestor process which prctl'd itself as a child_subreaper for its children (like a service manager)",
  else to PID 1 of the pid namespace
  (`kernel/exit.c:636-641`).
  This machine's user manager is that subreaper,
  so a killed grandchild whose shell died first waits for the manager.
- The manager peeks at a dead child without reaping it,
  and then reaps it
  (`src/core/manager.c:3192-3194` and `:3248`,
  read at `a28ccc33c51c9e2bc1d76eb4cf3053aeb0864252` of `systemd/systemd`),
  one child per activation of its own `SIGCHLD` source,
  which it turns off when the peek finds nothing left (`src/core/manager.c:3256-3262`).

So the three states answer three ways:

- a killed child its parent has not reaped:
  a control group is answered,
  and the look says it is there;
- a killed child the manager holds:
  a control group is answered,
  until the manager's next activation;
- a reaped child:
  nothing is answered,
  and only then does the look say it is gone.

A wait built out of that look is therefore a wait on whoever reaps the process,
and the test does not own that:
the shell that started the child owns it while the shell lives,
and the user manager owns it afterwards.

### What was measured: who ends the child, and when

The probe started the fixture's own tree,
a login shell started the way the process tool starts one (`sh -lc 'sleep 60; :'`,
detached,
a process group of its own,
running a real `sleep 60` as its child,
read the child's `stat` and `cgroup` from `/proc` about four times a millisecond,
and killed the process group the shell leads (`kill(-shellPid, SIGKILL)`):

- 6 rounds in a scope capped at `CPUQuota=100%`,
  one child each:
  the child was `R` or `D` at the first look and `Z` at the next,
  and its entry left the folder 0,
  1,
  1,
  2,
  4 and 27 ms after the signal.
  In 4 of the 6 rounds the child was seen as a zombie whose parent was `2588`,
  which is `/usr/lib/systemd/systemd --user`,
  and in 2 it was reaped while it was still its shell's child.
  A second run of the same probe,
  at a load average of 22 to 27,
  measured 1,
  2,
  6,
  23,
  40 and 156 ms,
  so the window is that host's to set,
  not a constant of the code.
- 32 children at `CPUQuota=25%`,
  four rounds of 8,
  the shape the package's own `describe` runs its children in:
  16 were gone within 1 ms of the signal,
  26 within 50 ms,
  and the slowest within 80 ms;
  the parents the zombies were seen under were the shells themselves and `2588`;
  the states seen were `R`,
  `Z` and `D`.

So on this host the window in which the look reads a killed child as still there is tens to hundreds of milliseconds,
and the last process to hold that entry is the user manager.
A 20 s bound of looks is not what that window needs;
what the failure needed was something else,
and it was measured next.

### What was measured: the ending waited on a name, and the name had gone

The ending the test shipped,
and ships until this section's fix,
made two decisions from that look,
in `startAShellWhoseChildWorks` in `package/pi-shared/subagent-driver/src/work-the-run-left-running.unit.test.ts`,
which is quoted here as that file has it:

```ts
    if ((await cgroupShownByMachine({ pid: childPid, },)) !== '') {
      process.kill(-shellPid, 'SIGKILL',);
    }
    await waitUntilGone({ pid: childPid, },);
    await waitUntilGone({ pid: shellPid, },);
```

The first decision is the group kill,
and it is taken on the control group of the name the fixture took,
not of the tree it started.
When that name has gone by then,
no signal is sent at all,
and the shell the fixture started is never ended,
so the second wait is on a `sleep 60` that still runs.
The test calls that ending twice,
its own and the disposer's,
so such a run spends two bounds and reports the same message twice,
which is the suppressed error the issue quotes.

The name is not stable.
A login shell on this machine forks 5 or 6 children while it starts,
one run of a probe that listed every child of the shell at `CPUQuota=100%` read six,
of which four ran `sh` and one `tty`,
all of them within the first 68 ms,
and the work is the last of them.
At `CPUQuota=25%` with 8 shells in flight the ending took the first child listed in 3 of 3 rounds,
and that child was an `sh`;
at `CPUQuota=100%` alone it took a child that was not the work in 1 of 12 rounds.
The fixture now waits for the child that runs the work program
(commit `8564430d40`),
which takes that first route away,
but not the second:
a profile script that runs `sleep` is named the same way,
and a name that has gone still leaves the group unsignalled.

The probe is kept in this round's `keep/` folder,
named for the arm it compares,
and it ran both endings in every round of one capped scope,
with the same plant for both:
`.profile` in a planted `HOME` runs `timeout 0.9 sleep 5`,
so the login shell's child lasts longer than one poll of the fixture's look,
and the probe waits 1,200 ms between taking its name and ending the tree,
which is the test body's own gap widened enough to reach on purpose.
The plant stands in for a host on which that child lasts that long;
it is not a host measured here.

- The shipped ending:
  3 of 3 rounds failed,
  at 41,313 ms,
  41,331 ms and 41,353 ms,
  each with `<pid> is still there after the test ended it` twice,
  and the number both messages named was the shell's,
  not the child's;
  the ending's own record of the round reads "the ending looked at the name it took:
  no control group" and
  "after both waits the shell was still there".
- The ending this section ships:
  0 of 3 rounds failed,
  at 2,162 ms,
  2,170 ms and 2,530 ms.

41.3 s against the issue's 41.6 s is the same shape:
two bounds of 20 s of looks,
plus the fixture's own work.

Every command ran in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax` and `IOWeight=1`;
the rounds were interleaved inside one scope,
one ending after the other in each round,
so both met the same host.
Three rounds each is what a failure this common needs:
the shipped ending failed in every round,
and no round of the other ending came near its one bound.

### What was seen once more, at the cap: a login shell that reached no child

One of four rounds of this file alone at `CPUQuota=20%`,
started 2026-11-30T01:02:35-05:00 at load average 123.47,
failed the same control after 25.2 s,
before the ending this section describes had run at all:

```text
[FAIL] (25.2s) Error: 1929595 started no child running sleep  @work-the-run-left-running.unit.test.ts:770
```

The fixture waits for the child that runs the work program,
and that wait spent its bound without any child of the shell running `sleep`.
The other three rounds of the same arm passed,
and so did the four rounds before the change.

Three readings are possible and this record cannot tell them apart:

- the shell was given no processor for the whole bound:
  the login shell is a child of a scope at 20 percent of one processor while
  the other eight tests of its `describe` run beside it;
- the shell had gone,
  which a read of its children file answers exactly as a shell with no children does;
- a profile script was still running a child at the moment the bound was spent.

What was measured is what that wait costs when the host is merely slow:
8 login shells in flight in one scope at `CPUQuota=20%`,
with the host at load average 33 to 35,
reached their work in 166 to 357 ms over three rounds,
24 shells in all,
and none failed to reach it.
So a shell that reaches no child within 20 s is an outlier of the same wait,
not its ordinary cost.
No journal entry of the user manager covers that minute.

The wait now:

- ends when the shell reaches the work,
  which is what it waits for,
  with `SHELL_START_WAIT_MILLISECONDS` (60,000 ms) as a backstop
  three times the slowest shell measured in section `What was seen once more, at the cap: a login shell that reached no child` and three times what the wait used to allow;
- says what the kernel showed when the backstop is spent:
  the shell's own state letter,
  and the numbers the last look found it listing;
- fails at once,
  saying so,
  when the shell's own entry has gone,
  instead of spending the backstop on a shell that can never run the work.

That is a diagnosis in the code,
not a cure for whatever starved that shell:
a run of this file that fails that way now carries what is needed to say which of the three readings it was.
The next failure of it decides whether this wait needs a retry of the whole start,
which costs a second shell and can hide a fixture
that fails on its own,
or nothing more.

### The cause, and what is still a guess

Measured:
the ending signalled the tree only when the name it had taken still answered a control group,
and a name that has gone sends no signal at all,
so the shell keeps running and the bound of looks is spent on a process that was never ended.
Measured too:
the look answers for a killed child until someone reaps it,
which is not the test's to time,
so a wait built out of those looks is a wait on a third party.

A guess:
which of the two the run of 2026-11-19 met.
That run kept neither the number's identity nor a log line of the ending,
so this section cannot say whether its name had gone or its child was waiting to be reaped.
What it can say is that the file at `4811e9edf6` took the first child the login shell listed
(there was no program check then;
`waitForAChildOf` at that commit,
lines 652 to 687),
that such a child is usually gone within a few hundred milliseconds,
and that this shape reproduces the message and its duration exactly.

Against the other candidate:
a killed child on this host was reaped within 164 ms in every round measured,
so a reaping slower than 20 s was not measured here and is not what this section claims.
It is not excluded either:
the manager reaps one child per activation of its own `SIGCHLD` source,
and a manager that is not scheduled is a manager that does not reap.

### The fix

The ending now ends the tree and waits for the tree's own end.
In `startAShellWhoseChildWorks`:

- the child is ended by the number the kernel gave it,
  when its record still answers;
- the wait is the shell's own exit event,
  which the kernel delivers only after that shell has reaped the child it was waiting for,
  and never a count of looks at the process folder;
- a shell that outlives its one bound is ended through the group it leads before the failure is thrown,
  so a failed round still leaves nothing of the test running;
- the bound is only a backstop that turns a shell that never ends into a failed test rather than a held suite,
  and its message names the shell;
- the disposer's second call finds both numbers gone and sends nothing.

The test then asserts the child's control group record is empty,
as before,
and the shell's too,
which both hold once the shell has ended.

The removal check is that probe,
which holds both endings and switches between them by name:
the same scope and the same 3 rounds failed 3 of 3 at 41.3 s for the shipped ending,
and ended 0 of 3,
at 2.2 to 2.5 s,
for this one.
The file itself,
at `CPUQuota=20%`,
does not fail this way any more,
because the fixture's own naming took the first route away on 2026-11-26:
2 rounds of it with the shipped ending put back as a copy passed,
in 236.29 s and 131.66 s,
and 4 rounds of the file as it stood before this fix passed too,
at 220.07 s,
118.08 s,
196.23 s and 216.97 s.
One of those four rounds failed the same control for its wait for the work,
which the next part of this section is about.

The whole package suite,
`mise run //package/pi-shared/subagent-driver:test:unit`,
at `CPUQuota=400%`,
`MemoryMax=12G`,
`TasksMax=3072` and `IOWeight=1`,
was run before the change and after each of the round's two merges of `origin/main`,
started 2026-11-29T19:24:30-05:00,
2026-11-29T20:52:39-05:00 and 2026-11-29T21:08:50-05:00,
in 172.28 s,
179.56 s and 205.78 s,
and every one of them saw 241 `[PASS]` lines and no `[FAIL]` line.
The file itself at `CPUQuota=20%` then passed 3 rounds in a row,
in 203.39 s,
151.41 s and 127.08 s.

Not claimed:
that a longer wait would have been better;
that no host reaps more slowly than the bound;
and that this was the only way issue 6319's run could have failed.
What is claimed is that the ending no longer decides anything on a name that may have gone,
and no longer times a third party's reaping.

### Whether issue 6651 shares this cause

It does not.
Issue 6651's driver ends Pi with `shutDown`
(`package/pi-shared/subagent-driver/src/connection-to-pi.ts:306-320` and `:396-415`),
which waits on `closed.promise`,
resolved by `markExited` when Pi's `exit` or `close` arrives from the kernel (`:196-208`,
`:440-460`).
That is a wait on Pi's own end,
not on a number leaving the process folder,
there is no third party that reaps Pi,
and no name can have gone.
What the two share is only the general fact that a killed process takes as long as its own teardown takes:
6651 met 5,000 ms of teardown on a host whose memory was gone (`MemAvailable` 0 kB),
which is a bound on the kernel's own work.
This section changes nothing of 6651's subject.

## The wait for the work a run left behind, decided on a control group, 2026-11-30

Recorded 2026-11-30T10:04:27-05:00,
the commit time of `7e08bb5d62`,
which is the change this section is about.
It is unapproved and non-final:
the owner declares completion.

`startAProcessThatLeavesTheRun` in `package/pi-shared/subagent-driver/src/work-the-run-left-running.unit.test.ts` starts the shape an agent leaves behind with a background job:
a `sleep` a shell of the test's puts in the background and then leaves,
so whatever took that shell's place is the work's parent and no chain of parents reaches the test.
The helper returns a `stop()` that ends that work,
and its `await using` calls the same function at the end of the test.
This section says what that wait read,
what it reads now,
the controls that show the difference between them,
and what was not measured.

### What the wait read, and the message it gave

Quoted from that file as it stood at `main` when this round started:

```ts
// package/pi-shared/subagent-driver/src/work-the-run-left-running.unit.test.ts:542-544
    if ((await cgroupShownByMachine({ pid, },)) !== '') {
      process.kill(pid, 'SIGKILL',);
    }
```

```ts
// the same file, line 555
        throw new Error(`${String(pid,)} is still there after the test ended it`,);
```

Between those two statements the wait looked at the same control group record,
`/proc/<pid>/cgroup` through `cgroupShownByMachine`,
every `LOOK_MILLISECONDS` until the record read empty or `HANDOVER_WAIT_MILLISECONDS` was spent.
So both the decision and the message were about the number in the process folder and never about the process:

- a record that still answers says the kernel holds a task for the number,
  which stays true after the process ended and until whoever holds it reaps it;
- a record that answers nothing says the number was reaped,
  not that the process ended;
- the message named the number and said it "is still there after the test ended it",
  which reads as a process that did not die.

The wait was therefore a wait on the user manager's reaping,
and the work is not the test's child,
so the test had no event of its own to wait for either.

### What the wait reads now

`stop()` still sends the one signal it sent before,
and the wait is now one named function,
`waitForTheProcessToEnd`,
which `stop()` calls and a control drives directly.
The guard the signal keeps,
a control group record that answers,
is the same one:
it decides whether that number may be signalled at all,
which is a different question from whether the process ended.
It reads the state letter after the program's name in `/proc/<pid>/stat`,
through `statShownByMachine`,
which the file already had for its wait for a login shell's child:

- `Z` is a process that ended and whose entry the folder keeps until it is reaped;
- `X` is a process the kernel reports dead;
- an entry the folder no longer holds,
  `ENOENT` or `ESRCH`,
  is a process that ended too.

The message for each case:

- a state letter of `Z` or `X`,
  or an entry that has gone:
  no message,
  because the work ended;
- the bound spent with any other letter:
  `<pid> had not ended when the 20000 ms this test gives a process it ended was spent: its state read R, and only Z or X are a process that ended`,
  where the letter is whatever the last look read,
  such as `R`,
  `S` or `D`.

A reader can tell the two failures apart from that text:
a letter that is neither `Z` nor `X` is a process that had not ended,
and the wait never reports one that ended and waits to be reaped,
because that case is the `Z` the same read sees.

Nothing else of the fixture moved:
the shell still puts the work in the background and leaves,
the helper still reports the work's number and the folder the kernel says it works in,
the `stop()` an `await using` calls is the same function,
and every test that uses the helper keeps its name.

### The bound, and the reason it keeps its figure

`HANDOVER_WAIT_MILLISECONDS` stays at 20,000 ms,
and the reason recorded beside it stays the one the file already gave:
it is not the subject of any test,
it is what turns work that never ends into a failed test rather than a held suite.

No measurement changed the figure,
and none was needed to:
the wait no longer depends on a third party's reaping,
which is what the former bound had to cover.
The measurement in this record,
6 rounds at `CPUQuota=100%` in which a killed child was `Z` at the look after its signal and its entry left the folder 0 to 27 ms later ("What was measured:
who ends the child,
and when"),
is what says the state letter is there at the next look rather than at the bound.

The controls pass a shorter bound,
`CONTROL_WAIT_MILLISECONDS` of 250 ms,
because a control writes the records itself and a state that never changes would otherwise hold the suite for the helper's own bound.
A control's message therefore names 250 ms where the helper's would name 20,000 ms,
which is the figure the wait was given,
not a second limit of the suite.

### Whether the two waits can be one function

They can be joined,
and this record did not join them:

- `endWithinTheHandoverWait` waits on an event the kernel delivers for a child of the test's,
  a promise of the process's own exit,
  and races it against a timer;
- `waitForTheProcessToEnd` waits on a record it reads,
  and has to make its own looks,
  because the work is nobody's child here and no event will come.

One function would take both as evidence of the same ending,
so the polling wait would have to hand the event wait a promise that settles only when the record says the process ended.
That costs two things:

- the event arm would carry a look at a process folder in the path it is documented never to take,
  which is the property that fixed issue 6319;
- a race the bound wins would leave the polling loop's pending pause running after the failure,
  which is a timer the file does not keep today.

The two waits share `HANDOVER_WAIT_MILLISECONDS` and the sentence about what a bound is for,
and each one's comment names the other's subject,
so a reader meets both.
What they do not share is one body.

### The controls, red and then green

The controls stand in for the process folder through the package's own seam,
`READS_OF_A_PROCESS_FOLDER` from `src/reads-of-a-process-folder.ts`,
so a case says what a record answers and no real process has to end between two of the wait's looks.

Three of them drive `waitForTheProcessToEnd`:

- a number whose control group record answers nothing while its own state reads `R`,
  which the control-group evidence calls ended and the state evidence calls still running;
- a number whose state reads `Z` while its control group record still answers,
  which the state the suite met calls ended and the control-group evidence calls still there;
- a number whose entry the folder no longer holds,
  `ENOENT` and `ESRCH` each,
  which both call ended.

The fourth is not a stand-in:
the file's own case `never names a real process the run left behind that has left its own process tree, though it works in the run folder` starts the real detached `sleep` through this helper,
calls its `stop()`,
and asserts the number's record is empty afterwards.
That case passed under both evidences,
which is the honest result:
a real process's control group record stops answering within tens to hundreds of milliseconds of the signal,
so the case never reaches the bound either way.

Red,
against the control-group evidence,
the wait as commit `95195a664c` had it:

```text
[error] [2026-11-30T14:10:06.519Z] [waitForTheProcessToEnd] [keeps waiting while the state says the process runs, though the folder answers no control group, and names the state it read when the bound is spent] [FAIL] (9.5ms) AssertionError: expected undefined to be an instance of Error  @work-the-run-left-running.unit.test.ts:1647 expect(thrown,).toBeInstanceOf(Error,); at fn (file://package/pi-shared/subagent-driver/src/work-the-run-left-running.unit.test.ts:1647:29) at process.processTicksAndRejections (node:internal/process/task_queues:104:5)
[error] [2026-11-30T14:10:06.520Z] [waitForTheProcessToEnd] [reads a state of Z as a process that ended, though its control group record still answers] [FAIL] (266ms) Error: 486667 is still there after the test ended it  @work-the-run-left-running.unit.test.ts:549 throw new Error(`${String(pid,)} is still there after the test ended it`,); at waitForTheProcessToEnd (file://package/pi-shared/subagent-driver/src/work-the-run-left-running.unit.test.ts:549:13) at runNextTicks (node:internal/process/task_queues:65:5) at process.processTimers (node:internal/timers:615:9) at async fn (file://package/pi-shared/subagent-driver/src/work-the-run-left-running.unit.test.ts:1656:13)
[info] [2026-11-30T14:10:06.520Z] [waitForTheProcessToEnd] [PASS] reads a folder that no longer holds the entry as a process that ended, whether the kernel answers ENOENT or ESRCH
[error] [2026-11-30T14:10:06.520Z] [waitForTheProcessToEnd] [FAIL] (301ms) AggregateError: 2 children failed in suite "waitForTheProcessToEnd"
```

The file's whole run of that arm ended `Finished in 64.96s` with `Error: test files failed: .../work-the-run-left-running.unit.test.ts`.

Green,
against the state evidence,
two runs of the same file after the change:

```text
[info] [2026-11-30T15:17:23.110Z] [waitForTheProcessToEnd] [PASS] keeps waiting while the state says the process runs, though the folder answers no control group, and names the state it read when the bound is spent, reads a state of Z as a process that ended, though its control group record still answers, reads a folder that no longer holds the entry as a process that ended, whether the kernel answers ENOENT or ESRCH (348ms)
Finished in 144.20s
```

```text
[info] [2026-11-30T15:20:52.809Z] [waitForTheProcessToEnd] [PASS] keeps waiting while the state says the process runs, though the folder answers no control group, and names the state it read when the bound is spent, reads a state of Z as a process that ended, though its control group record still answers, reads a folder that no longer holds the entry as a process that ended, whether the kernel answers ENOENT or ESRCH (321ms)
Finished in 198.63s
```

Every other suite of the file passed in both green runs,
the real `sleep`'s case included,
and each of those seven suites' rollup line named exactly the children the red arm's line for it named.
`waitForTheProcessToEnd` is the only suite whose result changed,
from two failed children to none.

### What was not verified

- That the old wait fails on a real host,
  rather than in a control.
  It was not made to fail here:
  a real process's control group record stops answering quickly,
  and the reaping that the failure needs is the user manager's to time.
  The control is a stand-in for that state,
  and no claim about a real host rests on it alone.
- That the message changes what any test does.
  No test asserts the message a real run prints;
  the message is for the person reading a failed suite,
  and the case that reads it checks its own stood-in state.
- Whether the two waits should be one function.
  This record gives the cost of joining them and the reason this round did not;
  the owner decides.
- That the package's whole suite passes.
  Only this file ran,
  twice,
  at `CPUQuota=200%` and `MemoryMax=8G`;
  the whole suite is the owner's to run against a merged `main`,
  where this file is one of 82.
- That the package's `lint:oxlint` is clean.
  That task is red on `main` for findings in other files (issue 6726),
  and its log names five findings in this round's file:
  one warning and four errors at constructs this round did not write,
  which are the unfinished `.catch` in `waitForAChildRunning`,
  its `let lastFound`,
  the bare `catch` in `startAShellWhoseChildWorks`,
  and `statShownByMachine`'s return type.
  A copy of the file at `main`,
  linted alone through the repository's own oxlint wrapper,
  shows one warning and four errors at those same constructs.
  The round's own first draft showed two more,
  on the returned state letter and on one line's indent,
  and both were mended.
  One run of the task after the change crashed inside its own output augmentation,
  so this rests on a second run that finished.

## A wall clock that reaches its own run's line, seen on 2026-11-16 and mended on 2026-12-17

Unapproved and non-final:
a Pi run of 2026-11-29 measured this case and changed two of the file's controls;
a Pi run of 2026-12-17 replaced the sizing run with one helper that gives a run whose clock ended before its feed line
a longer clock.
The owner declares completion.

What holds after 2026-12-17:
the case and its two neighbours in `package/pi-shared/subagent-driver/src/drive-pi-subagent.unit.test.ts`
call `runUntilItsFeedShowsItsLineBeforeItsClockEnds` (line 1179),
which gives the run `FIRST_WALL_CLOCK_SECONDS` (2 s),
then `LONGER_WALL_CLOCK_TIMES` (4 times) longer after a clock ended the run before its feed showed the line,
up to `WALL_CLOCK_TRIES` (3) clocks (2 s,
8 s,
32 s).
`wallClockMillisecondsToReach` and `WALL_CLOCK_ROOM_SHARE` are gone.
The sections below keep the 2026-11-29 measurement and say what replaced it where a fact no longer holds.

### What the case is, and how it is known to be the one

The case this record is about,
`ends a run at its wall clock while the build it left still runs, and says on the feed what it waited for`,
is the only case of that file whose name carries "the build it left still runs",
which `grep --count "the build it left still runs" src/drive-pi-subagent.unit.test.ts` answers with 1.
Line 1217 of the file at `ab4834e815`,
which issue 6416 quotes as the case's line,
is that case's own `name:` line.

Its subject has not moved since.
What sizes its clock has.
At `ab4834e815` the case gave the run a fixed `WORK_OUTLASTED_WALL_SECONDS = 8`,
and `08b619ac3a` of 2026-11-26 replaced that with a moment measured from another run.
That commit is no ancestor of `ab4834e815`,
which `git merge-base --is-ancestor 08b619ac3a ab4834e815` answers by failing.
So the run the issue reports met the fixed number,
and every run of the suite since 2026-11-26 met the measured one until 2026-12-17.
Both shapes are one thing:
a clock that has to outlast a wait this host gives.
Since 2026-12-17 the run judges what its own feed shows:
a clock too short for the line is replaced by a longer one instead of sizing the clock from another run.

### The waits the case makes

Each of these is named with the bound that ends it,
as one bounded run's feed carried them.

1. The driver's own start,
   before it starts Pi:
   the store read,
   the masking armed,
   Pi spawned.
   The run's whole clock is its only bound.
2. Pi's start to its `state` answer,
   and from there to `commands`:
   `START_UP_ANSWER_MILLISECONDS`,
   120,000 ms,
   cut to what the clock has left.
3. `commands` to Pi taking the prompt:
   the same start-up bound for the answer,
   and `COMMAND_ANSWER_MILLISECONDS` for a command after it,
   30,000 ms.
4. The turn to its settle:
   the clock,
   and the turn cap of three.
5. The settle to the feed's `waiting` line:
   up to `POLL_MILLISECONDS` before the driver asks what the run left running,
   300 ms,
   and then that read of the process table.
6. The `waiting` line to the end:
   the run's own wall clock,
   with the work set to live twice the clock so nothing else can end it.
7. After the end,
   Pi stopped,
   its statistics asked,
   and the summary written:
   `TEST_TEARDOWN_ALLOWANCE_SECONDS`,
   120 s over the clock,
   for the test's outer bound.

The clock has to outlast moments 1 to 5.
The helper first gives it 2 s.
When that clock ends the run before the line,
the run says nothing about the state the case is about,
so the helper runs again with a clock 4 times longer,
and the work of each attempt lives 2 times that attempt's clock
(`WORK_OUTLASTS_THE_CLOCK_TIMES`).
The repetition ends after 3 clocks only for a driver that never shows the line,
and its failure names the line,
the clocks tried and what each feed held.

### What was measured

Every round ran in its own `systemd-run --user --scope --slice=agent-work.slice`,
with `CPUQuota`,
`MemoryMax`,
`TasksMax`,
and `IOWeight=1`.
A quota is a limit and never load,
and nothing synthetic ran.
The machine was read as found,
at load averages from 18 to 190 on 32 processors,
with sixty to eighty Pi runs of other sessions in the process list throughout.
The rounds are kept in the round's `keep/` folder until it expires,
and what this record uses from them is stated here.

In the 2026-11-29 round a round is one sizing run and the runs the control bounds from that one draw.
What a round is read for is a share:
how long the bounded run took to reach its line,
divided by how long the sizing run took to reach its.
The case's assertion passes exactly when that share is smaller than the clock's room plus one.

- With the case as it shipped,
  52 rounds at caps from 10 percent to the package's ordinary 1000 percent,
  and 12 of them at the ordinary cap with the idle window and the room the file gave:
  the share ran from 0.31 to 1.47,
  and one round lost.
  The loss was a bounded run at `CPUQuota=1000%` started 2026-11-30T00:26:18Z:
  the sizing run reached its wait at 1296 ms,
  the clock was 1944 ms,
  and the bounded run's feed carried `state` and `commands` at 1953 ms,
  and then only `exit`,
  at 6407 ms.
  Another bounded run,
  started 2026-11-30T00:36:20Z:
  the sizing run drew 1022 ms for it,
  and the clock it was given was 1533 ms.
  Its `state` came at 1403 ms,
  its prompt went at 1404 ms,
  its settle at 1408 ms,
  and its next look was after the clock.
  No `waiting` line was written,
  and the case failed with `expected 'undefined' to contain 'native-build'`.
- With the bounded run waiting out the idle window the sizing run waits out,
  12 rounds at `CPUQuota=1000%`:
  the share ran from 0.85 to 1.56,
  and none lost.
  One of them would have lost at the room of half again:
  its sizing run drew 1036 ms,
  and its own line came at 1619 ms.
- The share is a property of two draws and not of the cap.
  At `CPUQuota=25%` three rounds and at `CPUQuota=10%` two rounds,
  the share was 0.85,
  1.4,
  1.13,
  and 1.2.
  A smaller cap stretches both draws,
  so it does not make this failure common,
  and it was measured at the ordinary cap while other sessions ran.
  At `CPUQuota=15%` the whole file lost eight cases inside their own outer deadlines,
  this one among them with `expected 'driver-failed' to equal 'wall-clock'`,
  which is the absent `summary.json` this record already carries under "Limits of this record",
  never this case's subject.
- The whole file was run fourteen times at `CPUQuota=1000%`,
  seven with the file as `main` has it and seven with this branch's,
  and this case passed every one of them.
  A file run at a cap in this round was never the instrument that lost it.
  The same family was seen in three neighbours of it,
  on rounds at load averages above 100:
  `a Pi whose compaction outlives the run ends at the wall clock, and the summary and the message name the compaction`
  lost twice.
  Both of those were on `expected false to equal true` at that case's `compaction_start` assertion,
  which is a sized clock ending a run before the state it is about.
  `leaves the statistics empty when Pi answers with neither data nor an error` lost once,
  together with `reads the state, the commands and the statistics Pi starts with`,
  each on `expected 'no answer in 5000 ms'`.
  `a run Pi is at work on outlasts the retries the run has spent` lost once on `expected 1 to equal +0`.
  None of those is this case's subject,
  and this round changes only the clock of the compaction control.

### The mechanism

The driver checks its limits on every look,
and it writes the `waiting` line later in the same look,
inside `askAboutItsWork`,
which `watch-pi-run.ts` reaches after the check.
These are three of its lines,
with the bodies left out:

```text
await wait(POLL_MILLISECONDS,);
const progress = await progressAgainstLimits({ watch, wallDeadline: watch.deadline, },);
if (progress !== 'still-running') { … return progress; }
…
const asked = await askAboutItsWorkOrReportAFailure({ watch, waited, },);
```

A run whose settle lands within one look of the clock ends `wall-clock` at the limit check,
and it never reaches the line,
so the case's first assertion then reads `undefined`.
This is a clock that was too short for the draw the bounded run got,
never a driver that kept nothing:
the same binary wrote the `waiting` line and the note in 51 of those 52 rounds.
Since 2026-12-17 that lost run is not a failure:
the helper reads the feed for the line,
gives a longer clock when the clock ended the run before it came,
and fails only after its last clock,
with that feed printed whole.

### What changed on 2026-11-29

- `WALL_CLOCK_ROOM_SHARE` was 3 until 2026-12-17 (removed with the sizing run).
  A clock was therefore four times the moment it was sized from,
  where it was 0.5,
  so a clock covered a share up to 1.5.
  The shares measured here reached 1.56,
  and one draw lost.
  Both controls that sized a clock from a moment used it,
  because one draw cost each of them the state it is about.
- The run of this case waits out `idleSeconds: 0`,
  the window the run that sized its clock waits out,
  so the two moments are one moment and this run carries no wait the other did not.
  The file's 0.2 s window is not the driver's own default,
  which is `0`,
  and `README.md` says of it "It is optional and defaults to `0`".
- A clock that ended the run before its `waiting` line failed with the clock,
  the moment that sized it,
  the room it left,
  and the feed's whole record.
  From 2026-12-17 that failure is replaced by the retry,
  and after the last clock the failure names the line,
  the clocks tried and what each feed held.

The way not taken is to keep the room at half again and to size the clock from the slower of two sizing runs.
It costs another driver run in every round of the file,
about 1.5 s at the ordinary cap and about 4 s at `CPUQuota=25%`,
and it states no share that it covers.

The way measured out of the running was to size the clock from the run the control bounds,
stopped at its own wait,
so both moments are one shape.
Those draws are no steadier:
1028 and 876 ms against 1022 and 897 ms for the sizing run of the same rounds.

### What changed on 2026-12-17

The whole unit suite failed at 02:29 (-05:00):
the case
`a Pi whose compaction outlives the run ends at the wall clock, and the summary and the message name the compaction`
ended at its clock before its `compaction_start` line came,
with `expected false to equal true` at that check,
while the sizing run before it had started more than four times faster.
A larger room only moves the limit;
two draws on a busy host have no share that always holds.

- One helper,
  `runUntilItsFeedShowsItsLineBeforeItsClockEnds` at line 1179,
  now runs every case of this file that needs a feed line before its wall clock ends.
  A run whose clock ended it before the line came is given a clock 4 times longer,
  up to 3 clocks (2 s,
  8 s,
  32 s).
  The work each attempt leaves lives 2 times that attempt's clock,
  so the longer clock is outlasted too.
- The sizing run is removed from all three cases.
  Alone on 2026-12-17 the two cases that used it fell from 4.9 s to 2.3 s and from 3.7 s to 2.4 s;
  the measuring run cost more than it saved and its draw could still be the faster one.
- The planted-pause case is now the control:
  `reaches its wait behind a planted pause on a longer clock whose work still outlasts it` at line 1675.
  Its stand-in reaches `waiting` after 3 s,
  later than the first 2 s clock,
  so the first run ends at its clock before the line,
  and the 8 s clock reaches the line and ends at its wall clock with work living 16 s.
- The old case was shown red without load by a stand-in whose turn held for 6 s before finishing:
  its 3404 ms clock,
  sized from an 851 ms run,
  ended before the line
  (`keep/control-red-before-mend.log` in the round's scratch folder).
  The mended case passed 2.3 s alone and the control passed 12.0 s in the file run.
- With `WALL_CLOCK_TRIES` set to 1 as a guard check,
  the control failed in 3.6 s after the 2 s clock,
  and its message named the line `waiting`,
  the clock tried `2000 ms`,
  and every line each feed held
  (`keep/control-red-without-retry.log`).
- After the mending the whole package unit suite passed in 78.75 s (`keep/package-unit-suite-after-mend.log`),
  `lint:types` passed,
  and `lint:oxlint` found 0 warnings and 0 errors (`keep/lint-after-mend.log`).

### What this does not prove

- A driver that never shows the line fails after the 3 clocks (2 s,
  8 s,
  32 s) with the feed in the message,
  but this does not prove every loaded host reaches the line within 32 s.
  What it does prove is that a short clock is no longer read as a driver that kept nothing.
- The two losses are two observations and not a rate.
  The file ran fourteen times in this round and the probe sixty-four.
  Neither is a rate for a suite run on a host at another load.
- Nothing here is a claim about the driver's shipped bounds,
  and no shipped limit changed.
  The driver keeps its clock over Pi's start-up on purpose,
  which `README.md` states as "It bounds Pi's start-up,
  every answer the driver waits for,
  and the watch".
  This record does not propose to change that.
- On 2026-11-29,
  two planted rounds at `CPUQuota=1000%`,
  1200 ms and 2400 ms before the bounded run's stand-in only,
  lost the line at the room of half again and at twice the moment.
  The first of them had its `state` at 3142 ms under a clock of 3129 ms.
  At that moment the host's load average was 137 to 152,
  and every draw of that minute was stretched,
  so the plant could not be separated from the load it was measured under,
  and this record draws no conclusion from those four runs.

## The pool gate's provider case read a record that two programs cut in two, caught in the suite on 2026-11-30

This section answers issue 6393 and covers one case of one file,
`starts the run through the launcher, whose unit names the pool the gate chose, and whose folder is a new number` in `package/pi-shared/subagent-driver/src/start-pi-run-when-a-pool-has-room.unit.test.ts`,
whose `--provider=` assertion at line 645 the issue quotes.
It states the failing output the round of 2026-11-30 kept (from 2026-11-30T09:05:45-05:00),
the cause measured from it,
the fixture fix,
and two controls.
It is unapproved and non-final:
the owner declares completion.

### What the failing run printed

One whole run of the package's suite,
`mise run //package/pi-shared/subagent-driver:test:unit`,
started 2026-11-30T09:05:45-05:00 and ended 09:12:47-05:00 at a load average of 270.76,
in its own `systemd-run --user --scope --slice=agent-work.slice` with `CPUQuota=250%`,
`MemoryMax=10G`,
`TasksMax=3072`,
`IOWeight=1` and `RuntimeMaxSec=3600`,
exited 1 after 397.23 s with 268 `[PASS]` lines and 7 `[FAIL]` lines.
The case failed like this:

```text
[error] [2026-11-30T14:08:37.381Z] [start-pi-run-when-a-pool-has-room] [starts the run through the launcher, whose unit names the pool the gate chose, and whose folder is a new number] [FAIL] (39.5s) AssertionError: expected 'systemd-run --user --wait --unit=pi-c…' to include '--provider=qwen-token-plan-individual'  @start-pi-run-when-a-pool-has-room.unit.test.ts:645 expect(unit,).toContain(`--provider=${chosen.provider}`,); at fn (file://package/pi-shared/subagent-driver/src/start-pi-run-when-a-pool-has-room.unit.test.ts:645:23)
```

The harness prints a long `actual` cut for the line,
and the failing run's own value is what names the cause.
It reads,
from the launcher's `--run-folder=` on:

```text
--run-folder=/home/user/.cache/monochromatic-dev/test-scratch/pi-pool-gate-yj3rNL/runs/copy-route-2
--working-folder=/home/user/.cache/monochromatic-dev/test-scratch/pi-pool-gate-yj3rNL/.claude/worktrees/pi-copy-route
--prompt-file=/home/user/.cache/monochromsystemctl --user show pi-copy-route.service --property=ActiveState --value
```

The line the case read as the unit command is 1,098 bytes long and holds two programs' records:
the launcher's unit command stops inside the `--prompt-file=` value at byte 1,024,
and `systemctl --user show pi-copy-route.service --property=ActiveState --value`,
which the launcher's wait for that unit asks a moment after starting it,
begins at that byte with no newline between them.
The words the case then looked for,
`--provider=`,
`--model=` and `--turn-cap=50`,
are the rest of the record,
and they stand on the lines after it.
The pool the gate chose was never in question:
the gate's own line,
`slot free: … copy-route goes on qwen-plan-deepseek`,
passed the assertion above it in the same case.

### The cause, measured

Every stand-in program of that folder appends the record of its own call to one log,
`printf '%s %s\n' '<name>' "$*" >> "$FAKE_LOG"`,
and a record reaches a file in as many appends as the file system takes for it.
That the unit command is two appends on this machine's fixture folder,
and one append elsewhere,
was read from the kernel's own calls:

- `strace -f -y -e trace=write` on one run of the file alone (started 2026-11-30T09:20:13-05:00,
  `CPUQuota=300%`) recorded the launcher's stand-in writing its record as `write(1</home/user/.cache/monochromatic-dev/test-scratch/pi-pool-gate-vqhghS/commands.log>, …, 1024) = 1024` and then `write(1<…>, …, 173) = 173`,
  from process 3146565;
- the same stand-in writing a 26,262-byte record into a log under `${HOME}/temp/agent` recorded 8,192 bytes three times and 1,686 once,
  and `stat` answered a block size of 26,624 bytes for that log against 512 for the fixture folder's own.
  So the fixture's answer is its folder's and not the code's:
  the same stand-in is one append on one dataset and two on the other;
- `flock` excludes and a record is in the log before the lock is given up,
  which is what a fix has to rest on:
  in one scope one writer held the lock and a second waited 0.85 s for it,
  and a writer that closed its descriptor before its own pause had its 3,106 bytes in the log while it still ran.

The failing run's cause is therefore the fixture and not the gate:
two stand-ins wrote into one log,
the kernel wrote the unit command as more than one append,
and the launcher's wait for the unit put its own record between two of them.
The cut is where the words after it are missing,
which is why the case reported a missing `--provider=` rather than a wrong one.

The natural rate of that meeting was not measured:
this round's own scratch folder is on the dataset whose appends are 8,192 bytes,
so the same pair of stand-ins writing at once never cut a record there (96 of 96 whole,
16 pairs at a time,
six rounds of one scope at `CPUQuota=50%`,
each pair's two stand-ins started together),
and a probe cannot be pointed at the suite's own folder without writing outside the round's scratch.
What is measured is the cut itself,
its byte counts,
and the shape that reproduces it on purpose.

### What changed

- `writeProgram` writes every stand-in so that its record reaches the log under an exclusive `flock` on that log,
  held for that one line and given up before the body runs:
  `exec 9>>"$FAKE_LOG"; flock 9; printf … >&9; exec 9>&-`.
  A record is then whole or absent,
  whatever append size the host gives.
- `programsAsked` reads the log through `recordsAskedOf`,
  which refuses a line that carries another program's record after its own,
  and a line that begins with no program of the folder at all,
  and stops the case with the state:
  `the record of what the stand-ins were asked holds no whole line at line 1 of 2`,
  the line's byte count,
  the program whose record cut it,
  `which is a fixture that let two writers into one log and not a word the pool gate left out`,
  and the head and tail of the line.
  A case that fails this way now names the fixture instead of a word the gate never wrote.

### The controls, red and then green

Two controls are committed in the file,
each in a suite of its own.

The first,
`reads one call per line, and names the state rather than the missing word when another program's write cut a record in two`,
holds the diagnosis:
it writes a whole log and a cut one,
and asserts that the cut one is refused with the state above.
Its red is a run of the file at `CPUQuota=300%` with `recordsAskedOf` made to return the log unread,
started 2026-11-30T10:30:44-05:00 and kept as `keep/red-check-the-reader-removed-2026-11-30T1036.log`:
the file exited 1 after 118.07 s and this control failed with `AssertionError: expected undefined to be an instance of Error`,
which is a case reading a cut record as a call.
Its green is the same file with the reader's check in place.
An earlier form of it caught the cut line but not the rest of the record standing on the line after,
and a run of 2026-11-30T09:48:06-05:00 failed it for that reason:
the reader now refuses both shapes.

The second,
`keeps two programs' records apart when the second one writes while the first is still appending its own`,
holds the lock:
the unit command's stand-in writes its record in the two appends this machine's fixture log leaves it,
with a pause where the second append goes,
and the test starts the wait's stand-in once the log has shown the first append.
Its two arms are one run each at `CPUQuota=300%`,
kept as `keep/red-check-the-lock-removed-run-2-2026-11-30T1145.log` and `keep/green-check-the-lock-back-2026-11-30T1157.log`:

- the fixture's record with the lock taken out of `writeProgram`,
  exit 1,
  `Finished in 141.13s`,
  the control failing with `Error: the record of what the stand-ins were asked holds no whole line at line 1 of 2:` `it is 1098 bytes long,` `begins with systemd-run, and carries systemctl after its own words, so two programs wrote into this log at once and the words after the cut are missing from it,` and the line it quotes ends `…mmmmmmmmmmmmsystemctl --user show pi-copy-route.service --property=ActiveState --value`,
  which is the failing suite run's own shape;
- the same with the lock in place,
  exit 0,
  `Finished in 79.16s`,
  all ten cases green,
  the control among them at `(2.6s)`.

That control's own first red was lost to a race of the control and not of the fixture:
it read the log before any stand-in had made it,
and it now writes the empty log before it starts one.
This host's clock disagreed with its own elapsed times while these arms ran (the wall clock between two `date` calls was 231 s where the task printed `Finished in 154.83s`),
so a reader comparing two runs should take each run's time from its own kept log.

### The suite, before and after

- Before the change,
  the file alone passed at `CPUQuota=300%` (started 2026-11-30T09:20:13-05:00,
  exit 0,
  `Finished in 154.83s`,
  all eight cases),
  which is what the issue says of the case:
  it passes alone.
- After the change,
  the file alone passed three times at `CPUQuota=300%` (started 09:52:10-05:00,
  exit 0,
  `Finished in 73.42s`,
  ten cases;
  started 09:55:34-05:00,
  exit 0,
  `Finished in 31.16s`;
  started 10:14:28-05:00,
  exit 0,
  `Finished in 79.16s`),
  and the whole suite at `CPUQuota=250%` (started 2026-11-30T10:20:53-05:00,
  exited 1 after 399.37 s with 267 `[PASS]` lines and 21 `[FAIL]` lines) passed this case and both controls at `(10.4s)`.
  Its 21 failures were none of this case:
  4 were `sops --encrypt` calls meeting the 15,000 ms fixture deadline in `every name a store declares is armed from every place it holds a value` and three cases of `the values of this machine`,
  which is the deadline section `The suite, before and after` on the fixture's own bound sizes,
  and 14 were `mise run <task> -- --help` calls that did not answer within 120 s in `a task of this package`,
  which is this host at a load average of 160.

### What this section does not prove, and what stays open

- It does not give the rate at which two stand-ins meet inside one record,
  on a host whose appends cut it.
  One suite run produced it once,
  and no loop was run to count it.
- It does not name why the kernel answers 1,024 bytes for one dataset's log and 8,192 for another's.
  What the record rests on is the appends themselves and the block sizes `stat` answered,
  not a rule about block sizes.
- It does not change anything the gate or the launcher ships:
  the defect was in the fixture,
  and no pool,
  count or word of the commands changed.
- `src/batch-run-as-a-unit.unit.test.ts` writes its stand-ins' records inside each body and shares one log between them,
  so it can be cut the same way.
  Nothing in it asserts a word a cut would remove,
  so no failure of it has been seen or is explained here;
  it is left as it is and named as open.

## A fixture call that was slow but working, and the window that replaced its deadline, 2026-11-30

Issue 6742 reported four cases of this suite failing with the fixture's own message
while the same files passed alone:

> Four tests of `package/pi-shared/subagent-driver` fail with `sops --encrypt did not complete within 15,000 ms`
> when the whole suite runs under host load,
> and pass when the same files run alone.

The four are the one case of `every name a store declares is armed from every place it holds a value`
and the three cases of `the values of this machine` that build a store with `createSopsFixture`,
and the figure in the message was that case's whole wall clock,
printed from one timer in `package/env-local-json/core/src/fixture.ts`.
This section records what that figure was measured against,
what replaced it,
and what the replacement does not claim.
It is unapproved and non-final until the owner says otherwise.

### What was measured, and what the host was doing

Five whole-suite runs of `package/pi-shared/subagent-driver:test:unit` were made on 2026-11-30,
each inside its own `systemd-run --user --scope` with `--slice=agent-work.slice`,
one `CPUQuota` per arm,
and every fixture call of each run wrote its own duration to a file
(the fixture carried a temporary recorder for the round,
removed before the change was committed;
the logs and the timing records are in the round's scratch folder under `keep/`).
Thirty-six tool calls per run,
as in the earlier measurements:
eighteen `createSopsFixture` calls of two tools each.

- `CPUQuota=300%`,
  the cap the failing round ran under,
  three runs:
  - 2026-11-30T08:57:39-05:00 to 2026-11-30T09:01:43-05:00,
    load average 18.77 rising to 96.40,
    53 other Pi runs at the start:
    median 200.5 ms,
    slowest 1618 ms,
    slowest whole `createSopsFixture` 2905 ms;
  - 2026-11-30T09:01:56-05:00 to 2026-11-30T09:06:14-05:00,
    load average 78.90 rising to 227.00,
    59 other Pi runs:
    median 183.5 ms,
    slowest 3405 ms,
    slowest whole `createSopsFixture` 5500 ms;
  - 2026-11-30T09:09:40-05:00 to 2026-11-30T09:13:52-05:00,
    load average 213.82,
    85 other Pi runs:
    median 188.5 ms,
    slowest 2998 ms,
    slowest whole `createSopsFixture` 4418 ms;
- `CPUQuota=1000%`,
  the cap a Pi round runs under,
  2026-11-30T09:06:14-05:00 to 2026-11-30T09:09:40-05:00,
  load average 227.00 falling to 213.82,
  61 other Pi runs:
  median 67.0 ms,
  slowest 6509 ms,
  slowest whole `createSopsFixture` 6847 ms;
- `CPUQuota=3200%`,
  the control arm,
  sized to this host's 32 processors,
  run at the same time in the same round,
  2026-11-30T09:13:53-05:00 to 2026-11-30T09:15:40-05:00,
  load average 59.40,
  84 other Pi runs:
  median 43.5 ms,
  slowest 264 ms,
  slowest whole `createSopsFixture` 526 ms.

Against the control arm the capped arms are 1.5 to 4.6 times slower at the median
and 6.1 to 24.7 times slower at the slowest call.
The spread between two runs at one cap,
1618 ms to 3405 ms at 300 percent,
is as wide as the difference between the caps,
so one run's slowest call does not tell the caps apart:
the wall clock of a fixture call here is set by whatever else the host and the scope are doing,
not by the quota alone.
The other-run counts are distinct `--run-folder` values from
`ps -eo args | grep '[d]rive-pi-subagent.ts --run-folder='`,
which does not match its own `grep`.

The same recorder watched each tool's own process record while a call waited:
its state letter,
its processor ticks and its counters in `/proc`.
Over the calls whose watch ran longer than a tenth of a second
(7,
9,
18 and 19 of the 36 in the four arms),
the longest stretch in which a working tool's record changed in no way at all was 2,008 ms,
in the 300 percent arm at load average 213.82,
where the slowest call of the arm took 2998 ms.
The `sops` call that took 6,509 ms at 1000 percent showed a change at least every 406 ms.
So a working tool under this load is visible to a watch,
which is what the wait below was built on,
and the calls that were merely slow were never silent for long.

### What the four cases printed

Every arm was green for the four cases before the change as well as after it:
this round did not reproduce the failure the issue names,
and the reason is in the figures in section `What the four cases printed`,
where no call came near the 15,000 ms the failing round reached.
The nearest a call came was 6,509 ms,
in the 1000 percent arm started at load average 227.00.
After the change the same cases printed,
in the 300 percent arm of 2026-11-30T10:21:28-05:00 to 2026-11-30T10:31:18-05:00
(load average 135.32 rising to 192.52,
62 to 76 other Pi runs):

- `[every name a store declares is armed from every place it holds a value] [PASS]`
  for `arms each declared name from the store, from the environment, or from both, in every combination`,
  in 48.7 s;
- `[the values of this machine] [PASS]` for the three cases that build a store with the fixture,
  `reads the store, Pi own files, the shell start-up file and the environment, naming each source`,
  `stops the run, naming the cause, when the store cannot be decrypted`,
  and
  `arms an OAuth credential Pi own schema names, a shell value with a comment after it, and a key that begins with a slash`,
  in 2.9 s.

That arm lost ten cases of `a task of this package` and the next one lost two cases of `the connection to Pi`,
each to a wait of its own that the same load passed:
ten `mise run <task> -- --help` calls reached `execFile`'s 120,000 ms timeout
(`TASK_SECONDS` in `tasks-hand-every-word-to-their-command.unit.test.ts:54`),
and two cases of ending Pi reported `expected false to equal true` at `connection-to-pi.unit.test.ts:676` and `:689`,
which are the two that wait for a stage of ending Pi
(`SHUTDOWN_GRACE_MILLISECONDS` is 5,000 ms,
`driver-constants.ts:155`).
One such `mise` task measured 23 s at load average 144.50 when run alone.
Neither failure is a fixture call,
and the control arm at 3200 percent passed every case of the suite
(268 `[PASS]` lines,
no `[FAIL]`).

### The wait that replaced the deadline

One wall clock is gone from the fixture.
`FIXTURE_COMMAND_QUIET_MS` is 60,000 ms:
the runner ends a call whose tool has shown no sign of work for that long,
and stops the tool's process group as the deadline did.
A sign of work is a byte on either output stream,
or a look that finds the tool's own process in state `R`,
waiting for a processor.
The second sign is what keeps a starved but working call alive:
both fixture tools print nothing while they work,
so the measured 2,008 ms of a working call's record being still
is the figure this sign replaces as the only evidence of work.
A look reads `/proc/<pid>/stat` every 250 ms while a call waits,
and every answer other than `R` (a process that ended,
one this account may not read,
a platform without `/proc`) leaves the window as the whole bound,
so nothing here depends on that reading being possible.

`FIXTURE_COMMAND_CEILING_MS` is 120,000 ms,
twice the window:
a tool that keeps printing past its window is ended there,
which is what keeps a test from waiting forever behind a tool that never stops.
A hang therefore costs a minute,
or two behind a tool that prints without end,
where the old deadline cost fifteen seconds.
Each suite run makes thirty-six calls,
so a hung tool costs that once and then fails its own case.

The window is sized from the arm at the cap the failing round ran under:
60,000 ms is 17.6 times the slowest call measured at 300 percent in this round
(3405 ms),
9.2 times the slowest measured anywhere in it (6509 ms),
and four times the 15,000 ms that a working call of this suite has already passed.
That last figure is the only direct evidence that a working call can outlast a deadline this suite gave it,
and this round's host,
loaded as it was,
did not reach it.
What the window cannot prove is that no host makes a working,
silent call slower than a minute:
a call that is working and shows none of those signs for that long is still failed.

### The controls

Four stand-ins in `src/fixture.unit.test.ts` carry the controls,
each with the arm that was red before the change beside the one that is green
after it,
so the file shows both in one run:

- `waits out a working call longer than the figure that failed, where that figure cut it`:
  a stand-in that works for 16 s and prints once at its end,
  as `sops --encrypt` does.
  The arm given 15,000 ms as its window is cut,
  and the arm taking the shipped bounds returns the marker after outlasting that figure;
- `waits out a call whose output comes in pieces, where one wall clock of the window cuts it`:
  a stand-in that prints a head and then a piece every 50 ms until the test stops it,
  the test writing that stop once it has measured 20 s pass.
  The arm taking the shipped bounds keeps every piece and outlives its window,
  and the arm given one wall clock of the same 20,000 ms cuts the call;
- `ends a tool that keeps printing at the ceiling, so no test waits behind it forever`:
  a stand-in that prints a piece every 50 ms without end,
  given the wide 20,000 ms window so no chunk gap can end it,
  and a 2,000 ms ceiling,
  which is what ends it;
- `waits out a tool that works without printing, where one wall clock of the window cuts it`:
  a stand-in that counts a million steps in its shell and prints once at the end,
  so it works with no byte on either stream.
  The arm taking the shipped bounds waits it out,
  past the 500 ms window it was given,
  and the arm given one wall clock of that 500 ms cuts the call.

`reads the state R as a working tool`,
and its siblings over `D`,
`S`,
`T`,
`Z` and no record at all,
pin what a look counts as work,
and each of those letters is the whole input to `showsWorkOfState`.

Two things those figures are sized from,
both measured on 2026-11-30.
A chunk of a shell loop arrives later than its own pause on a loaded host:
with a 1,000 ms window the stand-in printing every 100 ms was ended by that window
instead of its ceiling at load average near 100,
with a 4,000 ms window the pieces control lost its green arm at load average 329,
and with an 8,000 ms window it lost it again at 289,
That is why the pieces control measures its own window passing,
and stops its stand-in once it has.
It is also why the control of a tool that never stops printing takes a ceiling below its window.
And a look itself can be late.
Armed for 250 ms,
one ran more than fourteen seconds late at load average 289,
so the bound a look reports can arrive well after the figure it names.
Each timing control's harness net is therefore two windows (120 s),
not the bound it asserts.

Run against the fixture before the change,
the whole file stops at its first import,
`SyntaxError: The requested module './fixture.ts' does not provide an export named 'FIXTURE_COMMAND_CEILING_MS'`,
so every control is red there and green after it.

### What this does not prove

- The four cases were green before the change in every arm,
  so this round shows the room the old figure lacked,
  not the failure itself.
  The one figure that proves a working call outlasted the old deadline is the failing round's own.
- The sign of work that reads a process state is `proc(5)` on Linux.
  On a host without `/proc` the reading answers nothing,
  and the window is then the whole bound,
  which is the behaviour this change improves on for the platform CI runs on
  (`ubuntu-latest`),
  and leaves unchanged elsewhere;
  no run of this round tried a non-Linux host.
- A tool that waits on the disk answers `D`,
  not `R`,
  so a disk-bound call is kept alive only while it prints.
  The fixture's stores are a few KiB in a temporary folder,
  and no call in these arms showed that.

## Limits of this record

- The failing test name from the original report was never kept,
  so this record cannot say which of the two 60 s waits failed then.
  It reproduces that shape at 25 percent instead.
- At `CPUQuota=15%` with the host's load average near 80,
  one whole run of the driver's file took 470 s and
  lost twelve tests to an absent `summary.json` (read as `driver-failed`),
  while the same cap at load near 30 took 276.7 s and passed everything.
  The harness logged `logger internal error: file sink (entry 3) verification had not answered within 5000ms`,
  so that run measured the test harness being starved,
  not the driver.
- The driver answers the first prompt within `COMMAND_ANSWER_MILLISECONDS` (30 s),
  a shipped limit whose comment cites four real runs on an unloaded host.
  A real run on a host at load 100 could exceed it and report `prompt-rejected` for a prompt Pi accepted.
  That limit is shipped behaviour with no measurement of its own here,
  so it is not changed;
  the tests only stop depending on it.

## The `--help` calls of `a task of this package` failing in the whole suite, seen again on 2026-11-30

Three whole-suite runs of `package/pi-shared/subagent-driver:test:unit` were made on this 2-processor machine,
each inside its own `systemd-run --user --scope` with `--slice=agent-work.slice` and `CPUQuota=200%`,
while the round for issue 6795 was checking its own change.
All three exited 1 with 319 `[PASS]` lines and one failing file,
`src/tasks-hand-every-word-to-their-command.unit.test.ts`,
and the cases that failed were not the same two arms:

- 2026-12-01T01:21:25Z to 2026-12-01T01:29:00Z,
  `Finished in 478.03s`:
  four cases reached `TASK_SECONDS` (120,000 ms),
  `start-pi-run-when-a-pool-has-room`,
  `retry-pi-run-start-until-a-pool-has-room`,
  `save-the-final-message-of-a-review-that-wrote-no-review-file`
  and `start-a-batch-in-its-own-unit`;
- 2026-12-01T01:33:49Z to 2026-12-01T01:39:38Z,
  `Finished in 373.92s`:
  two cases reached it,
  `save-the-final-message-of-a-review-that-wrote-no-review-file`
  and `remove-finished-worktrees`;
- 2026-12-01T01:42:15Z to 2026-12-01T01:47:46Z,
  `Finished in 356.65s`,
  the arm after `origin/main` was merged into the branch:
  nine cases reached it,
  `start-pi-run-when-a-pool-has-room`,
  `retry-pi-run-start-until-a-pool-has-room`,
  `start-pi-runs-from-a-batch-list`,
  `list-processes-whose-command-line-holds-text`,
  `list-running-units-whose-worktree-is-gone`,
  `list-launchers-whose-unit-has-ended`,
  `start-a-batch-in-its-own-unit`,
  `start-reviews-of-finished-branches`
  and `write-a-fix-brief-for-each-review`.

The same file alone,
in a scope of its own at `CPUQuota=200%`,
started 2026-12-01T01:29:54Z and ended with `Finished in 75.76s`,
every case green.

So the failing set is whichever `mise` children lose the race to the bound,
not a task or a change of a task:
the file starts fourteen `mise run <task> -- --help` calls at once
(`TASKS_RUNNING_A_COMMAND`),
the package's 115 unit test files run through the suite's runner sixteen at a time
(`start (concurrency: 16)` in each suite's own log line),
on this machine's two processors,
and each child loads mise's own configuration and environment before the command it starts answers.
section `The --help calls of a task of this package failing in the whole suite, seen again on 2026-11-30` records the same cases at load averages of 144.50 and 160.
Neither arm of this round sampled the host's load average while it ran,
so this record cannot say what the load was then;
the three arms and the run alone are what it measured,
and the count of passing suites was the same in every arm.

## The processors the cgroup allows, and the worker plan that read the affinity mask, measured 2026-12-03

Two whole runs of `mise run //package/pi-shared/subagent-driver:test:unit` were made by merge owners
in the night of 2026-12-02 to 2026-12-03,
while about twenty other rounds ran on this workstation:
the first failed with 34 `[FAIL]` lines in six files
(`Finished in 651.38s`),
the second with 32 in seven
(`Finished in 602.25s`),
and every one of those files passed when the merge owner ran it alone.
`AGENTS.md` rule `SUF` makes that a contention or ordering defect until it is measured otherwise,
and rule `SLW` puts what a test adds under this machine's ordinary pressure on the test,
not on the host.
This section measures what ended those cases and what the runner now reads instead.

### What ended each failing case, grouped

Each case was ended by a bound of its own,
and no case reported a wrong answer:
every one of them was still waiting when its bound fired.
The groups name the bound and the case's own words.

A launch or a command ended by its own 60 s bound,
in `start-pi-run-in-a-worktree` (whose bounds are `PATIENCE_SECONDS` and `THE_BOUND_THIS_FILE_GIVES`),
in `start-pi-run-when-a-pool-has-room`,
and in `a-stand-in-pi-keeps-a-fresh-session-only-in-the-folder-its-starter-names` (`START_BOUND_MILLISECONDS`).

- `expected -1 to equal 1` for one case,
  the one whose name begins "says what Pi printed when Pi left before the run started,
  so the batch names the cause and not the unit memory line" (41.6 s and 68.0 s),
  where `-1` is the number `execFile` reports for a child its own timeout killed.
- `expected -1 to equal 1` again,
  for "refuses a run whose base names no commit,"
  which is the case that also names the session git shown to be the policy wrapper (66.2 s).
- `expected false to equal true` for the two pool cases
  "takes the qwen plan's DeepSeek pool when its command line names no provider"
  and "takes opencode-go when the qwen plan's DeepSeek pool is closed" (66.7 s and 70.4 s),
  where the value is whether the launcher's unit was reached inside the case's own bound.
- `expected '' to include '--turn-cap is required'` (63.0 s),
  and `expected 1 to equal 0` twice,
  at 64.4 s and 65.5 s and again at 76.9 s,
  for three cases of `start-pi-run-when-a-pool-has-room`,
  where an empty standard error is a command the bound killed before it spoke;
  the second log wrapped the first of those in a `SuppressedError` at teardown.
- `Error: Command failed: .../stand-in-pi-for-tests.ts` (60.9 s) for
  "treats an empty temporary folder variable as no place,"
  which is that fixture's `execFile` timeout to the millisecond.

`notification-of-a-named-call` lost three cases of `runNotificationProcess`
to its own 2 s probe bound (`NOTIFICATION_PROBE_MILLISECONDS`):
"reports the exit status and no standard error of an executable that exited zero,"
"keeps the standard error of an executable that refused,
and its status,"
and in the second log "reports a signal that ended the executable before its bound."
Each answered `killed-at-its-bound` where the case expected `exited` or `ended-by-signal`,
and the child is `process.execPath -e 'process.exit(0)'`:
started twelve times from an idle scope while the failing run was going,
those children took 14 ms at the median and 23 ms at the slowest.
So the timer was not outrun by the child.
It was outrun by the case's own process getting no turn.

Three files lost a case to a wall clock the case itself set.

- `an-add-watched-while-it-runs` lost "ends an add that prints nothing only after the window",
  to `expected 24795 to be below 20000` and to `expected 20493 to be below 20000`,
  against `STAND_IN_SILENT_LIFETIME_MILLISECONDS * 2`.
- `take-the-first-prompt` lost "waits for the state,
  the commands and the first prompt under the bound a starting Pi gets",
  to `expected 'wall-clock' to equal 'prompt-rejected'`,
  where the run's deadline was one second and a stand-in answers its refusal at once.
- `watch-pi-run` lost "bounds a stalled delivery by what the run has left,
  and still ends at the wall clock",
  in the whole run this round made itself,
  to `expected [] to have a length of 1 but got +0`,
  because the run's deadline of two poll intervals had already gone when the watch took its first look.

`tasks-hand-every-word-to-their-command` lost all fourteen cases of `a task of this package`
to its own 120 s `TASK_SECONDS`,
each `mise could not be run for <task>: Command failed: mise run <task> -- --help`,
from 120.7 s to 123.1 s.
Fourteen `mise run <task> -- --help` calls started at once from an otherwise idle
`CPUQuota=300%` scope took 36.36 s to 41.98 s each at load average 6.2,
against 1.92 s to 2.38 s for one alone.
`mise` serializes those children on a lock of its own,
so that file's cost is set by its own fourteen and not by the other files,
and inside the whole suite it finished its fourteen in 91.7 s,
which is 28 s inside the bound.

One case in the first log only ended `expected 134 to equal 0`,
in `system-manager-guard-of-a-run`:
a `spawnSync` of the guard's shell reported 134 for a stand-in tool that writes three words to a file,
and 134 is 128 plus `SIGABRT`.
No mechanism was measured for that one,
and it is the only failing case of the two logs that no bound above explains.

### The figure the runner read, and the figure it had

This workstation has 32 processors:
`nproc --all` reported 32 and `availableParallelism()` reported 32.
The round that made these measurements ran in the cgroup
`.../app.slice/pi-shared-subagent-driver-the-whole-unit-run-passes-on-this-workstation-as-it-is-found-with-its-cause-measured.service`,
whose `cpu.max` read `300000 100000`,
whose `memory.max` was 8589934592,
and whose `pids.max` was 3000.
`nproc` inside it reported 3,
because coreutils reads `cpu.max`,
while `availableParallelism()` still reported 32.
The package holds 130 `*.unit.test.ts` files,
and `fileWorkerPlan` in the root `mise.toml` counted its workers with `Math.min(availableParallelism(), 130)`,
which gave 32 for the package's 130 files.
So 32 test files were started at once,
each a Node process with children of its own,
for the three processors the run was allowed.

Memory is not what ended those cases:
`memory.peak` of the round's own cgroup was 936,374,272 bytes of its 8 GiB cap,
and `memory.events` read `high 0` and `max 0` and `oom 0`.
The cgroup was throttled but not for long:
`cpu.stat` read `nr_periods 4129` and `nr_throttled 57` and `throttled_usec 23997290`,
which is 24 s of throttle across the whole round,
and not the tens of seconds a 60 s bound needs to fire.

### The arms, and the wall-clock cost

The same thirty-two files of the suite were run from one capped scope each,
`--slice=agent-work.slice --property=MemoryMax=8G --property=CPUQuota=300% --property=TasksMax=3000 --property=IOWeight=1`.
Those files are the seven the merge owners named,
`watch-pi-run` whose case this round's own run lost,
and twenty-four others.

- At the old plan of 32 workers:
  `Finished in 193.11s`,
  exit 1,
  82 `[PASS]` lines and the three notification cases in section `The arms, and the wall-clock cost`,
  at load average 7.77.
- At 3 workers and before any edit,
  by setting `MONOCHROMATIC_TEST_FILE_TASKS=300` and `TasksMax=1200`
  so that the plan's own process term gave 3:
  `Finished in 173.18s`,
  exit 0,
  82 `[PASS]` lines.
- After the change and twice over:
  `Finished in 180.41s` and `Finished in 175.90s`,
  exit 0,
  82 `[PASS]` lines.

So the worker count the cgroup allows is no wall-clock cost here:
this suite's files wait on processes and on sleeps rather than burn processors,
and the run that started 32 of them at once spent its time in contention.

The plan's own reading was taken from the process table of the scope's cgroup,
with six files of this suite that start no test file of their own.

- At `CPUQuota=100%` (`cpu.max` `100000 100000`) one test file ran at a time,
  and the six took `Finished in 23.59s`.
- At `CPUQuota=300%` (`cpu.max` `300000 100000`) three ran at a time,
  and the six took `Finished in 8.55s`.
- Six heavy files at `CPUQuota=200%` (`cpu.max` `200000 100000`) finished in 147.48 s and 151.01 s,
  with two test files of the run at once.

That counter read one more process than there were workers
whenever the count passed through a `bash -c` whose last word ended in `.unit.test.ts`,
which is why the readings in section `The arms, and the wall-clock cost` name the wrapper once and do not count it.

The whole task ran at the bounds the merge owners' runs had,
with the other rounds going.

- Before the change,
  from 2026-12-03T02:28:01-05:00 to 02:34:05-05:00:
  `Finished in 361.33s`,
  exit 1,
  386 `[PASS]` lines and 2 `[FAIL]` lines,
  which is the one `watch-pi-run` case in section `The arms, and the wall-clock cost`.
  Load average was 18.13 at 02:24:21 and 6.99 at 02:36:51,
  and 61 command lines held `drive-pi-subagent` at 02:24:21.
- After the change,
  from 2026-12-03T03:24:34-05:00 to 03:27:36-05:00:
  `Finished in 180.52s`,
  exit 0,
  386 `[PASS]` lines and no `[FAIL]` line,
  with 3 test files at once read from the scope's own cgroup.
  Load average was 9.45 at 03:24:30 and 8.30 at 03:28:27,
  15 `pi-*.service` units were active at 03:28,
  and 30 command lines held `drive-pi-subagent` at 03:24:30.

The after run met a lighter host than the before run,
so its green is not that heavier host's green.
The arm pair above is what shows the worker count as the cause,
because both of its arms ran the same files at the same bounds within a minute of each other.

### What changed

`run_test_files` in the root `mise.toml` now reads the processors its own cgroup allows.
`ownCgroupDirectory` reads the `0::` line of `/proc/self/cgroup` once for both limits.
`nearestCpuQuota` walks up from there to the nearest `cpu.max` that states a quota,
taking `quota/period` whole processors with a floor of one,
and reading a `cpu.max` of `max` as no statement at all.
`permittedProcessors` takes the smaller of that and `availableParallelism()`,
and `fileWorkerPlan` starts no more files than that.
The pids term the package's own task sets is unchanged,
and so is every test file's bound:
the cause was the plan and the bounds were the detectors that found it.

Amended 2026-12-17T02:45:00-05:00:
the quota reader moved from `mise.toml` to
`package/monorepo-task/cli/src/processor-allowance.ts`,
and its upward walk now takes the smallest finite quota at or above the cgroup
rather than the nearest one.
The root `task.ts`,
the shared prelude,
`task-dispatch.ts`,
`task-execution.ts` and the root `mise.toml` fanout and test-file vars all call that one reader.

### What this section does not prove, and what stays open

- The resource a test process loses for tens of seconds is not named.
  A 2 s bound firing on a child that costs 14 ms shows the parent got no turn,
  and `cpu.stat` and `memory.events` rule out a throttle of that length and any memory pressure,
  but the stall itself was not traced.
- `task.ts` at the repository root and the package fanout this round left on
  `availableParallelism()` now call the shared reader that the amendment of
  2026-12-17 names.
- These are one machine's figures.
  Another package's suite has other file counts and other caps,
  and a run capped at 1000 percent plans 10 workers by the same reading.

## The wall clock case's sizing run that lost its waiting line, staged on 2026-12-06T10:35:13-05:00

This section records the state before 2026-12-17,
when `wallClockMillisecondsToReach` and the sizing run still existed;
the section
"A wall clock that reaches its own run's line,
seen on 2026-11-16 and mended on 2026-12-17"
records their removal.
The named control
`sizes the wall clock from a run that shows its wait although a planted pause outlasts the work it left behind`
was replaced that day by
`reaches its wait behind a planted pause on a longer clock whose work still outlasts it`.

This section answers issue 6416 for one case,
`ends a run at its wall clock while the build it left still runs, and says on the feed what it waited for`
in `package/pi-shared/subagent-driver/src/drive-pi-subagent.unit.test.ts`.
It states the state the suite met,
the mechanism the case rests on,
the change,
a control that stages the state with a fixture and no host load,
that control's red and its green,
the case's and its two neighbours' results,
and what it does not prove.
It is unapproved and non-final:
the owner declares completion.

### The state, and the run that met it

A merge owner's whole `test:unit` run of this package on 2026-12-06 wrote 482 `[PASS]` lines and 2 `[FAIL]` lines,
both lines of this one case,
in an arm started at 14:44 with the load average at 31.22 before it.
Its `test-unit.A.log` line 261 is the case's own failure:

```text
[error] [2026-12-06T14:44:54.979Z] [drive-pi-subagent] [ends a run at its wall clock while the build it left still runs, and says on the feed what it waited for] [FAIL] (24.2s) Error: the run that was to size a wall clock showed no waiting: it ended idle with 15 lines on its feed  @drive-pi-subagent.unit.test.ts:1165 throw new Error( at wallClockMillisecondsToReach (file://package/pi-shared/subagent-driver/src/drive-pi-subagent.unit.test.ts:1165:11) at async fn (file://package/pi-shared/subagent-driver/src/drive-pi-subagent.unit.test.ts:1577:13)
```

Line 406 of the same log is the file's rollup naming it,
and line 407 the cause that rollup carries:

```text
[error] [2026-12-06T14:47:01.148Z] [drive-pi-subagent] [FAIL] (150.6s) Error: ends a run at its wall clock while the build it left still runs, and says on the feed what it waited for
Caused by: Error: the run that was to size a wall clock showed no waiting: it ended idle with 15 lines on its feed  @drive-pi-subagent.unit.test.ts:1165 throw new Error( at wallClockMillisecondsToReach (file://package/pi-shared/subagent-driver/src/drive-pi-subagent.unit.test.ts:1165:11) at async fn (file://package/pi-shared/subagent-driver/src/drive-pi-subagent.unit.test.ts:1577:13)
```

The same file alone passed all 98 of its cases in both arms of that check,
and each arm's suite line names every one of the 98,
so the state showed in the whole run and in neither arm where the file ran alone,
and every change to this package pays a rerun of a case that cannot size its own clock.
A reader who meets it also cannot tell a test defect from a driver defect,
which is what the message is for;
`AGENTS.md` rules `SUF` and `SLW` are what say the test is the defect:

```text
 A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise;
 report the measured cause,
 never host load.
```

```text
 Slower under host pressure is our defect:
 measure,
 under that pressure,
 what we add over the baseline (native tool,
 last release);
 remove it,
 make it cheaper,
 or move it off the waiting path.
```

### The mechanism

The case has no wall clock of its own.
It asks `wallClockMillisecondsToReach` (`src/drive-pi-subagent.unit.test.ts:1157`) to size one from another run of the same driver and the same stand-in,
and reads the moment `t` of that run's feed line whose kind is `waiting`;
a feed with no such line makes the helper throw
(`src/drive-pi-subagent.unit.test.ts:1196` to `:1198`),
and the clock is `t * (1 + WALL_CLOCK_ROOM_SHARE)`.

What the sizing run gives rests on one interval this host sets and nothing bounds:
from the stand-in's start of its work to the driver's single ask for that work.
The work is a real `sleep` whose life is `WORK_MILLISECONDS`,
1,500 ms
(`src/stand-in-pi-work-plays-fixture.ts:29`),
started by the stand-in when it takes the prompt
and reported through the `process` tool's own record.
The driver writes its `waiting` line only where a read of that work finds the process still there:

```text
      // One line at the start of the wait names what is waited for, so a reader of the feed sees why the run is still up.
      waited.work = work;
      watch.record
        .note({
          kind: 'waiting',
          work,
          problem: `the agent ended its turn while work it started still runs, so the run is kept until it ends: ${work.join(', ',)}`,
        },);
```

With `idleSeconds: 0`,
`mayEndIdle` is true at the first settle
(`src/when-a-run-may-end.ts:40`,
its `idleSeconds === 0` branch),
so the driver asks once what the run left running
(`src/watch-pi-run.ts:445`),
and a read that finds nothing ends the run `idle` at `src/watch-pi-run.ts:459` and `:460`
and never looks again:

```text
      const asked = await askAboutItsWorkOrReportAFailure({
        watch,
        waited,
      },);
```

```text
      return watch.record
        .lastAnswerWasEmpty() ? 'empty-answer' : 'idle';
```

The ask follows one `wait(POLL_MILLISECONDS)` of 300 ms (`src/driver-constants.ts:32`) and costs a read of `feed.jsonl`,
one `/proc` read per process the tool's answer named,
and the process-table scan in `src/work-the-run-left-running.ts`.
A host that stretches that interval past the work's life empties the process table before the ask,
and the run the clock was to be sized from ends `idle`.

`README.md` states the two states the run's summary keeps apart:

```text
`idle` means the agent ended its turn with nothing of its own still running.
```

```text
The feed holds one `waiting` line when the wait begins,
which names every process it waits for;
```

### The change

The sizing run now starts its work with `WORK_BEYOND_THE_RUN_MILLISECONDS`
(`src/stand-in-pi-work-plays-fixture.ts:36`),
30,000 ms,
the life the fixture ships for work that outlasts a run,
and the helper ends that run with the stop file as soon as the line is on its feed.
So the line is written whatever this host gave the interval from the work's start to the single ask,
and no run waits out a `RUN_WALL_SECONDS` clock it no longer needs.
Whatever the run left running is ended by the number the stand-in logged,
through `endTheWorkLeftRunning`,
which is how the case already ended its own run's work,
so no `sleep` outlives the case.
The case passes the scenario that reads that life,
`leaves-work-running-past-its-wall-clock`,
to the helper.

Two ends of the sizing run were possible,
and this round chose the stop file.
The stop file costs one look of the driver's own poll.
Ending the work instead would send the stand-in back to the agent for a wake the clock does not need,
which is the `WAKE_ANSWER_MILLISECONDS` path,
and it keeps a wake's own assertions out of a run whose subject is the moment of a line.
What the stop file gives up is the helper's former claim that the sizing run ends of its own accord,
and the helper's comment now says what it does instead.

A probe of the sizing run's two shapes,
three runs of each interleaved in one scope at `CPUQuota=100%`,
at 2026-12-06T10:50-05:00,
measured what the change costs:

```text
arm=a run=1 t=1882 end=idle outlasted_its_bound=false cost_ms=9006
arm=b run=1 t=1229 end=stop-file outlasted_its_bound=false cost_ms=2377
arm=a run=2 t=941 end=idle outlasted_its_bound=false cost_ms=4090
arm=b run=2 t=1050 end=stop-file outlasted_its_bound=false cost_ms=2491
arm=a run=3 t=1502 end=idle outlasted_its_bound=false cost_ms=4416
arm=b run=3 t=1048 end=stop-file outlasted_its_bound=false cost_ms=3301
```

Arm `a` is the shape `main` had,
arm `b` the shape this round gives it.
The new shape cost 1.34,
1.64 and 3.79 times less than the run beside it,
and the line's own moment came at 941 to 1,882 ms in arm `a`
and 1,048 to 1,229 ms in arm `b`,
so the clock is sized from a moment of the same shape and the run costs less.
The case's own duration in the file-alone run at `CPUQuota=200%` was 58.7 s before the change and 52.8 s after it,
and the compaction control's,
54.7 s and 49.7 s,
which are that concurrency's figures and not a rate.

### The control's red and its green

The control is `sizes the wall clock from a run that shows its wait although a planted pause outlasts the work it left behind`
(`src/drive-pi-subagent.unit.test.ts:1656`).
It calls the same helper with the scenario `leaves-work-running-behind-a-planted-pause`,
whose play starts its work with the life a test names
and then holds the stand-in's turn `2 * WORK_MILLISECONDS` before it ends it
(`PLANTED_PAUSE_MILLISECONDS`,
`src/stand-in-pi-work-plays-fixture.ts:49`).
The driver's single ask therefore arrives after the work would have ended at the figure the play ships,
which is the interval a loaded host stretched on 2026-12-06,
planted in the stand-in instead of waited for,
and no load runs.

The control was committed first and alone,
as `6a66d73293`,
and was red on the code `main` had.
The file alone at 2026-12-06T10:35:13-05:00,
its own messages:

```text
[error] [2026-12-06T15:36:10.806Z] [drive-pi-subagent] [sizes the wall clock from a run that shows its wait although a planted pause outlasts the work it left behind] [FAIL] (20.6s) Error: the run that was to size a wall clock showed no waiting: it ended idle with 15 lines on its feed  @drive-pi-subagent.unit.test.ts:1166 throw new Error( at wallClockMillisecondsToReach (file://package/pi-shared/subagent-driver/src/drive-pi-subagent.unit.test.ts:1166:11) at async fn (file://package/pi-shared/subagent-driver/src/drive-pi-subagent.unit.test.ts:1632:13)
```

```text
[error] [2026-12-06T15:37:35.617Z] [drive-pi-subagent] [FAIL] (121.1s) Error: sizes the wall clock from a run that shows its wait although a planted pause outlasts the work it left behind
```

The task ended `exit-status=1` at that commit,
with `Error: test files failed: .../src/drive-pi-subagent.unit.test.ts`,
and every other case of the file passed in that run.
The state the red names is the 2026-12-06 run's,
down to the line count,
because the pause empties the process table before the ask as that host did.

Green,
the same control after the change,
in the file-alone run at 2026-12-06T10:40:54-05:00,
which ended `exit-status=0` and `Finished in 128.07s` with no `[FAIL]` line:

```text
[debug] [2026-12-06T15:41:42.506Z] [drive-pi-subagent] [sizes the wall clock from a run that shows its wait although a planted pause outlasts the work it left behind] [PASS] (17.6s)
```

### The case and its two neighbours, each in a run of the file alone

This package's harness runs whole test files and takes no case filter,
so "alone" is the file,
which is how the record in section `The case and its two neighbours, each in a run of the file alone` counts its own rounds.
The case itself:

```text
[debug] [2026-12-06T15:42:03.106Z] [drive-pi-subagent] [ends a run at its wall clock while the build it left still runs, and says on the feed what it waited for] [PASS] (52.8s)
```

The helper's other caller,
`a Pi whose compaction outlives the run ends at the wall clock, and the summary and the message name the compaction`
(`src/drive-pi-subagent.unit.test.ts:1684`),
whose sizing run is now ended at its line the same way:

```text
[debug] [2026-12-06T15:42:14.609Z] [drive-pi-subagent] [a Pi whose compaction outlives the run ends at the wall clock, and the summary and the message name the compaction] [PASS] (49.7s)
```

And the file's other case of the `leaves-work-running` scenario,
`with a zero idle window, keeps a run until its build ends, sends the agent back and reads its reply`
(`src/drive-pi-subagent.unit.test.ts:1520`),
whose own run and assertions did not change:

```text
[debug] [2026-12-06T15:41:28.103Z] [drive-pi-subagent] [with a zero idle window, keeps a run until its build ends, sends the agent back and reads its reply] [PASS] (17.8s)
```

The file's whole run named all 98 of its cases in the suite's `[PASS]` line,
and the first run of that file,
before any change,
also ended `exit-status=0`.

### What this section does not prove

- The rate.
  One whole run of the file recorded the loss on 2026-12-06,
  and this round made one red and one green of each arm.
  No loop measures a rate here,
  because the rules file bans repeated runs of a module or a suite as the load they are,
  and none ran.
  What would settle it is a run of the whole package suite on a loaded host,
  which is the merge owner's to make.
- That a loaded host can no longer lose the line.
  The work now lives 30,000 ms.
  A host that stretches the interval from the work's start to the driver's single ask past that still empties the table first,
  and the helper then throws its own message with the feed's length and the end reason.
  The way not taken was a life derived from the driver's shipped start-up bound,
  `START_UP_ANSWER_MILLISECONDS`,
  which the record in section `What this section does not prove` refuses for the wait it adds to every round.
- Whether a second look of the driver could still find nothing while the work runs.
  The driver asks once here,
  and a read that fails is answered by the span of failed reads,
  which keeps the run rather than ending it,
  so a successful read that finds a live work as none is not staged.
  What would settle it is a control over `workLeftRunning` at the seam `watch-pi-run.unit.test.ts` uses,
  with the tool's own record read for a live process.
- That the whole package suite passes on a loaded host.
  This round gave the whole package suite one run,
  on the tree that merged `main` at `efee6ce894`,
  and it ended `exit-status=0` with `Finished in 378.34s`,
  483 `[PASS]` lines and no `[FAIL]` line,
  so no failure of another file stands here to weigh with `SUF`.
  That run met this workstation's load as it stood,
  which is not the load the 2026-12-06 run met,
  and the package's whole suite on such a host is the merge owner's to run.
- That the plant is a loaded host.
  The pause holds the stand-in's turn and not the driver's read,
  so it proves the ask can arrive after the work ended and not how a host stretches the read itself.

### The second case of the same family, whose cause is another

`work-the-run-left-running.unit.test.ts` holds a case that failed once in a whole run and passed alone and in the next run:
`never names a real process the run left behind that has left its own process tree, though it works in the run folder`
(`src/work-the-run-left-running.unit.test.ts:2052`).
Its last assertion reads `/proc/<pid>/cgroup` once after `left.stop()`,
and `stop()` returns at the state letter `Z`,
which the kernel writes for a process that ended and is not yet reaped.
The record between those two states is the user manager's to move,
so the read races the reaping.
That is not the assumption this section's case rests on:
here a typed figure stood where a host-set interval belonged,
and there a read assumes a third party has already acted.
The section of this record that opens "The wait for the work a run left behind" measured the wait and left this read passing under both evidences,
and no fixture of that file can plant a late reaping without either host load or a fixture that no longer leaves the run.
This round changed nothing of it.

## The add-watch bound and the read timer asserted elapsed time, and a sops timeout ended a store read, 2026-12-17

A whole-suite run of the package on 2026-12-17T00:53-05:00 failed three tests under a busy disk,
with no code change under them:
`an-add-watched-while-it-runs.unit.test.ts` (`expected 22616 to be below 20000`),
`read-ordinary-file.unit.test.ts` (`expected 4271 to be below 900`),
and `every-name-a-store-declares-is-armed-from-every-place.unit.test.ts`
(`SecretEnvironmentUnreadableError: ... sops could not decrypt env store ... (timeout)`,
20.1 s).
The whole log is `keep/failure-main-2026-12-17T00-53.log` in the round's scratch folder.

### The two wall-clock bounds

`an-add-watched-while-it-runs` asserted that a silent add ended before twice its configured window by reading
`Date.now()`,
and the stand-in's silent scenario returned without leaving evidence of whether it reached its own end.
The stand-in now writes `silent-add-ended-on-its-own.txt` only if it reaches its own end after its 15 s wait,
and the control asserts that file is absent and that the launcher's line reports at least the bulk window it was given.
Removing the launcher's `child.kill('SIGKILL')` made the control fail with the marker present
(`keep/add-watched-red-kill-removed-2026-12-17.log`),
and restoring it passed the file
(`keep/three-files-green-2026-12-17.log`).

`read-ordinary-file` measured the time between the child's last answer and its exit.
The child now counts `Timeout` entries in `process.getActiveResourcesInfo()` before and after
`readOrdinaryFileWithin` (after one `await wait(0)` lets logger startup clear its own timer) and asserts the count is
unchanged.
Replacing `using bound = aBoundOnTheWait(...)` with `const bound = ...` made the child report one timer left
where it read zero,
and the control failed (`keep/read-ordinary-red-timer-disposer-removed-2026-12-17.log`);
restoring `using` passed it (`keep/read-ordinary-green-2026-12-17.log`).

### The sops timeout

The failing bound was the reader's own `SOPS_TIMEOUT_MS = 15_000`
(`package/env-local-json/core/src/constants.ts:59`),
not the fixture's `sops --encrypt` quiet window
(`createSopsFixture` on `main` already waits on output activity and a 60,000 ms ceiling from `3edfef44977`).
The driver read the checkout's store once,
so one timed-out decrypt threw `SecretEnvironmentUnreadableError` and
stopped the test's row and a real start before Pi ran.
`valuesInTheCheckoutStore` now reads through `reading-a-store-until-sops-answers.ts`:
a timeout prints the store,
attempt,
cause and pause on the driver's standard error,
waits
`START_PAUSE_MILLISECONDS`,
reads once more,
and still throws `SecretEnvironmentUnreadableError` when the second read
also fails;
a failure that is no timeout stops at once.
Neither bound was resized,
and the owner's open question in `doc/handover/questions-for-the-owner.md`
("Two bounds no round may size (issue 6556)") stands.
The new controls in `secret-values-in-the-checkout-store.unit.test.ts` cover a timeout answered on retry,
two timeouts,
and a non-timeout refusal;
setting `STORE_READ_ATTEMPTS` to 1 made two of them fail
(`keep/store-retry-red-attempt-removed-2026-12-17.log`),
and restoring it passed
(`keep/store-retry-green-2026-12-17.log` and `keep/three-files-green-2026-12-17.log`).

What this does not prove:
no whole-suite run and no real loaded host was used after the changes;
the three files alone passed at `CPUQuota=200%` (`keep/three-files-green-2026-12-17.log`).
The one retry leaves a real start that meets two consecutive timeouts ending as it did before,
with the first timeout named on standard error.

## A leftover process-table assertion waited on reaping, issue 7047, 2026-12-18

The case that never names a real process the run left behind after it left the run's process tree,
though it works in the run folder,
failed once at 2026-12-18T16:21:07Z while about twenty runs were going,
with `AssertionError: expected ... to equal ''` from
`expect(await cgroupShownByMachine({ pid: left.pid }),).toBe('')` after `left.stop()`.

`waitForTheProcessToEnd` ends when `/proc/<pid>/stat` reports `Z` or `X`,
or the entry has gone,
which is the change of 2026-11-30 above.
A killed `sleep` that the user manager has not reaped yet is `Z` and still answers `/proc/<pid>/cgroup`.
The assertion left after that change still required the entry to have gone,
so it waited on the user manager's reaping.
Under load the manager can reap slower than the next read,
and then the case failed even though the process had ended.
The verdict of `workOutlivingTheTurnIn` itself was already taken from the stand-in process folder the case writes.

The reproduction ran the file under a parent that set `PR_SET_CHILD_SUBREAPER` and waited only for its direct child,
so the killed `sleep` was reparented to that parent and stayed unreaped:
red at 2026-12-18T16:34:49Z with the assertion above,
green after the mend at 2026-12-18T16:35:40Z.
No synthetic load was made.

The mend replaces that assertion with `statShownByMachine` for the same one process,
accepting `Z`,
`X`,
or an entry that has gone.
It reads only the process the test started,
not the reaping of the manager,
and `left.stop()` already waits for that same state.
The package's whole unit suite passed after the mend,
as did `lint:types` and `lint:oxlint`.
