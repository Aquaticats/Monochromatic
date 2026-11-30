# What a fresh commit service's first commit costs, against that same service's later commits

2026-11-30T12:59:39-05:00.

Status:
unapproved and non-final.
Written and measured by one agent round over issue 6438's entry 5,
which asks for two observations to be reproduced or closed with a reason.
Both are answered below:
the first commit is measured against the same service's later commits,
and the two markers are shown to be the design's own.
No sentence of `SPEC.md`,
no printed line and no exit status changes;
this record is the whole of the change beside its control.

## What disagrees with what

The brief and the code agree,
and every sentence it quotes stands where it says it does.
The **issue's** two bands do not survive this measurement,
and that is the first thing a reader needs:

- issue 6438's entry 5,
  in the words this round's brief copies from it,
  "the first commit of a fresh service took 283 to 1,829 ms where later commits take 40 to 70 ms",
  is refused as an effect of the service being fresh.
  Measured here,
  a fresh service's first commit is **0.98 times** the median of its own later commits,
  with the per-round ratios running **0.25 to 5.33 times**,
  which is the range the control arm itself spans between two of its own commits in one round.
  The single large value is the fixture's first commit **ever**,
  and the phase that spent it is the landing's index update,
  not the service.
- "later commits take 40 to 70 ms" is not reproducible at all here either:
  the smallest later commit of the twenty measured took **121 ms**,
  and the service's own `landing_ms` alone ran **119 to 2,021 ms**.
  The issue's bands come from a machine and a repository shape that this record does not claim,
  and nothing here was measured on it.

## What it answers, and with what

Two records the wrapper and the service already write,
joined on the request identity,
so no figure is a stopwatch over a person's command:

- the wrapper's line in `<common Git directory>/monochromatic-git-policy-cli-commit-timing.jsonl`,
  one per wrapped commit,
  read here for `totalMs`,
  `prepareMs`,
  `submitMs`,
  `reachMs`,
  `connectTries`,
  `startWaitMs`,
  `answerWaitMs`,
  `gateMs`,
  `handoffMs` and `otherMs`
  (`src/native/commit/commit_timing_record_line.rs`);
- the service's `answered` line for the same request,
  read here for `read_ms`,
  `queued_ms`,
  `settle_ms`,
  `lock_wait_ms` and its parts,
  `lock_stage_kind`,
  `lock_hold_ms`,
  `reads_ms`,
  `objects_ms`,
  `journal_ms`,
  `ref_ms`,
  `index_update_ms`,
  `landing_ms`,
  `answer_ms`,
  `total_ms`,
  the nine named reads and the syncs
  (`src/native/service/service_timing_answered_line.rs`,
  and the shape the two sides agree on in `src/native/service/service_timing_records.rs`).

The two figures a report of this kind quotes are the whole request the service answered (`total_ms`) and the service's own work on it (`landing_ms`),
which is what issue 6438's entry 5 compares.

## The fixture and the service

Measured by the control `the_first_commit_of_a_fresh_service_is_measured_against_the_later_commits_of_that_service`,
of the module `fresh_service_commit_timing_measurement` in the binary target
(`src/native/binary/binary_fresh_service_commit_timing_measurement_tests.rs`),
which is the whole method and the only thing a reader needs to repeat it.

- The fixture is the binary target's own:
  `fixture("fresh-service-timing")`,
  a `bin/git` hard link to the built executable and a `HOME` of the fixture's own,
  and a repository made by `base_repository`,
  with three files and the base commit it makes.
- Every service it runs is the fixture's own,
  started by `src/native/binary/binary_support_fixture_service.rs`'s `serve`
  at its own socket under a runtime directory of the fixture's,
  with its standard error copied to `service.log` by the fixture.
  This account's user manager starts none:
  the fixture has no manager,
  and the commit client is handed no bus address.
- The policy `security/forbidden-strings` is named in the repository's   `monochromatic-git-policy-cli.config.jsonc`,
  so the compiled rules the first scan needs are part of the measurement,
  as `doc/planning/cli-git-commit-latency-under-many-agents.md` describes them
  ("the compiled rules written and flushed inside the commit that first needs them",
  `:1604`).
- The service records its own start:
  `started release=… protocol=… pid=… instance=…` before `ready`,
  and `exiting reason=… uptime_ms=…` at its end
  (`src/native/service/service_timing_life_lines.rs`).

## The arms

One round is one fresh service:
it is started,
it lands its commits,
it is stopped,
and the next round starts a new one over the same repository and the same fixture home.

- The **first arm** is the round's first commit,
  which is the first commit of that service.
- The **control arm** is the two commits that follow it in the same round,
  by the same service,
  over the same repository,
  under whatever load the host had at that minute.
- Two runs of the control were taken,
  each of five rounds of three commits:
  fifteen commits per run,
  thirty in all,
  so the first arm was measured ten times and the control arm twenty.
- The arms alternate by construction:
  every round takes first,
  then control,
  then control,
  so a load that changes between rounds moves both arms of the round together.

The host while they ran,
from the ledger's own `/proc` lines:
load average 82 to 164 on 6 CPUs,
and `/proc/pressure/io` reporting `full` at 21 to 65 percent over ten seconds.
No load was generated by this round,
and every run went in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=24G`,
`CPUQuota=600%`,
`TasksMax=2048` and `IOWeight=1`.

## The figures

The whole request the service answered (`total_ms`),
first arm against the control of its own round:

- run A,
  rounds 1 to 5:
  first 6251,
  308,
  501,
  1163,
  330 ms;
  control median 1172.5,
  823.5,
  460,
  896,
  832.5 ms.
- run B,
  rounds 1 to 5:
  first 342,
  703,
  272,
  107,
  128 ms;
  control median 202,
  299.5,
  431,
  422.5,
  149 ms.
- pooled:
  first arm median **336 ms** (107 to 6251 ms),
  control arm median **325.5 ms** (121 to 2033 ms).

The service's own landing (`landing_ms`),
the same rounds:

- run A:
  first 6127,
  302,
  497,
  1139,
  322 ms;
  control median 1160,
  789,
  445,
  882,
  818.5 ms.
- run B:
  first 308,
  700,
  270,
  105,
  126 ms;
  control median 197.5,
  296.5,
  421.5,
  407,
  147 ms.

## The ratio, its range, and what the range means

Ten rounds,
each the first commit of a fresh service against the median of that service's own later commits:

- the whole request:
  **0.25,
  0.37,
  0.40,
  0.63,
  0.86,
  1.09,
  1.30,
  1.69,
  2.35,
  5.33 times**,
  median **0.98 times**;
- the service's own landing:
  **0.26,
  0.38,
  0.39,
  0.64,
  0.86,
  1.12,
  1.29,
  1.56,
  2.36,
  5.28 times**,
  median **0.99 times**.

The control's own spread is the same size as that range,
and it is measured,
not assumed:

- inside one round,
  the two control commits differ by 6.52,
  5.72,
  6.08,
  1.86 and 1.96 times in run A,
  and by 1.15,
  1.30,
  2.09,
  2.48 and 1.46 times in run B;
- across all twenty,
  the control arm spans 121 to 2033 ms,
  which is 17 times.

A ratio whose arms differ by less than the control differs from itself is no effect.
Here the ratio straddles one,
its median is 0.98,
and its extremes fall inside what one unchanged arm does from one commit to the next:
**a fresh service's first commit is not slower than that service's later commits in any way this
measurement can resolve.**

## What carries the difference, with the lines that decide it

The one large ratio is worth splitting,
because it is the fixture's first commit **ever** and not a fresh service's:
run A's first round took 6251 ms where its control took 1172.5,
and its landing was 6127 ms of which `index_update_ms` was 5878 and `reads_ms` 155.
The same arm in run B took 342 ms with `index_update_ms` 244,
eighteen times faster on the same tree and the same code.
So the 5.33 is this host's disk inside the landing's index update:

- `index_update_ms` runs 89 to 5878 ms across the thirty commits and is the largest phase of
  every one of them (`service_timing_records.rs`,
  `LandTiming::index_update`);
- the nine named reads and the other phases stay under 160 ms in every arm.

Three things a first commit could carry are measured apart from it,
and two of them are the service's own,
bounded and stated by the design:

- **The program's own start.**
  The service writes `started` and then `ready`;
  the gap between them is 34,
  0,
  1,
  1 and 1 ms in run A and 68,
  0,
  1,
  0 and 3 ms in run B.
  It is not in either request record,
  because the fixture starts the service before the command runs.
- **The unit and the manager's start of it** is **not measured here at all**,
  and see "What was not measured".
- **The wrapper's own steps around the first answer** carry nothing of their own:
  `connectTries` is 1 in all thirty commits,
  `refusedConnects` 0,
  `startWaitMs` 0,
  `reachMs` 0 to 5,
  and `answerWaitMs` is within 3 ms of the service's own `total_ms` in all thirty commits,
  so the wrapper adds no wait of its own around the answer.
- **The cold work of the first landing** is one thing and one line:
  the first commit of a service stages the index lock's marker itself,
  which the service records as `lock_stage_kind=cold`
  (`src/native/landing/service_index_lock_with_a_wait.rs:102`),
  and every later commit of that service places a marker made ahead and records `pre`
  (`src/native/landing/service_index_lock_with_a_wait.rs:81`).
  That is **cold in 10 of 10 first arms and pre in 20 of 20 control arms**,
  and it is why the first arm's `syncs` names one more sync than a later one:
  `lock-marker` in 10 of 10 first arms and in none of the 20 control arms,
  seven queued syncs against six.
  What it costs on the commit's path is `lock_stage_ms`:
  **4,
  0,
  0,
  1,
  0 ms** in run A and **1,
  0,
  0,
  0,
  0 ms** in run B,
  and the design says why it is that small
  ("The flush of the marker kept nothing a commit needs on the drive:",
  `src/native/landing/service_index_prestage.rs:7`).

## The two markers

They are the two files a landing makes ahead of the batches that follow it:

- **What they are.**
  A file beside the repository's index,
  named for the index lock with the staging infix,
  the writing process and its PID namespace,
  the batch,
  and a token no other attempt has:
  `index.lock.cli-git-marker-<pid>.<pid namespace>-<batch>-<uuid>`
  (`staged_path_for` and `STAGED_INFIX`,
  `src/native/landing/service_index_staging.rs:36`
  and `:56`).
  The writer holds it open,
  so it is the lock's own inode once it is placed.
- **Where they stand.**
  In the Git directory that holds the live index,
  so a worktree with an index of its own has the two of its own service.
  The control saw exactly two after every landing of every round,
  which is the bound the code states:
  "Two files at most exist for the service,"
  (`src/native/landing/service_index_prestage.rs:22`),
  and `MARKERS_MADE_AHEAD`;
- **Who makes them.**
  The landing that takes the index lock for batch `n` starts the markers of
  batches `n + 1` and `n + 2` while it moves the branch
  (`src/native/landing/service_land_take_index_lock.rs:131` and `:132`),
  on the service's blocking pool,
  with the flush handed to the background (`start` in   `src/native/landing/service_index_prestage.rs`).
- **Who removes them.**
  Four ways.
  The control shows the service's own end and the next acquisition after a kill;
  the placing is visible in the later commits' `lock_stage_kind=pre`,
  which says one made ahead was placed rather than staged.
  1.  the landing that places one as the lock renames it onto `index.lock`
     (`place_lock`,
      `src/native/landing/service_index_placement.rs:326`,
     reached by `wait_and_place` in `src/native/landing/service_index_attempts.rs:170`)
     and removes it when the lock is released,
     which `SPEC.md` states as "A lock the holder owns is removed by the release after the index is installed,";
  2.  a batch that passes a marker,
      or a marker of another index,
      is let go and its file removed
     (`let_go_of_unused` and `take` in `src/native/landing/service_index_prestage.rs`);
  3.  the service's own end removes what it made,
     whichever way the serve loop ends:
     `PrestageGuard`'s drop runs `discard()`
     (`src/native/service/service_server.rs:301`),
     and a service ended by a signal removes them in its shutdown after a stop
     (`src/native/service/service_server_shutdown_after_a_stop.rs:94`,
     which `SPEC.md` "Removing the lock and what is made durable" requires:
     "They are removed when the service ends,
      whichever way its loop ends:",
      `SPEC.md:20722`);
  4.  a service killed outright leaves them,
      and the **next acquisition of the index lock**      removes them:
      `remove_dead_staging` is called by both lock paths
     (`src/native/landing/service_index_lock_without_a_wait.rs:123`,
     `src/native/landing/service_index_lock_with_a_wait.rs:136`),
     and it judges each file by the holder its own marker text names,
     never by its name alone (`staging_is_dead`,
     `src/native/landing/service_index_staging.rs`,
      and `SPEC.md:20727` on).

What the control showed,
and what it proves:

- two markers stood after every landing of every round,
  never more;
- **none** stood after a service the control ended,
  and the service's log says how each ended:
  `exiting reason=signal-15 uptime_ms=…`,
  which is the fixture's own stop,
  at the path the design gives;
- the two a **killed** service left (`SIGKILL`,
  so no line of its own) stood for as long as nothing   ran,
  and the very next landing of the restarted service removed both and left its own two.
  The `started` and `ready` lines of the log show the new service was a new process,
  and the markers' names show the new ones name it.

So the observation in issue 6438's entry 5 is answered:
**a marker standing after a commit is the design**,
not litter.
It stands until the batch it was made for places it,
until the service ends,
or until three hours of idleness end the service (`IDLE_EXIT`,
`src/native/service/service_server_batch_and_idle_limits.rs:88`),
and after a crash it stands until the next landing that takes the index lock.
The code does exactly what the design says,
in every one of those four ways,
so there is no defect here and no red control to record.

## Is the first commit a defect, or the service's own cost?

It is the service's own cost,
and a small one.

- The only work the first commit of a fresh service does that a later commit of the same service
  does not is to stage the lock's marker itself,
  which the service records as `lock_stage_kind=cold` and bounds on the commit's path at
  `lock_stage_ms` of 0 to 4 ms in these thirty commits.
  `SPEC.md:20752` says the same:
  "The file the first commit of a service needs is made by that commit,
  because the service learns the index only from a request."
- Everything else that a first commit could be blamed for is the same work every commit pays:
  the landing's index update and reads,
  which carry the host's disk in full.

What a person waits for,
either way:

- on the first commit of a fresh service:
  the manager's start of the unit and the program
  (the manager's part is not measured here;
  the program's own `started` to `ready` was 0 to 68 ms),
  then the cold marker's making,
  at most 4 ms,
  then exactly the landing a later commit waits for;
- on any later commit of the same service:
  no marker making at all,
  because it places one the previous landing already made and flushed,
  and then the same landing.
- Both wait for the host's disk,
  which is what `index_update_ms` states,
  and which no change to the service's freshness touches.

## What was not measured

- **The unit and the user manager's own start of it.**
  A fixture has no manager and starts its service process itself,
  and the wrapper's `startWaitMs` is 0 in all thirty commits for that reason.
  A person's first commit waits for the manager to load and start the unit,
  and this record says nothing about that wait.
  What the fixture itself spent before the command ran,
  per round:
  254,
  21,
  26,
  19,
  8 ms in run A and 563,
  7,
  23,
  8,
  11 ms in run B.
  That is a program's exec of a debug binary and a socket bind,
  not a unit's start.
- **A repository of a person's size.**
  The fixture's repository holds four files and its commits change one of them,
  so `prepareMs` is 172 to 494 ms here and a real checkout's is not.
  The ratio is between arms of one fixture,
  and nothing here sizes a real commit.
- **A warm `HOME` across a release change**,
  and any cache invalidation other than a fresh home's.
  Both runs start from a fixture home with no compiled rules,
  which is the cold case   `doc/planning/cli-git-commit-latency-under-many-agents.md:1604` describes.
- **Any machine but this one**,
  under this load,
  on this disk.
- **The service's start with the source,
  the log and the worktree of a real repository**,
  which is the fixture's shape and not a person's.

## How this was checked

- Two runs of the control,
  both green,
  each `1 passed; 0 failed` under   `native:test:binary:host`:
  the first ended by 2026-11-30T12:45:21-05:00 and the second by 2026-11-30T12:57:11-05:00,
  each a time the clock read as that run finished.
  Every figure above is copied from the ledger the control writes for its own run,
  so a reader who runs the control reads the same lines.
- Earlier drafts of the control failed before any figure was quoted,
  each for the control's own reason and each fixed:
  a configuration written in a shape the schema refuses;
  a commit run under the shared 600-second backstop,
  which no commit can run under because its work happens in the service;
  and one green run whose captured standard output was cut short,
  which is why the control writes its ledger to a file before it prints it.
- `mise run //package/git-policy/cli:native:check` and
  `mise run //package/git-policy/cli:native:clippy` over the new file and the module line it adds,
  the control's module run again beside them,
  and the whole `source_guard` module,
  which reads the release tree for the patterns no module test sees.
  The results are in the round's report,
  which is not this record;
  what matters here is that the control itself is green on the tree this record's figures came from.

## What is open

- The manager's own start of the unit,
  the one part of a first commit a person's machine pays that   this fixture cannot,
  is measured by nobody.
  A measurement of it needs a machine with a user manager,
  which this round may not touch.
- A repository of a person's size would say whether the ratio holds when `prepareMs` and
  `index_update_ms` are seconds each.
  This record's arms are a four-file repository's.
