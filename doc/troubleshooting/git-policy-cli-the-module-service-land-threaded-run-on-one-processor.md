# The module `landing::service_land` in a threaded run on one processor: the named control passed, and one of its neighbours did not

Unapproved and non-final:
the owner declares completion.

## What this page holds

A round was sent to check that
`landing::service_land::without_its_scratch_reference_tests::a_batch_that_will_not_land_says_nothing_about_a_commit_it_did_not_make`
passes in the module's threaded run because nothing beside it can change what it reads.
That control did pass,
in every shape run here.
The module's threaded run is nevertheless not green:
one control of `landing::service_land::hung_write_tests` failed in it,
and this page records what was measured,
what was read,
and what could not be attributed.

## The shapes, and what each answered

All on `main`'s tree at `896ee98b10`,
on a rented machine of `c3-16-flex`,
through the package's own tasks:

- `native:rented:test` with the filter `landing::service_land`,
  which is nextest and one process per test:
  `320 tests run: 320 passed, 12221 skipped`,
  exit 0.
  The named control is a PASS line of 7.160 s.
- a libtest run of the same module by `mvm exec`,
  pinned to one processor with `taskset --cpu-list 0` and given `-- --test-threads=8`,
  which is the shape of the 2026-12-06 red
  (`doc/troubleshooting/git-policy-cli-unit-test-watchdog-judges-progress.md` records that this
  module ran as threads of one `cargo test` process):
  `test result: FAILED. 319 passed; 1 failed; 0 ignored; 0 measured; 12221 filtered out; finished in 23.12s`.
  The named control passed here too,
  and the one failure is
  `landing::service_land::hung_write_tests::a_commit_queued_behind_a_branch_write_that_does_not_return_is_withdrawn_at_its_ceiling_naming_the_write`,
  panicking at `src/native/landing/service_land_hung_write_tests.rs:513:5` with `Err(MayNotHaveLanded)`.
- the same cap with only that one control:
  `ok. 1 passed; 0 failed; 12540 filtered out; finished in 4.62s`.
- the whole library through `native:rented:test` with no filter:
  `12480 tests run: 12480 passed (1 slow), 61 skipped`,
  exit 0,
  with both controls in section `The shapes, and what each answered` as PASS lines.

So the red exists only where the run's tests share one process and its processors,
and the whole library run,
which gives each test a process,
does not meet it.

## What the named control reads, and what it does not

`landing_state_carried_by_its_task::in_a_landing` gives it a landing state of its own,
`world()` gives it a fixture folder named for the process,
the number of that fixture call and the test
(`src/native/testing/disposable_test_folders.rs`),
and `world.context.git.real_git` names a stand-in Git written inside that folder.
The three process-wide facts its landing can still reach are the runtime's blocking pool
(through `service_index_prestage::start`,
whose answer for a pool with no free place is no marker made ahead and never a failure),
the background sync thread and its queue,
and the process's own threads and processors.
Eight tests beside it on one processor moved none of them far enough to change its answer.

## The failing control of the same module

The control whose subject is a commit queued behind a branch write that does not return failed at its assertion
`assert!(matches!(first_answer, Ok(Submitted::Landed { .. })), ...)` with the client's own `MayNotHaveLanded`,
which `src/native/service/service_client_send_and_wait.rs` answers when an earlier attempt delivered
the request whole and a later write is refused or too slow (`:249`),
or when a connection broke more than `RECONNECTS` times (`:243`).

The service of that control also wrote,
in the same run,
an answer of `outcome=failed:unavailable` for its first request,
and two admissions that could not be made:

```text
the request first could not be admitted to its group (the record of the landing thread cannot be written at <the fixture>/journal/busy/first.decision: No such file or directory (os error 2))
```

The folder `journal/busy` is removed and made in one place only,
`LandingBoard::new` at `src/native/service/service_busy.rs:283` and `:284`,
which `src/native/service/service_server.rs:196` calls once when a service starts,
and both of its answers are dropped (`let _removed`,
`let _made`).
A service whose record folder is not there answers every request `unavailable`,
and nothing says so when it starts.

What was not established:
why that folder was absent in that run.
The same control alone on the same cap makes the folder and passes.

## What was not changed, and why

Nothing.
The named control's red was not reproduced in three shapes,
so no control turns it red and there is no state to mend.
The failing neighbour is a separate incident,
and giving it a child of its own would make the module green on this cap
while hiding the record-folder state above;
that state is written here for the owner instead,
with the lines to open.
Mended on 2026-12-06:
`doc/troubleshooting/git-policy-cli-the-commit-services-record-folder-is-made-again-when-it-is-gone.md` holds that state's cause,
the service's repair and the controls that guard it.

The client's read of a signal,
which this page's red met,
is recorded in a page of its own:
`doc/troubleshooting/git-policy-cli-a-client-read-a-signal-as-the-services-close.md`.
The late stuck-write notice this page measured is mended and recorded in
`doc/troubleshooting/git-policy-cli-the-stuck-write-notice-rides-on-a-beat-that-outlives-it.md`.

## How to repeat it

Inside a machine that holds this worktree's tree and build folder,
with the environment the rented action sets
(`package/git-policy/cli.container-tests/src/remote_machine_script.rs`,
`action_script_of`):

```sh
# package/git-policy/cli: the module as threads of one process, on one processor
taskset --cpu-list 0 cargo test --locked --offline --features test-only-switches --lib --no-fail-fast landing::service_land -- --test-threads=8
```

The same module through the package's own task needs no cap and is green:
`pants --no-pantsd run //package/git-policy/cli:native.rented.test -- <the round's label> 'landing::service_land'`.
