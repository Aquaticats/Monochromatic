# The second-pass read of the Git wrapper's `0.6.1-alpha.59`: the removal, and what ends processes

Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-01 as the reader wrote it,
with its own line breaks;
what was done about each finding is recorded by the rounds that mend them.

Second pass (same vendor),
not an independent review

## Read of monochromatic-git-policy-cli 0.6.1-alpha.59: the removal of a ZFS clone worktree and what ends processes

Unapproved and non-final.
A reader of the coordinating session's own vendor;
the other reader has every other file.

Tags `monochromatic-git-policy-cli-v0.6.1-alpha.58` and `monochromatic-git-policy-cli-v0.6.1-alpha.59` both exist locally.
Method:
both trees extracted with `git archive` into the scratch folder,
every line number below is at the newer tag
(`src/native/` is `package/git-policy/cli/src/native/`),
plain read-only git,
nothing built,
nothing run,
nothing posted.
"Read" means I read the lines cited.
"Reasoned" means I derived it from the source (and,
where named,
from how the kernel behaves) and did not run it.

## Verdict in one paragraph

No High finding.
The wiring the alpha.58 read asked for is real now:
the act weighs every task of a holder namespace,
ends only a process a read shows to hold the clone,
reads the never-end set,
pins every signal by number and start time,
and a detached child holds the slot's claim.
What is left is mostly what a person is told and what is recorded:
a detached removal that finishes throws its report away (M1),
three refusals of the act still say "nothing else was changed"
after the clone was unmounted and the plan written (M2),
the hand-over line gives the wrong reason for most holders it is printed for (M3)
and the refusals the command could make before forking are made by the child instead (M4),
the child's own refusal of the manager and the first process has no control (M5),
a guest arm asserts the behaviour the weighing removed (M6),
and the records contradict the code on what is never ended and on locks (M7).

## 1. Who the act may end (read, with path and line)

How a holder is found,
in order:

1. The fresh all-namespace scan names holder namespaces other than the command's own
   (`worktree_clone_removal_proof_and_plan/removal_act_the_order_asks_for.rs:85-150`).
   A holder in the command's own mount namespace is named by no read and blocks the entry's unmount first,
   which stops the removal before the act is asked
   (`worktree_clone_removal_proof_and_plan/removal_completion.rs:154-191`;
   sentence `removal_stop_sentences.rs:305`).
2. `the_live_process_table.rs:349-406` lists every process (thread group) with any thread in the named namespace,
   from `/proc/*/task/*/ns/mnt`.
3. For each process,
   `the_weighing_the_act_makes.rs:195-358`:
   record read and not exited (:235-252);
   its own namespace link equals the scan's namespace (:261-267);
   one read shows the clone,
   through cwd,
   root,
   an open descriptor or a mapping under a mount point of that namespace
   (`the_live_process_table.rs:91-156`,
   `the_tasks_a_holder_namespace_has.rs:97-110`),
   or,
   in a locked namespace,
   any task at all (:271);
   its unified control-group line is readable (:292-294);
   its kind (`the_kind_of` :392-405);
   the never-end set's answer (:341).
4. Signals:
   `the_acts_shapes_and_endings.rs:135-146` into `blocker_end.rs:244-339`:
   `pidfd` pin proved by number and start time,
   `SIGTERM`,
   `T_wait` 2 s,
   re-check that the requester lives,
   `SIGKILL`,
   wait.
   A holder the pin cannot prove is never signalled (`blocker_end.rs:274-290`).

Correction to the brief's list of what is never ended.
The code ends three of them,
through the detached child,
when they hold the clone
(`the_acts_shapes_and_endings.rs:91`,
`:108-122`;
`the_act_the_removal_asks_for.rs:198-203`):
the command's session leader,
its ancestors,
and any task of the command's own unit or control group.
What no force count ends,
in both the command and the child:
the command itself (`the_never_end_set.rs:285`),
pid 1 by number (:295),
and everything above the requester's group,
the account's manager and its `init.scope` (:360-362,
:496-553).
This agrees with the owner's records (`doc/decision/owner-answers-of-2026-11-28-...` "How far force reaches";
2026-12-01T04:51 record:
"It decides who ends such a holder,
the command or the child it detaches,
and never whether the holder is ended").
It does not agree with README and SPEC,
which still say the unit's tasks are "never ended" (M7).

What the act does where a read fails:
- Scan fell short (`listing`,
  `table-unreadable`,
  `no-live-member`,
  `namespaces-past-the-bound`):
  whole act refused before any signal
  (`removal_act_the_order_asks_for.rs:224-243`,
  `the_act_the_removal_asks_for.rs:118-125`).
  The scan's `details-past-the-bound` and `mounts-past-the-bound` do not refuse (L5).
- A holder namespace whose tasks cannot be listed,
  or whose last thread left between scan and weighing,
  or that holds more than 1,024 processes:
  whole act refused (`the_live_process_table.rs:82-87, 401-404`;
  weighing :207-209).
- A process record that cannot be read:
  whole act refused (:239-251).
  A task that exited or is gone:
  skipped (:236-238).
- A task whose mount-namespace link cannot be read:
  skipped as if it had ended (:261-264);
  the trait says the opposite ("a blind spot rather than a task that has gone",
  `the_tasks_a_holder_namespace_has.rs:231-239`).
- A task whose cwd/root/fd/maps read is refused (non-dumpable,
  maps over 1 MiB,
  non-UTF-8 path):
  whole act refused (:274-282,
  `the_tasks_a_holder_namespace_has.rs:76`).
- A task whose control-group line is unreadable:
  skipped,
  not ended,
  no refusal (:292-294).
- A locked namespace that is a unit of the account's own manager:
  whole act refused (:295-303).
- The command's own control-group read failing:
  the set silently loses its own-group half and its "above" half (L1).
- The manager-started guard:
  refuses only when the command's line names no unit and its parent is `systemd` or sits in a unit's group
  (`the_unit_a_two_force_removal_reads.rs:66-87, 149-164`).
- Requester cannot be pinned or recorded,
  caller chain cannot be walked:
  whole act refused (`the_act_the_removal_asks_for.rs:135-164`).

What each person gets where the command's own control group changed meaning in this release (read;
the root rule is `the_never_end_set.rs:408-410, 440-468`):
- Person in a container whose own cgroup namespace makes its group `0::/`:
  no unit is named;
  the set's own-group half is "/",
  and
  `runs_in_the_units_cgroup` answers yes for every holder path that starts with "/" (:453-455).
  Every holder except the command and pid 1 is a route:
  the command always forks,
  prints the hand-over line,
  ends with status 1,
  and the child ends every holder that holds the clone,
  its own ancestors included.
  Nothing is "above" in a container (`the_accounts_managers_group` finds no account slice,
  :578-620).
  Pid 1 of the container is refused,
  by the child (M4).
- Person in a terminal:
  the line names the terminal's scope.
  Tasks of that scope (shell,
  jobs) and groups below it:
  child.
  The manager,
  its `init.scope`,
  the account slice and slices above:
  refused.
  Any other scope or service (a sibling terminal,
  an app service):
  ended by the command itself,
  in place,
  status 0 with the report.
- Agent in the shared `.../app.slice/claude-code-bash` group:
  the line names no unit and the manager did not start it,
  so the command is not refused
  (`the_unit_a_two_force_removal_reads.rs:104-127`);
  own group is the bare path.
  Every Bash-tool command of every session sits there:
  any that holds the clone in another mount namespace is ended by the child.
  `app.slice` and above,
  the manager and `init.scope`:
  refused.
  Other `app.slice/*.service` holders:
  ended in place.

## 2. Lost work, wrong destroy, killed removals (read unless marked)

No path found that destroys a dataset,
snapshot,
folder or lock in a state where it should not.
Checked:
the destroy now reads the clone's GUID by name before every ask and stops on another GUID or an unreadable pool answer
(`worktree_clone_removal_proof_and_plan/removal_head_destroy.rs:303-355, 542-547`;
the control `a_name_that_answers_another_guid_before_an_ask_is_not_destroyed` would fail with the guard out).
The read-then-destroy-by-name gap itself cannot be closed by name and stays (the round says so).
Claim handover:
the child rewrites the claim before it tells the parent (`the_detached_child.rs:390-401`),
the parent hands the claim over instead of releasing it
(`removal_completion.rs:105-114`,
`removal_slot_claim.rs:223-225`,
`lock/single_owner_claim.rs:331-333, 388-448`),
a second command,
an add,
the finish pass and `cancel-worktree-removal` all meet it as busy.
Killed child:
the claim names a gone process and the next command takes it over by liveness;
the plan stands;
ended holders are not restored (documented).
Not mended and stated truthfully:
a shell standing in the clone in the command's own namespace still stops every removal at the unmount,
whatever the count
(the owner decided "End it before the plan" and "Refuse first" on 2026-11-30;
neither is built here;
the sentence says so,
`removal_stop_sentences.rs:305`).

Wrongly reported state:
see M1 (report dropped),
M2 (unmounted clone reported as unchanged),
L3 (receipt written in place).

## 3. The hand-over (read)

The command,
when the act detaches:
prints `the_line_naming_a_child` (`the_childs_act.rs:180-197`) and ends with status 1 (`removal_command_path.rs:253-272`).
The child records:
the slot's claim (names the child and the moment),
the receipt answer and the lines file under the account's own `forced-acts/` folder
(`forced_act_traces.rs:47-123`,
`forced_receipt.rs:176-250`),
and tries a progress file in the root-owned `/run` folder (`removal_progress_file.rs:147`),
which an unprivileged child cannot write;
the failure is dropped (`the_detached_child.rs:509-525`).
A person learns a failure at the next command that reads the slot (finish pass,
add,
the two management words):
one line naming the lines file.
A person learns success only by the slot being gone:
a `done` answer prints nothing (`the_failed_acts_receipt_line.rs`,
"an act that finished is no news").

Confirmed:
the line "a holder is this command's own session leader or one of its ancestors" (`the_childs_act.rs:186`) is printed for every detach,
including a holder that is only a task of the command's own group (and every holder in a container).
Others like it:
the same cause in both refusal sentences of `detach_the_act`
(:99 and :145),
and the line's "receipts folder at <file>" (:187) names a file and calls it a folder and does not name the lines file.
`why_no_count_ends_it` says of the requester's unit "whose tasks a removal never ends" (`the_refusal_sentences.rs:120-128`),
which the child contradicts.
The line's "The child ends those holders" is also false when the child will refuse (M4).

## Findings

### High

None found.

### Medium

**M1.
A detached removal that finishes drops its report,
the only trace of what it destroyed.**
Read.
`worktree_clone_removal_proof_and_plan/removal_completion.rs:244` maps `Ok(_done)` to `TheRestOfTheAct::Done` and discards `TheRemovalDone`;
`the_childs_act.rs:275-293` files only the act's own endings as lines;
the plan is removed at the last step and the answer `done` prints nothing.
`removal_report.rs:1-21` records that the printed report "is the only trace of a destruction that outlives the removal beyond its records",
and its lines name each destroyed snapshot,
"bookmark(s) went with the clone's head and cannot be restored",
a registration or underlay not removed,
a blocked origin cleanup,
a claim not released (:159-220).
A person sees:
status 1 and a line that says the child "makes the rest of the removal",
then nothing,
ever,
for a removal that finished with a tail they had to act on.
The owner accepted giving up the terminal's output (SPEC `Design` of the detach);
the report as the record of unrecoverable losses was not part of that.
Red:
a control that detaches over a removal with a bookmark and a blocked origin cleanup and asserts the lines file holds the report text;
today it holds only the endings.

**M2.
Three refusals of the act say "nothing else was changed" after the clone was unmounted and the plan written,
and offer no way forward.**
Read.
`the_weighing_the_act_makes.rs:500-502` (`cannot_end`:
no task shown to hold it,
a record unreadable,
a namespace that just emptied),
`the_act_the_removal_asks_for.rs:121` (a blind scan),
`the_acts_shapes_and_endings.rs:94` (a holder the set never ends).
They reach the person raw (`removal_stop_sentences.rs:217-219`);
no self-cancel runs for this stop (only the three stop points,
`removal_completion_head_present.rs:212`,
`removal_completion_holder_scan.rs:69`,
`at_the_unmount`).
By then the entry has unmounted the clone and written the plan (`removal_completion.rs:154-191`),
so the worktree folder shows the underlay and the sentence says nothing changed.
The alpha.58 read's findings 6 and 10 asked for this to be stated;
`cefd8fa8b1` did it for `the_act_that_could_not_end_every_holder` (:379-422,
state at :416) and not for these three.
Red:
a control that drives each refusal through the order and asserts the sentence names the unmounted clone,
the standing plan and `cancel-worktree-removal`.

**M3.
The hand-over line gives the wrong reason.**
Read.
See section 3:
`the_childs_act.rs:186, 99, 145`.
It is wrong for any holder that is only in the command's own group,
for every holder in a container,
and for a holder spared by a bare group such as `claude-code-bash`.
The second-pass reader's finding is confirmed.
Red:
assert that a detach caused by a group-only holder does not say "session leader or one of its ancestors".

**M4.
Refusals the command could make before it forks are made by the child,
so the person gets the hand-over line and the refusal reaches them only at a later command.**
Read.
`the_act_the_removal_asks_for.rs:198-203` forks if any holder is protected or a route;
`detach_the_act` (`the_childs_act.rs:86-158`) checks nothing else;
the refusal for the manager,
pid 1 and anything above the group is made by `end_here` in the child (`the_acts_shapes_and_endings.rs:81-107`,
before any signal),
and filed as `failed holder-unendable` with the sentence in the lines file (`the_childs_act.rs:237-266`).
A person at a live terminal reads "The child ends those holders" and status 1;
the clone is unmounted,
a child has been forked and has refused.
The weighing already holds `spared`,
so the command could refuse before the fork at no cost;
the owner's 2026-11-30 "Refuse first" asks for exactly that class of refusal before anything else.
Red:
a holder list of one route holder and one manager-group holder through `make_the_act`;
assert no fork and the refusal printed by the command.

**M5.
The child's refusal of the halves that are never ended has no control,
and the guard can be loosened without a test going red.**
Read.
`the_acts_shapes_and_endings.rs:91` is `!(detached && half == SparedBy::RequesterUnit)`.
Every `end_here` call in the tests passes `false`
(`the_acts_shapes_and_endings_tests.rs:275, 305, 349, 399, 439`;
`the_act_the_removal_asks_for_tests.rs:226, 291, 410`);
no test sets `detached: true` in `TheActTheArmMakes` and none calls `make_the_childs_answer`;
the two detach controls in `the_holders_a_force_ends_tests.rs:234-340` use route holders only.
Change the guard to `!detached` and the child ends the account's manager with every control green.
The alpha.58 read's finding 12 asked for each guard to be shown to fail;
this is the guard the child's safety rests on.
Also untested in the weighing:
the locked-own-unit refusal (:295-303),
an unreadable hold read (:274-282),
a record read blind (:239-251).

**M6.
Guest arm 7c asserts the behaviour the weighing removed,
and its record is from before the weighing.**
Reasoned from the arm's source and the weighing;
not run.
`binary/binary_zfs_removal_force_guest_holders_tests.rs:660-671` requires `holder_ended`,
exit 0 and the clone gone for a child started by
`unshare --mount --propagation private sleep 600` (:304-313),
with no working directory in the clone and no file of it open.
The weighing marks that task `DoesNotHold` (not locked:
no user namespace) and refuses the whole act,
"ending nothing is the whole of what this act may do there" (`the_weighing_the_act_makes.rs:268-273, 346-355`).
`e2e/README.md` (section "The typed command against a held clone,
three shapes") records the 7c result at `012c437ae4`;
the arms commit `05709f7943` (05:52) predates the weighing commit `420f1a8050` (07:53) and is not its ancestor.
The arm's `act-line` search looks for "ended the holder" (:383) and the new sentence reads "ended process N (...) in mount namespace" (`the_acts_shapes_and_endings.rs:294-299`),
so the line is `none` even where a holder is ended.
In the gate the arms return at once outside a guest (`in_the_guest()`),
so nothing shows it.
Consequence for a person:
a private mount-namespace copy that nothing uses cannot be freed by two forces in this release.
Red:
the arm in the guest.

**M7.
The records contradict the code on what is never ended,
on locks,
and on where the record of endings lives.**
Read.
- "Never ended" vs "ended by the child":
  README:2976-2983 and the module doc `the_never_end_set.rs:1-38` say the unit's tasks are never ended;
  README:2988-2991 and the code end them through the child.
- SPEC:6780-6787 says a command's own act spares "the command,
  its session leader and its ancestors";
  the act spares the set and ends the session leader and ancestors through the child.
- Locks:
  README:3126-3128,
  SPEC:6915-6918,
  7163-7165 and 7247-7250,
  `the_holders_a_force_ends.rs:23` and `holder_endings.rs:24` say the act "reads no lock",
  "is met by no refusal" and `namespace_owner.rs` "answers no caller".
  The weighing reads the lock (`the_weighing_the_act_makes.rs:210, 271, 397-399`;
  `the_live_process_table.rs:23, 184-193`),
  ends every task of a locked namespace whether or not a read shows it holds the clone,
  and refuses a locked unit of the account's own manager (:295-303).
  SPEC:7119 says "a locked namespace whose copy its tasks are what free" about 130 lines before SPEC:7247.
- "The journal's `blocker-ended` line":
  README:2948,
  SPEC:7136-7137 and `the_acts_journal_lines.rs:1-24` call it the handler's journal and "the only place that record exists".
  `a_blocker_ended` returns a string that is pushed into the report lines (`the_acts_shapes_and_endings.rs:190`);
  no journal is written.
  In place the record is the printed report,
  detached it is the lines file.
Worst effect:
  a person who reads README believes their own scope's tasks are safe,
  and a sandbox's tasks are only ended if they hold the clone.

**M8.
The child does allocator and file work before the parent is told,
and the parent waits for that line with no bound.**
Reasoned;
the fork-in-a-threaded-process case is not shown to occur.
`the_detached_child.rs:390-401` runs `take_claim_over` (reads a folder,
allocates,
writes and renames a file) and `now_iso` before `writes_the_session_it_started`;
`detach` reads that line with a blocking byte read (:309;
`the_line_the_child_says_its_session_in.rs:186-206`) and no deadline.
The module doc says the calls before the act are the async-signal-safe ones (:53-61);
the claim takeover is not.
If the wrapper has another thread at the fork (`foundation/lazy_runtime.rs`,
`work_awaited_within_a_ceiling.rs`,
`notice_stream_that_does_not_hold_its_writer.rs` exist),
a held allocator lock leaves the child stuck and the command stuck behind it,
holding the terminal and the claim.
A slow fsync in the takeover (the repository treats slow fsync as normal) does the same without threads.
Before this release the unbounded wait covered only `setsid`,
`chdir`,
`signal`.
Red:
a control whose claim folder blocks the takeover;
the command should answer by a deadline.

### Low

**L1.
The command's own control-group read fails open.**
Read.
`the_requesters_unit.rs:407-411` returns `None` on a failed or oversized `/proc/self/cgroup`;
with no unit either,
`TheNeverEndSet` has no reference group and `runs_above_the_unit` is never asked (`the_never_end_set.rs:349-362`),
so the manager's group is no longer protected (pid 1 still is,
by number).
The design says a set that cannot be named is refused.
Unlikely on procfs.

**L2.
The root-hierarchy rule treats a path that climbs out of the root as below it.**
Reasoned (kernel prints `0::/../..` for a process outside the reader's cgroup namespace).
`the_never_end_set.rs:453-455` answers yes for every path that starts with "/",
so a host process visible through a shared pid namespace but outside the container's cgroup namespace is a route (ended by the child) and not "above" (refused).
Reachable only with a private cgroup namespace and a shared pid namespace.

**L3.
The receipt and the lines are written in place,
not whole.**
Read.
`forced_receipt.rs:301-331` opens with truncate and writes;
the module doc (:18-21) says staging sibling and rename,
the comment (:205-208) says "the whole text or the earlier one",
and the function doc (:185-186) says the answer is read back through the grammar before a byte is written:
no read-back exists.
A kill between truncate and write leaves an empty receipt;
the next command says "cannot be read as one" (stops nothing,
loses the outcome).
A second detached act on the same clone overwrites the first act's lines.
Neither file is ever removed (`rg` over `src/native` finds no deleter of `forced-acts/` entries).

**L4.
Printed commands in this part name the slot unquoted.**
Read.
`the_childs_act.rs:188`,
`the_acts_shapes_and_endings.rs:417`,
`the_failed_acts_receipt_sentence.rs:170, 205`
(`git worktree remove {slot}`,
`cancel-worktree-removal {slot}`),
where the same release shell-quotes the slot in `add_plan_stop.rs`,
`add_registration_lock.rs`,
`add_route_run_record.rs`,
`repair_report.rs`.

**L5.
Bounds.**
Read.
`MAPPINGS_LIMIT` 1 MiB (`the_tasks_a_holder_namespace_has.rs:76`) has no measurement beside it (LQM);
its comment says a longer table leaves the task "alone",
the code refuses the whole act (:274-282 via `Unreadable`);
a large browser or JVM can exceed it.
`LINES_LIMIT` 256 KiB (`forced_act_traces.rs:66`) claims "a few thousand holders";
at two lines of a few hundred bytes per ending that is hundreds,
below the 1,024 one act may end,
and a file past it is read back as "filed no lines".
`MOST_BLOCKERS_ONE_ACT_HOLDS` 1,024 (`blocker_end.rs:72`) is justified by the scan's detail-line bound and now also counts processes per namespace and,
separately,
holders in total.
`the_scan_fell_short` (`removal_act_the_order_asks_for.rs:224-243`) leaves out `details-past-the-bound`,
`mounts-past-the-bound` and `no-task-at-the-namespace-root`.

**L6.
Silent skips in the weighing.**
Read.
A namespace-link error and an unreadable control-group line skip the task (:261-264,
:292-294),
so a holder can stay,
the destroy then fails busy and the sentence says `holder-still-holds`;
no sentence says a task was skipped.

**L7.
Stale names and claims.**
Read.
SPEC:7013 names `weigh_the_holders` (gone;
the weighing is `the_weighing_the_act_makes`);
README:3052 and SPEC:7283 name `the_failed_acts_line_of_the_live_slot` (gone);
SPEC:7257 says "receipts folder,
alone" (now two files in `forced-acts/`);
SPEC:7219 and `worktree_clone_forced_removal/mod.rs:196-198` say the child publishes a progress file (an unprivileged child cannot:
`removal_progress_file.rs:147` keeps it under `/run`);
README:3061 says the reader opens only the receipt and the plan (it also opens the lines file);
`the_childs_act.rs:222-226` says the act names the plan the child reread:
the reread returns `()` (`removal_act_the_order_asks_for.rs:152-163`) and the recorded ancestry is bound to `_recorded` and never read;
`the_refusal_sentences.rs:6-7` repeats a line.

**L8.
A control whose result depends on where it runs.**
Reasoned.
`a_holder_in_the_removal_s_own_group_takes_the_detach` (`the_holders_a_force_ends_tests.rs:234-290`) gives the holder the fixture group `/a-fixture-group` (`a_task_of_the_table`,
:454)
but the set reads the runner's real `/proc/self/cgroup` (`the_requesters_unit.rs:407-411`).
It is green only where the runner is in a named unit that lists the child,
or in a root group (the gate's container,
which is why the root rule was added);
in a bare group such as `claude-code-bash` it ends the holder in place and fails.
`the_child_takes_the_slots_claim_over_before_it_acts` (`the_detached_child_tests.rs`) reads the claim right after `detach` returns,
so the claim-before-line order is held by timing and not deterministically.

**L9.
The system-bus guard is one string.**
Read.
`service/systemd_dbus_session_address.rs:30-47` compares the path with `/run/dbus/system_bus_socket` only;
`/var/run/...`,
a dot-dot spelling or the manager's private socket pass.
The reachable half (six callers of `session_bus_path`) now refuses that one spelling.

**L10.
The landed sweep's new "another mount namespace" rule is wider than its reason.**
Reasoned (kernel:
a copied namespace takes new mount numbers for every mount).
`worktree/worktree_process_mount_namespace.rs:59-78` answers "stands in its own namespace" when the tables share no mount number;
`worktree_process_inside.rs:318-337` then lets the removal go past a non-dumpable process of this account.
The doc says a process there "names a different folder at this worktree's path";
a namespace copied from this one (`unshare -m`,
a service with `PrivateTmp`,
a sandbox) has fresh numbers and the same directory.
The module's own test calls such a copy "outside".
Affects only a landed,
clean worktree and a hidden process younger than it;
the loss is a live process under a folder.

## Findings of the alpha.58 read in my part: is each mended here

(From `package/git-policy/cli/doc/release-pass-findings-2026-11-27.md`,
the alpha.58 sections.)
- 1 (High) never-end set unread by the command:
  mended.
  `420f1a8050` (the act reads the set;
  its weighing was moved into its own files by `3da6d09432`),
  `6f6f1e0829` (own group is a route),
  `9fcc0bb8e3`,
  `06aee15f79`,
  `29d6cbedc4` (root of a hierarchy).
  Remaining:
  M4,
  M5,
  M7,
  L1,
  L2.
- 2 (High) evidence thread ended:
  mended.
  `420f1a8050`,
  with the reads in `the_tasks_a_holder_namespace_has.rs` and `the_live_process_table.rs` placed by `3da6d09432`.
  Remaining:
  M6 (a private namespace copy nothing uses is now refused,
  not freed),
  L5,
  L6.
- 3 records opposite to code:
  partly.
  `d61309e6e9` (act asked after unmount and plan);
  M7 is the new contradiction.
- 4 claim released while the child acts:
  mended.
  `359914e880`.
  M8 is the cost.
- 5 receipt unfilable,
  nonce unmatched,
  lines dropped:
  mended for the failed path.
  `0b1f8f0121` (account's own folder,
  plan's nonce,
  lines file).
  Success path:
  M1.
  The progress file part is not mended (still `/run`).
- 6 partly ended act loses lines:
  mended.
  `cefd8fa8b1` (`the_act_that_could_not_end_every_holder`).
  The three sibling refusals:
  M2.
- 7 unprivileged blindness and unwritable folder:
  folder part mended by `0b1f8f0121`;
  blindness stays by decision ("the destroy-anyway residual",
  `removal_act_the_order_asks_for.rs:125-135`,
  and the doc of `the_scan_fell_short` at :205-222).
- 8 number not tied to a namespace:
  mended.
  `420f1a8050` (`the_weighing_the_act_makes.rs:261-267`;
  control `a_number_reused_between_the_scan_and_the_signal_is_not_weighed` can fail).
- 9 phase 11:
  mended in the guest arm by `3e31740879` (not run by me).
- 10 printed lines at the stops:
  partly.
  `cefd8fa8b1`,
  `044574eeee` (status named).
  M2,
  M3.
- 11 destroy by name:
  mended as far as a name read can.
  `6c993d7dfd`.
- 12 controls without teeth:
  partly.
  M5,
  L8.
- 13 unit guard keyed on the parent's word:
  mended.
  `the_unit_a_two_force_removal_reads.rs:66-127`;
  three controls,
  each can fail.
- 14 no typed run:
  arms exist (`05709f7943`);
  M6.
- 15 socket:
  mended for one spelling.
  `6c993d7dfd`;
  L9.
- 16 holder in the command's own namespace:
  not built,
  by design;
  sentences now true (`removal_stop_sentences.rs:305`).

## README and SPEC: every changed sentence of my part against the code

True as written:
README:2924-2925 and SPEC "after the entry unmounted the clone and wrote the plan";
the unmount-first paragraph;
the status `1` (README:2969,
3032-3033,
SPEC 7229-7234);
the two-lines-per-ending sentence (the second line is a printed string,
M7);
README:2933-2941 and SPEC's four-condition list (the locked row is the exception it names);
README:3008-3010 and SPEC:6821-6833 on the container root (true of the code,
see section 1).
False or contradicted:
M7's three groups;
L7's stale names;
SPEC:6785-6787;
"A holder there refuses the removal where the command reads the set" (README:2984) when the child makes that refusal after a fork (M4).

## What I did not verify

- Nothing was run:
  no build,
  no test,
  no guest arm,
  no ZFS call.
  Every "reasoned" above stays unshown.
- Kernel behaviour taken from memory and not probed:
  mount numbers of a copied namespace (L10);
  `0::/../..` paths (L2);
  `readlink` of another namespace's `cwd`,
  `fd` and `maps` against the scan's mount point spelling when the holder is chrooted or pivoted (the weighing compares them as text,
  `the_tasks_a_holder_namespace_has.rs:279-286`);
  whether the wrapper has a second thread when the removal forks (M8).
- The `e2e/` driver beyond the three arm entries and the README rows;
  the guest phases of `the_forced_act_guest_arms_*_tests.rs` and `the_forced_act_guest_fixture_tests.rs`.
- Whether `lock/single_owner_claim_*` liveness handles a reused pid across boots (read `take_claim_over` and `hand_over`,
  not the liveness code).
- Whether `removal_settle`,
  the origin cleanup and the plan resume after `TheCloneNameWasReused` (`HeadWord::Unknown`) can destroy a snapshot of the new dataset that holds the name;
  I read the head destroy only.
- The add route (`worktree_clone_add_route/`,
  564 changed lines) beyond the files that print or read the receipt and the quoted commands;
  `worktree_clone_link_repair`;
  the mount handler and unmount folders (test-only changes read by name only).

Files of my part I did not read whole:
`the_acts_journal_lines.rs`,
`holder_preflight.rs`,
`blocker_end_tests.rs`,
`the_tasks_a_holder_namespace_has_tests.rs`,
`the_detached_child_tests.rs` (read about a third),
`the_acts_shapes_and_endings_tests.rs` (read the spared-holder control and the call sites),
`the_act_the_removal_asks_for_tests.rs`,
`the_childs_act_tests.rs` (read the line controls),
`forced_receipt_tests.rs`,
`forced_act_traces_tests.rs`,
`removal_stop_tests.rs`,
`the_failed_acts_receipt_line_tests.rs`,
`the_failed_acts_receipt_sentence_tests.rs`,
`removal_command_path_tests.rs`,
`removal_completion_tests.rs`,
`the_forced_act_guest_arms_tests.rs`,
`the_forced_act_guest_arms_release_tests.rs`,
`the_forced_act_guest_fixture_tests.rs`,
`worktree_process_inside_tests.rs`,
all `worktree_clone_add_route/*`,
and all of `lock/`.
Read whole:
`the_never_end_set.rs`,
`the_requesters_unit.rs` (to :420),
`the_unit_a_two_force_removal_reads.rs`,
`the_weighing_the_act_makes.rs`,
`the_live_process_table.rs`,
`the_tasks_a_holder_namespace_has.rs`,
`the_act_the_removal_asks_for.rs`,
`the_acts_shapes_and_endings.rs`,
`the_childs_act.rs`,
`the_detached_child.rs`,
`forced_receipt.rs`,
`forced_act_traces.rs`,
`removal_slot_claim.rs`,
`worktree_process_inside.rs`,
`worktree_process_mount_namespace.rs`,
`the_weighing_the_act_makes_tests.rs`,
`the_never_end_set_tests.rs` (diff),
and the README,
SPEC,
e2e and decision passages named in the brief.
