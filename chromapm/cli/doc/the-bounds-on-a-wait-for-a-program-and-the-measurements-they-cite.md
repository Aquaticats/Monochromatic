# The bounds on a wait for a program, and the measurements they cite

## Projecting the polling cost for the measured query deadline at 2026-12-22T00:30:33-05:00

The [read-only query measurement](the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md)
sets the deadline at 8 s.
The polling interval is unchanged.
Codex projected the cost using the November measurement of 0.4045 microseconds per ask.
At the nominal rate,
1,000 asks per second take about 0.405 ms of CPU and 8,000 asks take about 3.24 ms.
At the measured rate of 911 to 925 asks per second,
the estimate is about 0.37 ms per second.
The midpoint gives 7,344 asks and about 2.97 ms over the whole deadline.
These figures apply only to waiting on a question whose output pipes have closed.
The historical figures for the half-second deadline describe the November build.
No new owner sign-off is recorded.

Written by the round that mended M-2,
L-5,
L-7 and L-8 of [the second pass of 0.2.7-alpha.30](second-pass-read-of-0.2.7-alpha.30-of-2026-11-30.md),
on 2026-11-30.
The round of 2026-12-01 added the section "The stop of the check program itself,
2,226 stops",
moved the bound on the wait after a stop from 100 ms to 300 ms on what that measurement shows,
and brought each entry below up to date.
The later round of 2026-12-01 added the section "The depth a chain of `mpm` starts reads,
none",
which measured the depth the nesting limit counts and so took that figure off the list of figures
nothing stands beside.
**Unapproved and non-final**:
the owner declares completion.
What is open is named in the last section.

The repository's rule is that a shipped limit cites a workload measurement or an owner decision beside its value.
This document holds the measurements the runner's three waits now cite,
the measurement of the depth a chain of `mpm` starts reads the round of 2026-12-01 took,
the kernel documentation the first of them rests on,
the two sentences the round of 2026-11-30 rewrote,
and the stops of the program itself that the round of 2026-12-01 measured.

## What a stop does to a program the kernel is holding

A `SIGKILL` is a request that the kernel acts on at a moment of its own choosing,
and a program inside an uninterruptible call never reaches that moment.

`signal(7)` from man-pages 6.20 (2026-02-08) says when a pending signal is acted on,
under "Execution of signal handlers":

```text
     Whenever  there  is  a  transition from kernel-mode to user-mode execution
     (e.g., on return from a system call or scheduling of  a  thread  onto  the
     CPU),  the  kernel  checks whether there is a pending unblocked signal for
     which the process has established a signal handler.
```

The same page says what a `SIGKILL` cannot do:

```text
     The signals SIGKILL and SIGSTOP cannot be caught, blocked, or ignored.
```

Not being blockable is not the same as being acted on:
a program in an uninterruptible wait is inside a kernel path that has not returned,
so it makes no transition to user mode and its pending `SIGKILL` waits with it.

The kernel's own documentation distinguishes the two kinds of wait:
`Documentation/scheduler/completion.rst` in the Linux source tree
(read at `torvalds/linux`,
2026-11-30) says of a completion wait:

```text
The default behavior is to wait without a timeout and to mark the task as
uninterruptible.
```

and,
of the variant that a fatal signal does end:

```text
Further variants include _killable which uses TASK_KILLABLE as the
designated tasks state and will return -ERESTARTSYS if it is interrupted,
```

That is the whole of the distinction:
an uninterruptible wait does not return on a signal,
and a killable one does.

The state the kernel reports for the first kind is the letter the tools read,
`D`,
which `proc_pid_stat(5)` (man-pages 6.20) defines as:

```text
                   D      Waiting in uninterruptible disk sleep
```

and the kernel's own hung-task detector is built around it
(`Documentation/admin-guide/sysctl/kernel.rst`,
`hung_task_timeout_secs`):

```text
When a task in D state did not get scheduled
for more than this value report a warning.
```

So the kernel expects a task in that state to stay unscheduled for minutes on end.

What the runner did before this round:
`end_the_program_at_its_deadline` sent `child.kill()` and then called `child.wait()`,
which is `wait(2)` and takes no timeout.
For a program that dies on the signal that wait returns at once,
and the measurement below shows it does;
for a program the kernel is holding,
that wait lasted as long as the call the program was inside,
with nothing printed,
because the wait notice's own bound (2 s) is never reached on a request whose deadline is 0.5 s.

## The measurements

Each figure below comes from a harness written for this round and committed beside
this document as `the-measurement-harness-of-the-bounds-on-a-wait.rs`.
It starts real programs and reads one clock,
and it was run in a scope of its own:

```sh
# the shape every run below had; the harness itself is a single Rust file
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  --property=RuntimeMaxSec=20min --property=MemoryMax=2G --property=CPUQuota=150% \
  --property=TasksMax=256 --property=IOWeight=1 -- \
  bash -c 'cd <folder holding the built harness> && ./the_measurements <verb> <rounds>'
```

The machine was the one this round ran on,
on 2026-11-30:
two CPUs,
other sessions loading it,
which is the state this repository's rules say to measure in rather than to wait out (`NQH`).
No load was added:
each run starts one program at a time and pauses between them.

### The wait after a stop, 1,200 waits

`./the_measurements end-of-a-killed-program 600` spawns a stand-in the way the runner does (standard input null,
both pipes captured),
waits 20 ms so the program is settled behind its own `exec`,
sends `SIGKILL`,
and times the blocking wait that follows it.
Two arms are interleaved in each round:
one stand-in that closes both pipes before it runs (`exec 1>&- 2>&-; exec sleep 30`)
and one that does not (`exec sleep 30`).

- The arm that had closed its pipes:
0.1830 ms at the median,
4.5965 ms at the slowest of 600.
- The arm that had not:
0.1903 ms at the median,
5.8619 ms at the slowest of 600.

So an ordinary stopped program is reported gone in a fifth of a millisecond,
and the slowest of 1,200 was 5.8619 ms.
Those stand-ins are not the program the check's wait holds;
the measurement below is of that program itself,
and it is the one the bound sits above since 2026-12-01.

### The stop of the check program itself, 2,226 stops

Measured 2026-12-01T04:38:56-05:00 to 2026-12-01T04:47:45-05:00,
by the round that measured it.
Its log files are kept beside its report.

#### Which program

`src/toolchain/repository_link_cause.rs` starts the installed check at `~/.local/share/monochromatic-dev/repository-link/repository-link-check`,
symlinked to the built `check.mjs` of `package/repository-link/check`,
which is a module whose first line is `#!/usr/bin/env node` and which the kernel therefore runs as the `node` process the child holds.
It starts it with nothing on standard input,
standard output null,
standard error piped,
and `HOME` set to the home it asks about (`Command::new(program)` and `.env("HOME", home)` there).

#### How it is stopped

`the_wait_after_the_stop` calls `child.kill()`,
which is `SIGKILL` to that process and no other,
and then asks the system whether it has gone with `Child::try_wait`,
reading the clock before each ask,
asking at `CHECK_POLL` (10 ms) after each ask that found nothing,
and giving up at `THE_BOUND_ON_ENDING_THE_CHECK`.
No runner,
no shell and no process group is involved:
one process is signalled and one status is asked for.

#### The fixture

A `HOME` under the round's own scratch folder,
with the check installed into it by the package's own `src/install-outside-repository.ts` and its `--data-home=` option,
and an identity file in `phase: after` whose `linkPath` is a path that does not exist,
which is the state a launcher asks the check about when the 860 drive is away:
the check answers it with its `link-missing` refusal in 25 to 28 ms (three timed runs),
and so its whole life is that measurement's length.
A second `HOME` carries the same install and has its identity file as a FIFO nobody writes,
so the check is not killed while it starts but while it waits in its own read of that file,
which is a check nothing will ever answer and which only this launcher's deadline can end.

The harness is the file this document is beside,
`the-measurement-harness-of-the-bounds-on-a-wait.rs`,
with the verb the round of 2026-12-01 added to it:
`end-of-a-stopped-program <rounds> <pause-ms> <name> <spec> [<name> <spec> ...]`.
Each round starts one program per arm,
the check arm exactly as the module starts the check (nothing on standard input,
standard output null,
standard error piped) and the stand-in arm as the 1,200-stop measurement started it (both pipes captured),
pauses,
reads the state the kernel reports for it in field 3 of `/proc/<pid>/stat` (`R` running,
`S` a wait a signal ends,
`D` a wait it does not,
`Z` already ended),
sends `SIGKILL`,
and times two shapes:
`the-end`,
a blocking `wait()` right after the stop,
and `the-shipped-loop`,
the loop above with the bound and the pause the code ships (100 ms and 10 ms when the runs were taken,
300 ms and 10 ms since;
no run spent the bound,
so the two values give the same figures).
A round whose program was already `Z` is not a stop and is counted apart.
Each run had a `sleep` stand-in beside it,
the same stand-in the 1,200-stop measurement used,
as the control that the harness reports a program that dies on the signal at once.

The shape of every run,
in a capped scope of its own:

```sh
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  --property=RuntimeMaxSec=20min --property=MemoryMax=1G --property=CPUQuota=100% \
  --property=TasksMax=128 --property=IOWeight=1 -- \
  bash -c 'cd <folder holding the built harness> && HOME=<fixture> \
    ./the_measurements end-of-a-stopped-program <rounds> <pause-ms> \
      the-check program:<fixture>/<check program> \
      the-stand-in stand-in:exec\ sleep\ 30'
```

The five runs,
all on 2026-12-01 between 04:36 and 04:48,
in the same state of the machine as the measurement above (other sessions loading it,
no load added):

- 500 rounds,
a 10 ms pause,
the answering check:
0.2693 ms at the median and 17.5065 ms at the slowest of 500 stops;
the shipped loop saw them gone at 10.0893 ms at the median and 11.5701 ms at the slowest of 500,
and never spent the bound.
The 17.5065 ms stop is the one below that the kernel reported `D` for.
- 300 rounds,
a 100 ms pause,
the check waiting in its own read of the identity file:
1.6245 ms at the median and 3.5657 ms at the slowest of 300 stops;
the loop 10.1005 ms and 10.2990 ms,
no bound spent.
- 700 rounds,
a 10 ms pause,
the answering check:
0.2440 ms at the median and 1.6266 ms at the slowest of 700 stops;
the loop 12.9341 ms at its slowest,
no bound spent.
- 700 rounds,
a 20 ms pause,
the answering check:
638 stops,
because 62 of the 700 programs had already answered before the pause ran out;
0.2915 ms at the median and 26.1044 ms at the slowest stop;
the loop 10.1936 ms at its slowest,
no bound spent.
- 700 rounds,
a 25 ms pause,
the answering check:
88 stops,
because 612 programs had already ended;
0.3268 ms at the median and 2.3826 ms at the slowest;
the loop 10.1143 ms at its slowest,
no bound spent.

The two runs at a 20 ms and a 25 ms pause are what says where the check's own life ends:
at 20 ms it is still starting in 638 of 700 rounds and at 25 ms in 88 of 700,
which matches the 25 to 28 ms the program took to answer.

The figures in one line,
over every run:

- The check program,
`the-end`:
2,226 stops,
0.2768 ms at the median,
1.5352 ms at the 90th percentile,
2.2225 ms at the 99th percentile,
and 26.1044 ms at the slowest.
- The check program,
the shipped loop:
2,232 stops,
10.0853 ms at the median,
10.1567 ms at the 99th percentile,
12.9341 ms at the slowest,
and the bound was never spent.
- The `sleep` stand-in beside them,
`the-end`:
2,900 stops,
0.1552 ms at the median,
1.6462 ms at the slowest,
which is the 0.18 to 0.19 ms at the median the 1,200-stop measurement above took.

So an ordinary stop of this program is a quarter of a millisecond,
and the slowest of 2,226 is 26.1044 ms,
which is 15.9 times the slowest of the stand-ins.
The 100 ms the bound was until this round is 3.8 times that stop;
the 300 ms it is since is 11.5 times it.

### Two stops the kernel reported `D` for

Of the 2,900 states the harness read,
two were `D`:
one at the 10 ms pause that took 17.5065 ms to be reported gone,
and one at the 25 ms pause that took 0.4690 ms.
So the state this record's first section describes was not reproduced as a control,
but it was not absent either:
it happened twice by chance while the real check program was being stopped.
What it says is narrow:
a short uninterruptible wait (a page or a read on this machine's ZFS) is answered by `SIGKILL` in tens of milliseconds,
and 17.5065 ms of that is the figure the bound's margin is really against.
What it does not say:
how long a wait that never returns takes,
which is the state no bound ends.

### How far a pause overshoots, 800 pauses

`./the_measurements sleep-overshoot 200` asks `std::thread::sleep` for each of the
busy-file cause's four pauses and times what it really took,
200 times each.
The asked and the taken,
medians and slowest samples:

- 1 ms asked:
1.0558 ms at the median,
1.0645 ms at the slowest.
- 2 ms asked:
2.0564 ms and 2.1810 ms.
- 4 ms asked:
4.0569 ms and 4.0750 ms.
- 8 ms asked:
8.0585 ms and 8.3649 ms.

Every pause took longer than it asked for,
by 5.6 to 9 percent,
and the four medians add up to 15.2276 ms against the 15 ms asked.
That is why a message that printed the asked pauses as the wait was understating it
(L-7 below),
and why the message now gives the two figures apart.

### What one ask costs, 2,000 asks

`./the_measurements cost-of-an-ask 2000` asks `Child::try_wait()` 2,000 times about a program that is still running,
which is the call the grain bounds the frequency of:

- 2,000 asks took 0.8090 ms,
which is 0.4045 microseconds an ask.

### The asking loop at two grains, ten rounds of three seconds

`./the_measurements poll-grain 5` runs the asking loop for as long as a stand-in
that closed both pipes keeps running (3 s),
at the shipped grain of 1 ms and at a control grain of 10 ms,
and reads this process's own CPU from `/proc/self/stat`:

- At 1 ms:
2,734 to 2,777 asks in each 3 s round,
911 to 925 asks a second,
  and 0 to 20 ms of CPU per 3 s round.
- At 10 ms:
298 to 299 asks,
99 a second,
and 0 to 10 ms of CPU per 3 s round.

The CPU figure is resolved only to the 10 ms clock tick,
so the derivation below uses the two figures above instead:
asks a second times the cost of one ask.

### The longest honest chain, two starts

The arrival marker counts the shadow starts of a chain,
and its bound is eight.
What an honest chain of the family really makes was measured by running one,
on 2026-11-30.
The family's honest hand-over on this machine is the system's own script:
`/usr/bin/egrep` is 102 bytes and its last line is `exec grep -E "$@"`.
The run below gave `egrep`,
`grep` and a stand-in `grep` each in its place on `PATH`:

```sh
# <fixture>/links holds the installed search-shadow as `egrep` and as `grep`,
# <fixture>/real holds a stand-in `grep` that prints the marker it was started with,
# and /usr/bin holds the system's /usr/bin/egrep, which ends in `exec grep`
env PATH=<fixture>/links:<fixture>/real:/usr/bin:/bin HOME=<fixture>/home \
  <fixture>/links/egrep -n needle < /etc/hosts
```

It printed,
and exited with status 2:

```text
egrep: warning: egrep is obsolescent; using grep -E
monochromatic-search-shadow 0.2.3-alpha.2: stopped at once, before doing anything, because it was started by monochromatic-search-shadow 0.2.3-alpha.2 (process 3815256) as the real `grep`; a shadow never starts a shadow. Put the real `grep` before the shadows on PATH, or remove the program on PATH that leads back to a shadow. Exit status 2 means this stop.
```

What this run measures,
and what it does not:
the chain made two shadow starts,
one under `egrep` and one under `grep` that the system's own script handed it,
and that is all the line above shows.
It shows no marker the real tool was handed,
because the real tool never started:
the second shadow was stopped before it started anything.
The release that ran (`monochromatic-search-shadow 0.2.3-alpha.2`) writes no start count into the marker at all (its `shadow_identity/arrival_marker.rs` holds no such field;
`0.2.3-alpha.3` is the release that adds it,
per `git show monochromatic-search-shadow-v0.2.3-alpha.2:package/search-shadow/cli/src/shadow_identity/arrival_marker.rs`),
so a marker naming a count could not have come out of this run either.
So the count of two is read from the refusal line and from the two shadow processes it names,
and it is not a marker reading;
the sentence beside `MAX_ARRIVAL_HOPS` in the four shadow crates said the marker the real tool was started with carried the second start's count and the tool it was looked up as,
which this run cannot have produced,
and that sentence was mended under L-8 of the second pass of `0.2.7-alpha.31` by writing the two facts above in its place.
And what stopped it was the same-name rule,
not the count:
the second start was looked up as `grep` and arrived under the name `grep`.
A count is what a chain that changes its name at every hand-over needs,
and no honest script of this family does that.
Eight is four times the two starts an honest chain makes,
which leaves room for two more hand-overs of the same shape before a stop that would have been a loop;
the four is the delegated pick,
not a second measurement.

## The bounds, each with the figure beside it

### The depth a chain of `mpm` starts reads, none

`MAX_NESTING` in `src/nesting.rs`,
the depth at which a shadow refuses to start another program,
counted in the `MPM_SHADOW_NESTING` value a start reads.
Measured on 2026-12-01 between 22:41:34-05:00 and 22:45:12-05:00,
by the round whose page holds every command,
the depth it reached and how it was read:
[the depth a chain of `mpm` starts reads,
and the measurement beside the nesting limit](the-depth-a-chain-of-mpm-starts-reads-and-the-measurement-beside-the-nesting-limit-2026-12-01.md).

The reading:

- The deepest count an honest chain of `mpm` starts was measured to read is none at all,
  which is zero.
  That is the number the refusal compares with the figure.
- The deepest count such a chain was measured to hand the program the shadow starts is one.
- The figure is four,
  which is four times that handed count and above every count measured.

How it was read:
each arm ran one command with the branch's built `mpm-shadow` first on `PATH` under the name `mpm`,
and a stand-in for the real `mpm` after it,
under a trace of `execve` whose filter printed only the program,
the name it was invoked as,
and the value of that one variable.

The commands were the ones a person types there:

- `mpm --version`,
  `mpm --tree`,
  `mpm which sh`,
  `mpm which mpm`,
  `mpm managers`,
  `mpm --quiet installed`
  and `mpm --dry-run install slopo`.

The shadow's own verbs:

- `mpm bin`,
  `mpm list`
  and `mpm install --lockfile-only --frozen-lockfile`.

Four of this repository's tasks:

- `toolchain:list`,
  `toolchain:lock:check`,
  `//package/or-throw/core:test:unit`
  and `//package/pnpm-shadow/cli:lint`,
  which run `mpm-shadow` by path and never `mpm`.

The controls began with the count already set in the environment,
at each of the four values the refusal counts to,
and the starts read the value each one was given,
while the start given four refused with status 126 and started nothing.
So the reading of no count at all is a reading the same instrument makes on a chain of one start.

What this measurement does not cover:

- `mpm i -g <tool>` and `mpm install <tool>`,
  the two command lines that install a tool,
  because this round installs nothing;
  what a tool's own install script does is unmeasured,
  and the crate's own routes (`pnpm add --global`,
  `uv tool install`) run no `mpm`.
- A start of `mpm` reached through a launcher's own exec,
  which some traces hold as `/proc/self/fd/N`,
  and which cannot be read after the process ends;
  no such line in any arm was a start of `mpm`.
- The bar plugin `mpm --bar-plugin-path` names,
  which runs `mpm` again,
  and which belongs to a macOS bar host this machine does not run.
- How long a chain lasts:
  only how deep it goes.

### The nesting this repository's tasks make, one shadow start

Recorded 2026-12-01T06:38:02-05:00.
Since merge `6d274caacf` a marker's count survives a hand-off through a child,
so `MAX_ARRIVAL_HOPS` counts shadow starts nested across all four tools,
not the starts of one process.
The chain above is a rename between two names of one tool.
This section measures the quantity the bound counts.

The run put this branch's built shadows first on `PATH` and a logging stand-in for each real program after them,
so every start of the task wrote its marker into the stand-in's environment and the stand-in printed it:

```sh
# <fixture>/bin-shadows holds the built cargo-shadow, pnpm-shadow, mpm-shadow and search-shadow
# as `cargo`, `pnpm`, `mpm`, `rg` and `grep`;
# <fixture>/bin-real holds one stand-in per real program, which prints the marker it inherited,
# its own depth in the process tree, and then execs the toolchain's real program.
env --unset=DBUS_SESSION_BUS_ADDRESS --unset=MONOCHROMATIC_SHADOW_STARTED_BY \
  TMPDIR=<fixture>/tmp XDG_RUNTIME_DIR=<fixture>/xdg CHAIN_LOG=<fixture>/log \
  bash -c 'PATH=<fixture>/bin-shadows:<fixture>/bin-real:$PATH mise run <task>'
```

`HOME` stayed the workstation's,
and that is a measured limit of the run rather than a choice:
`mise run` with a home folder of the run's own answered `mise ERROR failed to decrypt sops file` and ran no task,
because this repository's `mise.toml` decrypts a store whose key is in the home folder.

Three tasks ran,
one at a time,
each in a scope of its own:

- `mise run //package/pnpm-shadow/cli:lint`,
  a `cargo check`:
  one shadow start,
  a `cargo` one,
  with the shadowed program started six processes from the first.
- `mise run //package/or-throw/core:test:unit`,
  a TypeScript package's unit tests:
  no shadow start at all;
  the log stayed empty,
  so no shadowed tool stood on that chain.
- `mise run //package/pnpm-shadow/cli:test`,
  the crate's suite through `cargo nextest`:
  one shadow start,
  a `cargo` one,
  six processes from the first.

A fourth ran for the other tool the shadows cover:

- `mise run npm:package:pack` with `NPM_PACKAGE=or-throw/core`,
  which is a task that runs `pnpm --filter ... pack`:
  one shadow start,
  a `pnpm` one,
  five processes from the first.

What the stand-ins printed,
one line per start:

```text
depth=6 tool=cargo marker=exec <process> <birth> monochromatic-cargo-shadow 0.1.5-alpha.29 hop=1 tool=cargo
```

So the deepest count any start of these tasks inherited is one shadow start,
and the deepest process tree a shadowed program was started in is six processes from the first.
The figure beside the bound is the first of those:
a count of shadow starts is what the marker holds,
and a process depth is not a count of starts.

What this section does not measure:

- A chain that nests a tool inside itself nine deep,
  which is the chain the cap ends.
  No task measured here makes one,
  and the ring the cap was written for is measured in
  `doc/troubleshooting/search-shadow-copies-start-each-other-without-end.md`.
- A `cargo` chain deeper than a build script,
  which is what a nesting of two would be.
- The two root tasks that install or approve builds (`prepare:pnpm:install`,
  `approve-builds`),
  which a round of this machine does not run.


### 300 ms between a stop and giving up on it

`THE_BOUND_ON_ENDING_A_PROGRAM` in `src/toolchain/runner/the_bounds_on_a_wait.rs`,
and the value `THE_BOUND_ON_ENDING_THE_CHECK` in `src/toolchain/repository_link_cause.rs` takes from it.
The figure was 100 ms until the round of 2026-12-01.
That figure was set from the stand-in stops measured above (5.8619 ms at the slowest of 1,200),
and it is 3.8 times the slowest stop of the check program itself,
which the measurement below took (26.1044 ms).
The check's own stops are 15.9 times slower at their slowest than the stand-ins' (1.6462 ms at the slowest of 2,900),
so a bound set from the stand-ins was room for the stand-ins and not for the program it holds.
300 ms is 11.5 times the slowest of those 2,226 stops,
and 8.3 times the longest a stop can make the shipped loop wait (26.1044 ms of the stop plus 10 ms of the pause before the ask that sees it).
What it gives up:
a stop the kernel would have answered after 300 ms is reported as unanswered,
and the sentence says the program may still be running.
What no bound can do:
end a program the kernel is holding.
The margin is there for a machine slower than this one and for a stop the kernel holds longer than any measured here,
not for an ordinary stop:
an ordinary stop of this program is a fraction of a millisecond.
It is below the 0.5 s a question waits before it is stopped at all,
so a question that is ended and never answers costs under 0.8 s and then says so.
This is the point at which the runner stops asking,
and the sentence is the report.

### 1 ms between two asks

`THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES` in `src/toolchain/runner/the_bounds_on_a_wait.rs`.
The loop it belongs to is reached only by a request that carries a deadline:
a request with no deadline blocks in `wait(2)` after both pipes end,
which is the old behaviour and costs no timer at all.
A millisecond is a thousand asks a second,
and each ask was measured at 0.4045 microseconds,
so at that nominal thousand a second the asking costs 0.405 ms of this process's own CPU per second of waiting,
which is four hundredths of one percent of a core,
and a whole 0.5 s `rustup` question is 500 asks and 0.203 ms of CPU.
The measured loop makes fewer asks than the grain alone says,
because a `sleep` of a millisecond really takes a little longer than a millisecond:
911 to 925 asks a second,
which is about 0.37 ms of CPU per second,
and a whole 0.5 s `rustup` question is 458 asks and 0.185 ms of CPU.
So the two sentences that stood here before the round of 2026-11-30 that mended L-10 of the second pass of `0.2.7-alpha.31` were mixed:
the nominal pair (a thousand asks a second,
0.405 ms) and the measured count (458 asks) stood in the same sentence,
and 458 asks at 0.4045 microseconds is 0.185 ms and not the 0.203 ms the nominal pair gives.
The control `the_grain_spends_the_cpu_per_second_the_record_says` holds the nominal pair,
and the README paragraph next to the 100 ms bound holds the measured pair;
both name which they are.
What it gives up:
a program that ends just after an ask is reported up to one millisecond later.
The way not taken is 10 ms,
which the control arm above measured:
it would delay that report ten times as far to save 0.365 ms of CPU per second at the grain's own count and 0.33 at the measured rate.
### 8 starts in one chain

`MAX_ARRIVAL_HOPS` in `src/shadow_identity/arrival_marker.rs`,
and the same figure in the other three shadow crates' copies of that file.
Since merge `6d274caacf` the count rides through a hand-off,
so it counts nesting across the four tools,
and the deepest nesting this repository's own tasks were measured to make is one shadow start
(the section "The nesting this repository's tasks make,
one shadow start").
Eight is four times the two starts the chain above made,
and eight times that nesting,
which leaves room for more hand-overs of the same shape before a stop that would have been a loop.
The four is the delegated pick:
nothing measured stands behind it,
and what it rests on is the owner's rule that nothing waits or recurses without end.
It is not a measurement of a longer chain nobody has written:
no record of one was found in `package/search-shadow`,
this package's `doc/` or its README,
and `MAX_LAUNCHER_HOPS` in `launcher_chain.rs` is the same figure,
written there as a delegated pick under the owner's rule that nothing waits without end.

### The figures a later round took for the limits L-9 named

Recorded by the round of 2026-11-30 that mended L-9 of the second pass of `0.2.7-alpha.31`,
with its own harness,
`doc/the-measurement-harness-of-the-limits-the-second-pass-named.rs`,
run in a scope of its own on this machine on 2026-11-30 (the shape is the one under "Taking the figures again"):

```sh
./the_limits pause-overshoot 100
./the_limits cost-of-an-ask 2000
./the_limits program-start 40
```

How far a pause overshoots,
including the two sizes outside the busy file's series,
100 samples each:

- 1 ms asked:
1.053 ms at the median,
1.012 ms at the smallest and 1.350 ms at the largest.
- 2 ms asked:
2.053 ms,
2.026 ms and 2.057 ms.
- 10 ms asked,
the grain the check that asks about the repository link polls at:
10.055 ms,
10.018 ms and 10.064 ms.
- 500 ms asked,
the longest pause of the process-limited start:
500.061 ms,
500.026 ms and 500.074 ms.

What one ask costs,
three samples of 2,000 asks each:
0.901 ms,
1.125 ms and 0.942 ms,
which is 0.450,
0.562 and 0.471 microseconds an ask,
against the 0.4045 microseconds the section above took.
The spread is the machine's,
not a change in the code,
and every sample is of the same call.

What a program this crate starts takes to answer at all,
40 starts each:

- `sh -c 'exec true'`:
2.321 ms at the median,
1.528 ms at the smallest and 3.719 ms at the largest.
- `node --eval ''`:
16.907 ms at the median,
14.026 ms at the smallest and 24.528 ms at the largest.

What each of those figures now stands beside:

- `CHECK_POLL` (10 ms):
a pause of that size really took 10.055 ms at the median and 10.064 ms at the slowest of 100,
so the check's 10 s deadline is acted on within a thousandth of itself,
and a hundredth of a second of its own;
one ask costs 0.45 to 0.56 microseconds,
so about 0.05 ms of this process's own CPU per second of waiting.
- `CHECK_DEADLINE` (10 s):
the check's own five seconds for the drive (`package/repository-link/check/src/constants.ts`,
`DEFAULT_DEADLINE_SECONDS`) and the time to start Node,
which this round measured at 16.907 ms at the median and 24.528 ms at the slowest of 40 starts;
10 s is twice the check's own wait,
and the Node start is about a six-hundredth of the bound.
- `LONGEST_PAUSE` (500 ms):
a pause of that size took 500.061 ms at the median of 100,
and the budget it sits in is five seconds,
ten of these pauses.
- `FIRST_PAUSE` (10 ms):
a pause of that size took 10.018 ms at the smallest of 100,
which is where a pause may not end sooner than it asked.

What no measurement here stands beside,
and the code now says so where the figure is:
`START_RETRY_BUDGET` (5 s),
the budget for a start refused for lack of processes,
because measuring it means putting this host at its process or task limit and a run may not add that load;
the four HTTP timeouts and the redirect count,
because a program built in a worktree on this machine is refused every connection to an outside host and the client's own controls answer from a local fake;
and the two figures the launcher chains stop at,
which the code already labelled a delegated pick under the owner's rule.
`MAX_NESTING` (4) left this list in the round of 2026-12-01:
its measurement is the section "The depth a chain of `mpm` starts reads,
none" below.

### The two bounds this round moved nothing of

The 0.5 s deadline of the two read-only `rustup` questions and the 2 s after which a
wait is named keep the measurements their own record holds,
[the deadline of the two read-only rustup questions and the measurement it rests on](the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md),
and this round only changed the words of one sentence and the bound on the wait that follows the deadline.

## The two sentences this round rewrote

### L-5: where the measurement was taken

The sentence said the bound was about 14 times the slowest of 1,200 ordinary answers
"in a measurement on this machine",
and a reader on any other machine read that as a fact about their own.
It now says the measurement was taken for this release,
on one machine,
on 2026-11-30,
and that a machine whose ordinary answers are slower than that one's gets less room than the 14 times.
The figures themselves are unchanged and are the ones the deadline's own record holds.
A control,
`toolchain::runner::the_request_and_what_a_program_answers_tests::the_readme_quotes_the_sentence_the_deadline_really_prints`,
reads `README.md` and holds it to the sentence this code builds,
word for word.

### L-7: the wait and the pauses inside it

The retry's line said a start "started after N ms of waiting",
where N was the sum of the pauses it asked for.
`sleep` promises only at least the time it is given,
and the measurement above shows every pause taking 5.6 to 9 percent longer,
so the sentence understated the wait.
`RetryTally` now carries both figures:
`paused`,
the sum the budget rules on,
and `waited`,
the time from the cause's first refusal to the answer,
read from `Instant`.
The line states them apart,
as "it started 23 ms after the first refusal,
of which 15 ms were the pauses it asked for",
and the failure notes do the same.
The budget itself is unchanged:
it holds the pauses,
because that is the figure the stopping rule can spend without waiting.

## What was not reproduced, and why

The state this document's first section describes,
a program the kernel holds in an uninterruptible wait that never returns,
was not produced as a control.
What the round of 2026-12-01 did instead of that control stands in its own section above:
it stopped the real check program 2,226 times,
and two of those stops found the program in a `D` wait,
from which `SIGKILL` reported it gone in 17.5065 ms and 0.4690 ms.
So the ordinary shape of that state on this machine is measured,
and its unbounded shape still is not.
Producing the unbounded shape is a property of this machine rather than of the code:

- Both filesystems this round may write to are ZFS
  (`findmnt` names `zpcachyos/ROOT/cos/home` for `~`,
  and `zpcachyos/ROOT/cos/root`
  for `/`),
  and ZFS issues its own writes on a pool held by `nvme0n1p2`,
  so no block-layer throttle of a scope or a container reaches a file there.
- The machine's only block-device-backed filesystem is `/var/mnt/encrypted`
  (btrfs on `/dev/mapper/crypt_sda`),
  which is outside the folders this run may write to,
  and the raw device is `brw-rw---- root disk` and unreadable to this account.
- A FUSE mount is reachable (`/dev/fuse` is world writable),
and a request a FUSE server has not answered does put a task in `D`,
  but that wait is killable,
  which `fs/fuse/dev.c` says in one line above the wait it parks in:

```text
		/* Only fatal signals may interrupt this */
```

The call under that line is `wait_event_killable(req->waitq, ...)`,
so `SIGKILL` would end the stand-in instead of leaving it held.
The one FUSE wait that is genuinely uninterruptible is a page fault on a page under
writeback (`fuse_page_mkwrite` calls `folio_wait_writeback`,
which waits with `TASK_UNINTERRUPTIBLE`),
and reaching it takes a FUSE server that stalls writeback
while a second thread of the victim writes the same page.
This round did not build that,
and says so rather than implying it did.

One record in this repository reached the same limit earlier:
the repository's `doc/troubleshooting/sigkill-does-not-end-a-process-in-uninterruptible-sleep.md`
says no control on this host can produce a process in uninterruptible sleep.

So the state M-2 names is established in two halves instead of one run:
the kernel documentation above establishes what a kill does to such a program,
and a control states the state the runner must handle through the clock it is given.
The guard that was taken out for that control is in the round's own log;
with the shipped `child.wait()` back in place the control fails with `StoppedAtTheDeadline(199.99991ms)`,
which is the old wait returning a status for a program that was never reported gone.
On a program the kernel really held,
that same line would have blocked for the length of the hold,
which is the failure M-2 describes.

## Taking the figures again

The harness is `the-measurement-harness-of-the-bounds-on-a-wait.rs`,
one Rust file with no dependency outside the standard library:

```sh
mkdir --parents "${HOME}/temp/agent/the-bounds-on-a-wait"
rustc --edition=2024 -O -o "${HOME}/temp/agent/the-bounds-on-a-wait/the_measurements" \
  package/chromapm/cli/doc/the-measurement-harness-of-the-bounds-on-a-wait.rs
"${HOME}/temp/agent/the-bounds-on-a-wait/the_measurements" end-of-a-killed-program 600
"${HOME}/temp/agent/the-bounds-on-a-wait/the_measurements" sleep-overshoot 200
"${HOME}/temp/agent/the-bounds-on-a-wait/the_measurements" cost-of-an-ask 2000
"${HOME}/temp/agent/the-bounds-on-a-wait/the_measurements" poll-grain 5
```

Run each of them in a capped scope,
and expect the figures to move with the machine:
the ratios in the sections above are this round's,
on a loaded host,
and a slower host makes every figure larger.

The verb that stops the real check program needs that program installed outside a repository and a home of its own to install it into:

```sh
# <fixture> is a home folder of the run's own;
# the package's own installer copies the built bins and links the four names
node package/repository-link/check/src/install-outside-repository.ts \
  --data-home=<fixture>/.local/share
# an identity file that names a link which is not there:
# <fixture>/.config/monochromatic-dev/repository-link.json holds
# {"linkPath": "<fixture>/no-drive/Monochromatic", "phase": "after", ...}
# and for the arm stopped inside its own read, that path is a FIFO instead:
mkfifo <fixture>/.config/monochromatic-dev/repository-link.json
"${HOME}/temp/agent/the-bounds-on-a-wait/the_measurements" end-of-a-stopped-program 500 10 \
  the-check program:<fixture>/.local/share/monochromatic-dev/repository-link/repository-link-check \
  the-stand-in stand-in:exec\ sleep\ 30
```

A run of that verb starts one program per arm per round,
so 500 rounds are 2,000 starts and about three minutes;
the check answers in 25 to 28 ms on this machine and a pause past that makes rounds that are not stops at all,
which the table counts apart.

## The file this record names, split

`src/toolchain/runner.rs` held 457 code lines against the linter's 300,
and it was over that bound before the round that wrote this record
(384 code lines at `54e9af49f8`,
475 once the state a program ends in and the bounded ending were added).
The round of 2026-11-30 split it (`AGENTS.md` rule `MXL`),
in commit `48aa903362`.
Every part now sits under `src/toolchain/runner/`:
the figures above,
in `the_bounds_on_a_wait.rs`,
each with the measurement this record cites;
the state a program ends in,
in `the_request_and_what_a_program_answers.rs`;
the bounded ending and the asks after the stop,
in `ending_a_program_at_its_deadline.rs`;
and the wait with its one line and its two readers,
in `waiting_for_a_program.rs`.

The linter reports no `rust/max-lines` finding on any file of the module,
since the split,
and the same counter,
run over the module's 16 files with its limit lowered to one line,
so that it reports every count,
gives 183 code lines for the largest part (`waiting_for_a_program.rs`),
and 274 for the largest file overall (`waiting_for_a_program_tests.rs`).
Each control this record names moved beside the part it holds,
into that part's `_tests` file,
so a path here that names a test names the new file.

## What is open

- The bound's measurement is of stops this machine answers.
A controlled run against a program the kernel holds in a call that never returns would be the control the bound deserves,
and it needs a block-backed filesystem a run may write to,
or a FUSE writeback stall built for the purpose;
the two chance `D` stops above are not that control.
- The 300 ms is 11.5 times the slowest of 2,226 stops,
and 8.3 times the longest a stop can make the shipped loop wait.
Nothing measured here says how far past 300 ms a machine loaded far harder than this one could push an ordinary stop of this program;
a later round that sees one reported as unanswered should take that figure again.
- The check's own sentences (the one that says the program may still be there) print `THE_BOUND_ON_ENDING_THE_CHECK` as it is,
so they say 300 ms since this round without a measure of their own;
a control holds that the figure they print is the constant's.
- The 10 ms control arm of the grain is one arm on one machine,
and its CPU figure is the 10 ms clock tick's resolution rather than a reading of its own.
- The four copies of `arrival_marker.rs` carry the sentence about the honest chain in all four crates,
  so the copies check is unchanged in what it decides.
