# The two storage sweeps arm their fault on the start the command makes

Status:
unapproved and non-final.
This page is a round's report,
not a decision,
and the owner declares completion.

The subject:
`fault_trace::a_disk_that_fills_during_a_commit_leaves_a_recoverable_repository` and
`fault_trace::storage_that_fails_during_a_commit_leaves_a_recoverable_repository`
(`package/git-policy/cli/src/native/binary/binary_fault_trace_tests.rs`)
armed their injected fault on a service the fixture started in front of the commit,
while the process that writes a commit is the service the commit starts itself.
Both controls now arm their fault there,
and each case checks the arrangement it needs,
with the limit that check has.

Everything below rests on real invocations on one rented machine of prefix `dc-`,
whose logs are the round's kept files.
The machine is destroyed,
and the last section says what was not run.

## The state on `main`

The round's worktree was made from `main`'s tip `78df2dfa70`
(committed 2026-12-06T05:56:42-05:00),
and that tree is what the first rented calls pushed.

Both controls call one sweep:

- `fault_trace::a_disk_that_fills_during_a_commit_leaves_a_recoverable_repository`,
  `package/git-policy/cli/src/native/binary/binary_fault_trace_tests.rs:631`;
- `fault_trace::storage_that_fails_during_a_commit_leaves_a_recoverable_repository`,
  the same file,
  `:645`.

Their sweep is `sweep_service` (`:495`),
with `STORAGE_CALLS`,
`Effect::Fail("ENOSPC")` and `Effect::Fail("EIO")`,
`When::FromNth`,
`follow = true`
and `recovers_any_way`.

`service_case` (`:408`) set a launch for the fixture at `:416` to `:425`:
its `prefix` is the tracer,
and `may_fail_to_start` is true.
The launch's only reader was the fixture's own start of a service,
`package/git-policy/cli/src/native/binary/binary_support_fixture_services_of_the_worktrees.rs`:
`serve` at `:88` reads the launch at `:109` to `:113`,
and its `prefix` at `:120`.

Since `d2457a556a` (2026-12-04T19:43:49-05:00,
merged as `b959010279`),
a commit that finds nothing at its worktree's address starts the service itself
(`package/git-policy/cli/src/native/service/service_server_start_by_the_wrapper.rs:103`,
`start`),
with the program the command was run as
(`service/service_host_of_a_worktree.rs:130`).

### What both controls showed on `main`

- `fault_trace::a_disk_that_fills_during_a_commit_leaves_a_recoverable_repository`:
  passed,
  `PASS [  47.630s] (1/1)`,
  `Summary [  47.631s] 1 test run: 1 passed, 1548 skipped`,
  kept as `02-rented-full-disk-control-on-mains-tip-78df2dfa70.log`.
- `fault_trace::storage_that_fails_during_a_commit_leaves_a_recoverable_repository`:
  passed,
  `PASS [  48.818s] (1/1)`,
  `Summary [  48.820s] 1 test run: 1 passed, 1548 skipped`,
  kept as `03-rented-io-error-control-on-mains-arrangement-with-the-probe-of-step-2.log`.

So the red this round was sent for is no longer red on `main`.
It was the fixture's stop,
`wait_until_nothing_listens` in `binary_support_fixture_service_readiness.rs`,
and the merge `5f6f1e7ed5` (2026-12-06T05:52:52-05:00) put `end_what_answers` in its place,
which asks whatever answers at the worktree's address to retire.
The four kept logs the brief quotes are from 2026-12-05,
before that merge.
A green control is not yet a control that measures what it claims,
which is the next section.

## What each case measured, before the mend

For forty-six cases of the io-error sweep on `main`'s arrangement,
an uncommitted print inside `service_case` reported,
per case:
the commit's exit status,
whether the trace showed the injection,
the distinct process numbers the trace names,
the process number the fixture recorded for the service it started,
and whether the fixture's own log or the service the commit started wrote the line
`answered request=` for that case's repository.
The print was removed before the round's first commit;
its source is `PROBE-binary_fault_trace_tests.rs` in the round's kept files,
and its whole output is `04-rented-io-error-control-on-mains-arrangement-with-the-probe-uncaptured.log`,
with the per-case rows tabulated in `step-2-the-forty-six-cases-of-the-io-error-sweep-on-mains-arrangement.md`.

What the 46 cases showed:

- **25 cases**:
  the fixture's own service answered the commit,
  so the fault was armed on the process that wrote it.
- **3 cases** (`write-1`,
  `write-4`,
  `write-5`):
  the fixture's own log held no answer,
  the service the commit started did,
  and each commit landed (`exit=Some(0)`).
  Those three cases armed the fault on a process the commit does not write through:
  their commits landed through a service the injection never touched,
  while the trace's injection fell on the fixture's own service.
- **18 cases**:
  the probe's read named neither service,
  and 5 of those commit landed.
  The read races the service's own log line,
  so nothing there settles which service answered,
  and this page claims nothing about them.
- Every case's fault took effect in the trace (`injected=true` in all 46),
  which is why the sweep's own `found.reached` assertion was satisfied while three cases' commits came
  from a process the fault never reached.

Three cases' lines,
one for each:

```text
PROBE io-error-write-4 exit=Some(0) injected=true trace-pids=["47071", "47095", "47101", "47107", "47099", "47097", "47103"] fixture-started=[47062] answered-by-the-fixture=false command-logs=1 answered-by-the-command=true
PROBE io-error-write-6 exit=Some(1) injected=true trace-pids=["47064", "47116", "47151", "47124", "47122", "47252", "47260"] fixture-started=[47050] answered-by-the-fixture=false command-logs=0 answered-by-the-command=false
PROBE io-error-write-26 exit=Some(0) injected=true trace-pids=["49922", "49956", "49964", "49968", "49960", "50096", "50108", "49966", "50115", "50123", "50094", "50120", "50132", "50082", "50134", "50135", "50133", "50140", "50138", "50150", "50167", "50160", "50166", "50159", "50174", "50170", "50169", "50164", "50163", "50173", "50172", "49963", "50182", "50183", "50200", "50214"] fixture-started=[49911] answered-by-the-fixture=true command-logs=0 answered-by-the-command=false
```

The process number the fixture recorded is its tracer's,
which is why it appears in no trace:
the fixture started `strace` and `strace` started the service.

## What changed, and why

No release file changed,
and no switch in release code was added.
The mend is test support and test sources,
and it uses a seam this program already has:
where this session has a manager,
a command asks it for the service's start
(`service_server_start_through_the_manager.rs`,
`manager_of_this_session` and `bus_is_ours`).

- `ServiceLaunch` (`binary_support_resource_limits.rs`) gains `the_command_starts_it`:
  a fixture told so starts no service for that worktree.
- `FixtureService` (`binary_support_fixture_service.rs`) remembers those worktrees,
  and `stop_all` (`binary_support_fixture_services_of_the_worktrees.rs`) now ends whatever answers
  at the address of a worktree it started a service for and of one it did not.
  `serve` records such a worktree and starts nothing.
- `binary_fault_run_a_stand_in_for_the_manager.rs` writes the fixture's own `systemd-run`:
  the probe the wrapper asks first names `/bin/true` and nothing else,
  and exits 0,
  and the start the wrapper asks for runs the tracer's own words in front of the service,
  so the service the manager is asked for is the traced one.
  The same file gives the command a bus address inside the fixture's runtime directory,
  which is the one fact that makes that stand-in this session's manager.
- `binary_fault_trace_tests.rs` gives `sweep_service` the arrangement
  (`WhichService::TheFixturesOwn` or `WhichService::TheCommandsOwn`),
  counts a sweep's calls through the same arrangement its cases run,
  and runs the two storage sweeps as `TheCommandsOwn`.
  The kill sweeps keep `TheFixturesOwn`,
  unchanged.

Each storage case now asserts its arrangement:
the fixture started no service for this commit,
and the trace holds a call.
The second assertion's limit stands beside it:
a start the wrapper made outside the manager that bound the address before the traced one would
leave a call in the trace as well,
so the assertion names the arrangement and not every way round it.

Every assertion the two controls had is kept:
each case's commit ends within its bound and says why when it fails (`check_limited_run`),
each case's repository recovers (`recovers_any_way`),
at least one case reached its fault (`found.reached`),
and every listed call is made (`require_every_listed_call_is_made`).
`SWEEP_WIDTH` is still 6
(`binary_fault_run_a_sweep_of_fault_cases.rs`:
`pub(super) const SWEEP_WIDTH: usize = 6;`),
and the sweep's budget is still `POSITIONS_PER_SWEEP: usize = 48`.
The seventy seconds each control spends is the sweep's own work and was not shortened.

## The checks, each with its exit status

The `check`,
the `clippy` and the two test targets ran on the rented machine of prefix `dc-`,
and each log says which tip it was taken at.
The format check,
the repository linter and the render ran on this workstation,
because none of them builds the crate.
The mend's own tip is `98b2780ba6`,
merged with `main`'s `7d814cab96` as `f5595c93e0`,
and the last commit is `e1c3ea8bc5`,
a second merge of `main` as `159f8526df` and one doc-comment line break.
`main` moved 13 files between the two merges,
none of them under `package/git-policy/cli/`,
so the runs before the second merge read the same crate files as the runs after it.

Every status below is the log's own:
the rented driver prints `ERROR task failed` and the task's end when an action fails,
and a green action ends with its `cargo` line's `Finished` and,
for a test action,
nextest's `Summary` line.
No status here is a shell pipeline's `$?`,
which reports the last program of the pipe and not the task.

- `check`,
  exit 0,
  `05-rented-check-on-the-tip-f5595c93e0.log`,
  whose `cargo` line compiled the crate and the fuzz sidecar;
- `clippy` on all targets,
  exit 0,
  no warning and no error line,
  `06-rented-clippy-on-the-tip-f5595c93e0.log`;
- the full-disk control alone,
  `PASS [  54.128s] (1/1)`,
  `Summary [  54.129s] 1 test run: 1 passed, 1548 skipped`,
  `07-rented-full-disk-control-alone-on-the-tip-f5595c93e0.log`;
- the io-error control alone,
  `PASS [  62.766s] (1/1)`,
  `Summary [  62.768s] 1 test run: 1 passed (1 slow), 1548 skipped`,
  `08-rented-io-error-control-alone-on-the-tip-f5595c93e0.log`;
- the whole `fault_trace` module,
  `Summary [  85.668s] 60 tests run: 60 passed, 1489 skipped`,
  with a `PASS` line for each of the two controls,
  `09-rented-fault-trace-module-on-the-tip-f5595c93e0.log`;
- the `fault_limits` module,
  `Summary [  24.628s] 17 tests run: 16 passed, 1 failed, 1532 skipped`,
  `10-rented-fault-limits-module-on-the-tip-f5595c93e0.log`,
  whose one failure is `main`'s and is named below;
- the `fixture_guard` module (the fixture and its services),
  `Summary [   2.836s] 16 tests run: 16 passed, 1533 skipped`,
  `12-rented-fixture-guard-module-on-the-tip-f5595c93e0.log`;
- the `fault_run_guard` module (the file beside the stand-in's),
  `Summary [   1.863s] 2 tests run: 2 passed, 1547 skipped`,
  `13-rented-fault-run-guard-module-on-the-tip-f5595c93e0.log`;
- the `service` module (the wrapper's own start),
  `Summary [   8.215s] 35 tests run: 35 passed, 1514 skipped`,
  `15-rented-service-module-on-the-tip-f5595c93e0.log`;
- the whole `source_guard` module,
  `Summary [  27.100s] 271 tests run: 271 passed, 12361 skipped`,
  `14-rented-whole-source-guard-module-on-the-tip-f5595c93e0.log`;
- the whole `source_guard` module after the second merge,
  `Summary [  26.956s] 271 tests run: 271 passed, 12361 skipped`,
  `19-rented-whole-source-guard-module-on-the-merged-tip-159f8526df.log`;
- the `fault_trace` module after that merge,
  `Summary [  87.435s] 60 tests run: 60 passed (1 slow), 1489 skipped`,
  `20-rented-fault-trace-module-on-the-merged-tip-159f8526df.log`;
- `check` after that merge,
  exit 0,
  `21-rented-check-on-the-merged-tip-159f8526df.log`;
- `clippy` after that merge,
  exit 0,
  no warning and no error line,
  `22-rented-clippy-on-the-merged-tip-159f8526df.log`;
- the format check after that merge,
  exit 0,
  no file to rewrite,
  `23-format-check-on-the-merged-tip-159f8526df.log`;
- the `fault_trace` module at the last commit,
  `Summary [  87.161s] 60 tests run: 60 passed, 1489 skipped`,
  whose sources-changed line names `binary_fault_trace_tests.rs`,
  `24-rented-fault-trace-module-on-the-final-tip-e1c3ea8bc5.log`,
  with `PASS [  58.168s] (58/60)` for the full-disk control,
  and `PASS [  51.849s] (60/60)` for the io-error one;
- the whole `source_guard` module at the last commit,
  `Summary [  27.716s] 271 tests run: 271 passed, 12361 skipped`,
  `25-rented-whole-source-guard-module-on-the-final-tip-e1c3ea8bc5.log`;
- `check` at the last commit,
  exit 0,
  `26-rented-check-on-the-final-tip-e1c3ea8bc5.log`;
- `clippy` at the last commit,
  exit 0,
  `27-rented-clippy-on-the-final-tip-e1c3ea8bc5.log`;
- the package's format check at the last commit,
  `cargo fmt --check`,
  exit 0,
  which printed no file to rewrite,
  `28-format-check-on-the-final-tip-e1c3ea8bc5.log`.

One run of this round matched no test and is kept for that reason:
`11-rented-fixture-module-on-the-tip-f5595c93e0.log` says
`Starting 0 tests` and `Summary [   0.002s] 0 tests run: 0 passed, 1549 skipped`,
because the module of `binary_fixture_tests.rs` is `fixture_guard` and not `fixture`.
A filter that matches nothing ends green and says nothing,
so it is named here rather than counted.

The one failure in `10-rented-fault-limits-module-on-the-tip-f5595c93e0.log` is
`fault_limits::a_service_program_that_cannot_load_is_named_with_the_program_and_the_limit`,
at `binary_fault_limits_tests.rs:1897`:
its words are `a service whose program cannot load cannot have landed a commit`,
and the commit landed through the service the command started itself.
The assertion came with `fdecbd65e3` (2026-11-30T11:31:18-05:00),
before `d2457a556a` (merged as `b959010279`) made every command start its own service,
so it is a control of `main`'s that this round does not own and did not touch.

## The two planted faults, and what they show

Both were uncommitted edits on the tip `f5595c93e0`,
each undone from a copy kept in the round's files,
and neither is a commit.

- **The start the commit makes runs untraced.**
  `the_commit_of_a_case` stopped giving the command its manager's bus address,
  so the wrapper started the service itself,
  and no tracer ran.
  The control failed by name:
  `FAIL [   0.776s] (1/1) fault_trace::a_disk_that_fills_during_a_commit_leaves_a_recoverable_repository`,
  `test result: FAILED. 0 passed; 1 failed`,
  with the counting run's own assertion at `binary_fault_trace_tests.rs:583`:
  `the counting commit's trace holds no write at all: Err(Os { code: 2, kind: NotFound, message: "No such file or directory" })`,
  kept as `16-rented-full-disk-control-RED-under-the-planted-untraced-start.log`.
- **The stale arrangement.**
  `a_fixture_whose_service_is_started_by` gave `TheCommandsOwn` the fixture's own launch again,
  which is `main`'s arrangement.
  The control failed by name:
  `FAIL [  22.847s] (1/1) fault_trace::storage_that_fails_during_a_commit_leaves_a_recoverable_repository`,
  `test result: FAILED. 0 passed; 1 failed`,
  and each case's own new assertion said it at `binary_fault_trace_tests.rs:538`:
  `io-error-write-5: the fixture started the service [166447] of this commit, so the fault was armed on a process the commit does not write through`,
  kept as `17-rented-io-error-control-RED-under-the-planted-stale-arrangement.log`.

Both files were restored from their copies,
and `git diff` against `f5595c93e0` was empty afterwards.

## What this round did not do, and the choices it made

Not done:
- no whole run of the executable's target and no whole run of the library;
  the modules named above are what ran,
  and the two green control logs alone were taken at `f5595c93e0`.
  The last commit's `fault_trace` module run is where they are green together;
- no review by another vendor read this page or the diff.
  A review by another model read the change through this round's advisor tool,
  and its findings are folded into this page.
  That is a second pass and not an independent review;
- the `fault_limits` module's one failure is left as `main` has it;
- nobody builds the tree this page's commit makes;
- the repository's linter was run by path on every changed file at the merged tip.
  The page has no finding.
  Each of the six Rust files holds the crate's folder rule,
  whose 38 findings sit on `use` lines `main` holds,
  and the dylint rule that cannot compile here.
  No finding of either sits on a line this round added
  (`lint-at-the-merged-tip/` in the round's kept files);
- the page renders with `pandoc --from=gfm --to=html --wrap=none`
  and holds no backtick outside its code and pre elements.

Chosen,
where the brief did not decide:
- the stand-in manager is written by the fixture and spoken to over a bus address nothing listens at,
  rather than a switch in release code being added.
  The other way,
  a `test-only-switches` variable naming a program for the start,
  would add a read to the release's own start and would be a design change this round was told not to make.
- the two storage sweeps assert their arrangement per case,
  which the brief did not ask for.
  The alternative was to leave the arrangement unasserted,
  which is how it went stale unnoticed from 2026-12-04 to this round.
- the `fixture_guard`,
  `fault_run_guard` and `service` modules were run because the fixture's stop,
  the fixture's service and the wrapper's start are what the changed test support stands on.

Lines added and removed,
counted by `git diff --numstat` on the mend's commit `98b2780ba6`,
in two totals because the package's budget exempts test files only.
Outside test files,
in the four test-support files:
`+188 -17`,
of which `binary_fault_run_a_stand_in_for_the_manager.rs` `+102 -5`,
`binary_support_fixture_services_of_the_worktrees.rs` `+68 -12`,
`binary_support_resource_limits.rs` `+10`
and `binary_support_fixture_service.rs` `+8`.
In test files:
`+154 -35`,
of which the controls' own `binary_fault_trace_tests.rs` `+151 -34`
and `binary_tests.rs` `+3 -1`.

## The rented machine

One machine of prefix `dc-` was made,
prepared and used for every call above.
`mise run //package/git-policy/cli:native:rented:destroy -- dc-r1` reported it destroyed,
and nothing of it left
(`29-rented-destroy-of-dc-r1.log`),
and the listing of that prefix afterwards reads no machine of it
(`30-listing-of-machines-of-the-rounds-prefix-after-the-destroy.txt`).
No label of it,
no address and no identifier of it is in any file this round committed;
the branch scan reads `666 added lines, 1 new file name, 54 commit message lines` and
`nothing of a refusing class` (`31-branch-scan-at-the-final-tip-e1c3ea8bc5.log`).

## Issue 6386's state

Issue 6386 is open and held:
"Review and merge the Git wrapper commit service that needs no service manager (held)".
Its rebuild is on `main` since `b959010279`,
and the promise that rebuild makes is that a full or a failing disk leaves a recoverable repository
while no manager is needed.
This round advances the state in which that promise is measured:
the two controls that hold it now arm their fault on the service the command starts,
and each case checks that the fixture did not start one and that the tracer ran,
where before three of forty-six cases measured a process the commit did not use.
No closing line is written for any issue.
