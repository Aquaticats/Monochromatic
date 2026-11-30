<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-the-clock-ticks-a-service-used-never-go-down-when-a-thread-ends
KIND: test
ISSUES: 6333
TITLE: The processor time a running process used never falls while it runs, and the idle-service control subtracts only from a sum that cannot fall.
CPU: 400
MEMORY: 24G
QUOTE: package/git-policy/cli/src/native/binary/binary_support_process_cpu_counters.rs :: so a thread a listing names can be gone before its own file is read,
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail: commit it, remove the guard, rebuild, run, restore; restoring discards uncommitted work on that file.
REPORT: whether the defect held and what showed it; which reading you built and what it counts; the plant and its red run; what the control does now at a value that falls; whether any shipped code reads the same sum; each task you ran and what it answered; what you did not verify, and why.
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`.
Its commit service is a long-lived process that builds a runtime and serves connections on threads it starts and ends while it runs.
A binary-level control asks whether an idle service did any work,
by reading the processor time the service had used at two moments and subtracting.

The reader is `cpu_ticks`,
at `package/git-policy/cli/src/native/binary/binary_support_process_cpu_counters.rs:39`,
which reads `/proc/<pid>/stat` for the process and then sums `utime` and `stime` over the threads that are live in `/proc/<pid>/task` at the moment of the listing,
through `ticks_of_threads`.
The control is `an_idle_service_runs_no_work`,
at `package/git-policy/cli/src/native/binary/binary_a_record_nothing_announced_is_found_tests.rs:506`,
and its arithmetic is at `:520`:

```text
    let used: Duration = Duration::from_secs_f64((after - before) as f64 / ticks_per_second());
```

two `u64` values subtracted,
which underflows and panics in a debug build,
or reads as a huge count,
when the second is smaller than the first.
The module's own doc says what the sum is:
"A process starts and ends threads while it serves (the build of its runtime,
the bounded wait of one connection),
so a thread a listing names can be gone before its own file is read,
and a read that failed over that thread would name a service that is still there as one that ended".

The issue (6333) was found by reading,
not by measuring:
"When a thread exits,
`__exit_signal` folds its time into the process's signal struct (`kernel/exit.c` at v6.12,
lines 189 to 190:
`sig->utime += utime; sig->stime += stime;`),
so no live thread's own file carries it any more and the sum over live threads can decrease."
Its own review note is `~/temp/agent/integration-pass-git-policy-cli-process-cpu-counters-thread-race-2026-11-21/keep/review.md`,
F8,
which has expired;
the issue carries what it said.
It is not known whether a real service run meets it.

## Your task

One thing:
the number this reader answers is the processor time the process has used,
and it never falls while the process runs.
Read the process-wide fields that already include an ended thread's time,
or state the limit the reading carries and make every subtraction safe against a value that falls;
then make the control read a number that cannot fall.
Nothing else of the service's timing is your change.

## What the build has to meet

1. **Which fields the kernel folds into.**
   From the kernel's source at the version this host runs (`/proc/<pid>/stat` and `/proc/<pid>/task/<tid>/stat`,
   and `kernel/exit.c`'s `__exit_signal`),
   say which number includes an ended thread's time at which moment,
   and whether that number can fall while the process lives.
   Quote the lines you rely on,
   with the file and line.
2. **The reading you build.**
   The process-wide fields,
   or the same sum with a stated limit and a subtraction that cannot underflow;
   each with what it costs and what it cannot see.
   Where the sum stays,
   the control's arithmetic must not be able to see a fall as a huge count or a panic.
3. **The plant,
   red first.**
   A control that makes a thread end between two readings and shows what each reading answers:
   the plant is a child of the control,
   a thread it starts and joins,
   and the seam is the listing.
   Red on today's code where the value can fall,
   green after your change (`AGENTS.md` `GFP`:
   "A guard test proves nothing until shown to fail:
   commit it,
   remove the guard,
   rebuild,
   run,
   restore;
   restoring discards uncommitted work on that file.").
4. **The idle-service control.**
   What it reads before and after,
   and what it does if a reading falls anyway:
   a panic is not an answer about an idle service.
   Say which of the two readings it now takes,
   and quote its failure message before and after.
5. **Who else reads the same number.**
   `binary_supervisor_proc.rs` reads `/proc/<pid>/stat` for the supervisor's budgets;
   say whether it takes the process-wide fields or the thread sum,
   and whether it can meet the same fall.
   Change it only if the lines show it has the defect.
6. **Where the fact lives.**
   The reading's limit and the kernel's order of events belong in the module's own doc,
   beside the sentence this brief quotes;
   and a control of the shape that shows it belongs in `binary_support_process_cpu_counters_tests.rs`,
   which already holds the kernel's order down to the tag it was read at.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both before your first change.

**The tasks to run once,
after the last change**:
`mise run //package/git-policy/cli:native:clippy`,
and `mise run //package/git-policy/cli:native:clippy:test-only-switches` where a line you wrote is behind that switch,
and `mise run //package/git-policy/cli:native:test:binary:host -- process_cpu_counters` and
`mise run //package/git-policy/cli:native:test:binary:host -- an_idle_service_runs_no_work`.
A round runs no whole container gate (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"A round runs no whole container gate").

## What the report must say

Which kernel field carries an ended thread's time and from which moment,
quoted;
the reading you built and what it gives up;
the plant,
quoted red,
and the green run;
what the idle-service control reads and what it says now;
whether the supervisor's reading can meet the same fall,
with the lines;
each task you ran and what it answered;
what you did not run,
and why.
Every claim about behaviour says what it rests on:
a real invocation,
the producer's source,
or a stand-in.
