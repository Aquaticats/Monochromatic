# cargo-shadow: whether a pass reads the kernel's flag where it has no earlier reading

**Unapproved and non-final.**
This revision was written on 2026-12-01 by two Pi planning rounds on two branches,
the first from `main` at `126041bea2`
and the second,
which this text is,
from `main` at `c70b695155`.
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
The first revision took its 21 corrections,
C1 to C21,
one at a time in this page's section "What the gate read of 2026-12-01 found,
and what this revision did with each".

A second gate read followed,
again by a Claude Sonnet model that wrote neither this page nor the first read.
It found fourteen of those 21 corrections made,
seven partly made,
and added eighteen findings of its own.
That read is kept beside this page too,
its words unchanged,
at `doc/planning/cargo-shadow-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading-evidence/second-gate-read-of-2026-12-01-a-second-pass-read.md`,
and it is a second pass by another model and no independent review,
as its own head says.
The seven partly made corrections and its eighteen findings are taken one at a time in this page's section "What the second gate read of 2026-12-01 found,
and what this revision did with each".

**Where citations resolve.**
Every `path:line` citation in this page was resolved against the tree of the commit that carries this text,
which is this branch's last merge of `origin/main`,
by a script that printed the line each one names.
That commit cannot name itself in a file it carries,
so its hash is in its own commit message,
and it was re-checked on every tree this branch has had since.
The tree the check last ran on is the one that carries this text,
whose `main` is named in that commit's own message;
before it,
the check ran on the tree of `05088fce8e`,
which merges `main` at `4aee36e92f`,
and the merges after that one touched no file this page cites:
`git diff --stat 4aee36e92f 85ce34dfd5` names one file,
`doc/handover/cli-git-rust-implementation.md`.
That `main` rewrote `src/lean_clock.rs` heavily since the tree the first revision cited
(722 lines against 782,
with the record's reader moved to `src/lean_clock_record_reading.rs`),
and added 46 lines to the crate's `README.md` in three commits after the ones before,
so the first revision's citations were re-resolved onto this tree by content and not carried over,
and the `README.md` ones were re-resolved once more after each of this round's merges of `main`.
A citation beginning `src/` names a file of `package/cargo-shadow/cli`,
one beginning `package/` or `doc/` names a file from the repository root,
`README.md` is the crate's own,
and `Cargo.lock` is `package/cargo-shadow/cli/Cargo.lock`.
Citations into the kernel and into systemd name the lines the measurement page quotes,
which are read there and not here.

**Where quotations come from.**
A script of this round took every span this page marks as a quotation,
found in the page either as a block quote or between a pair of double-quote marks outside a fenced code block,
and not being one of this page's own headings,
option labels or structural lines quoted back by name as cross-references.
It collapsed every run of whitespace in each span to one space,
did the same to each file of a corpus,
and looked for the span in each file.
The corpus is every file this page's section "References and citations" names,
plus the manuals it quotes rendered from the installed pages,
plus the two upstream sources it names.
It checked 47 spans and found all 47,
each in at least one file of that corpus.
The rule it ran,
and the list of files,
are in this page's section "What the second gate read of 2026-12-01 found,
and what this revision did with each",
under "The quotations,
and what the script compared".
A quotation of the page the first revision revised is checked against `238e2184ef`,
which is that page's committed text,
and a quotation of the second gate read against the read kept beside this page.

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
`:439-453`),
and the difference of the two moves is the wall clock's step,
which every age of the pass is weighed against (`src/lean_clock.rs:251`).
In three states a pass has no earlier reading to compare with,
so the rule trusts the clock the machine reports:
a first pass,
or one after the file was removed by hand (`src/lean_clock.rs:211`),
a machine that has booted since the last pass (`:227`),
and a machine with no state directory (`:576`).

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
and this machine's boot clock from `/proc/uptime` in one place (`src/lean_clock.rs:349`).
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
`:439-453`),
and it answers every mechanism through one judgement per process (`src/lean_clock.rs:487`,
`:525`,
`:633`).
Five mechanisms weigh ages against that one answer:
`src/lean_run_steps.rs:123` and `:374`,
`src/lean_run_records_glue.rs:58`,
`src/lean_run_trees.rs:324` and `src/lean_run/toolchain_step.rs:207`.

Two behaviours a new reading would have to join:

- A pass that may weigh no age answers `keeps_everything` true (`src/lean_clock.rs:633`),
  and every mechanism then prints one line instead of its counts (`src/lean_run/mechanism_dispatch.rs:76-78`,
  the gate at `:106-120`),
  and so does `lean records` (`src/lean_command.rs:257-263`).
  Today the only reason for that answer is a `lean-clock` that is there and cannot be read (`src/lean_clock.rs:544`),
  and the clause it prints says so in named words (`src/lean_clock.rs:647-651`):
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
`RestartSec={pause}s` (`src/lean_service_units.rs:120`,
and `src/lean_policy.rs:152` for the sixty seconds),
and `[Install] WantedBy=default.target` (`src/lean_service_units.rs:129`).
The installer writes it into `~/.config/systemd/user` (`src/lean_command.rs:161`),
enables it with `systemctl --user enable --now` (`src/lean_service_units.rs:270`),
and removes the file of the once-a-day timer the older install wrote,
writing no timer again (`:73`,
`:260-267`).
The tool's README says the same in one sentence:
"It is installed for `default.target`,
so the user's manager starts it at login" (`README.md:2866-2867`).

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
and with that page's own limits carried in rather than left behind,
with the one setting that decides the result added to them:
one provider,
one image,
one kernel,
one time service (`chrony`),
configured as the image configured it with `makestep 1 3` and `rtcsync` (`package/cargo-shadow/cli/doc/whether-the-kernels-synchronized-clock-flag-shows-a-clock-stepped-by-hand-2026-12-01.md:43`).
`systemd-timesyncd` appears in 11 readings of one state and as the absent service of another,
`ntpd` and `openntpd` were not measured at all,
and a bare metal machine was not.
This workstation runs `systemd-timesyncd`,
so its own service is the one the measurement saw in 11 readings.

### What one setting of that service decides

`rtcsync` is not a detail of that image's configuration.
`chrony` clears the kernel's mark only when it is set,
which the service's own source says at the version the measured image ran (tag `4.8`),
in the function `set_sync_status` (`sys_timex.c:157-190`):

```c
  /* On Linux clear the UNSYNC flag only if rtcsync is enabled */
  if (!CNF_GetRtcSync())
    synchronised = 0;
```

By the order of the same function the error bound is computed from the service's own error before that check,
so with `rtcsync` absent the mark stays set while `maxerror` reads a healthy clock.
Two consequences follow for every way below that reads the kernel's numbers:
on a machine whose `chrony` has no `rtcsync`,
the mark never clears,
so a withhold on the mark never ends there,
and the error bound reads a synchronized clock where the mark reads an unsynchronized one.
That is a class of machine this page had not named,
and the second workload's "unknown machine" is exactly where it bites.
It is read from the service's source and not measured:
the measured image had `rtcsync` set,
which is why its mark cleared.

The installed manual of the other service says the same thing in its own words about the mark it reads:
`systemd-time-wait-sync` "tries to detect when the kernel marks the system clock as synchronized,
but this detection is not reliable and is intended only as a fallback for compatibility with alternative NTP services that can be used to synchronize time (e.g.,
ntpd,
chronyd)" (`man 8 systemd-time-wait-sync.service`,
version 262.2).
`systemd-timedated` ignores the mark for the same reason,
in the comment the measurement quotes beside `ntp_synced()`:
"Ignore the STA_UNSYNC flag as it may have been set to prevent the kernel from touching the RTC."
So neither of the two other readings of a clock's standing treats the mark as the truth about the clock,
and a page that says every time service maintains it would be overstating what these sources say.

The mark this page is about is `STA_UNSYNC`,
one bit of the kernel's clock status,
and this page also calls it the flag;
where it says a service clears it,
it means a privileged caller writing that bit off (`kernel/time/ntp.c:704-705`,
as the measurement reads it,
and `STA_RONLY` the read-only bits alone,
`include/uapi/linux/timex.h:192-193`).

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

The two arms are in `judge` (`src/lean_clock.rs:174`).
The boot arm is this,
quoted whole (`src/lean_clock.rs:227-242`):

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
the arm above is false and the pass falls through to the step arm (`src/lean_clock.rs:251`):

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

What that leaves is not a withhold that ends,
and it is not silence either.
Only what is older than the bar plus the skew is removed,
so the cleanup under-removes for as long as the skew is counted,
and the line it prints tells a false story:
a step,
where what happened was a reboot.
The next pass and every pass after it finds the two clocks agreeing with that skew counted (the agree arm,
`src/lean_clock.rs:321-334`),
so nothing changes until the boot clock passes the stale record's uptime,
and at the next reboot the boot arm forgets the skew (`src/lean_clock.rs:227-242`),
as a person removing `lean-clock` also does.
The withhold does not end at a service's write in that state;
it ends at the boot clock passing a number,
and what replaces it is not the rule the tool is documented to have.

Two things about that pass are worth stating exactly,
because the earlier page stated them more strongly.
It is not silent:
the forward arm's line says the wall clock moved forward by days,
which is true of the number and false of the cause,
and each pass inside the skew prints the agree arm's line about a step still counted.
And it is not a wrong removal:
nothing is removed that the bar plus the skew would not remove,
so the direction is the safe one;
what it costs is a cleanup that stops doing its job for as long as the skew is counted,
saying why in words that misdescribe it.

The two other no-earlier-reading arms have the fault only if a withhold leaves a record behind:
today the pass saves a record on every pass with a state directory,
the first pass included (`src/lean_clock.rs:593-603`).
So the fault is exactly one:
a record left across a boot,
which is the case a withhold that leaves no record behind does not produce.

So what every repair below has to do is one thing,
and it has two shapes:
it has to leave the next pass with no unmarked record of this boot and no record of an earlier boot,
because either record is what the next pass would compare against and trust.
A repair does that either by writing the record with a marker that sends the next pass back to the kernel (Repairs 1,
4 and 6),
or by leaving no record at all (Repair 2,
and Repair 3's every-pass read needs no record either).
Suppressing the write is not the requirement,
and a sentence saying every repair suppresses it is wrong:
a pass that withholds and writes an unmarked record leaves the withhold one pass long,
and a pass that writes nothing at all leaves the stale record from the earlier boot where it is,
which is the fault traced above.
A build round reading that every repair suppresses the write would have to rediscover that Repair 1 needs it.

### Two facts every repair is weighed against

- The record's parser skips a line whose tag it does not know rather than reading it as a fault (`src/lean_clock.rs:369`).
  A new line in `lean-clock` is therefore invisible to every release that does not know it,
  which is what makes a marker line cheap,
  and also what makes it useless after a downgrade.
- A machine with no state directory has nowhere to keep any of this (`src/lean_clock.rs:576-581`).
  Every pass there takes the first-pass arm of `judge`,
  because `judge_this_pass` reads no record and hands `judge` nothing (`src/lean_clock.rs:534-537`),
  so a way that reads the mark where a pass takes that arm reads it on every pass of such a machine and withholds while it is set:
  every withholding way below reaches that machine.
  What none of them can do there is keep a vouch or a span's start,
  which are the two things Ways D and E store,
  so each of those two reduces there to the way it is built on.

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
a pass that withholds writes the record with the wall second and boot second of this pass,
the step the record it replaces held (unchanged,
because `judge` is not called on a withholding pass),
and one more line saying that the clock was unsynchronized when it last looked,
tagged with a name this version knows and older versions skip,
which the parser's own skip of an unknown tag allows (`src/lean_clock.rs:369`).
While that line is present,
`judge_this_pass` reads the kernel's mark on every pass before `judge` is called,
and answers "keep everything" with its own clause while the mark is set;
the first pass that reads it clear drops the line and calls `judge` against that record,
which is by then a record of this boot one pass old.
Because the record is rewritten on every withholding pass,
the boot arm is never reached while the marker is present.

Stores for good:
one line in `lean-clock`,
and nothing else.
No second file,
no format version change.

Where it fails,
and what it costs:

- A failed marker write reopens the fault it was built to close.
  A save that fails pushes the line "so the next pass compares against an older one" (`src/lean_clock.rs:598-603`),
  and the older record may be the stale one from before the reboot,
  after whose uptime the boot arm stops firing.
  That case is not exotic here:
  this tool exists because a volume had 6.5 MB free (`src/lean_policy.rs:150`),
  and a withhold during disk pressure is exactly when the marker write fails.
  What the repair needs and does not have is a stated answer for that write's failure.
- Removing `lean-clock` by hand is not a way back to today's rule,
  as the earlier revision said it was:
  the next pass is a first pass,
  which is one of the three arms where the way reads the mark,
  so it withholds again while the mark is set (`src/lean_clock.rs:211-218`).
  The only remedies are the mark clearing,
  or a vouch or a span if the owner chooses one.
- Each withholding pass rewrites `wall` and `uptime`,
  so a step made during a withhold is absorbed and never counted:
  if the mark then clears with the clock still wrong,
  the step is lost,
  where today's rule would have counted it.
  A shape that keeps it,
  this revision's suggestion and not measured:
  the withholding pass runs `judge` against its own marked record of this boot,
  since `boot_now` is at or above that record's uptime and the boot arm is therefore not taken,
  and keeps the skew it finds.
- The pass that first reads the mark clear compares two readings of this boot,
  and that is where Repair 2 differs from this one;
  the section "Two repairs,
  two deliveries" below traces both.

Gives up:
an older release reads the three numbers it knows and withholds nothing,
so a downgrade ends the withhold silently;
and the existing keep-everything clause ("the record of the two clocks could not be read",
`src/lean_clock.rs:647-651`) becomes false for this second reason,
so `keep_everything_note` has to take the reason and print one of two sentences,
which is a change to two call sites (`src/lean_run/mechanism_dispatch.rs:77`,
`src/lean_command.rs:260`).

In the five states:
it withholds in the first seconds of a boot,
on a machine with no time service,
after a clock was put right by hand,
and on a machine with no state directory,
where every pass is a first pass and the marker has nowhere to live;
it is not reached for a stopped service or a service told a wrong time,
where the mark reads clear.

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
and the record's two numbers,
which a person may be reading.

Where it fails:
a delete that fails leaves the record of this boot where it is,
so the next pass compares two readings of this boot,
finds them agreeing,
and never asks the kernel at all:
the withhold then lasts exactly one pass.
That is the same shape as Repair 1's failed write,
with a different answer needed for it (a retry,
or a line that says the withhold could not be kept).
On a machine with no state directory there is no record to remove,
so this repair there is the same as doing nothing,
which is the first-pass arm and is correct where the way reads the mark,
so such a machine is still reached by the way;
what it cannot do there is keep a vouch or a span.

In the five states:
the same as Repair 1,
except that the record is gone rather than marked,
so the two journal lines that name `lean-clock` name nothing.

### Two repairs, two deliveries: the pass that reads the mark clear

The earlier revision called Repair 2 "the same as Repair 1,
except that the record is gone",
and said a way "could be built with another at the same delivery".
It cannot,
and the difference is at the one pass where it matters:
the pass that first reads the mark clear.
Traced through `judge` (`src/lean_clock.rs:174`) from the source and not run,
with `CLOCK_STEP_TOLERANCE_SECONDS` at 60 (`src/lean_policy.rs:65`):

- Clock ahead at boot,
  the service putting it back (the measured state D shape):
  - Repair 1:
    the marked record holds the wall second of the last withholding pass,
    five days ahead,
    and its boot second.
    The move is the put-back,
    below minus the tolerance,
    so the put-back arm runs (`src/lean_clock.rs:274-313`):
    `left` is 0,
    the skew is dropped,
    and the line says the wall clock moved back against this machine's boot clock;
    every age is weighed against the corrected clock.
  - Repair 2:
    no record,
    so the first-pass arm runs (`src/lean_clock.rs:211-218`):
    the clock is trusted and nothing is printed.
  Both are right.
- Clock behind at boot,
  the service stepping it forward (a dead battery,
  a machine with no hardware clock,
  a virtual machine):
  - Repair 1:
    the move is the forward one,
    above the tolerance,
    so the forward arm runs (`src/lean_clock.rs:252-273`):
    it counts `skew` of about five days,
    weighs every age against a clock five days early,
    and prints a line saying the wall clock moved forward more than this machine's boot clock did,
    which is a false story,
    because the service has just put it right.
    The skew stays counted until the next boot forgets it (`src/lean_clock.rs:227-242`) or a person removes the file.
  - Repair 2:
    the first-pass arm trusts the corrected clock and counts nothing.

Today's rule has the same fault in that second sequence,
so Repair 1 does not make it worse and Repair 2 ends it.
The earlier text of this page treated only a clock ahead,
and a clock behind at boot is the commoner accident of the two.

So the two are not one delivery with two storings.
Repair 2 is the better one on this trace;
Repair 1 is the one every withholding way here is written against,
because a way that must keep something across a withhold needs a line to keep it in,
and Way E's span is that thing.
A round choosing between them chooses between the false skew of the second bullet above and the lost record of Repair 2,
and question one's first option names both storings so that the choice is not silent.

### Each repair the page keeps, through three passes

Each kept repair is traced here through the three passes that matter:
the first pass that withholds,
the second pass that withholds,
and the first pass that finds the mark clear.
"Where it fails" names the pass and the line of source.

Repair 1,
the marker line:

- First withholding pass.
  Reads `lean-clock`,
  which holds the last pass of an earlier boot or nothing;
  reads the mark,
  which is set;
  weighs no age,
  removes nothing,
  prints one line per mechanism and the clock line;
  and saves `wall` and `uptime` of this pass with the step unchanged and the marker line (`src/lean_clock.rs:593-603`).
- Second withholding pass.
  The marker is present,
  so the mark is read before `judge` is called;
  it is still set,
  so the pass withholds and rewrites the same three numbers and the marker.
  The boot arm is not reached,
  because the record is one pass old and this boot's uptime is above it.
- Pass after the mark clears.
  Drops the marker,
  calls `judge` against the record of one pass ago,
  and saves an unmarked record,
  so the next pass is an ordinary pass.
- Where it fails.
  A failed save keeps the line "so the next pass compares against an older one" (`src/lean_clock.rs:598-603`)
  and the next pass may compare against the record of the earlier boot,
  after whose uptime the boot arm stops firing (D7).

Repair 2,
the record removed:

- First withholding pass.
  Reads the record,
  reads the mark,
  which is set,
  weighs no age,
  and deletes `lean-clock`.
- Second withholding pass.
  No record,
  so `judge` takes the first-pass arm (`src/lean_clock.rs:211-218`);
  the mark is read there,
  is still set,
  and the pass withholds and deletes nothing.
- Pass after the mark clears.
  The first-pass arm again,
  which trusts the clock and saves a record,
  so the pass after it compares two readings of this boot.
- Where it fails.
  A delete that fails leaves the record,
  which is a record of this boot,
  so the next pass compares two readings of this boot,
  finds them agreeing,
  and never reads the mark.

Repair 3,
no memory:

- Every pass reads the mark,
  whichever arm `judge` takes,
  so no record has to be marked and none is deleted.
- Where it fails.
  It does not fail as a withhold;
  what it costs is that it withholds on every pass whose mark is set,
  including the passes with an intact record (Way C).

Repair 4,
a file of its own:

- As Repair 1,
  with the marker in a file beside `lean-clock` instead of a line inside it.
- Where it fails.
  A failed write of that file leaves no marker,
  so the next pass reads the record of this boot,
  finds the two clocks agreeing,
  and never reads the mark;
  and an older release does not know the file at all,
  so a downgrade ends the withhold silently.

Repair 6,
the withhold's start:

- First withholding pass.
  Saves the boot second at which the withhold began as a line in the record,
  and withholds.
- Second withholding pass.
  Reads that line,
  finds this boot's uptime below the start plus the span,
  and withholds.
- Pass after the span.
  Weighs ages against the clock the machine reports and prints one line saying the withhold expired;
  the line is in the record,
  so the next pass does not go back into the withhold.
- Where it fails.
  A failed save loses the start,
  so the span restarts at the next withholding pass;
  and after the span the removal is on a clock nobody vouched for,
  which is what Way E gives up.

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

#### Repair 5, dropped: the unit's condition cannot be restarted

The earlier revision weighed this one and called it "plausible and unproven":
the rendered unit gains `ExecCondition=`,
running a new read-only subcommand that exits 1 while the kernel marks the clock unsynchronized,
so the tool's own code never runs on such a pass,
and the tool writes no record because it never runs.

The source refuses it.
In systemd at tag `v262.2`,
which is the version this workstation's installed manual and code answer to (262.2-1-arch):

- `service_shall_restart` answers `case SERVICE_RESTART_ALWAYS: return s->result != SERVICE_SKIP_CONDITION;`
  (`src/core/service.c:2455-2456`).
- `service_enter_dead` sets `restart_state = _SERVICE_STATE_INVALID; /* Never restart if skipped due to condition failure */`
  when the result is `SERVICE_SKIP_CONDITION` (`src/core/service.c:2513-2516`).
- An `ExecCondition=` exit of 1 to 254 sets exactly that result
  (`src/core/service.c:4951-4955`).

So with `Restart=always` and `RestartSec=60s` (`src/lean_service_units.rs:119-120`)
the unit goes inactive on the first skipped start,
and nothing starts it again before the next login or a manual start,
which is the very outcome the earlier revision rejected for a unit-level `Condition...=`.
The installed manual does not say this,
which is why the earlier revision could weigh the repair at all;
the source does,
and the repair is dropped from this page.

Two things are lost with it,
and neither is claimed here:
a pass a person starts by hand (`lean run`) would never have seen the condition,
and the condition would have reached a machine with no state directory.
Neither is a reason to keep a repair the manager will not restart.

A different shape,
waiting inside `ExecStartPre=` instead of skipping,
would hold the unit in its activating state;
its start timeout and the manager's handling of it would have to be read first,
and this page does not weigh it.

#### Repair 6: keep the withhold's start and let it expire

How it works:
the withholding pass records the boot second at which the withhold began,
in the record,
and every pass whose boot second is below that start plus the span withholds and asks again.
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
and a repair is not interchangeable with another:
Repairs 1 and 2 differ at the pass that reads the mark clear (the section "Two repairs,
two deliveries" above),
and Repair 2 cannot carry a line a way needs to keep.

- Way B,
  withhold and end on the kernel's flag:
  Repair 1.
  The alternative is Repair 2 (no new bytes,
  at the cost of the record and of the false skew the trace above gives Repair 1),
  and Repair 4 is the same behaviour in a file of its own.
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
  Repair 6,
  because the span's start is a line and Repair 2 has no record to keep it in.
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

Repair 5 was a place the read could live instead of in `judge`,
and the manager's own source refuses it (the section "Repair 5,
dropped" above).
On a machine with no state directory every withholding way reaches the machine without a repair,
because every pass there is a first pass and the read is taken there.

## The ways, one by one

Eleven ways are laid out here.
The first eight were in the earlier page,
corrected;
Ways J and K are two the first gate read named as missing,
and the list of two further shapes this page does not weigh is after them.
The failure policy the first gate read also named is no longer a question:
it is settled in this page's section "Settled by the facts and by rules the project has,
open to a veto",
because the premise that a container's filter refuses the read is refuted by the three default profiles the page read.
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
The no-state-directory arm writes nothing and prints one line (`src/lean_clock.rs:576-581`),
the first-pass arm prints nothing (`:211-218`),
and the boot arm prints a line only when a step had been counted (`:228-242`).

#### What it removes, withholds and prints, and what it stores for good

It removes everything its bars name,
weighed against the raw wall clock.
It withholds only on a `lean-clock` it could not read (`src/lean_clock.rs:544`).
It stores `lean-clock` with the wall second,
the boot second and the step,
as the record its header names (`src/lean_clock.rs:82`,
`:439-453`).

#### The five states by name

In the first seconds of a boot,
nothing is withheld and nothing is read,
and a step made before the boot is invisible (`src/lean_clock.rs:227-242`).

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
which was 14.64 s of boot in state A,
with the clear between that reading and the one at 15.14 s,
and 468.43 s in the state D shape,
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
version 262.2),
and the measurement read that the service sends a new request as soon as anyone else changes the clock,
so that withhold should end at the next sync;
how long that is on a machine whose service is slow to poll was not measured.
On a machine running `chrony` with its `makestep` window spent,
state B's twenty minutes show weeks.
On a machine running `chrony` without its `rtcsync` setting,
the mark never clears at all,
so the withhold never ends there even once the clock is right
(that service's own source,
read at tag `4.8` and not measured;
the section "What one setting of that service decides" quotes it).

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
on a machine whose time service is configured so that it never clears the mark (`chrony` without its `rtcsync` setting,
read from that service's source and not measured),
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
at `Cargo.lock:325-328`),
and one `unsafe` block,
of which the crate has one in production today (`src/bounded_run_start.rs:460`).
It also costs Repair 1's arm before `judge` (`src/lean_clock.rs:525`),
the two sentences the keep-everything note has to print,
and controls that state a reading rather than step a clock,
which `install` is for (`src/lean_clock.rs:701`).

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
a machine whose `chrony` has no `rtcsync` and so never clears the mark (read from that service's source,
not measured),
and a clock a person has just put right,
for as long as each lasts.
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
`maxerror` has grown by about 1.8 million microseconds since the last update (500 microseconds a second for an hour,
arithmetic from the growth line [the flag measurement][] quotes),
which a threshold at the ceiling does not catch,
because 1.8 million is far below 16,000,000;
read on the three arms only,
the pass never asks and removes as today.
So at the ceiling this way does not name a stopped service after an hour,
and a threshold that would has no measurement behind it.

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
version 262.2,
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
the stamp is refreshed at the service's next synchronization,
and the measurement read `systemd-timesyncd` sending a new request as soon as anyone else changes the clock,
so a pass after that synchronization withholds nothing and a pass in the seconds before it does;
the kernel's mark ends at the same write,
so on this machine the two behave alike here.
With no service running at all (state H's own shape) the stamp is stale or absent,
and the pass withholds.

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

Only `systemd-timesyncd` is known to write that file:
the installed manual describes it as that service's own,
and says nothing of another service writing it,
which is an absence in the manual and not a rule it states.
So on a machine running `chrony` there is no stamp at all,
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
How a hardware clock becomes five days ahead on a real machine is not said by that record.
In state D a person wrote it with `hwclock --systohc`;
on a real machine it reaches a wrong value by a person writing it,
or by the kernel's own write while the mark was clear (`sync_hw_clock`,
quoted below),
neither of which the measurement produced by itself.
The installed manual's sentence about the time service's saved clock is not one of the ways:
it "saves the local time to disk every time the clock has been synchronized and uses this to possibly advance the system realtime clock on subsequent reboots" (`man 8 systemd-timesyncd.service`,
version 262.2),
which is the system clock and the file `/var/lib/systemd/timesync/clock`,
and the same manual separates that from "a battery-buffered RTC chip".
The earlier revision quoted the sentence with "real-time" and offered it as a way the hardware clock goes wrong,
which the manual does not say.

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
the first-pass arm returns an empty list (`src/lean_clock.rs:211-218`),
and the boot arm prints only when a step had been counted (`:228-242`).
The third already prints one line about the state directory (`:576-581`),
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
version 262.2).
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

A laptop taken off the network two hours ago with its time service still running:
`chronyc tracking` still answers,
its last update is two hours old,
and the pass withholds and prints how far the clock has drifted since.
This is not a state the measurement produced:
it is the running service whose sources are unreachable,
which is in "What nobody measured".
What is arithmetic is where the kernel's mark stands there:
the mark is set by the kernel's own growth only after 8 h 53 min of arithmetic,
so it would read synchronized for another six hours and fifty-three minutes,
and this way's advantage over the mark is that it names the age of the last update rather than waiting for that arithmetic to run out.

#### What it gives up, and what it costs to build

It gives up the machines with no service,
where it has nothing to read,
and it rests on the service's own honesty,
so a service told a wrong time is invisible.
It needs one parser per time service,
a spawned process on every pass it asks on,
and Repair 1.

### Two shapes this page does not weigh, and why

- Waiting for the clock before starting the pass at all.
  `systemd-time-wait-sync.service` and `time-sync.target` are how systemd offers "do not start until the clock is synchronized",
  and the service's own manual says its detection of the kernel's mark "is not reliable and is intended only as a fallback for compatibility with alternative NTP services that can be used to synchronize time (e.g.,
  ntpd,
  chronyd)" (`man 8 systemd-time-wait-sync.service`,
  version 262.2).
  Whether a user unit can order itself after a system target was not read here,
  so the shape is listed in "What nobody measured" and nothing in this page rests on it.
- Waiting inside the pass,
  instead of ending and being started again a minute later.
  A pass that asked the mark until it cleared,
  or until a deadline,
  would write one line instead of at least six a minute,
  and would need no memory across passes at all.
  What it would cost is the pass's own deadline (five hours plus thirty minutes,
  `src/lean_service_units.rs:118`) and the machine-wide work the pass has already done before the gate (`src/lean_run.rs:184-281`).
  This page does not weigh it because nothing measured how long a withhold lasts,
  and a wait whose length is unmeasured cannot be weighed against a pass a minute apart.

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
  read today at `src/lean_clock.rs:349`.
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
- `/var/lib/systemd/timesync/clock`,
  the file the installed manual says the time service "saves the local time to disk" into,
  and of which the same manual says that its modification time "is updated on each successful NTP synchronization or after each SaveIntervalSec= time interval,
  as specified in timesyncd.conf(5)" (`man 8 systemd-timesyncd.service`,
  version 262.2).
  What it gives:
  the last time the service saved its clock,
  which is not the last time it synchronized.
  Could it serve:
  no,
  and it is listed so that a reader does not take it for the stamp of Way G.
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
  version 262.2).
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

- `judge` and its six arms (`src/lean_clock.rs:174`).
  The place a new reading's answer joins,
  and the place where the boot arm (`:227`) makes a stale record the problem Repair 1 exists for.
- `judge_this_pass` (`src/lean_clock.rs:525`).
  The one place the record is composed and saved (`:593-599`,
  the call at `:598`),
  and the place the three arms are distinguished (`:211`,
  `:227`,
  `:576`).
  Could it carry a withhold:
  it is the only place that can,
  and every repair has to change it.
- `keeps_everything` (`src/lean_clock.rs:633`),
  `keep_everything_note` (`:647-651`),
  the dispatch gate (`src/lean_run/mechanism_dispatch.rs:106-120`) and the records command's copy of the same gate (`src/lean_command.rs:257-263`).
  Could it carry a withhold:
  yes,
  and already does for one reason;
  a second reason needs the note to take it,
  and the records command means one gate covers both commands.
- `lines()` (`src/lean_clock.rs:664`) and the two places they are printed (`src/lean_run.rs:267`,
  `src/lean_command.rs:245-247`).
  Could it carry a line:
  yes,
  and it is printed before any mechanism runs.
- `lean-clock` itself:
  three numbers,
  a header (`src/lean_clock.rs:82`),
  a parser that skips a tag it does not know (`:369`),
  and a three-way reading of the name (`src/lean_clock_record_reading.rs:126-167`).
  Could it carry the memory:
  yes,
  as Repair 1,
  and an older release would skip the line.
- The unreadable-record rule (`src/lean_clock.rs:544`).
  It is the precedent every repair follows:
  a record that is there and cannot be read withholds everything,
  and a person is told which file and what to do.
- `read_unlinked_small_text` and `save_staged` (`src/lean_clock_record_reading.rs:181`,
  `src/lean_clock.rs:449`).
  They are how a small record is read without following a link and written without half a line,
  and a new file would use both.
- The state directory and its absence (`src/lean_clock.rs:576-581`;
  `src/lean_run.rs:229-241`).
  It decides where any memory can live,
  and where it cannot:
  a machine with no state directory keeps no record,
  so every pass there is a first pass and a way that reads the mark where a first pass is taken reaches it,
  while a vouch or a span's start has nowhere to live.
- The service unit renderer (`src/lean_service_units.rs:97-135`) and the installer (`:270`).
  Could it carry the read:
  no.
  The condition the earlier revision proposed here (`ExecCondition=`) is not restarted by this manager,
  which the section "Repair 5,
  dropped" reads from systemd's own source at `v262.2`;
  `Restart=always` and `RestartSec=60s` (`:119-120`) restart a pass that exits,
  not one that was skipped.
- The run's pre-gate work (`src/lean_run.rs:184-281`).
  It is not a place to carry a reading but the cost every withheld pass pays.
- The wall-clock guard and its allowance list (`src/lean_no_recursion_tests.rs:338-361`,
  `:369`).
  A new module reading `adjtimex` reads no wall clock,
  so the guard neither covers it nor needs a new entry;
  a new control of its own would be needed to keep it from reading the wall clock later.
- `install` (`src/lean_clock.rs:701`) and the thread-local it fills (`:678`).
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

`README.md:3281-3285`,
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
  every pass reads the kernel's mark,
  so no pass trusts the clock on the strength of a record.
- Repair 6 makes it false while the span lasts.

`README.md:3286-3294`,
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

`README.md:3295-3300`,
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

`README.md:3301-3302`,
"An unreadable record is not among them:
it still withholds a pass",
is unchanged by every way here,
and a yes should say so,
because it is the one withhold the tool has today.

`README.md:2866-2867`,
"It is installed for `default.target`,
so the user's manager starts it at login",
is unchanged by every way here.

`README.md:3258-3260`,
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

A yes to any withholding way changes this,
and the earlier revision had it wrong:
it said a yes to Repair 1,
2,
4 or 6 leaves the sentence true because none of them can keep anything without a state directory.
Reaching the machine and keeping something there are two different things.
`judge_this_pass` reads no record where there is none and hands `judge` nothing (`src/lean_clock.rs:534-537`),
so every pass on such a machine is the first-pass arm,
which is one of the three arms a withholding way reads the mark at:
the withhold holds there,
and the sentence's "every pass trusts the wall clock" becomes false while the mark is set.
What stays true is that a vouch (Way D) and a span's start (Way E) have nowhere to live,
so those two reduce there to the way each is built on,
and the clock page's entry has to say that instead.

`package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md:127-136`,
"Not closed:
a clock set forward with the machine booted in between",
is the state the boot arm's withhold is about,
and a yes narrows it in the same way the README's sentence is narrowed.

`package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md:177-188`,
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

These entries record what the first revision did,
in its own words.
Where the second gate read found one of them partly made,
the section after this one says what this revision changed;
the citations in these entries were re-resolved with the rest of the page,
so the numbers here are this tree's and not the numbers that revision read,
and the text of the sections they describe may have moved again.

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
The new section "What keeps the next pass in the state of having no earlier reading" reads `judge` at `src/lean_clock.rs:174`,
and says from the source what a pass does today:
once this boot's uptime passes a stale record's uptime,
it falls from the boot arm (`:227`) to the step arm (`:251`),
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
The new section "Where a yes reverses what the tool's own documents say" quotes `README.md:3281-3285` and the clock page's sentences,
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
The boot arm is cited as `src/lean_clock.rs:227-242`,
the no-state-directory arm as `:576-581`,
`save_record` as `:439-453`,
`install` as `:701`,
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

## What the second gate read of 2026-12-01 found, and what this revision did with each

The read is kept beside this page,
its words unchanged,
at `doc/planning/cargo-shadow-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading-evidence/second-gate-read-of-2026-12-01-a-second-pass-read.md`.
It grades fourteen of the first read's 21 corrections made and seven partly made,
and adds eighteen findings of its own.
The seven and the eighteen are taken here in its order.
Each was checked against the file and line it cites,
and where a finding holds the page changed and the entry says where.
Every one of the eighteen held on that check.
Two places where this page reads a source differently from the review are said so in the entry itself (D9 and D17),
and one where the review's own remedy would have been wrong (D6's "the correct statement") is corrected in the entry and applied.

### The seven the review grades as partly made

#### C1: the withhold does not survive the boot arm

Made,
and the repair list it added is corrected here.
The trace of what a pass does today was right (the boot arm at `src/lean_clock.rs:227-242`,
the fall-through at `:251`,
the forward arm at `:252-273`),
and the sentence about what that leaves was too strong:
the corrected statement is in this page's section "What keeps the next pass in the state of having no earlier reading",
which now says what is removed (what is older than the bar plus the skew),
that the line is false about the cause and not silent,
and that the skew ends at the next boot as well as at a person's removal.
Six repairs became five:
Repair 5 was dropped because the manager's own source refuses it (D5),
Repairs 1 and 2 are no longer called one delivery (D4),
and the requirement stated before the repairs is no longer "suppress the write" (D3).

#### C4: Way G's rule did not produce its example

Made.
The first revision corrected Way G's own section and left the ranking's sentence about it,
which said G "delivers no protection at all" on a machine running another service and that G "can name a stopped service where the bit cannot".
Both are gone from the ranking's G entry,
which now says what G rests on and that naming a stopped service needs a bound nobody measured.
Way G's own section also gained the two corrections the review's finding implies:
its hand-step state now says the stamp is refreshed at the service's next synchronization,
so the stamp and the mark end at the same write on this machine,
and its "Only `systemd-timesyncd` writes that file" is now stated as an absence in the manual and not as a rule the manual gives.

#### C6: Way I's line is not a line a minute

Made.
The sentence that brought "every pass" back is gone with the questions that held it:
the disclosure question's first option says the line comes once in each of the three states,
and its second option says the line comes once per boot and only where the mark is set.
Way I's own section already said once per withhold state,
and it is unchanged.

#### C11: arithmetic, and the stopped service separated from the unreachable source

Made.
The claim in the first revision's C11 entry that every use of 8 h 53 min carried the label arithmetic was not true:
four places carried none (Way F's stopped-service sentence,
Way K's laptop example,
"What nobody measured"'s unreachable-source item,
and the first ranking's G entry).
Each now carries it,
and the laptop example is marked as the running service whose sources are unreachable,
a state the measurement did not produce,
with the arithmetic stated as arithmetic.

#### C16: reconcile with the README and the clock page

Made.
The clock page's "Not closed:
a machine with no state directory" entry was mishandled:
the first revision told the next round that a yes to Repair 1,
2,
4 or 6 leaves it true,
which is wrong,
because every pass on such a machine is a first pass and every withholding way reads the mark there (D6).
The section "Where a yes reverses what the tool's own documents say" now says what changes:
the entry's "every pass trusts the wall clock" becomes false while the mark is set,
and what stays true is that a vouch and a span's start have nowhere to live there.

#### C19: the questions

Made.
The four questions are replaced by four that ask one decision each:
a withhold (yes or no),
what else may end it (asked only after a yes),
a disclosure line,
and the fourth state of a step back and then forward.
A withhold and a line are no longer offered as alternatives:
they are questions one and three,
and every combination is reachable.
No option points at another option's text,
no option needs a label this page has not given,
and the stem facts are the measurement's own,
with the property this workstation read named as the property it is (D1) and the 14.64 s and 15.14 s interval stated as an interval (D12).
The ways the questions do not offer are named with a reason each,
in the questions' own section.

#### C20: citations, and the 27 minutes

Made.
The page's head now names the tree its citations resolve against,
and says that `main` rewrote the two files the citations mostly name.
Every citation was re-resolved onto this tree by a script that read the old line's text and found the same text in the new file,
and the 10 it could not resolve that way were resolved by hand and are listed in this round's report.
The 27-minute argument was already gone;
the "this costs nothing" sentence was already replaced.

### The eighteen new findings

#### D1: the workstation's mark was never read

Made.
The page called the one reading of `timedatectl show` a reading of the kernel's mark.
It is not:
the property `NTPSynchronized` is `return txc.maxerror < 16000000;` (`src/timedate/timedated.c:568-577`,
as the measurement reads it),
which is the error bound and ignores the mark,
with the comment the measurement quotes beside it.
The question one stem now says that `NTPSynchronized=yes` was the property,
that the property is built from the error bound and ignores the mark,
and that the mark itself has not been read on this workstation;
the ranking's first workload says the same.
The same correction is in the ranking's first workload and in the stem of question one.

#### D2: a configured time service can leave the mark set while it is synchronized

Made.
The page said the mark is one "which every time service maintains",
and that Way F's shippable form "is the bit again with an extra field",
and it never named the class of machine whose service leaves the mark set.
Three things changed:
a new subsection of "The measured states,
named" reads `chrony`'s own source at tag `4.8` (the version the measured image ran)
and quotes the two lines that clear the mark only when `rtcsync` is set;
that the measured image had `rtcsync` set is now stated with the measurement's limits;
and the installed manual of `systemd-time-wait-sync` and `systemd-timedated`'s comment are quoted as two other readings that do not treat the mark as the truth.
Way B's and Way C's "Gives up" now name a machine whose `chrony` has no `rtcsync`,
question one's "Gives up" names it,
and the ranking's second workload names it as the class where a withhold never lifts.
Way F at the ceiling is no longer described as the mark again:
on such a machine it reads the clock healthy and lets the pass clean,
which is F's advantage and is in the second ranking's reason for F above B.

#### D3: the section that answers C1 states a requirement its own recommended repair breaks

Made.
The sentence "which is why every repair below suppresses that write" and the two-part requirement after it are replaced by what is true:
no withholding pass may leave an unmarked record of this boot,
or a record of an earlier boot,
for the next pass to read,
and a repair does that either by writing the record marked (Repairs 1,
4 and 6) or by leaving no record (Repairs 2 and 3).
The section says outright that suppressing the write is not the requirement,
and names the two failures the old sentence would have caused.

#### D4: Repairs 1 and 2 are not one delivery, and question one prejudged the wrong one

Made.
The page called Repair 2 "the same as Repair 1,
except that the record is gone" and said a way "could be built with another at the same delivery".
Both sentences are gone,
and a new section traces the pass that first reads the mark clear through `judge`,
in both signs of the service's first step beyond the sixty-second tolerance:
a clock ahead put back (both repairs right),
and a clock behind stepped forward (Repair 1 counts a false skew of about five days and prints a false story,
Repair 2 trusts the corrected clock).
The page says today's rule has the same fault in the second sequence,
so Repair 1 does not make it worse and Repair 2 ends it,
and that a clock behind at boot is the commoner accident,
which the page had not treated.
Question one's storing is now stated as one of two named forms,
so a round cannot change it silently.

#### D5: Repair 5 cannot work

Made.
The section is now "Repair 5,
dropped",
and it gives the source:
`service_shall_restart` returns false for `SERVICE_SKIP_CONDITION` under `SERVICE_RESTART_ALWAYS` (`src/core/service.c:2455-2456`),
`service_enter_dead` sets the restart state invalid for the same condition (`src/core/service.c:2513-2516`),
and an `ExecCondition=` exit of 1 to 254 is what sets it (`src/core/service.c:4951-4955`),
at tag `v262.2`.
The "What nobody measured" item that kept the repair alive is closed to the other shape (a wait in `ExecStartPre=`),
and the "parts of the tool that already run" list now says the unit renderer cannot carry the read.

#### D6: the no-state-directory case is told two ways

Made.
The review's own summary of this one was right and its remedy sentence is what the page now says:
every withholding way reaches a machine with no state directory,
because every pass there is a first pass and the first-pass arm is one of the three arms,
and what no way can keep there is a vouch or a span's start.
Changed in four places:
"Two facts every repair is weighed against",
"Which withholding way takes which repair",
Way D's and Way E's no-state-directory sentences,
and "Where a yes reverses what the tool's own documents say".
The two claims that Repair 5 was "the only one that reaches" that machine are gone with Repair 5.

#### D7: gaps in Repair 1

Made.
Repair 1 gained a "Where it fails,
and what it costs" list with three entries:
a failed marker write reopens the fault,
with the line the code prints (`src/lean_clock.rs:598-603`) and the reason disk pressure is exactly when that happens (`src/lean_policy.rs:150`);
removing `lean-clock` is not a way back to today's rule,
because the next pass is a first pass and the way reads the mark there (`src/lean_clock.rs:211-218`);
and a step made during a withhold is absorbed and never counted,
with the shape that keeps it (running `judge` against the pass's own marked record of this boot) marked as this revision's suggestion and not measured.
The page's how-it-works also says what the marker write stores (the step the replaced record held,
unchanged).

#### D8: today's behaviour after the fall-through is overstated

Made.
The passage now says what is removed (what is older than the bar plus the skew),
that the line is not silent but false about the cause,
that each pass inside the skew prints the agree arm's line,
and that the skew ends at the next boot as well as at a person's removal.
The sentence "nothing that should be removed is removed" is gone.

#### D9: question four is not the owner's, cites an entry that is not there, and rests on a premise the sources refute

Made.
The question is gone.
Its false cross-reference (the section "What nobody measured" held no such entry) is gone with it,
and so is the "as question one's first option stores it" pointer.
The answer is recorded in this page's section "Settled by the facts and by rules the project has,
open to a veto",
with the three default system call profiles read at the versions this page names,
with the project's rule for a clock reading that cannot be taken,
and with the difference the review asked for said plainly:
the rule the project has names a record that cannot be read,
which has a remedy (a person removes the file),
where a refused call has none,
so adopting the withhold there accepts a lockout in such an environment.
This page adds one thing the review did not:
the rule's words do not reach a failed kernel read,
so the application is this page's reading of the rule's direction,
and the section says so.

#### D10: question one bundles a withhold with a printed line, and the ways dropped from the questions are not explained

Made.
The withhold and the disclosure are questions one and three,
and no option offers one as the alternative to the other.
Each way the questions do not offer now has a sentence in the questions' section "Ways not put to the owner,
and why":
G (only one service is known to write the stamp and its bound is unmeasured),
H (it cannot see the reboot state),
K (its answer in the states that matter is unread),
F (its threshold is unmeasured),
and the every-pass read (settled,
with the veto open).

#### D11: the recommended labels follow the first workload without saying so

Made.
Every recommendation names what it follows:
"Recommended for this workstation" is the first workload,
"Recommended for both workloads" is a choice that is not a workload question,
and no recommendation is made for the second workload alone.
The second workload is now stated as what it is:
nothing in this repository says that anyone else installs the tool,
which is published,
and the workload is ranked because a published tool may be installed.
The first workload's bullet also says what the one reading of `timedatectl show` did and did not read (D1),
and the second's says that a `chrony` without `rtcsync` never lifts a withhold.

#### D12: facts in question one's stem that are stated more firmly than the page's own sources

Made.
The stem gives the interval (unsynchronized through 14.64 s,
synchronized from 15.14 s) and not a moment;
it says the stopped-service reading is all 20 readings over the 19 seconds measured;
and it carries the kernel's own nine hours as arithmetic.
The seven-day and twenty-one-day bars are both named where the stem names a bar.

#### D13: two examples extend the owner's earlier yes as if it covered a new removal

Made.
Both options that end a withhold without the mark clearing now say that a removal after the vouch,
or after the span,
is this page's reading of the answer and not the answer's words,
and invite the owner to say if the bar should count it.
"What a yes narrows" says the same and gives the reason the review gives:
the pass that removes then has an earlier reading of the clock,
and the three states are defined by not having one.

#### D14: the fourth state is already true today, and question three's first option did not say so

Made.
It is question four now,
stated as true of the tool today whatever the other answers are,
with the source (`src/lean_policy.rs:65` for the tolerance,
`src/lean_clock.rs:251-253` for what is counted) and the window (a pass interval).
"What a yes narrows" no longer lists it among what still counts in the three states,
and says why that listing was wrong.

#### D15: question one's third option brings back "every pass"

Made.
The line is printed once in each of the three states,
once per boot where the mark gates it,
and the disclosure options say so.

#### D16: the journal cost is never given as a rate

Made.
Question one's "Gives up" now gives the rate:
at most about 1,440 passes and at least about 8,640 lines a day while a withhold lasts (arithmetic from the 60-second pause,
`src/lean_policy.rs:152`),
for ever on a machine nothing clears.
"What nobody measured" now says what would give the time cost as a rate rather than a count:
one timed withheld pass and one timed pass in the same hour,
reported as the ratio of the two,
and the journal's own line count over a day of withholding,
which is also what would settle how much of the pass's pre-gate work a withhold keeps.

#### D17: Way H misreads a manual sentence, and the quotation check was not exact

Made.
Way H now says the manual's sentence is about the system clock and the file `/var/lib/systemd/timesync/clock`,
quotes it as "system realtime clock",
and says the manual separates that from a battery-buffered RTC chip.
It names the two ways a hardware clock reaches a wrong value (a person writing it,
and the kernel's own write while the mark is clear) and says the measurement produced neither by itself.
Way F's example no longer says 1.8 million microseconds is above a ceiling of 16,000,000;
it says the bound has grown by about 1.8 million and that a threshold at the ceiling does not catch it.
The page's head no longer claims a count of quotations with no rule behind it (see "The quotations,
and what the script compared").

#### D18: the bar's sentence the page quotes is no longer the current one

Made.
"What a yes narrows" now starts from the record's current sentence (5972-5976):
"no wrong removal in any state,
except the mount-point state,
the three clock states,
and this one",
where "this one" is the cut mount record,
and says that a yes makes the clock-state exception narrower rather than adding a clause of its own.

### The quotations, and what the script compared

A script of this round read the page and took every span it marks as a quotation:
each block quote (a paragraph whose lines begin `>`),
and each run of text between two `"` marks outside a fenced code block holding at least 25 non-whitespace characters,
except a span that is one of this page's own headings or part of an option's label,
which are cross-references and not quotations.
It collapsed every run of whitespace in each span to one space,
did the same to each file of a corpus,
and looked for the span in each file.
The corpus is every file this page's section "References and citations" names,
plus the manuals it quotes rendered from the installed pages (`man 5 systemd.service`,
`man 8 systemd-timesyncd.service`,
`man 8 systemd-time-wait-sync.service`,
`man 1 timedatectl`,
`man 5 proc_uptime`,
`man 2 adjtimex`,
all at systemd 262.2 or the kernel's own pages),
plus `chrony`'s `sys_timex.c` at tag `4.8` and systemd's `src/core/service.c` at tag `v262.2`,
plus the page the first revision revised at `238e2184ef`.

It checked 47 spans and found all 47,
so this page lists no span it could not find;
the same count stands in the page's head,
and the script's own output is kept with this round's report.
The rule above is the rule it ran.
A quotation of the page the first revision revised is checked against `238e2184ef`,
a quotation of the second gate read against the read kept beside this page,
and a quotation of a manual against the installed manual at 262.2.

## Settled by the facts and by rules the project has, open to a veto

The second gate read names three points it says are not the owner's to decide.
Each is taken here with the fact or the rule that settles it,
and with what a veto would change.
A veto is a word from the owner and not a fourth question:
each of these is recorded as taken,
with the veto open,
and a round that builds anything records it in `doc/decision/` in the same words.

### Whether the mark should also be read on passes that do have an earlier reading

Settled:
no,
and the facts decide it rather than a preference.
Such a read's one gain is a deferral:
two steps between two passes that cancel leave the files written in between stamped early,
and clearing the mark does not repair a file's time,
so the removal comes back at the first pass after the mark clears.
What it costs is a second class of lockout:
every pass whose record is intact and whose two clocks agree would withhold while the mark is set,
where today it compares and goes on.
That is the class the first workload does not need and the second cannot afford (the section "Ranking").
A veto would buy the delay and not the protection,
and would put that class of lockout back.

### What a pass does when the mark cannot be read

Settled:
withhold,
and say in one line that the mark could not be read.
Two things settle it,
and one of them does not reach this case by its own words,
which is said here rather than hidden.
The project's stated direction for a clock reading that cannot be taken is to keep:
"The direction is to keep,
which is the safe one" (`package/cargo-shadow/cli/README.md:3231-3232`),
and its rule for a clock record that cannot be read weighs no age and prints one line naming the file (`package/cargo-shadow/cli/README.md:3264-3275`;
decision record 5318-5326,
which the session took with the owner's veto open).
That rule's words name a record,
so applying its direction to a failed read of the kernel's mark is this page's reading of the rule and not the rule's text.
The premise that made the question live is gone:
the three default system call profiles of the container tools this project runs allow `adjtimex` and `clock_adjtime` unconditionally,
and gate only `clock_settime` and `settimeofday` on `CAP_SYS_TIME`
(`containers/common` `pkg/seccomp/seccomp.json`,
`moby/profiles` `seccomp/default.json`,
and the installed `/usr/share/containers/seccomp.json` from `containers-common` 1:0.70.0-2 with `podman` 6.2.1).
The read asks with `modes` 0,
which the kernel does not refuse an ordinary user,
as the measurement's own refused-write arm shows (the refusal is of a write).
No environment the tool is known to run in refuses the call.
A veto would make a refused read trust the clock,
which is the direction that removes:
in such an environment the withhold would be gone,
and no line would say why.
A round that finds a real environment refusing the call returns with the facts.

### Which storing keeps the withhold across passes

Settled:
a build detail,
decided by the trace in the section "Two repairs,
two deliveries" and not by the owner.
The trace is read from `judge` (`src/lean_clock.rs:174`):
with a marked record the pass that reads the mark clear compares two readings of this boot and counts a false skew of about five days if the service has just stepped a clock that was behind;
with no record it trusts the corrected clock.
Repair 1 is the only storing that can carry a line a way needs,
which is Way E's span.
A veto would be the owner saying which storing is built,
and question one's first option names both so that the answer is not silent.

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
- What a withheld pass costs in time,
  and what it costs as a rate.
  The two measured ends are 0.052 s for a pass with nothing to do (`src/lean_policy.rs:136`) and at least 27 minutes for an idle pass here (`:146`),
  and which of the two a withheld pass resembles depends on where the gate sits,
  which is a cost of the repair and not of the reading.
  What is known from the source is that a withheld pass does not reach the three mechanisms whose machine-wide listings make an idle pass long,
  because the gate returns at the top of the mechanism dispatch (`src/lean_run/mechanism_dispatch.rs:106-120`),
  so what it keeps is the run's pre-gate work (`src/lean_run.rs:184-281`).
  Read from source and not measured,
  and what `pinned_by` over the base costs in that work was not read.
  The page can give the journal cost only as a count for each pass.
  To give either as a rate,
  two things would have to be measured in one hour on the same machine:
  one pass with `keeps_everything` true and one with it false,
  timed and reported as the ratio of the two;
  and the lines the journal holds over a day in which the withhold never clears,
  counted rather than derived from the pause.
  Until then the rate in question one's "Gives up" is arithmetic from the 60-second pause,
  and it says so.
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
  version 262.2),
  and the measurement's read of `timedated.c:920` shows the `clock_settime` call and nothing about the RTC.
  What would settle it:
  reading `timedated.c` at the version this workstation runs,
  or a rented machine on which `timedatectl set-time` is run and the RTC read before and after.
  Listed as unread.
- Whether a user unit can order itself after `time-sync.target`,
  which is what would decide whether
  `systemd-time-wait-sync.service` can hold a cleanup pass back before the clock is synchronized.
  The installed manual describes the service and says its detection of the kernel's mark is "not reliable" (`man 8 systemd-time-wait-sync.service`,
  version 262.2);
  it does not say whether a user manager's unit can order itself after a system target.
  What would settle it:
  systemd's own documentation of user units' ordering against system targets at version 262.2,
  or a container of the round's own with a busy `default.target` and a unit ordered after a target that never activates.
  Listed as unread.
- Whether `/proc/stat`'s `btime` is a second recorded at boot or one recomputed from the wall clock,
  which decides whether it can detect a step since the boot with no state at all.
  What would settle it:
  `fs/proc/stat.c` and the function it calls,
  at a named kernel version,
  or a rented machine in which the clock is stepped and `btime` read before and after.
  Listed as unread.
- Whether systemd restarts a unit whose `ExecCondition=` skipped it.
  This one was asked and is answered from the source,
  not run:
the answer is no (`src/core/service.c:2455-2456` and `2513-2516` at tag `v262.2`),
which is why Repair 5 is dropped.
What is left unread is the other shape:
whether `ExecStartPre=` can hold a unit in its activating state past the mark's own clearing,
and what the start timeout and the manager's handling of it do then.
What would settle it:
the same container or guest,
  a unit whose `ExecStartPre=` waits on a timer,
and its journal read for the start timeout's line.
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
Each list gives one reason for every adjacent pair,
and each reason says what it rests on:
a measured reading,
a line of source,
or a value the page states as one.

- **The first workload** is one person's workstation that runs a time service,
  which is what this tool is built for and what this workstation is:
  `systemd-timesyncd` runs here,
  and the property `timedatectl show` calls `NTPSynchronized` read yes in the one reading on record (2026-12-01T15:58:46-05:00,
  in the gate read beside this page).
  That property is built from the kernel's error bound (`return txc.maxerror < 16000000;`,
  as the measurement reads it) and ignores the kernel's mark,
  so it is not the mark:
  the mark itself has not been read on this workstation.
  On such a machine the mark is set from before any program runs until the service's first sync,
  and after a hand step until the service's next write.
- **The second workload** is other people's machines running the published tool:
  an unknown machine,
  possibly with no time service at all,
  and possibly with `chrony` or `ntpd` rather than `systemd-timesyncd`.
  Nothing in this repository says that anyone else installs the tool;
  it is published,
  and this workload is ranked because a published tool may be installed.
  On such a machine a withhold that only a time service can lift may never lift,
  and on a machine whose `chrony` has no `rtcsync` it never lifts at all.

### The first workload: one person's workstation that runs a time service

1.  Way B,
    withhold in the three states and end it when the mark clears.
    It prevents the wrong removal in exactly the states the owner accepted,
    it rests on the kernel's own mark,
    which the measurement read set in every state that produced a wrong clock and clear only where a service had just measured the clock,
    and its withhold ends by itself here,
    because this machine's service writes the clock at boot and after a hand step.
    It stores one marker line,
    and it costs a direct `libc` dependency and one `unsafe` call.
2.  Way G,
    the time service's stamp file.
    Reason for B above it:
    on this machine the two deliver the same protection,
    and what separates them is what each rests on.
    B reads the kernel's own mark,
    which no change of time service removes;
    G reads one service's file,
    needs a bound nobody measured before it can name a stopped service,
    and is gone if the machine switches to another service.
    It costs one file read and no dependency.
3.  Way C,
    read the mark on every pass.
    Reason for G above it:
    C withholds on every pass whose mark is set,
    including passes whose record is intact and whose two clocks agree,
    and that class of lockout is one the owner was not asked to accept;
    its one further case,
    two steps between two passes that cancel,
    is a deferral and not a prevention,
    because clearing the mark does not repair the files' times.
    So C buys a wider lockout and prevents no removal that B and G do not.
4.  Way D,
    a person's command.
    Reason for C above it:
    D prevents what B prevents and adds an override this machine does not need,
    because its service lifts the withhold by itself;
    the vouch can be written by any program run as the same user,
    which is a way to remove on a clock nobody checked,
    and it stores a second file.
    Its hazards are larger than C's even though C's lockout is wider.
5.  Way F,
    the kernel's error bound.
    Reason for D above it:
    at the closest threshold it can ship without a measurement,
    the ceiling,
    F is the mark's own comparison,
    so it prevents what D prevents;
    it adds a false lockout a suspend can cause,
    because `maxerror` grows while a machine is suspended (arithmetic from the growth line the measurement quotes),
    and a threshold below the ceiling needs a measurement of this workstation first.
    F's extra field buys nothing at the ceiling,
    where D's override at least has a purpose.
6.  Way K,
    the time service's own report.
    Reason for F above it:
    F's read is one call that answers in the same shape everywhere,
    while K's answer in the states that matter was not read:
    whether `chronyc` answers after a stop,
    and whether `timedatectl timesync-status` answers before a first sync.
    A way whose answer is unread is not placed above one whose answer is known.
7.  Way E,
    the withhold that expires.
    Reason for K above it:
    K's protection lasts as long as the withhold does;
    E's ends at a span with no measured anchor,
    after which it removes on a clock nobody vouched for.
8.  Way J,
    a line in each of the three states and no flag read.
    Reason for E above it:
    E prevents removals inside its span;
    J prevents none.
9.  Way I,
    read and print in the three states.
    Reason for J above it:
    J says the line in all three states,
    where I says it only where the mark is set,
    once per boot,
    and costs a `libc` dependency and an `unsafe` call for that.
10. Way A,
    leave the tool as it is.
    Reason for I above it:
    I says something in the boot window,
    where A says nothing,
    and that silence is the half of the owner's answer about "no line says so".
11. Way H,
    compare the hardware clock.
    Reason for A above it:
    H cannot see the reboot state at all,
    because the clock it compares came from the clock it compares against,
    and it withholds after a `date --set`,
    which is an inference from the kernel lines the measurement quotes,
    not a reading.
    A at least delivers the accepted behaviour.

Where this differs from the first gate read's order (B,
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
  so what D costs here is a second file and a command any program run as the user can write.
- G third there and second here:
  G delivers B's protection on this machine and D delivers nothing B does not,
  which the first read weighed the other way round.
- F sixth there and fifth here:
  the first read ranked F on a threshold it cannot ship,
  and this page ranks it on the one that ships,
  which is the ceiling and therefore the mark again.
- E fourth there and seventh here:
  the first read's E rested on the 461.8 s figure that its own C2 removed,
  so what E delivers is a span the owner invents,
  and the ways this page puts above it protect without one.
- K is new,
  and the first read ranked it not at all:
  it sits above E because its protection has no expiry and E's does.
- C third here and fourth there is C and D swapped:
  see the D reason above.

The middle of this list is where a reader should be most careful.
The pairs at the top (B over G),
at C over D,
and at the bottom (E,
J,
I,
A,
H) rest on source or on the definitions;
the pairs G over C and D over F rest on a value this page states (how much lockout is worth how much storage),
and a reader who weighs those differently can move C above G or F above D without touching any fact here.

### The second workload: other people's machines running the published tool

1.  Way D,
    a person's command.
    It prevents the wrong removal and gives a way out that always exists,
    on a machine whose service may never clear the mark;
    its cost,
    a vouch a program could write,
    is real and unchanged here.
2.  Way E,
    the withhold that expires.
    Reason for D above it,
    which is a value call and not a measurement:
    E keeps the tool running on a machine nobody attends,
    because the withhold ends by itself,
    while D's protection lasts as long as somebody knows the command.
    This page puts D first because it never removes on a clock nobody vouched for,
    which is what the bar is about;
    a reader who weighs an unattended machine's cleaning higher flips these two,
    and nothing else in the list moves.
3.  Way J,
    a line in each of the three states.
    Reason for E above it:
    E prevents removals inside its span;
    J prevents none.
4.  Way I,
    read and print.
    Reason for J above it:
    J says the line in all three states,
    where I says it only where the mark is set.
5.  Way A,
    leave the tool as it is.
    Reason for I above it:
    I says something about what it trusted;
    A says nothing.
6.  Way C,
    read on every pass.
    Reason for A above it:
    A delivers the accepted behaviour,
    while C on a machine with no service withholds on every pass and the cleanup never runs,
    which is the tool not doing its job.
7.  Way F,
    the error bound.
    Reason for C above it:
    both lock a machine with no service out,
    and F can ship only after a measurement of the threshold,
    while C needs no repair and no threshold.
    F's advantage on a machine whose `chrony` has no `rtcsync` (it cleans there,
    where C does not) is real and does not outweigh a threshold nobody measured.
8.  Way B,
    withhold and end on the mark.
    Reason for F above it:
    on a machine whose service leaves the mark set,
    B withholds for good,
    where F's bound reads the clock healthy and the pass cleans;
    B needs a marker line and F a measurement,
    and this page puts the wider lockout lower.
9.  Way G,
    the stamp file.
    Reason for B above it:
    G locks out every machine not running `systemd-timesyncd`,
    which is a wider class than B's (a machine whose service leaves the mark set,
    or none),
    and it needs a bound for the stopped-service case.
10. Way H,
    compare the hardware clock.
    Reason for G above it:
    G at least lifts where `systemd-timesyncd` runs;
    H cannot see the reboot state at all,
    and it withholds after a `date --set` where the RTC is not written.

Where this differs from the first revision's order for this workload (D,
E,
J,
I,
A,
C,
B,
F,
G,
H) and why:
F moves above B,
because on a machine whose `chrony` has no `rtcsync` F's bound reads the clock healthy and lets the pass clean where B locks the machine out for good,
which the first revision did not know (that class was not named in it),
and because among lockout ways this page orders by how much each adds to the lockout.

## Questions for the owner

Four questions.
The first asks whether a pass should withhold at all;
the second,
asked only if the first is answered yes,
asks what else may end a withhold;
the third asks whether a pass that does remove in those states should say so in a line,
and it is a question of its own,
because a withhold and a printed line are complements and not alternatives:
a yes to the first and a yes to the third is a pass that withholds while the mark is set and says why it trusted the clock where it did not.
The fourth asks about a state the tool is in today and that the owner has not been asked about.

Each option is written whole,
so it can be put without this page,
and each says how it works,
what it stores for good,
what it gives up and one example.
A recommendation names the workload it follows:
"Recommended for this workstation" is the first workload of this page's ranking,
one person's workstation running `systemd-timesyncd`,
which is what this machine is;
"Recommended for both workloads" is a choice that is not a workload question at all,
because it changes what a pass says or accepts rather than what it reads;
and no recommendation here is made for the second workload alone,
other people's unknown machines,
and this page says where the same answer would differ there.

### Question one: in the three states where a pass has no earlier reading of the clock, should it remove nothing while the kernel marks the clock as not synchronized?

What a person needs before the options:

`cargo-shadow`'s cleanup pass deletes build folders and other files once an age it reads from the file system passes a bar:
two days for a build unit,
seven days for a tree whose workspace is gone,
twenty-one for a tree nothing identifies.
It catches a wall clock set forward by days by comparing two readings of the clock taken by two passes.
It cannot compare in three states:
the first pass on an account,
or the first pass after the file `lean-clock` was removed by hand;
the first pass after a reboot;
and a machine with no state folder to keep the record in.
In each it trusts the clock the machine reports,
so a clock set forward by days can make it delete things that look old only because of the step.
On 2026-12-01 at 09:11:48 you accepted those three states as stated limits of the bar for turning the cleanup service on.

The kernel keeps a mark,
readable without privilege,
saying the clock is not synchronized to a time server.
It was measured on one rented machine:
one image,
one kernel,
one time service (`chrony`,
configured with `rtcsync`).
The mark was set at every boot before any program could run,
and cleared between 14.64 s and 15.14 s into that boot,
when the service first synced.
It was set in all 1200 readings over ten minutes on a machine with no time service.
A hand step set it,
and putting the clock right by hand did not clear it.
Stopping the time service did not set it:
all 20 readings over the 19 seconds measured read synchronized,
and the kernel sets the mark itself only after about nine hours of arithmetic without an update.
Whether the mark reads synchronized while the clock is wrong was not measured.
From `chrony`'s own source,
read at the version the measured image ran,
a `chrony` configured without its `rtcsync` setting never clears the mark at all,
even while the clock is right;
that is read and not measured,
and the measured image had `rtcsync` set,
which is why its mark cleared.
This workstation runs `systemd-timesyncd`.
One reading of `timedatectl show` on 2026-12-01T15:58:46-05:00 printed `NTPSynchronized=yes`,
and that property is built from the kernel's error bound (`txc.maxerror < 16000000`) and ignores the mark,
so the mark itself has not been read on this workstation.

Options,
best first:

#### Yes: remove nothing while the mark is set, and end that at the first pass that finds it clear (Recommended for this workstation)

How it works:
in those three states only,
a pass asks the kernel once,
without privilege,
whether the clock is marked as not synchronized to a time server.
While it is marked,
the pass judges no age and removes nothing in any of its five mechanisms,
and prints one line per mechanism and one clock line saying why.
The next pass,
about a minute later,
asks again:
while a withhold lasts the mark is read on every pass.
The withhold ends at the first pass that finds the mark clear,
which then goes on as today.

Stores for good:
no new file and no second format.
The pass keeps the withhold across passes by one of two storings,
and this option names both so that a build round cannot change the stored form without saying so:
one extra line in `lean-clock` saying that the mark was set when the pass looked,
or `lean-clock` removed for as long as the withhold lasts.
The first stores one line;
the second stores nothing and loses the record's two numbers while it withholds.

Gives up:
where nothing ever clears the mark,
the cleanup never runs:
a machine with no time service (measured),
a machine whose `chrony` is configured without `rtcsync` (from its source,
not measured),
and a clock you put right by hand until a service syncs (measured).
A time service that was given a wrong time clears the mark and is not seen (not measured).
Every withheld pass prints at least six lines,
so as many as about 1,440 passes and at least about 8,640 lines a day for as long as the withhold lasts,
which on a machine nothing clears is for ever (arithmetic from the 60-second pause between passes).
What a withheld pass costs in time was not measured.

Example:
a machine whose clock came back five days ahead after a reboot runs its first pass;
a build tree whose workspace is gone,
last used three days ago,
would count as eight days idle and be removed.
The pass reads the mark and removes nothing.
After the time service puts the clock right,
the next pass keeps the tree at three days.

#### No: the mark does not stop a pass, and removal stays as it is today

How it works:
nothing changes in what a pass removes,
and the three states stay stated limits of the bar.
Stores for good:
nothing new;
the clock record as it is written today.
Gives up:
what your 2026-12-01 answer says it gives up:
a clock set forward by days before the tool's first pass,
before a reboot,
or on a machine with no state folder can make a pass delete things that look old only because of the step,
and no line says so,
unless question three is answered with a line.
Example:
the same machine,
the same tree last used three days ago and weighed as eight days idle,
removed;
its next build compiles from scratch.

### Question two, asked only if question one is answered Yes: what else may end a withhold, besides the mark clearing

What a person needs before the options:

A pass in the three states withholds while the kernel marks the clock as not synchronized.
That withhold ends at the first pass that finds the mark clear.
On a machine with no time service the mark never clears (1200 of 1200 readings over ten minutes,
one machine);
on a machine whose `chrony` has no `rtcsync` it never clears either (from that service's source,
not measured);
and a clock you put right by hand stays marked until a service syncs (measured).
This workstation runs `systemd-timesyncd`,
which clears the mark.
On a machine that nothing clears,
the second and third options below are the only ways to resume the cleanup.
Choose neither,
or one,
or both:
the two are complements,
and if both are chosen the withhold ends at whichever comes first.

#### Nothing else: only the mark clearing (Recommended for this workstation)

How it works:
no command and no span;
the withhold ends only when a pass finds the mark clear.
Stores for good:
nothing.
Gives up:
a machine nothing clears never cleans,
and a person who knows the clock is right has no way to resume the cleanup short of installing or fixing a time service.
Example:
a machine with no time service;
a build tree whose workspace is gone,
last used eight days ago,
is kept on every pass,
a minute apart,
until a time service is installed.

#### A person's command

How it works:
a new command records the wall second and the boot second at which it was run;
a pass honours it while this boot's clock has not gone backwards since and the two clocks still agree,
and the withhold line names the command.
Stores for good:
one more file beside `lean-clock`.
Gives up:
a vouch for a wrong clock lets a pass remove on it,
and nothing tells a person who checked a watch from a program that ran the command as the same user;
on a machine with no state folder there is nowhere to keep the file;
a person who never learns the command keeps the cleanup stopped.
That a removal after a vouch is inside the states you accepted is this page's reading of your answer and not your answer's words;
say if the bar should count it.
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
later passes weigh ages against the clock the machine reports and say so in one line.
Stores for good:
that boot second as one line in `lean-clock`;
on a machine with no state folder there is nowhere to keep it.
Gives up:
the protection once the span has passed,
and the span's length is a number you pick,
because no measurement gives one:
the one long wrong-clock window measured ended when the experimenter changed the time service.
That a removal after the span is inside the states you accepted is this page's reading of your answer and not your answer's words;
say if the bar should count it.
Example:
a machine with no time service and a span of one hour;
a build tree whose workspace is gone,
last used eight days ago,
is kept until the hour has passed,
and removed at the first pass after it.

### Question three: when a pass in one of the three states removes something, should it say in a line that it had no earlier reading of the clock?

What a person needs before the options:

In the three states a pass has no earlier reading of the clock to compare with,
and there it trusts the clock the machine reports.
Whether it should remove nothing while the kernel's mark is set is question one;
this question is only about what a pass says when it does weigh ages against the clock the machine reports.
The two answers combine:
a yes to question one leaves this line on the passes where the mark reads clear and the pass does remove,
and a no to question one leaves it on all three states.

Options,
best first:

#### Yes: one line in each of the three states, with no kernel read (Recommended for both workloads)

How it works:
in the first pass on an account,
the first pass after a reboot,
and a pass with no state folder,
the pass prints one line,
before any removal,
saying that it had no earlier reading of the clock and weighed every age against the clock the machine reports.
It reads no kernel mark and removes exactly as before.
Stores for good:
nothing stored;
the README's words "and no line says so" are narrowed in all three states.
Gives up:
it prevents no removal.
It is the cheapest change that closes the "no line says so" half of your earlier answer.
Example:
a machine whose clock came back five days ahead after a reboot runs its first pass and does not withhold;
a build tree whose workspace is gone,
last used three days ago,
is removed as eight days idle,
and the summary says before the removals that the pass had no earlier reading of the clock and trusted the one the machine reports.

#### Yes, but only where the kernel's mark is set

How it works:
the pass asks the kernel once,
in the same three states,
and prints the line only if the mark is set,
which on the first pass of a boot it is.
Stores for good:
nothing stored;
a direct `libc` dependency and one `unsafe` call.
Gives up:
it prevents no removal,
and it says nothing on a pass where the mark is clear and the clock is wrong;
the line comes once per boot and not once per pass,
because the pass after the first has an earlier reading.
Example:
a machine whose clock came back five days ahead after a reboot runs its first pass;
the tree last used three days ago is removed as eight days idle,
and the summary says before the removals that the clock was marked unsynchronized.

#### No line

How it works:
nothing changes.
Stores for good:
nothing.
Gives up:
the "no line says so" half of your earlier answer stays as it is,
except where question one withholds.
Example:
a machine whose clock came back five days ahead after a reboot runs its first pass;
the tree last used three days ago is removed as eight days idle,
and the summary says nothing about the clock.

### Question four: should a step back and then forward between two passes, which no pass can see, count against the bar

What a person needs before the options,
read from the source and not run:

A pass catches a wall clock set forward by comparing how far the wall clock moved with how far the machine's own boot clock moved since the last pass.
If the wall clock is set back by days and set forward by the same amount before the next pass,
the two moves cancel inside the sixty-second tolerance (`src/lean_policy.rs:65`),
and the pass sees nothing,
while files written in between carry the earlier time and look days older than they are.
The window is the time between two passes:
a minute plus the pass's own run,
which on this workstation is at least 27 minutes when the pass has work to do.
This state is not one of the three you accepted on 2026-12-01,
and it is true of the tool today whatever you answer to the other questions.
Reading the kernel's mark on every pass would only defer the removal,
because those files' times stay wrong until they are written again,
so no change this page knows closes it.
Your bar for turning the cleanup service on counts a wrong removal in any state;
it now reads,
after your answer about a record of mount points that a power loss cut between two lines:
no wrong removal in any state,
except the mount-point state,
the three clock states,
and that cut record.

Options,
best first:

#### Accept as a stated limit (Recommended for both workloads)

How it works:
the tool does not change.
The decision record names the state,
and the README and the clock page say you accepted it,
as they do for the mount-point state and the three clock states;
the bar then reads with one more exception,
after the cut mount record.
Stores for good:
that section and those sentences.
Gives up:
files written in the minutes between a step back and a step forward can be removed as older than they are,
and no line says so.
Example:
someone sets the clock back five days at 10:00 and forward five days at 10:03;
a build tree whose workspace is gone is built at 10:01,
and its files are stamped five days early;
no pass sees a step;
three days later it is weighed as eight days idle and removed,
and its next build compiles from scratch.

#### Keep counting it

How it works:
the bar keeps counting any removal in that state,
and nothing changes in the tool.
Stores for good:
nothing.
Gives up:
no release can pass the bar for as long as no way to close the state is found,
as the 2026-12-01 question said of the three clock states.
Example:
a read that builds the tree above and sees it removed names a wrong removal in a state the bar counts,
and that release fails the bar.

### Ways not put to the owner, and why

The ways of this page that the four questions do not offer are here,
one sentence each,
so that a reader does not have to guess why a way is missing.

- Way G,
  the time service's stamp file,
  is not offered,
  because only `systemd-timesyncd` is known to write it,
  its bound for naming a stopped service is a threshold this page has no measurement for,
  and on this machine it delivers what question one's yes delivers.
- Way H,
  the hardware clock,
  is not offered,
  because it cannot see the reboot state at all.
- Way K,
  the time service's own report,
  is not offered,
  because its answer in the states that matter was not read:
  whether `chronyc` answers after a stop,
  and whether `timedatectl timesync-status` answers before a first sync.
- Way F,
  the error bound,
  is not offered as its own option,
  because its threshold has no measurement and a threshold at the ceiling only repeats the mark;
  a yes to question one already reads the kernel's numbers,
  and a round that measures the threshold returns with it.
- Way C,
  the read on every pass,
  is not offered,
  because the facts settle it (the section "Settled by the facts and by rules the project has,
  open to a veto");
  a reader who disagrees can veto that section.
- Way A is question one's No,
  Way D's vouch and Way E's span are question two's second and third options,
  and Ways I and J are question three's first two options.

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

- A yes to question one narrows the "Gives up" line,
  and the bar's exception,
  for the states where the kernel's mark reads unsynchronized,
  and the bar's sentence then keeps its words for the mount-point state.
- The bar's sentence is not the one the earlier revision quoted.
  After the owner's answer of 2026-12-01T16:01:45-05:00 about a record of mount points a power loss cut between two lines,
  it reads (decision record 5972-5976):
  "no wrong removal in any state,
  except the mount-point state,
  the three clock states,
  and this one",
  where "this one" is the cut record.
  Any sentence this page or a later README edit writes for the bar starts there and adds one exception,
  and a yes to question one makes the clock-state exception narrower rather than adding a clause of its own.
- What still counts as a wrong removal in those states after such a yes:
  a time service that was itself told a wrong time;
  a machine whose clock was already wrong when its service started and whose service then slewed it;
  a wrong vouch,
  if question two's second option is chosen,
  which is this page's reading of the answer and not the answer's words,
  because the pass that removes then has an earlier reading of the clock and the three states are defined by not having one;
  and the expiry of the span,
  if its third option is chosen,
  which is the same kind of reading and carries the same caveat.
  A time service that has stopped is not one of them:
  stopping the service does not set the mark (state C's 20 readings),
  and a stopped service only sets the clock wrong by drift.
- One state is outside the three and is true of the tool today:
  a wall clock set back by days and forward again between two passes.
  `judge` sees the two moves cancel inside the sixty-second tolerance (`src/lean_policy.rs:65`),
  and the files written in between carry the earlier time (`src/lean_clock.rs:251-253`).
  It is therefore not among "what a yes narrows",
  because no answer to these questions changes it,
  and it is asked as question four instead.
  The earlier revision listed it among the removals that still count in those states after a yes,
  which was wrong on two counts:
  it is not in the three states,
  and the answer to the withhold question neither withholds nor defers it.
- A yes to question three's first option narrows only the "and no line says so" half,
  in all three states;
  its second option narrows it only where the mark is set.
- A yes to question one and a yes to question three combine,
  and the combination is a pass that withholds where the mark is set and says why it trusted the clock where it did not.
- A yes to question one's "No" narrows nothing,
  and the answer stands as recorded,
  with the line of question three if that is answered yes.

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
  the read the first revision answers,
  and the record of four read-only readings of this workstation.
- [the second gate read][],
  `doc/planning/cargo-shadow-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading-evidence/second-gate-read-of-2026-12-01-a-second-pass-read.md`,
  the read this revision answers,
  kept beside the first with its words unchanged.
- `chrony` at tag `4.8`,
  the version the measured image ran,
  file `sys_timex.c`:
  the function `set_sync_status` at lines 157 to 190,
  whose lines 175 to 177 clear the mark only when `rtcsync` is set,
  read from the upstream source and not measured.
- systemd at tag `v262.2`,
  file `src/core/service.c`:
  `service_shall_restart` at 2420,
  its `SERVICE_RESTART_ALWAYS` arm at 2455 to 2456,
  `service_enter_dead` at 2495 with the skip arm at 2513 to 2516,
  and the `ExecCondition=` arm at 4951 to 4955.
- The default system call profiles of the container tools this project runs:
  `pkg/seccomp/seccomp.json` in `containers/common` and `seccomp/default.json` in `moby/profiles` (both read at their default branches),
  and the installed `/usr/share/containers/seccomp.json` (`containers-common` 1:0.70.0-2,
  `podman` 6.2.1).
  All three allow `adjtimex`,
  `clock_adjtime` and `clock_adjtime64` unconditionally and gate only `clock_settime` and `settimeofday` on `CAP_SYS_TIME`.
- `package/cargo-shadow/cli/README.md:3244-3302`,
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
  version 262.2,
  for `show`,
  `timesync-status`,
  `show-timesync` and what `set-time` says about the RTC.
- `man 5 systemd.service`,
  version 262.2,
  for `ExecCondition=` and `Restart=`.
- `man 8 systemd-timesyncd.service`,
  version 262.2,
  for `/run/systemd/timesync/synchronized`,
  for `/var/lib/systemd/timesync/clock`,
  and for how the service steps or slews.
- `man 8 systemd-time-wait-sync.service`,
  version 262.2,
  for its detection of the kernel's mark,
  which it calls not reliable.
- `man 5 proc_uptime` and `man 2 adjtimex`,
  for the boot clock the tool reads and for the read itself.

[the flag measurement]: ../../package/cargo-shadow/cli/doc/whether-the-kernels-synchronized-clock-flag-shows-a-clock-stepped-by-hand-2026-12-01.md
[the clock-states answer]: ../decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md
[how a pass tells its own clock]: ../../package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md
[the gate read]: cargo-shadow-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading-evidence/gate-read-of-2026-12-01-a-second-pass-read.md
[the second gate read]: cargo-shadow-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading-evidence/second-gate-read-of-2026-12-01-a-second-pass-read.md
