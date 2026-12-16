# The parked questions of batches 15 to 21, triaged (2026-12-15)

This file triages groups 55 to 82 of `the-live-entries-grouped-into-batches.md`,
the batches 15 to 21 of the owner's parked questions as grouped on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.
Each claim rests on the cited entry at its source lines and on the tree and records named.

## Counts

- There are 28 groups,
  classed in 33 parts because five groups hold entries or parts in two classes.
- A group with parts in two classes is counted once in each class below.

Classed groups by class:

- `ask`: 12.
- `a pick with the veto open`: 18.
- `settled by a rule`: 0.
- `settled by a record`: 2.
- `overtaken`: 1.

## Groups

### Group 55

Class:
`a pick with the veto open`

Picked:
both `kept` and the registration-that-could-not-be-removed endings keep status 2,
with a printed line telling them apart.
It stands in `package/git-policy/cli/src/extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_remove_outcome.rs:80`,
and `ENGINE_FAILURE_EXIT_CODE` is 2 at
`package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/an_engine_failure_exit_code.rs:36`.
Undoing it takes giving the two outcomes different nonzero statuses and updating the code,
README and controls that name status 2.

### Group 56

Class:
`a pick with the veto open`

Picked:
an unreadable copy of a shadow tool on `PATH` keeps stopping the call with status 2 and one line that names the unreadable file and how to mend it,
instead of being passed over when a readable real tool stands later.
The decision record names the pick as the session's with the owner's veto open at
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5451-5520`,
the behavior and measurement stand at `package/cargo-shadow/cli/README.md:972-1052`,
and the stop line is held by `tests/never_start_another_shadow/a_copy_that_cannot_read_its_own_file.rs`.
Undoing it takes having the four shadow tools pass over such a candidate when a readable real tool stands later on `PATH`,
with no line naming the skipped candidate.

### Group 57

Class:
`ask`

#### Header: `dash`

The wrapper prints commands for a person to paste.
A word holding a control character or a byte that is not UTF-8 was printed in a form bash,
zsh and ksh read and fish did not:
on fish 4.9.3 the pasted word ended with "Expected a variable name after this $" and status 127.
The round for issue 6833 built a form all four shells read the same bytes from,
merged as `eed6b5336d`,
recorded in `package/git-policy/cli/doc/printed-words-read-the-same-by-four-shells-2026-12-01.md`.
A round on `mpm-shadow` found that `dash` did not read its form either (merge `32cd9e2520`),
so a person whose `/bin/sh` is `dash` reads a literal dollar sign;
the issue 6833 record measured `dash` 0.5.12 beside the four shells and read every piece of the wrapper's new form the same way bash does,
and built nothing for `dash` because whether printed commands are meant for it is not decided
(`package/git-policy/cli/doc/printed-words-read-the-same-by-four-shells-2026-12-01.md:200-225`).
Ubuntu 24.04's own `/bin/sh` is `dash` (`package/git-policy/cli/doc/printed-words-read-the-same-by-four-shells-2026-12-01.md:222-225`).

Options:

- Yes,
  promise `dash` too:
  the wrapper's printed commands are meant for `dash`,
  so the four-shell form is promised for `dash` as well;
  the record measured `dash` 0.5.12 reading the wrapper's new form the same as bash,
  so the wrapper's bytes need no change,
  while other printed forms such as `mpm-shadow`'s `$'...'` form still fail in `dash`.
  Pros:
  a person whose `/bin/sh` is `dash` gets a promised,
  working paste for the wrapper's form.
  Cons:
  widens the promise to a shell the form was not built for,
  and `mpm-shadow`'s form remains different.
- No,
  keep the four-shell promise:
  printed commands are promised only for bash,
  zsh,
  ksh and fish;
  the wrapper's new form still works in `dash` as measured,
  but nothing promises it and `mpm-shadow`'s form still leaves a `dash` user with a literal dollar sign.
  Pros:
  keeps the scope the round built and tested.
  Cons:
  a `dash` user on Ubuntu 24.04 has no promise and meets the broken `$'...'` form elsewhere.

Ranking:
Yes > No,
because Yes gives `dash` users a working,
promised paste from a form the record measured identical in `dash`,
while No leaves that promise absent and the `mpm-shadow` form broken for them.

Sources:
entry `lines-2907-to-5576.md` lines 3961 to 3984;
`package/git-policy/cli/doc/printed-words-read-the-same-by-four-shells-2026-12-01.md:200-225`.

### Group 58

Class:
`a pick with the veto open`

Picked:
a fatal signal puts a notification on screen only when the signal is one a hardware exception delivers (`SIGILL`,
`SIGTRAP`,
`SIGBUS`,
`SIGFPE`,
`SIGSEGV`) and the user it names is below the start of this machine's subordinate range (`100000`).
It stands in `package/hardware-error/watch/src/screen.ts` and `src/constants.ts`,
merged as `1d933464f2`,
and the runbook records the pick with the owner's veto open at
`doc/runbook/hardware-error-watch-on-this-machine.md:258-270`.
Undoing it takes choosing another of the entry's rules (for example showing every fatal signal except a container account's) and changing the watcher's screen rule and controls.

### Group 59

Class:
`a pick with the veto open`

Picked:
a fatal-signal record that names no signal is shown,
not counted.
It stands in `package/hardware-error/watch/src/screen.ts`,
taken under the watcher's veto-open gate read
(`doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-2907-to-5576.md` lines 4111 to 4119).
Undoing it takes counting such records and showing nobody,
which hides a `SIGSEGV` whose record took systemd's other form.

### Group 60

Class:
`a pick with the veto open`

Picked:
no daily summary line or notification was added;
the count lives in the since-boot answer.
It stands in the watcher's since-boot command and README,
taken under the watcher's veto-open gate read
(`doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-2907-to-5576.md` lines 4120 to 4126).
Undoing it takes adding one summary notification or journal line a day.

### Group 61

Class:
`a pick with the veto open`

Picked:
a counted record is said on the watcher's own journal as `SYMPTOM-COUNTED`,
not `SYMPTOM`.
It stands at `package/hardware-error/watch/src/recorder.ts:115-116`;
`package/hardware-error/watch/README.md:251` names the line.
It was taken under the watcher's veto-open gate read
(`doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-2907-to-5576.md` lines 4127 to 4133).
Undoing it takes restoring the journal word `SYMPTOM`,
so a `journalctl` reader can no longer tell a shown symptom from a counted one.

### Group 62

Class:
`a pick with the veto open`

Picked:
the push after a commit refuses a branch whose upstream has another name,
as Git's own `push.default=simple` does.
It is built in release `0.6.1-alpha.57` at commit `f7c23421e9`.
The refusal is recorded at `package/git-policy/cli/README.md:551`.
Undoing it takes removing the refusal and letting the push go to the upstream whatever its name,
which let a branch write `main` at its first commit twice in two days.

### Group 63

Class:
`a pick with the veto open`

Picked:
a lockfile that pins no revision of a git source,
or no lockfile,
ends with status 2 and names `cargo fetch` without `--locked`;
a lock that pins a revision stays a skip.
The record names this as the pick with the owner's veto open at
`package/linter/monochromatic-lint/doc/second-pass-reads-of-released-versions.md:2558`,
it merged as `ed23f5ecb1` (2026-11-29),
and the README states the outcomes at `package/linter/monochromatic-lint/README.md:580-620`.
Undoing it takes choosing one of the four recorded alternatives (for example keeping the skip on every git shape) and changing the linter and its tests.

### Group 64

Class:
`ask`

#### Header: `route-exit`

`cargo-shadow lean run` exits 0 when a route it needs is refused,
and since `0.1.5-alpha.21` it prints the refusal as a refusal.
The round argued for keeping 0 because a failing status would make a dry run fail on a host whose manager is busy;
the README still states the 0 status at `package/cargo-shadow/cli/README.md:4475,4494`,
and says nothing in the package's records decides that a refused route should give a `lean` pass a failing status.
The other way is a non-zero status.
`doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-13139-to-14739.md:37-60`
records that no owner answer on this appears in `doc/decision/`.

Options:

- Keep exit status 0,
  with the refusal printed as a refusal (current):
  the pass ends and `lean run` exits 0;
  a dry run does not fail on a host whose manager is busy,
  but a script cannot learn from the status that a route was refused.
  Pros:
  dry runs survive a busy manager;
  the refusal still appears in words.
  Cons:
  scripts reading the status cannot detect a refused route.
- Give a refused route a failing status:
  a refused route makes `lean run` exit nonzero;
  a script can react to the refusal,
  but a dry run fails on a host whose manager is busy and the README argues a status of 1 would tell the manager to count a restart failure.
  Pros:
  a script can react to the refusal from the status alone.
  Cons:
  dry runs fail on a busy manager;
  the unit's manager sees a restart failure.

Ranking:
Keep 0 > failing status,
because keeping 0 lets a dry run succeed on a host whose manager is busy while the refusal is still printed in words,
where a failing status fails that dry run and adds a restart failure;
the entry records the round's argument for 0 and no other ranking.

Sources:
entry `lines-2907-to-5576.md` lines 4924 to 4931;
`lines-13139-to-14739.md` lines 13473 to 13542;
`package/cargo-shadow/cli/README.md:4443-4500`.

### Group 65

Class:
`settled by a record`

The owner chose "Fail via closure check (Recommended)" for a stale lock file
at `doc/decision/stale-cargo-lock-file-fails-the-lint-through-the-closure-check-owner-answer-2026-11-13.md:15-23`,
so a stale `Cargo.lock` is a check that could not be made,
status 2,
quoting cargo's line,
not a skip with fetch advice.
The current outcomes stand at `package/linter/monochromatic-lint/README.md:580-620`;
the second-pass read that called this live missed the moved owner-answer record.

### Group 66

Class:
`ask`

#### Part 1: A deadline for a wait on other programs

#### Header: `wait-end`

`chromapm` (the tool the entry calls `mpm-shadow`) starts programs and waits for them.
No deadline ends a wait for a program a command started,
except the two read-only `rustup` questions (`rustup which` and `rustup component list --installed`),
which the owner's answer of 2026-11-30 bounded at 500 ms
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:2710-2729`,
built at `package/chromapm/cli/src/toolchain/runner/the_bounds_on_a_wait.rs`).
A line goes to standard error when a wait passes 2 s.
The page says whether a deadline should end such a wait and at what bound was not decided
(`package/chromapm/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md:574-590`),
and every other program's wait is unchanged.

Options:

- Keep no deadline for other programs (current,
  with the 2 s wait line):
  a program a command starts other than the two `rustup` questions waits until it ends;
  the wait line names the program and says no deadline ends that wait.
  Pros:
  a slow compile or installer is never ended while working.
  Cons:
  a program that never answers makes the command wait until a person interrupts it and an unattended run can hang forever.
- Give every other program a deadline at a bound sized from measurement:
  the command ends the program at a deadline and reports it;
  the bound must come from a measurement of the slowest honest answer,
  as the two `rustup` questions' 500 ms did,
  and a late honest answer is reported as unreadable.
  Pros:
  ends hangs without a person;
  keeps a measured margin.
  Cons:
  a crate that compiles for minutes would be ended,
  and an ended install leaves a partial build;
  no bound has been measured for these programs.
- Give a deadline only to read-only questions,
  not installers:
  a program asked only for information ends at a measured deadline,
  while installers wait without a deadline.
  Pros:
  ends the hang that costs no state while letting slow installers finish.
  Cons:
  two kinds of wait need a classification and two commands can disagree about one question.

Ranking:
Give every other program a measured deadline > Give a deadline only to read-only questions > Keep no deadline,
because a measured deadline ends hangs without ending a slow installer only where installers wait,
a read-only-only deadline ends the harmless hang but leaves installers hanging,
and no deadline leaves every hang to a person;
this is ranked by what each delivers against the entry's hang and slow-install facts,
not by effort.

Sources:
entry `lines-2907-to-5576.md` lines 4955 to 4993;
`package/chromapm/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md:504-590`;
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:2710-2729`.

#### Part 2: The three picks beside the deadline

Class:
`a pick with the veto open`

Picked:
a bin name too long for its exposure folder is refused where the plan is read,
with exit status 2,
by every command that reads a plan.
It stands at `package/chromapm/cli/README.md:2160-2174`;
undoing it takes accepting a shorter temporary name or checking only in `install`.

Picked:
a temporary link whose name an earlier release wrote,
or that this release wrote without knowing its own boot or namespace,
is kept and named on every install.
It stands at `package/chromapm/cli/README.md:2580-2620`;
undoing it takes removing the link automatically,
at the cost of a line on every install until a person deletes the name by hand.

Picked:
the wait line covers every program a command starts,
goes to standard error,
and is printed once per start.
It stands at `package/chromapm/cli/README.md:1097-1182`;
undoing it takes limiting the line to the `rustup` questions alone or repeating it at every bound.

### Group 67

Class:
`settled by a record`

This part covers the lockfile timeout part of question 3.

The owner answered on 2026-12-11:
a timeout in `git show` or `git ls-tree` means the base lockfile could not be read;
an ordinary Cargo invocation warns and runs with `--locked`,
an explicit `cargo-shadow install --frozen-lockfile` or `cargo-shadow update` fails,
and only a confirmed absence at the base makes every version count as new in the comparison
(`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md:147-160`).
This settles the lockfile timeout part of question 3 in
`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md`.

Class:
`ask`

#### Part 1: The remaining `cargo-shadow` Git-call bound questions

#### Header: `git-bound`

The four Git reads `cargo-shadow` makes before a command start plain `git`,
which on this machine is the repository's wrapper.
The wrapper checks for journals and owed copies before forwarding a command,
and a command in a worktree that owes a copy makes it under a six-minute ceiling.
Inside a command that takes three seconds,
that wrapper work is inside `cargo-shadow`'s bound,
and on 2026-11-29 it was most of each call:
each read took 2.8 to 10.7 times Git's own measured work
(`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md:1091-1188`).

Options:

- Stay on the wrapper:
  the four reads keep starting plain `git`,
  so each pays the wrapper's pre-command work and may wait for a copy;
  stores nothing;
  gives up a stop that cannot distinguish the wrapper's work,
  while each read took 2.8 to 10.7 times Git's own work.
  Pros:
  no new policy about which Git starts and every wrapper protection stays.
  Cons:
  most of what the bound covers is not the work it was sized for,
  and a stop can be the wrapper's work.
- The wrapper stops copying before a read-only query:
  the wrapper classifies the four reads as read-only queries and does not make an owed copy before one,
  leaving the copy to the first command that needs the ignored state;
  changes the promise that the first command in a worktree makes its copy,
  and adds a classification to keep exact.
  Pros:
  removes the wrapper's share for every read-only query in every package that starts Git and keeps the wrapper in front of Git with one policy.
  Cons:
  it is the wrapper owner's change and changes a documented promise.
- Start real Git for these four reads:
  `cargo-shadow` resolves the real Git from the wrapper's own record and starts it for the four reads;
  stores a bypass with a new decision for every call added later;
  gives up the wrapper's protection on these calls and the one place that decides which Git runs.
  Pros:
  removes the wrapper's share for these calls without waiting for a wrapper release.
  Cons:
  creates a second policy about which Git runs and bypasses the wrapper's protection.

Ranking:
wrapper stops copying > start real Git > stay,
because both first two remove the wrapper's share while the first keeps the wrapper in front of Git and one policy,
and start real Git removes between two thirds and nine tenths of each call's time on a fine host where staying keeps that work inside the bound (`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md:1188`).

#### Header: `call-end`

Today a wall clock of 60 s ends one of these calls whatever it is doing.
The page records three disagreeing rules about when to end a step:
a Git step of a commit is judged by whether it shows work until its ceiling,
a read-only Git query before a push has no ceiling of its own,
and a worktree copy is ended at six minutes
(`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md:1189-1300`).

Options:

- The meter,
  with a ceiling:
  the call ends when bytes moved and processor time of the child and everything it started show no work for a quiet window,
  with a ceiling because procfs cannot always be read;
  stores a procfs reader and observations per call;
  gives up waits that are not the child's own work,
  including the wrapper's owed copy.
  Pros:
  a call that is working is not ended by a clock,
  and a hang still ends.
  Cons:
  `git check-ignore` would have to be moved onto the same runner,
  which it is not on today.
- The meter,
  with no ceiling:
  same,
  but where nothing can be measured the call waits until it ends;
  stores the same reader and no ceiling constant;
  gives up a call whose procfs entry cannot be read,
  which waits for good.
  Pros:
  the owner's recorded trade for read-only queries and a working call is never ended by a clock.
  Cons:
  a hang holds a build with one line and no end.
- A wall clock of 11 minutes:
  keep the clock and size it by five times the longest measured reading (130.6 s gives 11 minutes);
  stores one constant;
  gives up a heavier day still ending a working call,
  and the news arrives at the end.
  Pros:
  no new mechanism and the recorded worst reading passes.
  Cons:
  it cannot tell work from a hang,
  which is the defect the issue names.
- The 60 seconds of today:
  nothing changes;
  gives up 49 recorded stops in 29 folders of one day,
  44 of them the base read.
  Pros:
  what the shipped limit cites and its delegated pick chose.
  Cons:
  it ends working calls,
  and the two windows of 2026-11-27 show what it ends.

Ranking:
meter with a ceiling > meter with none > 11 minutes > 60 seconds,
because the first spares a working call and also ends a hang;
the second spares working calls but lets a hang wait for good;
a clock still ends a working call on a heavier day where the meter ends only a call that shows nothing;
and 130.6 s passes an 11-minute bound and fails a 60 s one (`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md:1280-1300`).

#### Header: `stop-lead`

Three outcomes are shipped today and are not one policy:
a timed-out base read warns and runs the command with `--locked`;
a timed-out lockfile read widens the check to every locked version;
a refused route refuses the command.
The troubleshooting record ends by saying what would end the widening:
a timeout reported as an unknown base that refuses the run.
The owner's 2026-12-11 answer settles the lockfile timeout part (above);
the time limit,
the route check and the handling of a missing base revision are left alone.
The page also notes `git show` ends with status 128 for an absent lockfile and an unreadable one,
so telling them apart is not built
(`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md:1301-1384`,
`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md:147-160`).

Options:

- Refuse both (what remains after the lockfile answer):
  a base or lockfile read that did not finish is an unknown base and the command is not run,
  with the reason and the command to run again;
  stores the recorded decision amended for these failures;
  gives up a slow host becoming a refused build a person must rerun,
  in place of a build that checks more than it should.
  Pros:
  the trust check never silently widens and the person is told the real cause.
  Cons:
  it needs absent and unreadable told apart first,
  because `git show` ends with 128 for both.
- Refuse only the lockfile read (as the owner's answer does for timeouts):
  the base read keeps today's warn and `--locked`,
  and a lockfile read that did not finish refuses the command;
  stores that the widening stops being an outcome;
  gives up a round's first command being refused for a read that would have finished a second later while the base read stays forgiving.
  Pros:
  removes the unsafe outcome for the command and matches the owner's timeout answer.
  Cons:
  two reads that fail the same way end differently,
  which a person has to learn.
- Leave it as it is:
  warn and add `--locked` for the base read,
  widen the check for the lockfile read,
  refuse on a refused route;
  gives up a build refused by two old releases nobody changed and a command run with a base nobody could read.
  Pros:
  nothing changes,
  and 42 of 44 recorded stops were survivable.
  Cons:
  the unsafe outcome is the one the issue's own record was written about.

Ranking:
Refuse both > refuse only the lockfile read > leave it as it is,
because refusing both also stops running a command whose base nobody could read,
which is the issue's own account of what a base-read stop costs;
refusing only the lockfile read removes the outcome that refuses a build over two unchanged releases where leaving it keeps both outcomes (`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md:1373-1384`).

#### Header: `base-cache`

The page says Question 4 can wait:
on the path the recorded stops took it saves at most one `git show` per fresh pass and touches no base read.
The base commit itself is cacheable by neither key the draft had
(`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md:1385-1505`).

Options:

- No cache:
  nothing new is stored and a fresh pass reads its one lockfile;
  gives up one `git show` per fresh pass.
  Pros:
  no store,
  no staleness rule,
  no cleanup.
  Cons:
  a fresh pass keeps its one read.
- A cache removed by `lean`:
  the text of each crate's base lockfile is stored under the commit and crate in a directory the package owns,
  and `lean` removes it by its rules;
  gives up a staleness rule and adds a second kind of thing `lean` removes.
  Pros:
  a repeat command makes no lockfile read at all,
  and removal sits where the package's other removal already runs.
  Cons:
  a store whose staleness has to be argued and more work in `lean`,
  which `lean` was just reworked for issue 6676.
- A cache removed by its own rule:
  the same store with a retention rule of its own run by the same service as `lean`;
  adds a second owner of cleanup.
  Pros:
  the cache's retention is argued where the cache lives.
  Cons:
  a second cleanup path in a repository that keeps trying to have one.

Ranking:
No cache > a cache removed by `lean` > a cache with its own rule,
because the cache delivers one saved read per fresh pass on the stopped path and costs a store,
a staleness rule and a cleanup,
so what it delivers is smaller than what it adds;
a cache removed by `lean` puts removal where the package's other removal already runs,
where a cache with its own rule adds a second cleanup owner (`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md:1480-1505`).

Sources for Group 67:
entry `lines-2907-to-5576.md` lines 5006 to 5063;
`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md`;
`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md:147-160`.

### Group 68

Class:
`ask`

This part covers the entry's questions 3 and 6 and 7 and the second attempt of question 4.

#### Part 1: Order of adds, second attempt, copy ceiling and wrapper preflight

#### Header: `add-order`

On 2026-11-27 three start lists ran side by side and 27 worktree adds ran at once.
Each add copies the checkout's ignored files,
the copy slows as the machine is busier,
and an add was then killed at fifteen minutes;
twenty-four first attempts were killed and sixteen of thirty rounds failed to start.
That clock is gone from the add since `f5b16c52ba` (2026-11-29T22:45:28-05:00),
which ends an add only after a whole window with no sign of work,
so the order still buys a shorter wait rather than a start that fails.
Since then the coordinating session has started rounds in one list and started a further list only when no `git worktree add` was in flight,
written in a handover and in no code and no decision record
(`doc/planning/pi-driver-order-of-worktree-adds-across-launchers.md:2430-2532`).

Options:

- Leave it as it is:
  the coordinating session's habit,
  written in the handover and in no code;
  one start list at a time and a further list after `ps -eo args=` shows no `git worktree add` in flight.
  Pros:
  needs no code and nothing changes for good.
  Cons:
  binds only that session,
  another session and a person's own add are outside it,
  and a wait not decided is in force.
- Record it as the project's rule in a decision record:
  the same two sentences move from a handover into `doc/decision/`.
  Pros:
  a rule about starts with the failure it prevents on record.
  Cons:
  a rule refused when it was an agent's guess on 2026-11-26,
  and it binds people rather than programs.
- Make the driver keep the order within a list (Option F):
  an entry's add waits for the previous add of its own list;
  the batch command's twenty-second clock becomes a loop.
  Pros:
  the batch command can never pile a list's adds on the machine and no claim file or dead-owner proof is needed.
  Cons:
  a wait in the program,
  coverage only of that command's launchers,
  and it answers no part of question 4.
- A count every launcher takes (Option D):
  a fixed number of numbered slot files,
  one per add,
  taken with `O_EXCL` or an atomic rename;
  an add waits when all are taken.
  Pros:
  bounds adds whoever takes it,
  lock-free if slots are numbered,
  with a counting shape the package already uses.
  Cons:
  every launcher must take it or it bounds only some,
  stale claims need a proof of death,
  and it bounds one cause among several.
- No order at all:
  overlapping lists allowed again.
  Pros:
  no wait and no rule.
  Cons:
  the morning's shape can return with no habit in its way.

Ranking:
Record it as the project's rule > Make the driver keep the order within a list > Leave it as it is > A count every launcher takes > No order at all,
because recording the habit puts the failure it already prevents on record without adding a wait;
a driver list loop enforces it only within one command and adds a wait;
leaving the habit binds only one session;
a launcher-wide count adds a wait,
a figure and stale-claim proof over one cause;
and no order restores the 2026-11-27 shape.
The page ranks A > G > F > B > C1 > D > C2 > E and gives no separate ranking for this question.

#### Header: `add-retry`

The bound half of question 4 was answered on 2026-11-29 with "Bound on silence (Recommended)"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`),
built by `f5b16c52ba`;
the second attempt stays as it was at `package/pi-shared/subagent-driver/src/worktree-of-a-run.ts:86`.
On 2026-11-27 the first attempts were killed twenty-four times;
the second attempt saved eight of those twenty-four and lost sixteen,
and keeping it failed 16 of 30 starts where dropping it would have failed 24.
The eight it saved ended three to 123 s inside the clock then in force,
five within 8 s of the sixteenth kill.
The clock's removal does not change those figures:
such an add would not be killed today
(`doc/planning/pi-driver-order-of-worktree-adds-across-launchers.md:2533-2636`).

Options:

- Keep the second attempt:
  two attempts stay as built;
  one attempt per start currently retries once;
  gives up sixteen starts that waited thirty minutes before failing on 2026-11-27.
  Pros:
  kept the eight of twenty-four starts the second attempt saved.
  Cons:
  sixteen starts waited thirty minutes before failing.
- Drop the second attempt:
  one attempt,
  and a failure the moment the bound passes;
  changes for good one attempt per start and no removal between attempts.
  Pros:
  one attempt per start and no removal between attempts.
  Cons:
  gives up the eight starts of twenty-four that the second attempt saved.

Ranking:
Keep the second attempt > Drop the second attempt,
because the recorded morning shows the second attempt saved eight starts of twenty-four while dropping it would have failed 24 of 30 instead of 16;
the entry states no ranking for this half.

#### Header: `copy-hold`

When a worktree was left without its ignored state,
the wrapper remakes that copy at the first command run in the worktree.
One command holds such a copy for at most 360 seconds,
and on 2026-11-27 that ceiling is what the records blamed for thirteen worktrees whose copy never finished.
The ceiling is at
`package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_ceiling.rs:41`.
This question stands alone and applies today whatever is answered about question 5
(`doc/planning/pi-driver-order-of-worktree-adds-across-launchers.md:2691-2735`).

Options:

- Leave it at 360 seconds:
  nothing changes;
  gives up a copy of a large tree on a busy host failing the same way again.
  Pros:
  no new mechanism and no measurement needed.
  Cons:
  the 2026-11-27 failures can repeat.
- Raise it to a named figure:
  one constant with the measurement beside it;
  gives up a longer hold on the waiting command and needs a measurement this page does not have.
  Pros:
  a larger margin for a large copy.
  Cons:
  a longer hold on the command that is waiting and needs an unmeasured figure.
- Judge it by progress,
  like the add:
  a copy that is moving bytes is not ended,
  one silent for the window is;
  gives up a decision about what counts as work for a copy.
  Pros:
  a working copy is not ended by a clock.
  Cons:
  needs a rule for what counts as work for a copy.

Ranking:
Judge it by progress > Raise it to a named figure > Leave it at 360 seconds,
because judging by progress does not end a copy that is moving bytes,
where a named figure still ends a working copy after a longer clock and 360 seconds ends it sooner;
the entry states no ranking.

#### Header: `preflight`

Before a start makes anything,
the launcher asks `monochromatic-git-policy-cli --help` whether the `git` it would run is this repository's wrapper.
The entry calls the bound ten seconds;
the page says it is three minutes since `5a07c5c8f4`,
and `GIT_WRAPPER_PREFLIGHT_ANSWER_MILLISECONDS = 180_000` is at
`package/pi-shared/subagent-driver/src/git-wrapper-preflight.ts:82`.
On 2026-11-27 the same call took 8.8 s,
9.36 s and 3.98 s under load against 25 ms idle,
so a loaded host passed or failed a start by chance;
eight starts are recorded as refused this way,
the last on 2026-11-28,
where no add has been recorded as ended by its bound
(`doc/planning/pi-driver-order-of-worktree-adds-across-launchers.md:2736-2800`,
`package/pi-shared/subagent-driver/src/git-wrapper-preflight.ts:82`).

Options:

- Keep the wall clock at three minutes (current):
  a slow wrapper gets no more than three minutes;
  a heavily loaded host can still fail the preflight.
  Pros:
  the bound is simple and already built.
  Cons:
  a loaded host can still refuse a start by chance.
- Judge it by progress:
  a `--help` call that is running is not ended,
  one silent for the window is;
  the page says the preflight needs a rule for what counts as progress,
  and gives up the simple wall clock.
  Pros:
  does not end a working call on a loaded host.
  Cons:
  needs a rule for what counts as progress for a call that prints nothing while it works.

Ranking:
Judge it by progress > Keep the wall clock at three minutes,
because judging by progress does not end a working call on a loaded host,
where the wall clock still refuses starts at chance on a slow host;
the entry states no ranking.

Class:
`overtaken`

This part covers question 5.

The question asked whether the copy of ignored files should leave the add's waiting path before the migration.
The workstation switched to ZFS on 2026-12-13
(`doc/handover/cli-git-rust-implementation.md:300-345`),
and the ZFS clone route now serves adds and skips the ignored-state copy because the clone's tree already carries the ignored files as of its snapshot
(`package/git-policy/cli/README.md:979,4761-4763`).
An add the route declines still gets that copy exactly as before
(`package/git-policy/cli/README.md:4763`),
so the "before the migration" state the question described no longer stands for served adds.

Sources for Group 68:
entry `lines-2907-to-5576.md` lines 5133 to 5219;
`doc/planning/pi-driver-order-of-worktree-adds-across-launchers.md`;
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`;
`doc/handover/cli-git-rust-implementation.md:300-345`.

### Group 69

Class:
`a pick with the veto open`

Picked:
a landing carries the staging index's stat data for a path whose object the landed commit names and whose file still equals what was staged,
in place of the proof that reads each written file inside the index lock;
today's proof stays wherever no staging index exists.
The decision record states the pick at
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4703-4707`,
the planning page carries the question and ranking at
`doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md:2341-2568`,
and the carry is built in
`package/git-policy/cli/src/the_background_commit_helper/landing_commits/index_reset_worktree_stat_carried.rs`.
Undoing it takes restoring today's read-and-hash proof for every landed path and removing the carry and its controls.

### Group 70

Class:
`ask`

#### Part 1: The two start bounds

#### Header: `start-bounds`

Seven Pi starts of 2026-11-26 ended without a run:
four stopped at the sops decrypt of the checkout's `.env.local.json`
(`SOPS_TIMEOUT_MS`,
15,000 ms,
`package/env-local-json/core/src/constants.ts:59`) before Pi was started,
and three stopped at the start-up answer bound
(`START_UP_ANSWER_MILLISECONDS`,
120,000 ms).
Each now leaves a line naming the wait,
its bound and how long it waited (`faa52ab2af`).
The entry says whether either bound changes needs a measurement under load;
the driver README names the bounds at lines 6378 and 6490
(`package/pi-shared/subagent-driver/README.md:6378,6490`).

Options:

- Keep both bounds until a measurement under load says otherwise:
  `SOPS_TIMEOUT_MS` stays 15,000 ms and `START_UP_ANSWER_MILLISECONDS` stays 120,000 ms;
  the wait lines already name the wait,
  bound and duration.
  Pros:
  nothing changes and the recorded values stay.
  Cons:
  the seven recorded failed starts stay unexplained until a measurement is taken.
- Measure both under load,
  then change whichever bound the measurement shows too short:
  run a measurement under load first,
  then set a bound from the slowest honest answer as the two `rustup` questions' 500 ms was set.
  Pros:
  a change would rest on a measurement rather than a guess.
  Cons:
  the entry says no measurement exists yet and the question cannot be settled before it.
- Raise both bounds by a named figure now:
  give the sops decrypt and the start-up answer more time without a new measurement;
  the entry gives no figure or measurement for this and says a measurement is needed before an option can be put.
  Pros:
  fewer starts would hit the bound on a slow host.
  Cons:
  the figure would rest on no measurement,
  against the entry's own statement.

Ranking:
Measure both under load,
then change whichever bound the measurement shows too short > Keep both bounds until a measurement > Raise both bounds now,
because a measured change keeps the honest-answer rule the other limits use,
keeping the bounds changes nothing while a measurement is still owed,
and raising now picks a figure no measurement supports;
the entry states no ranking.

#### Part 2: A summary for a start that stops before Pi starts

#### Header: `summary`

A start that stops before Pi starts writes no `summary.json`;
the entry says whether such a start should write one needs an end reason of its own.
The README's section "A start that ended without a run" describes the line such a start leaves and says a start that wrote no summary has nothing else to tell a caller how it ended
(`package/pi-shared/subagent-driver/README.md:6349-6365`).
The entry gives no options and no ranking for this part.

Options:

- Keep no `summary.json` for such a start (current):
  the start leaves its line in the run folder and what the launcher prints;
  the caller has no summary for a start that did not become a run.
  Pros:
  no new end reason is needed and nothing changes.
  Cons:
  a caller has no summary to read for that ending.
- Write a `summary.json` with an end reason of its own:
  a start that stops before Pi starts writes a summary naming its own end reason;
  stores a summary for such a start and adds an end reason.
  Pros:
  a caller reading summaries sees how the start ended.
  Cons:
  needs an end reason of its own and a reader that accepts it.

Ranking:
Keep no `summary.json` > Write one,
because the entry says writing one needs an end reason of its own and none exists yet,
while keeping no summary needs no new end reason;
the entry states no ranking.

Sources for Group 70:
entry `lines-2907-to-5576.md` lines 5258 to 5277;
`package/pi-shared/subagent-driver/README.md:6349-6365,6378,6490`;
`package/env-local-json/core/src/constants.ts:59`.

### Group 71

Class:
`a pick with the veto open`

Picked:
`LISTING_BOUND` stays 500 ms.
It stands at `package/cargo-shadow/cli/src/control_group_stop.rs:357` beside the round's measurement of the listing at 37.5 to 45.6 ms for a scope of three thousand threads,
and the entry records the pick in `Picks made, veto open`
(`doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-2907-to-5576.md` lines 5537 to 5542).
Undoing it takes changing the constant and its measurement control and README.

### Group 72

Class:
`a pick with the veto open`

Picked:
a notice's record outlives a line that could not be written;
the command is never held,
and the record stays until its line is known written,
so a person sees the notice on a later command.
It is built in commit `c95613e116` and stated in `package/git-policy/cli/SPEC.md:4191,11804`,
with the entry recording the pick
(`doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-2907-to-5576.md` lines 5543 to 5557).
Undoing it takes accepting the loss and correcting the first SPEC passage,
so the record goes when the line could not be written.

### Group 73

Class:
`ask`

This part covers unreadable shell aliases.

#### Header: `shell-alias`

In a repository that holds slot records,
the wrapper guards commands it reads,
but a shell alias (`!...`) that hides `git worktree remove` inside `eval` or `sh -c` cannot be read by the wrapper.
The wrapper's README still describes the current behavior:
every other shell alias runs as Git runs it,
with no guard
(`package/git-policy/cli/README.md:5165-5168`).
The first entry records the round ranking C > B > A and the coordinating session reading A as the only option closing the `eval` route and as consistent with the four answers of 2026-11-26 that refused every slot command the wrapper cannot prove;
A's price is refusing harmless aliases
(`doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-5577-to-8296.md` lines 5577 to 5623).

Options:

- A,
  refuse every shell alias the wrapper cannot read in such a repository:
  no alias reaches a slot command unread;
  also refuses harmless aliases such as `!sh -c 'git status'` in every repository the ZFS route has served.
  Pros:
  closes the `eval`,
  variable and script-file routes and matches the four answers refusing every slot command the wrapper cannot prove.
  Cons:
  refuses unrelated harmless aliases in every repository the ZFS route has served.
- B,
  refuse an alias whose value text names `worktree` with `remove`,
  `move` or `prune`:
  catches the spelled-out case;
  `eval`,
  a variable or a script file still hides the command,
  and an alias only mentioning those words is refused.
  Pros:
  leaves unrelated aliases working.
  Cons:
  does not close the `eval` route and refuses aliases that only mention the words.
- C,
  leave the alias to Git as now:
  unrelated aliases keep working;
  the spelled-out case still deletes a bound slot's registration.
  Pros:
  no change and all aliases keep working.
  Cons:
  a spelled-out alias can still delete a bound slot's registration.

Ranking:
A > B > C,
because A closes the `eval`,
variable and script-file routes that can reach a destructive slot command,
B catches only the spelled-out text and misses those routes,
and C leaves even the spelled-out route open;
this ranks by what each delivers against the slot-deletion risk and not by effort.

#### Part 2: `!` aliases stay unguarded

Class:
`a pick with the veto open`

Picked:
a `!` alias stays unguarded,
because Git runs it with its own folder first on `PATH`,
so the `git` inside it is real Git and not the wrapper.
It is present in the wrapper's behavior at `package/git-policy/cli/README.md:5113-5130`,
and the entry records the session taking it with the veto open
(`doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-5577-to-8296.md` lines 7078 to 7083).
Undoing it takes refusing all `!` aliases,
at the cost of breaking ordinary ones such as a pretty `log`.

Sources for Group 73:
entries `lines-5577-to-8296.md` lines 5577 to 5623 and 7078 to 7083;
`package/git-policy/cli/README.md:5096-5168`.

### Group 74

Class:
`ask`

#### Header: `after-bound`

After a step's bound has come and the stop was sent,
the kernel can still keep a child in uninterruptible sleep.
The current line in `scratch_step_notice_line.rs:87` still prints `it is stopped if it lasts N seconds in all` after the bound,
while the ordinary line says `40 seconds so far`,
so two lines in one terminal can contradict each other.

Options:

- A:
  the ordinary line says the stop happened and that the commit still waits for the kernel to let the child go;
  the person keeps a line per interval and stops reading a future-tense promise,
  at the cost of a second clock and more word cases.
  Pros:
  keeps the news and makes the line true.
  Cons:
  a second clock and more word cases.
- B:
  the notice thread says nothing more after the ceiling stood aside;
  one voice and less code,
  but the longest wait becomes silent,
  which the troubleshooting record associates with reading a hang.
  Pros:
  one voice and less code,
  and keeps truth.
  Cons:
  the longest wait becomes silent.
- C:
  change the promise's tense everywhere;
  one wording and no branch,
  but it still says `is stopped at 1 seconds` beside `40 seconds so far`.
  Pros:
  one wording and no branch.
  Cons:
  moves the contradiction rather than removing it.
- D:
  change nothing;
  two lines in one terminal contradict each other.
  Pros:
  no change.
  Cons:
  leaves the promise standing and contradicts the ordinary line.

Ranking:
A > B > C > D,
because A keeps the news and makes it true,
B keeps truth but drops the news,
C moves the contradiction,
and D leaves the promise standing.

Sources:
entry `lines-5577-to-8296.md` lines 5673 to 5681;
`package/git-policy/cli/src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/scratch_step_notice_line.rs:87`.

### Group 75

Class:
`ask`

#### Part 1: A push's step watch that cannot start

#### Header: `watch-start`

When a push's step watch cannot start,
the current code gives up and words the state from a flavor that tells a person a thread was refused when none was.
The proposal ranks A1 > A2 > A3.

Options:

- A1:
  wait bounded for a runtime that is coming,
  using `spawn_on_runtime_within`,
  and word the sentence from the flavor;
  keeps the watch's promise at up to one more second of waiting and needs a control with a build pause.
  Pros:
  keeps the watch's promise and words the state truly.
  Cons:
  up to one more second of waiting and needs a control with a build pause.
- A2:
  keep giving up at once and word the state from the flavor;
  no wait added,
  but a slow machine's first steps still run unannounced and are ended at their ceilings.
  Pros:
  no wait added and true words.
  Cons:
  a slow machine's first steps run unannounced and are ended at their ceilings.
- A3:
  leave the watch as it is and note the state;
  no behavior change,
  but it tells a person a thread was refused when none was.
  Pros:
  no behavior change.
  Cons:
  tells a person a thread was refused when none was.

Ranking:
A1 > A2 > A3,
because A1 keeps the watch's promise by a bounded wait,
A2 avoids the wait but leaves first steps unannounced,
and A3 reports a refusal that did not happen.

#### Part 2: Where the leftover scan runs

#### Header: `leftover`

The push's leftover scan names a program left behind,
and the proposal ranks B1 > B3 > B2.

Options:

- B1:
  move the scan off the answer's path and say the sentence later from the diagnostic queue;
  a push stops waiting up to two seconds,
  but the sentence can arrive after the answer or not at all.
  Pros:
  a push stops waiting up to two seconds.
  Cons:
  the sentence can arrive after the answer or not at all.
- B2:
  keep the scan and bound it tighter;
  names fewer holders on a loaded host.
  Pros:
  keeps the answer's path and a tighter bound.
  Cons:
  names fewer holders on a loaded host.
- B3:
  keep the answer as it is;
  honest but leaves the cost.
  Pros:
  honest and unchanged.
  Cons:
  leaves the up-to-two-second cost on the answer's path.

Ranking:
B1 > B3 > B2,
because B1 removes up to two seconds from the answer's path at the cost of a later or missing sentence,
B3 keeps the sentence on the answer but leaves the cost,
and B2 names fewer holders on a loaded host.

Sources:
entry `lines-5577-to-8296.md` lines 5682 to 5695.

### Group 76

Class:
`ask`

#### Header: `quota-line`

A check can pass while held at its CPU quota.
The counters are read either way,
and `package/git-policy/cli/bin/native-check-scope-bound-lines.ts` currently reports CPU quota only for a check that did not pass.
The proposal ranks A > B.

Options:

- A:
  print one line for a passed check with the share of periods it was held;
  a slow pass explains itself,
  but on a busy host most runs print it.
  Pros:
  a slow pass explains itself and tells a slow host from a slow check.
  Cons:
  on a busy host most runs print it.
- B:
  as now;
  a pass prints nothing more,
  so a pass several times slower says nothing about why.
  Pros:
  quiet passes.
  Cons:
  a pass several times slower says nothing about why.

Ranking:
A > B,
because the counters are read either way and the line tells a slow host from a slow check,
where B leaves a slow pass unexplained.

Sources:
entry `lines-5577-to-8296.md` lines 5773 to 5792;
`package/git-policy/cli/bin/native-check-scope-bound-lines.ts`.

### Group 77

Class:
`ask`

#### Header: `drive-names`

The repository link's messages and shared table still name this machine's drive (the 860 drive),
and new moved-aside copies still write that drive into their suffix (`.nvme-before-860-`).
`repository_link_check_walk.rs` and the shared table still name the 860 drive at
`package/git-policy/cli/src/repository_link_check/repository_link_shared_table.json`,
and the README names it at `package/git-policy/cli/README.md:2610-2618`.
`doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-5577-to-8296.md` lines 5847 to 5886 records the ranking A > B > C.

Options:

- A:
  both packages' messages and the shared table say `the drive recorded for this repository` and `the repository link`;
  the on-disk suffix stays;
  no message names one machine,
  but the suffix still does.
  Pros:
  no message names one machine while the old suffix stays readable.
  Cons:
  the suffix still names the drive.
- B:
  A and new moves write a suffix that names no drive,
  with both suffixes read;
  nothing new names the machine,
  at the cost of handling two names.
  Pros:
  nothing new names the machine.
  Cons:
  handling two suffix names.
- C:
  as now;
  the check is this machine's and says so,
  so another user of the wrapper reads about a drive they do not have.
  Pros:
  nothing changes.
  Cons:
  keeps a machine's drive in every user's messages.

Ranking:
A > B > C,
because the old suffix is on disk either way and B doubles what a reader must know,
while C keeps a machine's drive in every user's messages.

Sources:
entry `lines-5577-to-8296.md` lines 5847 to 5886;
`package/git-policy/cli/README.md:2610-2618`;
`package/git-policy/cli/src/repository_link_check/repository_link_shared_table.json`.

### Group 78

Class:
`a pick with the veto open`

This part covers the refusal sentence and the `Nothing` control.

Picked:
a `cargo-shadow` refusal for a scope the manager collected says what the next run does with the kept journal,
and the `Nothing` leftover has a race-independent control.
The refusal clause stands at `package/cargo-shadow/cli/src/journal_recover.rs:129` and `src/install.rs:354`,
and the control stands at `package/cargo-shadow/cli/src/control_group_stop_leftover_tests.rs:582`,
with `doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-5577-to-8296.md` lines 5895 to 5901 recording the veto-open pick.
Undoing it takes removing the kept-journal sentence and the race-independent control and returning to the state before the round after the `0.1.5-alpha.13` pass.

Class:
`ask`

This part covers the kept journal's notice and the dry run's settlement.

#### Part 1: A run that leaves a kept journal tells the person

#### Header: `kept-journal`

A `cargo-shadow` refusal can keep a journal.
A frozen run,
a pass-through command,
a fast-path run and `install --frozen-lockfile` can leave it silently;
the refusal words now state the rule and name the kinds,
and `package/cargo-shadow/cli/README.md:2231` says no run reminds the person of a kept journal it leaves.
The entry records the ranking A > C > B.

Options:

- A:
  a frozen run names each kept journal in one line;
  a frozen run already announces kept files there and the cost is one directory read.
  Pros:
  tells the person in a frozen run where a CI log is read.
  Cons:
  one directory read.
- B:
  a pass-through command does too;
  it has no such place today,
  so every `cargo fmt` would first walk up to find the catalog.
  Pros:
  tells the person on more commands.
  Cons:
  puts a directory walk and a line in front of commands that hand straight to `cargo`.
- C:
  as now;
  the journal can stay unnoticed through any count of such runs.
  Pros:
  no cost on pass-through commands.
  Cons:
  the journal can stay unnoticed through any count of such runs.

Ranking:
A > C > B,
because A tells the person in a frozen run where a CI log is read,
C leaves it unnoticed,
and B puts a directory walk and a line in front of pass-through commands that hand straight to `cargo`.

#### Part 2: A dry run settles a kept journal before it looks

#### Header: `dry-journal`

Both `--dry-run` forms currently settle a kept journal before they look:
they keep or replace the leftover lockfile and then restore what they snapshotted,
and the help of `install --dry-run` and `update --dry-run` says so
(`package/cargo-shadow/cli/README.md:611-623,673-675,2228-2231`).
The entry ranks A > B.

Options:

- A:
  a dry run reports the kept journal and what settling it would do,
  and changes nothing;
  dry then holds,
  at the price of a recovery that can describe without acting,
  a report about lockfiles a real run would first change,
  and losing the habit of clearing the journal with a dry run.
  Pros:
  running a dry run changes nothing.
  Cons:
  a recovery can describe without acting,
  the report describes lockfiles a real run would first change,
  and the habit of clearing the journal with a dry run is lost.
- B:
  as now,
  with the help saying so;
  the report is true of the settled state,
  but a person who ran it only to look gets a changed lockfile.
  Pros:
  the report is true of the settled state and the help says so.
  Cons:
  a person who ran it only to look gets a changed lockfile.

Ranking:
A > B,
because a person reaches for a dry run exactly when they do not want anything changed,
where B changes the lockfile for someone who ran it only to look.

Sources for Group 78:
entries `lines-5577-to-8296.md` lines 5895 to 5901,
6071 to 6116 and 6117 to 6158;
`package/cargo-shadow/cli/README.md:611-623,673-675,2198-2231`;
`package/cargo-shadow/cli/src/journal_recover.rs:129`.

### Group 79

Class:
`a pick with the veto open`

Picked:
a byte order mark at the start of a `uses` list is named,
with its place and the edit that removes it,
not stripped.
It was chosen for `0.5.2-alpha.20`,
merged as `2261d05b14`,
stands at `package/linter/monochromatic-lint/README.md:2719` and
`package/linter/monochromatic-lint/src/layout_finding.rs:174-191`,
and the entry ranks the taken way above stripping it
(`doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-5577-to-8296.md` lines 6320 to 6330).
Undoing it takes stripping one at the start so a Windows-editor file reads with no message,
changing the finding and its controls.

### Group 80

Class:
`a pick with the veto open`

Picked:
every shadow tool's refused start prints the exit status as `pnpm-shadow`'s does,
so a person meets the same lines whichever shadow refuses.
It is built in `package/pnpm-shadow/cli/README.md:392-425`,
`package/cargo-shadow/cli/src/refused_start.rs:582-597`,
`package/search-shadow/cli/src/refused_start.rs:586-593`,
`package/chromapm/cli/src/start_failure.rs:132-165`,
and the entry records the session taking it with the veto open
(`doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-5577-to-8296.md` lines 6706 to 6710).
Undoing it takes removing the status line or keeping it for `search-shadow` alone,
changing the shadow diagnostics a person reads.

### Group 81

Class:
`a pick with the veto open`

Picked:
`doctor` prints the checkout record the boot gate reads on a line of its own in its route section.
It follows the owner's choice 6 and the accepted "doctor prints the whole boot setup",
stands at `package/git-policy/cli/README.md:3765` and
`package/git-policy/cli/src/the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/checkout_record_checks.rs`,
and the determination of 2026-12-07T05:16:33-05:00 records it at
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:8643-8646`.
Undoing it takes removing that line from `doctor`'s route section,
changing the doctor output a person reads.

### Group 82

Class:
`a pick with the veto open`

Picked:
the Pi launcher does not wait for a new worktree's relink before it starts a run,
and prints the relink's state instead.
It stands at `package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.ts:329-334` and
`package/pi-shared/subagent-driver/README.md:2154-2165`,
and the determination of 2026-12-07T05:16:33-05:00 records it at
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:8647-8650`.
Undoing it takes waiting for the relink before the launcher starts a run,
which makes a run's start wait again.
