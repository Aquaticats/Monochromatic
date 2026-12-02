# The mark's descriptor is one the process does not hold

Unapproved and non-final.
The owner declares completion.

Written on 2026-12-02 by one Pi run,
on branch
`fix/cargo-shadow-cli-issue-6879-the-scope-starts-mark-takes-a-descriptor-the-process-does-not-hold-so-a-caller-that-holds-9-has-its-command-run-once`,
from `main` at `002d87fb5e`.
It answers issue 6879:
the mark of a scope start was written on descriptor 9 alone since `d3b3e0d611`,
so a caller that already held descriptor 9 started a bounded call with no mark at all,
and on a host whose manager refuses `RuntimeMaxSec=` the command ran no time.

Every sentence here is a reading of a source file named by path and line,
a measurement named with its machine and manager,
or a stand-in that says where it is defined.

## What the released code did

- `src/scope_start_mark.rs:205` gave the mark descriptor 9 and nothing else.
- `a_channel` (`:344` to `:386`) answered a start with no channel when `F_DUPFD` came back at any other number.
- `src/control_group.rs:476` puts the marker in front of the command only when a channel was made,
  so with no channel the launcher was given the command itself.
- `src/bounded_run_fallback.rs:219` sends the launcher's refusal words to the line about a start it did not repeat
  whenever the verdict is not `DidNotRun`,
  and a start with no channel is `Unknown`.
  So `:236` to `:237` printed that line and returned the launcher's failure,
  and `remember_the_deadline_refusal` at `:239` was never reached.
- The command therefore ran no time.
  The sentence `README.md:1602` and the doc comments of `src/scope_start_mark.rs` carried
  Its sentence "the command still runs once" was false in that state.

Both controls this round added are red on the commit before the mend (`68f70d8eb9`).
The first of them shows exactly that:
the command ran 0 times where descriptor 9 was held.

## How the number is taken now

`a_channel` in `src/scope_start_mark.rs` takes the mark's number from 3 to 9,
the numbers a POSIX shell can name in a redirection.

- The reading end of the channel is first moved to 10 or above with `F_DUPFD_CLOEXEC`,
  so the two descriptors the channel needs never take the last free number of the range.
- Then the write end is asked for with `F_DUPFD_CLOEXEC` at 3,
  which picks the lowest number from 3 to 9 this process does not hold.
  The kernel installs the descriptor in that one call,
  under its own descriptor-table lock,
  so no other thread of the process is handed that number in between
  (`fcntl(2)`,
  `F_DUPFD`).
- The number the kernel answered is named in the marker's line as a literal digit in both halves,
  `printf x 1>&<number> || exit 1; exec <number>&-; exec "$@"`.
  That is the one form dash and bash both read.
- A number above 9 is answered as a start with no mark,
  because a line naming it is one dash refuses.

The run's own standard-stream pipes are now made in the path that starts the command
(`bounded_run_start.rs`,
the process-group arm) instead of before the channel.
Four pipes made first took four numbers of the range,
so a caller holding every number but those four left the start with no mark.
`configure_stdio`'s own doc says why it is called where it is.

That is what makes the one state left be every number from 3 to 9 held.

## What the command inherits

Unchanged from the caller's point of view:

- The marker closes the mark's descriptor before it becomes the command,
  and the command holds no pipe but the two streams a run gives it
  (`the_command_does_not_hold_the_mark_channel`).
  That control now reads the listing off the run's standard output instead of a file the script opened,
  because a file's own redirection hid one of the streams.
- Every number the caller handed down reaches the command open and reading its own content,
  and the number the mark took is closed before the command starts
  (`a_command_holds_every_descriptor_the_caller_handed_it_and_not_the_marks`).

One defect fell out of that second control.
`rustix::pipe::pipe()` uses `pipe(2)` on this architecture and sets no close-on-exec
(`rustix-1.1.6`,
`src/backend/linux_raw/pipe/syscalls.rs`,
line 18).
So the released code leaked the channel's reading end into every command a scope start ran,
and the old control's expected count of two pipes was that leak.
Moving the reading end with `F_DUPFD_CLOEXEC` closes it:
the channel's read end now carries close-on-exec.

## The one state left

Every number from 3 to 9 held.
There is no number left to write the mark on,
so the start has no mark at all.

- Where the host takes the deadline,
  the command runs once and the start's verdict is `Unknown`.
- Where the manager refuses the deadline,
  the command runs no time.
  The run prints the line about a start that cannot be told,
  and gives the launcher's failure back
  (`a_refused_start_where_every_number_a_mark_may_be_given_is_held_runs_the_command_no_time` holds every part of
  that sentence).

A process limit of open files below 11 costs the mark:
the reading end is asked for at 10,
so `F_DUPFD` is refused with `EINVAL`.
That limit was 10 before this round and 201 before the round of issue 6849.

## Through a real scope, under dash and under bash

Measured on a rented Ubuntu 26.04 machine
(systemd `259.5-0ubuntu3`,
kernel `7.0.0-28-generic`,
`/bin/sh` a link to `/usr/bin/dash`,
`/bin/bash` bash),
as `ubuntu`.
The crate's own line was built by hand for each end of the range,
the descriptor was opened by the calling bash,
and a real `systemd-run --user --scope --quiet --collect --property=Delegate=yes --` stood in front of it.

- `/bin/sh` at 3 and at 9:
  status 0,
  one byte in the mark,
  the command holding none at that number.
- `/bin/bash` at 3 and at 9:
  the same.

So dash under a real scope was run as one.
The second-pass read of `0.1.5-alpha.31` recorded it as deduced from two separate measurements and never run as one.
The command's own listing at number 3 showed `ls` holding 3 for its own directory,
which is the proof that the marker had closed 3 before the command started.

The same machine's user manager accepted `--property=RuntimeMaxSec=30s` on a scope
(`systemd-run --user --scope --property=RuntimeMaxSec=30s -- /bin/true` answered 0).
`doc/the-scope-starts-mark-and-the-descriptor-a-posix-shell-can-name-2026-12-01.md` recorded an Ubuntu 26.04 user
manager refusing it.
Both are measured facts on machines of the same distribution and manager version,
and this round did not find what differs between them.
The refusal arm of every control here is therefore still a stand-in.

## The controls

- `a_refused_start_where_descriptor_nine_is_held_runs_the_command_once` is red before and green after:
  the command ran 0 times,
  and now runs once in the weaker path.
- `a_refused_start_where_every_number_a_mark_may_be_given_is_held_runs_the_command_no_time` is green both times.
  It pins the one state left.
- `the_number_the_mark_takes_is_one_this_process_does_not_hold` is red before and green after:
  the run answered no channel at all,
  and now answers a number of the range that is neither end.
- `a_command_holds_every_descriptor_the_caller_handed_it_and_not_the_marks` is green both times.
  It is the control of what the command inherits.
- `the_command_does_not_hold_the_mark_channel` is green both times,
  but before the mend its expected count of two pipes was the leaked reading end of the channel.
- `every_descriptor_the_marker_line_names_is_one_a_posix_shell_may_name` was green for one number,
  and is green for every number of the range.

`the_numbers_a_command_holds_at_its_first_moment_are_below_the_markers_number` is gone.
Its claim was that the mark's number sits above every number a command holds,
which a number from 3 to 9 cannot be.
The two controls above hold what it was for.

## What this round did not verify

- The crate's own suite was not run on the rented machine.
  Only the marker line was,
  and only from 3 and 9,
  not from every number between.
- The refusal arm rests on a stand-in launcher.
  No machine of this round had a manager that refuses `RuntimeMaxSec=`.
- `F_DUPFD`'s atomicity across threads is read from `fcntl(2)` and not measured.
  The controls hold the single-threaded half.
- The behaviour at a process limit of open files below 11 is read from `fcntl(2)` and not measured.
