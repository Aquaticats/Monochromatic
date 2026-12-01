# The capture that mixes one iteration's injection with a live member

Issue 6804's second round.
The failing run of 2026-12-01 that the round merged as `848139b739` left unexplained,
explained from the source of `main` and from four runs of that control's own stderr made by this round,
what was mended,
and what is still open.

Status:
**unapproved and non-final**.
Written by one Pi run,
branch
`fix/cargo-shadow-cli-issue-6804-the-quiescence-controls-capture-that-names-another-iterations-injection-is-explained`,
from `main` at `bf4c11e678`.
The owner declares completion.
Recorded 2026-12-01T09:55:43-05:00.

## The capture, and whether it can still happen

The kept run of 2026-12-01 met,
in the suite's line 969,
the control
`quiescence_failure_tests::a_failure_after_the_start_to_stop_inspect_or_empty_the_scope_is_not_quiescent`
and the state the merged round had measured,
but also,
in the look that follows the stop,
the kernel's `populated 1` line for the run's scope,
and,
in the same control,
the assertion that the scope the run returned from still listed a process.
That shape is the same on `main` and was on the kept run's tree.

What `848139b739` changed in this control is the arm without a fault,
not the arm that failed:

1. The arm without the fault waited,
   from that merge.
   The kept run's tree asserted one read
   (`git show 483083e2d6:src/quiescence_failure_tests.rs`,
   the same file on `main` before the merge):
   `"{fault:?}: the control's writer still runs after the run returned"`,
   at `:172` there and `:167` on the kept run's tree,
   which is the line the panic names.
   On `main` the same assertion is a bounded wait of `STATE_WAIT` (20 s)
   for the group to be absent or to list nothing
   (`src/quiescence_failure_tests.rs:318-327`).
   The panic's text exists nowhere on `main`.
   So the transient shape
   (a group whose last member left and which the manager has not collected yet)
   passes on `main`
   and failed there.
2. A wait of 20 s still fails where a member is alive
   (a member in an uninterruptible wait,
   a member the kernel reports after the run returned),
   and there the assertion is true of the state and says nothing about the cause.

What follows is about that second shape,
which is the shape the kept run's own stderr shows,
and about the words the assertion uses for it.

## How the three faults are armed, and what spends them

Each fault is one `Cell<bool>` in a thread-local
(`src/failpoints.rs:86`,
`:88`,
`:90`),
armed for this thread once
(`arm`,
`src/failpoints.rs:380`),
and spent by the first `Cell::take` of that thread
(`fires`,
`src/failpoints.rs:517`).
The thread is the one the run's own `output_within` call runs on,
and the program under the run is a child,
so nothing is per process and nothing is in a file:
an armed switch that this run never reaches stays armed for the next run of the same test thread
(`src/failpoints.rs:380-390`
and the file's own front page,
"on the thread that set them").

The order one iteration of the loop asks them
(`src/quiescence_failure_tests.rs:285-296`,
`:341`):

1. the arm without a fault
   (`:291-:327`):
   one run with nothing armed,
   so a switch of an earlier iteration that is still armed answers this run,
   and this control has no check that nothing was armed;
2. the fault arm
   (`:330-:400`):
   a second repository,
   `arm(fault)` at `:341`,
   the run at `:343`,
   and the switches read back at `:349`.

`output_within` runs the wrapper in this process,
so the stop and the look are this thread's:

- `Point::ContainmentStopError` is read at the head of `stop_reading`
  (`src/control_group_stop.rs:489`),
  and answers an error before `cgroup.kill` is written;
- `Point::ContainmentStopStuck` is read on the next line
  (`src/control_group_stop.rs:492`),
  and answers the report of a stop that killed nothing;
- `Point::ContainmentInspection` is read by `ControlGroup::members`
  (`src/control_group.rs:505`),
  which the stop calls from its signal pass
  (`src/control_group_stop.rs:373`
  and `:382`)
  and from the listing after its bound
  (`src/control_group_stop_listing.rs:180`).

The run's end asks the stop and then the look
(`src/bounded_run_end.rs:198`
and `:224`,
from `stop_everything`):
a stop error is printed as the "could not be shown empty" warning and returned as the refusal
(`src/bounded_run_containment.rs:507-517`),
and the look runs whatever that answer was,
so a member it reads is the member a stop that never wrote `cgroup.kill` left alive.

What one iteration leaves armed:

- an arm that is spent leaves the cell `false`;
- the fault arm's run is refused at the stop for both `ContainmentStopError`
  (the error is returned at once)
  and `ContainmentStopStuck`
  (the kill is never written,
  so `populated` stays `1`,
  and the listing is where `ContainmentInspection` would be spent);
  the look then reads the group again,
  and either fault leaves a live writer behind it;
- an arm that no step of that iteration reaches stays armed.
  In this control both arm runs end in a refusal and both read their own switch back,
  so no iteration leaves a switch armed,
  and `assert!(consumed, …)`
  (`src/quiescence_failure_tests.rs:372`)
  is what would say so.
  That is why the capture cannot come from a plant left armed by an earlier iteration of this loop.

## The order of answers the kept run printed

Four runs of this control's own standard error,
with its whole output kept,
show one shape and no other on `main`:

```text
cargo-shadow: warning: the scope /sys/fs/cgroup/.../cargo-shadow-d4f80f263084627dde86e531d779ae39.scope could not be shown empty (injected failure to stop the scope)
cargo-shadow: warning: the scope unit cargo-shadow-d4f80f263084627dde86e531d779ae39.scope of the run that just ended was left loaded: the kernel's `populated 1` line was read for its control group, so this step asked for no stop
cargo-shadow: warning: the scope /sys/fs/cgroup/.../cargo-shadow-303a9c2c76567a517defaaebac98005f.scope could not be shown empty (injected failure to list the members)
cargo-shadow: warning: the scope unit cargo-shadow-303a9c2c76567a517defaaebac98005f.scope of the run that just ended was left loaded: the kernel's `populated 1` line was read for its control group, so this step asked for no stop
cargo-shadow: warning: the scope unit cargo-shadow-4f81133fa7fb14fc254a7bd53e2eea3f.scope of the run that just ended was left loaded: the kernel's `populated 1` line was read for its control group, so this step asked for no stop
```

(`keep/the-controls-own-standard-error-of-one-run-on-main-2026-12-01.log`,
one run,
three arm runs,
the second one the iteration that armed `ContainmentInspection`.)

So the order is:

1. the stop's line,
   naming the fault the iteration armed
   (`injected failure to stop the scope` for `ContainmentStopError`,
   `injected failure to list the members` for `ContainmentInspection`);
2. the look's line,
   always `populated 1`,
   which is the live writer the stop was refused at
   (the fault answers before `cgroup.kill` is written,
   `src/control_group_stop.rs:489-493`);
3. the control's read of the scope the journal recorded.

A reader of the kept log therefore reads the same two lines as a run of `main`,
and what differs is the third step's words.
On the kept run's tree that step printed one sentence,
`the control's writer still runs after the run returned`,
which a reader of the log cannot tell from a live member,
a member of a group below the scope,
or a read of a scope the manager was collecting.
That sentence is what this round mends.

## Whether the shipped tool can leave a live member in a scope it reports as stopped

Read from the source, and shown by a control below:

- the run's own stop is the proof,
  and the only scope it refuses on is a scope the kernel reports populated after the kill
  (`src/control_group_stop.rs:552-577`);
- the run's last look then reads the same line once more
  (`src/control_group_retire.rs:205-215`)
  and answers `Emptiness::Member` for `populated 1`,
  which keeps the unit and prints `was left loaded: the kernel's populated 1 line was read`
  (`src/control_group_retire.rs:790-792`);
  the look never turns that answer into "not quiescent" by design
  (`src/control_group_retire.rs:740-750`).

So the tool can return a run whose same report says both that the scope was stopped and that a member was still there,
and on `main` it says so in the warning,
naming the unit and the line it read.
That is a report and not a silence,
and no live member is reported as stopped without that line
except where the line cannot be printed at all:
a `populated 1` read in the window between the stop's last read and the look is not possible,
because a member that leaves cannot make `populated` go back to `1`.
What is left is the group below the scope:
`populated` counts a descendant group's threads
(`doc/troubleshooting/a-cgroup-does-not-count-a-member-that-has-exited.md`),
so a live member of a group below the scope is a `populated 1` the tool reports,
and a member of the scope's own group is a `populated 1` it reports.
Neither is left unnamed.

## The mend, and the control that reaches the capture's read on purpose

`src/quiescence_failure_tests.rs`:

- `fn what_was_read` reads the scope the journal recorded the way the shipped listing reads it
  (`src/control_group_stop_listing.rs:200-260`):
  its own `cgroup.procs`,
  the `populated` line of its `cgroup.events`,
  and then every group below it,
  naming each member with the group it stands in;
- the arm without a fault's message names,
  in the state the capture was in,
  the member that is alive and the group it stands in,
  so a reader is not sent to a member that cannot write.

The control of the mend,
`quiescence_failure_tests::the_read_of_a_scope_the_manager_has_not_collected_names_the_member_a_group_below_it_holds`,
arranges the state the kept run's look reported
(a scope whose own `cgroup.procs` lists nothing and whose `cgroup.events` reads `populated 1`,
which no run of a real program leaves by a schedule a control can time)
and asks the one read the assertion makes.
Before the mend it is red,
and the red run's own message is:

```text
TO BE FILLED FROM THE RED RUN
```

kept in `keep/`.

## What was run

TO BE FILLED.

## What this does not cover

TO BE FILLED.
