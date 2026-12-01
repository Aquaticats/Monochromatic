# The questions file's picks at lines 2120 to 2607, checked against their records

Status:
unapproved and non-final.
Written by a round of 2026-11-30 that was told to check ten headings of
`doc/handover/questions-for-the-owner.md` and to write a brief wherever a pick follows and leaves work.
The owner declares completion.

Against `main` at `86db907e4b`,
whose commit time is 2026-11-30T06:44:31-05:00,
merged again into this branch before the last check,
with every line number read in this worktree's tree.

## What this round was asked to decide, and what it found

The first sorting of the questions file
(`/home/user/temp/agent/questions-for-the-owner-triaged-2026-11-30/keep/ready-to-ask.md`,
unapproved and not final,
scratch that expires) classes ten headings in this range as kind 4,
the headings "whose options differ only in cost,
or whose answer a recorded decision or rule fixes",
so that the pick may be adopted with the veto open and its work started.
That claim does not hold for any of the ten.

Nine of the ten state the choice is still open,
in the entry's own words or in the page it names,
and the tenth (the published surface,
line 2520) says the decision was never taken.
Each heading's section below quotes the sentence that says so.
Where the entry's page gives a ranking,
the ranking's own reasoning is a trade between what the options deliver,
so no ranking settles the answer.

The work therefore starts nowhere,
and this round writes no brief.
Eleven questions are written out,
one per separable decision,
each in the form the coordinating session asks:
header,
one paragraph,
options with a mechanism,
and the ranking with the reason for every adjacent pair.

What the records do decide,
and what this changed in the written-out questions:

- The wrapper's wait for a step the kernel holds is never silent
  (`package/git-policy/cli/SPEC.md:13000`),
  so the proposal's option B,
  silence,
  is not offered for line 2120.
- The repository's TypeScript skill already says
  "Await or stop background work before finishing a test" (`.agents/skills/testing-practices/SKILL.md:428`),
  so the children half of line 2265 is stated once and the question is what the package's guide says.
- The machine rule that agent work is counted in one slice
  (`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md:66` to `:72`)
  is why the third option at line 2188 ranks last,
  and it is named there as the reason.

## The ten headings at a glance

- Line 2120,
  what the waiting notice says after a step's bound has come:
  does not follow.
  One question,
  `Stop notice`.
- Line 2129,
  what a push does when its step's watch cannot start:
  does not follow.
  Two questions,
  `Watch start` and `Holder scan`.
- Line 2188,
  which slice a TypeScript check's scope is counted in:
  does not follow.
  One question,
  `Check slice`.
- Line 2220,
  whether a check that passed while held at its quota says so:
  does not follow.
  One question,
  `Slow pass`.
- Line 2240,
  one set of bounds for every check or one per check:
  does not follow.
  One question,
  `Check bounds`.
- Line 2265,
  whether the package guide's rule on a test's children binds its TypeScript tests:
  does not follow.
  One question,
  `Guide scope`.
- Line 2294,
  whether the repository link's messages name this machine's drive:
  does not follow.
  One question,
  `Drive names`,
  whose third part waits on a package outside the five.
- Line 2520,
  whether the wrapper crate's published functions should be narrowed:
  does not follow.
  One question,
  `Published fn`.
- Line 2561,
  a run that leaves a kept journal says nothing about it:
  does not follow.
  One question,
  `Kept journal`.
- Line 2607,
  a dry run settles a kept journal before it looks:
  does not follow.
  One question,
  `Dry run`.

No heading in this range is outside the five packages outright,
and none needs a rented machine,
ends a process,
touches a ZFS dataset or snapshot,
or changes this machine outside the repository.

## 2120 What the waiting notice says after a step's bound has come

Verdict:
does not follow.
One question is written out,
under the heading `Stop notice`.

The first sorting's line:
"say the stop was sent and the command still waits for the kernel (option A)",
resting on the ranking the page gives.

What the entry records (`doc/handover/questions-for-the-owner.md:2120` to `:2128`):
issue 6589's round found the notice promising a stop in the future tense after the stop was sent,
while a child in an uninterruptible wait held the step,
a `gpg` that held one 31.9 s under load.
That figure is the entry's own (`:2124`),
and the page's account of the same gate run carries the log it was read from;
checked at the page's "What was read".

The page the entry names,
`doc/planning/cli-git-notice-of-a-stopped-step-keeps-promising-a-stop.md`,
read whole today,
says at line 8:
"and the owner has not chosen anything about it."
It also lists,
under "What this proposal does not decide",
the exact words of any line and which of the two threads says the last thing about the wait.

What the wrapper's own record decides,
in `package/git-policy/cli/SPEC.md:12994` to `:13000`:
"The owner chose it (2026-11-10,
"Keep waiting and say so") over leaving after a bound and failing the commit,
and the wait says once and again,
for as long as it lasts,
that the stop was sent and the kernel has not released the step,
so the wait is never silent".
So silence after the bound is answered,
and so is a stop that ends the wait.

A reading that would make this heading a pick,
and why this round did not take it:
those sentences can be read as fixing the words of every continuing line too,
in which case the recurring line must say the stop was sent and the kernel holds the step,
which is option A,
and nothing would be left to ask.
Against that reading stands the same record's other sentence,
at `SPEC.md:12438` to `:12441`:
"the wait that owns the step says that line and not the notice's thread,
which a process at its thread limit never started,
and it says that line once:
a person who met the same sentence three times in one failed commit read nothing new the second time".
That fixes the held news as said once,
by the wait,
and it is what the code does
(`src/native/process/wait_after_the_stop_saying_the_kernel_holds_it.rs:11` to `:25`).
The page's own split says the same:
its section "What is not in question" is headed by the words "The wait.",
and the notice's line is the defect it raises,
while its status lines say the owner has not chosen.
So the record decides that the command is never silent and that the held news is said once,
and leaves open what the recurring line says,
which is the question below.
A coordinating session that reads `SPEC.md:12994` to `:13000` as fixing the recurring words may adopt A with the veto
open instead;
the work is the words of `notice_line`,
its branch,
and its controls in the crate named in this section.

What `main` writes today:
`src/native/commit/scratch_step_notice_line.rs:85` to `:88`
prints `it is stopped if it lasts {} seconds in all.` on every repeat,
with no branch on the bound,
on the cadence of `DEFAULT_NOTICE_INTERVAL`,
ten seconds (`src/native/push/wait_progress.rs:50`).
The held line is said once,
by the wait,
and its own doc says why
(`src/native/process/wait_after_the_stop_saying_the_kernel_holds_it.rs:11` to `:17`).

Records searched:
`doc/decision/` for `notice`,
`uninterruptible`,
`keep waiting`,
`still waiting`,
`future tense` and `promis`,
and both owner-answer files of 2026-11-28 and 2026-11-29 for the same words.
Nothing there decides what the periodic line says.

### Question: Stop notice

Question text:
When a `git commit` the wrapper runs has a step the kernel will not let go,
the wrapper sends the step a `SIGKILL` at its ceiling and then keeps waiting for the kernel,
which is the owner's answer of 2026-11-10,
"Keep waiting and say so".
Two threads write about that one wait:
the notice thread,
which repeats its line every ten seconds while the step runs
(checked:
`package/git-policy/cli/src/native/push/wait_progress.rs:50`),
and the wait itself,
which owns the step and prints once that the stop was sent and the kernel has not released it.
On 2026-11-27 a gate run stopped the step at 1306 ms against a bound of 1200 ms,
and the notice's line then said `it is stopped if it lasts 1 seconds in all` at 10,
20,
30 and 40 seconds,
the last of them 38.7 seconds after the stop it promised
(checked:
`doc/planning/cli-git-notice-of-a-stopped-step-keeps-promising-a-stop.md`,
its "What was read" and "What is wrong").
The same shape was reproduced the same day with a control's own plant and no host load (checked,
same page).
What should the notice's line say once the bound has come?
Ranking (the page's):
say the stop happened > change the tense everywhere > change nothing.
Saying the stop happened keeps one line per interval through the longest wait this command has
and makes it true,
at the price of a second clock and a case in its controls;
changing the tense everywhere removes the promise without a branch,
but at 40 seconds it still names a stop that did not end the step;
changing nothing leaves two lines of one terminal contradicting each other.
The page's second option,
the notice's thread saying nothing more after the bound,
is not offered:
the project's record answers it,
"so the wait is never silent".

Options:

1. Label:
   Say the stop happened (Recommended).
   How:
   once the shared decision says the ceiling stood aside and the bound has come,
   the ordinary line names the stop instead of promising it:
   `it was stopped at N seconds in all, and this commit waits for the kernel to let it go`.
   Changes for good:
   the words of one line and a case in `notice_line` and its controls.
   Gives up:
   the notice's thread then decides the bound has come from its own clock,
   which counts from the first look that found the step and can differ by one look from the wait's own start,
   and two threads describe one wait.
   Example:
   at 40 seconds a person reads that the stop came at 1 second and that the commit is waiting for the kernel,
   two lines under the wait's own line saying the same thing.
2. Label:
   Change the tense everywhere.
   How:
   every line says `it is stopped at N seconds in all`,
   before and after the bound,
   with no branch.
   Changes for good:
   one wording,
   and the hedge `if it lasts` goes.
   Gives up:
   at 40 seconds a person still reads `it is stopped at 1 seconds in all`,
   which names a stop that did not end the step,
   so the contradiction moves rather than goes.
   Example:
   the same failed commit prints `it is stopped at 1 seconds in all` beside `40 seconds so far`.
3. Label:
   Change nothing.
   How:
   unchanged.
   Changes for good:
   nothing,
   and the promise was kept,
   because the stop was sent at that bound.
   Gives up:
   the ordinary line's hint to check `ps` is said about a step that was already signalled,
   and a person cannot tell whether the command is still waiting or the terminal is done.
   Example:
   the 2026-11-27 gate log as it stood.

For the session:
the exact words of any line and which of the two threads says the last thing about the wait stay open
whichever option is taken (`doc/planning/cli-git-notice-of-a-stopped-step-keeps-promising-a-stop.md`,
"What this proposal does not decide").

Source:
handover entry at line 2120 and
`doc/planning/cli-git-notice-of-a-stopped-step-keeps-promising-a-stop.md` (read whole today).

## 2129 What a push does when its step's watch cannot start

Verdict:
does not follow.
Two separable decisions,
and two questions:
`Watch start` for the watch's own answer and `Holder scan` for the scan that names a holder.

The first sorting's line:
"wait,
bounded,
for a runtime that is coming (A1);
move the scan off the answer's path (B1)".

What the entry records (`doc/handover/questions-for-the-owner.md:2129` to `:2142`):
a watch whose runtime is late reads as a refused thread,
and the answer waits for a scan that names a leftover program.
The page gives `A1 > A2 > A3` for the watch and `B1 > B3 > B2` for the scan.

The page the entry names,
`doc/planning/git-policy-cli-a-step-whose-watch-cannot-start.md`,
read whole today,
says at line 7:
"and no decision record follows from it until the owner answers."
It ends with "Open questions for the owner":
whether a push's first step deserves the extra second A1 costs,
and whether the sentence naming the holder may move off the answer's path.
The page also records that the late-build state was not produced on this host during that round.

What `main` does today:
`src/native/push/child_watch.rs:227` asks `crate::lazy_runtime::tasks_can_run()` once,
and `src/native/push/child_watch_step_bounds_and_errors.rs:68` words every refusal as
"the system refused a thread for it".
A worker that is coming is a state the crate already has
(`src/native/foundation/lazy_runtime.rs:470`,
`spawn_on_runtime_within`,
and `:238`,
`a_build_is_coming`),
and `BUILD_DEADLINE` is one second (`src/native/foundation/the_build_of_the_process_runtime.rs:49`).
So the truth in the words,
and the wait,
are both open.

Records searched:
`doc/decision/` for `watch`,
`watcher`,
`thread`,
`6590`,
`lazy`,
`refused` and `scan`,
and both owner-answer files of 2026-11-28 and 2026-11-29 for the same words.
Nothing there decides either half.

### Question: Watch start

Question text:
A push's steps are watched:
a watcher task announces the wait and ends a step that shows no sign of work for its quiet window.
Before it starts that task,
`ChildWatch` asks one question,
`tasks_can_run()`,
and answers no in four states
(checked:
`package/git-policy/cli/src/native/foundation/lazy_runtime.rs`,
`the_worker_answers`).
Only two of them are a refusal:
the multi-thread build failed,
or the plan left no room for a thread.
A third is a build that outlasted its one-second `BUILD_DEADLINE` and is kept for the work it was built for,
where a worker arrives a moment later (checked:
`the_build_of_the_process_runtime.rs:49` for the deadline,
and the page's "What is wrong with it").
In that state a person's push on a slow machine is told "the system refused a thread for it",
loses the watch,
and has its first steps ended at their ceiling instead of being announced
(checked:
`child_watch.rs:227` and `child_watch_step_bounds_and_errors.rs:68`).
The state was not produced on this host during the round that found it,
and a control of it needs the test-only variable `CLI_GIT_TEST_ONLY_RUNTIME_BUILD_MILLIS`,
which is a stand-in for the slow machine
(checked:
`the_build_of_the_process_runtime.rs:95`).
What should a push do when its watch cannot start?
Ranking (the page's):
wait bounded for a build that is coming > give up at once but word the state from it >
leave the watch and record the state.
Waiting keeps the promise the watch makes and tells the person the truth,
at the price of up to one more second before a step is treated as unwatched;
wording it truthfully at once adds no wait but leaves the first steps unannounced and ended at their ceilings;
recording the state keeps a sentence that names a refusal that did not happen.

Options:

1. Label:
   Wait,
   bounded,
   for it (Recommended).
   How:
   `ChildWatch` asks for its task through `spawn_on_runtime_within` with the watch's own bound,
   one more `BUILD_DEADLINE` or the step's remaining quiet window,
   whichever is shorter,
   and the sentence is worded from the flavor rather than assuming a refusal.
   Changes for good:
   the watch's start path,
   and the wording of the line a person reads.
   Gives up:
   up to one more second before a step whose watch cannot start is treated as unwatched,
   and a control that can only be produced with a stand-in for a slow machine.
   Example:
   a push on a busy host still announces its first step,
   and the line says the build was still coming rather
   than that a thread was refused.
2. Label:
   Give up,
   but say why.
   How:
   the watch keeps asking once,
   and the line takes the flavor and the two answers about a worker,
   so it says a refusal where one happened and a late build where one is coming.
   Changes for good:
   words plus one argument.
   Gives up:
   the first steps of a push on a slow machine still run unannounced and are ended at their ceilings.
   Example:
   the same push prints that the build was late and that the step will be ended at its ceiling,
   with no wait added.
3. Label:
   Leave it,
   and record it.
   How:
   unchanged,
   with a note in `child_watch.rs` and `SPEC.md` that a build outlasting its deadline costs
   the first steps their watch.
   Changes for good:
   two documents and no behaviour.
   Gives up:
   the wrapper still tells a person that a thread was refused when none was,
   and the push still pays a ceiling ending for a late build.
   Example:
   the same push prints the refusal line about a machine that refused nothing.

For the session:
the page's own open question,
whether a push's first step deserves the extra second,
is exactly this choice.

Source:
handover entry at line 2129 and `doc/planning/git-policy-cli-a-step-whose-watch-cannot-start.md` (read whole today).

### Question: Holder scan

Question text:
When a program a step started still holds the step's output open,
the wrapper answers only after a drain of one second
and then a scan of this host's process table that names the program (`OUTPUT_DRAIN_AFTER_EXIT` and
`PROCESS_SCAN_CEILING`,
checked in `package/git-policy/cli/src/native/process/step_output_held_open_by_a_program_the_step_started.rs:37`
and `src/native/process/process_use_targets_and_answers.rs:36`).
The scan is bounded at two seconds,
the smallest whole number of seconds at least five times the longest walk measured on 2026-11-07 (313,
360 and 398 ms,
over 1,000 processes and 54,500 descriptors,
at a load average of 37 to 52:
checked in the same file),
and one descriptor read inside it cannot be interrupted,
so a loaded host can overrun the bound (checked:
the same file's doc).
The scan delays the answer only to fill in the sentence that names the holder,
and on 2026-11-27 a control's own
three-second window failed under load for that reason (the page's "The answer waits for a scan that names a leftover
program").
Should the sentence about the holder be said after the answer instead?
Ranking (the page's):
say it after the answer > keep the answer as it is > keep the scan and bound it tighter.
Moving it off takes work nothing bounds off the answer's path,
and gives up a sentence that always arrives;
keeping the answer honest leaves the wait;
a tighter bound names fewer holders exactly where the sentence is most useful.

Options:

1. Label:
   Say it after the answer (Recommended).
   How:
   the answer returns at the drain's end,
   and the sentence naming the program that holds the stream is said by the diagnostic queue once the scan answers.
   Changes for good:
   a line whose arrival is no longer tied to the answer,
   and a control that has to rest on the drain's bound instead of on the count in the answer.
   Gives up:
   the sentence can arrive after the answer,
   or not at all where the process ends first.
   Example:
   a push's final line comes back at once and the line naming the leftover `cat` follows a moment later,
   or never,
   if the `cat` ended in between.
2. Label:
   Keep the answer as is.
   How:
   unchanged.
   Changes for good:
   nothing.
   Gives up:
   the answer keeps waiting on the process table for up to two seconds and one uninterruptible read.
   Example:
   the same push waits up to three seconds before its last line,
   on a host whose table is being walked by other sessions.
3. Label:
   Keep it,
   bound tighter.
   How:
   a second scan bound for this one caller,
   smaller than the shared two seconds.
   Changes for good:
   a second constant,
   and its own measurement beside it.
   Gives up:
   a tighter bound names fewer holders on a loaded host,
   which is where the sentence is most useful.
   Example:
   the answer comes back in under a second and names the holder only when the walk was quick.

For the session:
this is separable from the watch's answer,
and the page says so:
the watch's choice changes what a person sees at the start of a push,
and this one what they wait for at its end.

Source:
handover entry at line 2129 and `doc/planning/git-policy-cli-a-step-whose-watch-cannot-start.md` (read whole today).

## 2188 Which slice a TypeScript check's scope is counted in (issue 6605)

Verdict:
does not follow.
One question is written out,
under the heading `Check slice`.

The first sorting's line:
"the scope takes its caller's slice (B)".

What the entry records (`doc/handover/questions-for-the-owner.md:2188` to `:2219`):
`native:ts-checks` starts each check in a scope of its own with caps its round measured (merged as `71d9ce980d`),
the scope sits in systemd's default slice,
`app.slice`,
which is where the readings were taken,
and a round starts the check from inside `agent-work.slice`,
so the check's own scope leaves that slice.
The entry's ranking is `B > A > C`,
and its reasons are about who is counted:
a person's own run in a terminal.

What `main` holds today:
`package/git-policy/cli/bin/native-check-scope-accounting.ts:48` names the slice as a constant,
`'app.slice'`,
and the same value builds the control-group path this reader reads (`:80` to `:105`).
The scope's arguments name it too (`bin/native-capped-scope-command.ts`,
`scopeArguments`).
There is no option that names another slice.

What the machine's record decides,
and only partly:
`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md:66` to `:72` says every `systemd-run --user`
carries `--slice=agent-work.slice`,
"that slice is where agent work on this machine is counted in one place,
and a scope without it lands in `app.slice`,
outside the count",
and `doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md:1796` to `:1800` records
that `agent-work.slice` now holds every round,
gate and agent scope,
"so agent work is counted in one place".
That rules out leaving a round's checks in `app.slice`.
It does not decide whether a person's own run is counted as agent work,
which is what separates the first two options.

Records searched:
`doc/decision/` for `6605`,
`ts-checks`,
`systemd-run`,
`slice`,
`TasksMax`,
`quota` and `app.slice`.
Nothing there decides it.

### Question: Check slice

Question text:
`mise run //package/git-policy/cli:native:ts-checks` runs a change's TypeScript checks,
one task per check,
all at once,
each in a transient systemd user scope of its own,
with caps measured on 2026-11-27:
800% of one CPU,
4 GiB,
1,024 tasks and disk weight 1 (checked:
`package/git-policy/cli/bin/native-capped-scope-command.ts:105` to `:110`).
Each scope names its slice,
and today the name is `app.slice`,
which is where those readings were taken
(checked:
`bin/native-check-scope-accounting.ts:48`).
A round starts the command from inside `agent-work.slice`,
the slice agent work on this machine is counted in
(checked:
`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md:66` to `:72`),
and each check's scope then leaves that slice,
so a round's checks are counted outside it.
Which slice should a check's scope be counted in?
Ranking (the entry's):
take the caller's slice > always `agent-work.slice` > keep `app.slice`.
Taking the caller's slice counts a round's checks with the round and leaves a person's own run out of the agents'
count,
at the price of one more thing the runner reads at its start;
always `agent-work.slice` counts a round's checks too but counts a person's run as agent work;
keeping `app.slice` leaves a round's checks outside the slice the machine's limits for agents are set on,
which is what the recorded accounting rule forbids.

Options:

1. Label:
   Take the caller's slice (Recommended).
   How:
   the runner reads the slice its own process stands in,
   and every check's scope names that slice;
   the control-group path the counters are read from is built from the same value.
   Changes for good:
   the slice becomes a value read at each start rather than a constant,
   in the scope's arguments and in the path its counters are read from.
   Gives up:
   the caps' readings were taken in `app.slice`,
   so a run under another slice's own limits is not the run those numbers describe.
   Example:
   a round's sixteen checks land under `agent-work.slice` with the round's own limits,
   and a person typing the same task at a terminal lands wherever their shell is.
2. Label:
   Always agent-work.slice.
   How:
   every check's scope is started in `agent-work.slice`,
   whoever started it.
   Changes for good:
   one constant,
   and nothing read at a start.
   Gives up:
   a person's own run is then counted as agent work,
   so the slice's accounting holds work no agent asked for.
   Example:
   a person runs the task by hand and their checks are counted with every round's,
   which is what the slice's limits and the machine's memory accounting then see.
3. Label:
   Keep app.slice.
   How:
   unchanged,
   with the readings standing as measured.
   Changes for good:
   nothing.
   Gives up:
   a round's checks stay outside the slice the machine's limits for agents are set on,
   against the rule that agent work is counted in one place,
   so the option is only coherent where a repository's checks are never a round's.
   Example:
   a round's sixteen checks run uncounted while the slice the machine caps says the round is idle.

For the session:
no record decides it,
and the entry already concedes that the third option contradicts the machine's accounting rule.

Source:
handover entry at line 2188 and `package/git-policy/cli/bin/native-capped-scope-command.ts` and
`bin/native-check-scope-accounting.ts` (read today).

## 2220 Whether a check that passed while held at its quota says so (issue 6605)

Verdict:
does not follow.
One question is written out,
under the heading `Slow pass`.

The first sorting's line:
"a passed check at its quota says so (A)".

What the entry records (`doc/handover/questions-for-the-owner.md:2220` to `:2239`):
the runner prints the scope's counters only for a check that did not pass,
because its sentence is that a bound and not a test failed.

What `main` does today,
and says of itself:
`package/git-policy/cli/bin/native-check-scope-bound-lines.ts:11` to `:12` says being held at the CPU quota
"is reported only for a check that did not pass,
because a check that passed was slowed and not failed,
and this line exists to tell a bound from a failing test",
and `package/git-policy/cli/README.md:8627` to `:8634` says the same.
The counters are read every 50 ms whatever the check's status (`README.md:8636`),
so the figures for a passed check already exist and are thrown away.

Records searched:
`doc/decision/` for `6605`,
`bound`,
`quota`,
`throttl` and `TasksMax`.
Nothing there decides it.

### Question: Slow pass

Question text:
The runner reads each check's scope counters every 50 ms while the check runs
(checked:
`package/git-policy/cli/README.md:8636`),
and prints a line about a bound only beside a result it explains:
a refused fork and a memory kill whatever the status,
and a CPU quota a check's tasks waited more than twice as long
for as they ran only for a check that did not pass
(checked:
`bin/native-check-scope-bound-lines.ts:11` to `:12` and `README.md:8627` to `:8634`).
A check that passed while held at its quota therefore prints its status alone.
At the 200% quota every earlier run carried,
the same round measured this package's unit suite at 2.66 to 2.79 times the wall time of its 800% runs,
37.81,
39.06 and 38.27 s against 14.23,
14.46 and 13.72 s,
on 2026-11-27 (checked:
`bin/native-capped-scope-command.ts`,
the doc of `defaultCheckScopeCaps`).
Should a pass that was held at its quota say so?
Ranking (the entry's):
one line for a passed check too > as now.
The line makes a slow pass explain itself,
and the entry says most runs on a busy host print it;
nothing more leaves a pass that took several times as long saying nothing about why.
The line's own threshold is twice as long waiting as running
(checked:
`bin/native-check-scope-bound-lines.ts:30` to `:38`),
so a pass under that ratio still prints nothing.

Options:

1. Label:
   Print a pass's line (Recommended).
   How:
   the same throttle line,
   naming the share of periods the check was held,
   printed under a passed check's status;
   the refused fork and the memory kill keep their rule.
   Changes for good:
   one branch in the line builder and its controls,
   and the rule that the line explains only a failure.
   Gives up:
   a line on most runs of a busy host,
   in logs a person reads.
   Example:
   a pass at 200% whose tasks waited 9.1 times as long for the quota as they ran prints that ratio,
   where today it prints `ok` alone (9.1 is one of the two ratios the line's own doc measured at 200% on 2026-11-27,
   `bin/native-check-scope-bound-lines.ts:30` to `:38`).
2. Label:
   As now.
   How:
   unchanged;
   a pass prints its status alone.
   Changes for good:
   nothing.
   Gives up:
   a pass several times slower than its own record says nothing about why,
   and the counters read for it are thrown away.
   Example:
   the same 39 s pass prints `ok` and nothing else.

For the session:
no record decides it;
the entry's own reasoning is the trade above.

Source:
handover entry at line 2220 and `package/git-policy/cli/bin/native-check-scope-bound-lines.ts` (read today).

## 2240 One set of bounds for every check, or one per check (issue 6605)

Verdict:
does not follow.
One question is written out,
under the heading `Check bounds`.

The first sorting's line:
"one set of bounds (A),
since the defect on record is a bound set too low
and no check has run away".

What the entry records (`doc/handover/questions-for-the-owner.md:2240` to `:2264`):
one set serves every check,
1,024 tasks,
4 GiB and 800% of one CPU,
sized for the unit suite,
and `lint:types` peaks at 39 tasks.
Its ranking is `A > B`,
with the defect on record a bound set too low and no check yet run away.

What `main` holds today:
`package/git-policy/cli/bin/native-capped-scope-command.ts:105` to `:110` is one set for every check,
with the readings of 2026-11-27 beside it:
the unit suite peaked at 434 to 463 tasks and 1,820.6 to 2,218.8 MiB,
`lint:types` at 33 to 39 tasks and 401.4 to 416.7 MiB,
`lint:oxlint` at 62 to 89 tasks and 810.3 to 1,016.0 MiB,
and `README.md:8609` records the defect:
the task bound was 400,
below the suite's peak,
and a loaded host turned it into six test failures (issue 6605).
`AGENTS.md` rule `LQM` asks a shipped limit to cite a measurement or the owner's decision beside its value,
and the one set does.

Records searched:
`doc/decision/` for `6605`,
`TasksMax`,
`bound`,
`quota` and `cap`.
Nothing there decides it.

### Question: Check bounds

Question text:
Every TypeScript check runs in a scope carrying one set of caps,
sized on 2026-11-27 from the checks' own control groups:
1,024 tasks,
4 GiB,
800% of one CPU and disk weight 1
(checked:
`package/git-policy/cli/bin/native-capped-scope-command.ts:105` to `:110`).
The largest check,
this package's unit suite,
peaked at 434 to 463 tasks and 1,820.6 to 2,218.8 MiB;
`lint:types` peaked at 33 to 39 tasks and 401.4 to 416.7 MiB;
`lint:oxlint` at 62 to 89 tasks and 810.3 to 1,016.0 MiB
(checked:
the doc of `defaultCheckScopeCaps`,
measured 2026-11-27).
The one set is issue 6605's fix:
the task bound had been 400,
below the suite's peak,
and a loaded host turned it into six test failures (checked:
`README.md:8609`).
Should every check carry the one set,
or its own measurement?
Ranking (the entry's):
one set > one per check.
One set leaves one measurement to keep and catches a runaway in a small check only at the large check's bound;
bounds per check catch a runaway near the check's own need,
but every bound is one more that a grown check can meet,
which is the shape issue 6605 was.

Options:

1. Label:
   One set for every check (Recommended).
   How:
   as now,
   one set of caps for every check,
   with `--unit-tasks-max`,
   `--unit-memory-max`,
   `--unit-cpu-quota` and `--unit-io-weight` to override it.
   Changes for good:
   nothing.
   Gives up:
   a runaway in a small check is caught only at the large check's bound.
   Example:
   `lint:types`,
   which peaks at 39 tasks,
   is allowed 1,024 before its scope reports a refused fork.
2. Label:
   Bounds per check.
   How:
   each check carries caps from a measurement of that check,
   and a grown check moves its own numbers.
   Changes for good:
   a table of caps per task and a rule for a task that has no reading yet.
   Gives up:
   every bound is one more that a grown check can meet,
   so a test added tomorrow that forks more than its
   check was measured at fails against a bound nobody expected to move.
   Example:
   `lint:types` gets 86 tasks and 771 MiB,
   the same margins the one set took (2.2 times its own highest 39 tasks is 85.8,
   and 1.85 times its own highest 416.7 MiB is 770.9,
   both rounded up),
   and a test added tomorrow that
   forks more than its check was measured at fails where the one set would have allowed it.

For the session:
no record decides it;
the entry's own reasoning is the trade above.

Source:
handover entry at line 2240 and `package/git-policy/cli/bin/native-capped-scope-command.ts` (read today).

## 2265 Whether the package guide's rule on a test's children binds its TypeScript tests (issues 6596 and 6608)

Verdict:
does not follow.
One question is written out,
under the heading `Guide scope`.

The first sorting's line:
"the guide's sections on children and waits bind the package's TypeScript tests too (A)".

What the entry records (`doc/handover/questions-for-the-owner.md:2265` to `:2293`):
the guide states the rule for the Rust crate,
two defects of that class were found in the package's TypeScript tests on 2026-11-27 (issue 6596,
merged as `a7dff54ebc`;
issue 6608,
whose round runs and was told the question is open),
and the entry ranks A > B.

What the guide says of itself,
read today (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`):
line 3 says "Every agent round that writes code or tests in `package/git-policy/cli` reads this file whole before its
first edit",
and lines 14 to 23 say the guide adds to the repository's skill for writing code in a language other than
TypeScript and that "What follows is what that skill does not cover:
how this crate's tests and children behave."
The sections themselves say "a test" and "a control" without narrowing to Rust (`:551`,
`:729`),
which is why the two readings both have a footing.
No sentence of the guide says which of the two readings is meant.

What the repository already decides,
for the children half:
`.agents/skills/testing-practices/SKILL.md:428` says "Await or stop background work before finishing a test",
so a TypeScript test that leaves a child running already breaks a repo-wide rule.
What is open is the waits half and where the rule is written down for this package.

Both issues are closed:
6596 by the merge `a7dff54ebc`,
and 6608 on 2026-11-27T17:14:33Z,
reason `COMPLETED` (checked today with `gh issue view 6596` and `gh issue view 6608`).

Records searched:
`doc/decision/` for `6596`,
`6608`,
`guide`,
`TypeScript`,
`child` and `wait`.
Nothing there decides it.

### Question: Guide scope

Question text:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md` is the package's guide to its code and tests.
Its opening says every agent round that writes code or tests in the package reads it whole before its first
edit (checked:
`:3`),
and then says it adds to the repository's skill for languages other than TypeScript and covers
"how this crate's tests and children behave" (checked:
`:14` to `:23`),
which reads as the Rust crate's.
Its sections on children and waits say "a test" without narrowing them (checked:
`:551`,
`:729`).
Two defects of exactly that class were found in the package's TypeScript tests on 2026-11-27:
issue 6596,
a scratch-root removal test that failed under load and did not own the process it names,
merged as `a7dff54ebc`,
and the item 6608,
two tests that gave a child a fixed 1.5 s to start and failed at a 200% quota,
closed the same day
(checked with `gh issue view` on both).
The repository's TypeScript skill already says "Await or stop background work before finishing a test" (checked:
`.agents/skills/testing-practices/SKILL.md:428`),
so the children half is a rule already;
what is missing is where the package states it and what it says of waits.
Should the guide say its sections on children and waits bind the package's TypeScript tests too?
Ranking (the entry's):
say they bind both > keep the guide the Rust crate's.
Saying so gives a rule a brief can cite and a read that finds the rest,
at the price of one round's sweep over test files that meets every other round at merge;
keeping the guide the crate's leaves each TypeScript defect to be found by a red run,
as these two were.

Options:

1. Label:
   Say they bind both (Recommended).
   How:
   one sentence in the guide's opening and in each of its two sections says the section binds the
   package's Rust and TypeScript tests,
   and one round reads the package's TypeScript tests against those two sections.
   Changes for good:
   a rule a brief can cite,
   the children half of it restating a rule the repository already holds
   for TypeScript tests,
   and whatever that read finds.
   Gives up:
   a sweep over many test files at once,
   which meets every other round at merge,
   and a guide sentence that now binds work it did not before.
   Example:
   a brief for a TypeScript test cites the guide's rule instead of restating it,
   and a test that leaves a `sleep` running is refused with the section named.
2. Label:
   Keep the Rust crate's.
   How:
   unchanged;
   each TypeScript defect of the class is fixed as it is found,
   as 6596 and 6608 were.
   Changes for good:
   nothing.
   Gives up:
   nothing names the rule for the TypeScript side,
   and two finds in one day say more are there.
   Example:
   the next TypeScript test that gives a child a fixed window is found by a red run on a loaded host,
   not by a read.

For the session:
the children half is already a repo-wide rule for TypeScript tests,
so what this decides is the waits half and the place the package states both.

Source:
handover entry at line 2265,
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md` and
`.agents/skills/testing-practices/SKILL.md` (read today).

## 2294 Whether the repository link's messages name this machine's drive (wrapper alpha.48 pass)

Verdict:
does not follow.
One question is written out,
under the heading `Drive names`.
The third part of the pick,
that `package/repository-link/check`'s README and messages change too,
lies outside the five packages this round may brief and waits until that package is named.

The first sorting's line:
"the wrapper's messages and its shared table say 'the drive recorded for this repository' and 'the repository link';
the suffix on disk stays (A)",
with the note that the `package/repository-link/check` README line is outside.

What the entry records (`doc/handover/questions-for-the-owner.md:2294` to `:2334`):
the alpha.48 pass found one machine's wording in what the wrapper prints,
its round reworded the two messages the finding named (merged as `14e54207de`) and left the rest,
and the ranking is `A > B > C`.

What `main` holds today:
`package/git-policy/cli/src/native/repository_link_check/repository_link_check_walk.rs:136`,
`:144`,
`:213`,
`:231` and `:240` print "the 860 drive" and "the 860";
`repository_link_doctor_line.rs:2` calls its subject "the repository's link to the 860 drive";
`repository_link_paths.rs:237` builds the suffix `.nvme-before-860-`;
and the shared fixture table holds three message rows with the same wording
(`repository_link_shared_table.json:78`,
`:113`,
`:149`),
which `package/repository-link/check/src/check-link.ts:128` and its README also hold.
`14e54207de` (checked today with `git log`) is the alpha.48 pass's merge.

Records searched:
`doc/decision/` for `860`,
`repository link`,
`repository-link`,
`drive`,
`wording`,
`message` and `host name`,
and both owner-answer files of 2026-11-28 and 2026-11-29 for the same words.
The only record naming the link is the 2026-11-28 restore,
which says `repository-link.json` describes the old link
to the 860 drive and that its presence makes `mpm-shadow` start a check program this installation does not hold
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1368` to `:1372`).
That describes the link;
it does not decide what the messages say.

### Question: Drive names

Question text:
The wrapper checks the link from the repository to the drive this machine keeps the repository on,
and its messages name that drive:
"the 860 drive is not mounted yet (...)",
"the repository at ... is ready (on the 860)" and "... the link to the 860 is gone" (checked:
`package/git-policy/cli/src/native/repository_link_check/repository_link_check_walk.rs:136`,
`:213`,
`:240`),
the doctor's line about "the link to the 860 drive" (checked:
`repository_link_doctor_line.rs:2`),
and the same wording in three message rows of the shared fixture table both the Rust and the TypeScript check read
(checked:
`repository_link_shared_table.json:78`,
`:113`,
`:149`).
A copy the move set aside is named with the suffix `.nvme-before-860-` (checked:
`repository_link_paths.rs:237`).
The alpha.48 pass reworded the two messages its finding named,
merged as `14e54207de`,
and left these (checked).
What should the messages say?
Ranking (the entry's):
name the recorded drive > name the recorded drive and write a suffix that names none > as now.
Naming the recorded drive leaves no message naming one machine,
at the price of the old suffix still naming it on copies only this machine's move made;
adding a suffix that names no drive doubles what a reader of old copies must know,
while leaving both as they are keeps a drive no other user of the wrapper has in messages everyone meets.

Options:

1. Label:
   Name the recorded drive (Recommended).
   How:
   the walk's messages,
   the doctor's line and the shared table's three rows say "the drive recorded
   for this repository" and "the repository link";
   the suffix on disk stays as it is.
   Changes for good:
   three table rows,
   the two suites that read them,
   and the wrapper's messages.
   Gives up:
   no message names the machine while copies set aside on disk still carry the drive in their names.
   Example:
   a broken link on another machine prints "the drive recorded for this repository is not mounted yet",
   and a copy set aside on 2026-11-07 still reads `.nvme-before-860-`.
2. Label:
   And a suffix naming none.
   How:
   the first option,
   and new moves write a suffix that names no drive,
   with both suffixes read.
   Changes for good:
   a second suffix and the reader that finds old copies.
   Gives up:
   every reader of old copies handles two names.
   Example:
   a move made tomorrow sets a copy aside under a name holding no drive,
   while one made on 2026-11-07 keeps its own.
3. Label:
   As now.
   How:
   unchanged.
   Changes for good:
   nothing.
   Gives up:
   another user of the wrapper reads about a drive they do not have,
   in messages every command can print.
   Example:
   a person on another machine whose repository link is broken reads "the 860 drive is not mounted yet".

For the session:
the part of this pick that changes `package/repository-link/check`'s README and its own message
(`package/repository-link/check/src/check-link.ts:128`) is outside the five packages rounds work
(2026-11-30,
about 06:00) and waits until that package is named;
the wrapper's messages and the shared table are inside.

Source:
handover entry at line 2294 and the files it names (read today).

## 2520 Whether the wrapper crate's published functions should be narrowed

Verdict:
does not follow.
One question is written out,
under the heading `Published fn`.

The first sorting's line:
"narrow each one that still builds narrower (A);
the control keeps the surface from growing either way".

What the entry records (`doc/handover/questions-for-the-owner.md:2520` to `:2555`):
the control that stops a split from widening an item's reach did not see a function written `pub async fn`,
154 of them were nameable from outside the crate with no line in its list by that read's count,
the round merged as `b929e8c39b` makes the control see them and gives each a line,
and line 2537 says:
"Whether the rest should be public was never decided."

What `main` holds today:
`package/git-policy/cli/src/native/source_guard/items_nameable_from_outside_release.txt` holds 12,937 entries
(counted today with `rg --count -v '^(#|$)'` on that file),
the control `source_guard/nothing_becomes_nameable_from_outside_tests.rs` compares the tree against it in both
directions,
and the crate's guide says a line is added only where a release publishes a name on purpose
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:1005`).
173 functions in `src/native` are written `pub async fn` today (counted:
`rg --count 'pub async fn'`),
against the entry's 154 nameable-with-no-line at that read.
No `Cargo.toml` under `package/` besides the crate's own names the crate as a dependency (checked with `rg`),
so the published surface has no consumer inside this repository.

Records searched:
`doc/decision/` for `nameable`,
`published surface`,
`library target`,
`pub(crate)` and `reach`.
Nothing there decides it.

### Question: Published fn

Question text:
The crate's library target is held to a list,
`src/native/source_guard/items_nameable_from_outside_release.txt`,
which holds 12,937 entries today (checked with a count on the file),
and a name a split publishes without a line fails
the control `source_guard/nothing_becomes_nameable_from_outside_tests.rs`.
That control's reader now sees a function written `pub async fn`;
the alpha.49 pass made it see that shape and gave every such name a line,
narrowing only the items a split had widened (checked:
the control's own doc,
and `b929e8c39b`).
173 functions in `src/native` are written `pub async fn` today (checked with a count),
and the entry's read counted 154 of them nameable with no line before that pass (carried from the entry).
No `Cargo.toml` under `package/` besides the crate's own names the crate as a dependency (checked with a search).
Whether a published function nobody uses should stay public was never decided (checked:
the entry's line 2537).
Should a round narrow each published function that still builds narrower?
The list also holds fields,
methods,
associated constants and re-exports,
and this question is about its functions;
what those other kinds should be is not asked here.
Ranking (the entry's):
narrow what still builds > leave them listed.
Narrowing lets the compiler find dead code that a `pub` hides and shrinks the list to what is meant to be published,
at the price of touching many files at once and meeting every other round at merge;
leaving them listed holds the surface from growing and moves nothing.

Options:

1. Label:
   Narrow what still builds (Recommended).
   How:
   a round changes each published function to `pub(crate)`,
   `pub(super)` or `pub(in path)` where that still builds,
   and deletes its line from the list.
   Changes for good:
   the list shrinks towards the functions someone meant to publish,
   and the compiler can then warn about dead code behind a function that is no longer `pub`.
   Gives up:
   many files change in one round,
   so it meets every other round at merge,
   a function another crate would have called is no longer reachable,
   and the list's fields,
   methods and re-exports stay as they are.
   Example:
   a helper no other file calls stops being published,
   and the build warns about it the day its last caller goes,
   which a `pub` name never does.
2. Label:
   Leave them listed.
   How:
   unchanged;
   every function keeps its line and the control holds the surface from growing.
   Changes for good:
   nothing.
   Gives up:
   dead code behind `pub` stays invisible,
   and the list keeps functions nobody chose.
   Example:
   the same helper keeps its line for good,
   and the compiler warns about none of the names in the list.

For the session:
no record decides it;
the entry's own reasoning is the trade above,
and a narrowing round is best run when few other rounds touch the crate.

Source:
handover entry at line 2520,
the control's doc and the list's own header (read today).

## 2561 A run that leaves a kept journal says nothing about it

Verdict:
does not follow.
One question is written out,
under the heading `Kept journal`.

The first sorting's line:
"a frozen run names each kept journal in one line (A)".

What the entry records (`doc/handover/questions-for-the-owner.md:2561` to `:2606`):
a refusal keeps the run's journal,
only a later run that resolves dependencies or `cargo-shadow update` settles it,
a pass-through command such as `cargo fmt` and a frozen run under `CI` leave it and print nothing,
the round changed no run's output,
and the ranking is `A > C > B`.
Line 2604 says:
"The choice between A,
B and C stands as it was."

What `main` holds today:
`package/cargo-shadow/cli/README.md:1349` to `:1351` says of exactly this:
"No run reminds the person of a kept journal it leaves:
that would be a change of what those runs print,
which nobody has decided."
That is a record of what stands and of the change being undecided,
in one sentence.
Three controls pin the silence:
`a_frozen_run_after_a_refusal_leaves_the_kept_journal_and_says_nothing`,
`a_frozen_install_after_a_refusal_leaves_the_kept_journal_and_says_nothing` and
`a_run_on_the_fast_path_after_a_refusal_leaves_the_kept_journal_and_says_nothing`
(`package/cargo-shadow/cli/src/refusal_journal_next_runs_tests.rs`,
and `README.md:1341` to `:1345`),
and the test file's own doc says "A run that leaves a kept journal is promised to print nothing about it"
(`src/refusal_journal_next_runs_tests.rs:904`).

Records searched:
`doc/decision/` for `cargo-shadow`,
`journal`,
`kept journal`,
`frozen` and `dry run`,
and both owner-answer files of 2026-11-28 and 2026-11-29 for `journal`.
Nothing there decides it,
and the package's own README states that nobody has.

### Question: Kept journal

Question text:
A refused `cargo-shadow` run keeps its journal,
and only a later run that checks or updates a lockfile of the catalog repository settles it (checked:
`package/cargo-shadow/cli/README.md:1312` to `:1348`).
A frozen run,
a run on the fast path,
a command that resolves nothing and a run outside the catalog repository never
read that journal and print nothing about it;
three controls pin that silence
(checked:
`README.md:1341` to `:1345`,
and `src/refusal_journal_next_runs_tests.rs`).
So a journal can stay through any count of such runs unnoticed,
which matters where a frozen run is what CI does.
The package's README records why it stands so:
"No run reminds the person of a kept journal it leaves:
that would be a change of what those runs print,
which nobody has decided."
(checked:
`README.md:1349` to `:1351`).
A frozen run already announces kept files at that place,
and naming each kept journal there would cost one directory read (carried from the entry).
Should a frozen run name the journals it leaves?
Ranking (the entry's):
name them in a frozen run > as now > name them in every command.
Naming them in a frozen run puts the news where a CI log is read,
at the price of one directory read there;
as now keeps every run's output and leaves the journal unmentioned;
naming them in every command puts a directory walk
and a line in front of commands that today hand straight over to cargo.

Options:

1. Label:
   Name them when frozen (Recommended).
   How:
   a frozen run prints one line per kept journal before it does anything else.
   Changes for good:
   a line in the output of every frozen run in a repository with a kept journal,
   and a promise three controls now hold the other way.
   Gives up:
   one directory read per frozen run,
   and output that a script reading a frozen run now meets.
   Example:
   `cargo-shadow install --frozen-lockfile` in CI names the journal an earlier refused run left,
   and a person reading the CI log sees it instead of nothing.
2. Label:
   As now.
   How:
   unchanged.
   Changes for good:
   nothing.
   Gives up:
   a journal can stay through any count of frozen runs unnoticed.
   Example:
   the same CI run prints nothing about the journal and it waits for a run that resolves.
3. Label:
   Name them in every command.
   How:
   the first option,
   and a pass-through command such as `cargo fmt` names them too.
   Changes for good:
   a directory walk in front of commands that today hand straight over to cargo,
   and a place for the line in each of them.
   Gives up:
   a slower `cargo fmt` anywhere in the repository,
   and a line in output nobody reads.
   Example:
   `cargo fmt` under the shim first walks up for the catalog and prints the journal's name before formatting.

For the session:
the README states that the change is undecided,
so this is the question and not a pick;
the first option needs those three controls rewritten,
red first.

Source:
handover entry at line 2561 and `package/cargo-shadow/cli/README.md` and
`src/refusal_journal_next_runs_tests.rs` (read today).

## 2607 A dry run settles a kept journal before it looks

Verdict:
does not follow.
One question is written out,
under the heading `Dry run`.

The first sorting's line:
"leave as built;
the round did both and the help says so.
The session's A > B ranking stays an open improvement."

What the entry records (`doc/handover/questions-for-the-owner.md:2607` to `:2648`):
each dry run settles a kept journal first,
as every run that is not frozen does,
which can keep or replace a lockfile,
so "dry" does not cover the lockfile;
the ranking is `A > B`;
the round did both (merged as `7eb08ea6b9`) and each dry run's help now says that a kept journal is settled first;
and line 2647 says "and nothing is built on A without an answer."

What `main` holds today:
`package/cargo-shadow/cli/README.md:480` to `:482` says "A kept journal is settled first,
so a dry run keeps or replaces the lockfile an interrupted or refused run left",
and both help texts say it (`package/cargo-shadow/cli/src/cli.rs:100` to `:102` for `install --dry-run`,
`:114` to `:116` for `update --dry-run`).
So the help is honest and the behaviour is unchanged.
What A would take,
in the round's own words,
is "a branch beside the frozen one that reads the journals only to report them,
with a recovery that can decide without applying,
no transaction,
and no lockfile touched" (entry,
`:2636` to `:2640`).

Records searched:
`doc/decision/` for `dry run`,
`dry-run`,
`journal`,
`cargo-shadow` and `kept journal`,
and both owner-answer files of 2026-11-28 and 2026-11-29 for `dry run` and `journal`.
Nothing there decides it.

### Question: Dry run

Question text:
`cargo-shadow install --dry-run` and `update --dry-run` report and then restore every `Cargo.lock`
(checked:
`package/cargo-shadow/cli/README.md:477` to `:482`).
With a kept journal present each settles it first,
as every run that is not frozen does,
and settling can keep or replace a lockfile the interrupted or refused run left;
both help texts now say so
(checked:
`src/cli.rs:100` to `:102` and `:114` to `:116`,
and `README.md:480` to `:482`).
So a person who ran a dry run only to look can find a lockfile changed,
which is the one thing a dry run is reached for.
Should a dry run settle a kept journal before it looks,
or report it and change nothing?
Ranking (the entry's):
report it and change nothing > as now,
with the help saying so.
Reporting it lets the word "dry" hold,
at the price of a recovery that can describe without acting and of a report about
lockfiles a real run would first change;
as now keeps one recovery shape and the help is honest,
and a person who ran it only to look gets a changed lockfile.

Options:

1. Label:
   Report it,
   change nothing (Recommended).
   How:
   a branch beside the frozen one that reads the kept journals only to report them,
   with a recovery
   that decides without applying,
   no transaction,
   and no lockfile touched.
   Changes for good:
   a second shape of recovery,
   and a line in both dry runs' output naming the journal and what settling it would do.
   Gives up:
   the habit of running a dry run first to clear a journal stops working,
   so the uncertainty lasts until a run
   that is not dry.
   Example:
   a dry run after a refused run names the journal and the lockfile it left,
   changes neither,
   and a person who wants it settled runs `cargo-shadow install`.
2. Label:
   As now,
   help says so.
   How:
   unchanged;
   both dry runs settle the journal first and their help says so.
   Changes for good:
   nothing.
   Gives up:
   a person who ran a dry run only to look gets a changed lockfile.
   Example:
   the same dry run keeps the leftover lockfile and restores what it snapshotted,
   and the person's next `git status` shows a lockfile that moved.

For the session:
the round recommends the second option for this pass,
and the coordinating session ranks the first first;
the entry says nothing is built on the first without an answer.

Source:
handover entry at line 2607 and `package/cargo-shadow/cli/README.md` and `src/cli.rs` (read today).

## What was searched, heading by heading

Each search ran in this worktree over `doc/decision/`,
and over both owner-answer files of 2026-11-28 and 2026-11-29
where a whole-record reading could hide a sentence a keyword search misses.

- 2120:
  `notice`,
  `uninterruptible`,
  `keep waiting`,
  `still waiting`,
  `future tense`,
  `promis`.
- 2129:
  `watch`,
  `watcher`,
  `thread`,
  `6590`,
  `lazy`,
  `refused`,
  `scan`.
- 2188:
  `6605`,
  `ts-checks`,
  `systemd-run`,
  `slice`,
  `TasksMax`,
  `quota`,
  `app.slice`.
- 2220:
  `6605`,
  `bound`,
  `quota`,
  `throttl`,
  `TasksMax`.
- 2240:
  `6605`,
  `TasksMax`,
  `bound`,
  `quota`,
  `cap`.
- 2265:
  `6596`,
  `6608`,
  `guide`,
  `TypeScript`,
  `child`,
  `wait`.
- 2294:
  `860`,
  `repository link`,
  `repository-link`,
  `drive`,
  `wording`,
  `message`,
  `host name`.
- 2520:
  `nameable`,
  `published surface`,
  `library target`,
  `pub(crate)`,
  `reach`.
- 2561:
  `cargo-shadow`,
  `journal`,
  `kept journal`,
  `frozen`,
  `dry run`.
- 2607:
  `dry run`,
  `dry-run`,
  `journal`,
  `cargo-shadow`,
  `kept journal`.

## What this round did not check

- No test,
  build or lint of any package was run:
  this round reads and writes documents.
  Every figure is a record's,
  marked checked where it was read today at its path,
  and carried where the note says so.
- The state at line 2129,
  a build whose helper thread is slow,
  was not produced on this machine,
  and this round did not try:
  the page records that its round did not either.
- The evidence of the last time each of the ten questions was discussed is not in this file:
  only the entry and the page or code it names were read.
- Whether other rounds of 2026-11-30 have already answered,
  adopted or briefed any of these ten was checked only by searching `doc/decision/`,
  `doc/planning/` and this branch's tree,
  not by reading the other rounds' branches.
