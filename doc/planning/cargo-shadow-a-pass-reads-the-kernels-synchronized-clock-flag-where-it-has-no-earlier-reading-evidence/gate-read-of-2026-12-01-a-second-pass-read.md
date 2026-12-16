# Gate read of the cargo-shadow clock-flag proposal

**Unapproved and non-final.
A second pass by a Claude model,
not an independent review.
Finished at 2026-12-01T16:22:01-05:00.**

## What I read, and the tree I resolved citations against

I read the page `doc/planning/cargo-shadow-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading.md`
whole (1121 lines,
as merged in `238e2184ef`).
I read the measurement page
`package/cargo-shadow/cli/doc/whether-the-kernels-synchronized-clock-flag-shows-a-clock-stepped-by-hand-2026-12-01.md`
(1193 lines) whole except the program body at lines 549 to 840,
which I read by searching it (for its 208-byte size check and its `modes = 0` setting) and not line by line;
every state section,
"What the readings show",
"What the readings do not show",
"What a pass could conclude in the three states the cleanup cannot tell" and "What this page does not decide" I read in full.
I read the decision record sections at `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
lines 5347 to 5409 ("One answer of 2026-12-01T09:11:48-05:00"),
lines 2628 to 2658 ("The cleanup timer's bar"),
and,
because it names the reframing the clock answer rests on,
lines 5280 to 5345.
I read `package/cargo-shadow/cli/doc/how-a-pass-tells-its-own-clock.md` whole
and `package/cargo-shadow/cli/src/lean_clock.rs` whole (at HEAD,
and at the page's tree for the cited lines).

The page says its `path:line` citations resolve against the tree of the last of its merges,
`a1f30c4ab0`.
Main has moved since:
`git diff a1f30c4ab0 HEAD` changes `lean_clock.rs`,
`lean_policy.rs` and `README.md` of the crate.
I therefore extracted each cited file with `git show a1f30c4ab0:<path>` into
`/home/user/temp/agent/gate-read-of-the-cargo-shadow-clock-flag-proposal-2026-12-01/keep/tree-at-a1f30c4ab0/`
and read the cited lines there
(the two small quote-checking scripts I ran are in `keep/tools/`).
Where I say a line number "matches",
I mean at `a1f30c4ab0`.

Four readings of this workstation were taken,
one reading each,
read only:
`timedatectl show` at 2026-12-01T15:58:46-05:00 printed `NTP=yes`,
`NTPSynchronized=yes`,
`CanNTP=yes`;
`/run/systemd/timesync/synchronized` had modification time 2026-12-01 15:39:00.019824554 -0500;
`systemctl --user show default.target` printed `ActiveEnterTimestampMonotonic=24925657` (24.9 s into a boot that began Sun 2026-11-29 05:19,
uptime 211191.24 s);
`/sys/class/rtc/rtc0/since_epoch` printed 1796158727 beside `date +%s` 1796158726.

A note on the brief:
it describes the workload as build folders "cleaned from a systemd user timer".
The source and the page say otherwise,
and the page is right:
one continuous user service,
no timer (`lean_service_units.rs:97-135`,
`Restart=always`,
`RestartSec=60s`;
`README.md:2683-2684`).
This matters below:
a pass that withholds ends quickly and the next one starts about a minute later,
so a withhold is a loop of short passes,
not one wait until the next day.

## Verdict

NOT READY.
The page's frame is sound and most of its source citations are right,
but the withhold mechanism that Ways B,
D,
E,
F,
G and H rest on does not do what the page says it does,
the 461.8 s figure that anchors several ways and one question is an artifact of how the measurement was run,
Way G's headline advantage is not produced by its own rule,
Way E's ranking reason contradicts the decision record,
and the two questions cannot be asked without the page.
The corrections that must be made first are numbered C1 to C21 in the last section,
and replacement questions,
written whole,
follow them.

## Point 1: statements about what the flag does

Each item gives the page lines,
what the measurement page says at the cited section,
and the finding.

- Page 137 to 141,
  199,
  376 to 380,
  553 to 554,
  587,
  689,
  780,
  855 to 857:
  "the measured window of a wrong boot clock is 461.8 s (state D)",
  "the only measured anchor is the 461.8 s worst case",
  "a span of minutes covers both measured boot cases".
  The measurement says (lines 1006 to 1009) that the clear in state D came "when the round removed `chrony` altogether at `16:32:15`
  and the `systemd-timesyncd` that the systemd upgrade had installed started in its place".
  So 461.8 s is the moment the experimenter swapped time services,
  not how long a wrong boot clock lasts.
  The measurement itself says the flag stays unsynchronized "forever (states D and E)" (line 1145).
  The figure is also off:
  the quoted last unsynchronized reading has `boottime=468.426` (line 994),
  and 461.8 is the span from the first reading at 6.60 s (line 986),
  not "into the boot" (line 990).
  No measured boot with a wrong clock and a reachable time source exists.
  Everything the page builds on 461.8 s (Way E's span anchor,
  Way G's "461.8 s in state D",
  the Way B example) has no measured duration under it.
- Page 137 to 138:
  "the measured window in which a right boot clock reads unsynchronized is 15.14 s".
  The measurement (lines 856 and 869 to 870) says unsynchronized through 14.64 s and synchronized from 15.14 s,
  so the clear lies in the interval between them.
  It is one boot of a rented machine whose time service had a reachable source at once.
  Nothing was measured about when the first sync comes on this workstation.
- Page 219 to 224:
  "every reading after a hand step in states B,
  C,
  G and H read `STA_UNSYNC` with `maxerror=16000000`".
  Only edge rows were kept:
  `the-clock-flag-readings-of-the-rented-machine-2026-12-01.tsv` has 35 rows,
  and the raw logs are not in the repository (I searched `rg --files` for `state-a-boot`,
  `state-b-checks`,
  `wa-clock-flag`;
  the same search style finds the tsv).
  State G's 809 readings after the service put the clock back read synchronized (measurement lines 1037 to 1052),
  and state C's 172 readings after the restart did too (line 949),
  so "every reading after a hand step" is false as worded.
  The true statement is "from the step until the time service's own write".
  The maxerror values of the middle readings of each state are not quoted anywhere.
- Page 229 to 232:
  "A healthy time service leaves `maxerror` between 11635 and 396285 microseconds in those same sections".
  The measurement's own rows hold lower and in-between healthy values:
  `maxerror=0` and `2500` after `systemd-timesyncd` cleared the flag in state D (lines 995 to 996),
  `9124` in state G after the step back (line 1045),
  `15551` after chrony restarted in state C (line 956).
  The range as written is false,
  and it is the number Way F's threshold would stand on.
- Page 182 to 188,
  430 to 435,
  635,
  1009:
  "the kernel's own `time_maxerror` does not reach its ceiling for 8 h 53 min",
  "the kernel sets the flag by itself after 8 h 53 min".
  The measurement says (lines 1118 to 1120) that this is "arithmetic from `kernel/time/ntp.c` and `include/linux/timex.h`;
  the run lasted hours,
  not nine".
  The page quotes the sentence "A pass on such a machine reads 'synchronized' for hours after the service died" as "the page's own words",
  which is correct as a quote (measurement line 1159),
  but only 19 s of that state was measured (lines 917 to 925).
  The page never carries the "arithmetic,
  not measured" label into Way C,
  Way F,
  or question one's third option.
- Page 435,
  1009 to 1013:
  "a workstation whose network went away for a workday stops cleaning" and "a workstation whose time service stopped for nine hours".
  A stopped service and a running service with no reachable source are different states.
  The page itself lists the second as not produced (lines 855 to 863,
  "a service present and unable to sync for a workday").
  Nine hours is also shorter than a workday.
  I did not check how chrony or `systemd-timesyncd` set the flag when their sources vanish,
  so the example may be wrong in either direction.
- Page 190 to 193 and 848 to 854:
  "The one shape that would produce it,
  a time service itself told a wrong time".
  The measurement lists a second unproduced shape (lines 1125 to 1126):
  a machine whose clock was already wrong when its service started and whose service then slewed it.
  That second shape is the more realistic way for a clock to be wrong while the flag may read synchronized,
  and it is missing from the page's "What nobody measured".
  The clause "clears the flag as readily as one that is told the right one" is cited to "What the readings do not show" (line 193),
  but the words are at measurement line 1173,
  under "What a pass could conclude in the three states the cleanup cannot tell".
  The measurement calls it the case "this page cannot speak to",
  so it is an assertion,
  not a reading.
- The page never carries the measurement's own limits (lines 1106 to 1113):
  one provider,
  one image,
  one kernel,
  one time service.
  `chrony` was the running service in every state but the last 11 readings of state D and state E,
  and `ntpd`,
  `openntpd` and bare metal were not measured.
  My reading shows this workstation runs `systemd-timesyncd`,
  which the measurement saw only in 11 readings.
  So every statement of the form "the flag reads X in state Y" is a statement about `chrony` on one virtual machine,
  and the workload's own service was barely measured.
- Page 234 to 236:
  "no unprivileged reading on the machine separates 'no time service has ever vouched for this clock'
  from 'somebody wrote this clock and no service has vouched for it since'".
  The page's own Ways G (a stamp file with modification time) and H (the hardware clock) are unprivileged readings,
  and G's stamp would separate the two for `systemd-timesyncd`.
  The sentence holds only for the kernel's status bit and error bound.
- Page 741 to 743 (Way H):
  "a hand step does not write the hardware clock".
  The measurement says (lines 1121 to 1124) that "the kernel's own `hwclock` write under `rtcsync`,
  and `timedatectl set-time`" were not measured.
  In the measurement's own state D the experimenter wrote the hardware clock by hand with `hwclock --systohc` (lines 975 to 977).
  The statement is an inference for `date --set`,
  not a reading,
  and it says nothing of `timedatectl set-time`.
- Page 150 to 152,
  160 to 165,
  169 to 178,
  204 to 210:
  checked against measurement lines 849 to 870,
  1011 to 1033,
  1054 to 1066,
  872 to 911.
  The numbers match (17 and 108 of 125,
  1200 of 1200,
  108 ms,
  20 minutes,
  five of five).
  Page 197 to 203 omits the cause of the clear in state D (see the first item).
- The kernel and systemd line citations the page repeats (`kernel/time/ntp.c:688-692`,
  `timedated.c:568-577`,
  the `sync_hw_clock` sentence) are the measurement's own and match its text in the sections the page names;
  I did not open the kernel or systemd sources.

## Point 2: statements about what the tool does today

Citations that match at `a1f30c4ab0` (read at the line):
`lean_policy.rs` 50 (two days),
64 (60 s),
80 (seven days),
95 (fourteen days),
141 to 145 (at least 27 minutes),
133 to 145 (0.052 s),
151 (sixty seconds),
184 (five hours);
`lean_clock.rs` 79,
82,
216 to 223,
256 to 277,
354 (the function whose body reads `/proc/uptime`),
393,
535,
552,
590,
619,
673,
689,
703 to 708;
`lean_identity.rs` 127;
`lean_no_recursion_tests.rs` 369;
`lean_run_steps.rs` 123 and 374;
`lean_run_records_glue.rs` 58;
`lean_run_trees.rs` 324;
`lean_run/toolchain_step.rs` 207;
`lean_run/mechanism_dispatch.rs` 76 to 78 and 106 to 120;
`lean_command.rs` 161,
245 to 247,
257 to 263;
`lean_run.rs` 267;
`cli.rs` 164;
`lean_service_units.rs` 73,
82,
97 to 135 with 113,
116,
118,
119,
120,
128 to 129,
and 260 to 267,
270;
`README.md` 2683 to 2684 (the quoted sentence is verbatim) and 3056 to 3115 (the range is the rule and the three limits);
`search-shadow/cli/src/priority.rs` 99 (a raw `libc::syscall`);
`rust-catalog.toml` 85;
`Cargo.lock` 325 to 328 (the file is `package/cargo-shadow/cli/Cargo.lock`;
there is no root `Cargo.lock`,
so the bare name is ambiguous).

Citations that are only approximate (the line is inside the thing,
not its start or its whole):
`lean_clock.rs` 232 to 251 (the boot arm is 232 to 247;
248 to 251 are the next arm's comment),
`:632-640` (the arm is 632 to 637),
`:504-522` (the `save_record` doc and function,
not the place a record is composed or written;
the call is at about 649 to 659 at this tree),
`:739` (a doc line of `install`,
which is declared later).

Prose claims about the tool,
checked:
- "No other lean source reads the wall clock" (page 68 to 71) is false as written.
  `lean_removal/claim_into_trash.rs:78` calls `SystemTime::now()` and is the fourth entry of the guard's allowance list
  (`lean_no_recursion_tests.rs:338-359`,
  four entries),
  "the stamp makes a name in the trash unique and no age is weighed against it".
  `how-a-pass-tells-its-own-clock.md` lines 101 to 109 says so;
  the page should say "weighs an age against".
- "Today the only reason for that answer is a `lean-clock` that is there and cannot be read":
  true.
  The only `keeps_everything: true` is `lean_clock.rs:619`;
  I searched `rg 'keeps_everything: true|keeps_everything = true'`,
  and the same tree shows seven `keeps_everything: false`,
  so the search could find the string.
- "The installer enables no lingering":
  I searched `git grep -i linger` over the crate's `src` and `README.md` at the tree:
  no hit;
  the same call finds `default.target` in `lean_service_units.rs`.
- "Five mechanisms weigh ages against that one answer":
  five call sites found,
  one per mechanism;
  matches.
  The enum `Mechanism` has five variants (Trees,
  Units,
  Records,
  Toolchains,
  Podman),
  and the units step takes `now` for the older-compiler sweep,
  the age rule and the size caps (`lean_run_steps.rs:169-219`).
- "no timer again":
  the only timer text is the constant `TIMER_NAME` (line 73) and the removal at 260 to 267.
- Cost statement (page 386 to 388):
  `libc` is not a direct dependency of `cargo-shadow`.
  Its `Cargo.toml` lists `rustix` with `fs`,
  `process`,
  `event`,
  `time`,
  and no `libc`;
  `libc` is in its lockfile only transitively.
  There is no `libc::` use in the crate's `src` (positive control:
  `rustix::` has hits in `bounded_io.rs`,
  `bounded_run.rs`,
  `bounded_run_containment.rs`),
  and `unsafe` appears in one production place (`bounded_run_start.rs:460`).
  The page does not say that Way B and its kin add a direct `libc` dependency and an `unsafe` block.
  `rustix` 1.1.6 offers no `adjtimex` (I read the docs.rs module lists for `time` and `thread`),
  so a new module is needed;
  but `libc` 0.2.191 exposes `adjtimex`,
  `timex` and the `ADJ_*` constants (the docs.rs page for `libc::adjtimex` exists and lists them),
  so "the sibling crate's raw call to copy" is not needed;
  the page should name `libc::adjtimex`.

Quotations:
I tested 28 load-bearing quoted passages of the page,
whitespace-normalized,
against the decision record,
the measurement,
the README,
the source and the manual page.
Twenty-seven were found verbatim,
including the owner's option label,
the "Closing the states later" sentence,
the "Gives up" sentence,
the `default.target` README sentence,
the timesyncd manual sentence,
`return txc.maxerror < 16000000;` and the `rtc_cmos` line.
The one phrase that fails is the page's own:
"whose option text ends" (see point 5).
I did not recount the 26 quotations the merge message names;
a first scripted pass that tried to find every quoted span was misaligned by odd quote marks,
so I rely only on the targeted pass.

Things the page says that line numbers will not fix:
- At HEAD the cited lines have moved:
  `lean_clock.rs` lines after 366 are 4 lower in the page than at HEAD;
  `lean_policy.rs` lines after about 60 are 1 lower;
  `README.md` lines are 93 lower in the page than at HEAD (the `default.target` sentence is at 2776 at HEAD).
  The head of the page says citations resolve against the last merge,
  so this is declared,
  but a reader on `main` will land on the wrong lines.
- The page's section "What nobody measured" argues "an idle pass here costs at least 27 minutes,
  so a pass inside a boot's first 15 s is unlikely" (page 864 to 867).
  The 27 minutes does not bear on when a pass starts;
  the start is the user manager reaching `default.target`.
  On this workstation's current boot that was 24.9 s (my one reading above),
  later than state A's 15.14 s,
  but the first sync on this workstation depends on its own network and was not timed.
  The page says of the first seconds of a boot that "on an ordinary workstation no pass falls there and this costs nothing" (page 344 to 345).
  A pass that does fall there withholds and the next starts about a minute later (`lean_service_units.rs:119-120`),
  so the cost is a minute or a few,
  plus journal lines (see Way B),
  not nothing;
  I did not time a withheld pass.

## Point 3: the nine ways

Every way has the sections the brief asks for (what a pass reads and when,
what it removes,
withholds and prints,
what it stores for good,
the five named states,
an example,
what it gives up and what it costs).
Every way names all five states:
first seconds of a boot,
no time service,
a clock just put right,
a time service that stopped,
a time service told a wrong time.
The faults below are in what the sections say,
not in their presence.

### Way A

Matches the accepted answer.
Its example is the session's option text,
not "the owner's own example" (see point 5).
No other fault found.

### Way B

- The load-bearing sentence is "It writes no `lean-clock`,
  ... the next pass therefore takes the same no-earlier-reading arm and withholds again" (page 331 to 334).
  That holds for a first pass (no record) and for no state directory.
  It does not hold for the boot arm,
  which is most of the point.
  The boot arm is `if boot_now < before.uptime` (`lean_clock.rs:232`).
  With a stale record from the previous boot left in place,
  the arm fires only while this boot's uptime is still below the stale record's uptime.
  A withholding pass is short and the next starts about 60 s later,
  so uptime climbs through the stale value (the previous boot's last pass start,
  which on a machine up for days is days).
  After that,
  `judge` falls to the `moved` arm (`lean_clock.rs:256`):
  `moved = (wall_now - before.wall) - (boot_now - before.uptime)`,
  which across a reboot is the downtime plus the previous boot's uptime plus any clock error.
  The pass then counts that as a forward step,
  weighs ages against `wall_now - moved` (far earlier than true now),
  writes a record with that false skew,
  and never reads the flag.
  The result is silent under-removal,
  not a wrong removal,
  but the withhold ends long before "until a time service clears the flag",
  and the page's statements that a machine with no time service "never cleans again" (page 351) and that the withhold lasts "until a time service clears the flag" (page 334) are false for the boot arm.
  The same flaw reaches every way the page defines as "As Way B":
  Way F (page 609),
  Way G (page 680) and Way H (page 740),
  Way D wherever a pass withholds without writing,
  and Way E (see below).
  A repair has to leave something that keeps the next pass in the no-earlier-reading state,
  for example a marker line in `lean-clock` that the pass clears only after it reads the flag synchronized.
  That is my suggestion,
  not measured and not built;
  the page must choose and state one.
- The README already says the project's reason against this shape:
  `README.md:3093-3097` ("keeping everything on one would not help:
  it would still write the record ... and the removal would only come one pass later"),
  and the decision record at lines 5339 to 5342 says the reader "reframed" the question for the same reason.
  Way B answers that reason by not writing a record,
  which is the right idea,
  but the page never says it reverses those two sentences or that they would need rewriting,
  and it must (see point 5).
- A withheld pass still lists checkouts,
  measures disk space,
  reads the progress and mount records and the pins before the gate
  (`lean_run.rs:184-281`),
  then prints one line per mechanism (five) and the clock line (`mechanism_dispatch.rs:106-120`,
  `lean_run.rs:267`).
  So each withheld pass adds at least six lines to the journal,
  and a pass starts about every minute (`RestartSec=60s`) while the withhold lasts.
  The page charges "a line a minute" only to Way I (page 818 to 822),
  where it does not apply,
  and not to the withhold ways,
  where it does.
- The withhold gate returns before the whole mechanism (`mechanism_dispatch.rs:106-120`).
  I checked the units mechanism:
  its older-compiler sweep,
  age rule and size caps all take `now` and the seven-day grace (`lean_run_steps.rs:169-219`),
  so nothing there is a clock-free removal that a withhold would wrongly stop.
  I did not read the trees,
  records,
  toolchains or Podman steps for that.
- Cost is understated:
  a direct `libc` dependency and an `unsafe` call are not named (see point 2).
- The example is the state D shape and uses 461.8 s (see point 1).

### Way C

- Reading the flag on every pass is internally consistent,
  and it does not have the stale-record fault because it needs no record to remember a withhold.
- The "one catch" (page 462 to 467) is mis-described.
  Two steps between two passes that cancel leave files written during the middle period with wrong stamps.
  If the first step is forward,
  those files look newer,
  which is harmless.
  If the first step is back and the second forward,
  those files look older by the size of the step,
  which is the wrong removal.
  Clearing the flag does not repair the stamps,
  so a withhold on the flag only defers that removal until the flag clears.
  The page does not give the direction and says the flag "would withhold" as if that prevented it.
  This is also a fourth state in which a wrong removal is possible and which is not one of the three the owner accepted (see point 5).
- "A workstation whose network went away for a workday" and "nine hours":
  see point 1.
- Ranking effect:
  C's merit over B rests on this catch;
  with it reduced to deferral,
  C's lead over B's cost (a lockout whenever the flag is set with a right clock) is smaller than the page says.

### Way D

- A stored vouch cannot exist on a machine with no state directory,
  which is one of the three states.
  The page says nothing;
  D on that machine can never be lifted and so equals Way B there.
- The vouch is written by a command run as the user.
  This repository runs agent sessions as the user on the same account,
  and nothing in the page says the command can tell a person who checked a watch from a program that ran it.
  The section's "Gives up" names "a vouch for a wrong clock" but not that the vouch is not necessarily a person's.
- What a pass writes when it honours a vouch is not said.
  If it writes `lean-clock`,
  the stale-record fault of Way B ends at that pass;
  if not,
  a later pass reads the same stale record.
- The section does not say the withhold line names the vouch command,
  though "a person who never learns the command keeps the cleanup stopped" depends on it.
- A wrong removal after a wrong vouch is a removal in one of the three accepted states,
  so the page's silence on the bar here is right,
  and its treatment of Way E on the same point is wrong (see Way E).

### Way E

- The span is measured on the wall clock ("when the wall clock has moved past the span since then",
  page 541).
  A second step of the wall clock during the withhold ends it at once.
  The span should be measured on the boot clock,
  or the way fails against the very event it exists for.
- The section says the withholding pass "records that second as a fourth line in `lean-clock`".
  If the pass also refreshes `wall` and `uptime`,
  the next pass has an earlier reading and the withhold lasts one pass;
  if it does not,
  it is Way B's stale-record case.
  The page must say which.
- Like D,
  E has nowhere to store the span's start when there is no state directory.
- The "wrong removal the bar counts" and "the bar's 'no wrong removal in any state' would have to be amended for this way" (page 589 to 590,
  931 to 933) contradict the decision record,
  which says "A read that names one of them names no removal that counts against the bar" (line 5397),
  and contradict the page's own "A yes to Way E narrows it only for the length of the span" (page 1099).
  A removal after the span is a removal in one of the three accepted states.
  The accepted answer already covers it,
  so no amendment is needed.
- The span has no measured anchor (the 461.8 s is an artifact,
  point 1) and the page ships a number for the owner to pick without saying that.

### Way F

- The section reads the error bound "on every pass where the three-state question is asked" (page 596 to 597),
  which is the three arms only.
  Its one claimed advantage,
  naming a stopped service "after minutes",
  exists only in a state whose record is intact and whose clocks agree,
  which is not one of the three arms and so is never asked.
  The advantage needs the every-pass reading of Way C.
  Question one's third option then bundles F with C ("every pass") although F's own section does not read on every pass.
- F is "As Way B" (page 609),
  so it carries Way B's stale-record fault.
- The healthy-range numbers behind the threshold are wrong (point 1),
  so "the threshold is below the ceiling" is all that is known.
- The suspend arithmetic is labelled as arithmetic;
  that is correct.

### Way G

- The rule is "withhold unless the stamp's time is later than the boot's start" (page 673 to 676).
  The example is a service that stopped on Friday,
  a pass on Sunday,
  a stamp from Friday,
  "the pass withholds".
  A Friday stamp is later than a boot that began on Thursday,
  so the stated rule does not withhold;
  naming a stopped service needs a bound on how old the stamp may be,
  which is exactly a threshold,
  so the page's claim that G "names a stopped service with no invented threshold,
  which F cannot do" (page 923 to 924, 704) is false.
  The man page also says the file is "touched on each successful synchronization",
  so a healthy stamp is minutes old,
  and a bound of a few poll intervals is the natural rule.
- As with F,
  the stopped-service state has an intact record and agreeing clocks,
  so G read on the three arms never meets it.
- G is "As Way B" (page 680),
  so it carries Way B's stale-record fault.
- The ranking text says that on a machine running `chrony` G "protects nothing at all" (page 925 to 927).
  By the section's own rule there is no stamp on such a machine,
  so the pass withholds forever.
  It protects everything and cleans nothing,
  which is the opposite.
- The manual sentence is quoted correctly,
  and I read the same sentence in `man 8 systemd-timesyncd.service`;
  the manual adds that the file is meant to help "other applications in detecting synchronization",
  which supports G and is not quoted.
- Stamp mtime read at the page's time (13:56) and by me (15:39:00) are both the last touch;
  neither is a first sync,
  so neither says how late the first sync is on this workstation.

### Way H

- It is "As Way B" (page 740),
  so it carries Way B's stale-record fault.
- Its "In the first seconds of a boot ... the two agree while the clock is five days ahead" is true only because the experimenter wrote the hardware clock (`hwclock --systohc`,
  measurement lines 975 to 977).
  How a hardware clock becomes five days ahead on a real machine is not said (a person in firmware,
  or the kernel's own write after a wrong service vouched).
- "A hand step does not write the hardware clock":
  see point 1.
- Otherwise the conclusion that H cannot see the reboot state holds.

### Way I

- The page says the pass reads "in the same three arms" and "removes as Way A",
  and Way A writes the record on every pass.
  So the second pass of a boot has an earlier reading,
  reads no flag and prints no line.
  The statements "it prints one line on every pass" and "which is a line a minute in the journal" (page 817 to 822) do not follow from the section's own definition;
  at most it prints once per boot (or once per first pass).
- Question one's fourth option says the line "arrives after the decision it describes",
  while its own "How it works" says the line is printed "before the removals".
  The decision to trust the clock is made earlier than the line,
  so the sentence may mean that,
  but as written the option contradicts itself.

### Ways that are missing

- Print one line on each of the three arms,
  with no flag read.
  It narrows the owner's "and no line says so" fully,
  where Way I narrows it only where the flag is set.
  It costs nothing measured,
  it needs no new dependency,
  and it is the nearest thing to Way A.
  The first-pass arm today says nothing,
  and the boot arm speaks only when a step had been counted (`lean_clock.rs:232-247`).
- What a failed `adjtimex` read does:
  fail closed (withhold) or fail open (trust the clock).
  The page names neither.
  A sandbox that filters the call (a container's default filter blocks it for a caller without the time capability,
  as far as I recall;
  not checked) would make this live.
- A reading of the time service's own report (`chronyc tracking`,
  `timedatectl timesync-status`),
  which the measurement already quotes for state B ("System time :
  431995.687500000 seconds fast of NTP time",
  measurement line 907).
  It says how wrong the clock is,
  which the bit cannot,
  and it is a sibling of Way G.
  It costs a spawned process and one parser per service.
  I list it as plausible,
  not as recommended.
- A way that closes the stale-record fault of Way B as its own design (a marker line),
  if the page chooses to keep the withhold-without-write shape;
  see Way B.

## Point 4: the ranking D > B > C > F > G > E > I > A > H

The page's reasons,
pair by pair,
against what was measured and the workload.
The workload is one person's workstation with a continuous user service (see the note on the brief above),
and my reading shows this workstation runs `systemd-timesyncd` and reads `NTPSynchronized=yes`.

- D over B ("B stops cleaning on the machine D keeps cleaning"):
  true by construction,
  but that machine is not this workload.
  D's extra power is for machines with no service or a hand-corrected clock.
  D's extra costs fall on this workstation:
  a second stored file,
  and a command that nothing can tell a person from a program.
  (With no state directory D equals B,
  so that is no reason to prefer B.)
  Where I would rank differently:
  B first,
  D second,
  for this workload.
  If the owner counts the other people who install a published tool,
  D's lockout argument grows and D could lead.
  Build effort is not part of this.
- B over C:
  true that C also stops cleaning where the flag is set with a right clock.
  The page's "one narrow case more" for C is a deferral,
  not a catch (Way C),
  so C's gain is smaller and B's lead is larger than the page says.
- C over F:
  "F rests on a threshold nobody measured,
  where C rests on the bit":
  roughly true,
  but F as written reads on the three arms and C on every pass,
  so the two are not compared like for like.
  I would put F below I:
  F's stated advantage over C (naming a stopped service in minutes) rests on a threshold and a healthy range nobody measured,
  and the range the page quotes is wrong,
  so on capability alone its edge over C is a guess,
  and it adds the suspend false lockout the page itself names.
- F over G:
  false reason (Way G):
  G does not name a stopped service without a threshold,
  and G on `chrony` is a permanent lockout,
  not "protects nothing".
  For this workload G equals B plus a service-specific stamp,
  so G sits just under D and above C in my order,
  not below F.
- G over E:
  the reason "E removes on an unvouched clock once the span passes,
  which is the wrong removal the bar counts" contradicts the decision record (line 5397).
  The comparison that is true is:
  E ends a withhold by a span with no measured anchor,
  on the wall clock;
  G ends it by the service.
  I would keep G above E for this workload.
- E over I:
  fine,
  once E's span runs on the boot clock;
  E protects the transient boots and I protects nothing.
- I over A and A over H:
  agree.

My order for this workload,
to be weighed against corrected texts:
B,
D,
G,
C,
E,
I,
F,
A,
H.
The ranking depends on which of D's and B's faults are repaired;
if the stale-record fault of B/D/F/G/H is not repaired,
none of those is ranked on a mechanism that works,
and C (which needs no record to remember a withhold) would move up.

## Point 5: the two questions for the owner, and the answer they narrow

- Neither question can be asked without the page.
  The question stems are only headings ("does a pass read the flag,
  and what does it do with the reading").
  Nothing says what "no earlier reading of the clock" is or lists the three states,
  that the owner accepted them on 2026-12-01,
  what the flag is,
  or that this workstation runs a time service.
  "Vouch",
  "today's record",
  "a time service has vouched" are undefined in the options,
  and "Way B",
  "Way D",
  "Ways C and F",
  "Way E" are labels the owner has never seen.
- Question two's first and third options say "as the first option of question one" and "as the second option of question one" for "How it works",
  "Stores",
  "Gives up" and "Example".
  Those options are not whole,
  which the page says they are.
  Question one's second option says "the same read and the same withhold",
  which refers to the first.
- The two questions ask the same thing twice.
  Question one's options already fix how a withhold ends (D ends on a vouch,
  B ends only on a service).
  Question two then asks "how may a withhold end" and offers D,
  E and B again,
  so an owner can pick B in question one and D in question two.
  A vouch and a span are complements,
  and the owner can reasonably want both,
  but they are offered as alternatives (rule `QSP`:
  "both,
  in this order" must be reachable).
- Question one bundles separable choices:
  what to read (the bit,
  the error bound),
  where to read it (three arms or every pass),
  what to do (withhold or print),
  and what ends it.
  Option three joins Way C (every pass,
  the bit) and Way F (the error bound,
  three arms by its own section),
  and the owner is told it reads "on every pass".
  It also omits that F needs a measurement before a threshold can ship.
- Way G and Way H are dropped without a sentence.
- Added facts:
  - "that the person wanted removed" (option three's example) is not in any source.
  - "a workstation whose time service stopped for nine hours" is arithmetic (point 1) and is stated as fact.
  - "the owner's own example" (page 289,
    834,
    option texts) is session-written option text,
    not the owner's words (decision lines 5386 to 5390).
  - "the tree's seven-day bar":
    the option text said "if that passes its idle limit",
    and `lean_policy.rs:77-87` gives seven days only to a tree whose workspace is gone or whose toolchain is retired and twenty-one days to a tree nothing identifies,
    so the example is true for one kind of tree,
    not for "a build tree last used three days ago".
- Does a yes narrow the owner's answer as the page says?
  - A yes to B,
    C or D narrows where the flag reads unsynchronized:
    right.
  - The page then says the bar's exception "narrows to the states the flag reads synchronized:
    the stopped service and the case the measurement could not build".
    The stopped service is not such a state.
    Measurement state C shows that a hand step with the service stopped sets the flag (lines 927 to 934).
    A stopped service only sets the clock wrong by drift.
    What remains are the unbuilt shapes (a service given a wrong time;
    a service started on a wrong clock that slews) plus the new ones the page creates:
    a wrong vouch (D),
    the span's expiry (E),
    and back-then-forward steps (C).
  - A yes to E narrows "only for the length of the span":
    right,
    and it contradicts Way E's own "amendment" text (above).
  - A yes to I narrows only "and no line says so":
    right,
    but only where the flag is set;
    the missing no-read variant narrows it fully.
  - A yes to A narrows nothing:
    right.
- The quote of the answer:
  - "the owner's answer ... whose option text ends:
    the bar then reads ..." (page 1080 to 1083) is wrong.
    That sentence ends the "How it works" clause,
    and the option text continues with "Stores for good",
    "Gives up",
    "Example" and "Ranks first" (decision lines 5372 to 5392).
  - "that answer ends with the words 'Closing the states later ...'" (page 49 to 53) and "Its last sentence reads" (page 1089) attribute the recording session's prose to the answer.
    The sentence is the session's own record text after the owner's choice (decision lines 5404 to 5409);
    it is not the option text and not the owner's words.
    The quote is verbatim.
  - The "Gives up" quote and the option label quote are exact.

### Replacement questions, written whole

These are the questions I would ask instead of the two.
They are separable,
each option states how it works,
what it stores and what it gives up,
and each is askable without the page and without the other options.
Facts stated in them are from the measurement page,
the decision record,
`README.md:3093-3097` and my readings above.
Where a design choice is mine (the marker line),
it is marked as a suggestion that a round has to confirm.
Examples use the measured state or the owner's accepted state only.

#### Question one: what should a cleanup pass do about the kernel's clock flag when it has no earlier reading to compare with

Context to put above the options:
A cleanup pass of `cargo-shadow` catches a wall clock that was set forward by comparing two readings across passes.
It cannot compare in three states:
the first pass on this account (or after the file `lean-clock` was removed),
the first pass after a reboot,
and a machine with no state folder.
On 2026-12-01 at 09:11:48 you accepted those three states as stated limits of the bar for turning the service on.
The measured question was whether the kernel's flag for a clock not synchronized to a time server can tell a pass in those states that the clock is not to be trusted.
Measured on one rented machine with `chrony`:
the flag is set at every boot and stays set until a time service syncs (15.14 s on that machine) and for as long as no service runs;
a hand step sets it,
and putting the clock right by hand does not clear it;
it reads synchronized for a stopped service;
whether it reads synchronized when a service was given a wrong time was not measured.
On this workstation `systemd-timesyncd` runs and `timedatectl` read `NTPSynchronized=yes` at 2026-12-01T15:58:46-05:00 (one reading).

Options,
best first:

- "Withhold while the flag says unsynchronized (Recommended)".
  How it works:
  when a cleanup pass has no earlier clock reading to compare with,
  it asks the kernel once,
  with no privilege,
  whether the clock is marked not synchronized to a time server.
  If it is marked,
  the pass judges no age and removes nothing in any of its five mechanisms,
  and prints one line per mechanism plus one clock line saying that nothing was judged because no time service has vouched for the clock.
  It also leaves the clock record so that the next pass,
  which starts about a minute later,
  is in the same state and asks again
  (a suggested marker line in `lean-clock`;
  a round must confirm how).
  The withhold ends at the first pass that finds the flag clear.
  Stores for good:
  one marker line in the clock record `lean-clock`;
  nothing else.
  Gives up:
  on a machine with no time service the flag never clears (1200 of 1200 readings over 600 s read unsynchronized in the measured no-service state),
  so that machine's cleanup never runs;
  a clock a person puts right by hand stays marked until a service syncs (measured);
  a time service that was given a wrong time clears the flag and is not seen (not measured);
  each withheld pass adds at least six lines to the journal (five mechanisms plus the clock line),
  and a pass starts about every minute while the withhold lasts.
  Example:
  a machine whose clock came back five days ahead after a reboot runs its first pass;
  a build tree whose workspace is gone,
  last used three days ago (its idle limit is seven days),
  would be weighed as eight days idle and removed.
  The pass reads unsynchronized and removes nothing;
  after the time service puts the clock right,
  the next pass reads synchronized,
  weighs the tree at three days and keeps it.
- "Print one line in each of those three states,
  read no flag,
  withhold nothing".
  How it works:
  in the first pass on an account,
  the first pass after a reboot and a pass with no state folder,
  the pass prints one line saying that it weighed every age against the clock the machine reports because it had nothing earlier to compare with;
  it reads no flag and removes as it does today.
  Stores for good:
  nothing.
  Gives up:
  it prevents no removal;
  it narrows only the "and no line says so" half of your answer of 2026-12-01,
  and it does so in all three states.
  Example:
  a machine whose clock came back five days ahead after a reboot runs its first pass;
  a build tree whose workspace is gone,
  last used three days ago,
  is removed as eight days idle,
  and the summary says the pass trusted the clock the machine reports.
- "Read the flag and print a line only where it says unsynchronized,
  withhold nothing".
  How it works:
  in those same three states the pass asks the kernel once,
  with no privilege,
  whether the clock is marked not synchronized;
  if it is,
  it prints one line saying the ages were weighed against a clock no time service had vouched for,
  and it removes as it does today.
  Stores for good:
  nothing.
  Gives up:
  it prevents no removal;
  it narrows only the "and no line says so" half of your answer,
  and only where the flag is set.
  Example:
  a machine whose clock came back five days ahead after a reboot runs its first pass;
  a build tree whose workspace is gone,
  last used three days ago,
  is removed as eight days idle,
  and the summary says the clock was marked unsynchronized.
- "Leave the tool as it is".
  How it works:
  no change;
  the three states stay stated limits,
  as the README and the clock page already say you accepted them.
  Stores for good:
  nothing new.
  Gives up:
  what your answer says it gives up:
  a clock set forward by days before the tool's first pass,
  before a reboot,
  or on a machine with no state folder can make a pass delete things that look old only because of the step,
  and no line says so.
  Example:
  a machine whose clock came back five days ahead after a reboot runs its first pass;
  a build tree whose workspace is gone,
  last used three days ago,
  is removed as eight days idle,
  and its next build compiles from scratch.

#### Question two, asked only if the first answer withholds: what else may end a withhold, besides the flag reading synchronized

Context to put above the options:
If a cleanup pass withholds because the kernel marks the clock as not synchronized to a time server,
the withhold ends at the first pass that finds the mark clear.
On a machine with no time service the mark never clears (measured:
1200 of 1200 readings over 600 s),
and a clock a person puts right by hand stays marked (measured).
The first option stands alone;
the second and third may be chosen together.

- "Nothing else:
  only the flag reading synchronized (Recommended)".
  How it works:
  no command and no span;
  the withhold ends at the first pass that finds the flag clear.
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
- "A person's command".
  How it works:
  a new command writes a file holding the wall second and the boot second it was run at;
  a pass honours it while this boot's clock has not gone back since and the two clocks still agree,
  and prints one line naming when it was given.
  The withhold line names the command.
  Stores for good:
  one new file beside `lean-clock`.
  Gives up:
  a vouch for a wrong clock lets a pass remove on it,
  and nothing tells a person from a program that ran the command as you;
  on a machine with no state folder there is nowhere to keep the file;
  a person who never learns the command keeps the cleanup stopped.
  A removal after a wrong vouch is in one of the three states you already accepted.
  Example:
  a machine with no time service;
  a build tree whose workspace is gone,
  last used three days ago,
  is withheld;
  you check the clock,
  run the command,
  and the next pass weighs the tree at three days and keeps it;
  a week later a tree last used eight days ago is removed.
- "A span measured on the boot clock".
  How it works:
  the first withholding pass of a boot records its boot second;
  once a span you choose has passed on the boot clock,
  later passes weigh ages against the clock the machine reports again and say so in one line.
  Stores for good:
  that boot second as one line in `lean-clock`;
  on a machine with no state folder there is nowhere to keep it.
  Gives up:
  the protection once the span has passed;
  no span has a measured anchor (the rented machine's one long wrong-clock window ended because the experimenter changed the time service),
  so the number is yours to pick.
  A removal after the span is in one of the three states you already accepted.
  Example:
  a machine with no time service and a span of one hour;
  a build tree whose workspace is gone,
  last used eight days ago,
  is kept until the hour has passed and removed at the first pass after it.

#### Question three, optional and asked last: should the same read also run on passes that do have an earlier reading

Context to put above the options:
Today a pass that has an earlier reading (a record from the same boot) compares the two readings and does not read the kernel's flag.
The flag is set at every boot,
by every hand step,
and on a machine with no time service for as long as it runs without one (measured:
1200 of 1200 readings over 600 s).

- "No,
  only in the three states (Recommended)".
  How it works:
  no extra read;
  a pass with an earlier reading keeps comparing the two clocks as it does today.
  Stores for good:
  nothing.
  Gives up:
  a clock marked unsynchronized between two passes is not looked at by the flag;
  the two-clock rule still counts a step.
  Example:
  a machine with no time service whose record is intact and whose clocks agree;
  every pass trusts the comparison and removes a build tree whose workspace is gone and that was last built eight days ago.
- "Yes,
  on every pass".
  How it works:
  every pass,
  with or without an earlier reading,
  asks the kernel once whether the clock is marked not synchronized,
  and withholds while it is.
  Stores for good:
  nothing.
  Gives up:
  the cleanup whenever the flag is set and the clock is right,
  which includes a machine with no time service for as long as it runs without one,
  and a clock a person put right by hand.
  It gains a case the two-clock rule cannot see:
  two steps that cancel between two passes,
  where the clock went back and then forward and files written in between look older by the step;
  the withhold only defers that removal until the flag clears,
  because those files' times stay wrong.
  Example:
  a machine with no time service whose record is intact and whose clocks agree;
  the flag reads unsynchronized on every pass,
  so every pass withholds,
  and a build tree last built eight days ago is never removed.

## Point 6: decisions only the owner can make, and contradictions with the records

- The page overturns,
  without saying so,
  two project statements.
  `README.md:3093-3097` says keeping everything on a first pass would not help because the record would be written and the next pass would trust the same clock.
  The decision record lines 5339 to 5342 repeat that the reader "reframed" the round's question for that reason.
  Ways B,
  D,
  E,
  F,
  G and H answer it by not writing a record while withholding (or,
  for E,
  by an unclear write),
  and they must say so;
  the README and clock page would need changes if the owner says yes.
- "The owner's own example" (page 289,
  834,
  question text):
  the example in the decision record (lines 5386 to 5390) is the session's own option text shown to the owner,
  not the owner's words.
- Way E's "the wrong removal the bar counts" and "would have to be amended" contradict decision line 5397 and the page's line 1099.
  Way D's wrong vouch is the same kind of removal and is treated the opposite way.
  The page must treat the two alike:
  neither adds a removal to the bar,
  because each is a removal in one of the three accepted states.
- A fourth state,
  back-then-forward steps between two passes,
  is introduced inside Way C.
  It is outside the three the owner accepted,
  and the owner is not told so.
  It should be named as a finding,
  not as a side benefit.
- Whether a machine with no time service may stay uncleaned (a lockout) is the owner's choice;
  the page treats it as a cost line.
  The question put to the owner on 2026-11-30 stated that the loss in the fault states is "a toolchain download or a rebuild" (decision lines 2630 to 2638),
  and the service exists because of a disk with 6.5 MB free (`lean_policy.rs:146-150`);
  the page does not put the two against each other.
- Whether a command that any program run as the user can invoke may count as "a person's word" is the owner's choice.
  The page presents D as recommended without raising it.
- The option the owner chose on 2026-11-30,
  "Keep the bar,
  ask less (Recommended)",
  is session-written text in the owner's first person
  ("I stop asking after each read:
  I ask again only if the pool passes 75% full",
  decision lines 2651 to 2652),
  and the record adds "the session no longer asks after each read" (line 2658).
  This is a design question,
  not a read finding,
  and the clock answer left narrowing open,
  so asking it is legitimate;
  but the two questions as written add many options,
  and the replacement above asks fewer decisions of the owner in separable steps.
- No other record in `doc/decision`,
  `doc/planning`,
  `doc/handover` or `doc/troubleshooting` bears on the clock states:
  I searched those folders for `STA_UNSYNC`,
  `synchronized clock`,
  `lean-clock` and `stepped clock`;
  the hits are the decision record,
  a handover line (`cli-git-rust-implementation.md:8121`,
  which restates the answer) and this page.
  The search finds the known decision record,
  so it was able to find a record.
  I did not search `doc/` more widely.

## Point 7: verdict and corrections

Verdict:
NOT READY.

Corrections that must be made first:

- C1.
  Ways B,
  D,
  E,
  F,
  G and H:
  state what keeps the next pass in the no-earlier-reading state when the record is left in place across a reboot.
  As written the boot arm ends when this boot's uptime passes the stale record's uptime (`lean_clock.rs:232-256`),
  and the pass then runs on a false forward step without reading the flag.
  Rewrite the claims "the withhold lasts until a time service clears the flag" and "never cleans again" (page 333 to 337, 351) accordingly,
  or add a repair and describe it.
- C2.
  Replace every use of 461.8 s as a measured window or span anchor (page 137 to 141,
  199,
  376 to 380,
  553 to 554,
  587,
  689,
  780,
  855 to 857) and say the clear came from the experimenter's change of service (measurement 1006 to 1009).
  Also correct the figure (last unsynchronized reading at 468.4 s of boot;
  461.8 s is the span from the first reading).
- C3.
  Way E:
  delete "the wrong removal the bar counts" and the amendment claim (page 589 to 590,
  931 to 933);
  treat E and D alike;
  fix the ranking reason for E below G.
- C4.
  Way G:
  make the rule produce the example (add the staleness bound and say it is a threshold),
  say the stopped-service state needs an every-pass read,
  and correct "protects nothing at all" (page 925 to 927) to a permanent withhold on `chrony`.
  Remove "names a stopped service with no threshold" from the way,
  from the ranking reason G over F,
  and from "measured states".
- C5.
  Way F:
  say that the stopped-service advantage needs the every-pass read;
  stop bundling F with C in question one.
- C6.
  Way I:
  remove "every pass" and "a line a minute" (page 817 to 822) or define I as reading on every pass;
  remove "arrives after the decision" from the question option.
- C7.
  Ways D and E:
  say what is stored with no state directory (nothing can be),
  what a pass writes when it honours a vouch,
  whether a vouch can be given by a program,
  and which clock times the span (the boot clock).
- C8.
  Remove or correct "a healthy time service leaves `maxerror` between 11635 and 396285" (page 229 to 232):
  the measurement rows include 0,
  2500,
  9124 and 15551.
- C9.
  Correct "every reading after a hand step in states B,
  C,
  G and H" (page 222 to 224) to "from the step until the time service's own write",
  and say that only edge rows were kept.
- C10.
  Add the second unproduced shape (a service started on a wrong clock that slews;
  measurement 1125 to 1126) to "What nobody measured" and to the five-state treatment,
  and change "the one shape";
  correct the section cited for "clears the flag as readily".
- C11.
  Carry "arithmetic,
  not measured" onto every use of 8 h 53 min and "nine hours";
  separate a stopped service from a running service with no reachable source;
  stop calling a nine-hour figure a workday.
- C12.
  Correct "no other lean source reads the wall clock" (page 68 to 71) to "weighs an age against";
  name `claim_into_trash.rs:78`.
- C13.
  Correct "whose option text ends" (page 1081),
  stop calling the session's example "the owner's own example",
  say the "Closing the states later" sentence is the recording session's prose,
  and restore "if that passes its idle limit" or say which tree kinds the seven days apply to (`lean_policy.rs:77-87`).
- C14.
  Rewrite "What a yes narrows":
  the stopped service is not a remaining state;
  add the wrong vouch (D),
  the span's expiry (E),
  the back-then-forward steps (C) and the unbuilt shapes;
  and say what the owner's bar sentence becomes in each case.
- C15.
  Say in Way C that its catch is a deferral and give the direction (back then forward).
- C16.
  Reconcile with `README.md:3093-3097` and decision lines 5339 to 5342:
  say that the page reverses that reasoning by not writing a record and what text would change.
- C17.
  Add the missing ways:
  print a line on each of the three arms with no flag read,
  and the failure policy of a failed `adjtimex` read;
  state the costs of a direct `libc` dependency and an `unsafe` call,
  and use `libc::adjtimex` (not a raw syscall copy).
- C18.
  Put the journal cost (at least six lines per withheld pass,
  a pass about every minute) on the withhold ways,
  not on Way I,
  and say how long a withheld pass takes once it is timed.
- C19.
  Replace the two questions with separable ones that stand alone (see the replacement questions):
  no labels,
  no "as the first option",
  no complements offered as alternatives,
  no F bundled with C,
  and a stem that states the three states,
  the owner's earlier answer,
  the measured facts,
  and that this workstation runs a time service.
  Drop "that the person wanted removed" and "nine hours" from option text;
  drop F from the options until a measurement round gives its threshold.
- C20.
  Fix citations that sit on the wrong line (`:232-251`,
  `:632-640`,
  `:504-522`,
  `:739`),
  name which `Cargo.lock`,
  and either re-pin the `path:line` references to the tree they will be read in or state the offsets at `main` (README 93 lines lower in the page than at HEAD;
  `lean_clock.rs` 4;
  `lean_policy.rs` 1);
  also fix the argument that 27 minutes makes a first-15-s pass unlikely,
  and "this costs nothing" (page 344 to 345).
- C21.
  Carry the measurement's own limits (one provider,
  one image,
  one kernel,
  one time service,
  `chrony` throughout;
  measurement 1106 to 1113) into the page's argument,
  and say that the workload's own service,
  `systemd-timesyncd`,
  was seen in only 11 readings of one state.

## Everything I did not check, and why

- The kernel (`kernel/time/ntp.c`,
  `timekeeping.c`,
  `timex.h`) and systemd (`timedated.c`,
  `timesyncd-manager.c`) line citations,
  which the measurement quotes and the page repeats:
  I read them only as quoted in the measurement,
  because the measurement is the page's source and I did not fetch the upstream trees.
- How `chrony` and `systemd-timesyncd` treat the flag and `maxerror` when their sources become unreachable,
  and whether the flag would then be set in minutes rather than nine hours:
  needs the upstream source;
  I did not fetch it,
  and the page lists the state as unproduced.
- Whether `timedatectl set-time` writes the hardware clock:
  the measurement says it did not measure it;
  I did not read the systemd source.
- The trees,
  records,
  toolchains and Podman steps:
  I read the dispatch gate and the units step (`lean_run_steps.rs:130-225`),
  not the other four steps' removal code,
  so I cannot say whether each takes the pass clock.
- How long a withheld pass takes:
  I read what it does before the gate (`lean_run.rs:184-281`) and did not time it.
  `lean_policy.rs:133-145` gives 0.052 s for a pass with nothing to clean and at least 27 minutes for an idle pass here (it pays the machine-wide listings);
  I do not know which a withheld pass resembles.
- The program body of the measurement (lines 549 to 840) was read by search,
  not line by line.
- The raw reading logs (`state-a-boot-with-the-time-service-running.log` and the others) are not in the repository,
  so I could check no count beyond the 35 rows of the tsv and the figures printed in the measurement page.
- Whether a container's default system call filter blocks `adjtimex` for a caller without the time capability:
  written from memory in the "missing ways" section,
  not checked.
- The page's 26 quotations as counted by the merge message:
  I checked 28 load-bearing quoted passages (27 found verbatim after whitespace normalization;
  the one that fails is the page's own phrase "whose option text ends") and not each quotation of the page;
  my first scripted attempt to find every quoted span was misaligned and I did not rely on it.
- The page's lint and rendering checks,
  its branch scan,
  and the other merges named in its head:
  out of scope,
  and not read.
- Whether `libc::adjtimex` compiles under this repository's lints (`unsafe` policy,
  clippy,
  dylint):
  not built,
  by instruction.
- A saved copy of the questions "saved whole beside the digest" (merge message):
  I did not look for it;
  I judged the question text in the page.
- Anything in the page's "What nobody measured" that depends on this workstation over time (how often the three states occur,
  drift of the hardware clock,
  the cost of one `adjtimex` call,
  the first-sync time of this workstation after a boot):
  I took one reading of each of four things only;
  none of them is a measurement of those.
- Side effect of my reading:
  a web fetch of a `libc` documentation page was truncated and the tool saved the full response at
  `/home/user/Monochromatic/node_modules/.monochromatic/search-fetch/pi-search-fetch-response-b9460e2e-uShIQC/response.txt`.
  That path is inside `node_modules/`,
  which `.gitignore:37` ignores;
  `git status --short` shows the same three entries as at the start.
  I left it where it is and deleted nothing.
