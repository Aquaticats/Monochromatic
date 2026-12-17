# A git wrapper fault control met a commit service that had only listened, and the service ended with status 4

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/binary/binary_fault_limits_tests.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_fault_limits_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/binary/binary_fixture_tests.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_fixture_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/binary/binary_support_fixture_service_start.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_fixture_service_start.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/binary/binary_support_fixture_services_of_the_worktrees.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_fixture_services_of_the_worktrees.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/binary/binary_support_resource_limits.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_resource_limits.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/foundation/blocking_job.rs` is now `package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/blocking_job.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-08 in `0836a9c7b9`.
`package/git-policy/cli/src/native/service/service_runtime_build_report.rs` is now `package/git-policy/cli/src/the_background_commit_helper/what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends/service_runtime_build_report.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.
`package/git-policy/cli/src/native/service/service_server_accept_connections_as_tasks.rs` is now `package/git-policy/cli/src/what_happens_when_you_type_a_command/running_the_background_commit_service_and_the_work_after_each_commit/service_server_accept_connections_as_tasks.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.
`package/git-policy/cli/src/native/service/service_server_after_commit_work_start.rs` is now `package/git-policy/cli/src/what_happens_when_you_type_a_command/running_the_background_commit_service_and_the_work_after_each_commit/service_server_after_commit_work_start.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.

`fault_limits::a_commit_service_at_its_process_limit_fails_plainly_and_serves_again_when_it_is_raised`
in `package/git-policy/cli/src/native/binary/binary_fault_limits_tests.rs`
failed once in a container gate of the repository-lint branch at `d75d5a2d91` (2026-11-07),
with a service that could not start its work thread,
and passed on a rerun.
The gate's own recheck could not settle it:
0 of 60 services lowered after the start ended early,
at full CPU and at a 15% quota.
This record is the measurement that was missing,
made on 2026-11-30 against this worktree's build of release `0.6.1-alpha.58`.

## Symptom

The control's failure carried a service log whose last line was the service's own end:

```text
cannot start the thread for the after-commit work: Resource temporarily unavailable (os error 11)
```

and the next commit found no service at the worktree's socket.
The line is the one that build wrote,
kept in the handover commit `300a76fb61` of 2026-11-07.
The same window says different words today,
because the start path changed:
the runtime is built where the acceptor is started,
so a refused thread there reads

```text
cannot start the acceptor of connections: this process has no worker thread to run it on, so it ends here and the manager starts it again. the runtime was built as the current-thread runtime, because not one worker fitted under this process's thread and address-space limits in 30 ms.
```

Both lines are one ending:
a service that goes on without a task it cannot serve without would answer no one,
so it ends with status 4 and the manager starts it again
(`EXIT_NO_WORKER` in `package/git-policy/cli/src/native/service/service_runtime_build_report.rs:47`,
`no_worker_words` at `:162`).

## Root cause

The failure is the fixture's,
not the product's,
and it sits in the order of two facts:

1. `FixtureService::serve` started the service and waited for the socket to be *listening*
   (`package/git-policy/cli/src/native/binary/binary_support_fixture_services_of_the_worktrees.rs`,
   the readiness poll before commit `35b326eaaf`).
   The kernel accepts a connection as soon as the socket is bound,
   so a connection proved the bind and nothing else.
2. The control lowered the service's `RLIMIT_NPROC` soft limit to 1 immediately after the start returned
   (`LimitKind::Processes.lift_for`,
   `package/git-policy/cli/src/native/binary/binary_support_resource_limits.rs:87`,
   through `prlimit`).
   Every thread and process the service starts from that moment is refused with `EAGAIN`,
   because `RLIMIT_NPROC` counts every process of the account.

The service's start after the bind is where it builds its runtime and starts the tasks it cannot serve without
(`start_what_the_service_cannot_serve_without`,
`package/git-policy/cli/src/native/service/service_runtime_build_report.rs:132`;
`start_acceptor_or_exit`,
`package/git-policy/cli/src/native/service/service_server_accept_connections_as_tasks.rs:58`;
`start_the_after_commit_work_or_exit`,
`package/git-policy/cli/src/native/service/service_server_after_commit_work_start.rs:61`).
A limit that lands in that stretch therefore ends the service with status 4 by design.

The fixture keeps the service it started and never starts one again for a worktree it recorded
(`forget_ended` is called only by `restart_ended_services`,
`package/git-policy/cli/src/native/binary/binary_support_fixture_service_start.rs:180`),
so the ending shows as the *next* commit finding no service,
which is what the control's failure said.

An earlier reading of this failure was wrong and is named here so it is not re-derived:
the gate's recheck concluded that the window was closed once the fixture required a greeting
(commit `35b326eaaf`),
and no control held the fixture to that requirement.
Measured on 2026-11-30,
a start that counts a listener again fails the process-limit control in two runs of two,
so the requirement is the whole difference and it needed a control.

## Verification

Version under test:
this worktree's build of release `0.6.1-alpha.58`,
the package's `native_binary` test binary at
`/home/user/.cargo/build/toolchain/nightly-2026-11-30/13/3350922af26178/debug/build/monochromatic-git-policy-cli/39464679e0cc3db2/out/native_binary-39464679e0cc3db2`.

Every run in section `Verification` is one process of that binary in its own scope,
whose values are stated with each catalog:

```sh
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  -p MemoryMax=6G -p CPUQuota=300% -p TasksMax=512 -p IOWeight=1 -p RuntimeMaxSec=900 -- \
  <that binary> --exact \
  fault_limits::a_commit_service_at_its_process_limit_fails_plainly_and_serves_again_when_it_is_raised \
  --nocapture --test-threads 1
```

The starved arm is the same command with `-p CPUQuota=25% -p RuntimeMaxSec=1800`,
and the stand-in's arm is `--exact fixture_guard::the_fixture_hands_back_a_service_only_after_it_has_greeted`.
The runs through the package's tasks used
`mise run //package/git-policy/cli:native:test:binary:host -- <filter>` in scopes of
`MemoryMax=16G -p CPUQuota=600% -p TasksMax=1024 -p IOWeight=1`.

The plant for the failing catalog was the readiness check of 2026-11-07 put back in that one file:
`while !service_is_serving(&address)` became a poll that counted `Reaches::Ours` from `reach`,
which the kernel answers as soon as the socket is bound.

Patterns that fail,
with the plant in place (`CPUQuota=300%`:
the process-limit control failed in 2 runs of 2 before the controls in section `Verification` existed and in 1 run of 1 after,
and the stand-in's control failed in 1 run of 1 in 10.70 s):

```text
the service logged (822 bytes kept):
monochromatic-git-policy-cli-service: started release="0.6.1-alpha.58" protocol=12 pid=113219 instance=... at_ms=...
monochromatic-git-policy-cli-service: ready at_ms=...
monochromatic-git-policy-cli-service: cannot start the acceptor of connections: this process has no worker thread to run it on, so it ends here and the manager starts it again. the runtime was built as the current-thread runtime, because not one worker fitted under this process's thread and address-space limits in 30 ms. ...
```

and the control's own failure,
at the line that requires the further commit to land:

```text
nproc-service: a further commit must land, exit Some(1): monochromatic-git-policy-cli: Waiting for the commit service of this worktree... nothing has answered at .../56adf1a44ff5a412ad880428e8fb6d46.sock yet (and no service manager can be asked to start it); this wait ends as soon as it answers.
The commit service did not start, so this commit was not made: ...
```

Patterns that pass,
with the fixture as it stands:
the family's own threaded run landed it in 20.820 s at `CPUQuota=600%` (16 of 16 tests of the module),
and two runs of the control alone in the starved scope
(`CPUQuota=25%`) took 18.44 s and 17.99 s:

```text
the service logged:
monochromatic-git-policy-cli-service: the instance of a Git directory could not be looked at: the system refused a thread for a blocking step, and the pool had already queued that step before it asked for one, so the step may still run later; ...
monochromatic-git-policy-cli-service: answered request="d3841196-..." branch="refs/heads/main" outcome=landed ... repository=".../native-binary-2733283-0-nproc-service/repo" ...
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1407 filtered out; finished in 18.44s
```

The refused step is a *value* in this build (`BlockingJobError::MayStillRunAfterItsThreadWasRefused`,
`package/git-policy/cli/src/native/foundation/blocking_job.rs`),
so the limit fails the commit and leaves the service running,
which is what the control claims.

## The control that now holds the order

`the_fixture_hands_back_a_service_only_after_it_has_greeted`
(`package/git-policy/cli/src/native/binary/binary_fixture_tests.rs`)
starts the fixture in front of a stand-in service that binds its socket,
waits `THE_STAND_IN_LISTENS_BEFORE_IT_GREETS` (1,500 ms),
writes a file,
and only then answers connections with `encode_service`'s own `Welcome` line.
The control requires that file to exist when `serve` returns:

- with the readiness that counts a listener,
  the start returns while the stand-in is still inside that wait,
  so the file is not there and the control fails;
- with the greeting required,
  the start cannot return before the stand-in greets,
  so the file is always there.

The file is written before the greeting on purpose:
a start that waited for the greeting finds it written whatever the host's timing does,
and a start that did not wait finds it missing.

The stand-in is `/usr/bin/python3`,
which this host has and the gate's image installs
(`package/git-policy/cli/native-test-base.Containerfile` names `python` in its pacman list);
it is a stand-in written for the control and not a capture of the service,
and the one line it writes to a client is the product's own,
built by `encode_service` from `ServiceMessage::Welcome`.

## What does not work

Waiting for the service to be *quiet* instead of requiring an order,
which is what the fixture's own patience does for a service that shows no sign of work
(`SERVICE_QUIET_WINDOW`).
A quiet service is a guess about a host,
and on 2026-11-07 the host was quiet and the service was still starting.

Restarting an ended service inside the fixture's start,
which production's manager does at the next connection.
It would hide this defect:
the next commit would land through a *fresh* service with no limit,
so the control would keep passing while its claim (the next commit lands through the same service) was false.

Running the control many times to find the failure.
The gate's recheck ran 60 and saw none,
and this record reproduces it in two runs by planting the order instead.

## What is not claimed

- The latency of the window in the 2026-11-07 build is not measured:
  that build's start began its work threads with `std::thread::Builder::spawn`
  (`start_thread_or_exit` in that build's `service/service_server.rs`),
  which this build replaced with tasks of one runtime,
  so its timings are its own.
- The claim is not that a service can never end at a process limit.
  A service that ends is the manager's to start again,
  and this control's fixture does not start one again,
  so an ending shows as a commit that found no service.

## Upstream filing decision

Nothing to file.
The defect is in this repository's fixture,
and the tool whose behaviour matters (`RLIMIT_NPROC` refusing `clone` with `EAGAIN`) does what its manual says.
The five upstream constraints are therefore not walked further:
constraint 1 fails,
because the behaviour is this repository's own.
