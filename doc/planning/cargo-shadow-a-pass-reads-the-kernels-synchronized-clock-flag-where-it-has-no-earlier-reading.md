# cargo-shadow: whether a pass reads the kernel's flag where it has no earlier reading

**Unapproved and non-final.**
Written on 2026-12-01 by the Pi run on the branch
`docs/planning-cargo-shadow-whether-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading-is-proposed-with-its-costs`,
from `main` at `62236615ed`,
with `origin/main` merged again at `095a876bce`,
`76c021bb21` and `ac58655b1b`,
in merge commits `fe8c68fe41` and `a1f30c4ab0`.
It decides nothing,
changes no source file and proposes no commit.
The owner declares anything final.
A reader of another model reads this page before any question of it is put to the owner
(`AGENTS.md` rule `RRG`),
and this round put no question to the owner.
A citation of the form `path:line` resolves against the tree of the last of those merges.
`main` kept moving while the round worked,
so a later `main` is newer than every check the round ran.

## The question

`cargo-shadow`'s lean pass removes a build unit,
a tree,
a run record,
a toolchain,
a container image or a volume
when an age it reads from the file system has passed a bar:
two days for a build unit (`src/lean_policy.rs:50`),
seven days for a tree whose workspace is gone (`src/lean_policy.rs:80`),
fourteen days for a run record (`src/lean_policy.rs:95`),
and seven days for a volume and for a dated nightly.
Those ages are the wall clock's,
so a wall clock set forward by days puts everything past its bar at once.

One rule already answers a step it can see.
Each pass keeps the wall second and this machine's own boot second in `lean-clock`
(`src/lean_clock.rs:79`,
`:504-522`),
and the difference of the two moves is the wall clock's step,
which every age of the pass is weighed against (`src/lean_clock.rs:256-277`).
In three states a pass has no earlier reading to compare with,
so the rule trusts the clock the machine reports:
a first pass (`src/lean_clock.rs:216-223`),
a machine that has booted since the last pass (`:232-251`),
and a machine with no state directory (`:632-640`).

The three are a stated limit of the bar for turning the cleanup service on.
The owner chose "Accept as stated limits (Recommended)" on 2026-12-01,
recorded in the section "One answer of 2026-12-01T09:11:48-05:00" of [the clock-states answer][],
and that answer ends with the words "Closing the states later,
if that measurement shows a way,
stays open,
and it would narrow this answer and not undo it."

The measurement it names is [the flag measurement][],
merged on `main` as `a54706f8e8`.
It read the kernel's own flag for a wall clock that is not synchronized to a time server,
and the numbers it gives are quoted in this page's section "The measured states,
named".
That page ends by saying that whether a pass reads the flag at all is a design question for the project.
This page lays out the ways worth weighing,
says what each stores and what each gives up,
and ends with the questions the owner would have to answer.

## What a pass does with the clock today

A pass reads the wall clock in one place (`src/lean_identity.rs:127`)
and this machine's boot clock from `/proc/uptime` in one place (`src/lean_clock.rs:354`),
and no other lean source reads the wall clock:
the control `no_lean_source_weighs_an_age_against_the_raw_wall_clock` fails when one does
(`src/lean_no_recursion_tests.rs:369`).
It keeps three numbers,
`wall`,
`uptime` and `skew`,
in `lean-clock` in this tool's state directory
(`src/lean_clock.rs:79`,
`:82`,
`:504-522`),
and it answers every mechanism through one judgement per process
(`src/lean_clock.rs:535`,
`:552`,
`:673`).
Five mechanisms weigh ages against that one answer:
`src/lean_run_steps.rs:123` and `:374`,
`src/lean_run_records_glue.rs:58`,
`src/lean_run_trees.rs:324`
and `src/lean_run/toolchain_step.rs:207`.

Two behaviours a new reading would have to join:

- A pass that may weigh no age answers `keeps_everything` true (`src/lean_clock.rs:689`),
  and every mechanism then prints one line instead of its counts
  (`src/lean_run/mechanism_dispatch.rs:76-78`,
  read at `:106-120`),
  and so does `lean records` (`src/lean_command.rs:257-263`).
  Today the only reason for that answer is a `lean-clock` that is there and cannot be read
  (`src/lean_clock.rs:619`),
  and the clause it prints says so in named words (`src/lean_clock.rs:703-708`):
  "nothing is judged and nothing is removed:
  the record of the two clocks could not be read,
  so this pass cannot tell whether the wall clock is ahead of the clock these ages were written on".
  A second reason for the same gate needs a clause of its own,
  or the existing one tells a false story.
- The clock lines are printed before any mechanism runs
  (`src/lean_run.rs:267`,
  and `src/lean_command.rs:245-247` for the records command),
  so what a pass says about the clock reaches a reader ahead of the counts that rest on it.

## When a pass runs after a boot

The cleanup is one systemd user service and no timer.
The unit is rendered by `src/lean_service_units.rs:97-135`:
`Type=simple` (`:113`),
`ExecStart=<binary> lean run` (`:116`),
a `RuntimeMaxSec` of the run's deadline plus thirty minutes (`:118`,
`:82`,
and `src/lean_policy.rs:184` for the deadline itself),
`Restart=always` (`:119`),
`RestartSec={pause}s` (`:120`,
and `src/lean_policy.rs:151` for the sixty seconds),
and `[Install] WantedBy=default.target` (`:128-129`).
The installer writes it into `~/.config/systemd/user` (`src/lean_command.rs:161`),
enables it with `systemctl --user enable --now` (`src/lean_service_units.rs:270`),
and removes the file of the once-a-day timer the older install wrote,
writing no timer again (`:73`,
`:260-267`).
The tool's README says the same in one sentence:
"It is installed for `default.target`,
so the user's manager starts it at login" (`package/cargo-shadow/cli/README.md:2683-2684`).

So after a boot the first pass runs when the user manager starts the unit at login,
and nothing of this tool runs before that:
there is no system unit and no timer,
and the installer enables no lingering.
Each pass then ends on its own deadline and the next starts sixty seconds later.
This is what decides the cost of reading the flag at a boot.
The measured window in which a right boot clock reads unsynchronized is 15.14 s (state A),
and the measured window of a wrong boot clock is 461.8 s (state D),
so a pass that starts at login falls inside neither on an ordinary boot,
and inside the wrong-clock window only on a machine that logs in quickly.
Both are read from the unit and from the measurement,
not from a timed pass on this workstation,
which this page's section "What nobody measured" records.

## The measured states, named

The five states the brief names are read here from [the flag measurement][],
with the section each number comes from.

In the first seconds of a boot,
with a right clock,
`STA_UNSYNC` was set before any program could run,
read unsynchronized in every reading up to 14.64 s of boot,
and read synchronized from 15.14 s
("The readings",
"State A:
a boot with the time service running";
"What the readings show" gives 6.63 s for that boot's first reading).

On a machine with no time service,
all 1200 readings over 600 s read unsynchronized,
readings 11 minutes into that boot still did,
and the clock was right,
drifting by less than the millisecond the readings can show over ten minutes
("The readings",
"State E:
a machine whose time service is not installed and whose other one is masked").

For a clock a person just put right,
the flag read unsynchronized before a hand step,
after it,
and after the clock was put back by hand to the time it had held,
in all five readings
("The readings",
"State H:
a clock put right by hand with no time service";
"What the readings show":
"Putting the clock right by hand does not clear it").

For a time service that stopped,
twenty readings over 19 s with no time service running all read synchronized,
and the kernel's own `time_maxerror` does not reach its ceiling for 8 h 53 min
("What a pass could conclude in the three states the cleanup cannot tell";
"What the kernel says,
with the lines read",
"Set").
The page's own words:
A pass on such a machine reads "synchronized" for hours after the service died.

For the case the measurement could not build,
a time service that is itself told a wrong time clears the flag as readily as one that is told the right one,
so no clock that is ahead while the flag reads synchronized was produced
("What the readings do not show").

Two shapes the tool's three states take are measured beside those five:

- A reboot with the clock five days ahead and no reachable source:
  924 of 935 readings read unsynchronized,
  the clock was five days ahead for 461.8 s,
  and a time service put both right in the same reading
  ("The readings",
  "State D:
  a reboot with the clock five days ahead and no reachable time source").
- A hand step with the time service running:
  the flag changed in the same 108 ms as the clock,
  and with the service's `makestep` window spent the clock stayed five days wrong for the whole 20 minutes measured
  ("The readings",
  "State B:
  five days by hand,
  the time service running").

## The reading cannot tell nobody ever vouched from somebody stepped it

This is the fact that shapes every way,
and it is in the measured numbers rather than in an opinion.

In a state nobody can call wrong and in a state somebody made wrong,
the status and the kernel's error bound read the same.
State A's first 17 readings,
state D's boot,
state E's whole boot,
and every reading after a hand step in states B,
C,
G and H read `STA_UNSYNC` with `maxerror=16000000`
("The readings",
the six state sections;
and "What a pass could conclude",
where the page says the flag says nothing about how wrong the clock is).
A healthy time service leaves `maxerror` between 11635 and 396285 microseconds in those same sections
(state G's reading before its step,
state B's control series,
state A's readings after 15.14 s).

So no unprivileged reading on the machine separates "no time service has ever vouched for this clock"
from "somebody wrote this clock and no service has vouched for it since".
Every way that withholds on such a reading therefore also withholds on a machine whose clock is right,
and the ways differ in what ends that withhold:
a time service's own write,
a person's word,
a span,
or nothing.

## Way A: leave the tool as it is

### What a pass reads and when

The wall clock and `/proc/uptime`,
at the three arms named in this page's section "The question",
and no kernel flag.
In the three states the arm answers `now = wall_now` and `skew = 0`.
The no-state-directory arm writes nothing and prints one line (`src/lean_clock.rs:632-640`),
and the boot arm prints a line only when a step had been counted (`:232-251`).

### What it removes, withholds and prints, and what it stores for good

It removes everything its bars name,
weighed against the raw wall clock.
It withholds only on a `lean-clock` it could not read.
It stores `lean-clock` with the wall second,
the boot second and the step,
as the record its header names (`src/lean_clock.rs:82`,
`:504-522`).

### The measured states by name

In the first seconds of a boot,
nothing is withheld and nothing is read,
and a step made before the boot is invisible (`src/lean_clock.rs:232-251`).

On a machine with no time service,
nothing is withheld,
and the ages are weighed against a clock measured right to within a millisecond over ten minutes (state E).

For a clock a person just put right,
nothing is withheld and nothing is needed,
because the clock is right.

For a time service that stopped,
nothing is withheld,
and the flag would have read synchronized for those 19 s anyway (state C),
so nothing the flag offers is lost here.

For the case the measurement could not build,
the pass is blind,
and blind in the same way as every way below that reads the kernel's own numbers.

### One example

The owner's own example,
from [the clock-states answer][]:
a machine whose clock came back five days ahead runs `cargo-shadow lean run` as its first pass after the boot;
a build tree last used three days ago is weighed as eight days idle,
passes the tree's seven-day bar,
and is removed;
its next build compiles from scratch.

### What it gives up, and what it costs to build

It gives up exactly what the answer gave up,
in that record's words:
"a clock set forward by days before the tool's first pass,
before a reboot,
or on a machine with no state folder can make a pass delete things that look old only because of the step,
and no line says so."
It costs nothing to build,
and it is the state the bar accepts today.

## Way B: withhold in the three states while the flag reads unsynchronized

### What a pass reads and when

The same two clocks,
plus one read of the kernel's flag through an `adjtimex` call whose `modes` is 0,
which the measured program takes as an ordinary user
([the flag measurement][],
"What a reading is",
and "The program",
which checks the call's 208-byte block).
The read is taken only where the pass is about to take one of the three no-earlier-reading arms,
so a pass with an intact record and two clocks that agree never asks the kernel.

### What it removes, withholds and prints, and what it stores for good

When the flag reads unsynchronized,
the pass answers "keep everything":
nothing is judged,
no mechanism removes or retires anything,
and the position a long pass recorded stays where it was (`src/lean_run/mechanism_dispatch.rs:106-120`).
It prints one line per mechanism and one clock line,
and a second clause has to be written for this reason.
It writes no `lean-clock`,
and this is the load-bearing part:
the next pass therefore takes the same no-earlier-reading arm and withholds again,
so the withhold lasts until a time service clears the flag.
It stores nothing new for good.
The withhold is the record left as it was,
and the first pass after the flag clears writes a record from that moment.

### The measured states by name

In the first seconds of a boot,
every pass inside the window withholds,
which is up to 14.64 s of a boot with a right clock (state A).
The unit starts at login (this page's section "When a pass runs after a boot"),
so on an ordinary workstation no pass falls there and this costs nothing.

On a machine with no time service,
the withhold never ends (state E:
1200 readings,
all unsynchronized),
so a machine whose clock is right never cleans again,
and the only way out is a time service.

For a clock a person just put right,
the withhold persists,
because a hand write sets the flag and the kernel clears it only for a privileged caller that does not ask for it
([the flag measurement][],
"What the kernel says,
with the lines read",
"Cleared";
and state H in "What the readings show").

For a time service that stopped,
the pass reads no flag where an intact record's two clocks agree,
so it removes as today;
and in state C the flag read synchronized for the 19 s before the step anyway.

For the case the measurement could not build,
the pass is blind,
because the flag reads synchronized.

### One example

The state D shape:
a machine whose clock came back five days ahead reboots,
its time service puts the clock right 461.8 s into the boot,
and a build tree last used three days ago is on the disk.
The pass the service starts at login comes minutes after that clear,
so it withholds nothing and the tree is kept on its real age;
a pass inside the 461.8 s window would have withheld every mechanism and printed the keep-everything lines instead.

### What it gives up, and what it costs to build

It gives up the cleanup on any machine whose clock no time service has vouched for,
and a person's own correction does not lift the withhold.
It costs a read of the flag in a new module,
with `libc` already in the catalog (`rust-catalog.toml:85`) and in the lockfile (`Cargo.lock:325-328`),
and the sibling crate's raw call to copy (`package/search-shadow/cli/src/priority.rs:99`);
one arm in `judge_this_pass` (`src/lean_clock.rs:590`);
a second clause for the gate;
and controls that state a reading rather than step a clock,
as `install` does (`src/lean_clock.rs:739`).

## Way C: read the flag on every pass and withhold whenever it is set

### What a pass reads and when

The flag on every pass,
beside the record,
so the gate applies at the arm whose two clocks agree as well as at the three.
The kernel's bit is then the memory,
and nothing new is stored.

### What it removes, withholds and prints, and what it stores for good

As Way B,
except that a pass whose two clocks agree also withholds when the flag is set.
The record is written on every pass,
withholding or not,
so the record's own memory of the two clocks stays current and the kernel's bit is the only memory of a clock having
been vouched for.

### The measured states by name

In the first seconds of a boot,
as Way B,
and additionally any pass whose record is intact withholds,
but only if a pass falls in the window.

On a machine with no time service,
every pass withholds,
including passes whose record is intact and whose clocks agree,
so it stops the cleanup in a state Way B keeps cleaning.

For a clock a person just put right,
it withholds,
as Way B.

For a time service that stopped,
the kernel sets the flag by itself after 8 h 53 min with no discipline update
([the flag measurement][],
"What the kernel says,
with the lines read",
"Set"),
so a workstation whose network went away for a workday stops cleaning with a clock that is only drifting.

For the case the measurement could not build,
it is blind.

### One example

A workstation whose time service was never installed and which has run the cleanup for a month,
so `lean-clock` is intact and the two clocks agree on every pass.
The flag reads unsynchronized on every pass (state E),
so every pass withholds;
a tree last built eight days ago,
correctly past its bar,
is never removed,
and the journal repeats the keep-everything lines.

### What it gives up, and what it costs to build

It gives up the cleanup in states where the flag is set and the clock is right:
a service stopped past 8 h 53 min,
a machine with no service at all,
and a caller that turns the kernel's phase-locked loop off
(`kernel/time/ntp.c:688-692`,
quoted in [the flag measurement][],
"What the kernel says,
with the lines read",
"Set").
It gains one catch the two-clock rule cannot make:
two steps between two passes that cancel within the 60 s tolerance (`src/lean_policy.rs:64`) net to nothing,
so the clocks agree while files written under the stepped clock look older,
and the flag,
set by both writes,
would withhold.
It costs Way B's read with the gate moved to every pass,
and no change to the record.

## Way D: withhold in the three states, and let a person's word end the withhold

### What a pass reads and when

As Way B,
plus a new command that writes a vouch record in the state directory:
the wall second and this machine's boot second at which a person ran it.
A pass withholds while the flag reads unsynchronized and no vouch covers this boot,
and a vouch covers this boot while the machine's boot clock has not gone backwards since it was written
and the two clocks still agree,
so a step after the vouch puts the pass back to withholding.

### What it removes, withholds and prints, and what it stores for good

As Way B,
and it stores the vouch file for good:
one name beside `lean-clock`,
with two numbers a person can read.
A pass that honours a vouch prints one line naming the wall second it was given at.

### The measured states by name

In the first seconds of a boot,
it withholds until a time service syncs or a person vouches,
and a person who knows the clock is right runs one command.

On a machine with no time service,
the person vouches once after each boot and the tool cleans,
so the flag's silence no longer stops it (state E).

For a clock a person just put right,
the correction and the vouch are one act,
so the tool cleans on the clock they just set (state H).

For a time service that stopped,
as Way B,
with the vouch available if a person would rather clean on the clock they know.

For the case the measurement could not build,
the vouch is only as good as the person's check,
so a person who vouches for a clock a bad service set makes the tool remove on it.

### One example

The machine with no time service:
its build tree was last used three days ago and the pass withholds.
The person checks the clock against their watch,
runs the vouch command,
and the next pass weighs the tree at three days and keeps it;
a week later the same pass removes a tree last built eight days ago.

### What it gives up, and what it costs to build

It gives up the guarantee to a person's judgement:
a vouch for a wrong clock removes on it,
and a person who never learns the command keeps the cleanup stopped.
It costs Way B plus one command (a new arm of `LeanAction`,
`src/cli.rs:164`,
dispatched from `src/lean_command.rs`),
a record and its reader,
and controls for the invalidation rule.

## Way E: withhold in the three states, and let the withhold expire after a span

### What a pass reads and when

As Way B,
plus the wall second the withhold began.
A withholding pass records that second as a fourth line in `lean-clock`,
which a version that does not know the line skips (`src/lean_clock.rs:393`),
and when the wall clock has moved past the span since then the pass weighs ages against the raw wall clock again
and prints a line saying the withhold expired and which clock it weighed.

### What it removes, withholds and prints, and what it stores for good

It removes as today once the span has passed,
and it stores the withhold's start in `lean-clock` in addition to the three numbers.

### The measured states by name

In the first seconds of a boot,
it withholds inside the window only,
and a span of minutes covers both measured boot cases (14.64 s in state A,
461.8 s in state D).

On a machine with no time service,
it withholds for the span,
then cleans on the right clock with a line saying so.

For a clock a person just put right,
it withholds for the span,
then cleans (state H).

For a time service that stopped,
the flag reads synchronized,
so the span is never started.

For the case the measurement could not build,
after the span it removes on a clock a service vouched for and that is wrong,
which is a wrong removal in the state the flag exists for.

### One example

The machine with no time service,
whose clock is right,
and a span of one hour:
the first pass after a boot withholds,
the passes after the hour weigh ages again,
and a tree last built eight days ago is removed at the first pass after the hour.

### What it gives up, and what it costs to build

It gives up the protection exactly when the clock stays unvouched,
which is the state a step leaves behind on a machine with no time service.
It costs Way B plus a line in the record,
a span in `src/lean_policy.rs` that cites the owner's decision
(the only measured anchor is the 461.8 s worst case of state D),
and the expiry arm.
Every span leaves a moment after which a wrong removal is possible,
so the bar's "no wrong removal in any state" would have to be amended for this way.

## Way F: read the kernel's own error bound instead of the bit

### What a pass reads and when

`maxerror` from the same call,
on every pass where the three-state question is asked.
It is the number `systemd-timedated` builds the "System clock synchronized" line from:
`return txc.maxerror < 16000000;`
([the flag measurement][],
"Who writes those bits in practice",
citing `src/timedate/timedated.c:568-577`).
The rule would withhold while `maxerror` is at,
or above,
a threshold below the ceiling.

### What it removes, withholds and prints, and what it stores for good

As Way B,
with `maxerror` in place of the bit,
and the threshold a shipped constant beside the step's tolerance (`src/lean_policy.rs:64`).
It stores today's record only.

### The measured states by name

In the first seconds of a boot,
`maxerror` reads 16000000 microseconds,
so it withholds (state A's first 17 readings).

On a machine with no time service,
`maxerror` reads 16000000 throughout,
so it withholds forever,
as Way B (state E).

For a clock a person just put right,
`maxerror` reads 16000000 after the step,
so it withholds (state H).

For a time service that stopped,
`maxerror` grows 500 microseconds a second from the last discipline update
([the flag measurement][],
"What the kernel says,
with the lines read",
"Set"),
so this way names the stopped service after minutes rather than after the flag's 8 h 53 min,
which is its one advantage over Way B.

For the case the measurement could not build,
a service that vouches for a wrong clock leaves `maxerror` low,
so it is blind.

### One example

A workstation whose time service was removed a year ago:
`maxerror` reads 16000000 and the pass withholds,
and a tree last built eight days ago is kept,
as in Way C,
until a time service is installed.

### What it gives up, and what it costs to build

It gives up the same cleanup as Way B,
and it rests on a threshold nobody measured on this workstation.
`maxerror` grows at the same 500 microseconds a second while a machine is suspended,
so a laptop resumed after a night may read the ceiling with a right clock
(arithmetic from the growth line quoted in [the flag measurement][],
not a measurement).
It costs Way B's read plus a field,
a constant,
and a measurement round on this workstation before the constant can ship.

## Way G: read the time service's own stamp file

### What a pass reads and when

The existence and modification time of `/run/systemd/timesync/synchronized`,
a file the installed manual describes as "A file that is touched on each successful synchronization"
(`man 8 systemd-timesyncd.service`,
the entry for `/run/systemd/timesync/synchronized`).
It exists on this workstation,
read at 2026-12-01T14:29:40-05:00:
`-rw-r--r-- 1 systemd-timesync systemd-timesync 0 2026-12-01 13:56 /run/systemd/timesync/synchronized`.
A pass would withhold unless the stamp's time is later than the boot's start,
which is the wall clock less the boot clock,
so a time service has synchronized since this machine booted,
and no threshold or span is invented.

### What it removes, withholds and prints, and what it stores for good

As Way B,
with the stamp in place of the bit.
It stores today's record only.

### The measured states by name

In the first seconds of a boot,
the stamp is absent until a service syncs,
so the pass withholds until then,
which is 15.14 s in state A and 461.8 s in state D.

On a machine with no time service,
the stamp never appears,
so the pass withholds forever,
as Way B (state E).

For a clock a person just put right,
the stamp is stale or absent,
so the pass withholds (state H).

For a time service that stopped,
the stamp's time is older than the stop,
so a pass can say that a service last synchronized two days ago,
which is the gap the flag leaves,
and this is the one way here that names the stopped service with no threshold.

For the case the measurement could not build,
a fresh stamp for a wrong clock leaves it blind.

### One example

A workstation whose time service stopped on Friday and whose pass runs on Sunday:
the stamp dates from Friday,
the pass withholds,
and a tree last built eight days ago is kept.
A person reads the line,
sees the service stopped,
and starts it.

### What it gives up, and what it costs to build

Only `systemd-timesyncd` writes that file,
so a machine running `chrony` has none and the way needs a second implementation or a fallback to the flag,
and the file lives on a tmpfs,
so after a boot it says nothing until a sync.
It costs one file read,
one rule,
and tests that state a stamp file in a fixture directory.

## Way H: compare the wall clock with the hardware clock

### What a pass reads and when

`/sys/class/rtc/rtc0/since_epoch`,
which on this workstation read `1796153380` at 2026-12-01T14:29:40-05:00,
the same second as `date +%s`.
A pass would withhold while the two differ by more than a tolerance.

### What it removes, withholds and prints, and what it stores for good

As Way B,
with the hardware clock in place of the bit.
It stores today's record only.

### The measured states by name

In the first seconds of a boot,
the kernel sets the clock from the hardware clock
([the flag measurement][],
"The machine,
and the clock it boots on":
`rtc_cmos PNP0B00:00: setting system clock to 2026-12-06T16:24:30 UTC`),
so in the state D shape the two agree while the clock is five days ahead,
and the pass sees nothing.

On a machine with no time service,
the kernel writes the hardware clock only while the flag is clear
([the flag measurement][],
"Who writes those bits in practice",
the `sync_hw_clock` sentence),
so on such a machine the hardware clock is never written and drifts,
and the pass would withhold only after days of drift.

For a clock a person just put right,
a hand step does not write the hardware clock,
so the two differ and the pass withholds on a clock that is right.

For a time service that stopped,
they agree until the kernel's next hardware-clock write stops with the flag,
which is a timing nobody measured here.

For the case the measurement could not build,
they agree,
so it is blind.

### One example

The state D shape,
with a build tree last used three days ago:
the machine reboots on a hardware clock five days ahead,
its time service puts the wall clock right at 461.8 s,
and the hardware clock is still five days ahead until the kernel next writes it,
so a pass that compared the two would withhold after the clock was already right,
keeping a tree that was only three days idle.

### What it gives up, and what it costs to build

It cannot see the reboot state at all,
because the clock it compares came from the clock it compares against,
and it withholds on a hand-corrected clock.
It costs one file read,
but the semantics rest on the kernel's own hardware-clock write timing,
which nobody measured on this workstation,
so it cannot be weighed today.

## Way I: read the flag in the three states and only print a line

### What a pass reads and when

As Way B,
in the same three arms,
and withholds nothing.

### What it removes, withholds and prints, and what it stores for good

It removes as Way A.
It prints one line in the summary before any mechanism runs
(`src/lean_run.rs:267`,
`src/lean_command.rs:245-247`),
saying that this pass weighed every age against a clock no time service had vouched for.
It stores today's record only.

### The measured states by name

In the first seconds of a boot,
it prints one line on any pass that falls in the window.

On a machine with no time service,
it prints one line on every pass,
which is a line a minute in the journal.

For a clock a person just put right,
it prints one line on every pass until a service syncs.

For a time service that stopped,
the flag reads synchronized,
so nothing is printed and the removal happens unremarked.

For the case the measurement could not build,
nothing is printed,
because the flag reads synchronized.

### One example

The owner's own example with a line:
the tree last used three days ago is removed as eight days idle,
and the summary line before the removals says the ages were weighed against a clock no time service had vouched for,
so a person reading the journal afterwards can tell why.

### What it gives up, and what it costs to build

It prevents no removal,
so it narrows only the half of the owner's answer that says "and no line says so".
It is the smallest change that reads the flag:
the read and one clause in the clock's lines.

## What nobody measured

- Whether the flag reads synchronized while the clock is wrong.
  The one shape that would produce it,
  a time service itself told a wrong time,
  was not built
  ([the flag measurement][],
  "What the readings do not show"),
  so every way in this page is blind to it.
- What a time service installed with no reachable source reads over hours.
  State D had no reachable `chrony` source and a `systemd-timesyncd` that cleared the flag at 461.8 s,
  and state E had no service installed at all.
  The middle state,
  a service present and unable to sync for a workday,
  is the state that decides what Ways B,
  C,
  F and G cost on a laptop taken off the network,
  and it was not produced.
- How long a withhold would last on this workstation.
  The unit starts at login and an idle pass here costs at least 27 minutes (`src/lean_policy.rs:141-145`),
  so a pass inside a boot's first 15 s is unlikely,
  but no pass on this workstation was timed against a boot,
  and no reading of its flag was taken.
- The healthy range of `maxerror` on this workstation over a day,
  over a suspend and over a network outage,
  which is the threshold Way F would ship.
- Whether this workstation's hardware clock is written by the kernel on the schedule the kernel source implies,
  and how far it drifts with no time service,
  which is what Way H would rest on.
  One read of `/sys/class/rtc/rtc0/since_epoch` agreed with `date +%s`,
  and that is one moment,
  not a rule.
- What one `adjtimex` read costs.
  The pass's own measured costs are 0.052 s for a pass with nothing to do
  and at least 27 minutes for an idle pass here (`src/lean_policy.rs:133-145`),
  which is arithmetic beside a syscall,
  not a measurement of the syscall.
- How often the three states occur on this workstation:
  no count of removed state directories,
  of first passes or of boots with a wrong clock exists in the repository.
- What a pass inside a time namespace reads of `/proc/uptime`.
  [the flag measurement][] records that a time namespace offsets `CLOCK_MONOTONIC` and `CLOCK_BOOTTIME`
  and not `CLOCK_REALTIME`,
  read from the source and not measured,
  and the existing record reads `/proc/uptime`.

## Ranking

Ranked for the workload the tool has:
one person's workstation whose build folders it cleans from a systemd user unit,
with the bars named in this page's section "The question".
Effort to build is stated with each way and is not a reason for a place.

1.  Way D,
    withhold in the three states and let a person's word end it.
    It protects every measured state that can be protected and keeps cleaning on a machine whose clock is right
    but that no time service vouches for.
2.  Way B,
    withhold in the three states and end it when a time service syncs.
    It protects the same states with nothing new stored,
    and it stops cleaning on the machine D keeps cleaning,
    which is why it ranks below D.
3.  Way C,
    read the flag on every pass.
    It protects the same states,
    and one narrow case more (two steps that cancel between two passes),
    but it also stops cleaning where the flag is set with a right clock,
    which B keeps,
    so it ranks below B.
4.  Way F,
    the kernel's error bound instead of the bit.
    It stops cleaning in the same states as B,
    and it rests on a threshold nobody measured on this workstation,
    where C rests on the bit the measurement read in every state,
    so it ranks below C.
5.  Way G,
    the time service's stamp file.
    It names a stopped service with no invented threshold,
    which F cannot do without one,
    but only `systemd-timesyncd` writes the file,
    so on a machine running `chrony` it protects nothing at all,
    which is why it ranks below F.
6.  Way E,
    the withhold that expires.
    It cleans everywhere,
    which the ways ranked before it do not,
    and it removes on an unvouched clock once the span passes,
    which is the wrong removal the bar counts,
    so it ranks below G.
7.  Way I,
    read the flag and only print a line.
    It prevents nothing,
    and it names the state in the log ahead of the removals,
    which is more than A gives and less than every withhold,
    so it ranks below E.
8.  Way A,
    leave the tool as it is.
    It delivers exactly the removals the bar accepts and says nothing about them,
    so it ranks below I.
9.  Way H,
    compare the hardware clock.
    It cannot see the reboot state,
    where the clock came from the hardware clock,
    and nothing else about it was measured,
    so it ranks below A,
    which at least delivers the accepted behaviour.

## Questions for the owner

Two questions,
and the second is asked only if the first chooses a withhold.
Each option is written whole,
so it can be asked without this page,
and the options stand in the order this page ranks them.

### Question one: does a pass read the flag, and what does it do with the reading

#### Withhold in the three states, and end it on your own word (Recommended), Way D

How it works:
a pass that has no earlier reading of the clock reads the kernel's flag for an unsynchronized clock;
while the flag is set and no vouch covers this boot it judges nothing,
removes nothing and prints one line per mechanism;
a new command writes a vouch holding the wall second and the boot second it was given at,
and the withhold ends while that vouch covers this boot and the two clocks still agree.
Stores for good:
the vouch file beside `lean-clock`,
plus today's record.
Gives up:
a vouch for a wrong clock lets a pass remove on it,
and a person who never learns the command keeps the cleanup stopped.
Example:
a machine with no time service,
its build tree last used three days ago;
the person checks the clock,
runs the vouch command,
and the next pass keeps the tree on its real age.

#### Withhold in the three states, and end it when a time service syncs, Way B

How it works:
the same read and the same withhold,
and the pass writes no record while it withholds,
so it withholds until a time service clears the flag.
Stores for good:
nothing new,
because the withhold is the record left as it was.
Gives up:
the cleanup on a machine whose clock is right but that no time service has ever vouched for,
and a hand correction does not lift it.
Example:
a machine with no time service and a build tree last used three days ago;
every pass withholds and the tree is never weighed until a time service is installed.

#### Read the kernel's reading on every pass, Ways C and F

How it works:
every pass reads the kernel's reading and withholds while it says no time service has vouched for the clock,
whether or not the pass has an earlier reading of it.
Stores for good:
today's record only.
Gives up:
the cleanup whenever the reading is bad and the clock is right,
which includes a workstation whose time service stopped for nine hours
and a clock a person has just put right.
Example:
a workstation whose network went away for a workday;
the pass keeps a tree last built eight days ago that the person wanted removed.

#### Read it and print a line, withholding nothing, Way I

How it works:
the pass reads the flag where it has no earlier reading,
removes as today,
and prints one line before the removals saying the ages were weighed against a clock no time service had vouched for.
Stores for good:
today's record only.
Gives up:
nothing is prevented;
the line arrives after the decision it describes and cannot stop a removal.
Example:
the owner's own example,
with the tree removed and the state named in the same pass's summary.

#### Leave the tool as it is, Way A

How it works:
the tool does not change,
and the three states stay stated limits of the bar.
Stores for good:
`lean-clock` as today,
and the decision record's sentences.
Gives up:
what the answer already says it gives up,
and no line says so.
Example:
the owner's own example,
in which the tree is removed and the next build compiles from scratch.

### Question two, only if the answer withholds: how may a withhold end

#### On a person's command (Recommended), Way D

How it works,
what it stores for good and what it gives up:
as the first option of question one.
Example:
as the first option of question one.

#### By itself after a span, Way E

How it works:
the withholding pass records the wall second the withhold began,
and when the span has passed the pass weighs ages against the raw wall clock again and says so in one line.
Stores for good:
that second as a fourth line in `lean-clock`,
plus today's record.
Gives up:
the protection once the span has passed,
which is a wrong removal in the state the flag exists for.
Example:
a machine with no time service and a span of one hour;
the tree last used eight days ago is removed at the first pass after the hour.

#### Never, only a time service, Way B

How it works,
what it stores for good and what it gives up:
as the second option of question one.
Example:
as the second option of question one.

## What a yes narrows in the decision record

The owner's answer of 2026-12-01 chose "Accept as stated limits (Recommended)",
whose option text ends:
the bar then reads "no wrong removal in any state,
except the mount-point state and these three".
Its "Gives up" line reads:
"a clock set forward by days before the tool's first pass,
before a reboot,
or on a machine with no state folder can make a pass delete things that look old only because of the step,
and no line says so."
Its last sentence reads:
"Closing the states later,
if that measurement shows a way,
stays open,
and it would narrow this answer and not undo it."

- A yes to Way D,
  B or C narrows that "Gives up" for the state where the flag reads unsynchronized,
  and the bar's exception narrows to the states the flag reads synchronized:
  the stopped service and the case the measurement could not build.
- A yes to Way E narrows it only for the length of the span.
- A yes to Way I narrows only the "and no line says so" half.
- A yes to Way A narrows nothing,
  and the answer stands as recorded.

## References and citations

- [the flag measurement][],
  `package/cargo-shadow/cli/doc/whether-the-kernels-synchronized-clock-flag-shows-a-clock-stepped-by-hand-2026-12-01.md`,
  every number and every kernel line this page quotes about the flag.
- [the clock-states answer][],
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "One answer of 2026-12-01T09:11:48-05:00:
  the clock states no pass can tell are stated limits of the cleanup's bar".
- [how a pass tells its own clock][],
  `package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md`,
  the rule this page proposes to join.
- `package/cargo-shadow/cli/README.md:3056-3115`,
  the tool's own account of the rule and the three stated limits.

[the flag measurement]: ../../package/cargo-shadow/cli/doc/whether-the-kernels-synchronized-clock-flag-shows-a-clock-stepped-by-hand-2026-12-01.md
[the clock-states answer]: ../decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md
[how a pass tells its own clock]: ../../package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md
