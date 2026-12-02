VERDICT:
NOT READY

A second pass by a Claude model,
not an independent review.
Unapproved and non-final.
Written at 2026-12-01T20:56:30-05:00 by a Sonnet gate reader of the second gate read;
read only;
no clock on this machine was
read,
set or stepped,
and nothing was built or run.

# Second gate read of the cargo-shadow clock-flag proposal

## What I read, and the trees I resolved against

I read the page `doc/planning/cargo-shadow-a-pass-reads-the-kernels-synchronized-clock-flag-where-it-has-no-earlier-reading.md`
whole (2,945 lines,
as at `main` `faa9d91cd6`),
the first gate read kept beside it whole,
and the measurement page `package/cargo-shadow/cli/doc/whether-the-kernels-synchronized-clock-flag-shows-a-clock-stepped-by-hand-2026-12-01.md`
at lines 32 to 62,
197 to 272 and 844 to 1193 (the method's program body and the rest I searched,
not read line by line).
I read `package/cargo-shadow/cli/src/lean_clock.rs` at `main` (lines 1 to 360) and at the pinned tree (lines 360 to the end),
and the diff between the two,
and the decision record at `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
lines 2610 to 2660 and 5278 to 5409.
I applied the rules OPT,
RBE,
OHW,
ODM,
QSP,
QNF,
YKZ,
QPM,
QAB,
QPC,
QNB,
TVC,
NVS,
LQM and OLR as the session carries them
in `CLAUDE.md`.

The page does not name the commit its `path:line` citations resolve against;
its head (lines 25 to 33) says only "the commit that last merged `origin/main` into this branch".
That commit is `11e698b711` (2026-12-01T18:00:27-05:00):
at that tree `judge` is at `src/lean_clock.rs:179`,
the boot arm at `:232`,
`moved` at `:256`,
`save_record`'s call at `:658`,
`install` at `:761`,
exactly as the page cites.
I resolved about seventy of the page's citations at that tree (`git show 11e698b711:<path>`) and they all land on what the page says.
At `main` the file has moved:
`lean_clock.rs` is 722 lines against 782,
`judge` starts at `:174`,
two later commits (`7b5d3f48ca`,
`23b22c89c8`) moved the record reader to `src/lean_clock_record_reading.rs`,
and the crate's `README.md` gained 111 lines.
Every `path:line` in my findings is at `11e698b711` unless I say otherwise.

I read these upstream or installed sources myself,
each labelled "source read,
not run or measured":

- systemd `src/core/service.c` at tag `v262.2` (and at the default branch).
  The installed manual pages are systemd 262.2:
  `man 5 systemd.service`,
  `man 8 systemd-time-wait-sync.service`,
  `man 8 systemd-timesyncd.service`,
  `man 1 timedatectl`.
- chrony `sys_timex.c` at tag `4.8`,
  which is the version the measured image ran (measurement page line 42).
- The default seccomp profiles of `containers/common` and `moby/profiles` (default branches),
  and the installed `/usr/share/containers/seccomp.json` (`containers-common` 0.70.0-2,
  `podman` 6.2.1).
- `libc` at tag `0.2.191` for the page's three `libc` citations.

Copies are in `/home/user/temp/agent/second-gate-read-of-the-cargo-shadow-clock-flag-proposal-2026-12-01/`.
Nothing under the repository was changed;
`git status --short` shows the three entries it showed at the start.

## Summary

The revision is a real improvement:
fourteen of the twenty-one corrections are made and seven are partly made.
It is still not ready to put to the owner,
because four things in the text the owner would read are wrong or cannot be answered as worded,
and the section that answers the gravest correction contradicts itself.
There are eighteen new findings (D1 to D18).
The replacement questions are three the owner can decide as reshaped,
plus a fourth that asks about a state the page found but did not ask;
two of the page's questions are adopted and recorded instead.

The three that matter most:

- Question one's stem tells the owner this workstation's "flag read synchronized";
  the one reading behind it was
  `timedatectl`'s `NTPSynchronized`,
  which the page itself says is built from the error bound and ignores the flag (D1).
- The measured `chrony` ran with `rtcsync`,
  and chrony's own source clears the flag only with `rtcsync`;
  systemd's manual calls detection of the kernel's mark "not reliable".
  The page never says so,
  claims the bit is one "every time service maintains",
  and so understates the lockout the owner is asked to accept (D2).
- Question four cites an entry in "What nobody measured" that does not exist,
  rests on a premise that the default container profiles
  refute,
  and is settled by the project's own rule for an unreadable record,
  so it is not the owner's to decide (D9);
  question one also offers a withhold and a printed line as alternatives when they are complements (D10).

## C1 to C21

- C1,
  partly made.
  The fault is named correctly and traced from source (page 335 to 413;
  the boot arm quoted at 341 to 359 matches `:232-247`).
  Repair 1,
  which the page takes,
  would keep the next pass in the withhold state in the measured states;
  it stores one line in `lean-clock` and no second file,
  and `parse_record` skips an unknown tag (documented at `:374`,
  the loop at `:389-399`),
  so an older release ignores the line,
  as the page says.
  But the section's statement of what every repair must do is contradicted by Repair 1 (D3),
  Repairs 1 and 2 are not the same delivery (D4),
  Repair 5 cannot work (D5),
  the no-state-directory case is told two ways (D6),
  and Repair 1 has gaps the page does not name (D7).
- C2,
  made.
  `461.8` survives only at lines 266,
  1956 and 2464,
  each saying why it is gone.
  The last unsynchronized reading is 468.43 s and the clear is the experimenter's removal of `chrony` at 16:32:15
  (page 256 to 264;
  measurement 1006 to 1008).
  The 14.64 s and 15.14 s interval is stated at 203 to 206,
  but question one's stem loses it (D12).
- C3,
  made.
  Way E (1111 to 1123) and the ranking no longer say the bar must be amended,
  and the decision record's sentence is quoted exactly (record line 5397).
  Whether that sentence covers removals the new rule chooses to make is a different matter (D13).
- C4,
  partly made.
  Way G (1201 to 1278) now states the staleness bound as a threshold,
  says the Friday-stamp example needs it (1214 to 1217),
  says on `chrony` it "protects everything and cleans nothing" (1269 to 1271),
  and says the stopped-service advantage needs the every-pass read (1246 to 1248).
  The first workload's ranking still says,
  at 2369 to 2370,
  "on a machine running another service it delivers no protection at all",
  and at 2368 that G "can name a stopped service where the bit cannot",
  which needs the every-pass read the section says G lacks.
- C5,
  made.
  Way F's advantage is stated as needing the every-pass read (1168 to 1172),
  and the every-pass read is its own question.
- C6,
  partly made.
  Way I now prints once per withhold state (1375 to 1383).
  Question one's third option says at 2662 to 2663 that the line narrows the half "only where the mark is set,
  which is every pass after a boot until a service syncs";
  Way I prints on the first pass of a boot only (1388),
  so the sentence brings "every pass" back (D15).
- C7,
  made.
  Way D (989 to 1028) and Way E (1062 to 1066,
  1099 to 1100) say what a vouch is,
  what a pass writes when it honours one,
  that the span is on the boot clock,
  and what happens with no state directory.
- C8,
  made.
  Lines 303 to 307 carry the right rows:
  `0` is the clearing reading (seq 925),
  `2500` is ten readings later (seq 935),
  `9124` is state G's seq 392,
  `15551` is state C's restart seq 9.
- C9,
  made.
  Lines 294 to 301 say "from the step until the service's own write",
  with 809 and 172 matching measurement 1040 and 949.
  The tsv holds 34 data rows and one comment line,
  not 35 rows (page 299;
  the first read said the same).
- C10,
  made.
  Both unproduced shapes are named (240 to 250,
  2223 to 2231) and the citation is the right heading (measurement 1173).
- C11,
  partly made.
  A stopped service is separated from a running service with no reachable source (236 to 238,
  943 to 945,
  2232 to 2242);
  "nine hours" and "a workday" are gone.
  The page's own claim at 2074 that "every use of 8 h 53 min carries the label arithmetic" is not true:
  1167,
  1560,
  2234 and 2368 carry none.
  The example at 1556 to 1560 (a laptop two hours off the network whose bit "would read synchronized for another six hours
  and fifty-three minutes") describes the running-service,
  unreachable-source state that lines 236 to 238 say was not produced.
- C12,
  made.
  95 to 103 say "weighs an age against",
  name `src/lean_removal/claim_into_trash.rs:78`,
  and the allowance list of four entries in three files (`src/lean_no_recursion_tests.rs:338-361`),
  all as read.
- C13,
  made.
  The answer's text is quoted where it sits (73 to 80,
  2859 to 2874),
  the "Closing the states later" sentence is called the session's prose (record 5404 to 5409 confirms),
  and "if that passes its idle limit" is restored (record 5389).
- C14,
  made,
  with one mis-scoping (D14).
  The stopped service is no longer a remaining state (2891 to 2893);
  the wrong vouch,
  the span's expiry and the unbuilt shapes are listed.
- C15,
  made.
  Way C gives the direction (back,
  then forward),
  says the withhold only defers,
  and calls it a fourth state (967 to 978).
- C16,
  partly made.
  The new section (1781 to 1920) quotes `README.md:3214-3218`,
  the three stated limits and the clock page,
  and says which repair changes which sentence.
  Its sentence at 1897 to 1902 about a machine with no state directory is wrong (D6).
- C17,
  made.
  Way J (1421 to 1493) is complete:
  its mechanism (a line in each of the three arms,
  no flag read),
  what it stores (nothing new),
  what it gives up (it prevents no removal) and the five states are all stated,
  and it is correct against `judge`'s arms.
  Way K (1495 to 1570) is described by mechanism,
  storage and cost,
  but its behaviour is partly unread
  (whether `chronyc` or `timedatectl timesync-status` answer after a stop or before a first sync,
  2303 to 2314),
  so it is a candidate and not yet a weighed way.
  The direct `libc` dependency and one `unsafe` call are costs (881 to 891).
  At tag `0.2.191`,
  `libc` declares `pub fn adjtimex(buf: *mut timex) -> c_int;` at
  `src/unix/linux_like/linux/gnu/mod.rs:976` and `pub struct timex` at `.../gnu/b64/mod.rs:112`;
  `package/cargo-shadow/cli/Cargo.toml:74` lists `rustix` and no `libc` (I read lines 70 to 78 only);
  `src/bounded_run_start.rs:460` is an `unsafe` block,
  and I did not search the crate to confirm it is the only one in production.
  The failure policy is asked as a question,
  which it should not be (D9).
- C18,
  made.
  Way B carries the journal cost and the pre-gate work (874 to 880);
  the duration is left unmeasured,
  which is honest.
  The owner is not given a daily rate (D16).
- C19,
  partly made.
  There are four questions with stems,
  complements are reachable in question two,
  and the added facts the first read named are gone.
  Still open:
  pointers outside an option (2609 to 2610,
  2817,
  2828 to 2829),
  a false cross-reference (2817),
  complements offered as alternatives (D10),
  ways G,
  H and K dropped without a sentence in the questions section,
  recommendations that follow one workload without saying so (D11),
  and stem facts that are wrong (D1,
  D12).
- C20,
  partly made.
  Re-pinning is done and correct at `11e698b711`,
  and the 27-minute argument is gone (176 to 181);
  the page does not name the commit and `main` has moved (see the section on trees).
- C21,
  made.
  The limits are carried (188 to 196).
  The limit that decides the `chrony` result,
  its `rtcsync` setting,
  is not carried (D2).

Count:
fourteen made (C2,
C3,
C5,
C7,
C8,
C9,
C10,
C12,
C13,
C14,
C15,
C17,
C18,
C21),
seven partly made (C1,
C4,
C6,
C11,
C16,
C19,
C20),
none not made.

## New findings

### D1: the workstation's "flag" was never read; the property read is built from the error bound

Changes a fact the owner is told.
Page 2589 to 2590 (question one's stem):
"This workstation runs `systemd-timesyncd`,
and its flag read synchronized in one
reading of `timedatectl show` on 2026-12-01T15:58:46-05:00."
The same at 2346 to 2347.
The page contradicts itself:
at 1644 to 1649 it says `timedatectl show`'s `NTPSynchronized` is built from `txc.maxerror < 16000000`,
"so it is Way F",
and the measurement says at line 268 that the property "is not this flag" and quotes systemd's comment
"Ignore the STA_UNSYNC flag as it may have been set to prevent the kernel from touching the RTC."
The first gate read worded it correctly ("`NTPSynchronized=yes`");
the revision made it a statement about the flag.
Nobody has read the flag on this workstation.
The stem should say:
"its `NTPSynchronized` property,
which reads the kernel's error bound and ignores the flag,
read yes in
one reading;
the flag itself has not been read on this workstation."

### D2: a configured time service can leave the flag set while synchronized; the page claims the opposite

Changes a fact,
and the cost the owner is asked to accept.
Page 2361 to 2362:
the bit is one "which every time service maintains and which the measurement read in every state".
Page 2393 to 2394:
Way F's shippable form "is the bit again with an extra field".
Question one's "Gives up" names only a machine "no time service ever vouches for".
Evidence,
all source read,
not measured:

- chrony `sys_timex.c` at tag `4.8`,
  lines 175 to 183:
  "On Linux clear the UNSYNC flag only if rtcsync is enabled",
  `if (!CNF_GetRtcSync()) synchronised = 0;`,
  then `sys_status |= STA_UNSYNC;`.
  By the order of that code the `maxerror` is set from the real error before the `rtcsync` check.
  So with `rtcsync` absent the flag never clears,
  while `maxerror` can show a synchronized clock.
- The measured image's `chrony` held `makestep 1 3` and `rtcsync` (measurement line 43),
  which is why it cleared the flag.
  The page's limit "one time service (`chrony`)" (188 to 191) omits the setting that decides the result.
- `man 8 systemd-time-wait-sync.service` (262.2):
  its detection of the kernel's synchronized mark
  "is not reliable and is intended only as a fallback for compatibility with alternative NTP services ... (e.g.,
  ntpd,
  chronyd)".
- systemd's own code ignores the flag for the same reason (measurement line 268,
  the comment quoted in D1).

Consequences:
Way B and Way C lock out a machine with a healthy `chrony` configured without `rtcsync`,
a class the page never names,
and the second workload's "unknown machine" is exactly where it bites;
Way F at the ceiling is not "the bit again" (it would not lock that machine out),
which changes the pair reasons for D over F and for B over F (see the rankings section).
Question one's "Gives up" should add:
"or a time service configured so that it never clears the mark
(chrony without its `rtcsync` setting,
from chrony's source;
not measured)".

### D3: the section that answers C1 states a requirement its own recommended repair breaks

Changes a claimed mechanism.
Page 418 to 419:
"which is why every repair below suppresses that write".
Page 431 to 441:
every repair "has to stop `judge_this_pass` from saving a fresh record while the withhold holds ...
Without the second,
the withhold lasts exactly one pass".
Repair 1 (470 to 483) does the opposite:
"a pass that withholds writes the record it would have written,
with the wall second and boot second of this pass,
and one more line",
and "the record is rewritten on every withholding pass";
Repair 4 is "exactly Repair 1";
Repair 6 and Way C also write (913).
The true requirement is that no withholding pass leaves an unmarked record from this boot,
or a stale one from an earlier boot,
for the next pass to read:
either write it marked (Repair 1,
4, 6) or leave none (Repair 2).
As written,
a build round reading 431 to 441 would suppress the write and have to discover that Repair 1 needs it.

### D4: Repairs 1 and 2 are not "the same delivery", and question one prejudges the wrong one

Changes a claimed equivalence and an owner-facing storage claim.
Page 538 to 541 ("the same as Repair 1,
except that the record is gone") and 661 to 662 ("could be built with another at the same delivery").
Trace through `judge` at the pass that first reads the mark clear,
in both signs of the service's first step beyond the tolerance
(`CLOCK_STEP_TOLERANCE_SECONDS` is 60,
`src/lean_policy.rs:65`);
read from source,
not run:

- Clock was ahead and the service puts it back:
  Repair 1 compares with the marked record,
  finds `moved` below minus the tolerance,
  takes the put-back arm (after `:256`),
  skew 0,
  prints "the wall clock moved back ...":
  correct.
  Repair 2 has no record,
  takes the first-pass arm (`:216-223`),
  trusts the clock,
  prints nothing:
  correct.
- Clock was behind (a dead battery,
  a machine with no real hardware clock,
  a virtual machine) and the service steps it forward:
  Repair 1 finds `moved` above the tolerance,
  takes the forward arm,
  counts `skew = moved`,
  weighs every age against the old behind clock,
  and prints a line saying the wall clock "moved forward ... more than this
  machine's own boot clock" (a false story).
  The skew then stays in the record until the boot arm forgets it at the next boot (`:232-247`) or a person removes `lean-clock`.
  Repair 2 takes the first-pass arm and has no such skew.
  Today's rule has the same fault in that sequence,
  so Repair 1 does not make it worse;
  Repair 2 is the one that ends it.

The page treats only a clock ahead,
and never a clock behind at boot,
which is common.
Question one's option says it "keeps one extra line in its clock record" yet also "how that line is kept is a round's to confirm"
(2605 to 2610):
the owner is told a stored form that the page itself says is not settled,
and the stored form that stores nothing (Repair 2) is the better one on the trace.
The option should state what it stores in a way a round cannot silently change:
"no new file;
it either marks `lean-clock` with one line or removes `lean-clock` while it withholds".

### D5: Repair 5 does not work, and the upstream source says so

Changes a claim ("plausible and unproven",
621 to 622, 2302) and removes one of the alternatives the question points at.
Source read,
not run:
systemd `src/core/service.c` at `v262.2`,
in `service_shall_restart` (line 2456):
`case SERVICE_RESTART_ALWAYS: return s->result != SERVICE_SKIP_CONDITION;`
and in `service_enter_dead` (line 2516):
`restart_state = _SERVICE_STATE_INVALID; /* Never restart if skipped due to condition failure */`.
An `ExecCondition=` exit of 1 to 254 sets `SERVICE_SKIP_CONDITION` (line 4955),
so with `Restart=always` the unit goes inactive and stays there;
nothing restarts it before the next login or a manual start,
which is the very outcome the page rejects for a unit-level `Condition...=` (623 to 626).
The installed manual does not say this;
the source does.
The page should say Repair 5 is refused by the source and close its "What nobody measured" entry (2291 to 2302).
A form that waits in an `ExecStartPre=` that blocks,
instead of skipping,
is my idea and is unverified:
it would hold the unit in its activating state,
and its start timeout and the user manager's handling of it would need reading first.

### D6: the no-state-directory case is told two ways

Changes a claimed fact and an edit instruction.
Page 448 to 450:
"In that state every way that needs a memory reduces to the first-pass arm."
Page 794 to 797:
Way B reads "where the pass is about to take one of the three no-earlier-reading arms",
and the third is `:636`.
Page 1025 to 1028:
"Way D there is exactly Way B:
the withhold holds."
So on a machine with no state directory Way B (any repair) reads the mark on every pass and withholds while it is set;
the kernel's mark is the memory and no marker is needed.
Yet:
page 613 to 614 says that state is "the one state Repair 1 cannot reach and this one [Repair 5] can";
page 696 to 697 says Repair 5 "is the only one that reaches a machine with no state directory";
page 1897 to 1902 tells the next round that after a yes to Repair 1,
2,
4 or 6 the clock page's "Not closed:
a machine with no state directory ... every pass trusts the wall clock" stays true,
and that Repair 3 or 5 "closes it".
At `:636-641` `judge_this_pass` takes the first-pass arm of `judge` there,
which Way B gates on the mark.
The edit instruction would leave a false sentence in the crate's page:
under any withholding way no pass trusts the clock while the mark is set.
The correct statement:
every withholding way reaches that machine;
what it cannot do there is keep a vouch or a span's start.

### D7: gaps in Repair 1 the page does not name

Changes claims in the Repair 1 text.
Page 491 to 494:
removing `lean-clock` "gets today's rule back,
which is also the remedy if the marker is ever wrong".
It does not:
the next pass is a first pass,
which is one of the three arms where Way B reads the mark,
so it withholds again while the mark is set.
The only remedies are the mark clearing or,
if chosen,
a vouch or a span.

Page 481 to 483:
"Because the record is rewritten on every withholding pass,
the stale-uptime fault cannot arise."
True only if the write succeeds.
At the pinned tree a failed write pushes the line "so the next pass compares against an older one" (`:658-662`),
and the older record may be the stale one from before the reboot.
This tool exists because a volume had 6.5 MB free (`src/lean_policy.rs:150`);
a withhold during disk pressure is the case where the marker write is most likely to fail,
and the fault would return when uptime passes the stale record's.
The page should say what a failed marker write does.

Also:
each withholding pass rewrites `wall` and `uptime`,
so a step made during a withhold is absorbed and never counted.
If the mark then clears with the clock still wrong (the slewing shape the page says nobody produced),
the step is lost,
where today's rule would have counted it.
A suggestion,
mine and not measured:
the withholding pass could run `judge` against its own marked record of this boot
(`boot_now` is at or above that record's uptime,
so the boot arm is not taken) and keep the skew it finds.

### D8: today's behaviour after the fall-through is overstated

Changes a claim about the tool today;
low weight.
Page 407 to 413:
"nothing that should be removed is removed,
which is silent under-removal ... the tool goes on keeping
everything the step made look old until a person removes `lean-clock`."
At the pinned tree:
ages are weighed against `wall_now - skew`,
so what is older than the bar plus the skew is still removed
(the delay is the skew's length,
not everything);
the forward arm (after `:256`) and the agree arm (`:326-333`) each print a line,
so it is not silent,
but the line tells a false story;
and the boot arm sets the skew to 0 at the next reboot (`:232-247`),
so it ends there as well as at a person's removal.
The page should say instead:
"ages older than the bar plus the skew are still removed;
each pass prints a line that tells a false story (a step,
where there was a reboot);
the skew is forgotten at the next boot or when a person removes `lean-clock`."

### D9: question four is not the owner's, cites an entry that is not there, and rests on a premise the sources refute

Changes the questions.
Page 2817:
"Whether the containers this project runs do refuse it is in this page's section 'What nobody measured'."
That section (2215 to 2336) has no such entry;
I searched the page for `seccomp`,
`syscall`,
`filter` and `sandbox`:
no hit there.
Page 2828 to 2829:
"Stores for good:
the withhold line,
as question one's first option stores it":
a pointer to another option.
The premise (2812 to 2816) is that "a container's system call filter" can make the read fail.
Source read,
not run:
`containers/common` `pkg/seccomp/seccomp.json` (default branch),
`moby/profiles` `seccomp/default.json`
(default branch) and the installed `/usr/share/containers/seccomp.json` all allow `adjtimex`,
`clock_adjtime` and `clock_adjtime64`
unconditionally in the first allow block and gate only `clock_settime` and `settimeofday` on `CAP_SYS_TIME`.
The read uses `modes` 0,
which the kernel does not refuse an ordinary user (measurement 23).
A hardened user service (`SystemCallFilter=`) or another sandbox could still block it,
but no environment the tool runs in is named.
The answer is also settled by the project's own rule:
a clock record that cannot be read withholds every mechanism (README `:3197-3207`;
decision record 5318 to 5326,
"the session takes,
with the owner's veto open"),
and `read_record`'s own comment says "a guess about it is the direction that removes".
Adopt "withhold,
and say the mark could not be read" and record it with the veto open;
if a round finds a real environment that refuses the call,
it returns with the facts.
The precedent has a remedy (a person removes the file after checking the date) and a refused call has none,
so adopting it accepts a lockout in such an environment,
which is the shape the page's own second ranking rejects (D11);
the record should say so plainly.

### D10: question one bundles a withhold with a printed line, and the ways dropped from the questions are not explained

Changes the questions.
Page 2631 (an option's title):
"Print one line in each of those three states,
read no flag,
and withhold nothing",
offered as an alternative to "Withhold while the kernel marks the clock unsynchronized".
Rule QSP:
complements are not alternatives.
Way B withholds where the mark is set and says nothing where it reads clear and the pass trusts the clock;
Way J's line in each of the three states is the missing half of that and costs no dependency,
no stored thing and no flag read.
"Withhold,
and also say so where it trusts the clock" is reachable only by a combination the options forbid.
Question one's four options (2595 to 2686) are alternatives;
the withhold and the disclosure are two decisions.
Also,
the first workload's ranking puts G second and K sixth,
above the offered D,
E,
J,
I and A,
and H last;
the questions section (2545 to 2559) explains the absence of none of G,
H,
K,
and says nothing of F beyond a line in the correction list (2179).
The first read said this in its point 5 and C19 did not answer it.
The page should split question one into a withhold question and a disclosure question (see the replacement questions),
and add to the questions section one sentence per absent way:
G is not offered because only `systemd-timesyncd` writes its stamp and its bound is an unmeasured threshold;
H because it cannot see the reboot state;
K because its behaviour is unread;
F because its threshold is unmeasured.

### D11: the recommended labels follow the first workload without saying so

Changes what the owner is asked to confirm.
Questions one and two mark "Withhold,
until the mark clears" and "Nothing else" as recommended.
That is first place in the first ranking (workstation with a time service).
The second ranking (other people's machines) puts Way B seventh,
below doing nothing,
and puts the command and the span first and second.
No stem tells the owner that the recommendation assumes the first workload,
and no question asks which workload governs.
The page nowhere sources that other people install the tool;
it says "the other people who install the published tool" (2350) as a fact of its own.
The owner can see this only by reading the ranking.
The label should name its workload,
or a question should ask the scope (this workstation first,
or also machines of others).

### D12: facts in question one's stem that are stated more firmly than the page's own sources

Changes owner-facing facts;
low to medium weight.
Page 2579 to 2580:
"stays set until a time service syncs,
which was 14.64 s on that machine".
The page's own text (203 to 206) says 14.64 s is the last unsynchronized reading and the clear lies between it and 15.14 s.
Page 2584:
"stopping the time service does not set it":
measured over 19 seconds only (measurement 918 to 925);
the same stem omits that the kernel sets it itself after about nine hours without an update (arithmetic,
233 to 234).

### D13: two examples extend the owner's earlier yes as if it covered a new removal

Changes owner-facing text.
Page 2730:
"A removal after a wrong vouch is in one of the three states you already accepted."
Page 2754:
"A removal after the span is in one of the three states you already accepted."
The record's definition of the three states is that "a pass has no earlier reading of the clock to compare with" (record 5355 to 5359),
and its "What it covers" sentence is the session's (5394 to 5397).
After a withhold,
the pass that removes has an earlier reading (the record of the last withheld pass),
and the rule would be choosing to remove after having read the mark.
That may be the right reading,
but it is the page's reading of the owner's yes,
and a yes covers only what its option text stated.
Say "this page reads that removal as inside the states you accepted;
say if the bar should count it".

### D14: the "fourth state" is already true today, and question three's first option does not say so

Changes the owner's picture of the bar.
Page 976 to 978 says a step back then forward that nets to nothing is "a fourth state a wrong removal can happen in,
outside the three the owner accepted".
It is true under Way A today:
`judge` sees `moved` near zero and trusts the files written in between.
The bar is "no wrong removal in any state";
a future read that names this state counts against it,
and the owner accepted three states,
not four.
Question three's first option ("No,
only in the three states") lists in "Gives up" that a marked clock between two passes is not looked at,
but not that this state exists today under both options.
Page 2889 to 2890 lists it under "what still counts as a wrong removal in those states after such a yes";
with question three answered No it is not withheld or deferred at all,
and it is not in those states.
The owner should be told it exists and asked whether to accept it as a fourth stated limit,
in the shape of the 2026-12-01 answer;
it is asked as question four in the replacement questions.
Read from source,
not run:
`judge` sees `moved` within the tolerance and trusts the files written between the two steps
(the window is a pass interval:
a minute plus the pass's own run,
which on this workstation is at least 27 minutes when idle,
`src/lean_policy.rs:146`).
The page should say instead,
in "What a yes narrows":
"a step back then forward between two passes is outside the three states,
is true of the tool today under every option,
and is a fourth state the owner is asked about."

### D15: question one's third option brings back "every pass"

Page 2662 to 2663,
quoted under C6.
The line is printed on the first pass of a boot (Way I,
1388),
the mark is set on every pass.
The sentence should say "the line is printed once per boot,
on the first pass,
and only if the mark is set".

### D16: the journal cost is never given as a rate

Changes the owner's weighing of the withhold.
The unit restarts 60 seconds after a pass ends (`src/lean_service_units.rs:120`,
60 from `src/lean_policy.rs:152`),
and a withheld pass prints at least six lines (page 879 to 880).
At most about 1,440 passes a day,
so at least about 8,640 lines a day,
for as long as the withhold lasts,
which on a machine nothing clears is for ever.
Question one says "at least six lines" and leaves the rest to the reader.
Arithmetic from the page's own figures,
not measured;
it should be in the option.
The page also says a withheld pass's cost "was not measured" (170 to 181,
2251 to 2259).
From source:
the gate returns at the top of `run_mechanism` (`src/lean_run/mechanism_dispatch.rs:106-120`),
before any arm at `:121`,
so the three mechanisms whose machine-wide listings make an idle pass at least 27 minutes (`src/lean_policy.rs:142-146`:
run records,
Podman,
profile directories) are not reached;
what remains is the pre-gate work (`src/lean_run.rs:184-281`).
That narrows "which of the two a withheld pass resembles" without a measurement,
though `pinned_by` over the base was not read.

### D17: Way H misreads a manual sentence, and the page's quotation check claim is not exact

Changes a claim;
low weight.
Page 1305 to 1309 uses the timesyncd manual's "saves the local time to disk ... and uses this to possibly advance the system real-time clock
on subsequent reboots" as "one way" a hardware clock becomes ahead by itself.
That sentence is about the system clock and the saved file `/var/lib/systemd/timesync/clock`;
the manual separates it from "a battery-buffered RTC chip".
It does not say the hardware clock is written.
The page should say instead that the hardware clock reaches a wrong value by a person's `hwclock --systohc`
or by the kernel's own write while the mark was clear,
and that the saved-clock file moves the system clock,
not the hardware clock;
and quote "system realtime clock" as the manual has it.
Also the installed manual says "system realtime clock",
not "real-time";
the page's head (35 to 39) says all 67 quotations were found.
Way F's example (1180 to 1185) says an hour after a stop `maxerror` "is 1.8 million microseconds above the ceiling's growth would allow and the pass withholds":
1.8 million is far below the ceiling (16,000,000),
so a threshold at the ceiling does not withhold,
which is what the ranking says Way F ships (2393).
The page should say instead that an hour after a stop `maxerror` is about 1.8 million microseconds higher than at the last update,
which a threshold at the ceiling does not catch.

### D18: the bar's sentence the page quotes is no longer the current one

Changes a claim in "What a yes narrows";
low weight.
Page 2862 to 2863 and 2876 to 2881 build on "no wrong removal in any state,
except the mount-point state and these three".
The decision record's later answer on the mount record cut between two lines (record 5940 to 5976) restates the bar as
"no wrong removal in any state,
except the mount-point state,
the three clock states,
and this one" (5972 to 5976).
Any "the bar's sentence becomes" in the page or in a later README edit has to start from that sentence.
The page should say:
"the bar now reads (record 5972 to 5976) ...;
a yes to the withhold narrows its clock-state exception".

## The two rankings with unverified reasons set aside

I label each adjacent pair's reason as measured,
read from source,
inferred or unverified.
The unverified points are the page's own list (kernel and systemd behaviour known only through the measurement page,
`chronyc` and
`timedatectl timesync-status` answers,
`timedatectl set-time` and the RTC,
first-sync time on this workstation,
`ExecCondition=`,
the container filter) plus two I found (D2,
D5,
D9).

### First workload: B, G, C, D, F, K, E, J, I, A, H

- B over G (2365 to 2373).
  Reasons:
  only `systemd-timesyncd` writes the stamp (inferred:
  the manual says that service touches it,
  not that no other does;
  `man 8 systemd-time-wait-sync.service` implies others do not),
  and naming a stopped service needs a bound (read from the page's own rule).
  Also "G delivers B's protection on this machine" is inferred and depends on the bound:
  after a hand step with the service running the stamp is fresh,
  so a bound of a day does not withhold.
  Survives with the unverified set aside:
  yes,
  on the bound.
- G over C (2374 to 2382).
  Inferred,
  and a scope difference (three arms against every pass),
  which is question three;
  B over C has the same reason.
  The lockout it names rests on how long `systemd-timesyncd` leaves the mark set after a hand step,
  read from source at `v259` via the measurement (254 to 262),
  not measured.
  Not supported as a comparison of G with C.
- C over D (2383 to 2390).
  The reason says D "delivers the same protection as C";
  D reads on the three arms (986 to 988),
  C on every pass.
  D is B plus a command;
  the page ranks B above C for C's lockout,
  so by its own logic D belongs next to B.
  Inferred,
  and the stated reason is false;
  the pair does not follow.
- D over F (2391 to 2398).
  The reason says F "brings a false lockout a suspend can cause,
  which D does not".
  The kernel sets the flag itself once `time_maxerror` passes the ceiling (measurement "Set",
  third bullet;
  arithmetic),
  so D reading the bit has the same lockout after a long suspend;
  and F is not "the bit again" where `chrony` lacks `rtcsync` (D2).
  The pair survives only on "F's threshold is unmeasured" (measured rows:
  `maxerror` from 0 to 396285 on healthy readings,
  page 1190 to 1192),
  which the reason does not give.
- F over K (2399 to 2406).
  Unverified on K (whether `chronyc` or `timesync-status` answer in the states that matter,
  2303 to 2314),
  and "F's read ... always answers in the same shape" is contradicted by question four's own premise.
  Not supported.
- K over E (2407 to 2412).
  "K's protection lasts as long as the withhold does" is true of every way that withholds,
  not of K;
  K's behaviour is unread.
  With the unverified set aside K cannot be placed.
  E's weak anchor is measured and sound (measurement 1006 to 1008).
- E over J (2413 to 2417).
  Read from the definitions:
  J prevents nothing,
  E prevents inside its span.
  Value,
  not evidence,
  on whether a withhold with an invented span is worth it.
  Survives.
- J over I (2418 to 2424).
  Read from the definitions (J says it in all three states,
  I only where the mark is set,
  and I costs a `libc` dependency and an `unsafe` call).
  Survives.
- I over A (2425 to 2428).
  Read from the definitions.
  Survives.
- A over H (2429 to 2436).
  H cannot see the reboot state because the kernel sets the clock from the hardware clock at boot (measurement dmesg line 53):
  source read,
  solid.
  "H would stop the cleanup after any `date --set`" is inferred and the page marks it unverified (1318 to 1328);
  the installed `man 1 timedatectl` does say `set-time` "will also update the RTC time accordingly",
  so for that command the inference fails.
  Survives on the first ground alone.

Does the first ranking survive with the unverified set aside?
The top (B) survives on measured states and source.
The bottom (E,
J,
I,
A,
H) survives.
The middle (G,
C,
D,
F,
K) does not:
its reasons are scope differences presented as ways,
a misstatement of D,
a self-contradicting reason for F and an unread K.
The owner is not asked to rank the middle,
and the questions' recommended answers equal first place,
so the middle's weakness does not change the questions but should be repaired or dropped from the page.

### Second workload: D, E, J, I, A, C, B, F, G, H

- D over E (2472 to 2486).
  The "because" clause lists E's advantages (it keeps working unattended,
  the removal is in an accepted state) and then says
  "that is why it ranks below D".
  The only reason to put D first is that E gives up the protection after a span the owner would have to invent;
  that is a value call.
  Inferred.
  The pair needs its reason rewritten.
- E over J (2487 to 2491),
  J over I (2492 to 2496),
  I over A (2497 to 2501):
  as in the first workload.
  Survive.
- A over C (2502 to 2508).
  This is the page's thesis (the next section).
  Measured on one image:
  1200 of 1200 readings on a machine with no time service;
  unmeasured:
  how many machines are in that class,
  which the page admits (2322 to 2327),
  and the class is larger than the page says (D2).
  A value call;
  it survives as one.
- C over B (2509 to 2513).
  Contradicts the page's own criterion at 2540 to 2541:
  "among the lockout ways the order is by how much each adds to the lockout".
  C reads on every pass,
  so its lockout contains B's and adds the passes after a hand step
  (the measurement's state B shows weeks of a set mark with a running service).
  "It needs the marker line C does not" is a storage cost,
  and "covers the cancelled-step case" is,
  by the page's own text,
  a deferral.
  By the page's criterion B comes first.
  Not supported.
- B over F (2514 to 2519).
  "B's bit is the one the measurement read in every state" overstates two services on one image,
  and where `chrony` lacks `rtcsync` F's `maxerror` shows a healthy clock while the bit stays set (D2):
  F would lock out less.
  The pair may flip.
  Not supported.
- F over G (2520 to 2524).
  "On a machine with another time service it can never lift at all" is inferred;
  F is not locked out on `chrony` without `rtcsync`.
  Survives,
  and more strongly than stated.
- G over H (2525 to 2531).
  Read from definitions,
  with H's reboot blindness from source.
  Survives.

Does the second ranking survive with the unverified set aside?
Its top (D,
E) and the A-over-C thesis survive as value calls.
C over B and B over F do not,
and both order a lockout way above another by reasons the page's own criterion rejects.

## The lockout argument tested against what the tool does today

The page's argument (2536 to 2541,
and item 6 at 2502 to 2508):
for the installed tool the leading question is whether the cleanup ever runs again,
so a way that can lock a machine out comes after doing nothing,
which "at least delivers the accepted behaviour".

What the tool does today:

- Every pass removes what is past a bar on the clock it trusts.
  In the three states that can remove things a step made look old.
  The question put to the owner on 2026-11-30 stated the loss in a fault state as "a toolchain download or a rebuild"
  (record 2630 to 2638);
  that is the session's statement of it,
  not the owner's measurement.
- The service exists because a volume had 6.5 MB free (`src/lean_policy.rs:150`),
  so a lockout can fill a disk:
  the weighing is a certain,
  indefinite,
  unbounded loss against a rare,
  bounded one.
- The owner chose "Accept as stated limits" over "Keep counting them" on 2026-12-01,
  which is evidence the owner takes the wrong-removal risk in those states over a stricter rule.
  The record shows the same choice again:
  for the mount record cut between two lines the owner chose "Stated limit (Recommended)" over "Ask a person once",
  whose text the question ranked below the first because it "stops every account's cleanup until a person edits a file"
  (record 5921 to 5938,
  the answer at 5940 to 5965);
  the bar now reads "except the mount-point state,
  the three clock states,
  and this one" (5972 to 5976).
  That is direct support for the page's argument,
  and the page cites none of it;
  the difference is that the state it was decided for is one "nobody could produce" (5936),
  and the clock states are producible and were produced.
- Against it:
  the tool already has one permanent withhold,
  an unreadable clock record (README `:3234-3235`;
  record 5318 to 5326 and the owner's bar at 2650:
  "its read names no wrong removal in any state,
  fault states included").
  That withhold is loud (one line on every pass naming the file) and has a remedy (remove the file after checking the date).
  A pure withhold on the mark (question two's first option) is loud but has no remedy for a person who knows the clock is right,
  and it is common,
  not rare:
  every boot window,
  every machine nothing clears.

So the direction of the argument holds,
but the page does not cite the weights (the question's statement of the loss,
the disk-pressure incident,
the owner's two later choices),
does not weigh the unreadable-record precedent in the argument (it lists it at 1746 to 1749 only as the precedent every repair follows),
overstates "delivers less than doing nothing" (a lockout does prevent the wrong removal the owner's bar counts;
it loses on another axis,
free disk,
that the owner has not ranked against the bar),
and does not know how many machines it would lock out.
The correct statement is that this is a value call for the owner between two losses of different kind,
not a measured result,
and that an exit (a command or a span) exists to avoid choosing.

## Rule YKZ: what else is left out

- `systemd-time-wait-sync.service` and `time-sync.target`.
  This is the mechanism systemd provides for "do not start until the clock is synchronized".
  The page quotes the timesyncd manual's mention of it (1206 to 1208) but never lists it as a way.
  Its own manual says its detection of the kernel's mark is "not reliable" and a fallback;
  it is a system service,
  and I believe a user unit cannot order itself after a system target because a user manager is separate
  (not checked,
  not run).
  A way that waits in `ExecStartPre=` on systemd's own tool (rather than skipping with `ExecCondition=`,
  D5) should be designed to its disqualifier or dismissed with a reason.
- Waiting inside the pass instead of exiting and being restarted every minute.
  A pass that polls the mark until it clears or a deadline passes writes one line,
  not at least six a minute (D16),
  and needs no marker across passes at all.
  Its disqualifier is not obvious;
  the page does not weigh it.
- `/var/lib/systemd/timesync/clock`.
  The page lists only the tmpfs stamp.
  The persistent file's mtime is updated "on each successful NTP synchronization or after each SaveIntervalSec= time interval"
  (installed manual),
  so it is not a sync stamp and is correctly disqualified,
  but the page should say so.
- A clock behind at boot (D4):
  the page's whole frame is a clock set forward.

## Limits typed as numbers (rules LQM and OLR)

Result:
nothing in the page as it stands types a shipped limit without its source,
and four places would break the rule when a round builds them.
What I checked:
every number,
bound,
span and threshold in the page,
and the sources of the constants they would sit beside.

- The span of Way E and of question two's third option.
  The page types none as a proposal;
  "one hour" at 1106 and 2756 is an example,
  and the page says the number has no measured
  anchor and is the owner's (1122 to 1123).
  The rule is met if a round takes the number from an owner decision and cites it beside the value.
  The page's question takes no number,
  so a yes leaves nothing to cite;
  the replacement question below adds the follow-up that asks for it.
- Way G's stamp bound (1212 to 1217;
  "a day" at 1256 is an example).
  Typed nowhere;
  the page calls it a threshold with no measurement.
  How often the stamp is touched is the time service's own limit (its poll interval),
  so under the rule on limits someone else owns
  the bound should be read from that service's configuration,
  not typed as a count of seconds.
  I did not open `timesyncd.conf(5)`;
  this is a pointer and not a finding.
- Way K's "an offset larger than a bound" (1519 to 1520).
  Unnumbered,
  with no measurement and no owner decision behind it.
  The nearest existing limit is `CLOCK_STEP_TOLERANCE_SECONDS` (60,
  `src/lean_policy.rs:65`),
  which the page does not tie it to.
  One more reason K is a candidate and not a weighed way.
- Way F's ceiling (1136 to 1144,
  2393).
  16,000,000 microseconds is the kernel's own constant (`NTP_PHASE_LIMIT`,
  `include/linux/timex.h:140`,
  measurement 225 to 226),
  and systemd types the literal (measurement 268).
  A threshold at the ceiling would type,
  in this crate,
  a limit the kernel owns.
  The bit is the kernel's own comparison against it,
  so reading the bit satisfies the rule where Way F at the ceiling would not.
  That is an argument for the bit over the error bound which the page does not make.
- Everything else is an existing constant with its own citation (the 60 second tolerance and pause,
  the five hour deadline plus
  thirty minutes,
  the seven,
  fourteen and twenty-one day bars) or arithmetic from the kernel's constants and labelled as arithmetic
  (500 microseconds a second,
  8 h 53 min),
  or an unlabelled use already listed under C11.

## Replacement questions

Of the page's four questions,
the first and second are the owner's to decide and I reshape them.
The page's third (an every-pass read) and fourth (a failed read) are not the owner's;
they are adopted and recorded below.
A disclosure decision that the page folds into its first question is separated out (question three),
and the fourth state of D14 is asked as question four.
Each question below is written to be put without the page and without another question's text.

### Question one: in the three states where a cleanup pass has no earlier clock reading, should it remove nothing while the kernel marks the clock as not synchronized?

What a person needs before the options:

`cargo-shadow`'s cleanup pass deletes build folders and other files once an age it reads from the file system passes a bar
(two days for a build unit;
seven days for a tree whose workspace is gone).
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
It was measured on one rented machine (one image,
one kernel,
`chrony` configured with `rtcsync`,
and 11 readings of `systemd-timesyncd`):
set at every boot until a time service syncs (the clear came between 14.64 s and 15.14 s into that boot);
set for the whole ten minutes on a machine with no time service (1200 of 1200 readings);
set by a hand step;
not cleared by putting the clock right by hand;
not set in the 19 seconds after a time service was stopped
(the kernel sets it itself after about nine hours without an update,
which is arithmetic and not measured).
Whether it reads synchronized while the clock is wrong was not measured.
From the source of `chrony` (read,
not measured),
`chrony` without `rtcsync` never clears the mark even while synchronized.
This workstation runs `systemd-timesyncd`;
its `timedatectl` property `NTPSynchronized` read yes in one reading
(that property reads the kernel's error bound,
not the mark,
so the mark itself has not been read here).
These recommendations are for this workstation,
whose time service clears the mark.
On a machine where nothing clears it,
the first option stops the cleanup for good unless you also add a way out when the next question asks.

Options,
best first:

#### Yes: remove nothing while the mark is set, and end that when a time service clears it (Recommended for this workstation)

How it works:
in those three states only,
the pass asks the kernel once whether the clock is marked.
While it is marked,
the pass judges no age and removes nothing in any of its five mechanisms,
prints one line per mechanism and one clock line saying why,
and the next pass,
about a minute later,
asks again.
It ends at the first pass that finds the mark clear,
which then goes on as today.
Stores or changes for good:
no new file;
the pass either keeps one extra line in `lean-clock` saying it withheld,
or removes `lean-clock` while it withholds
(a build round chooses between the two and may not add a file);
a direct `libc` dependency and one `unsafe` call in the crate;
the crate's README and clock page lose the sentence "nothing about the rule changes" for these states.
Gives up:
where nothing ever clears the mark the cleanup never runs:
a machine with no time service (measured),
a machine whose time service is configured so that it never clears it (`chrony` without `rtcsync`,
from its source,
not measured),
and a clock you put right by hand until a service syncs
(measured with no service;
with `chrony` slewing a five-day step the mark stayed set for all twenty minutes measured,
and the two months that step would take to correct is arithmetic);
a time service that was given a wrong time,
or one that slewed a wrong clock,
clears the mark and is not seen (not measured);
every withheld pass prints at least six lines,
so at most about 1,440 passes and at least about 8,640 lines a day for as long as it lasts
(arithmetic from a 60 second pause).
Example:
a machine whose clock came back five days ahead after a reboot runs its first pass;
a build tree whose workspace is gone,
last used three days ago,
would count as eight days idle and be removed;
the pass reads the mark and removes nothing;
after the time service puts the clock right,
the next pass keeps the tree at three days.

#### No: the mark does not stop a pass; leave removal as it is today

How it works:
nothing changes in what a pass removes;
the three states stay stated limits of the bar.
Stores or changes for good:
nothing new;
the clock record as it is written today.
Gives up:
what your 2026-12-01 answer says it gives up:
a clock set forward by days before the tool's first pass,
before a reboot,
or on a machine with no state folder
can make a pass delete things that look old only because of the step,
and no line says so.
Example:
a machine whose clock came back five days ahead after a reboot runs its first pass;
a build tree whose workspace is gone,
last used three days ago,
is removed as eight days idle,
and its next build compiles from scratch.

### Question two, asked only if question one is Yes: what else may end the withhold, besides the mark clearing

What a person needs before the options:

A cleanup pass in the three states where it has no earlier reading of the clock
(the first pass on an account,
the first pass after a reboot,
a machine with no state folder)
may be made to remove nothing while the kernel marks the clock as not synchronized to a time server.
That withhold ends at the first pass that finds the mark clear.
On a machine with no time service the mark never clears (1200 of 1200 readings over ten minutes,
one machine);
on a machine whose time service is configured not to clear it,
the mark never clears either (from `chrony`'s source,
not measured);
and a clock you put right by hand stays marked until a service syncs (measured).
This workstation runs `systemd-timesyncd`,
which clears the mark.
On a machine that nothing clears,
the second and third options below are the only ways to resume the cleanup.
Choose none of the second and third options,
or one,
or both;
if both,
the withhold ends at whichever comes first.

Options,
best first:

#### Nothing else: only the mark clearing (Recommended for this workstation)

How it works:
no command and no span;
the withhold ends only when a pass finds the mark clear.
Stores or changes for good:
nothing.
Gives up:
a machine nothing clears never cleans,
and a person who knows the clock is right has no way to resume the cleanup short of
installing or fixing a time service.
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
Stores or changes for good:
one more file beside `lean-clock`.
Gives up:
a vouch for a wrong clock lets a pass remove on it,
and nothing tells a person who checked a watch from a program that ran the command as the same user;
on a machine with no state folder there is nowhere to keep the file;
a person who never learns the command keeps the cleanup stopped.
That a removal after a vouch is inside the states you accepted is the session's reading of your answer,
not your answer's text;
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
and once a span has passed on that clock,
later passes weigh ages against the clock the machine reports and say so in one line.
Stores or changes for good:
that boot second as one line in `lean-clock`;
on a machine with no state folder there is nowhere to keep it;
the span's length is a number you pick,
and no measurement gives one
(the one long wrong-clock window measured ended when the experimenter changed the time service),
so choosing this option is followed by one more question that asks for the number.
Gives up:
the protection once the span has passed.
That a removal after the span is inside the states you accepted is the session's reading of your answer,
not your answer's text;
say if the bar should count it.
Example:
a machine with no time service and a span of one hour;
a build tree whose workspace is gone,
last used eight days ago,
is kept until the hour has passed and removed at the first pass after it.

### Question three: when a pass in those three states removes on the clock the machine reports, should it say so in a line

What a person needs before the options:

A cleanup pass has no earlier reading of the clock in three states
(the first pass on an account or after `lean-clock` was removed by hand,
the first pass after a reboot,
a machine with no state folder),
and there it trusts the clock the machine reports.
On 2026-12-01 you accepted that "a clock set forward by days before the tool's first pass,
before a reboot,
or on a machine with no
state folder can make a pass delete things that look old only because of the step,
and no line says so".
Whether the pass should refuse to remove while the kernel marks the clock unsynchronized is a separate question;
this one is only whether a pass that does remove in those states says that it trusted the clock.

Options,
best first:

#### Yes: one line in each of the three states, with no kernel read (Recommended)

How it works:
in the first pass on an account,
the first pass after a reboot and a pass with no state folder,
the pass prints one line,
before any removal,
saying it had no earlier reading of the clock and weighed every age against the clock
the machine reports.
It reads no kernel mark and removes exactly as before.
Stores or changes for good:
nothing stored;
the README sentence "and no line says so" is narrowed in all three states.
Gives up:
it prevents no removal.
It is the cheapest change that closes the "no line says so" half of your earlier answer,
and it combines with a Yes to the withhold question:
a pass that does not withhold then says why it trusts the clock.
Example:
a machine whose clock came back five days ahead after a reboot runs its first pass and does not withhold;
a build tree whose workspace is gone,
last used three days ago,
is removed as eight days idle,
and the summary says before the removals that the pass had no earlier reading of the clock and trusted the one the machine reports.

#### Yes, but only where the kernel's mark is set (meaningful only if the withhold question was answered No)

How it works:
the pass asks the kernel once and prints the line only if the mark is set,
which is on the first pass of a boot.
Stores or changes for good:
nothing stored;
a direct `libc` dependency and one `unsafe` call.
Gives up:
it prevents no removal,
and says nothing where the mark is clear and the clock is wrong.
Example:
a machine whose clock came back five days ahead after a reboot runs its first pass and does not withhold;
a build tree whose workspace is gone,
last used three days ago,
is removed as eight days idle,
and the summary says before the removals that the clock was marked unsynchronized.

#### No line

How it works:
nothing changes.
Stores or changes for good:
nothing.
Gives up:
the "no line says so" half of your earlier answer stays as it is.
Example:
a machine whose clock came back five days ahead after a reboot runs its first pass;
a build tree whose workspace is gone,
last used three days ago,
is removed as eight days idle,
and the summary says nothing about the clock.

### Question four: should a step back and then forward between two passes, which no pass can see, count against the bar

What a person needs before the options (read from source,
not run):

`cargo-shadow`'s cleanup pass catches a wall clock set forward by comparing how far the wall clock moved with how far the machine's own
boot clock moved since the last pass.
If the wall clock is set back by days and set forward by the same amount before the next pass,
the two moves cancel inside the sixty second tolerance and the pass sees nothing,
while files written in between carry the earlier time and look days older than they are.
The window is the time between two passes:
a minute plus the pass's own run,
which on this workstation is at least 27 minutes when it has
work to do.
This is not one of the three states you accepted on 2026-12-01,
and it exists in the tool today whatever you answer to the other questions.
Reading the kernel's mark on every pass would only defer the removal,
because those files' times stay wrong until they are written again,
so no change known to this review closes it.
Your bar for turning the cleanup service on is no wrong removal in any state.

Options,
best first:

#### Accept as a stated limit (Recommended)

How it works:
the tool does not change.
The decision record names the state,
and the README and the clock page say you accepted it,
as they do for the mount-point state and the three clock states;
the bar then reads "no wrong removal in any state,
except the mount-point state,
the three clock states,
the cut mount record,
and this one".
Stores or changes for good:
that section and those sentences.
Gives up:
files written in the minutes between a step back and a step forward can be removed as older than they are,
and no line says so.
Example:
someone sets the clock back five days at 10:00 and forward five days at 10:03;
a build tree whose workspace is gone is built at 10:01 and stamped five days early;
no pass sees a step;
three days later it is weighed as eight days idle,
is removed,
and its next build compiles from scratch.

#### Keep counting it

How it works:
the bar keeps counting any removal in that state,
and nothing changes in the tool.
Stores or changes for good:
nothing.
Gives up:
no release can pass the bar for as long as no way to close the state is found,
as the 2026-12-01 question said of the three clock states.
Example:
a read that builds the tree above and sees it removed names a wrong removal in a state the bar counts,
and that release fails the bar.

### Not put to the owner, and why

- Whether the mark should also be read on passes that do have an earlier reading (the page's question three):
  its only gain is a deferral and its cost is a larger lockout,
  so the facts decide it.
  Adopt No,
  record it with the veto open,
  and record the fourth state of question four beside it.
- What a failed read means (the page's question four):
  the project's rule for an unreadable clock record already says withhold and say so;
  the premise that a container's default filter refuses the call is refuted by three default profiles.
  Adopt,
  record,
  say plainly that a refused call has no remedy where the unreadable-record rule has one,
  and let a round return if it finds a real refusing environment.
- Which repair keeps the withhold across passes:
  a build detail with the sign trace of D4 deciding between Repair 1 and Repair 2.
  Not the owner's.

## What I did not check

- The measured states themselves:
  only the measurement page's own numbers,
  not the raw logs (they are not in the repository).
- Whether a user unit can order itself after a system target (not run).
- `systemd` `timesyncd-manager.c` and `time-wait-sync.c`:
  the measurement's reading of `timesyncd` at `v259` is taken as quoted.
- `timedated.c` at `v262.2`:
  only through the measurement page.
- Whether `pinned_by` over the base is cheap (D16).
- The README at `main`:
  I read it at the pinned tree;
  `main`'s README is 111 lines longer.
- The behaviour of `chronyc` and `timedatectl timesync-status` (the page lists them as unread and so do I).
- `timesyncd.conf(5)` for the poll bounds named under the limits section.
- The decision record around lines 5900 to 5990 I read after the first draft and folded in (D18,
  the lockout section).
  Of the other `doc/decision/` files with a `clock` hit,
  I read only the matching lines:
  they are translation-repair timing figures and one about a lock file (`proper-lockfile-removal.md:596`),
  none about this tool's clock.
  `doc/planning/lean-build-dirs.md:1318-1321` says a persisted reference "is the owner's decision and is not built";
  it predates the clock record and I did not read further.
- The scratch copies of upstream files under
  `/home/user/temp/agent/second-gate-read-of-the-cargo-shadow-clock-flag-proposal-2026-12-01/` are scratch,
  outside `keep/`,
  and re-fetchable at the refs named in "What I read".
- Line width:
  the file wraps at semantic boundaries,
  but some lines run past 120 characters;
  it is a scratch review,
  not a repository file.
