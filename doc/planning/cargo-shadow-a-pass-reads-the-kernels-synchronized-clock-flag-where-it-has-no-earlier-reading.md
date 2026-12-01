# cargo-shadow: whether a pass reads the kernel's flag where it has no earlier reading

**Unapproved and non-final.**
This revision was written on 2026-12-01 by the Pi planning round on the branch `docs/planning-cargo-shadow-the-clock-flag-proposal-is-corrected-against-its-gate-read-of-2026-12-01-and-the-read-is-kept-beside-it`,
from `main` at `126041bea2`.
It decides nothing,
changes no source file and measures nothing.
The owner declares anything final.

The page it revises was written by a round on the branch `docs/planning-cargo-shadow-whether-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading-is-proposed-with-its-costs`,
from `main` at `62236615ed`,
and merged as `238e2184ef`.
Before any question of that page went to the owner,
a Claude Sonnet model that did not write it read the page whole at the gate.
That read is kept beside this page,
its words unchanged,
at `doc/planning/cargo-shadow-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading-evidence/gate-read-of-2026-12-01-a-second-pass-read.md`,
and it is a second pass by another model and no independent review,
as its own head says.
This revision takes its 21 corrections,
C1 to C21,
one at a time in this page's section "What the gate read of 2026-12-01 found,
and what this revision did with each".

**Where citations resolve.**
Every `path:line` citation in this page was resolved against the tree of the commit that last merged `origin/main` into this branch,
by a script that printed the line each one names.
A citation beginning `src/` names a file of `package/cargo-shadow/cli`,
one beginning `package/` or `doc/` names a file from the repository root,
`README.md` is the crate's own,
and `Cargo.lock` is `package/cargo-shadow/cli/Cargo.lock`.
Citations into the kernel and into systemd name the lines the measurement page quotes,
which are read there and not here.

**Where quotations come from.**
Every sentence this page calls a quotation was found in its source by a script of this round,
with whitespace collapsed:
67 quotations,
and every one was found.
A quotation of the page this revision revises is checked against `238e2184ef`,
which is that page's committed text,
a quotation of a manual page against that page rendered from the installed manual at version 262,
and the rest against the files named in this page's section "References and citations".

## The question

`cargo-shadow`'s lean pass removes a build unit,
a tree,
a run record,
a toolchain,
a container image or a volume when an age it reads from the file system has passed a bar:
two days for a build unit (`src/lean_policy.rs:50`),
seven days for a tree whose workspace is gone (`src/lean_policy.rs:81`),
twenty-one days for a tree nothing identifies (`src/lean_policy.rs:88`),
fourteen days for a run record (`src/lean_policy.rs:96`),
and seven days for a volume and for a dated nightly (`src/lean_policy.rs:76`).
Those ages are the wall clock's,
so a wall clock set forward by days puts everything past its bar at once.

One rule already answers a step it can see.
Each pass keeps the wall second and this machine's own boot second in `lean-clock` (`src/lean_clock.rs:79`,
`:508-522`),
and the difference of the two moves is the wall clock's step,
which every age of the pass is weighed against (`src/lean_clock.rs:256`).
In three states a pass has no earlier reading to compare with,
so the rule trusts the clock the machine reports:
a first pass,
or one after the file was removed by hand (`src/lean_clock.rs:216`),
a machine that has booted since the last pass (`:232`),
and a machine with no state directory (`:636`).

The three are a stated limit of the bar for turning the cleanup service on.
The owner chose "Accept as stated limits (Recommended)" on 2026-12-01,
recorded in the section "One answer of 2026-12-01T09:11:48-05:00" of [the clock-states answer][],
and the recording session's own prose after that answer ends with the words "Closing the states later,
if that measurement shows a way,
stays open,
and it would narrow this answer and not undo it."
Those words are the session's record text and not the owner's words,
and the option's own text is quoted in this page's section "What a yes narrows in the decision record".

The measurement it names is [the flag measurement][],
merged on `main` as `a54706f8e8`.
It read the kernel's own flag for a wall clock that is not synchronized to a time server,
and the numbers it gives are quoted in this page's section "The measured states,
named".
That page ends by saying that whether a pass reads the flag at all is a design question for the project.
This page lays out the ways worth weighing,
says what each stores and what each gives up,
ranks them for two workloads,
and ends with the questions the owner would have to answer.

## What a pass does with the clock today

A pass reads the wall clock in one place (`src/lean_identity.rs:127`),
and this machine's boot clock from `/proc/uptime` in one place (`src/lean_clock.rs:354`).
No other lean source weighs an age against the raw wall clock:
the control `no_lean_source_weighs_an_age_against_the_raw_wall_clock` fails when one does (`src/lean_no_recursion_tests.rs:369`),
and its allowance list names four names in three files (`src/lean_no_recursion_tests.rs:338-361`).
The fourth is `src/lean_removal/claim_into_trash.rs:78`,
which reads the wall clock to stamp a claim's name in the trash,
and no age is weighed against that stamp.
So the rule covers every age and not every use of the clock.

It keeps three numbers,
`wall`,
`uptime` and `skew`,
in `lean-clock` in this tool's state directory (`src/lean_clock.rs:79`,
`:82`,
`:508-522`),
and it answers every mechanism through one judgement per process (`src/lean_clock.rs:556`,
`:594`,
`:693`).
Five mechanisms weigh ages against that one answer:
`src/lean_run_steps.rs:123` and `:374`,
`src/lean_run_records_glue.rs:58`,
`src/lean_run_trees.rs:324` and `src/lean_run/toolchain_step.rs:207`.

Two behaviours a new reading would have to join:

- A pass that may weigh no age answers `keeps_everything` true (`src/lean_clock.rs:693`),
  and every mechanism then prints one line instead of its counts (`src/lean_run/mechanism_dispatch.rs:76-78`,
  the gate at `:106-120`),
  and so does `lean records` (`src/lean_command.rs:257-263`).
  Today the only reason for that answer is a `lean-clock` that is there and cannot be read (`src/lean_clock.rs:613`),
  and the clause it prints says so in named words (`src/lean_clock.rs:707-712`):
  "nothing is judged and nothing is removed:
  the record of the two clocks could not be read,
  so this pass cannot tell whether the wall clock is ahead of the clock these ages were written on".
  A second reason for the same gate needs a clause of its own,
  or the existing one tells a false story.
- The clock lines are printed before any mechanism runs (`src/lean_run.rs:267`,
  and `src/lean_command.rs:245-247` for the records command),
  so what a pass says about the clock reaches a reader ahead of the counts that rest on it.
  The side of that which the gate read corrected:
  the decision to trust the clock is made before the line is printed,
  so a line can never arrive before the decision it describes,
  only before the removals.

## When a pass runs after a boot

The cleanup is one systemd user service and no timer.
The unit is rendered by `src/lean_service_units.rs:97-135`:
`Type=simple` (`:113`),
`ExecStart=<binary> lean run` (`:116`),
a `RuntimeMaxSec` of the run's deadline plus thirty minutes (`:118`,
`:82`,
and `src/lean_policy.rs:185` for the deadline itself),
`Restart=always` (`:119`),
`RestartSec={pause}s` (`:120`,
and `src/lean_policy.rs:152` for the sixty seconds),
and `[Install] WantedBy=default.target` (`:129`).
The installer writes it into `~/.config/systemd/user` (`src/lean_command.rs:161`),
enables it with `systemctl --user enable --now` (`src/lean_service_units.rs:270`),
and removes the file of the once-a-day timer the older install wrote,
writing no timer again (`:73`,
`:260-267`).
The tool's README says the same in one sentence:
"It is installed for `default.target`,
so the user's manager starts it at login" (`README.md:2799-2800`).

So after a boot the first pass runs when the user manager starts the unit at login,
and nothing of this tool runs before that:
there is no system unit and no timer,
and the installer enables no lingering.
Each pass then ends on its own deadline and the next starts sixty seconds later,
so a withhold is not one wait until tomorrow:
it is a loop of short passes a minute apart.

What that costs is settled in this page's section "What nobody measured" and not here,
because it was not timed:
the gate read found that a withheld pass still lists checkouts,
measures disk space,
reads the progress record,
the mount record and the pins before the gate (`src/lean_run.rs:184-281`),
and that an idle pass on this workstation costs at least 27 minutes (`src/lean_policy.rs:146`) while an empty one costs 0.052 s (`:136`).
Which of the two a withheld pass resembles was not measured,
and the earlier page's use of the 27 minutes to argue that no pass falls in a boot's early seconds was wrong:
the pass starts when the manager reaches `default.target`,
which the gate read read once as 24.9 s into a boot,
and that is later than the 15.14 s of a measured right-clock boot but says nothing about this workstation's own first sync.

## The measured states, named

The five states are read here from [the flag measurement][],
with the section each number comes from,
and with that page's own limits carried in rather than left behind:
one provider,
one image,
one kernel,
one time service (`chrony`).
`systemd-timesyncd` appears in 11 readings of one state and as the absent service of another,
`ntpd` and `openntpd` were not measured at all,
and a bare metal machine was not.
This workstation runs `systemd-timesyncd`,
so its own service is the one the measurement saw in 11 readings.

In the first seconds of a boot,
with a right clock,
`STA_UNSYNC` was set before any program could run:
17 of that boot's 125 readings read unsynchronized,
the last at 14.64 s of boot,
and the first reading to see the clear read synchronized at 15.14 s ("The readings",
"State A:
a boot with the time service running").
So the clear lies between those two readings,
and it is one boot of a rented machine whose service had a reachable source at once.

On a machine with no time service,
all 1200 readings over 600 s read unsynchronized,
readings 11 minutes into that boot still did,
and the clock was right,
drifting by less than the millisecond the readings can show over ten minutes ("The readings",
"State E:
a machine whose time service is not installed and whose other one is masked").

For a clock a person just put right,
the flag read unsynchronized in all five readings:
before a hand step,
after it,
and after the clock was put back by hand to the time it had held ("The readings",
"State H:
a clock put right by hand with no time service";
"What the readings show":
"Putting the clock right by hand does not clear it").

For a time service that stopped,
twenty readings over 19 s with no time service running all read synchronized,
and the kernel's own `time_maxerror` reaches its ceiling only after 8 h 53 min ("What a pass could conclude in the three states the cleanup cannot tell";
"What the kernel says,
with the lines read",
"Set").
The 8 h 53 min is arithmetic from `kernel/time/ntp.c` and `include/linux/timex.h` and not a measurement:
the run lasted hours,
not nine.
A stopped service and a running service whose sources are unreachable are also not the same state,
and the second was not produced:
this page's section "What nobody measured" keeps it there.

For the cases the measurement could not build,
the measurement names two,
and the earlier page named one.
The first is a time service that is itself told a wrong time,
which the measurement says clears the flag as readily as one told the right one,
and calls "the one case this page cannot speak to" ("What a pass could conclude in the three states the cleanup cannot tell").
That is an assertion there and not a reading.
The second is a machine whose clock was already wrong when its service started and whose service then slewed it,
which the measurement also did not produce ("What the readings do not show").
The second is the more realistic way for a clock to be wrong while the flag reads synchronized,
because it needs no bad server.

Two shapes the tool's three states take are measured beside those five:

- A reboot with the clock five days ahead and no reachable source:
  924 of 935 readings read unsynchronized,
  the last of them 468.43 s into that boot,
  the clock was five days ahead,
  and a time service put both right in the same reading ("The readings",
  "State D:
  a reboot with the clock five days ahead and no reachable time source").
  The clear came when the round removed `chrony` altogether at 16:32:15,
  and the `systemd-timesyncd` that the systemd upgrade had installed started in its place.
  So 468.4 s is how long that window lasted in that experiment,
  and it ended at the experimenter's own change of time service.
  No measured boot with a wrong clock and a reachable time source exists,
  and the earlier page's 461.8 s was a span from that boot's first reading,
  not the length of the state.
- A hand step with the time service running:
  the flag changed in the same 108 ms as the clock,
  and with the service's `makestep` window spent the clock stayed five days wrong for the whole 20 minutes measured,
  the service slewing at about 9 per cent of real time ("The readings",
  "State B:
  five days by hand,
  the time service running").
  Two months to correct is arithmetic from that measured rate,
  not a measurement.

## The reading cannot tell nobody ever vouched from somebody stepped it

This is the fact that shapes every way,
and it is in the measured numbers rather than in an opinion.

In a state nobody can call wrong and in a state somebody made wrong,
the kernel's status bit and error bound read the same.
State A's first 17 readings,
state D's boot,
state E's whole boot,
and every reading from a hand step until a time service's own write in states B,
C,
G and H read `STA_UNSYNC` with `maxerror=16000000` ("The readings",
the six state sections;
and "What a pass could conclude",
where the page says the flag says nothing about how wrong the clock is).
The clause is from the step until the service's own write,
and not every reading after a step:
state G's 809 readings after the service put its clock back read synchronized,
and state C's 172 readings after the service restarted read synchronized.
Only the readings at each state's edges were kept:
[the clock flag readings of the rented machine](the-clock-flag-readings-of-the-rented-machine-2026-12-01.tsv) holds 35 rows,
the raw logs are not in the repository,
and the middle readings' `maxerror` values are therefore not quoted anywhere.

No range of healthy `maxerror` is established by these numbers either,
which is why no way in this page rests on one:
the kept rows include `0` and `2500` in the reading in which `systemd-timesyncd` cleared state D's flag,
`9124` in state G after the service put the clock back,
and `15551` after `chrony` restarted in state C.

So no reading of the kernel's own numbers separates two cases:
"no time service has ever vouched for this clock",
and "somebody wrote this clock and no service has vouched for it since".
That sentence is about the kernel's numbers and nothing else:
two other unprivileged readings this machine offers,
the time service's stamp file and the hardware clock,
do separate the two for one service and one clock,
and this page's section "Every unprivileged reading of the clock's standing that this machine offers" lists them.
Every way that withholds on the kernel's numbers therefore also withholds on a machine whose clock is right,
and the ways differ in what ends that withhold:
a time service's own write,
a person's word,
a span,
or nothing.

## What keeps the next pass in the state of having no earlier reading

The first correction the gate read made is one of mechanism and not of wording.
The earlier page defined its withholding ways as writing no `lean-clock`,
and said that "the next pass therefore takes the same no-earlier-reading arm and withholds again",
and that "the withhold lasts until a time service clears the flag".
The first half is true only where there is no record at all.
It is false wherever a record from an earlier boot is still in the state directory,
which is the boot arm,
and that is the arm most of the point is about.

### What a pass does today when the record is one boot old

The two arms are in `judge` (`src/lean_clock.rs:179`).
The boot arm is this,
quoted whole (`src/lean_clock.rs:232-247`):

```rust monochromatic-lint-skip-rustdoc
// package/cargo-shadow/cli/src/lean_clock.rs, the boot arm of `judge`
if boot_now < before.uptime {
    let lines: Vec<String> = if before.skew == 0 {
        Vec::new()
    } else {
        vec![format!(
            "the clock: the machine has booted since the last pass, so the {} this tool was counting as the wall clock's step are forgotten and every age is weighed against the clock the machine booted with; if that clock is not right, no pass can tell and every age it reads is that much too old",
            days(before.skew)
        )]
    };
    return Judgement {
        now: wall_now,
        skew: 0,
        keeps_everything: false,
        lines,
    };
}
```

Read for a TypeScript reader:
`boot_now` and `before.uptime` are two whole seconds,
the boot clock this pass read and the one the record kept,
and `boot_now < before.uptime` is true exactly when this boot's clock is behind the record's,
which is all a reboot leaves.
`Vec<String>` is TS's `string[]`,
`Vec::new()` is `[]`,
and `vec![format!(...)]` is `[`${...}`]`:
`{}` is a placeholder filled by `days(before.skew)`.
`Judgement` is the record of this pass's answer,
and the `return` hands it back with `now` set to the wall clock,
`skew: 0` because two clocks cannot be compared across a boot,
`keeps_everything: false`,
and the line only when a step had been counted.

So the arm fires only while this boot's uptime is still below the stale record's uptime.
A withholding pass is short and the next starts about sixty seconds later (`src/lean_service_units.rs:120`),
so uptime climbs.
When it has passed the stale record's uptime,
the arm above is false and the pass falls through to the step arm (`src/lean_clock.rs:256`):

```rust monochromatic-lint-skip-rustdoc
// package/cargo-shadow/cli/src/lean_clock.rs, the step the pass counts
let moved: i64 = (wall_now - before.wall) - (boot_now - before.uptime);
```

`i64` is a 64-bit signed integer,
and the line is one subtraction of two differences:
how far the wall clock moved since the record,
less how far the boot clock moved since the record.
Across a reboot,
`wall_now - before.wall` is the time from the record to the old boot's end plus the downtime plus this boot's elapsed time,
and `boot_now - before.uptime` is minus the whole of the old boot,
so `moved` is the old boot's last uptime plus the downtime:
days,
on a machine that had been up for days.
That is greater than the sixty-second tolerance (`src/lean_policy.rs:65`),
so the forward arm runs:
it counts `skew = before.skew + moved`,
weighs every age against `wall_now - skew`,
which is a clock days before the real one,
writes that skew into the record,
and says the wall clock moved forward by that many days.
And it never reads the kernel's flag,
because the flag was only ever read on the three arms.

What that leaves is worse than a withhold that ends.
Every age is weighed against a clock days early,
so nothing that should be removed is removed,
which is silent under-removal rather than a wrong removal,
and the next pass and every pass after it finds the two clocks agreeing with that skew counted (the agree arm,
`src/lean_clock.rs:326-340`),
so the tool goes on keeping everything the step made look old until a person removes `lean-clock`.
The withhold does not end at a service's write in that state;
it ends at the boot clock passing a number,
and what replaces it is not the rule the tool is documented to have.

The two other no-earlier-reading arms have the fault only if the withhold writes a record,
which is why every repair below suppresses that write:
today the pass saves a record on every pass with a state directory,
the first pass included (`src/lean_clock.rs:653-659`).
With the write suppressed,
the first-pass arm (`src/lean_clock.rs:216-223`) has no record to leave,
so the next pass is a first pass again,
and the no-state-directory arm (`:636`) returns before the save,
so there is never a record there.
So the fault is exactly one:
a record left across a boot,
which is the one case a withhold without a write leaves behind.

Every repair below therefore has to do two things,
and the second is easy to miss:
it has to keep the next pass in the withhold state,
and it has to stop `judge_this_pass` from saving a fresh record while the withhold holds (`src/lean_clock.rs:653-659`,
the `save_record` call at `:658`).
Without the second,
the withhold lasts exactly one pass:
the next pass would read a record from this boot,
find the two clocks agreeing,
and never ask the kernel at all.

### Two facts every repair is weighed against

- The record's parser skips a line whose tag it does not know rather than reading it as a fault (`src/lean_clock.rs:374`).
  A new line in `lean-clock` is therefore invisible to every release that does not know it,
  which is what makes a marker line cheap,
  and also what makes it useless after a downgrade.
- A machine with no state directory has nowhere to keep any of this (`src/lean_clock.rs:636`).
  In that state every way that needs a memory reduces to the first-pass arm,
  and this page says so in each such way instead of pretending otherwise.

### The repairs worth weighing

Each repair says how it works,
what it stores for good,
what it gives up,
and which of the five measured states it behaves differently in.
The five are the states this page's section "The measured states,
named" names:
the first seconds of a boot,
a machine with no time service,
a clock just put right by hand,
a time service that stopped,
and a time service told a wrong time.

#### Repair 1: a marker line inside `lean-clock`

The gate read's own suggestion.

How it works:
a pass that withholds writes the record it would have written,
with the wall second and boot second of this pass,
and one more line saying that the clock was unsynchronized when it last looked,
tagged with a name this version knows and older versions skip.
While that line is present,
`judge_this_pass` reads the kernel's flag on every pass,
before `judge` is called,
and answers "keep everything" with its own clause while the flag is set.
The first pass that reads the flag clear drops the line and continues into `judge`,
which then compares two readings of this boot.
Because the record is rewritten on every withholding pass,
the stale-uptime fault cannot arise:
the boot arm is never reached while the marker is present.

Stores for good:
one line in `lean-clock`,
and nothing else.
No second file,
no format version change.

Gives up:
a person who removes `lean-clock` by hand removes the marker with it and gets today's rule back,
which is also the remedy if the marker is ever wrong;
an older release reads the three numbers it knows and withholds nothing,
so a downgrade ends the withhold silently;
and the existing keep-everything clause ("the record of the two clocks could not be read",
`src/lean_clock.rs:707-712`) becomes false for this second reason,
so `keep_everything_note` has to take the reason and print one of two sentences,
which is a change to two call sites (`src/lean_run/mechanism_dispatch.rs:77`,
`src/lean_command.rs:260`).

In the five states:
it withholds in the first seconds of a boot,
on a machine with no time service,
and after a clock was put right by hand,
as the way that takes it says;
it is not reached for a stopped service or a service told a wrong time,
where the flag reads clear.

#### Repair 2: remove the record on a withholding pass

How it works:
a withholding pass deletes `lean-clock` instead of leaving it,
and writes nothing else.
The next pass finds no record,
which is the first-pass arm,
where the way reads the flag and withholds again,
and again removes nothing.
The memory of the withhold is the kernel's own flag being still set;
nothing of the tool's is kept.

Stores for good:
nothing at all.
It is the only repair that needs no new bytes on disk.

Gives up:
the step the record was counting,
if it was counting one,
which in these arms today is already forgotten at a boot and is never counted on a first pass;
a state directory the pass must still be able to write to,
which means the write the "no record" idea did not have;
and the record's two numbers,
which a person may be reading.
On a machine with no state directory there is no record to remove,
so this repair there is the same as doing nothing,
which is the first-pass arm and is correct.

In the five states:
the same as Repair 1,
except that the record is gone rather than marked,
so the two journal lines that name `lean-clock` name nothing.

#### Repair 3: no memory at all, by reading on every pass

How it works:
the pass reads the flag on every pass,
whatever its record says,
so there is no withhold state to remember:
the kernel's bit is the memory,
and a pass that reads it set withholds and one that reads it clear does not.
This is Way C in this page,
and it is the only repair that needs neither a new line nor a deletion.

Stores for good:
nothing.

Gives up:
the cleanup whenever the bit is set and the clock is right,
which on a machine with no time service is for as long as the machine runs without one (1200 of 1200 readings over 600 s in state E),
and after a hand step until a service writes.
It also reads and withholds where the two-clock rule already knows what to do.

In the five states:
it withholds in all five except the two where the flag reads clear,
and in the hand-corrected state it withholds where the earlier page's ways did not.

#### Repair 4: a marker file of its own beside `lean-clock`

How it works:
exactly Repair 1,
with the state in a file whose name says what it holds,
created by the withholding pass and removed by the first pass that reads the flag clear.
`lean-clock` keeps its three numbers and its format.

Stores for good:
one more file in the state directory,
beside `lean-clock`,
the mount record and the access-time record.

Gives up:
a second file to explain and to remove by hand;
the same downgrade silence as Repair 1;
and one more read before `judge` runs,
which is a cost and not a delivery.

In the five states:
the same as Repair 1.

#### Repair 5: keep the withhold in the service unit, with no memory in the tool

How it works:
the rendered unit gains `ExecCondition=`,
running a new read-only subcommand that exits 1 while the kernel marks the clock unsynchronized.
The installed manual says what that does (`man 5 systemd.service`,
`ExecCondition=`,
version 262):
"when an `ExecCondition=` command exits with exit code 1 through 254 (inclusive),
the remaining commands are skipped and the unit is not marked as failed".
`Restart=always` and `RestartSec=60s` (`src/lean_service_units.rs:119-120`) are what start the unit again about a minute later,
so the read is repeated with nothing kept anywhere.
The tool writes no record on those passes,
because it never runs.

Stores for good:
nothing.

Gives up:
the read then guards the whole pass,
not one arm,
so this is Repair 3's delivery with Repair 3's lockout,
moved into the unit;
a pass a person starts by hand (`lean run`) never sees the condition;
and a machine whose state directory is gone still gets the condition,
which is the one state Repair 1 cannot reach and this one can.
What is not established:
whether systemd restarts a unit whose `ExecCondition=` skipped it under `Restart=always`.
The manual quoted above says the unit is not marked failed and moves from active to inactive,
and `Restart=` is documented as restarting "when the service process exits" (`man 5 systemd.service`,
version 262),
which an `ExecCondition=` skip is not.
So this repair is plausible and unproven,
and it is in this page's section "What nobody measured" with what would have to be run.
The same manual's contrast rules out the other half of the same idea:
a unit-level `Condition...=` "prevent[s] activation entirely",
and nothing re-triggers `default.target`,
so a condition that fails at login would leave the cleanup off until the next login.

In the five states:
it withholds in the three states the condition can see,
and it withholds on a machine with no state directory too.

#### Repair 6: keep the withhold's start and let it expire

How it works:
the withholding pass records the boot second at which the withhold began,
in the record,
and every pass while this boot's uptime less that second is inside the span withholds and asks again.
After the span the pass weighs ages against the wall clock the machine reports,
and says in one line that the withhold expired.
The line is also what keeps the next pass in the withhold state,
so this repair has no stale-uptime fault.

Stores for good:
one line in `lean-clock`,
which a release that does not know it skips.

Gives up:
the protection once the span has passed,
and the span itself has no measured anchor (see Way E below);
it is measured on the boot clock and not the wall clock,
or a second wall step would end it at once.

In the five states:
it withholds inside the span in the first four,
and after the span it removes on a clock the flag does not vouch for.

### Which withholding way takes which repair

The ways are the ones in this page's section "The ways,
one by one".
A way that withholds names one repair here,
and could be built with another at the same delivery except where the row says so.

- Way B,
  withhold and end on the kernel's flag:
  Repair 1.
  The alternatives are Repair 2 (no new bytes,
  at the cost of the record) and Repair 4 (the same behaviour in a file of its own).
- Way C,
  read on every pass:
  Repair 3,
  which is what it is.
  It needs no other repair and has no stale-uptime fault.
- Way D,
  withhold and end on a person's word:
  Repair 1,
  plus the vouch file.
- Way E,
  withhold and let it expire:
  Repair 6.
- Way F,
  the kernel's error bound:
  Repair 1.
- Way G,
  the time service's stamp file:
  Repair 1.
- Way H,
  the hardware clock:
  Repair 1.
- Way K,
  the time service's own report:
  Repair 1.
- Ways A,
  I and J withhold nothing and take no repair.

Repair 5 is not a way's repair but a place the read could live instead of in `judge`,
and it is the only one that reaches a machine with no state directory.

## The ways, one by one

Eleven ways are laid out here.
The first eight were in the earlier page,
corrected;
the last three are the ones the gate read named as missing (Ways J and K and the failure policy,
which is asked as its own question),
and the widening this round added is in the section after them.
Each way states what a pass reads and when,
what it removes,
withholds and prints and what it stores for good,
how it behaves in the five measured states,
one example,
and what it gives up and what it costs to build.
Effort is stated as a cost and is never a reason for a place in the ranking.

### Way A: leave the tool as it is

#### What a pass reads and when

The wall clock and `/proc/uptime`,
at the three no-earlier-reading arms,
and no kernel flag.
In the three states the arm answers `now = wall_now` and `skew = 0`.
The no-state-directory arm writes nothing and prints one line (`src/lean_clock.rs:636-641`),
the first-pass arm prints nothing (`:216-223`),
and the boot arm prints a line only when a step had been counted (`:233-247`).

#### What it removes, withholds and prints, and what it stores for good

It removes everything its bars name,
weighed against the raw wall clock.
It withholds only on a `lean-clock` it could not read (`src/lean_clock.rs:613`).
It stores `lean-clock` with the wall second,
the boot second and the step,
as the record its header names (`src/lean_clock.rs:82`,
`:508-522`).

#### The five states by name

In the first seconds of a boot,
nothing is withheld and nothing is read,
and a step made before the boot is invisible (`src/lean_clock.rs:232-247`).

On a machine with no time service,
nothing is withheld,
and the ages are weighed against a clock measured right to within the millisecond the readings can show over ten minutes (state E).

For a clock a person just put right,
nothing is withheld and nothing is needed,
because the clock is right.

For a time service that stopped,
nothing is withheld,
and the flag would have read synchronized for those 19 s anyway (state C),
so nothing the flag offers is lost here.

For a time service told a wrong time,
the pass is blind,
and blind in the same way as every way below that reads the kernel's own numbers.

#### One example

The example the answer's own option text gives:
a machine whose clock came back five days ahead runs `cargo-shadow lean run` as its first pass after the boot;
a build tree whose workspace is gone,
last used three days ago,
is weighed as eight days idle,
passes that tree's seven-day idle limit,
and is removed;
its next build compiles from scratch.
The seven days are the idle limit of a tree whose workspace is gone;
a tree nothing identifies has twenty-one (`src/lean_policy.rs:88`).

#### What it gives up, and what it costs to build

It gives up exactly what the record says the answer gives up,
in its own words:
"a clock set forward by days before the tool's first pass,
before a reboot,
or on a machine with no state folder can make a pass delete things that look old only because of the step,
and no line says so."
It costs nothing to build,
and it is the state the bar accepts today.

### Way B: withhold in the three states while the flag reads unsynchronized

#### What a pass reads and when

The same two clocks,
plus one read of the kernel's flag through an `adjtimex` call whose `modes` is 0,
which the measured program takes as an ordinary user ([the flag measurement][],
"What a reading is",
and "The program",
which checks the call's 208-byte block).
The read is taken where the pass is about to take one of the three no-earlier-reading arms,
and while the marker line of Repair 1 is present it is taken on every pass.
A pass with an intact record of this boot and two clocks that agree never asks the kernel until it is in a withhold.

#### What it removes, withholds and prints, and what it stores for good

When the flag reads unsynchronized,
the pass answers "keep everything":
nothing is judged,
no mechanism removes or retires anything,
and the position a long pass recorded stays where it was (`src/lean_run/mechanism_dispatch.rs:106-120`).
It prints one line per mechanism and one clock line,
and the second clause Repair 1 names is what the clock line says.
It writes the record with Repair 1's marker line,
so the next pass is in the same state and asks again,
and the withhold ends at the first pass that reads the flag clear.
It stores one marker line in `lean-clock` and nothing else.

#### The five states by name

In the first seconds of a boot,
every pass inside the window withholds,
which is up to 14.64 s of a boot with a right clock (state A) and 468.43 s in the state D shape,
a window that ended at the experimenter's own change of time service.
The unit starts at login (this page's section "When a pass runs after a boot"),
and the gate read read this workstation's `default.target` once at 24.9 s into a boot,
so whether a pass falls inside the window depends on the machine and is not measured here.
A pass that does fall inside it withholds,
and the next starts about a minute later and asks again.

On a machine with no time service,
the withhold never ends while the machine runs without one (state E:
1200 readings,
all unsynchronized),
so a machine whose clock is right does not clean again until a time service runs.

For a clock a person just put right,
the withhold persists until a service writes,
because a hand write sets the flag and the kernel clears it only for a privileged caller that does not ask for it ([the flag measurement][],
"What the kernel says,
with the lines read",
"Cleared";
and state H).
On a machine running `systemd-timesyncd`,
the installed manual says the service "will step the system clock for large offsets or slowly adjust it for smaller deltas" (`man 8 systemd-timesyncd.service`,
version 262),
and the measurement read that the service sends a new request as soon as anyone else changes the clock,
so that withhold should end at the next sync;
how long that is on a machine whose service is slow to poll was not measured.
On a machine running `chrony` with its `makestep` window spent,
state B's twenty minutes show weeks.

For a time service that stopped,
the pass reads no flag where an intact record's two clocks agree,
so it removes as today;
and while it is in a withhold the flag reads clear (state C's 20 readings),
which ends the withhold.

For a time service told a wrong time,
the pass is blind,
because the flag reads synchronized.

#### One example

The state D shape,
with the corrected numbers:
a machine whose clock came back five days ahead reboots,
the clock stays five days ahead for the 468.43 s that window lasted,
and a build tree whose workspace is gone,
last used three days ago,
is on the disk.
A pass inside the window withholds every mechanism and prints the keep-everything lines;
a pass after the service's write keeps the tree on its real age of three days.
If nothing put the clock right,
every pass would withhold until a service did.

#### What it gives up, and what it costs to build

It gives up the cleanup on any machine whose clock no time service has vouched for,
and a person's own correction does not lift the withhold.
A withheld pass still does the run's work before the gate:
it lists checkouts,
measures disk space,
reads the progress record,
the mount record and the pins (`src/lean_run.rs:184-281`),
then prints the five mechanism lines and the clock line,
so a withhold adds at least six journal lines and a pass of the run's own pre-gate work every minute it lasts.
It costs a new module that reads the flag:
`rustix` 1.1.6,
which this crate already depends on (`package/cargo-shadow/cli/Cargo.toml:74`),
declares no `adjtimex` in its source,
while `libc` 0.2.191 declares `pub fn adjtimex(buf: *mut timex) -> c_int` and `struct timex` and the `ADJ_*` and `STA_*` constants,
so a direct `libc` dependency,
which the crate does not have today (`package/cargo-shadow/cli/Cargo.toml:74`;
`libc` is in the lock only transitively,
at `Cargo.lock:324-328`),
and one `unsafe` block,
of which the crate has one in production today (`src/bounded_run_start.rs:460`).
It also costs Repair 1's arm before `judge` (`src/lean_clock.rs:594`),
the two sentences the keep-everything note has to print,
and controls that state a reading rather than step a clock,
which `install` is for (`src/lean_clock.rs:761`).

### Way C: read the flag on every pass and withhold whenever it is set

#### What a pass reads and when

The flag on every pass,
beside the record,
so the gate applies at the arm whose two clocks agree as well as at the three.
The kernel's bit is then the memory,
and nothing new is stored.

#### What it removes, withholds and prints, and what it stores for good

As Way B,
except that a pass whose two clocks agree also withholds when the flag is set.
The record is written on every pass,
withholding or not,
so the record's memory of the two clocks stays current and the kernel's bit is the only memory of a clock having been vouched for.

#### The five states by name

In the first seconds of a boot,
as Way B,
and additionally any pass whose record is intact withholds,
but only while the bit is set.

On a machine with no time service,
every pass withholds,
including passes whose record is intact and whose clocks agree,
so it stops the cleanup in a state Way B keeps cleaning.

For a clock a person just put right,
it withholds,
as Way B.

For a time service that stopped,
stopping the service does not set the flag at all (state C's 20 readings,
all synchronized),
and the kernel sets it by itself only after `time_maxerror` has grown for 8 h 53 min with no discipline update ([the flag measurement][],
"What the kernel says,
with the lines read",
"Set";
arithmetic from the kernel's sources,
not a measurement).
So a machine whose network went away keeps cleaning for those hours,
on a clock that is only drifting,
and then stops.
A service that is running but cannot reach any source is a different state,
and one that was not produced:
whether it sets the flag sooner is in this page's section "What nobody measured".

For a time service told a wrong time,
it is blind.

#### One example

A workstation whose time service was never installed and which has run the cleanup for a month,
so `lean-clock` is intact and the two clocks agree on every pass.
The flag reads unsynchronized on every pass (state E),
so every pass withholds;
a tree last built eight days ago,
correctly past its bar,
is never removed,
and the journal repeats the keep-everything lines.

#### What it gives up, and what it costs to build

It gives up the cleanup in states where the flag is set and the clock is right:
a machine with no service at all,
and a clock a person has just put right,
for as long as either lasts.
Its one gain over the two-clock rule is a deferral and not a repair:
two steps between two passes that cancel within the sixty-second tolerance (`src/lean_policy.rs:65`) net to nothing,
so a step back and then forward leaves the two clocks agreeing while the files written in between look older by the size of the first step,
and the flag,
set by both writes,
withholds while it is set.
A withhold on the flag cannot repair those files' times,
so the removal comes back when the flag clears,
and if the second step cancelled the first the two-clock rule never saw anything.
That is a fourth state a wrong removal can happen in,
outside the three the owner accepted,
and the owner is not told so by this way.
It costs Way B's read with the gate moved to every pass,
and no change to the record.

### Way D: withhold in the three states, and let a person's word end the withhold

#### What a pass reads and when

As Way B,
plus a new command that writes a vouch in the state directory:
the wall second and this machine's boot second at which it was run.
A pass withholds while the flag reads unsynchronized and no vouch covers this boot,
and a vouch covers this boot while this machine's boot clock has not gone backwards since it was written and the two clocks still agree,
so a step after the vouch puts the pass back to withholding.

#### What it removes, withholds and prints, and what it stores for good

As Way B.
When it honours a vouch it writes the record with the marker dropped,
so the withhold ends at that pass and the next pass compares two readings of this boot as an ordinary pass does.
It prints one line naming the wall second the vouch was given at and the command that gave it,
and the withhold line names the command too,
because a person who never learns the command keeps the cleanup stopped.
It stores one more file beside `lean-clock`,
with two numbers a person can read.

#### The five states by name

In the first seconds of a boot,
it withholds until a time service syncs or a vouch is written.

On a machine with no time service,
a vouch is written after each boot and the tool cleans,
so the flag's silence no longer stops it (state E).

For a clock a person just put right,
the correction and the vouch are one act,
so the tool cleans on the clock they just set (state H).

For a time service that stopped,
as Way B,
with a vouch available if a person would rather clean on the clock they know.

For a time service told a wrong time,
the vouch is only as good as the check behind it,
so a vouch for a clock a bad service set makes the tool remove on it.

On a machine with no state directory there is nowhere to keep a vouch,
and nowhere to keep Repair 1's marker either,
so Way D there is exactly Way B:
the withhold holds and nothing can lift it.

#### One example

The machine with no time service:
its build tree,
whose workspace is gone,
was last used three days ago and the pass withholds.
The person checks the clock against their watch,
runs the vouch command,
and the next pass weighs the tree at three days and keeps it;
a week later the same pass removes a tree last built eight days ago.

#### What it gives up, and what it costs to build

It gives up the guarantee to a person's judgement:
a vouch for a wrong clock makes a pass remove on it,
and nothing in the command can tell a person who checked a watch from a program that ran it as the same user,
which matters here because this repository's agent sessions run as that user.
A removal after a wrong vouch is a removal in one of the three states the owner already accepted,
so it adds nothing to the bar and the bar's sentence does not change for it.
It costs Way B plus one command (a new arm of `LeanAction`,
`src/cli.rs:164`,
dispatched from `src/lean_command.rs`),
a file and its reader,
and controls for the invalidation rule.

### Way E: withhold in the three states, and let the withhold expire after a span

#### What a pass reads and when

As Way B,
plus the boot second at which the withhold began,
which the withholding pass records as Repair 6 does.
Every pass while this boot's uptime less that second is inside the span withholds and asks again;
after it,
the pass weighs ages against the clock the machine reports and says so in one line.
The span is measured on the boot clock and not on the wall clock,
or a second wall step would end it at once.

#### What it removes, withholds and prints, and what it stores for good

It removes as today once the span has passed,
and it stores the withhold's start as a line in `lean-clock` in addition to the three numbers.
That line is what keeps the next pass in the withhold state,
so this way has no stale-uptime fault.

#### The five states by name

In the first seconds of a boot,
it withholds inside the window only,
and a span of minutes covers the measured window:
14.64 s of state A and 468.43 s of state D,
the second of which was ended by the experimenter's change of time service.
No span has a measured anchor.

On a machine with no time service,
it withholds for the span,
then cleans on the right clock with a line saying so.

For a clock a person just put right,
it withholds for the span,
then cleans (state H).

For a time service that stopped,
the flag reads synchronized,
so the span is never started.

For a time service told a wrong time,
after the span it removes on a clock a service vouched for and that is wrong.

On a machine with no state directory the start cannot be stored,
so the span cannot be measured and this way there is Way B.

#### One example

The machine with no time service,
whose clock is right,
and a span of one hour:
the first pass after a boot withholds,
the passes after the hour weigh ages again,
and a tree last built eight days ago is removed at the first pass after the hour.

#### What it gives up, and what it costs to build

It gives up the protection exactly when the clock stays unvouched,
which is the state a step leaves behind on a machine with no time service.
A removal after the span is a removal in one of the three states the owner already accepted,
by the decision record's own sentence "A read that names one of them names no removal that counts against the bar",
so this way needs no amendment of the bar and no change to its sentence,
and neither does Way D's wrong vouch.
It costs Way B plus a line in the record,
a span in `src/lean_policy.rs` that cites the owner's decision,
and the expiry arm in `judge_this_pass`.
The span has no measured number to build from,
so the owner picks it and the page can only say that.

### Way F: read the kernel's own error bound instead of the bit

#### What a pass reads and when

`maxerror` from the same call,
on the three no-earlier-reading arms,
which is where this way's own section asks the question.
It is the number `systemd-timedated` builds the "System clock synchronized" line from:
`return txc.maxerror < 16000000;` ([the flag measurement][],
"Who writes those bits in practice",
citing `src/timedate/timedated.c:568-577`).
The rule would withhold while `maxerror` is at,
or above,
a threshold below the ceiling.

#### What it removes, withholds and prints, and what it stores for good

As Way B,
with `maxerror` in place of the bit,
and the threshold a shipped constant beside the step's tolerance (`src/lean_policy.rs:65`).
It stores Repair 1's marker line and nothing else new.

#### The five states by name

In the first seconds of a boot,
`maxerror` reads 16000000 microseconds,
so it withholds (state A's first 17 readings).

On a machine with no time service,
`maxerror` reads 16000000 throughout,
so it withholds for as long as the machine runs without one,
as Way B (state E).

For a clock a person just put right,
`maxerror` reads 16000000 after the step,
so it withholds (state H).

For a time service that stopped,
`maxerror` grows 500 microseconds a second from the last discipline update ([the flag measurement][],
"What the kernel says,
with the lines read",
"Set"),
so this way names the stopped service after minutes rather than after the flag's 8 h 53 min.
That advantage exists only where the question is asked,
and on the three arms the record is intact and the clocks agree only in the stopped-service state,
where the pass does not ask at all.
So the advantage needs Way C's read on every pass,
and this way on its own does not have it.

For a time service told a wrong time,
a service that vouches for a wrong clock leaves `maxerror` low,
so it is blind.

#### One example

A workstation whose time service stopped an hour ago and whose record is intact:
read on every pass,
`maxerror` is 1.8 million microseconds above the ceiling's growth would allow and the pass withholds;
read on the three arms only,
the pass never asks and removes as today.

#### What it gives up, and what it costs to build

It gives up the same cleanup as Way B,
and it rests on a threshold nobody measured on this workstation,
with no established healthy range behind it:
`maxerror` in the kept rows of the measurement ranges from 0 to 396285 on healthy clock readings,
and the upper end is one reading in state A.
`maxerror` also grows at the same 500 microseconds a second while a machine is suspended,
so a laptop resumed after a night may read the ceiling with a right clock (arithmetic from the growth line quoted in [the flag measurement][],
not a measurement).
It costs Way B's read plus a field,
a constant,
the every-pass read if the stopped-service advantage is wanted,
and a measurement round on this workstation before the constant can ship.

### Way G: read the time service's own stamp file

#### What a pass reads and when

The existence and modification time of `/run/systemd/timesync/synchronized`,
which the installed manual describes as "A file that is touched on each successful synchronization to assist systemd-time-wait-sync.service(8) service and other applications in detecting synchronization to an accurate reference clock" (`man 8 systemd-timesyncd.service`,
version 262,
the entry for that path).
It exists on this workstation:
one reading at 2026-12-01T14:29:40-05:00 showed `-rw-r--r-- 1 systemd-timesync systemd-timesync 0 2026-12-01 13:56 /run/systemd/timesync/synchronized`,
and the gate read found its modification time at 2026-12-01 15:39:00.019824554 -0500.
A pass withholds while the stamp is absent,
or older than a bound the project picks.
That bound is a threshold and there is no way around it:
a stamp from Friday seen on Sunday is later than a boot that began on Thursday,
so "withhold unless the stamp's time is later than the boot's start" withholds nothing on the stopped-service example,
which is what that rule was meant to catch.

#### What it removes, withholds and prints, and what it stores for good

As Way B,
with the stamp in place of the bit,
and Repair 1's marker line.
It stores the marker line and nothing else.

#### The five states by name

In the first seconds of a boot,
the stamp is absent until a service syncs,
so the pass withholds until then,
which is 15.14 s in state A and the 468.43 s state D window.

On a machine with no time service,
the stamp never appears,
so the pass withholds while the machine runs without one,
as Way B (state E).

For a clock a person just put right,
the stamp is stale or absent,
so the pass withholds (state H).

For a time service that stopped,
the stamp's time is older than the stop,
so a pass that asks can say that a service last synchronized two days ago,
which is the gap the flag leaves.
Asking needs the read on every pass,
because on the three arms this state's record is intact and its clocks agree,
so this way on its own never asks there.

For a time service told a wrong time,
a fresh stamp for a wrong clock leaves it blind.

#### One example

A workstation whose time service stopped on Friday,
with a bound of a day,
and whose pass runs on Sunday:
the stamp dates from Friday,
the pass withholds,
and a tree last built eight days ago is kept.
A person reads the line,
sees the service stopped,
and starts it.

#### What it gives up, and what it costs to build

Only `systemd-timesyncd` writes that file,
so on a machine running `chrony` there is no stamp at all,
and the pass withholds for as long as the machine runs,
which is the opposite of protecting nothing:
it protects everything and cleans nothing.
The file lives on a tmpfs,
so after a boot it says nothing until a sync,
and the way needs a second implementation or a fallback to the flag for any other service.
It costs one file read,
one rule,
one bound constant,
and tests that state a stamp file in a fixture directory.

### Way H: compare the wall clock with the hardware clock

#### What a pass reads and when

`/sys/class/rtc/rtc0/since_epoch`,
which one reading of the earlier round found at `1796153380` at 2026-12-01T14:29:40-05:00,
the same second as `date +%s`,
and which the gate read found at `1796158727` beside `date +%s` of 1796158726.
A pass would withhold while the two differ by more than a tolerance.

#### What it removes, withholds and prints, and what it stores for good

As Way B,
with the hardware clock in place of the bit,
and Repair 1's marker line.

#### The five states by name

In the first seconds of a boot,
the kernel sets the clock from the hardware clock ([the flag measurement][],
"The machine,
and the clock it boots on":
`rtc_cmos PNP0B00:00: setting system clock to 2026-12-06T16:24:30 UTC`),
so in the state D shape the two agree while the clock is five days ahead,
and the pass sees nothing.
How a hardware clock becomes five days ahead on a real machine is not said by that record:
in state D a person wrote it with `hwclock --systohc`,
and one way it happens by itself is the installed manual's account of the time service,
which "saves the local time to disk every time the clock has been synchronized and uses this to possibly advance the system real-time clock on subsequent reboots" (`man 8 systemd-timesyncd.service`,
version 262).

On a machine with no time service,
the kernel writes the hardware clock only while the flag is clear ([the flag measurement][],
"Who writes those bits in practice",
the `sync_hw_clock` sentence),
so on such a machine the hardware clock is never written and drifts,
and the pass would withhold only after days of drift.

For a clock a person just put right,
the two differ while the clock is right,
if the step was `date --set`:
that is a `clock_settime`,
and the measurement's kernel lines show the kernel queueing a hardware-clock write only when a caller leaves the flag clear,
which a hand step does not.
That is an inference from those lines and not a reading,
and for `timedatectl set-time` it may be false,
because the installed manual at `man 1 timedatectl` says of that command that it will also update the RTC time accordingly.
The systemd source was not read here,
so which of the two holds is in this page's section "What nobody measured".

For a time service that stopped,
they agree until the kernel's next hardware-clock write stops with the flag,
which is a timing nobody measured here.

For a time service told a wrong time,
they agree,
so it is blind.

#### One example

The state D shape,
with a build tree whose workspace is gone and which was last used three days ago:
the machine reboots on a hardware clock five days ahead,
its time service puts the wall clock right,
and the hardware clock is still five days ahead until the kernel next writes it,
so a pass that compared the two would withhold after the clock was already right,
keeping a tree that was only three days idle.

#### What it gives up, and what it costs to build

It cannot see the reboot state at all,
because the clock it compares came from the clock it compares against,
and it withholds on a hand-corrected clock.
It costs one file read,
but the semantics rest on the kernel's own hardware-clock write timing and on whether `timedatectl set-time` writes the RTC,
which nobody measured on this workstation,
so it cannot be weighed today.

### Way I: read the flag in the three states and only print a line

#### What a pass reads and when

As Way B,
in the same three arms,
and withholds nothing.

#### What it removes, withholds and prints, and what it stores for good

It removes as Way A.
It prints one line in the summary before any mechanism runs (`src/lean_run.rs:267`,
`src/lean_command.rs:245-247`),
saying that this pass weighed every age against a clock no time service had vouched for.
It stores today's record,
as Way A does.

The line comes once per withhold state and not once per pass:
Way A writes the record on every pass,
so the second pass of a boot has an earlier reading,
reads no flag,
and prints nothing.
And the decision to trust the clock is made before the line is printed,
so the line can never arrive before that decision;
it does arrive before the removals,
which is what a reader of the journal needs.

#### The five states by name

In the first seconds of a boot,
it prints one line on the first pass of that boot if that pass finds the flag set.

On a machine with no time service,
it prints one line on the first pass and on each pass after a boot,
and not on the passes in between.

For a clock a person just put right,
it prints one line on the first pass after a boot until a service writes,
and none on later passes of the same boot.

For a time service that stopped,
the flag reads synchronized,
so nothing is printed and the removal happens unremarked.

For a time service told a wrong time,
nothing is printed,
because the flag reads synchronized.

#### One example

The answer's example with a line:
the tree last used three days ago is removed as eight days idle,
and the summary line before the removals says the ages were weighed against a clock no time service had vouched for,
so a person reading the journal afterwards can tell why.

#### What it gives up, and what it costs to build

It prevents no removal,
so it narrows only the half of the answer that says "and no line says so",
and only where the flag is set.
It is the smallest change that reads the flag:
the read and one clause in the clock's lines.

### Way J: print one line in each of the three states, and read no flag

This way is one the gate read named as missing.
It narrows the same half of the answer as Way I,
fully where Way I narrows it partially,
and it is the nearest thing to Way A that says anything at all.

#### What a pass reads and when

The wall clock and `/proc/uptime`,
as Way A,
and no kernel flag and no other reading.
In each of the three no-earlier-reading arms,
the pass prints one line saying that it had no earlier reading of the clock,
and that it weighed every age against the clock the machine reports.
Two of the three arms print nothing today:
the first-pass arm returns an empty list (`src/lean_clock.rs:216-223`),
and the boot arm prints only when a step had been counted (`:233-247`).
The third already prints one line about the state directory (`:636-641`),
so this way adds a sentence to that line rather than a new line.

#### What it removes, withholds and prints, and what it stores for good

It removes as Way A and withholds nothing.
It prints one line in each of the three arms,
and it stores nothing new:
today's record,
as Way A writes it.

#### The five states by name

In the first seconds of a boot,
it prints the line on the first pass of that boot,
and the line says that a step made before the boot cannot be seen.

On a machine with no time service,
it prints the line on the first pass and after every boot,
and the ages are weighed against a clock measured right to within a millisecond over ten minutes (state E).

For a clock a person just put right,
it prints the line on the first pass after a boot,
and the clock it trusted is the right one.

For a time service that stopped,
there is nothing to say:
a pass with an intact record has an earlier reading and compares the two clocks as it does today.

For a time service told a wrong time,
there is nothing to say either,
and the removal happens unremarked,
which is where this way is as blind as every other.

#### One example

A machine whose clock came back five days ahead after a reboot runs its first pass.
A build tree whose workspace is gone,
last used three days ago,
is weighed as eight days idle and removed,
and the summary says,
before the removals,
that the pass had no earlier reading of the clock,
and that it weighed every age against the clock the machine reports.

#### What it gives up, and what it costs to build

It prevents no removal,
so it narrows only the "and no line says so" half of the answer,
and it does so in all three states,
which is the whole of that half where Way I narrows only the states where the flag is set.
It costs two arms' lines and one extra sentence,
no dependency,
no record change and no memory,
and one control per arm.

### Way K: read the time service's own report

This way is the other one the gate read named as missing.

#### What a pass reads and when

Nothing of the kernel's,
but what the running time service says about itself.
For `chrony`,
`chronyc tracking`'s line `System time : 431995.687500000 seconds fast of NTP time`,
which [the flag measurement][] quotes beside state B's series,
taken there by the round as the ordinary user.
For `systemd-timesyncd`,
`timedatectl timesync-status`,
or its machine-readable twin `show-timesync`,
which the installed manual describes as showing "current status of systemd-timesyncd.service(8)" (`man 1 timedatectl`,
version 262).
A pass would read it where one of the three arms is about to be taken,
and while Repair 1's marker is present on every pass.

#### What it removes, withholds and prints, and what it stores for good

As Way B,
with the service's report in place of the bit:
the pass withholds while the service reports that it is not synchronized,
or reports an offset larger than a bound.
Unlike the kernel's bit,
the report says how wrong the clock is,
which is what no reading of the bit can say.
It prints the offset in the clock line.
It stores Repair 1's marker line,
and nothing else.

#### The five states by name

In the first seconds of a boot,
there is a report only after the service has started and answered once,
and what it says before its first synchronization was not read here.

On a machine with no time service there is no report at all,
so this way has nothing to say and must fall back to the kernel's flag or to nothing.

For a clock a person just put right,
`chrony`'s report names the step in seconds,
which is the clearest reading of the five states,
and the pass withholds.

For a time service that stopped,
the report is not there to be read,
because the report comes from the daemon,
so "no answer" is itself a reading that no service is running.
Whether `chronyc` answers at all on a machine whose `chrony` has stopped was not measured here,
and that is in this page's section "What nobody measured".

For a time service told a wrong time,
the service's report is the service's own claim,
so a service that vouches for a wrong clock reports a small offset and this way is blind,
exactly as the kernel's bit is.

#### One example

A laptop taken off the network two hours ago:
`chronyc tracking` still answers,
its last update is two hours old,
and the pass withholds and prints how far the clock has drifted since,
where the kernel's bit would read synchronized for another six hours and fifty-three minutes.

#### What it gives up, and what it costs to build

It gives up the machines with no service,
where it has nothing to read,
and it rests on the service's own honesty,
so a service told a wrong time is invisible.
It needs one parser per time service,
a spawned process on every pass it asks on,
and Repair 1.

## Every unprivileged reading of the clock's standing that this machine offers

The gate read's fourth point widened the ways by asking for every reading a program without privilege can take,
and this page's own answer widens it once more:
the list below is every one this round found,
with whether it could serve,
and every part of the tool that already runs,
with whether it could carry the read or the memory.
Nothing here was measured by this round.
A reading whose behaviour is taken from a manual names the manual and its version;
one that is not established is marked unread and kept in "What nobody measured".

### The readings

- `adjtimex`,
  and `clock_adjtime` with `modes = 0`.
  What it gives:
  the status bits including `STA_UNSYNC`,
  `maxerror` and `esterror`,
  the frequency and phase offsets.
  What it costs:
  a direct `libc` dependency and one `unsafe` call,
  as Way B states.
  Could it serve:
  yes,
  and it is the reading Ways B,
  C,
  F and E's flag half rest on.
  It cannot say how wrong the clock is beyond a bound that saturates.
- `CLOCK_REALTIME`,
  read today through `src/lean_identity.rs:127`.
  What it gives:
  the clock the ages are weighed against.
  Could it serve:
  it is the subject,
  not a witness:
  it says nothing about whether anyone vouched for it.
- `/proc/uptime`,
  read today at `src/lean_clock.rs:354`.
  What it gives:
  this machine's own boot clock,
  which no step of the wall clock moves and which counts suspend.
  Could it serve:
  yes,
  and it is what tells a step from ordinary time today.
  It says nothing about vouching.
- `CLOCK_BOOTTIME`.
  What it gives:
  the same clock as `/proc/uptime`:
  the measurement prints both in every row and the two agree in every row it quotes.
  Could it serve:
  the same as `/proc/uptime` and no more,
  and it would need the same `unsafe` call that reading the file does not.
- `/run/systemd/timesync/synchronized`,
  its existence and its time.
  What it gives:
  whether `systemd-timesyncd` synchronized,
  and when it last did,
  per the manual quoted in Way G.
  Could it serve:
  yes,
  as Way G,
  on machines running that service and no others.
- `/sys/class/rtc/rtc0/since_epoch`.
  What it gives:
  the hardware clock in seconds,
  which the kernel sets the wall clock from at boot.
  Two readings of this record agree with `date +%s` to a second.
  Could it serve:
  only weakly,
  as Way H,
  because it cannot see the state it was meant for.
- `timedatectl show`,
  property `NTPSynchronized`.
  What it gives:
  `systemd-timedated`'s own answer,
  which the measurement's read of `timedated.c:568-577` shows is `txc.maxerror < 16000000`,
  so it is Way F without linking `libc`.
  It needs `systemd-timedated`,
  which is a separate service,
  and it answered on a machine with no time service at all (state E's own `timedatectl` block).
  Could it serve:
  yes,
  as a Way F that costs a D-Bus client instead of a direct `libc`;
  it cannot say how wrong the clock is.
- `timedatectl timesync-status` and `show-timesync`.
  What it gives:
  `systemd-timesyncd`'s own report (manual,
  version 262).
  Could it serve:
  yes,
  as Way K for that service;
  whether it answers before the service's first synchronization was not read.
- `chronyc tracking`.
  What it gives:
  `chrony`'s own report of how far the clock is off and whether it is synchronized,
  which the measurement quotes from a run as the ordinary user.
  Could it serve:
  yes,
  as Way K for `chrony`;
  `chrony` is not installed on this workstation and whether its socket may be read by an ordinary user was not read here.
- `/dev/rtc0`,
  or `hwclock --show`.
  What it gives:
  the same hardware clock as the sysfs attribute.
  Whether an ordinary user may open the device on this machine was not read here,
  and it gives nothing the sysfs attribute does not.
  Could it serve:
  no better than the attribute.
- `/proc/stat`'s `btime`.
  What it gives:
  a wall second the kernel reports as the boot time.
  Whether that value is a second recorded at boot or one recomputed from the current wall clock and the monotonic clock decides whether a step changes it,
  and the kernel's source was not read here.
  If it is a record taken at boot,
  it would be a reading of whether the clock was stepped since this boot,
  which needs no state at all,
  which is the first-pass state and the no-state-folder state;
  that is why it is listed.
  Could it serve:
  unread,
  and in "What nobody measured" with what would have to be read.
- `dmesg`'s own line about the clock it booted on.
  What it gives:
  the clock the kernel set at boot,
  which [the flag measurement][] quotes from the machine's `dmesg`.
  Could it serve:
  no,
  because the kernel's log is often restricted to privileged readers,
  which was not read here,
  and because the value is the same one the RTC holds.
- A time namespace's offsets.
  What it gives:
  nothing about vouching:
  the measurement records that a time namespace offsets `CLOCK_MONOTONIC` and `CLOCK_BOOTTIME` and not `CLOCK_REALTIME`.
  Could it serve:
  no.

### The parts of the tool that already run

- `judge` and its six arms (`src/lean_clock.rs:179`).
  The place a new reading's answer joins,
  and the place where the boot arm (`:232`) makes a stale record the problem Repair 1 exists for.
- `judge_this_pass` (`src/lean_clock.rs:594`).
  The one place the record is composed and saved (`:653-659`,
  the call at `:658`),
  and the place the three arms are distinguished (`:216`,
  `:232`,
  `:636`).
  Could it carry a withhold:
  it is the only place that can,
  and every repair has to change it.
- `keeps_everything` (`src/lean_clock.rs:693`),
  `keep_everything_note` (`:707-712`),
  the dispatch gate (`src/lean_run/mechanism_dispatch.rs:106-120`) and the records command's copy of the same gate (`src/lean_command.rs:257-263`).
  Could it carry a withhold:
  yes,
  and already does for one reason;
  a second reason needs the note to take it,
  and the records command means one gate covers both commands.
- `lines()` (`src/lean_clock.rs:724`) and the two places they are printed (`src/lean_run.rs:267`,
  `src/lean_command.rs:245-247`).
  Could it carry a line:
  yes,
  and it is printed before any mechanism runs.
- `lean-clock` itself:
  three numbers,
  a header (`src/lean_clock.rs:82`),
  a parser that skips a tag it does not know (`:374`),
  and a three-way reading of the name (`:425-444`).
  Could it carry the memory:
  yes,
  as Repair 1,
  and an older release would skip the line.
- The unreadable-record rule (`src/lean_clock.rs:613`).
  It is the precedent every repair follows:
  a record that is there and cannot be read withholds everything,
  and a person is told which file and what to do.
- `read_unlinked_small_text` and `save_staged` (`src/lean_clock.rs:476`,
  `:518`).
  They are how a small record is read without following a link and written without half a line,
  and a new file would use both.
- The state directory and its absence (`src/lean_clock.rs:636`;
  `src/lean_run.rs:229-241`).
  It decides where any memory can live,
  and where it cannot,
  which is the one state Repair 5 can reach and Repair 1 cannot.
- The service unit renderer (`src/lean_service_units.rs:97-135`) and the installer (`:270`).
  Could it carry the read:
  yes,
  as Repair 5,
  by `ExecCondition=`;
  `Restart=always` and `RestartSec=60s` (`:119-120`) are what start the pass again about a minute later,
  and the timer is gone (`:73`,
  `:260-267`),
  so nothing else re-triggers a start that a condition skipped.
- The run's pre-gate work (`src/lean_run.rs:184-281`).
  It is not a place to carry a reading but the cost every withheld pass pays.
- The wall-clock guard and its allowance list (`src/lean_no_recursion_tests.rs:338-361`,
  `:369`).
  A new module reading `adjtimex` reads no wall clock,
  so the guard neither covers it nor needs a new entry;
  a new control of its own would be needed to keep it from reading the wall clock later.
- `install` (`src/lean_clock.rs:761`) and the thread-local it fills (`:738`).
  It is how a control states a judgement instead of stepping a clock,
  and it is how every state of every way can be tested on a machine whose clock is not touched.
- `LeanAction` (`src/cli.rs:164`).
  Where Way D's command or a read-only `clock` subcommand would go.

## Where a yes reverses what the tool's own documents say

The project already has a reason against keeping everything on a first pass,
and two documents state it.
A way that withholds answers that reason by not doing the thing the reason names,
so a yes changes those sentences and the page has to say which.
This section names them,
file by file and line by line,
and says which repair changes which.

### The crate's README

`README.md:3214-3218`,
about a first pass:

> A first pass cannot tell whether the clock was stepped before it,
> and keeping everything on one would not help:
> it would still write the record with the wall second and the boot second it read,
> so the pass after it compares the same already-moved clock and trusts it,
> and the removal would only come one pass later.

That reason is exactly what a withholding way defeats,
and it depends on the repair:

- Repair 1 or Repair 4 makes the sentence false as written:
  the pass would not still write the record with the wall second it read,
  and the pass after it would not compare that record and trust it,
  because the record it writes carries the withhold,
  and the pass after it asks the kernel again.
  The sentence becomes:
  a first pass that withholds writes the record with the marker,
  so the pass after it does not compare and trust the clock,
  and the removal comes when a time service writes,
  not one pass later.
- Repair 2 makes it false in a different way:
  the pass writes no record at all and removes the one it found,
  so the pass after it is a first pass again.
- Repair 3 makes it false without any record change:
  every pass reads the kernel's flag,
  so no pass trusts the clock on the strength of a record.
- Repair 5 makes it true of the rule and not of the service:
  the unit does not start the pass at all.
- Repair 6 makes it false while the span lasts.

`README.md:3219-3227`,
the three stated limits:

> Three of those states are stated limits of the bar for turning the cleanup service on:
> a first pass on an account,
> or the pass after the file `lean-clock` was removed by hand;
> the first pass after a reboot;
> and a machine with no state directory to keep the record in,
> because in each of them no earlier reading of the clock exists to compare with.
> The owner accepted them on 2026-12-01,
> as they accepted the mount-point state,
> and nothing about the rule changes.

A yes to any withholding way changes the last clause,
"and nothing about the rule changes",
and adds what the pass now does in the states.
A yes to Way C also changes the first clause,
because a pass that does have an earlier reading can then withhold too.

`README.md:3228-3233`,
the owner's words for what the states cost:

> What they can cost,
> in the owner's own words:
> "a clock set forward by days before the tool's first pass,
> before a reboot,
> or on a machine with no state folder can make a pass delete things that look old only because of the step,
> and no line says so."

The quotation stays,
because it is the owner's words about the states as they were.
What changes is the paragraph's frame:
the sentence must say which half of it a yes has closed,
and the "and no line says so" half is the one Ways I and J narrow without withholding anything.

`README.md:3234-3235`,
"An unreadable record is not among them:
it still withholds a pass",
is unchanged by every way here,
and a yes should say so,
because it is the one withhold the tool has today.

`README.md:2799-2800`,
"It is installed for `default.target`,
so the user's manager starts it at login",
is unchanged by every way but Repair 5,
which adds a condition to what the manager starts.

`README.md:3191-3193`,
"What a pass cannot tell:
a clock set forward across a reboot",
is the sentence a yes narrows,
and the way says in which states it no longer holds.

### The crate's page on its clock

`package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md:141-143`:

> Whether a pass that found the clock unsynchronized should keep everything,
> and whether that closes the states above,
> is not measured here and is not this page's answer.

A yes answers it,
so that sentence becomes the answer and the section names this page.

`package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md:144-147`:

> - Not closed:
> a machine with no state directory,
> where the record cannot be kept and every pass trusts the wall clock.
> The pass says so in one line.

A yes to Repair 1,
2,
4 or 6 leaves this true:
none of them can keep anything without a state directory.
A yes to Repair 3 or Repair 5 closes it,
because neither needs one.

`package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md:127-136`,
"Not closed:
a clock set forward with the machine booted in between",
is the state the boot arm's withhold is about,
and a yes narrows it in the same way the README's sentence is narrowed.

`package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md:170-181`,
the three-states paragraph,
is true either way,
except for its last clause,
"and no line says so",
which Ways I and J narrow in all three states and the withhold ways narrow where the flag is set.

`package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md:101-109` already says that three files may name the wall clock's reader,
and the correction the gate read asked for is that the earlier page's "no other lean source reads the wall clock" was false as written:
the third file reads it and weighs no age against it,
which is what that page says and what this page now says too.

## What the gate read of 2026-12-01 found, and what this revision did with each

The gate read is kept beside this page,
its words unchanged,
at `doc/planning/cargo-shadow-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading-evidence/gate-read-of-2026-12-01-a-second-pass-read.md`.
Each of its 21 corrections is taken here in order.
Where a correction held,
the page changed and the entry says where.
Where it held in part,
the entry says what changed and what shape the change took.
None was refused:
each was checked against the file and line the correction cites,
and each holds at the tree this page cites.

### C1: the withhold does not survive the boot arm

Made,
in the largest change to this page.
The new section "What keeps the next pass in the state of having no earlier reading" reads `judge` at `src/lean_clock.rs:179`,
and says from the source what a pass does today:
once this boot's uptime passes a stale record's uptime,
it falls from the boot arm (`:232`) to the step arm (`:256`),
counts the old boot's uptime plus the downtime as a forward step,
weighs every age against a clock days early,
writes that skew,
and never reads the flag again.
It then lays out six repairs,
the gate read's marker line among them,
and says which one each withholding way takes.
Way B's claims,
that the withhold lasts until a time service clears the flag,
and that such a machine never cleans again,
are replaced by what the repair does.

### C2: 461.8 s was the experimenter's change of time service

Made.
The figure is gone from every place the earlier page used it:
the section "The measured states,
named" now gives the last unsynchronized reading of that boot at 468.43 s,
says the clear came when the round removed `chrony` at 16:32:15 and `systemd-timesyncd` started in its place,
and says that no measured boot with a wrong clock and a reachable source exists.
Ways B,
E and G and the section "What nobody measured" say the same,
and Way E says outright that no span has a measured anchor.
The 15.14 s figure is now given as an interval:
unsynchronized through 14.64 s and synchronized from 15.14 s,
one boot of one rented machine.

### C3: Way E's amendment and the bar

Made.
Way E no longer says "the wrong removal the bar counts" or that the bar would have to be amended,
and it is treated exactly as Way D's wrong vouch is:
the decision record's own sentence,
"A read that names one of them names no removal that counts against the bar",
covers both,
so neither changes the bar.
The ranking reason for E is that its protection ends at a span with no measured anchor,
which is what is true.

### C4: Way G's rule did not produce its example

Made in another shape than the gate read proposed,
because its finding is right and its repair is the one the earlier page already claimed not to need.
Way G now states the staleness bound the example requires,
says that bound is a threshold,
and says that the "later than the boot's start" rule withholds nothing on the Friday-stamp-Sunday-pass example.
The "no invented threshold" claims are gone from the way,
from the ranking reason and from the measured-states list.
The "protects nothing at all" sentence is replaced by what the way does on `chrony`:
with no stamp there,
the withhold never lifts,
so it protects everything and cleans nothing.
The stopped-service advantage now says it needs the read on every pass,
because that state's record is intact and its clocks agree.

### C5: Way F's advantage needs the every-pass read

Made.
Way F says its stopped-service advantage exists only where the question is asked,
that the three arms do not ask in that state,
and that the advantage therefore needs Way C's read.
Way F is no longer bundled with Way C anywhere:
the questions ask about reading on every pass separately,
as its own question.

### C6: Way I's line is not a line a minute

Made.
Way I now prints once per withhold state and not once per pass,
because Way A writes the record on every pass,
and it says why.
The "arrives after the decision it describes" sentence is replaced by what is true:
the decision is made before the line is printed,
so the line can never arrive before it,
and it arrives before the removals.
The journal-cost line is moved to the way that withholds (Way B).

### C7: what Ways D and E store with no state directory

Made.
Way D says a machine with no state directory cannot keep a vouch and that Way D there is exactly Way B.
Way E says the span's start cannot be stored there and that Way E there is Way B.
Way D says what a pass writes when it honours a vouch:
the record with the marker dropped,
so the withhold ends at that pass.
Way D says that nothing tells a person from a program that ran the command as the same user,
which is why that sentence is a cost.
Way E says the span is measured on the boot clock.

### C8: the healthy `maxerror` range

Made.
The sentence is gone.
The section "The reading cannot tell nobody ever vouched from somebody stepped it" now says no range of healthy `maxerror` is established by these numbers,
names the kept rows that fall outside the earlier page's range (0 and 2500 in state D's clear,
9124 in state G,
15551 in state C),
and says that no way in this page rests on one.
Way F carries the same fact as a cost.

### C9: "every reading after a hand step"

Made.
The clause is now that the flag stays set from a hand step until the time service's own write,
with the counts that show it:
state G's 809 readings after the service put its clock back,
and state C's 172 after the restart,
both synchronized.
The page also says that only the readings at each state's edges were kept,
that the tsv holds 35 rows,
that the raw logs are not in the repository,
and that the middle readings' `maxerror` values are therefore not quoted anywhere.

### C10: the second unproduced shape

Made.
Both shapes are named:
a time service itself told a wrong time,
and a machine whose clock was already wrong when its service started and whose service then slewed it.
The second is called the more realistic of the two,
because it needs no bad server.
"The one shape" is gone,
and the citation for "clears the flag as readily as one that is told the right one" is "What a pass could conclude in the three states the cleanup cannot tell",
which is where the words are,
and the page says they are an assertion there and not a reading.
Both shapes are in "What nobody measured" as well.

### C11: arithmetic, and the stopped service separated from the unreachable source

Made.
Every use of 8 h 53 min carries the label arithmetic,
including Way C's,
Way F's and the measured-states paragraph.
A stopped service and a running service with no reachable source are separated everywhere,
and the second is in "What nobody measured".
"Nine hours" and "a workday" are gone;
the page says the arithmetic's hours instead,
and Way C says what a stopped service does and does not set.

### C12: no other lean source reads the wall clock

Made.
The sentence is now that no other lean source weighs an age against the raw wall clock,
which is what the control's name says,
and the page names `src/lean_removal/claim_into_trash.rs:78`,
the four-entry allowance list (`src/lean_no_recursion_tests.rs:338-361`),
and says what that file's reading is for.

### C13: the answer's own text

Made.
The quotation of the owner's answer no longer says "whose option text ends";
the page quotes the option's bar sentence where it sits,
the "Gives up" line,
and the session's prose after it,
and says which of the three is the owner's and which is the session's.
The example is called the example the answer's own option text gives,
never the owner's own.
"if that passes its idle limit" is restored in that quotation,
and the page says which tree kinds the seven days and the twenty-one days apply to (`src/lean_policy.rs:81`,
`:88`).

### C14: what a yes narrows

Made.
The section "What a yes narrows in the decision record" is rewritten:
the stopped service is not a remaining state and is not listed as one,
and the states that remain are the two unbuilt shapes,
the wrong vouch (Way D),
the span's expiry (Way E),
and the back-then-forward steps (Way C).
The bar's sentence is given for each kind of yes,
and the "no line says so" half is kept separate from the removal half.

### C15: Way C's catch is a deferral

Made.
Way C gives the direction (a step back and then forward),
says the two-clock rule never sees a cancel,
and says the withhold only defers the removal,
because clearing the flag does not repair the files' times.
It also says this is a fourth state a wrong removal can happen in,
outside the three the owner accepted,
and that the owner is not told so by that way alone.

### C16: reconcile with the README and the clock page

Made.
The new section "Where a yes reverses what the tool's own documents say" quotes `README.md:3214-3218` and the clock page's sentences,
and says for each repair which sentence becomes false and what it becomes.
The decision record's own reframing sentence is named too,
in this page's section "The question",
as the session's prose.

### C17: the missing ways, the failure policy, and the cost of the read

Made.
Way J is the print-a-line way with no flag read,
laid out as the others are.
Way K is the time service's own report.
The failure policy of a failed read is asked as its own question,
because it decides another answer and is not this page's to pick.
Way B names the direct `libc` dependency and the `unsafe` block as costs,
and names `libc::adjtimex` (declared in `libc` 0.2.191),
not a copy of a raw syscall.

### C18: the journal cost belongs to the withhold ways

Made.
Way B carries it:
at least six lines per withheld pass,
a pass about a minute apart,
and the run's pre-gate work before the gate.
Way I no longer claims a line a minute.
The duration of a withheld pass is in "What nobody measured",
with the two measured pass costs it would stand between.

### C19: the questions

Made.
The two questions are replaced by four that can be decided one at a time,
each askable without this page,
with no label a reader has not been given,
no option pointing at another option for its text,
whole option text for every option,
and the complements (a vouch and a span) reachable together.
The stem states the three states,
the owner's earlier answer,
the measured facts with their limits,
and that this workstation runs a time service.
The added facts the gate read named are gone:
"the person wanted removed",
"nine hours",
"the owner's own example",
and the seven-day bar as if it applied to every tree.
Way F is not offered until a measurement gives its threshold.

### C20: citations, and the 27 minutes

Made.
Every citation was re-pinned to the tree of this page's last merge by a script,
and the page's head says so.
The boot arm is cited as `:232-247`,
the no-state-directory arm as `:636-641`,
`save_record` as `:508-522`,
`install` as `:761`,
and `Cargo.lock` is named as `package/cargo-shadow/cli/Cargo.lock`,
which is the only lockfile of that path in this repository (there are 40 lockfiles under `package/` and none at the root).
The 27-minute argument is gone from "What nobody measured",
and the "this costs nothing" sentence is replaced by what the gate read read:
the pass starts when the manager reaches `default.target`,
which was read once at 24.9 s into a boot,
and a pass that falls inside the window withholds and is followed about a minute later.

### C21: the measurement's own limits

Made.
The section "The measured states,
named" carries them in its own first paragraph:
one provider,
one image,
one kernel,
one time service,
`chrony` throughout,
`systemd-timesyncd` in 11 readings of one state and as the absent service of another,
and no `ntpd`,
`openntpd` or bare metal.
The page says this workstation runs `systemd-timesyncd`,
so the workload's own service is the one the measurement barely saw,
and Way B says what that changes about its withhold after a hand step.

## What nobody measured

Each item says what would settle it and where it would have to be run.
Nothing here was run by this round,
and a claim about how a time service or a container behaves,
is either quoted from that program's manual at the version named,
or listed here as unread.

- Whether the flag reads synchronized while the clock is wrong.
  Two shapes would produce it:
  a time service itself told a wrong time,
  and a machine whose clock was already wrong when its service started and whose service then slewed it.
  What would settle it:
  a rented machine with a time service pointed at a server that answers a wrong time,
  and one whose clock is stepped while its service is stopped and then started.
  Both are in the measurement's own "What the readings do not show" already,
  and neither was produced by it.
- What a time service does when its sources become unreachable while it runs.
  A stopped service does not set the flag (state C's 20 readings),
  and the kernel's own growth sets it after 8 h 53 min,
  but nothing measured what `chrony` or `systemd-timesyncd` writes to the kernel while it runs and reaches nothing.
  What would settle it:
  the same rented machine,
  its service's sources pointed at an address that answers nothing,
  readings taken every minute for an hour and then every ten minutes for a day.
  Where:
  a guest of a round's own on `mvm`,
  not this workstation.
- How long a withhold lasts on this workstation.
  What would settle it:
  a pair of readings of the flag and of the stamp file at each boot for a week,
  and one pass timed inside that window.
  Where:
  this workstation,
  read only,
  by the rounds that run here.
- What a withheld pass costs in time.
  The two measured ends are 0.052 s for a pass with nothing to do (`src/lean_policy.rs:136`) and at least 27 minutes for an idle pass here (`:146`),
  and which of the two a withheld pass resembles depends on where the gate sits,
  which is a cost of the repair and not of the reading.
  What would settle it:
  one timed pass with `keeps_everything` true,
  by the round that builds the way,
  and one with it false in the same hour,
  reported as the ratio of the two.
- The healthy range of `maxerror` on this workstation over a day,
  over a suspend and over a network outage,
  which is the threshold Way F would ship.
  What would settle it:
  the rented-machine shape of state A's control series,
  a reading a minute for a day,
  with one suspend in it.
  Until then Way F can only ship a threshold at the ceiling,
  which is the flag again.
- Whether this workstation's hardware clock is written by the kernel on the schedule the kernel source implies,
  and how far it drifts with no time service.
  The two readings of `/sys/class/rtc/rtc0/since_epoch` on record each agree with the wall clock to a second,
  which is two moments and not a rule.
  What would settle it:
  a reading of both clocks once an hour for a week,
  and the times at which `sync_hw_clock` runs.
- Whether `timedatectl set-time` writes the hardware clock.
  The installed manual says it "will also update the RTC time accordingly" (`man 1 timedatectl`,
  version 262),
  and the measurement's read of `timedated.c:920` shows the `clock_settime` call and nothing about the RTC.
  What would settle it:
  reading `timedated.c` at the version this workstation runs,
  or a rented machine on which `timedatectl set-time` is run and the RTC read before and after.
  Listed as unread.
- Whether `/proc/stat`'s `btime` is a second recorded at boot or one recomputed from the wall clock,
  which decides whether it can detect a step since the boot with no state at all.
  What would settle it:
  `fs/proc/stat.c` and the function it calls,
  at a named kernel version,
  or a rented machine in which the clock is stepped and `btime` read before and after.
  Listed as unread.
- Whether systemd restarts a unit whose `ExecCondition=` skipped it,
  under `Restart=always`.
  The installed manual says the skip leaves the unit not marked failed and moves it from active to inactive,
  and it documents `Restart=` as restarting "when the service process exits" (`man 5 systemd.service`,
  version 262),
  which a skip is not.
  What would settle it:
  a container or a guest of a round's own,
  a unit with `ExecCondition=/bin/false`,
  `Restart=always` and `RestartSec=5s`,
  and its journal read for two restarts.
  Until then Repair 5 is plausible and unproven.
- Whether `chronyc` answers on a machine whose `chrony` has stopped,
  which decides whether Way K's "no answer" can be read as "no service is running".
  `chrony` is not installed on this workstation,
  and the measurement only quotes `chronyc tracking` with the service running.
  What would settle it:
  the same rented machine,
  its service stopped,
  `chronyc tracking` run.
- Whether `timedatectl timesync-status` answers before `systemd-timesyncd` has synchronized once.
  What would settle it:
  a rented machine read at 10 s and 40 s of a boot,
  with the service installed and its source unreachable.
- What one `adjtimex` read costs.
  The pass's own measured costs are 0.052 s for a pass with nothing to do and at least 27 minutes for an idle pass here (`src/lean_policy.rs:136`,
  `:146`),
  which is arithmetic beside a syscall and not a measurement of the syscall.
  What would settle it:
  the call run a thousand times in a loop on this workstation and timed,
  in a scope capped as this round's command rules say.
- How often the three states occur on this workstation:
  no count of removed state directories,
  of first passes or of boots with a wrong clock exists in the repository.
  What would settle it:
  a count over a month of the journal lines that name the arms,
  which needs a line in each arm first (Way J).
- What a pass inside a time namespace reads of `/proc/uptime`.
  [the flag measurement][] records that a time namespace offsets `CLOCK_MONOTONIC` and `CLOCK_BOOTTIME` and not `CLOCK_REALTIME`,
  read from the source and not measured,
  and the existing record reads `/proc/uptime`.
- Whether the first sync of this workstation's own service comes before or after a pass starts.
  The gate read read `default.target` once at 24.9 s into a boot and the stamp file's modification time once,
  and neither says when the first sync after a boot is.
  What would settle it:
  the stamp file's time and the unit's start time at each of a week's boots.

## Ranking

Two workloads are ranked,
because the answer is not the same for them,
and effort to build is a cost stated with each way and never a reason for a place.

- **The first workload** is one person's workstation that runs a time service,
  which is what this tool is built for and what this workstation is:
  `systemd-timesyncd` runs here and the flag read synchronized in the one reading of `timedatectl show` on record (2026-12-01T15:58:46-05:00,
  in the gate read beside this page).
  On such a machine the flag is set from before any program runs until the service's first sync,
  and after a hand step until the service's next write.
- **The second workload** is the other people who install the published tool:
  an unknown machine,
  possibly with no time service at all,
  and possibly with `chrony` or `ntpd` rather than `systemd-timesyncd`.
  On such a machine a withhold that only a time service can lift may never lift.

### The first workload: one person's workstation that runs a time service

1.  Way B,
    withhold in the three states and end it when the flag clears.
    It prevents the wrong removal in exactly the states the owner accepted,
    it rests on the kernel's own bit,
    which every time service maintains and which the measurement read in every state,
    and its withhold ends by itself here,
    because this machine's service writes the clock at boot and after a hand step.
2.  Way G,
    the time service's stamp file.
    It delivers B's protection on this machine from a file instead of a syscall,
    and it can name a stopped service where the bit cannot for eight hours and fifty-three minutes;
    but only `systemd-timesyncd` writes that file,
    so on a machine running another service it delivers no protection at all,
    and naming a stopped service needs a staleness bound,
    a threshold this page has no measurement for.
    That is why it ranks below B.
3.  Way C,
    read the flag on every pass.
    It protects the same states with no memory at all,
    and it covers one case the three states do not,
    a step back and then forward between two passes;
    it also withholds in the boot window and after a hand step,
    where the two-clock rule already knows what to do,
    which is a lockout G does not impose.
    That is why it ranks below G.
4.  Way D,
    a person's command.
    It delivers the same protection as C and adds an override,
    but the override is one this machine does not need,
    because its service lifts the withhold by itself,
    and the vouch can be written by any program run as the same user,
    which is a way to remove on a clock nobody checked.
    That is why it ranks below C.
5.  Way F,
    the kernel's error bound.
    Its shippable form is a threshold at the ceiling,
    which is the bit again with an extra field,
    so it prevents what D prevents and no more,
    and it brings a false lockout a suspend can cause,
    which D does not.
    That is why it ranks below D.
6.  Way K,
    the time service's own report.
    It says how wrong the clock is,
    which no reading of the bit can,
    but it needs a service that answers,
    and a step that was cancelled between two passes is invisible to the report as well.
    That is why it ranks below F,
    whose read is one call that always answers in the same shape.
7.  Way E,
    the withhold that expires.
    It prevents removals only inside a span with no measured anchor,
    and after the span it removes on a clock the flag does not vouch for;
    K's protection lasts as long as the withhold does.
    That is why it ranks below K.
8.  Way J,
    a line in each of the three states and no flag read.
    It prevents nothing,
    where E prevents during its span.
    That is why it ranks below E.
9.  Way I,
    read and print in the three states.
    It narrows the same half of the answer as J,
    but only where the flag is set,
    which on this machine is the boot window;
    J narrows it in all three states.
    That is why it ranks below J.
10. Way A,
    leave the tool as it is.
    It delivers exactly the removals the bar accepts and says nothing about them,
    so it ranks below every way that says something.
11. Way H,
    compare the hardware clock.
    It cannot see the reboot state,
    which is this workload's whole question,
    and it withholds on a hand-corrected clock,
    so it would stop the cleanup after any `date --set` while delivering nothing in the state that matters;
    A at least delivers the accepted behaviour.
    That is why it ranks last.

Where this differs from the gate read's order (B,
D,
G,
C,
E,
I,
F,
A,
H) and why:

- D second there and fourth here:
  the override D adds is for a machine whose withhold would otherwise never end,
  and this workload's machine has a service that ends it,
  so what D costs here is a file and a command any program run as the user can write.
- G third there and second here:
  G delivers B's protection on this machine and D delivers nothing B does not,
  which the gate read weighed the other way round.
- F sixth there and fifth here:
  the gate read ranked F on the threshold it cannot ship,
  and this page ranks it on the threshold it can ship,
  which is the ceiling and so the bit again,
  so it does prevent removals,
  where the ways above it in that order and below it here do not.
- E fourth there and seventh here:
  the gate read's E rested on the 461.8 s figure that its own C2 removed,
  so what E delivers is a span the owner invents,
  and the ways this page puts above it protect without one.
- K is new and the gate read ranked it not at all:
  it sits above E because its protection has no expiry and E's does.

### The second workload: the other people who install the published tool

1.  Way D,
    a person's command.
    It prevents the wrong removal and gives a way out that always exists,
    on a machine whose service may never clear the mark;
    its cost,
    a vouch a program could write,
    is real and unchanged here.
2.  Way E,
    the withhold that expires.
    It keeps the tool working on a machine with no service,
    because the withhold ends by itself,
    at the price of removing on the flagged clock after the span;
    that removal is in a state the owner already accepted,
    where D's override needs a person who knows the command.
    That is why it ranks below D.
3.  Way J,
    a line in each of the three states.
    It prevents nothing,
    where E prevents during its span.
    That is why it ranks below E.
4.  Way I,
    read and print.
    It narrows only where the flag is set,
    where J narrows in all three states.
    That is why it ranks below J.
5.  Way A,
    leave the tool as it is.
    It delivers the accepted behaviour and stops nothing,
    where I says something about what it trusted.
    That is why it ranks below I.
6.  Way C,
    read on every pass.
    It protects everything and cleans nothing on a machine with no service,
    which is the tool not doing its job;
    among the ways with that fault it ranks highest,
    because it needs no repair at all and covers the cancelled-step case.
    That is why it ranks below A.
7.  Way B,
    withhold and end on the flag.
    It has C's lockout,
    and it needs the marker line C does not.
    That is why it ranks below C.
8.  Way F,
    the error bound.
    It has the same lockout,
    on a threshold no measurement supports,
    where B's bit is the one the measurement read in every state.
    That is why it ranks below B.
9.  Way G,
    the stamp file.
    It has the same lockout,
    and on a machine with another time service it can never lift at all.
    That is why it ranks below F.
10. Way H,
    compare the hardware clock.
    It cannot see the reboot state,
    it withholds on a hand-corrected clock,
    and on a machine with no service it can never lift either;
    G at least lifts where `systemd-timesyncd` runs.
    That is why it ranks last.

Where this differs from the gate read's one order and why:
the gate read ranked one workload,
with B first.
For the installed tool the leading question is whether the cleanup ever runs again,
and on a machine with no time service B never lets it run,
so the ways that keep it running and still prevent something come first,
and the ways that lock it out come after Way A,
which at least delivers the accepted behaviour;
among the lockout ways the order is by how much each adds to the lockout.
The gate read's D first agrees with this workload's first place,
and its E second agrees with the second here.

## Questions for the owner

Four questions,
and the second is asked only if the first answer withholds.
Each option is written whole,
so it can be asked without this page,
and every option says how it works,
what it stores for good,
what it gives up,
and gives one example.
The questions are separable:
the first asks what a pass should do,
the second what else may end a withhold,
the third whether the reading should also run where there is an earlier reading,
and the fourth what a failed read means.

### Question one: what should a cleanup pass do about the kernel's clock flag when it has no earlier reading to compare with

What a person needs before the options:

`cargo-shadow`'s cleanup pass deletes build folders and other files once an age it reads from the file system passes a bar.
It catches a wall clock set forward by comparing two readings of the clock taken by two passes.
It cannot compare in three states:
the first pass on an account,
or the first pass after the file `lean-clock` was removed by hand;
the first pass after a reboot;
and a machine with no state folder to keep the record in.
In each of those it trusts the clock the machine reports,
so a clock set forward by days can make it delete things that look old only because of the step.
On 2026-12-01 at 09:11:48 you accepted those three states as stated limits of the bar for turning the cleanup service on.

What was then measured,
on one rented machine running `chrony`,
about the kernel's own flag for a clock no time server has synchronized:
the flag is set at every boot and stays set until a time service syncs,
which was 14.64 s on that machine,
and for as long as no service runs at all (1200 of 1200 readings over ten minutes);
a hand step sets it,
and putting the clock right by hand does not clear it;
stopping the time service does not set it;
and whether it reads synchronized while the clock is wrong was not measured.
The measurement was one machine,
one image,
one kernel and one time service.
This workstation runs `systemd-timesyncd`,
and its flag read synchronized in one reading of `timedatectl show` on 2026-12-01T15:58:46-05:00.

Options,
best first:

#### Withhold while the kernel marks the clock unsynchronized, and end the withhold when a time service clears it (Recommended)

How it works:
in those three states only,
a cleanup pass asks the kernel once,
with no privilege,
whether the clock is marked as not synchronized to a time server.
While it is marked,
the pass judges no age and removes nothing in any of its five mechanisms,
and prints one line per mechanism and one clock line saying why.
It keeps one extra line in its clock record saying that it withheld,
so the next pass,
which starts about a minute later,
asks again instead of trusting a record from before the reboot;
how that line is kept is a round's to confirm,
and the alternatives are stated in this page's section "What keeps the next pass in the state of having no earlier reading".
The withhold ends at the first pass that finds the mark clear.
Stores for good:
one extra line in the clock record,
and nothing else.
Gives up:
on a machine no time service ever vouches for,
the cleanup never runs (measured:
1200 of 1200 readings unsynchronized over ten minutes);
a clock you put right by hand stays marked until a service syncs;
a time service that was given a wrong time clears the mark and is not seen;
and each withheld pass adds at least six lines to the journal and pays the pass's own work before it decides anything.
Example:
a machine whose clock came back five days ahead after a reboot runs its first pass;
a build tree whose workspace is gone,
last used three days ago,
would count as eight days idle and be removed.
The pass reads the mark and removes nothing.
After the time service puts the clock right,
the next pass keeps the tree at three days.

#### Print one line in each of those three states, read no flag, and withhold nothing

How it works:
in the first pass on an account,
the first pass after a reboot and a pass with no state folder,
the pass prints one line saying that it had no earlier reading of the clock and weighed every age against the clock the machine reports.
It reads no flag and removes exactly as it does today.
Stores for good:
nothing.
Gives up:
it prevents no removal.
It narrows only the "and no line says so" half of your earlier answer,
and it does so in all three states.
Example:
a machine whose clock came back five days ahead after a reboot runs its first pass;
a build tree whose workspace is gone,
last used three days ago,
is removed as eight days idle,
and the summary says before the removals that the pass trusted the clock the machine reports.

#### Read the mark and print a line only where it is set, and withhold nothing

How it works:
in those same three states the pass asks the kernel once whether the clock is marked,
and where it is,
it prints one line saying the ages were weighed against a clock no time service had vouched for.
It removes exactly as it does today.
Stores for good:
nothing.
Gives up:
it prevents no removal either,
and it narrows the "no line says so" half only where the mark is set,
which is every pass after a boot until a service syncs.
Example:
a machine whose clock came back five days ahead after a reboot runs its first pass;
the tree last used three days ago is removed as eight days idle,
and the summary says the clock was marked unsynchronized.

#### Leave the tool as it is

How it works:
nothing changes,
and the three states stay stated limits of the bar.
Stores for good:
the clock record as it is written today,
and the decision record's sentences.
Gives up:
what your earlier answer says it gives up:
a clock set forward by days before the tool's first pass,
before a reboot,
or on a machine with no state folder can make a pass delete things that look old only because of the step,
and no line says so.
Example:
a machine whose clock came back five days ahead after a reboot runs its first pass;
the tree last used three days ago is removed as eight days idle,
and its next build compiles from scratch.

### Question two, asked only if question one's answer withholds: what else may end a withhold, besides the mark clearing

What a person needs before the options:

If a pass withholds because the kernel marks the clock as not synchronized,
the withhold ends at the first pass that finds the mark clear.
On a machine with no time service the mark never clears (measured:
1200 of 1200 readings over ten minutes),
and a clock you put right by hand stays marked until a service syncs (measured).
Any of these may be chosen.
The second and third are complements and may both be chosen;
the withhold then ends at whichever comes first.

#### Nothing else: only the mark reading clear (Recommended)

How it works:
no command and no span;
the withhold ends at the first pass that finds the mark clear.
Stores for good:
nothing.
Gives up:
a machine with no time service never cleans,
and a hand correction does not lift the withhold.
Example:
a machine with no time service;
a build tree whose workspace is gone,
last used eight days ago,
is kept until a time service is installed.

#### A person's command

How it works:
a new command records the wall second and the boot second at which it was run,
and a pass honours it while this boot's clock has not gone backwards since and the two clocks still agree.
The withhold line names the command.
Stores for good:
one more file beside the clock record.
Gives up:
a vouch for a wrong clock lets a pass remove on it,
and nothing tells a person who checked a watch from a program that ran the command as the same user;
on a machine with no state folder there is nowhere to keep the file;
and a person who never learns the command keeps the cleanup stopped.
A removal after a wrong vouch is in one of the three states you already accepted.
Example:
a machine with no time service;
a build tree whose workspace is gone,
last used three days ago,
is withheld;
you check the clock,
run the command,
and the next pass keeps the tree at three days;
a week later the same pass removes a tree last built eight days ago.

#### A span measured on the machine's own boot clock

How it works:
the first withholding pass of a boot records its boot second,
and once a span you choose has passed on that clock,
later passes weigh ages against the clock the machine reports again and say so in one line.
Stores for good:
that boot second as one line in the clock record;
on a machine with no state folder there is nowhere to keep it.
Gives up:
the protection once the span has passed,
and no span has a measured length to build from (the one long wrong-clock window measured ended when the experimenter changed the time service),
so the number is yours to pick.
A removal after the span is in one of the three states you already accepted.
Example:
a machine with no time service and a span of one hour;
a build tree whose workspace is gone,
last used eight days ago,
is kept until the hour has passed,
and removed at the first pass after it.

### Question three: should the same reading also run on passes that do have an earlier reading

What a person needs before the options:

Today a pass that has an earlier reading from the same boot compares the two and does not read the kernel's mark at all.
The mark is set at every boot,
by every hand step,
and for as long as a machine runs without a time service.

#### No, only in the three states (Recommended)

How it works:
no extra read;
a pass with an earlier reading keeps comparing the two clocks as it does today.
Stores for good:
nothing.
Gives up:
a clock marked unsynchronized between two passes is not looked at by the mark,
and the two-clock rule still counts a step it can see.
Example:
a machine with no time service whose record is intact and whose clocks agree;
every pass trusts the comparison and removes a build tree whose workspace is gone and that was last built eight days ago.

#### Yes, on every pass

How it works:
every pass,
with or without an earlier reading,
asks the kernel once whether the clock is marked and withholds while it is.
Stores for good:
nothing.
Gives up:
the cleanup whenever the mark is set and the clock is right,
which includes a machine with no time service for as long as it runs without one,
and a clock a person has just put right.
It gains one thing the two-clock rule cannot see:
a step back and then forward between two passes,
where files written in between look older by the size of the first step.
Even then the withhold only defers the removal,
because those files' times stay wrong until the clock is put right.
Example:
a machine with no time service whose record is intact and whose clocks agree;
the mark is set on every pass,
so every pass withholds,
and a build tree last built eight days ago is never removed.

### Question four: what should a pass do when the reading itself fails

What a person needs before the options:

The reading is one system call,
and a system can refuse it:
a container's system call filter,
or a sandbox,
can make it fail for a caller without the privilege to set the clock.
Whether the containers this project runs do refuse it is in this page's section "What nobody measured".
The two options differ only in that case.

#### Withhold when the reading fails (Recommended)

How it works:
a read that fails is treated like a mark that is set:
the pass judges nothing,
removes nothing,
and its line says that the mark could not be read.
Stores for good:
the withhold line,
as question one's first option stores it.
Gives up:
in a container that refuses the call,
the cleanup stops,
and only its lines say why.
Example:
a container that refuses the call runs the cleanup;
the pass withholds and prints the line,
and a build tree last built eight days ago is kept until the pass runs somewhere the call works.

#### Trust the clock when the reading fails

How it works:
a read that fails is treated as no reading at all,
so the pass does exactly what it does today,
and its line says that the mark could not be read.
Stores for good:
nothing.
Gives up:
the protection in any environment that refuses the call,
with no change from today,
and its line is the only sign.
Example:
the same container;
the pass removes the tree last built eight days ago,
as it does today,
and the line says the mark could not be read.

## What a yes narrows in the decision record

The owner's answer of 2026-12-01 chose "Accept as stated limits (Recommended)".
Its "How it works" says,
in the middle of the option's text:
"the bar then reads "no wrong removal in any state,
except the mount-point state and these three"".
Its "Gives up" line reads:
"a clock set forward by days before the tool's first pass,
before a reboot,
or on a machine with no state folder can make a pass delete things that look old only because of the step,
and no line says so."
The record's own prose after the option adds:
"Closing the states later,
if that measurement shows a way,
stays open,
and it would narrow this answer and not undo it."
That sentence is the recording session's prose and not part of the option the owner chose.

- A yes to the withholding way narrows the "Gives up" line,
  and the bar's exception,
  for the states where the kernel's mark reads unsynchronized,
  and the bar's sentence then keeps its words for the mount-point state,
  and gains a clause:
  a pass that reads the mark unsynchronized removes nothing in those three states.
- What still counts as a wrong removal in those states after such a yes:
  a time service that was itself told a wrong time;
  a machine whose clock was already wrong when its service started and whose service then slewed it;
  a wrong vouch,
  if question two's second option is chosen;
  the expiry of the span,
  if its third option is chosen;
  and a step back and then forward between two passes,
  which the withhold on the mark only defers.
  A time service that has stopped is not one of them:
  stopping the service does not set the mark (state C's 20 readings),
  and a stopped service only sets the clock wrong by drift.
- A yes to question three's second option narrows the same line further:
  the bar's exception then covers only the states above,
  because a pass with an earlier reading also withholds while the mark is set.
- A yes to Way J or Way I narrows only the "and no line says so" half,
  J in all three states and I only where the mark is set.
- A yes to Way A narrows nothing,
  and the answer stands as recorded.

## References and citations

- [the flag measurement][],
  `package/cargo-shadow/cli/doc/whether-the-kernels-synchronized-clock-flag-shows-a-clock-stepped-by-hand-2026-12-01.md`,
  every number and every kernel line this page quotes about the flag,
  and its own section "What the readings do not show" for its limits.
- [the clock-states answer][],
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "One answer of 2026-12-01T09:11:48-05:00:
  the clock states no pass can tell are stated limits of the cleanup's bar".
- [how a pass tells its own clock][],
  `package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md`,
  the rule this page proposes to join.
- [the gate read][],
  `doc/planning/cargo-shadow-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading-evidence/gate-read-of-2026-12-01-a-second-pass-read.md`,
  the read this revision answers,
  and the record of four read-only readings of this workstation.
- `package/cargo-shadow/cli/README.md:3177-3235`,
  the tool's own account of the rule and the three stated limits.
- `libc` 0.2.191,
  read in the copy this crate's lock resolves:
  the file `unix/linux_like/linux/gnu/mod.rs` at line 976 declares:
  `pub fn adjtimex(buf: *mut timex) -> c_int;`,
  the file `unix/linux_like/linux/gnu/b64/mod.rs` at line 112 declares `pub struct timex`,
  and the `ADJ_*` and `STA_*` constants are in `unix/linux_like/linux/gnu/mod.rs` at lines 802 to 828.
  `rustix` 1.1.6,
  which this crate depends on,
  names no `adjtimex` anywhere in its source.
- `man 1 timedatectl`,
  version 262,
  for `show`,
  `timesync-status`,
  `show-timesync` and what `set-time` says about the RTC.
- `man 5 systemd.service`,
  version 262,
  for `ExecCondition=` and `Restart=`.
- `man 8 systemd-timesyncd.service`,
  version 262,
  for `/run/systemd/timesync/synchronized` and for how the service steps or slews.

[the flag measurement]: ../../package/cargo-shadow/cli/doc/whether-the-kernels-synchronized-clock-flag-shows-a-clock-stepped-by-hand-2026-12-01.md
[the clock-states answer]: ../decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md
[how a pass tells its own clock]: ../../package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md
[the gate read]: cargo-shadow-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading-evidence/gate-read-of-2026-12-01-a-second-pass-read.md
