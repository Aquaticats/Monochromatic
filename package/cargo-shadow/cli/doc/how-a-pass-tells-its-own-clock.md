# How a pass tells its own clock from one that was set forward

Status:
**unapproved and non-final**.
Written by the round that answered Medium 3 of the second-pass read of `0.1.5-alpha.28`,
and brought up to the code by the round that answered the High 1 and the High 3 and the High 4 of the
second-pass read of `0.1.5-alpha.29`;
the owner declares completion.
That round's record is
[every-age-the-lean-pass-weighs-survives-a-stepped-clock-2026-12-01.md](every-age-the-lean-pass-weighs-survives-a-stepped-clock-2026-12-01.md).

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

1. no record at the name at all:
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
   the move back is subtracted from the step,
   so the step a clock put right loses all of is gone and every age is weighed against the clock again,
   and the step a clock put back part of the way loses only part of stays counted,
   because those files are still written on a clock that is behind;
5. otherwise the clocks agree,
   and the step the last pass found stays counted,
   because the files a step made look old stay old until somebody puts the clock back;
6. a boot clock that could not be read keeps the step,
   and says which file it could not read.

A record that is there and cannot be read is not rule 1:
it may hold a step,
so the pass weighs no age at all,
no mechanism of it removes or retires anything,
one line names the file and what to do about it,
and the record is left as it was rather than written over with no step (`judge_this_pass`).
That is the rule the mount record already answers a file it cannot read with:
keep everything that file would have qualified.

The tolerance is 60 s (`CLOCK_STEP_TOLERANCE_SECONDS` in `src/lean_policy.rs`).
It was measured on this machine on 2026-12-01 at under 0.01 s of drift between the two clocks in 600 s,
in eleven readings a minute apart between 14:38:46 and 14:48:46,
`date +%s.%N` beside the first field of `/proc/uptime`,
with every reading in [the-drift-of-the-two-clocks-2026-12-01.tsv](the-drift-of-the-two-clocks-2026-12-01.tsv).
That reading replaces one of 2026-11-30 that gave two spans for one measurement and reconciled with neither
(the Low 4 of the second-pass read of `0.1.5-alpha.29`,
and the sentence 8 of issue 6846).
The tolerance is what the two clocks must move apart by before the move is counted as a step,
and the measurement spans 600 s,
so the tolerance is more than six thousand times the drift that span saw.
The span the tolerance is used for is the time between two passes,
which is usually hours and may be days,
and the drift over a span that long was not measured:
at the rate the reading saw,
which is at most 0.01 s in 600 s,
the drift would reach the tolerance in about six weeks.
The tolerance is also 2880 times smaller than the two days of the bar it protects.

`pass_now()` is what every mechanism that removes by age reads:
the age rule and the older-compiler sweep,
the size caps,
the Podman grace,
the run records,
the idle trees,
and the dated nightlies' seven-day grace.
So one step of the wall clock cannot reach one mechanism and miss another,
and `lean run` and `lean records` both print the one line when there is one.
No lean source but three may name the wall clock's reader:
`src/lean_clock.rs`,
which reads it once to judge it against the machine's own boot clock;
`src/lean_identity.rs`,
which defines the accessor the pass's clock is built on;
and `src/lean_removal/claim_into_trash.rs`,
which stamps the name of a claim in the trash and weighs no age against it.
The control `no_lean_source_weighs_an_age_against_the_raw_wall_clock` fails when a fourth does,
and its allowance list names each of the three files with the reader it may name.

## What this closes, and what it does not

- Closed:
  a wall clock set forward between two passes of the machine,
  which is the state,
  and the passes after it while the clock stays where the step left it.
- Closed:
  a clock set forward and then put back part of the way,
  where the step that is left stays counted (High 3 of the second-pass read of `0.1.5-alpha.29`).
- Closed:
  a record of the two clocks that is there and cannot be read or parsed,
  which now keeps everything the pass would have judged by age instead of being read as a first pass
  (High 4 of the same read).
- Closed:
  a clock put back by the whole step,
  which forgets the step rather than keeping every age too young forever.
- Not closed:
  a clock set forward with the machine booted in between.
  The boot clock starts again at zero,
  so the two clocks cannot be compared,
  and the pass believes the clock the machine booted with.
  Nothing this pass reads sets the two clocks against each other.
  What a process without privilege can read is narrower than that sentence once claimed:
  the kernel's own flag for whether the wall clock is synchronized to a time server,
  which `adjtimex(2)` answers as `STA_UNSYNC` and `STA_CLOCKERR`
  and reports as `TIME_ERROR` when either is set,
  and whose `modes` an ordinary user may pass as 0 to read it (`man 2 adjtimex`).
  That flag says whether the clock is synchronized now,
  not what it read before a step,
  and no source of this crate reads it.
  Whether a pass that found the clock unsynchronized should keep everything,
  and whether that closes the states above,
  is not measured here and is not this page's answer.
- Not closed:
  a machine with no state directory,
  where the record cannot be kept and every pass trusts the wall clock.
  The pass says so in one line.
- Not closed:
  a machine whose `/proc/uptime` cannot be read,
  where a step the last pass found is kept and no new step is found.
- Not closed but now loud rather than silent:
  a record that stays unreadable.
  Every pass keeps every age unweighed,
  and the line says so on every pass.
  The line asks a person for something only when no later pass reads the record:
  a text a power cut stopped inside its last line ends without a line feed,
  and this version reads no such text as the record,
  so the line's remedy is to check the machine's date and then remove the file,
  and the pass after that finds no record,
  which is the first-pass state,
  and trusts the clock the machine reports.
  A read that failed because the process was out of descriptors or out of memory,
  or because it was interrupted,
  or because the file system asked to be tried again,
  is a failure of the moment:
  the line says what happened and that the next pass reads the record again,
  and the pass leaves the file exactly as it was
  (`src/lean_clock_record_reading.rs`,
  `whether_a_later_pass_can_read_it`).
  A read that answered any other number,
  among them a file system's input error (`EIO`),
  a stale network file handle (`ESTALE`),
  and a socket at the name (`ENXIO`),
  is one the tool knows neither way,
  so the line says that a later pass printing the same line is the sign to look at the file,
  and what to do in each of the two states a look at it finds.
  A record an older release wrote ends with a line feed,
  which is what a whole record ends with here,
  so the state above is the one a write a power cut stopped leaves,
  and not one an older release's record falls into.
- Not the clock's:
  an access time in the future,
  which is a state of the mount rule and not of this file.

Three of the states above are stated limits of the bar for turning the cleanup service on:
 a first pass on an account,
 or the pass after the file `lean-clock` was removed by hand,
 the first pass after a reboot,
 and a machine with no state directory to keep the record in.
In each of them the pass holds no earlier reading to compare with,
and the owner accepted them on 2026-12-01,
with the mount-point state and in the same way:
 a clock set forward by days before the tool's first pass,
 before a boot,
 or on a machine with no state folder can make a pass delete what only the step made old,
 and no line says so.
An unreadable record is not among them;
 it still withholds a pass.
The decision is in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "One answer of 2026-12-01T09:11:48-05:00",
recorded at 2026-12-01T09:12:32-05:00.

One flag a process without privilege reads in each of them is the kernel's own flag for a wall clock that is not synchronized to a time server,
and [what it reads in these states was measured on a rented machine](whether-the-kernels-synchronized-clock-flag-shows-a-clock-stepped-by-hand-2026-12-01.md).

## What an account without the state loses

Nothing it removed before:
the two clocks agree,
no step is counted,
and every age is weighed exactly as it was.
What it pays is one small file read and one write per pass,
and one read of `/proc/uptime`,
which is the same order as the two records the pass already reads and writes.
