# A client read a signal as the service's close, and gave up a commit that was still landing

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/foundation/blocking_jobs_within_the_budget.rs` is now `package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/blocking_jobs_within_the_budget.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-08 in `0836a9c7b9`.
`package/git-policy/cli/src/native/service/service_client_listen_and_ask_to_retire.rs` is now `package/git-policy/cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/service_client_listen_and_ask_to_retire.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.
`package/git-policy/cli/src/native/service/service_client_listen_and_ask_to_retire_tests.rs` is now `package/git-policy/cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/service_client_listen_and_ask_to_retire_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.
`package/git-policy/cli/src/native/service/service_step_instants.rs` is now `package/git-policy/cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/log_lines_of_the_commit_service/service_step_instants.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.
`package/git-policy/cli/src/native/service/service_step_instants_kept_while_the_process_runs.rs` is now `package/git-policy/cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/log_lines_of_the_commit_service/service_step_instants_kept_while_the_process_runs.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.

Unapproved and non-final:
the owner declares completion.

## What this page holds

In the capped threaded run of `landing::service_land` on one processor
(one processor shared by eight test threads),
the control `a_commit_queued_behind_a_branch_write_that_does_not_return_is_withdrawn_at_its_ceiling_naming_the_write`
failed in about half its runs,
with `Err(MayNotHaveLanded)` at one of its own timing assertions or
`Err(WithdrawalUnconfirmed)` at its second client's withdrawal.
The page of the record:
`doc/troubleshooting/git-policy-cli-the-module-service-land-threaded-run-on-one-processor.md`
recorded that red and could not name its cause:
the first request of that fixture was answered `failed:unavailable`,
`ref_ms` was four to five seconds,
`attempts` was 2 and `journal_ms` was 0.

This page records the measurement that named the cause on 2026-12-06,
the one line that was late,
and the mend.

## How it was measured

The service's own journal line is not a measurement a control can read:
it carries the writer's wall clock and no name the fixture can look up.
So each step of a request now records the instant it was reached in a ledger of the process,
under a scope that belongs to one fixture
(the socket its clients reach,
the journal its service keeps,
the board folder inside that journal,
the repository its requests name):

- `package/git-policy/cli/src/native/service/service_step_instants.rs`:
  `step`,
  `step_of`,
  `mark`,
  `mark_of`,
  `scope_of_address`,
  `note_a_close`;
- `package/git-policy/cli/src/native/service/service_step_instants_kept_while_the_process_runs.rs`:
  the list itself,
  capped at 16,384 entries,
  compiled into a test build alone.

A control of `hung_write_tests` prints the entries of its own scopes,
oldest first,
and the milliseconds since the first of them,
in the message of every assertion it can fail at.
A release build calls a function that records nothing and allocates nothing.

## The timeline of one red

From `c3-16-flex`,
one processor,
eight test threads,
fixture `service-hung-write-inside`
(the neighbour control,
whose body is the same shape):

```text
+       0.0ms native-unit-137656-151-service-hung-write-inside fixture/service-started
+       2.4ms journal                  service/serve-entered
+      10.1ms journal                  service/board-made
+      10.1ms journal                  service/acceptor-started
+      11.6ms native-unit-137656-151-service-hung-write-inside fixture/client-started
+      13.3ms s                        client/try-began
+      13.3ms s                        client/connected
+      13.4ms busy                     service/connection-taken
+      13.4ms busy                     service/welcome-sent
+      14.4ms s                        client/greeted
+      14.4ms s                        client/request-written only
+      14.5ms busy                     service/request-line-read
+      14.6ms busy                     service/request-decoded only
+      14.7ms busy                     service/group-began
+      74.4ms native-unit-137656-151-service-hung-write-inside fixture/write-entered
+    1016.1ms s                        client/inside-write-said only
+    2022.7ms s                        client/inside-write-said only
+    2355.7ms a-connection-that-ended  error/Interrupted Interrupted system call (os error 4)
+    4078.0ms a-connection-that-ended  error/Interrupted Interrupted system call (os error 4)
+    4078.0ms s                        client/closed only
+    4103.1ms s                        client/try-began
...
+    6908.4ms s                        client/closed only
+    6908.4ms s                        client/gave-up only
```

The connect is at 13.3 ms,
the greeting at 14.4 ms,
the request line is on the wire at 14.4 ms and read by the service at 14.5 ms,
and the landing takes the group at 14.7 ms:
**not one of those steps was late**.
What was late is the read that waited for the answer:
the kernel answered it `Interrupted system call (os error 4)` at 2355.7 ms,
and the client read that as the service having closed.

Every later line of the timeline follows from it:
the client sends the same request again (4103.1 ms),
each attempt ends the same way,
and after the client's fifth break it gives up with `MayNotHaveLanded`.
In the withdrawal's own log the same shape cost 1.3 ms:
the service read the withdrawal line at `+5005.2ms`,
and at `+5006.5ms` the withdrawing client had already ended it
(`client/decided-by-the-wait`),
because the signal had interrupted *its* read of the connection
and `service_client_withdraw_a_request.rs` answers it with "not known whether the commit was made".

## The other message that was late, and why

After the mend above,
the same control still failed in three of six runs of the same shape,
always at `the client was told while it waited` for its second client,
and the step ledger of one of them (`keep/rented-es-r1-attributed-threaded-run-3-2026-12-06T2142.log`)
holds the whole of it:

```text
+    2136.8ms s      client/request-written second
+    2138.2ms busy   service/request-decoded second
+    3139.9ms busy   service/note-asked second
+    4158.4ms busy   service/note-read-began second
+    4158.5ms busy   service/note-read-ended-with-words
+    5143.1ms busy   service/note-asked second
+    5145.2ms s      client/ceiling second
+    5145.2ms s      client/withdraw-began second
```

The message that was late is the note that says the landing is inside a write that is not ending.
Its beat asked for it at 3139.9 ms and waited `every` (`HEARTBEAT_EVERY`,
one second) for its answer,
as `write_until_answered_noting` does;
the read that answers it is a job of the blocking pool,
and its own line starts at 4158.4 ms,
one thousand and eighteen milliseconds later,
so the beat's second was spent eighteen milliseconds before the read began.
The words then waited for the next beat (5143.1 ms),
and the client's own two-second ceiling came first (5145.2 ms).

Why the read waited a second for a place:
`package/git-policy/cli/src/native/foundation/blocking_jobs_within_the_budget.rs`,
`decide_the_budget`,
bounds every blocking job of the process by `workers_for_this_process(host, limits)`,
and `HostResources::read` takes the CPUs from `std::thread::available_parallelism()`,
which follows the CPU affinity mask.
The capped run pins the whole module to one processor (`taskset --cpu-list 0`),
so the process has one worker and one place for blocking jobs,
and the eight services of the threaded run share it.

That is measured here and **not mended**:
the owner's ruling is a runtime "sized to budget" with one job limit for the process,
and the beat's one-second wait for its note is the writer's stated
rule ("the beat is written first because it is the proof of life").
The mend that follows from this
measurement is for the beat to write a note's answer when the answer arrives rather than requiring
it inside the beat that asked,
which changes the writer's order and deserves its own control.

## The cause, with its file and line

`package/git-policy/cli/src/native/service/service_client_listen_and_ask_to_retire.rs`,
`listen_within`,
as `main` held it at `1b44f1dc32`:

```rust
            Ok(bytes) if bytes.is_empty() => return Heard::Closed,
            Ok(bytes) => bytes.len(),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                return Heard::Silent;
            }
            Err(_) => return Heard::Closed,
```

Line 283 is the one:
`Err(_) => return Heard::Closed` reads every failure of the read but the silence bound
as the service having closed the connection,
and a signal delivered to the thread that waits in a read answers it `EINTR`
(`ErrorKind::Interrupted`).
Rust's standard library does not restart such a read.

Why a threaded run meets it and a single test does not:
the disposition of a signal belongs to the whole process,
`cargo test --lib` runs a module's tests as threads of one process,
and every thread a control leaves waiting in a read is a thread such a signal can reach.
The write of a request already knew this:
`write_within` looks at the clock again on `EINTR` in two places
("A signal that came first is not the end of the write,
so the loop looks at the clock again"),
in `service_client_listen_and_ask_to_retire_write_within.rs`,
which is the writing half of the same connection and which this round split out of that file.
The reading side was the one that did not.

## The mend

`listen_within` and `listen_one_line` now read the same line again,
under the same bound,
when the kernel answers `EINTR`:

```rust
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
                crate::service_step_instants::note_a_close(
                    format!("interrupted-and-read-again/{error}").as_str(),
                );
                continue;
            }
```

No bound was lengthened,
no retry was added as the mend,
and no control was made serial.

## The control that holds it

`package/git-policy/cli/src/native/service/service_client_listen_and_ask_to_retire_tests.rs`,
`a_read_a_signal_interrupts_is_read_again_and_is_not_a_close`:
a reader thread waits in the read of a connected pair,
this thread sends it one `SIGUSR1` with a handler that does not restart the read,
a line is written 100 ms later,
and the control holds that the reader hears that line as its message.
It runs in a child of its own (`run_the_body_in_a_child_of_its_own`),
because a signal's disposition belongs to the whole process.

Red by name before the mend,
from a failed assertion and not from a build:

```text
thread 'service::service_client_listen_and_ask_to_retire::tests::a_read_a_signal_interrupts_is_read_again_and_is_not_a_close' panicked at src/native/service/service_client_listen_and_ask_to_retire_tests.rs:403:13:
a line read after a signal is its message, not the service's close: the write of it answered Err(Os { code: 32, kind: BrokenPipe, message: "Broken pipe" })
```

and it passes after it.

## What was measured, arm by arm

The same capped threaded run,
on `c3-16-flex`,
one processor,
eight test threads:

- `main`'s tree at `babe33063e`,
  six runs:
  four failed (`Err(MayNotHaveLanded)` twice,
  `Err(WithdrawalUnconfirmed { blocker: None })` twice),
  two passed;
- this branch's tree,
  sixteen runs after the signal mend:
  four failed,
  twelve passed.

The logs are `keep/rented-es-r1-main-tip-babe33063e-threaded-run-*.log` and
`keep/rented-es-r1-mended-tip-threaded-run-*.log`,
`keep/rented-es-r1-note-step-threaded-run-*.log` and `keep/rented-es-r1-attributed-threaded-run-*.log`.
Every failure of both the before and the after arm is the assertion this page measures;
the failure is rarer after the mend and is not gone,
because the second cause above is still there.

## How to repeat it

Inside a machine that holds this worktree's tree and build folder,
with the environment the rented action sets
(`bin/native-rented-machine-command.ts`,
`actionScriptOf`):

```sh
# package/git-policy/cli: the module as threads of one process, on one processor
taskset --cpu-list 0 cargo test --locked --offline --features test-only-switches --lib --no-fail-fast landing::service_land -- --test-threads=8
```

A control alone on the same cap does not meet it,
which is why the arm that measures is the whole module's threaded run.
