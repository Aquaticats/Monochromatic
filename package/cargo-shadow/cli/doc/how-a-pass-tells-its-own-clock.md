# How a pass tells its own clock from one that was set forward

Status:
**unapproved and non-final**.
Written by the round that answered Medium 3 of the second-pass read of `0.1.5-alpha.28`;
the owner declares completion.

## The question

Every bar of this tool weighs a file's own time against the wall clock's now:
two days for a build unit,
seven for a tree whose workspace is gone,
fourteen for a run record,
and seven for a Podman volume and for a dated nightly.
The wall clock can be set,
and the shortest bar is two days,
so a clock stepped two days or more forward puts every unit and every tree past its own bar at once,
and the pass removes what a person still builds from.
That gap is Low 7 of the second-pass read of `0.1.5-alpha.26`,
and it is the fifth fault state of the second-pass read of `0.1.5-alpha.28`.

A process without privilege may read one other clock:
this machine's own boot clock in `/proc/uptime`.
The manual's own words (`man 5 proc_uptime`):
"the uptime of the system (including time spent in suspend)".
It counts the wall clock's seconds and no step of it,
so the two clocks tell each other apart by how far they moved between two reads.

## What the pass does

`src/lean_clock.rs` keeps three numbers in `lean-clock` in this tool's state directory:

- `wall`:
  the wall second the last pass read;
- `uptime`:
  this machine's own boot second the last pass read;
- `skew`:
  the step of the wall clock the pass is counting.

The rule is a pure function of two passes' readings (`judge`):

1. no record,
   or a record of another kind:
   a first pass trusts the wall clock,
   keeps no step,
   and says nothing;
2. the boot clock is smaller than the record's:
   the machine has booted since,
   two clocks cannot be compared across a boot,
   so the pass believes the clock it booted with,
   forgets the step it was counting,
   and says so when there was one;
3. the wall clock moved more than the boot clock by more than the tolerance:
   the clock was set forward,
   the move is added to the step,
   every age is weighed against the wall clock less the step,
   and one line says by how much;
4. the wall clock moved back by more than the tolerance:
   the clock was put back,
   and the step is forgotten,
   because the ages its files carry are the clock's own again;
5. otherwise the clocks agree,
   and the step the last pass found stays counted,
   because the files a step made look old stay old until somebody puts the clock back;
6. a boot clock that could not be read keeps the step,
   and says which file it could not read.

The tolerance is 60 s (`CLOCK_STEP_TOLERANCE_SECONDS` in `src/lean_policy.rs`).
It was measured on this machine at 0.02 s of drift between the two clocks in 100 s,
in six readings twenty seconds apart on 2026-11-30 between 20:41:21 and 20:43:01.
It is 2880 times smaller than the two days of the bar it protects.

`pass_now()` is what every mechanism that removes by age reads:
the age rule and the older-compiler sweep,
the size caps,
the Podman grace,
the run records,
and the idle trees.
So one step of the wall clock cannot reach one mechanism and miss another,
and `lean run` and `lean records` both print the one line when there is one.

## What this closes, and what it does not

- Closed:
  a wall clock set forward between two passes of the machine,
  which is the state,
  and the passes after it while the clock stays where the step left it.
- Closed:
  a clock put back,
  which forgets the step rather than keeping every age too young forever.
- Not closed:
  a clock set forward with the machine booted in between.
  The boot clock starts again at zero,
  so the two clocks cannot be compared,
  and the pass believes the clock the machine booted with.
  Nothing a process without privilege reads says which of the two is right.
- Not closed:
  a machine with no state directory,
  where the record cannot be kept and every pass trusts the wall clock.
  The pass says so in one line.
- Not closed:
  a machine whose `/proc/uptime` cannot be read,
  where a step the last pass found is kept and no new step is found.
- Not the clock's:
  an access time in the future,
  which is a state of the mount rule and not of this file.

## What an account without the state loses

Nothing it removed before:
the two clocks agree,
no step is counted,
and every age is weighed exactly as it was.
What it pays is one small file read and one write per pass,
and one read of `/proc/uptime`,
which is the same order as the two records the pass already reads and writes.
