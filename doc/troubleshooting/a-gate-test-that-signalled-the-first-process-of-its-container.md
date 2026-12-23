# A gate control that signalled the first process of its own container

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/process/member_signalled_through_its_pidfd.rs` is now `package/starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/member_signalled_through_its_pidfd.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-09 in `b5e650de3c`.

Unapproved and non-final:
the owner declares completion.
Written on 2026-12-04 by the round for the gate of `0.6.1-alpha.61`
and its `worktree_clone_forced_removal` control,
over one rented machine and the gate's own test image.

## Symptom

The gate after `0.6.1-alpha.61` ran on its tag,
inside the gate's own container,
and ended red and incomplete:

```text
Cancelling due to signal: 4 tests still running
FAIL [0.012s] (10047/13770) ... worktree_clone_forced_removal::the_stops_the_act_makes::tests::a_task_the_stage_could_not_pin_stops_the_removal
  the refusal says 1:unproven: ... and these did not end: 1:survived.
SIGTERM [0.015s] ... the_stops_the_act_makes::tests::a_stop_that_is_refused_ends_the_units_tasks_and_says_which_happened
SIGTERM [0.015s] ... the_stops_the_act_makes::tests::a_stopped_unit_files_one_entry_whose_fields_are_the_lines
SIGTERM [3.252s] ... the_detached_child::tests::the_command_answers_at_the_bound_when_the_child_says_nothing
warning: 3720/13770 tests were not run due to signal
```

Two facts in those lines disagree with the control's own words:
the stage answered `1:survived` where the control expected `1:unproven`,
and the test runner took a `SIGTERM` in the same second,
which is the only thing that makes nextest print `Cancelling due to signal`.
The control named this machine's first process,
and the process it named was the run's own container.

## The container the suite runs in

Measured on the round's own machine,
inside the image the gate's own task had just built,
started with the bounds the rented gate gives the suite
(`--rm --init --network=none` and the gate's memory,
CPU,
process and disk bounds):

```text
$ podman inspect --format '{{.Config.User}}' localhost/git-policy-native-test:development
1000:1000
$ podman inspect --format '{{json .Config.Cmd}}' localhost/git-policy-native-test:development
["cargo","nextest","run","--offline","--locked","--features","test-only-switches","--all-targets","--no-fail-fast","--success-output=final"]
$ podman run --rm --init ... sh -c 'id; cat /proc/1/comm; for one in /proc/[0-9]*; do ...; done'
uid=1000(ubuntu) gid=1000(1000) groups=1000(1000)
podman-init
1 0 podman-init
2 1 sh
```

So in that container:

- the image's own `USER 1000:1000` is what the container runs as,
  and the suite is not root;
- `--init` puts the engine's own init program at the first process,
  `/run/podman-init`,
  and the image's command is its direct child;
- the same container started **without** `--init` has the command itself as the first process
  (`/proc/1/comm` answered `sh`,
  and `$$` was `1` with parent `0`),
  so a signal to the first process then lands on the suite directly.

The first process is therefore a process **of the suite's own account**,
which is what a person's machine never has:
there the first process belongs to another account,
and `pidfd_send_signal(2)` to it answers `EPERM` for an ordinary user,
though `pidfd_open(2)` on it gives that user a descriptor.

## What a signal to that first process does

Measured in the same container,
with a `sh` whose `TERM` trap logs the receipt,
a `sleep` started below it,
and the signal sent by a grandchild so the sender's own end cannot explain anything:

```text
the first process: podman-init
this shell is 2, its parent is 1, its group is 2
a grandchild of the first process: 6, its group is 2
  the direct child of the first process received the SIGTERM
four seconds after the SIGTERM to the first process:
  the grandchild survived
  the first process is still in the table
  this shell still lives, so it read the signal through its own trap and went on
```

and with `SIGKILL` instead of `SIGTERM`:

```text
four seconds after the SIGKILL to the first process:
  the runner survived
  the first process is still in the table
```

So the init program forwards the signal it takes to its **direct child**,
which in the gate's container is `cargo nextest run`,
and it does not end itself:
its own status shows `SigCgt: 0000000000000000` and a blocked mask of `fffffffc3ffbfa07`,
and a first process of a PID namespace ignores the signals whose disposition is the default
(`pid_namespaces(7)`,
"Only signals for which the init process has established a signal handler can be sent to it by
other members of the PID namespace").
That is why the stage's own answer was `survived`:
it sent `SIGTERM`,
then `SIGKILL`,
and neither ended the process it had pinned.

## Root cause

The control was written against a privilege the run happens to have:

```rust
// the first process of the machine, which this account may not pin from an unprivileged run
let first: u64 = match read_process_record(Path::new("/proc"), 1) { ... };
```

On a person's machine that sentence is wrong in its words and right in its effect:
the stage's `pidfd_open` gives a descriptor,
so the stage pins the first process,
and the kernel answers `EPERM` to the stage's `pidfd_send_signal`,
which the stage reports as `unproven` with nothing delivered
(`a_refusal_means` in `package/git-policy/cli/src/native/process/member_signalled_through_its_pidfd.rs`).
In the gate's container it is false twice over:
the first process belongs to the suite's own account,
and the container's first process is the program that started the whole suite.
The stage then did exactly what it is built to do
(`blocker_end.rs`,
`end_the_blockers`):
it pinned the number and its start time through `pidfd_open(2)`,
sent `SIGTERM` through `pidfd_send_signal(2)`,
the engine's init forwarded it to `cargo nextest run`,
and nextest cancelled the run,
ending three more tests with `SIGTERM` and leaving 3,720 unrun.

No release code sent a signal to a process it had not pinned:
the pin is the descriptor,
and the descriptor named the first process.
What went wrong is that a control named a process **it did not start**.

## The mend

`the_stops_the_act_makes_tests.rs`:

- the task the stage is handed is a child of the control's own,
  started with `spawn_owned_quiet` and in a process group of its own,
  so a wrong signal can reach only that child and cannot end the runner;
- the state the control is about,
  `unproven`,
  is stated by the control itself through
  `crate::process::member_signalled_through_its_pidfd::refuse_the_next_descriptors(1)`,
  which is the crate's existing control for "no descriptor may be made",
  because a limit that refused `pidfd_open` would refuse the `/proc` reads too;
- the process table is read before and after the stop:
  this process and every process below it,
  this machine's first process,
  and the runner that started this process,
  and the test is green only when nothing changed.

The control is red without the stated refusal,
which was committed first:
in the gate's own container it failed as

```text
the refusal says 878:unproven: ... and these did not end: 878:survived.
Summary [41.065s] 357 tests run: 356 passed, 1 failed, 13553 skipped
```

with the three tests that a signal once ended passing beside it.

## What a round that follows should know

- A control that needs "a process this run may not pin" states the refusal itself.
  Never name this machine's first process,
  and never name a number the run did not get back from its own `spawn`.
- `native:test:container --test-filter <name>` runs the gate's own suite container on the gate's image
  with only the tests a name filter matches,
  and is the cheapest way to see a control in the container.
  `native:rented:gate` has no filter option;
  a round that wants the gate's **own** bounds for a filtered run starts the container from the package's own modules
  (`gate_bounds_for_this_run` and `container_bounds_of` in
  `package/git-policy/cli.container-tests/src/remote_prepare_gate_images_bounds.rs`),
  as this round's one-off program did.
- On a rootful engine the rented gate's suite carries `--security-opt apparmor=unconfined`
  (`package/git-policy/cli.container-tests/src/remote_verdict_program_bounds.rs`,
  `container_bounds_of`),
  and `bin/test-native-container.ts` carries the seccomp profile only.
  A filtered run through `native:test:container` on a rented machine therefore refuses a control that starts its own
  user namespace
  (`blocker_end::tests::a_request_ends_a_locked_namespaces_tasks` and its sibling answered
  `unshare answered open refused for /proc/<pid>/ns/mnt with errno 2`),
  and a run with the gate's own bounds runs both green.
  That difference is the engine's profile,
  not the control's.
