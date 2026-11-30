# The subagent driver's suite failed on a busy host, and its waits were why

The agent that built the overdue-agent watch reported two failed runs of the suite in
`package/pi-shared/subagent-driver` while the host's load average was 106,
with waits of 60 s,
and called them
"the known contention behaviour".
No failing test name or output was kept,
and a later run on the same branch passed.
This record enumerates every wait the suite had,
the failures that a capped processor reproduced on
2026-11-09T05:20:00-05:00 and later,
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
  which was
  60 s:
  the same 60 s as the run's own wall clock.
  On a host slow enough to delay start-up and one event,
  the
  run reached its wall clock first and the line could no longer be written.
- The run's `--wall-seconds` was 60 by default,
  1 s for the two tests whose subject is the wall clock,
  and 4 s
  for the stalled delivery.
  The 4 s one asked a delivery to happen before a wall clock that start-up alone can
  spend.
- `--idle-seconds` was 0.2 s by default and 60 s in the tests that keep the run alive while a test acts;
  the
  60 s idle sat under a 60 s wall clock,
  so neither could be trusted to outlast the other.
- `stopBounded` waits 120 s for the driver to leave after a SIGKILL,
  and the driver ran under
  `execFile`'s own 180 s timeout:
  both are safety nets that no working test reaches.

### `src/connection-to-pi.unit.test.ts`

- `GRACE_MILLISECONDS` (1.5 s) bounded each of the four stages of ending Pi:
  its input closing,
  one signal,
  the last signal,
  and the copy of its standard error.
  A starved host delays Pi's own exit,
  and the test then
  saw a signalled end where it expected `code: 0`.
- `ANSWER_MILLISECONDS` (10 s) bounded an answer that must arrive.
- `SHORT_ANSWER_MILLISECONDS` (50 ms) bounded an answer that must not arrive,
  next to a stand-in that leaves
  1 s after starting;
  the test then asserted Pi had not left yet,
  which is two timers racing.
- `REPORT_DEADLINE_MILLISECONDS` (10 s) bounded a report or a log line the connection writes as the event
  arrives.

### `src/record-of-pi-run.unit.test.ts`

- `FEED_FAILURE_DEADLINE_MILLISECONDS` (5 s) bounded the feed's open failing,
  which is an in-process file
  open in a folder that is not there.

### `src/run-command.unit.test.ts`

- A 100 ms bound kills `sleep 30`,
  and the test asserts only that the whole call took less than 30 s,
  so no
  host schedule can decide it.
  Nothing here needed a change.

## What was measured: a capped processor reproduced these failures

Every command ran in its own `systemd-run --user --scope` with `CPUQuota`,
`MemoryMax`,
`TasksMax` and
`IOWeight=10`;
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
`an inbox entry that is a named pipe is set aside
instead of waiting for a writer` failed with `spawn mkfifo EAGAIN`,
which is the host refusing a fork,
and
the same cap did not reproduce it later.

## Cause and fix

- **A run's wall clock and a test's wait were the same 60 s.**
  The driver counts the wall clock from before
  Pi starts,
  so start-up is inside it;
  a test that waited 60 s for an event was racing the limit that ends
  the run.
  The runs a test ends itself now allow 300 s,
  and a wait for a line ends as soon as the driver has
  ended,
  throwing the lines the file did carry instead of a bare "never showed".
  Removal check:
  with 60 s
  restored and the abort assertion put back,
  the driver's whole file failed at `CPUQuota=15%` with
  `expected [ 'get_session_stats' ] to include 'abort'` (27.3 s) and,
  at 25 percent,
  with the same assertion
  (18.1 s).
  Not claimed:
  that 300 s is enough for every host,
  only that it is far above the events a test
  waits for and that a run which truly hangs still ends either at that bound or at the test's own outer
  deadline.
- **A stalled delivery was asserted through a wall clock shorter than start-up.**
  The event that matters is
  the bound the watch asks for when it delivers,
  which is no more than what the run has left.
  A new test in
  `src/watch-pi-run.unit.test.ts` hands `watchUntilEnded` a connection that stalls for exactly the bound it
  was given and a real feed and inbox,
  so the claim is measured with no process starting.
  Removal check:
  the
  delivery bound restored to `COMMAND_ANSWER_MILLISECONDS` fails it with
  `expected 30000 to be at most 600`.
  Not claimed:
  that the removed end-to-end test covered the claim
  elsewhere,
  only that the claim is now measured at the seam and the failure paths around it (a refused
  message,
  an unreadable entry,
  a named pipe) stay covered end to end.
- **A run whose wall clock ended before Pi's first event was asked to abort.**
  The teardown aborts only a Pi
  the record holds at work,
  and the wall-clock test could not know Pi had started a turn inside a 1 s limit
  on a slow host.
  The abort is now asserted on a run the test ends with its stop file after the feed has
  shown Pi's work (`a message dropped between agent_end and agent_settled goes as a steer`),
  where nothing
  depends on a clock.
  The wall-clock test asserts what a run over its wall clock always ends with:
  the wall
  clock reason and a recorded Pi exit.
  Not claimed:
  that the composition of the two is the same single test.
- **A recovering retry was written after the settle it answers.**
  The record takes an error as the run's own
  only when Pi settles on it,
  so a settle between the error and the retry leaves the failure standing until
  the retry's reply clears it,
  and a watch that looks in that gap ends the run.
  A probe that feeds the record
  in that order,
  with the retry two looks later,
  ends `model-error` every time.
  The stand-in's recovering
  retry now answers the error inside the same burst,
  and the post-settle clearing stays covered by
  `the record of a run`,
  "a later reply that succeeded clears a model error Pi settled on".
  Not claimed:
  that
  real Pi never settles before an automatic retry;
  no evidence either way was gathered.
- **Pi's leaving got 1.5 s per stage.**
  The tests about Pi leaving on its own terms now leave the bound the
  driver ships (5 s);
  the 1.5 s bound stays only where the stage bound is the subject (a Pi that ignores its
  input closing or its first signal,
  and a standard-error copy that never finishes).
  Not claimed:
  a
  reproduced failure.
  The stand-in left within either bound at every cap tried,
  including 10 percent of one
  processor,
  so this raise is the driver's own shipped bound applied to the tests,
  not a measured defect.
- **An answer that must arrive and a report the connection makes had 10 s.**
  Both are now 60 s;
  they cost
  nothing unless the connection itself is broken.
  No failure was reproduced for either.
- **The feed's open failure had 5 s.**
  It is an in-process open;
  the wait is now 60 s and names what never
  appeared.
  No failure was reproduced for it.
- **A killed driver reported a null exit status.**
  `exitOf` now names the signal in the text a failing test
  prints,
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
(`keep/unit-suite-at-tip.log` in
`/home/user/temp/agent/review-of-the-temporary-folder-a-run-gives-pi-2026-11-19/`;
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
it is `leaves a session alone that Pi reports and this run did not make`
in `src/drive-pi-subagent.unit.test.ts`.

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
twice at the branch's tip and twice with `src/supervise-pi-run.ts` put back to `main` in a scratch copy
of the package:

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

The test did not reproduce in the four runs above,
nor in the review's nine runs outside the suite.
The one failing run was inside the suite,
and what is recorded here is that the same test can fail there while passing alone,
which is the contention this record names rather than a defect a run can be pointed at yet.
A suite run that fails on this test alone is this record's subject,
and a suite run that fails on it should keep the failing run's feed and stand-in log before anything
is concluded.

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
  and `arms an OAuth credential Pi own schema names, a shell value with a comment after it, and a key that begins with a
  slash`,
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
on `secret-values-of-this-machine.unit.test.ts`
with the same message as above,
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
and `createIdentityFile`
bound every tool call through `runCommand`
(`package/env-local-json/core/src/fixture.ts`),
and on 2026-11-27 that bound was 2,000 ms.
The round that merged as `25dec7b462`
measured it on a host with four other Pi runs and two other Claude runs,
where the slowest whole `createSopsFixture` call took 18.7 ms,
and its own report found the bound failing
when that fixture ran inside this suite:
at `CPUQuota=400%`
four `sops --encrypt` calls failed with
`did not complete within 2000 ms`,
while the same suite at 700 percent passed every file that loaded.
The bound is a guard against a tool that never closes its output,
and a call that was merely slow under a small cap was failed by it.

### What the two caps measured on 2026-11-27

One run of `mise run //package/pi-shared/subagent-driver:test:unit` was made at
each cap,
with the fixture's deadline lifted to 600,000 ms by a `NODE_OPTIONS` loader that
rewrote the module as it loaded:
the shipped default was never edited,
and no call was cut short.
Every call inside both runs recorded its own wall-clock duration.
The other-run counts come from
`ps -eo args | grep 'drive-pi-subagent.ts --run-folder='`,
which matches its own `grep` process
(a probe at 2026-11-27T19:33:31-05:00 counted 31 that way and 30 with
`[d]rive-pi-subagent`),
so the figures below already have that one taken off.

- At `CPUQuota=400%`,
  between 2026-11-27T19:16:30-05:00 and 2026-11-27T19:19:03-05:00:
  36 calls,
  median 104.2 ms,
  slowest 4597.5 ms,
  which is a `sops --encrypt` call and one of the 36 that the 2,000 ms bound
  would have failed;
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

`FIXTURE_COMMAND_TIMEOUT_MS` is 15,000 ms.
It is 3.3 times the slowest call measured under the 400 percent cap
and 29 times the slowest under 1000 percent,
it is 5.9 times the 2,564 ms stall a 4 KiB write-and-sync probe saw on
2026-11-17,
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

The whole suite was then run once more at `CPUQuota=400%` with the shipped
default in place and no loader:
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
the `test:unit` template in the root `mise.toml`
runs every `*.unit.test.ts` through `runTestFiles`,
whose `fileWorkerPlan` sets the worker count to
`Math.min(availableParallelism(), fileCount)`.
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
a fallback for the hierarchy where `cpu.max` is absent (the root of
`/sys/fs/cgroup` on this host has none),
another for cgroup v1 hosts and containers,
a floor of one worker,
and more wall-clock time for a suite that finished in about 150 s at 32
workers while most of its files wait on processes rather than burn processors.
This round changes nothing there;
the choice is the owner's.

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

## A wall clock sized from another run's moment, seen in the suite on 2026-11-16 and measured on 2026-11-29

Unapproved and non-final:
a Pi run of 2026-11-29 measured this case and changed two of the file's controls.
The owner declares completion.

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
and every run of the suite since 2026-11-26 has met the measured one.
Both shapes are one thing:
a clock that has to outlast a wait this host gives.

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
The case sizes it from another run's moment 5,
and the two runs are two draws of one number this host gives.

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

A round is one sizing run and the runs the control bounds from that one draw.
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

### What changed

- `WALL_CLOCK_ROOM_SHARE` is 3.
  A clock is therefore four times the moment it was sized from,
  where it was 0.5,
  so a clock covered a share up to 1.5.
  The shares measured here reach 1.56,
  and one draw lost.
  Both controls that size a clock from a moment use it,
  because one draw cost each of them the state it is about.
- The run of this case waits out `idleSeconds: 0`,
  the window the run that sized its clock waits out,
  so the two moments are one moment and this run carries no wait the other did not.
  The file's 0.2 s window is not the driver's own default,
  which is `0`,
  and `README.md` says of it "It is optional and defaults to `0`".
- A clock that ends the run before its `waiting` line now fails with the clock,
  the moment that sized it,
  the room it left,
  and the feed's whole record,
  so the next reader reads a sizing that lost rather than a bare `undefined`.

The way not taken is to keep the room at half again and to size the clock from the slower of two sizing runs.
It costs another driver run in every round of the file,
about 1.5 s at the ordinary cap and about 4 s at `CPUQuota=25%`,
and it states no share that it covers.

The way measured out of the running was to size the clock from the run the control bounds,
stopped at its own wait,
so both moments are one shape.
Those draws are no steadier:
1028 and 876 ms against 1022 and 897 ms for the sizing run of the same rounds.

### What this does not prove

- Four times a single draw is an engineering bound from these rounds,
  not a demonstrated worst case.
  A host that serves a draw more than four times slower than the one that sized its clock still loses it.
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
- Two planted rounds at `CPUQuota=1000%`,
  1200 ms and 2400 ms before the bounded run's stand-in only,
  lost the line at the room of half again and at twice the moment.
  The first of them had its `state` at 3142 ms under a clock of 3129 ms.
  At that moment the host's load average was 137 to 152,
  and every draw of that minute was stretched,
  so the plant could not be separated from the load it was measured under,
  and this record draws no conclusion from those four runs.

## Limits of this record

- The failing test name from the original report was never kept,
  so this record cannot say which of the two
  60 s waits failed then.
  It reproduces that shape at 25 percent instead.
- At `CPUQuota=15%` with the host's load average near 80,
  one whole run of the driver's file took 470 s and
  lost twelve tests to an absent `summary.json` (read as `driver-failed`),
  while the same cap at load near 30
  took 276.7 s and passed everything.
  The harness logged
  `logger internal error: file sink (entry 3) verification had not answered within 5000ms`,
  so that run
  measured the test harness being starved,
  not the driver.
- The driver answers the first prompt within `COMMAND_ANSWER_MILLISECONDS` (30 s),
  a shipped limit whose
  comment cites four real runs on an unloaded host.
  A real run on a host at load 100 could exceed it and
  report `prompt-rejected` for a prompt Pi accepted.
  That limit is shipped behaviour with no measurement of
  its own here,
  so it is not changed;
  the tests only stop depending on it.
