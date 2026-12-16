# Second pass of `monochromatic-cargo-shadow` 0.1.5-alpha.28, read on 2026-11-30

Second pass (same vendor),
not an independent review.

Unapproved and non-final.
A Claude Sonnet reader wrote this for the session that released the version,
and the session copied it here from scratch that expires,
with the paths under the home folder written `~`.
A round that mends a finding writes what it did under that finding's own heading and nowhere else in this file.
This round took five of the ten findings (L-1,
L-2,
L-4,
L-5 and L-6);
the other five (M-1,
M-2,
M-3,
L-3 and L-7) are as the reader left them,
and the owner declares completion.

## The read as its reader wrote it

## The reader's own title, and its status as it wrote it

**Unapproved and non-final.**
Written on 2026-11-30 by a same-vendor agent (Claude Sonnet) for the coordinating session.
Only the owner declares completion.
This read changed nothing in the repository and nothing on this workstation apart from this folder
(see the section "Side effects of the read").
Everything was read at the tag with `git show`,
`git grep` and an export of the tag's files into
`~/temp/agent/second-pass-of-cargo-shadow-0.1.5-alpha.28-2026-11-30/scratch/tag/` (`git archive`,
nothing checked out).
Nothing was built,
tested or started.
Where a sentence of this file says a control would go red or stay green with something taken out,
it was judged by reading and by `rg` over the whole crate unless it names a recorded red run.

## The two tags' commits

- `monochromatic-cargo-shadow-v0.1.5-alpha.27`:
  `c433e2eb03fc1557f63b7f2d49402f429ca4d6e8`,
  committed 2026-11-30T10:19:26Z (05:19:26-05:00),
  "chore(cargo-shadow/cli):
  release 0.1.5-alpha.27".
- `monochromatic-cargo-shadow-v0.1.5-alpha.28`:
  `682b2ad622dd5b63464917a6434aeb5c63175561`,
  committed 2026-12-01T00:47:19Z (2026-11-30T19:47:19-05:00),
  "chore(cargo-shadow/cli):
  release 0.1.5-alpha.28".
  Both tags are lightweight,
  so the tag and the commit are the same id.

The ten first-parent merges that touched the crate between them
(`git log --first-parent --merges <alpha.27>..<alpha.28> -- package/cargo-shadow/cli`):

- `f2dc275373` 2026-11-30T19:41:52-05:00:
  the sweep of empty scopes older than a grace (feature three of the brief).
- `5a531df0b6` 19:40:18:
  the shared arrival marker's reader finds fields by name.
- `2896816ee9` 19:22:23:
  search-shadow,
  a failed start says its cause (in this crate,
  42 lines in `src/shadow_identity/vetted_program.rs`,
  the shared folder).
- `f9c9ad9609` 15:01:22:
  the copies check holds the whole identity folder (`tests/shadow_identity_copies.rs` and one README passage).
- `7c85f16143` 15:01:11:
  `egrep` and `fgrep` run through the shadow;
  the marker gains `hop=` and `tool=`.
  In this crate it also changes `src/shim.rs`:
  the shim used to stop on any arrival marker and now stops only when the marker names the same tool,
  the hop cap (8) is reached,
  or the marker names no tool (`arrival_stop`).
  That is behaviour outside the brief's three features;
  I read it only as the marker's reader needs it (shared folder section).
- `17827df504` 13:59:53:
  every scope carries `RuntimeMaxSec=` (feature two).
- `89a56f082a` 12:15:04:
  a 29-line addition to one crate doc (`doc/the-route-question-that-is-asked-again-when-one-ask-fails.md`);
  the crate's code is untouched.
- `7714794e21` 08:32:53:
  a recovery stops the empty scope an open journal names (feature one).
- `b9fb9b8719` 08:13:42:
  the stop keeps waiting while every member left is killed and in an uninterruptible wait,
  up to `STALL_CEILING` (300 s).
- `3af4c49b64` 07:10:18:
  the answer to the alpha.27 read (`src/lean_mounts/absence.rs` and the pin readers).

The brief names three features and says the others only changed the shared folder.
Two of the others are crate behaviour that this release carries and that the brief does not list:
`3af4c49b64` (the lean pass's rule for a file system that is not mounted) and `b9fb9b8719` (the stall ceiling).
`3af4c49b64` decides the cleanup timer's bar,
so it is read for that purpose in the bar section.
`b9fb9b8719` is read only for its interplay with the new deadline.

## Summary

At the tag the three features do what the README says on their happy paths,
and I found no sequence in which any of them stops a unit that belongs to another account,
stops a scope that holds a member,
or waits without a bound on any single call.
The recovery stop is correctly confined:
it needs the workspace lock,
a cleared assessment of every open journal,
a recorded launcher shown gone,
a scope directory that reads `populated 0` in the recorded view,
and a name of the
shape `cargo-shadow-<token>.scope` taken from the journal's own record (`src/journal_abandoned_scope.rs`).
The sweep is a deliberate exception to "stop only what you started" and its guards are real
(`src/control_group_sweep.rs`),
but its age is computed on the wrong clock (M-1),
the deadline's one connecting line is held by no control (M-2),
and the lean pass still removes in fault states its own README says are not closed (M-3),
so the cleanup timer's bar is not met (and this read is not the bar's read of the lean pass:
it read that pass's mount rule and the release's lean diff,
not the whole pass,
and no dry run of alpha.28 exists to read).
There is no High finding:
the one result that would have been High,
a zero-match `systemctl --user show 'cargo-shadow-*.scope'` that exits non-zero and makes every ordinary run warn,
was checked against this machine's manager and exits 0 with empty output and empty standard error.
The two tests that failed in the sweep round's whole run are not this release's:
four records agree they are the Pi driver's old Node guard in front of `systemd-run`,
which the tag's tree has replaced by a shell.
Most of the rest is documentation that says more than the code does,
and branches no control reaches.

## Findings

No High finding.
Three Medium and seven Low.

### Medium

#### M-1, new in this release: the sweep reads a unit's age on a clock that counts suspend, from a stamp that does not

- Where:
  `src/control_group_sweep.rs:219` to `224` (`UPTIME_FILE`,
  "on the same clock the manager's own timestamps are on"),
  `:476` to `483` (`uptime.checked_sub(began)`),
  `:572` to `580` (`uptime_now`),
  `:592` to `602` (`uptime_from`).
- What goes wrong:
  `/proc/uptime` is "the uptime of the system (including time spent in suspend)" (`man 5 proc_uptime`),
  while `ActiveEnterTimestampMonotonic` is a `CLOCK_MONOTONIC` stamp (`man 5 org.freedesktop.systemd1`,
  the line that begins "ActiveEnterTimestampMonotonic ... contain CLOCK_REALTIME and CLOCK_MONOTONIC"),
  and `CLOCK_MONOTONIC` "does not count time that the system is suspended" (`man 2 clock_gettime`).
  After a suspend of total length D since boot,
  every unit's computed age is D seconds too old.
  Once D passes the grace of 10 s the grace is spent for every unit that is active,
  empty and has `pids.peak` 0,
  so the margin the README prices at 660 times the slowest healthy empty period
  (README,
  the sweep bullet,
  "the grace is 660 times") no longer stands between that unit and a stop.
  The committed table (`doc/the-empty-window-of-a-healthy-scope-measured-2026-11-30.tsv`,
  `firstPeak` column) shows 299 of 300 healthy starts with an empty group and peak 0 for 0.47 to 15.1 ms,
  so once the grace is void only `ActiveState` separates a healthy start from a leftover.
  That is safe only if the manager really makes a scope active after it has attached the launcher,
  a fact the README
  and the round take from systemd's source and that I could not re-read (see "Not verified").
  What is lost for certain is the stated,
  measured margin,
  and the error is in the direction that stops more.
- Latent here:
  read at review time on this boot,
  `/proc/uptime` 139905.86 and `CLOCK_MONOTONIC` 139905.88 and `CLOCK_BOOTTIME` 139905.88,
  so no suspend has happened on this boot.
- Held by no control:
  `the_age_of_a_unit_is_read_on_the_clock_this_machine_reports` (`src/control_group_sweep_tests.rs:601`)
  parses a captured line and asserts `uptime_now() > ZERO`.
- Mend:
  read "now" from `CLOCK_MONOTONIC` (for example `rustix::time::clock_gettime`) instead of `/proc/uptime`.

#### M-2, new in this release: nothing holds the line that turns a call's bound into the scope's deadline

- Where:
  `src/bounded_run.rs:474` (`let runtime_max = bound.scope_runtime_max();`) and `:485` to `491`
  (passed to `start_contained`),
  `src/bounded_run_start.rs:358` (`group.launcher(..., runtime_max)`),
  and `src/cargo_run.rs:228` (`limit: self.bound`).
- What goes wrong:
  every control of the deadline in `src/bounded_run/bound_and_error_tests.rs` builds its launcher by hand
  (`planned.launcher(...)` at `:169`,
  `:194`,
  `:211`) or starts a hand-built scope (`:277`),
  and `rg` over `src` and `tests` for `RuntimeMaxSec`,
  `scope_runtime_max` and `runtime_max` finds no test that reads
  the property off a launcher that `output_within` built.
  Replacing the value at `bounded_run.rs:474` with `Duration::MAX` leaves every control green (the clamp control
  at `:209` builds its own launcher),
  and a scope then has no real deadline,
  with nothing saying so.
  A smaller value at that line would end only the controls that run a scope past it.
  `a_cargo_call_s_launcher_carries_its_deadline_as_a_property` is named for a cargo call but passes
  `CARGO_CALL_SECONDS` itself (`:173`),
  not the bound `shadow_step.rs:656` hands the call.
- Mend:
  one control that runs a recording stand-in `systemd-run` through `output_within` and reads `RuntimeMaxSec=`
  off the argument log,
  the pattern `control_group_sweep_tests.rs` already uses for `systemctl`.

#### M-3, older (open since the alpha.25 reads), stands in this release: the lean pass removes in fault states its own README names as not closed

- Where:
  `src/lean_mounts/absence.rs:407` (`return Absence::Gone;` after every fact has been asked),
  README,
  the section "Keeping the build folders lean",
  the paragraph that ends "What it does not close" (about lines 1975 to 1990),
  and the wall-clock sentence (about lines 2485 to 2488).
- What goes wrong,
  state by state,
  is in the section on the cleanup timer's bar.
  In short:
  no record and a stray file standing on a bare mount point,
  a record written before the mount point existed,
  a path reached under another spelling,
  a mount point whose folder went with its dataset and no line names it,
  and a wall clock stepped two days forward,
  each remove what a person would keep.
  The owner's bar counts a removal in a fault state like any other,
  so this holds the timer.
- Mend:
  either close each named state or put each to the owner as an accepted limit,
  so the bar can be read against it.

Amended on 2026-12-01T06:15:07-05:00 for one state alone,
the time the answer is recorded at in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "Four answers of the morning of 2026-12-01":
a read that names an absence under a folder that holds entries and that no reading names as a mount point
names no removal that should not happen,
because the owner accepted that state as a limit and kept the rule,
and the state reads as gone with whatever stands on it.
The option's own text is what the yes covers,
and it says nothing changes in the code,
so the bar is amended for that one state and for no other.
Every other wrong removal still counts,
including the four the second-pass read of `0.1.5-alpha.29` names as High,
which no decision accepts and which a fix round mends:
a dated nightly weighed against the raw wall clock (H-1),
a path reached through a link to a folder below a recorded mount point (H-2),
a clock put back by less than the step counted (H-3),
and a clock record that cannot be read (H-4).
The whole amendment stands in the section "What the bar still lacks after this round" of
`package/cargo-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`.
This read's finding M-3 stands as the reader left it,
and the bar's other two parts stand where this read's verdict leaves them:
no installation or dry run of alpha.28 is on record,
and the read cannot serve as the bar's read of the lean pass.
A round wrote this note on 2026-12-01 and changed no code,
and no sentence the reader wrote is changed here.

### Low

#### L-1, new: the sweep stops any `cargo-shadow-*.scope`, and the shipped text does not say so

- Where:
  `src/control_group_sweep.rs:217` (`SCOPE_GLOB`),
  README 1557 to 1626.
- This crate's own suite plants real empty units under this account's manager named
  `cargo-shadow-test-<pid>-<n>.scope` (`src/control_group_retire_tests.rs:451` to `453`),
  waiting up to `PLANT_BOUND`
  (10 s,
  `:232`) and `STATE_WAIT` (20 s,
  `src/cgroup_test_support.rs`) on them;
  the integration tests run the built binary,
  whose `settings_for` is the production one (`:664`),
  so they sweep for real.
  Any alpha.28 run on the account (another session's `cargo`) and any of these tests can stop each other's units:
  a peak-0 unit older than 10 s at once,
  a unit that held a process as soon as it reads empty.
  So can a person's own `systemd-run --scope --unit=cargo-shadow-...`,
  and the probe units this repository's rounds make (`cargo-shadow-probe-<pid>`,
  `cargo-shadow-reexec-...` in `doc/planning/cargo-shadow-a-scope-unit-a-killed-shadow-leaves.md`).
  The sweep round's report (`~/temp/agent/<round>-scratch/keep/report.md`,
  section "What the exception still risks")
  names "a unit ... another tool made" and "a scope made in a slice other than this run's" as facts "stated in the code
  rather than the README";
  `rg` over the README,
  `control_group_sweep.rs` and its tests finds neither.
  The README says "units ... that an earlier run left",
  which the sweep cannot know.
- Mend:
  state both facts where the exception is stated,
  and give the suite's own units a name the glob does not match.

What this round did (commits `63975638dc`,
`a859907a63` and `d0c380001f`):
confirmed.
The pattern is the manager's own filter on the unit's name
(`SCOPE_GLOB` in `src/control_group_sweep.rs`),
so the question answers every loaded unit of that shape in this account,
and the sweep judges each one by the kernel's two files.
The suite does plant real units of that shape under this account's manager,
in `plant_loaded_empty_scope` (`src/control_group_retire_tests.rs`),
and a run of the binary on this account sweeps for real.

The README's bullet on the sweep now says both facts where the exception is stated:
what the pattern reaches (a person's own `systemd-run --unit=cargo-shadow-...`,
a probe of this repository's rounds,
and this crate's own suite's plants,
judged beside the package's own leftovers),
and that a unit of that shape whose directory is not in the slice this run is about to write in is listed and left.
The module doc of the sweep says the same.

The suite's units keep a name of that shape on purpose,
and this round did not rename them:
the recovery names a unit by the shape `cargo-shadow-<token>.scope` and nothing else
(`unit_name` in `src/journal_abandoned_scope.rs`),
so a plant the glob does not match is a plant the recovery could never stop,
which is what the last control of `journal_abandoned_scope_tests.rs` drives with the real manager.
The collision is what the README states,
and it stays open as a limit:
a concurrent run of the binary can stop a plant before the test that made it stops it itself.

Two controls hold the two sentences
(`src/control_group_sweep_tests.rs`):
`a_unit_of_this_shape_is_stopped_whatever_made_it` and `a_unit_of_this_shape_in_another_slice_is_listed_and_left`.

#### L-2, new: the "ordinary run says nothing" claim fails for a concurrent run that has just ended

- Where:
  `src/control_group_sweep.rs:325` to `328` (the held-a-process arm stops at once with no clock),
  the file's own `:195` ("0.7 ms to 307 ms to remove a group it had just heard empty"),
  README 1612 to 1613.
- What goes wrong:
  a second run's sweep that reads another run's scope in that window sees `populated 0` and a positive `pids.peak`,
  asks for the stop and prints "stopped the scope ... an earlier run left:
  its control group held
  a process and holds none now" about a run that is not earlier and that the manager was about to collect.
  No state is harmed:
  the owner's own stop reads an absent scope as empty once the namespace and the parent view match
  (`src/control_group_stop.rs:392` and `:512`).
  It is one wrong stderr line and one stop request in a busy machine's ordinary run.
- Mend:
  say so in the README,
  or word the line without "an earlier run left" for this arm.

What this round did (commit `63975638dc`):
confirmed.
The arm has no clock in it (`src/control_group_sweep.rs`):
a unit whose group once held a process and holds none now is stopped at once,
so a run that has just ended and whose unit the manager has not collected yet is stopped by the same arm.
What a person sees is one line on the standard error of the other run,
and it named the unit,
the arm's fact and a third thing the sweep cannot know:
that an earlier run left the unit.
The group is empty and the manager was about to free the unit,
so nothing is harmed;
the falsehood is in the sentence alone.

The line is now built from the fact that decided it and says nothing about whose run left the unit
(`stop_and_report` in `src/control_group_sweep.rs`),
and the README says that a run which has just ended is one of the units the sweep stops.
`the_line_for_a_group_that_held_a_process_does_not_claim_whose_run_left_it` is the control:
it is red with the old wording put back,
and green with the line as it ships.
A run of the built binary against a stand-in manager and a real planted group prints the new line,
and the same run with the old wording put back prints the old one.

#### L-3, new: the sweep and the recovery loop have a per-call bound and no bound on the total

- Where:
  `src/control_group_sweep.rs:286` to `345` (one `RETIRE_BOUND` per unit judged after one `SWEEP_BOUND`),
  `src/journal_recover.rs:358` to `360` (five seconds per scope per open journal),
  `src/bounded_run.rs:472` (the call's `deadline` is taken before `contain()` at `:484`,
  so the sweep is spent from the first call's own bound,
  60 s for a git call:
  `src/git_refs_environment.rs:127`).
- What goes wrong:
  a manager that answers the listing and then stalls on stops holds the first scoped call for
  `N` times the stop bound plus the reaping grace with nothing printed until the end,
  where `N` is the number of units judged;
  with leftovers from a state that also slows the manager (inotify exhaustion,
  the deadline's guest arm C) that is reachable.
  The README sentence "can hold a recovery for five seconds a journal" (line 1058) understates the recovery side.
  A unit the manager keeps refusing to stop is asked about again,
  with a new warning,
  by every run's sweep
  (`control_group_sweep.rs:543`);
  the recovery repeats it only while its journal is kept,
  because `recover_one` normally removes the journal after the step.
- Mend:
  one total budget for the sweep,
  and the README's "a journal" corrected to "a scope".

#### L-4, new: branches no control reaches

- Recovery step (`src/journal_abandoned_scope.rs`):
  a launcher recorded alive or unknown
  (`the_launcher_is_recorded_gone`,
  `:288` to `316`).
  A mutant that counts any launcher line as gone passes all fourteen controls of the step;
  the round's own red runs (`~/temp/agent/<round>-scratch/keep/guard-no-*.log`) cover the missing line,
  the member,
  the directory,
  the name and the exit-5 answer only.
  The step is also unread for an unreadable `groups` file (`:208` to `211`) and for the order the module doc claims
  (stop only after every open journal is cleared,
  `src/journal_recover.rs:339` to `359`):
  there is no control with two open journals,
  one uncleared.
  The real safety is the assessment gate of the recovery and the per-scope checks,
  so these are defence in depth.
- Sweep (`src/control_group_sweep.rs`):
  the stop refusal line (`:552` to `554`,
  promised by README 1610 to 1611),
  an unreadable `pids.peak` (`:319` to `322`),
  a stamp the clock cannot place (`:476` to `483`),
  the zero-uptime fallback (`:573` to `579`),
  a second `populated` re-read taken out alone
  (the round reports the member controls go red only when both guards are removed),
  and the production `settings_for`
  (`:664`),
  which the round names itself.
  `parse_listing` (`:415`) claims order independence at `:408` to `409` but starts a record only at `Id=`.
- Mend:
  one control for each;
  the live-launcher and unreadable-file cases are direct calls of the step with a planted journal.

What this round did (commits `63975638dc`,
`a52d58c514` and `a859907a63`):
confirmed,
branch by branch,
and every branch named below now has a control that was seen red with that branch broken.
The mutant the read names,
"any launcher line counts as gone",
now fails three controls of the step.

The recovery step (`src/journal_abandoned_scope.rs`,
its controls in `src/journal_abandoned_scope_tests.rs`):

- a launcher recorded alive:
  `a_scope_whose_launcher_is_recorded_alive_is_not_stopped`;
- a launcher that cannot be told (a process with another start time than the record's):
  `a_scope_whose_launcher_cannot_be_told_is_not_stopped`;
- a `groups` file that cannot be read:
  `a_journal_whose_groups_file_cannot_be_read_stops_nothing`.
  The read turns that failure into no records at all,
  and the control holds that outcome:
  a version that reported the file instead,
  or that stopped reading its lines never,
  would be caught;
  a version that reads the failure as `unwrap_or_default` produces the same silence and cannot be told apart by any
  control,
  which is a property of the branch and not of the test.
- the order the module doc claims,
  which is that the stop waits until every open journal of the workspace is cleared:
  `no_scope_is_stopped_while_any_open_journal_of_the_workspace_holds_a_writer` plants two journals,
  one of them holding a writer a person has to acknowledge,
  and asks that no unit is stopped.
  It is red with the stop moved above the gate.

The sweep (`src/control_group_sweep.rs`,
its controls in `src/control_group_sweep_tests.rs`):

- the stop refusal line:
  `a_stop_the_manager_refuses_is_one_warning_naming_the_command_that_ran`;
- an unreadable `pids.peak`:
  `a_unit_whose_group_has_no_peak_is_left_and_nothing_is_said`,
  and the README now states this branch where the sweep is described,
  which the read asked for in L-5;
- a stamp the clock cannot place:
  `a_unit_whose_stamp_the_clock_cannot_place_is_left`;
- the zero-uptime fallback:
  `an_uptime_nothing_can_be_read_from_stops_only_the_groups_the_kernel_proves_have_run`,
  which holds both ways a reading fails,
  a file that is not there and a file that holds no number;
- the second `populated` re-read taken out alone:
  `a_member_the_last_look_finds_is_not_stopped_over`.
  A fixture's kernel files cannot change between two reads of one sweep,
  so this one read is what `SweepSettings::last_look` exists for:
  the settings carry the read the step makes just before a stop,
  the binary passes the kernel's own `populated_at`,
  and the control passes one that answers a member.
  With the read taken out the control is red.
- the production `settings_for`:
  `the_settings_the_binary_sweeps_with_are_the_route_s_and_the_shipped_constants`.
  The production arm was the one place a regression could be silent in all three ways the read names
  (a grace of zero,
  an uptime of zero,
  a wrong slice),
  so the values the binary sweeps with are now assembled in `settings_of`,
  which that control reads,
  and the binary's own `settings_for` is one call of it.
- the parser's order claim:
  `the_answer_is_read_property_by_property_and_a_record_is_opened_by_its_own_id`
  holds that the three properties are read in any order inside a unit's record,
  and that a record is opened by its own `Id=` line,
  which is the order `systemctl show` prints them in.

Not taken by this round:
an acknowledged journal driven into the step,
and the killed-pair states the read lists under "Fault states of the scope work";
each needs a real manager or a killed run,
and neither is this round's to make.

#### L-5, new: documentation that says more than the code does

- README 1058,
  "five seconds a journal":
  per scope (L-3).
- README 1636 to 1638:
  "both the range and the median of the sweep arm sit inside the control's".
  From the committed tables the sweep arm's ratios run 0.713 to 1.661 and the control's 0.923 to 1.406,
  so the control sits inside the sweep arm,
  not the reverse:
  by range the two arms cannot be told apart,
  although the control added 300 ms to a call of about 390 ms.
  The medians recompute to 1.0045 (README 1.006) and 1.092 (README 1.156);
  the README takes the upper middle value.
  The conclusion the README draws,
  a cost bounded by one question of 5.7 ms median,
  rests on the isolated question table
  (recomputed 4.43 to 18.79 ms,
  median 5.72,
  README 5.8),
  not on the ratio.
- README 1620 to 1623 and `control_group_sweep.rs:32` to `35`:
  the residual risk (a starting launcher not attached ten
  seconds after the unit became active) contradicts the README's own mechanism (a unit is active only once attached);
  one of the two is wrong,
  and the safe direction is the one that is written.
- `control_group.rs:20`:
  the launcher line has no `RuntimeMaxSec=`,
  `--quiet`,
  limits or `--slice`.
- `bound_and_error.rs:63` to `72`,
  `bounded_run.rs:294` to `343` and guarantee A5:
  the deadline is the bound plus `REAP_BOUND` and `QUIESCE_BOUND` "the waits already spent at the end of every call",
  but the stop can wait up to `STALL_CEILING` (300 s) from its own start (`control_group_stop.rs:491`);
  the manager's deadline can pass in the middle of that wait (harmless:
  it signals members that are already killed).
- `control_group_sweep_tests.rs:11` cites `control_group_sweep_real_manager_tests.rs`,
  which does not exist at the tag.
- The sweep leaves a unit alone silently where `pids.peak` is missing (an older kernel,
  or a parent without the pids controller);
  the README states that case only for the end-of-run step.
- The whole-start median in README and `control_group_sweep.rs:190` is 20.7 ms;
  the committed table recomputes to 20.56 ms (the other figures,
  299 of 300,
  0.47 and 15.1 ms,
  median 1.03,
  ninety percent under 10.1,
  recompute exactly).
- Mend:
  correct each in place.

What this round did (commit `d0c380001f`):
confirmed,
item by item,
and corrected in place.

- The recovery's stop is bounded per scope a journal names,
  not per journal:
  the README's sentence says "five seconds for each scope a journal names" now,
  and the module doc of the step already said that (`ABANDONED_SCOPE_STOP_BOUND` with the loop around it).
- The containment of the ratios was the wrong way round.
  Recomputed from `doc/the-cost-of-the-sweep-measured-2026-11-30.tsv`
  (`statistics.median` of the `ratio` column) the sweep arm's median is 1.005,
  a mean of the two middle readings 1.003
  and 1.006,
  with a range of 0.713 to 1.661,
  and the positive control's median is 1.092,
  a mean of 1.028 and 1.156,
  with a range of 0.923 to 1.406,
  so the control's whole range sits inside the sweep arm's and,
  by range,
  the two arms cannot be told apart.
  The question table's median is 5.7 ms (5.719),
  not 5.8.
  The README now says that,
  and that what bounds the sweep's cost is the separate question table rather than a ratio.
- The residual risk contradicted the mechanism,
  and the mechanism was the right one.
  Read in the manager's own source at the version the README names
  (`src/core/scope.c` at `v262`,
  `scope_enter_running`):
  the processes are attached to the group first (`unit_attach_pids_to_cgroup`),
  a scope whose processes all left before that is refused outright
  ("No PIDs left to attach to the scope's control group,
  refusing."),
  and only then does the unit's state become running (`scope_set_state(s, SCOPE_RUNNING)`).
  So a unit that is active with an empty group has no program left to run,
  and the second shell's sweep cannot meet the first one's start.
  The README's residual-risk paragraph now says that,
  cites those lines,
  and names the one state the grace arm was written for,
  which is the already-exiting process of issue 6578 described in the same section.
- The launcher line of `src/control_group.rs` now carries `--quiet`,
  the inherited limits,
  `RuntimeMaxSec=`,
  `--unit=` and `--slice=`,
  and points at `ControlGroup::launcher` as the one place the words are written.
- The deadline is not a bound on the stop,
  and clause A5 said it was:
  `Bound::scope_runtime_max` and clause A5 now say that a stop whose members all wait on the disk goes on past
  `QUIESCE_BOUND` to `STALL_CEILING` (300 s),
  so the manager's deadline can pass inside that wait,
  which signals members this run has already killed and changes nothing a person reads.
- The citation of `control_group_sweep_real_manager_tests.rs` is gone:
  that file does not exist,
  no arm of this suite sweeps this account's manager,
  and the file's own header now says so and says where the one real-manager arm of the round that released the sweep
  is recorded.
- The `pids.peak` that is missing is now stated in the README's sweep bullet:
  the unit is listed and left,
  and nothing is said.
- The whole-start median is 20.56 ms over the 300 readings of the table
  (`fromSpawnToPopulatedMicros`),
  not 20.7,
  and `SWEEP_GRACE`'s doc says so.
- The parser's order claim is now the sentence the code keeps
  (`parse_listing`,
  and the control named under L-4).

Not taken by this round:
L-7's minimum manager version (it is the read's own item and it asks for a gate,
not a sentence this round's five findings cover).

#### L-6, new: the marker rule's text covers releases it cannot cover

- Where:
  the module doc of `src/shadow_identity/arrival_marker.rs` ("A later field keeps every release already
  installed working when it holds to four things").
- What goes wrong:
  three released copies read `hop=` and `tool=` with `rsplit_once`:
  `monochromatic-mpm-shadow-v0.2.7-alpha.30`,
  `monochromatic-pnpm-shadow-v0.1.3-alpha.3` and
  `monochromatic-search-shadow-v0.2.3-alpha.3` (each has `rsplit_once(" tool=")` and writes `hop=`;
  `cargo-shadow` alpha.28 and `mpm-shadow` alpha.31 read by name).
  For those three a field after `tool=` becomes part of the tool name (the same-tool stop never fires and only the
  hop cap of 8 ends a chain),
  and a field between the two makes `hop` unreadable (the start stops as an older release).
  No release writes another field today,
  so nothing misreads now.
- Mend:
  say the rule holds among releases that read by name and name the first of them in each tool.

What this round did (commit `5d01fd64c9`):
confirmed.
The three releases the read names read the marker's tail by cutting it at its last ` tool=` and then at its last
` hop=`,
checked at their own tags with `git show`:
`monochromatic-mpm-shadow-v0.2.7-alpha.30`,
`monochromatic-pnpm-shadow-v0.1.3-alpha.3` and `monochromatic-search-shadow-v0.2.3-alpha.3`.
`mpm-shadow` `0.2.7-alpha.31`,
the release after `alpha.30`,
reads the fields by name like this crate's alpha.28,
so the installed set holds both kinds of reader at once.

The rule's text in `src/shadow_identity/arrival_marker.rs` says whose releases it covers now:
the by-name readers (this release and `mpm-shadow` `0.2.7-alpha.31`),
and,
for the three tail-cutting releases,
what a third field would do to each of them
(a field after `tool=` joins the tool's name,
so the same-tool stop never fires there and only the hop cap ends a chain;
a field between the two makes the count unreadable,
so a start stops as one an older release made);
and it says that nothing writes a third field today.
It also says that when `pnpm-shadow` and `search-shadow` release a by-name reader,
this passage names their first one.

The four copies of the shared folder were changed together,
byte for byte,
and `shadow_identity_copies::every_shadow_crate_carries_the_same_files_in_the_identity_folder` passes.

#### L-7, new: the deadline has no manager-version gate

- Where:
  `src/control_group.rs:406`.
- `RuntimeMaxSec=` on a scope is "Added in version 244" (`systemd.scope(5)`,
  fetched from the current manual).
  The route refuses a kernel before 5.14 but names no manager version,
  and what a manager older than 244 does with the property (fail the start,
  or ignore it) was not determined here.
  A host with a 5.14 kernel and such a manager is unusual.
- Mend:
  state the minimum manager version in the README next to the kernel's.

## The cleanup timer's bar

### Where it is recorded, and its words

The unit is `cargo-shadow-lean.service`;
`cargo-shadow lean timer-install` still exists and now installs it
(README,
the section "Keeping the build folders lean",
about lines 2098 to 2104).
It is stopped and disabled:
the handover says so (`doc/handover/questions-for-the-owner.md`,
the entries beginning "The cleanup service is stopped and disabled" and "The service is disabled",
written at the time of the alpha.24 read),
and a read-only look at this account's manager at review time agrees
(`systemctl --user --no-ask-password is-enabled cargo-shadow-lean.service` answered `disabled`,
`is-active` answered `inactive`;
the `.timer` unit answered `not-found`,
which fits the README's account that the install removes it).
The bar is recorded in three places of `doc/decision/`;
the third governs.

1. `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
    "What ends the wait":
   "The service goes on when all of these hold,
    and the owner is asked again when the third does not:
   the next release of `cargo-shadow` is installed;
   its dry run in the service's own mode lists neither of the two named trees;
   neither that dry run nor that release's second-pass read names another removal that should not happen."
2. `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    section "The cleanup service:
    'Stay off for now (Recommended)'":
    the owner chose it,
    and the record says
   "So the earlier condition stands,
    now named for `0.1.5-alpha.27`:
   installed,
    a dry run that lists neither tree,
    and a read that names no removal that should not happen;
   all three and the session turns the timer on,
    any one missing and the owner is asked again."
3. The same file,
    the section "The cleanup timer's bar:
    'Keep the bar,
    ask less (Recommended)'":
   "the timer stays off.
    Every finding goes to a fix round and a new alpha,
    as now.
   I turn the timer on when a release is installed,
    its dry run lists neither tree,
   and its read names no wrong removal in any state,
    fault states included.
   I stop asking after each read:
    I ask again only if the pool passes 75% full (it is at 63%) before that day."
   The owner chose it,
    and the record says:
    "So a removal a read names in a fault state holds the timer as any other does,
    and the session no longer asks after each read."
   Its question stated "that three reads in a row had each named new removals that should not happen,
    each only in a fault state" and "that the loss in either state is a toolchain download or a rebuild".

Two points about the words.
The bar's object is a removal by the lean pass (build trees,
build units,
run records,
dated toolchains,
container images and volumes),
not a stop of a scope unit;
the three features of this release stop units and remove no build folder,
and `src/lean_*` are untouched by them.
And the bar has three parts,
not one:
a release installed,
a dry run on the real build folder that lists neither of the two named trees,
and a read that names no wrong removal in any state.

### The three parts for this release

- Installed:
  not shown by anything I could read.
  `~/temp/agent/release-cargo-shadow-0-1-5-alpha-28-2026-11-30.log` is zero bytes,
  and I did not run the tool.
- Dry run on the real build folder:
  not shown.
  `~/temp/agent` holds a dry-run log for alpha.27 (`cargo-shadow-alpha-27-lean-dry-run-2026-11-30.log`) and none for
  alpha.28,
  and alpha.28 differs from alpha.27 in `src/lean_mounts.rs`,
  `src/lean_mounts/absence.rs`,
  `src/lean_mounts/remembered_mount_points.rs`,
  `src/lean_run/toolchain_step.rs` and `src/lean_rustup_toolchains/pins.rs`.
- The read:
  this one,
  which names removals (M-3) and is not a read of the whole lean pass (see the verdict).

### Fault states of the removal, which decide the bar

Each state:
what the alpha.28 lean pass does,
and what shows it.
The states that have controls (from "A mount point is mounted now" through "No record and an empty base") are the ones the answer to the alpha.27 read built
(`package/cargo-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
section "The alpha.27 read",
the list that begins "The record names a mount point a file system is mounted at now").
I matched the controls to the states by their names,
and read the bodies of two of them only
(`src/lean_mounts_tests.rs:504` and `src/lean_rustup_toolchains_tests.rs:1929`).
I read the release's lean diff in code (`lean_mounts.rs`,
`remembered_mount_points.rs`,
`toolchain_step.rs`,
`pins.rs`,
`pin_sources.rs`,
comments stripped) and `absence.rs` in full;
it is small and does what the README says.
I did not read the tree,
unit,
run-record or Podman passes,
and I ran no dry run.

- A mount point is mounted now and a workspace below it is gone:
  removes,
  which is right
  (the control arm that proves a fixture can remove).
  Shown by `src/lean_mounts_tests.rs:504` (`a_mounted_folder_above_a_stray_folder_is_still_a_folder_a_workspace_was_deleted_from`,
  which asserts `Absence::Gone` and `confirmed_gone`,
  so the rule and not the removal end to end),
  `src/lean_rustup_toolchains_tests.rs:1929` (`a_build_base_a_file_system_is_mounted_at_is_judged_as_before`),
  and the fixtures of the alpha.27 section (a released binary and the round's build).
- A bare mount point,
  or one holding one file,
  that the record names:
  keeps (`absence.rs:360` to `367`).
  Shown by the fixtures of that section and,
  by name,
  `src/lean_mounts_tests.rs:527`
  (`a_folder_that_is_there_is_a_file_system_nothing_is_mounted_at_when_a_pass_saw_it_mounted`).
- A folder something recreated,
  or a stray folder,
  stands in a mount point that is away:
  keeps (`absence.rs:379` to `393`).
  Shown by name by `src/lean_mounts_tests.rs:378`,
  `:405` and `:428`
  (`a_recorded_mount_point_under_a_stray_folder_...`,
  `a_recorded_mount_point_several_folders_above_a_stray_folder_...`,
  `a_registered_mount_point_above_a_stray_folder_..._keeps_an_absence_unconfirmed`) and `tests/lean.rs:843`
  (`a_mount_point_a_pass_saw_mounted_keeps_a_tree_whose_workspace_lies_below_a_stray_folder`).
- The build base holds a recreated `toolchain/` folder,
  or its folder went with the dataset:
  keeps every dated nightly
  and names the base (`pin_sources.rs`,
  the `base_absent` guard in `pins_in_workspaces_of`).
  Shown by name by `tests/lean.rs:895` (`a_build_base_a_pass_saw_mounted_retires_no_nightly_while_it_holds_a_recreated_folder`),
  `src/lean_mounts_tests.rs:451` (`a_recorded_mount_point_that_is_not_there_at_all_keeps_an_absence_below_it_unconfirmed`)
  and the fixtures of the alpha.27 section.
- The record,
  the register or the mount table cannot be read:
  keeps (`absence.rs:300` to `304`,
  `:344` to `349`).
  Shown by name by `src/lean_mounts_tests.rs:578` and `:605` (the two `..._could_not_read_answers_the_question_about_a_folder_that_is_there`),
  `src/lean_rustup_toolchains_tests.rs:1893` (`a_build_base_whose_record_could_not_be_read_keeps_every_dated_nightly`)
  and `tests/lean.rs:953` (`a_pass_keeps_the_mount_points_it_reads_and_prints_the_note_of_a_record_it_could_not_read`).
- No record and an empty base:
  keeps (`absence.rs:401` to `406`).
  Shown by name by `src/lean_rustup_toolchains_tests.rs:1952` (`a_build_base_that_is_not_confirmed_gone_keeps_every_dated_nightly`)
  and the fixtures of the alpha.27 section.
- Not closed,
  and removing:
  the mount point that neither the register nor the record names,
  where no pass ever saw a file system mounted.
  The README says it "still reads as gone with whatever stands on it" and that the record closes it "on any machine
  whose passes ran while the file system was mounted,
  which is every pass but the first after an outage here";
  the alpha.27 section says "No record and a stray file stands at the mount point:
  both remove.
  ... it is still open."
  The code that removes is `absence.rs:407`.
  No control can show a state that was never seen mounted;
  the section's own fixture states it.
- Open and removing,
  as the README states:
  a record written before the mount point was made (the alpha.27 section:
  "both remove"),
  a path reached under a spelling the mount table does not use (not matched with the record at all,
  Low 3 of that read,
  left),
  a mount point whose folder went with its dataset and that no line of the record names (README,
  "reads as gone"),
  and a wall clock stepped two days or more forward,
  which puts every unit past its bar at once (README,
  the sentence that begins "Its bar is the shortest in the tool").
- Keeps and stays stuck,
  not a wrong removal:
  a folder that will never hold a file system again (Low 4,
  left).

### Fault states of the scope work, which the brief asks for

These are not removals of the bar's kind,
but each is a state in which this release stops a unit or leaves one.

- Killed before the route,
  the sweep or the journal record:
  nothing is started,
  no unit.
  A stop the sweep had sent is the manager's and completes.
  No control;
  by reading (`bounded_run_containment.rs:389` to `407`).
- Killed after the scope record is synced and before the launcher is spawned:
  the journal names a scope that was never made and records no launcher;
  the recovery asks for `cargo-shadow acknowledge`,
  and the new step does nothing.
  Shown:
  `a_launcher_that_has_not_made_its_scope_yet_is_not_read_as_a_run_that_ended` (`round_nine_tests.rs`,
  older) and the new `a_scope_with_no_launcher_line_is_not_stopped`.
- Killed between the spawn and the launcher line (the line is appended without a sync and can be lost):
  the same recovery answer,
  and a unit the manager made stays for the sweep or the deadline.
  Not shown by any control;
  by reading (the record is appended at `bounded_run_start.rs:355`,
  the spawn is `:371`,
  the launcher line is `:376`).
- The shadow and its launcher both killed,
  the scope present and empty,
  the launcher line present:
  the next recovery in the workspace stops the unit,
  once,
  bounded at 5 s.
  Shown by `a_scope_whose_launcher_is_gone_and_which_is_empty_is_stopped_once`,
  the round eleven control with a recording stand-in,
  and `a_real_scope_under_this_account_s_manager_is_stopped_by_the_recovery` (a real unit planted by adopting a zombie,
  the real `systemctl`,
  the real recovery).
  Not shown:
  a real killed pair;
  the planted unit is the state made on purpose.
- The same,
  with the scope not yet made when the recovery looks:
  the journal is final and removed,
  and a unit the manager makes afterwards from the queued request has no journal.
  The sweep (after the 10 s grace) or the deadline ends it.
  Not shown by any control;
  by reading.
- An open journal with a member,
  a live launcher,
  or an uncleared assessment:
  the whole workspace recovery stops and the new step is not reached (`journal_recover.rs:343` to `347`).
  Shown for the member in the step (`a_scope_that_holds_a_process_is_not_stopped`) and by the older assessment controls;
  the step's own live-launcher guard is not shown (L-4).
- An open journal a person acknowledged:
  the step still needs launcher gone and scope empty;
  no control drives an acknowledged journal into the step.
- Killed inside the 5 s stop:
  the manager finishes the request;
  the journal stays open;
  the next recovery finds the scope absent.
  By reading;
  no control.
- The run ended normally and the manager lost the empty notification (the journal is already settled and removed):
  the next scoped run on the account stops it at once if `pids.peak` is positive,
  after 10 s if it is zero;
  otherwise the deadline ends it,
  at most 1810 s for a cargo call.
  Shown:
  the sweep controls over a stand-in manager and a stand-in slice;
  the peak-0 arm against a real manager by hand
  (`the-end-to-end-arm-2026-11-30.txt` in the round's scratch folder,
  which expires);
  the lost-notification state itself in the guest,
  where the deadline ended it.
  Not shown:
  the sweep run against a real lost-notification unit (peak positive).
- Members held at any age:
  never stopped by the sweep or the recovery;
  ended by the deadline at the call's bound plus 10 s.
  Shown:
  `a_scope_that_holds_a_process_is_never_stopped_whatever_its_age` (green with either guard,
  red only with both removed) and the host probe of the deadline ending a `sleep 60`.
- Members that cannot be killed (an uninterruptible wait) at the deadline:
  the run's stop waits to the ceiling and refuses;
  the manager's deadline can pass during that wait.
  Not shown together by any control;
  by reading,
  harmless.
- The manager unreachable:
  one warning from the sweep,
  one from the recovery step,
  neither stops the run.
  Shown:
  `the_manager_that_cannot_be_reached_leaves_every_unit_and_prints_one_line`,
  `a_manager_that_cannot_be_reached_is_one_warning`,
  `a_manager_that_is_not_installed_is_one_warning`.
- Another account's unit,
  a unit of another kind,
  a unit in another slice,
  a reboot between run and recovery:
  another account's manager is never asked (`--user`);
  a name not of the shape `cargo-shadow-<token>.scope` is never
  stopped by the recovery (`a_journal_naming_a_unit_of_another_kind_asks_nothing`);
  a unit in another slice is listed
  and left (`control_group_sweep.rs:306` to `313`);
  after a reboot the 128-bit token (`control_group.rs:307`) names no directory in the new boot,
  so the step finds the scope absent.
  The unit of another kind in the sweep is held by the glob only (`a_unit_of_another_name_is_never_stopped`);
  a unit of the same name made by another tool is stopped (L-1).
- The weaker path (no scope available):
  no sweep (it runs only on the scope branch of `contain`,
  `:392` to `403`) and no deadline;
  unchanged.

### The verdict

The bar is not met:
no installation or dry run of alpha.28 is on record,
and the lean pass still removes in the fault states named under "Not closed,
and removing" and "Open and removing" (no record with a stray file on a bare mount point,
a record older than the mount point,
a path under another spelling,
a mount point whose folder went with its dataset,
a clock stepped forward).
If the owner accepts those states as limits,
this read still cannot serve as the bar's read of the lean pass:
it covers the release's mount rule and lean diff,
not the whole pass,
and it was made without a dry run of the release.

## What the docs say against what the code does

The crate has no `SPEC.md`.
The sentences about scopes,
deadlines,
recovery,
the sweep and the timer are in `README.md` (the bullet that begins "A
killed wrapper's cargo is found another way" and the sweep bullet in "Limits",
the section "Keeping the build folders lean") and in `doc/planning/cargo-shadow-guarantees.md` (clause A5).
True at the tag,
with the deciding line:

- The launcher carries `--property=RuntimeMaxSec=<deadline>` (README 762):
  `control_group.rs:406`.
  Its value is the call's bound plus `REAP_BOUND` and `QUIESCE_BOUND` (README 768 to 771,
  1135 to 1137):
  `bound_and_error.rs:80` to `92`.
  "A cargo call's bound is 1800 s today,
  so its scope's deadline is 1810 s" (1138):
  `cargo_run.rs:152`,
  `shadow_step.rs:656`.
- The failed state with `Result=timeout`,
  the manager's two lines,
  the unload by `--collect` (1140 to 1146):
  the guest record's journal lines and the host probe.
- A span the parser cannot hold is clamped (1147):
  `control_group.rs:234` and `:263`;
  the accepted and refused values are in the guest record.
- "A program left in a scope whose shadow was killed alone keeps running there ... the deadline is what ends it" (1149 to 1152):
  shown by the host probe (a `sleep 60` ended at a 4 s deadline,
  launcher status 143),
  not in the guest,
  as the guest record itself says in "What was not shown";
  the manager's two journal lines (README 1143 to 1146) are in the guest log for the empty unit.
- The recovery stop (1032 to 1055):
  launcher recorded gone,
  directory present,
  `populated 0`,
  one `systemctl --user --no-ask-password stop <unit>`,
  5 s,
  exit 5 silent,
  one warning with the command and "not shown to have happened",
  the recovery goes on:
  `journal_abandoned_scope.rs:246` to `316`,
  `:399` to `463`,
  `retire_unit` in `control_group_retire.rs`.
  "One line names a unit that was stopped,
  and nothing is said when ..." (1050 to 1055):
  matches the arms at `:438` to `460`
  and the silent `continue`s.
- "What the recovery reaches is what an open journal names" (1059 to 1064):
  `journal_recover.rs:326` to `334` (done
  journals are only finished) and `bounded_run_start.rs:355` (a record is written only when a journal scope exists).
- The sweep:
  before a run's first scope,
  once per process (1557 to 1560):
  `bounded_run_containment.rs:402`,
  `control_group_sweep.rs:635` to `645`;
  the two arms (1569 to 1583):
  `:325` to `328` and `:505` to `523`;
  the single manager question (1593 to 1598):
  `:363` to `377`;
  the stop through `retire_unit` (1599 to 1602):
  `:543`;
  the three kinds of line (1603 to 1613):
  `:294`,
  `:547`,
  `:553`;
  a manager that cannot be reached never stops a run
  (1614):
  `:289` to `298`.
  The figures 299 of 300,
  0.47 and 15.1 ms,
  median 1.03,
  10.1 ms,
  4.3 to 163 ms recompute exactly from the committed table.
- The cleanup timer:
  "stopped and disabled",
  the bar's words (this review's bar section).

Not true,
or not as stated:

- README 1058,
  "five seconds a journal" (per scope,
  `journal_abandoned_scope.rs:405`;
  L-3,
  L-5).
- README 1612 to 1613,
  "nothing at all otherwise,
  which is the ordinary run" (L-2).
- README 1620 to 1623 against 1576 to 1580 (L-5).
- README 1636 to 1638,
  the containment of the ranges (L-5).
- README 1557 to 1559,
  "an earlier run left" as a fact about what the sweep stops (L-1).
- `doc/planning/cargo-shadow-guarantees.md`,
  clause A5:
  "the deadline lies after the call's bound by the waits that end of
  the call already takes" omits the stall ceiling (L-5),
  and the document has no clause for the recovery stop or the sweep,
  the two places where the package stops a unit it did not just start.
- `control_group.rs:20`,
  `control_group_sweep_tests.rs:11`,
  `control_group_sweep.rs:408` (L-5).
- README 1074,
  "about 130 KiB of the manager's memory",
  and the census behind it (12 of 11,360) are from the planning record and were not re-measured.

## Tests

### The recovery stop

- Held by:
  the fourteen controls of `src/journal_abandoned_scope_tests.rs` (stopped once;
  a held scope;
  no unit named;
  another kind;
  exit 5;
  manager unreachable;
  manager not installed;
  name shapes;
  no launcher line;
  directory gone;
  another view;
  a refusal then a stop;
  a scope listed twice;
  one real unit under the account's manager),
  and the round eleven control that now hands in a recording stand-in
  (`round_eleven_tests.rs`,
  the diff of the merge).
- Would each go red with the behaviour taken out:
  by the round's own red runs,
  yes for the step stubbed out (three of the eight controls it had then went red,
  the real-manager one among them) and for removal of each of five guards
  (`~/temp/agent/cargo-shadow-cli-a-later-runs-recovery-stops-the-empty-scope-an-earlier-runs-open-journal-names-scratch/keep/`,
  `red-the-step-stubbed-out.log`,
  `guard-no-launcher-guard.log`,
  `guard-no-member-guard.log`,
  `guard-no-directory-guard.log`,
  `guard-no-name-guard.log`,
  `guard-no-answer-guard.log`);
  by reading,
  yes for the view control,
  the two-scopes control and the listed-twice control.
  The wiring in `recover_messages` is held by the real-manager control and the round eleven control:
  removing the call at `journal_recover.rs:359` fails both.
- No control reaches:
  a live or unknown launcher inside the step,
  an unreadable `groups` file,
  the order of the gate,
  an acknowledged journal (L-4).

### The deadline

- Held by:
  five controls in `src/bounded_run/bound_and_error_tests.rs`:
  the rule (`:155`),
  a cargo call's launcher argument (`:167`),
  microseconds kept (`:190`),
  the clamp (`:209`),
  and one real scope ended at its deadline (`:271`).
  The launcher's other tests (`inherited_limits_tests.rs`) now read `RuntimeMaxSec` in the exact argument list.
- Red with the property removed:
  by reading,
  the rule control fails if `scope_runtime_max` changes,
  the argument controls fail if `runtime_max_property` or the `launch.arg` at `control_group.rs:406` goes,
  and the real-scope control fails if the property is not applied.
  The round's report (`~/temp/agent/cargo-shadow-cli-every-scope-carries-a-deadline-the-user-manager-enforces-shown-in-a-guest-against-a-user-manager-scratch/keep/report.md`)
  records the five red then green;
  I did not re-read each log.
- No control reaches:
  the wire from the bound to the launcher (M-2),
  the stall ceiling's interplay,
  and a manager older than 244 (L-7).

### The sweep

- Held by:
  thirteen controls in `src/control_group_sweep_tests.rs` and three in
  `src/control_group_sweep_reports_tests.rs` (what a person sees on standard error,
  each in a child process).
- Red with the guard taken out:
  from the round's report (section "Each control,
  red first and then green"):
  the held-a-process arm,
  the grace,
  the glob and the already-collected answer each go red alone;
  the "holds a member" control goes red only when both member guards are removed,
  so the re-read taken just before the stop is held by nothing on its own (L-4).
  I did not re-run these.
- No control reaches:
  the refusal line,
  an unreadable peak,
  an unplaceable stamp,
  zero uptime,
  the production `settings_for`,
  and the clock (L-4,
  M-1).
  The round's own end-to-end arm against a real manager (peak 0) is a scratch record that expires,
  and `a_run_sweeps_before_it_asks_for_its_own_scope` (`:615`) drives the wiring with the test build's override.

### The two tests that failed once in the suite, and `settings_for`

The two are `bounded_run::bounded_run_tests::large_input_and_output_do_not_deadlock` (65536 of 1000000 bytes) and
`quiescence_failure_tests::arguments_that_systemd_run_reads_as_a_grammar_reach_the_program_unchanged` (`\xff\xfe` as two U+FFFD).
From the source:
the crate starts `systemd-run` by bare name,
resolved on `PATH`
(`control_group_route_settings.rs:109`),
so a `PATH` that begins with a stand-in decides what the two tests run.
The Pi driver puts stand-ins for `systemctl` and `systemd-run` first on a run's `PATH`
(`package/pi-shared/subagent-driver/src/environment-of-a-run.ts:103`),
and at the time of the sweep round's session the
stand-in was a Node program that handed the real tool its words through `process.execve`
(`the-call-a-stand-in-runs.ts`,
the line that calls `process.execve`).
Node turns every non-UTF-8 byte of `process.argv` into U+FFFD,
and an `execve` from Node cannot carry a `Buffer`;
and touching a Node stream sets `O_NONBLOCK` on the descriptor the caller shares,
so `cat` read one pipe buffer
(65536) and stopped with `EAGAIN`.
Four records agree,
each measured:
the sweep round's own report (both tests pass with `/usr/bin` first),
commit `953ab26a39` (1209 passed with a folder of real links first),
the round that diagnosed it
(`~/temp/agent/cargo-shadow-two-tests-that-fail-when-the-suite-runs-inside-a-round-pass-or-are-shown-to-catch-a-real-defect-scratch/keep/report.md`,
eight arms),
and the deadline round (six tests pass with the guard folder off `PATH`).
The fix on `main` is a shell in front of the Node entry:
landed `9741f787ee` (06:03:27),
reverted `21b7a11d62`
(07:27:53),
re-landed `0de5309d61` (07:50:13) and hardened by `c542b772c9` (08:44:01),
all ancestors of the tag,
and the tag's tree has `the-call-a-stand-in-passes-on.ts`.
The sweep round measured its empty window at 07:44 to 07:46 and its report says its inherited `PATH` still began
with the Node stand-ins,
so its session was armed before the re-land,
which agrees with the dates.
`c542b772c9` records a different failure of the shell guard (a run armed inside another run's environment,
the readiness ask unanswered for 10 s and read as "no user manager");
the sweep round's symptoms,
65536 bytes and two U+FFFD,
are the Node entry's and not that one.
So the cause is not this release's.
I did not read the two test bodies and did not run either test behind the shell.

`settings_for` (`control_group_sweep.rs:664`):
the production arm has no control;
the test build's override is what every control drives.
What a regression there could do:
`grace` at zero would stop peak-0 units at once (their only guard becomes `active`),
`uptime` at zero would stop only the held-a-process arm,
a wrong `slice_dir` would leave every unit alone.
All three are silent.

## The shared folder

At the tag the four copies are byte identical:
for each of `package/{cargo,mpm,pnpm,search}-shadow/cli/src/` the seven files `shadow_identity.rs` (blob `bcd4156a79`),
`shadow_identity/arrival_marker.rs` (`6505b72f3d`),
`elf_section.rs` (`70df2a6b6c`),
`identity_text.rs` (`9fe0377d7d`),
`launcher_chain.rs` (`d701e57532`),
`same_file.rs` (`1eb681fe04`) and `vetted_program.rs` (`040e55f000`) have the same blob id in all four crates
(`git ls-tree -r`,
read at the tag;
I did not run `tests/shadow_identity_copies.rs`).
This is the tree,
not the releases:
the latest released tags of mpm-shadow (alpha.30),
pnpm-shadow (alpha.3) and search-shadow (alpha.3) carry the older reader (L-6).

The reader (`arrival_marker.rs:228` to `450`,
`parse_arrival` at `:454`):

- `alpha.28`'s writer format is `"{word} {pid} {birth} {identity} hop={hops} tool={tool}"` (`:205`);
  the fields did not exist in cargo-shadow before this release (alpha.27 has no `hop=`),
  so no installed cargo-shadow reads an alpha.28 marker as anything but "an older release" and stops,
  as before.
- The reader splits the tail into words,
  takes a word with an `=` and a non-empty key as a field,
  and appends plain words
  that follow a field to that field's value.
  Identity text is the package name and its version (`identity_text.rs`),
  which has no `=`,
  so the identity is never cut.
- Cannot misread:
  a duplicate `hop` or `tool` makes the whole marker unreadable,
  which stops the start
  (the safe direction);
  a non-numeric `hop` the same;
  a missing field the same;
  an unknown field before or after `tool` does not change the name or the count (tested for both placements).
- Can read a name other than the written one:
  a bare word placed after a field's value joins that value,
  so a writer
  that appends a plain word after `tool=` changes the tool name and the same-tool stop does not fire;
  the hop cap of 8 still ends the chain.
  The module doc forbids the plain word,
  and the tests cover the equals sign and the space inside a tool name,
  the duplicate,
  and both placements of an unknown field
  (`a_field_a_later_release_appends_after_the_tool_name_still_names_this_tool`,
  `a_tool_name_holding_a_space_or_an_equals_sign_is_read_up_to_the_next_keyed_field`).

## Not verified

- Whether alpha.28 is installed and whether a dry run of it exists:
  the release log is zero bytes and no alpha.28 dry-run log is in `~/temp/agent`;
  I did not read the installed binary's version,
  which would have started the tool.
- The manager's order of events (`scope_enter_running` attaches before the unit is `active`,
  `src/core/scope.c` at 262.2):
  taken from the sweep round's report.
  My own fetch of systemd's source was cut off before the code I wanted,
  and I did not use it.
  The sweep's design and its residual-risk paragraph (L-5) both depend on this fact.
- That `systemctl --user show 'cargo-shadow-*.scope'` lists units in the order the parser needs (`Id` first) on a manager
  with several:
  the end-to-end arm listed three correctly;
  no control covers it.
  The zero-match case I ran once on this machine's manager:
  exit 0,
  empty output,
  empty standard error (there was no such unit loaded).
- The behaviour of a manager older than systemd 244 given `RuntimeMaxSec=` on a scope (L-7).
- The lean pass beyond its fault-state rule:
  I read `absence.rs`,
  the README passages and the test names of `3af4c49b64`,
  not the whole diff,
  not the pin readers,
  not the dry run's content.
  The stall ceiling merge `b9fb9b8719` I read only for the constant,
  the notice and the interplay with the deadline.
- That the two failing tests pass behind the tag's shell guard:
  by the records only.
- The `systemd 259` guest facts and the host probes are the record's;
  I re-read their text only.
- Anything in `doc/troubleshooting/` (named,
  not read;
  I never touched `doc/troubleshooting/bash-c-started-by-node-reads-bashrc.md`).
- The census figures (12 of 11,360 starts left a unit) and the 130 KiB per unit.
- Whether the machine suspends in ordinary use (M-1 is latent on this boot).

## Side effects of the read

- `~/temp/agent` was set to mode 700 as instructed.
- This folder holds `keep/review.md` and,
  beside it,
  `scratch/`:
  an export of the tag's crate,
  the other three shadow crates and `doc/planning`,
  `doc/decision` and `doc/handover` (`scratch/tag/`),
  the blob ids of the four copies
  (`scratch/blobs.txt`),
  the zero-match `systemctl` output (`scratch/show-glob.out` and `.err`),
  a text extract of a truncated fetch of systemd's `systemctl-show.c` that I did not use,
  and the `pandoc` render of this file
  (`scratch/review-rendered.html`,
  read once,
  no warning).
- Two read-only web fetches (the `systemd.scope(5)` manual,
  and a GitHub page of systemd source) went through the `search-fetch` tool.
  That tool wrote its truncated response to a cache file under the checkout's ignored `node_modules/.monochromatic/search-fetch/`
  and to the session's own tool-results folder;
  neither is tracked by Git.
- The read-only commands that touched the live system:
  `systemctl --user --no-ask-password show` and `list-units` of `cargo-shadow-*.scope` (no unit loaded),
  `is-enabled` and `is-active` of `cargo-shadow-lean.service` and `.timer`,
  and clock reads (`/proc/uptime`,
  `clock_gettime`).
  No unit was started,
  stopped or changed,
  and no `daemon-reload` was made.
- No identifier of the rented guest,
  no address,
  no host name and no credential is in this file;
  paths under the home folder are written `~`.

Finished by the reader at the time in its own last line.
What this round added was written between 2026-11-30T21:05:00-05:00 and the time of the commits it names,
and every quotation it added was checked against its file before each commit.
