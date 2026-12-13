# The scope start's mark, and the descriptor a POSIX shell can name

Unapproved and non-final.
The owner declares completion.

Written on 2026-12-02 by one Pi run,
on branch
`fix/cargo-shadow-cli-issue-6849-the-scope-starts-mark-is-written-whatever-shell-bin-sh-is-and-a-control-holds-it-under-dash`,
from `main` at `7d88ba79b5`,
which holds `monochromatic-cargo-shadow` `0.1.5-alpha.30`.
It answers issue 6849:
the mark a bounded run writes before its command starts was written on descriptor 200,
and dash,
which is `/bin/sh` on Debian and Ubuntu,
refuses a redirection to a descriptor above 9.

Every sentence about what a program does here is either a reading of a source file,
named by path,
or a measurement made on a rented machine or on this workstation,
named by kernel,
manager and shell.
Where a sentence rests on anything else,
it says so.

## The defect, reproduced with the crate's own binary

A rented Ubuntu 26.04 machine
(systemd 259,
`259.5-0ubuntu3.4`,
kernel `7.0.0-28-generic`,
`/bin/sh` a link to `/usr/bin/dash`),
with the crate built there in release from the sources of `main` at `7d88ba79b5`.

The crate's own binary was put on `PATH` as `cargo`,
first,
with the real cargo behind it,
and run in shadow mode over a copy of the tree whose `Cargo.lock` no longer satisfied its manifests.
Correction at 2026-12-13T07:15:07+00:00 by Codex,
pending review.
The excerpt keeps the shadow's warning,
which describes a possible lock error.
Issue 6875 records `duplicate key` as the original final Cargo error.
The failed and successful invocations used different fixtures.
The [matched rerun][matched-dash] preserves the complete output for the same valid manifest and stale lockfile.
The excerpt is historical evidence only.

[matched-dash]: what-dash-and-the-user-manager-did-with-the-same-stale-lockfile-2026-12-13.md

```text
cargo-shadow: snapshotted 1 lockfiles
cargo-shadow: package/cargo-shadow/cli: lockfile is stale, updating the workspace offline
cargo-shadow: restoring every lockfile that this run changed
`cargo update --workspace --offline` failed in package/cargo-shadow/cli; every lockfile this run changed was put back (a file another process wrote meanwhile is kept and named in the warnings).
Cargo output:
sh: 1: Syntax error: Bad fd number
...
cargo-shadow: warning: the install step did not complete, so `--locked` is added to your cargo command; cargo stops with its own lock error where it would have changed Cargo.lock
```

The bounded call's status was 2,
its whole output is the shell's `Syntax error: Bad fd number`,
and the install step reported itself incomplete and fell back to `--locked`.
So on such a host every bounded call fails before its program starts,
and a `Cargo.lock` that would have been updated is not.

The same probe on a rented Fedora Linux 44 machine
(systemd 259,
`259.8-1.fc44`,
kernel `7.1.5-201.fc44.x86_64`,
`/bin/sh` a link to `/usr/bin/bash`),
ran the install step to its end and answered 0.

## The ways laid out, and what each costs

Widened past the list in the issue,
and taken far enough for each cost to show.

### A descriptor number dash accepts

`printf x 1>&9 || exit 1; exec 9>&-; exec "$@"` is a line both shells read.
Measured with dash on the Ubuntu 26.04 machine:

- `printf x 1>&9` answers 0 and writes its byte;
- `printf x 1>&10`,
`1>&200` and `eval "printf x 1>&$n"` with `n=200` all answer 2 with `Syntax error: Bad fd number`;
- `exec 9>&-` answers 0,
while `exec 10>&-` and `exec 200>&-` answer 127 with `exec: 200: not found`,
because dash reads the number as a command name.

So both halves of the line,
 the write and the close,
have to name a number below 10.
**What it costs:**
the number is low,
so this process may already hold it.
`F_DUPFD` then answers a number above the one asked for,
and the line would be one dash refuses again,
so the run has to answer no channel at all in that case and lose the mark.
The other cost is the process limit of open files:
the mark is lost where that limit is 10 or below,
where a mark on 200 was lost below 201.

### A helper of the crate's own, in place of the shell

One more program in the crate,
or the crate's own binary given a hidden verb,
that takes the number and writes the byte.
**What disqualifies it here:**
this crate has one binary,
and a test build's binary is the test harness,
so the same program cannot be run in a control as in production
(`THE_MARKERS_PROGRAM`'s own doc says this).
A control of the line would then test a path no run takes (TAE),
and the crate would carry a second entry point whose only caller is the marker.

### A named shell in place of `/bin/sh`

`/bin/bash` where it exists,
or `sh` found on `PATH`.
**What disqualifies it:**
it changes what the tool runs on every host,
and the failure is not in `/bin/sh`'s identity but in the line:
`bash` on Fedora 44 wrote the byte on 200,
`dash` on Ubuntu refused it,
and a host where `sh` on `PATH` is dash would fail exactly as before.
It would also make a shell that is not `/bin/sh` a hard requirement of every bounded call.

### No shell at all

The byte written by the process the crate already controls,
before it execs.
The crate controls exactly one process of the start:
the command it spawns,
which is `systemd-run`.
`systemd-run --scope` moves its own process into the scope and then becomes the program it was given
(`src/run/run.c` at v262,
line 2727,
as `src/scope_start_mark.rs` records).
That program is named on the launcher's command line,
and nothing in `systemd-run`'s own interface writes a caller's byte before it execs:
there is no hook between the scope's creation and the `execvpe`.
So "no shell at all" is reachable only by making the crate's own binary that program,
which is the way above,
with its cost.
What was measured beside it:
the manager itself passes the descriptor through,
so the only question the line has to answer is the shell's grammar.

### The byte written through a path rather than a redirection

`printf x > /dev/fd/200` and `printf x > /proc/self/fd/200` both answer 0 under dash,
so the write alone has a dash-safe form at a high number.
**What disqualifies it:**
the close does not.
dash refuses `exec 200>&-` at parse time,
and there is no other way for the shell to close a descriptor above 9,
so the command would inherit the channel the tool reads its evidence from,
and the mark would stop being evidence
(`the_command_does_not_hold_the_mark_channel` is the control of that).

## The way built

The number,
at 9.
It is the largest a shell's redirection may name,
it is above every descriptor a command holds at its first moment,
and it needs no second program,
no named shell and no second redirection form.

What must hold for it,
and what was measured:

- the line names 9 and nothing above it:
`every_descriptor_the_marker_line_names_is_one_a_posix_shell_may_name`;
- a real dash runs the line,
 writes the byte,
and the command no longer holds the mark pipe
(the [matched rerun][matched-dash] explains why the directory listing itself may reuse the number):
`the_line_runs_under_dash_and_writes_the_byte`;
- the number the run asks for is the number it gets:
`a_channel` answers a start with no mark when `F_DUPFD` answers a higher number,
which is `a_start_without_a_channel_runs_the_command_once`;
- the number is above every descriptor a command holds at its first moment:
the largest is 4 on this workstation,
4 on Fedora 44 and 5 on Ubuntu 26.04,
as `the_numbers_a_command_holds_at_its_first_moment_are_below_the_markers_number` prints,
and that control fails if a number ever reaches 9;
- what the launcher itself holds:
measured through a real `systemd-run --user --scope` on both machines,
  the marker's program held the descriptors the calling shell had open (0,
 1,
 2,
 3,
 the directory `ls` opens,
9 and 200),
the manager closed none of them,
the marker closed the one it wrote on,
and the command held none of the two.

What a small limit of open files changes:
nothing about the command,
and the evidence.
A limit at or below 9 makes `F_DUPFD` answer `EINVAL`,
so `a_channel` answers no channel,
`the_verdict` answers `StartVerdict::Unknown`,
and the command still runs,
once.
Before this change the same happened at a limit of 201 or below.

## The two ways a mark cannot be written, kept apart

The mend changes neither,
and each has a control.

- A start that was given no channel because `a_channel` could not make one:
the command still runs,
once,
and `the_verdict` answers `StartVerdict::Unknown`
(`a_start_without_a_channel_runs_the_command_once`).
This is the case the low number adds:
before the mend,
a process already holding descriptor 9 changed nothing;
after it,
the mark is lost and the command is not.
- A write that fails inside the marker's own line:
`|| exit 1` ends the start before the command runs,
and the channel ends without a byte,
which `the_verdict` answers `StartVerdict::DidNotRun`
(`a_mark_whose_write_fails_ends_the_start_before_the_command_runs`,
  which measures status 1,
 the command's file never written,
and the verdict).

## The two controls, red then green

Both were added before the mend and are red on that commit (`51f0b020f3`).

Red on the Ubuntu 26.04 machine,
with the line still at 200:

```text
test scope_start_mark::scope_start_mark_tests::the_line_runs_under_dash_and_writes_the_byte ... FAILED
sh: 1: Syntax error: Bad fd number
...
the marker's line `printf x 1>&200 || exit 1; exec 200>&-; exec "$@"` did not end with status 0 under /bin/dash:
  left: Some(2)
 right: Some(0)
...
the marker's line names descriptor 200, and a POSIX shell accepts a redirection only up to 9: dash answers `Syntax error: Bad fd number` and runs nothing (issue 6849): printf x 1>&200 || exit 1; exec 200>&-; exec "$@"
test result: FAILED. 0 passed; 2 failed
```

Green after it,
 on the same machine,
the number at 9:

```text
test scope_start_mark::scope_start_mark_tests::the_line_runs_under_dash_and_writes_the_byte ... ok
test scope_start_mark::scope_start_mark_tests::every_descriptor_the_marker_line_names_is_one_a_posix_shell_may_name ... ok
test scope_start_mark::scope_start_mark_tests::the_numbers_a_command_holds_at_its_first_moment_are_below_the_markers_number ... ok
test scope_start_mark::scope_start_mark_tests::a_start_whose_mark_cannot_be_read_runs_once_and_says_so ... ok
test result: FAILED. 4 passed; 2 failed
```

The two that failed there are the two the last section of this page names:
that machine's user manager refuses `RuntimeMaxSec=`,
so the run takes its weaker path and the controls that need a scope answering fail for that reason.
The module held six tests when that run was made;
the two controls added after it,
one for each way a mark cannot be written,
were run on this workstation only (`8 tests run: 8 passed`).

On the Fedora 44 machine,
whose `/bin/sh` is bash and which has no dash,
the dash control prints the package's own `not run` line and ends without failing:

```text
cargo-shadow tests: not run [scope_start_mark::scope_start_mark_tests::the_line_runs_under_dash_and_writes_the_byte]: this host has no dash (`/bin/dash` and `/usr/bin/dash` are both absent), so the shell whose grammar the mark's line has to satisfy was not run here; `/bin/sh` on this host is `bash`, and the control that needs no dash still holds the line to a number a POSIX shell may name
```

and the four mark tests that need a scope pass there:
`6 tests run: 6 passed`,
`0 failed`.

## Shadow mode on both machines, after the mend

The same probe,
 the same binary name and the same stale-lock fixture,
on each machine.

Ubuntu 26.04,
`/bin/sh` a dash:

```text
cargo-shadow: package/cargo-shadow/cli: lockfile is stale, updating the workspace offline
cargo-shadow: checking the trust policy for 1 versions of 1 crates
cargo-shadow: package/cargo-shadow/cli/Cargo.lock did not satisfy its manifests and was updated offline (1 newly locked registry versions passed the policy)
the command exited with status 0
```

and the lockfile's digest went from `c1a6ec5b6b8378ef562d9c09aa575edc2eb8083c58558eb8fbb5244947614ddc`
(the fixture's own lowered copy) to `12cd087944bf06e835db878dfffc0f68b0a9b366ae2211f97b4508879d69abcb`,
which is byte for byte the lockfile the fixture's commit holds.
So the install step completed and the stale lock was updated under dash.

Fedora 44,
`/bin/sh` a bash,
the same lines and the same status 0:
the machine behaves as it did before the mend.

## What the sentences say now

- `README.md`,
the passage on the start's mark:
the line is `printf x 1>&9 || exit 1; exec 9>&-; exec "$@"`,
it needs a shell that accepts a redirection to descriptor 9,
the dash refusal at 200 is quoted with the measurement that produced it,
the manager's pass-through is kept from the earlier reading,
and the two controls and the cost of the low number are named.
- `src/scope_start_mark.rs`,
the doc of `THE_MARKERS_FIRST_DESCRIPTOR_NUMBER`:
  why 9 and not 200 (dash's grammar,
measured),
  what sits below it (the numbers a command holds,
measured on three hosts),
what the manager does with it,
what the low number costs (a start with no mark when the number is taken),
and what a limit of open files below 10 does.
- `doc/what-enodev-on-a-control-group-file-says-and-whether-descriptor-200-survives-a-scope-start-2026-12-01.md`
gains a dated note naming this branch's mend,
and says that the fault it filed as issue 6849 is repaired there.

## What was not verified

- The dash control ran on Ubuntu 26.04 only.
It was not run on Ubuntu 24.04.4,
where the same refusal was measured in the earlier round with the line through a real scope,
because that machine was not rented again.
- The AlmaLinux 8.10 arm of the earlier reading was not repeated:
the mark's number is below 10 there as well,
and no manager version measured closes an inherited descriptor,
but this round measured managers 259 only,
on two machines.
- The `F_DUPFD` refusal at a small `RLIMIT_NOFILE` is read from `man 2 fcntl` and from the code path,
not measured:
no machine of this round was given a limit of 9.
- Two mark tests failed in the original Ubuntu 26.04 run.
  Correction at 2026-12-13T07:15:07+00:00 by Codex,
  pending review.
  Attributing those failures to the user manager went beyond the evidence.
  The controls themselves can emit both messages.
  Both [Ubuntu managers][matched-dash] accepted the deadline and passed the selected controls.
  The original cause is unknown.
- The two controls for the two ways a mark cannot be written were not run on the rented machines:
they were added after both machines were destroyed,
and they run on this workstation (bash,
no dash) only.
- The repository's closure lint rule (`rust/avoidable-closure`) could not run on this workstation:
`cargo dylint` failed with `environment variable not found: RUSTUP_TOOLCHAIN` in `dylint-link`.
  Every other rule ran,
and the two files this round changed carry no finding of their own.

## What changed on 2026-12-02: the number is taken from the free ones, 3 to 9

Recorded 2026-12-02T04:27:29Z.

The way built here gave the mark descriptor 9 and nothing else.
Issue 6879 is what that costs:
a caller that holds descriptor 9 (the ordinary `( flock 9; cargo build ) 9>/path/to/lock` idiom) left the start
with no mark at all,
and on a host whose manager refuses `RuntimeMaxSec=` the run then printed the line about a start it did not repeat and
gave the launcher's failure back,
so the command ran no time where this page's own section on the two ways a mark cannot be written says it runs once.

The mend keeps this page's grammar and changes the choice of number:
`a_channel` moves the channel's reading end above 9 and then asks `F_DUPFD_CLOEXEC` for the lowest number at or above 3,
which is the lowest number of 3 to 9 that the process does not hold,
and a number above 9 is still answered as a start with no mark.
The run's own standard-stream pipes are made after that call,
so they take no number the mark could use.

Two things this page said that the mend changes:

- the largest number a command holds at its first moment no longer has to sit below the mark's number,
  and the control that measured it (`the_numbers_a_command_holds_at_its_first_moment_are_below_the_markers_number`) is
  gone;
- `rustix::pipe::pipe()` sets no close-on-exec on this architecture,
  so the reading end of the channel leaked into every command a scope start ran,
  and the control that counted two pipes was counting that leak.
  The reading end is now a `F_DUPFD_CLOEXEC` duplicate,
  and the command holds only its two streams.

The one state left,
every number from 3 to 9 held,
and what a bounded call does there,
is `doc/the-mark-takes-a-descriptor-the-process-does-not-hold-2026-12-02.md`.
