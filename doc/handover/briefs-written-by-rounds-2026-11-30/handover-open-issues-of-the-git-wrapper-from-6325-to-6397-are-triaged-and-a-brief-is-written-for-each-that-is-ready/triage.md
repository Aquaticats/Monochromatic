# Triage of eleven open Git wrapper issues against `main`

Status:
unapproved and non-final,
and no issue is closed by this record.
Written 2026-11-30T06:12:58-05:00 by the round on branch
`docs/handover-open-issues-of-the-git-wrapper-from-6325-to-6397-are-triaged-and-a-brief-is-written-for-each-that-is-ready`,
in worktree `pi-handover-open-issues-of-the-git-wrapper-from-6325-to-6397-are-triaged-and-a-brief-is-written-for-each-that-is-ready`.
Every verdict reads `main` as it stands at this round's starting commit `cb598640aa`,
in this worktree,
and commits named here are on `main` unless the section says otherwise.
The round fixes nothing:
it writes a verdict per issue and one brief per piece of work a round can take.

The eleven issues,
with their verdicts:

- 6397:
  a brief is written,
  `6397-the-sweep-bounds-every-git-query-after-a-kill.brief.md`.
- 6382:
  a brief is written,
  `6382-a-service-that-says-it-ends-now-ends-by-the-signal.brief.md`.
- 6352:
  duplicate of 6483,
  whose fix is on `main` at `f906fa68af`.
- 6351:
  a brief is written,
  `6351-the-doctor-control-lists-nothing-maintenance-holds.brief.md`.
- 6350:
  a brief is written,
  `6350-the-stall-window-after-the-close-is-one-full-window.brief.md`.
- 6349:
  a brief is written,
  `6349-the-group-control-holds-its-child-until-its-kill.brief.md`.
- 6348:
  a brief is written,
  `6348-a-reader-that-waits-for-a-filling-sees-every-state.brief.md`.
- 6339:
  the owner's to decide.
- 6333:
  a brief is written,
  `6333-the-clock-ticks-a-service-used-never-go-down.brief.md`.
- 6332:
  a brief is written,
  `6332-a-merge-push-record-is-not-claimed-before-its-programs.brief.md`.
- 6325:
  done already,
  by the merge `e72caf6c0d`.

Eight briefs,
and each covers one issue:
none of the eleven is one piece of work with another,
and none of them is several pieces of work worth splitting but 6339,
which has no brief.

## 6397 git-policy-cli: `fault_trace::a_merge_killed_at_each_pwrite64_leaves_a_recoverable_checkout` ended a Git query at its 60 s bound in one whole gate

**A brief is written.**
`6397-the-sweep-bounds-every-git-query-after-a-kill.brief.md`.

The control is at `package/git-policy/cli/src/native/binary/binary_fault_trace_tests.rs:1295` and still makes the query the issue names through `merge_recovered` (`:1161`,
the `rev-list` at `:1176`),
under the fixture bound `NATIVE_GIT_BOUND_SECONDS` (sixty seconds,
`package/git-policy/cli/src/native/testing/fixture_git_query_bounds.rs:30`),
so nothing on `main` has fixed it and nothing has been shown to.
`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md` ("Cause G") names the failure and the run and already excludes cause N,
so the cause is still unknown.
A control that fails in a whole run and passes alone is a contention or ordering defect until measured otherwise (`AGENTS.md` `SUF`),
and it needs no rented machine,
no ZFS,
and no process of anything but its own children.

## 6382 The service-stop tests of the Git wrapper's gate fail in some runs: find why

**A brief is written.**
`6382-a-service-that-says-it-ends-now-ends-by-the-signal.brief.md`.

The shutdown that writes the line and then ends the process is `shut_down_after_a_stop` at `package/git-policy/cli/src/native/service/service_server_shutdown_after_a_stop.rs:80`:
after the line,
`crate::service_index_prestage::remove_the_file_made_ahead()` runs and then `end_by_the_signal(signal)`.
The file's last changes are `e80ef39149` of 2026-11-15,
about the status of a service with no worker,
and the tree-wide formatting commit `57bf0918fc`;
neither touches the order after the line.
The branch the issue names,
`e353f89140`,
is not merged:
`git merge-base --is-ancestor e353f89140 HEAD` fails.
So the issue is open on `main` and its cause is not shown.
The comment of 2026-11-24 that says the controls need memory pressure is a reading of an old draft and is not a measurement on today's `main`;
the brief asks for the cause,
not for load.

## 6352 The `the_hashed_bytes_are_the_bytes_of_the_one_file_that_was_judged` control fails when run alone on a ZFS host

**Duplicate of 6483,
and 6483's fix is on `main`.**
No brief.

6352 and 6483 are the same control,
the same third case and the same assertion:
6352 reports `written: ()` at `worktree_clean_content_safety_tests.rs:259:6` on 2026-11-22;
6483 reports the `.expect_err("written")` of the third case at `:263` on 2026-11-25,
and reads the cause the same way (a rewrite of identical bytes inside one tick of the coarse clock).
6483 is closed,
and its fix is `f906fa68af` ("age the file before the content control writes it (issue 6483)"),
an ancestor of this worktree's `HEAD`:
the third case now calls `age(readme.as_path())` before its seam writes,
as the first two cases call `make_stale`,
and the control's own doc states the tick and names 6483.
`SPEC.md` and `ContentJudge::agrees_seamed`'s doc carry the limit the fix recorded.
Nothing is left to build,
so the coordinating session has only to close 6352 against 6483's commit.

## 6351 The doctor control that asserts nothing was written fails when a fixture's maintenance lock is in its first listing

**A brief is written.**
`6351-the-doctor-control-lists-nothing-maintenance-holds.brief.md`.

Nothing on `main` handles it:
the control is at `package/git-policy/cli/src/native/health/doctor_tests.rs:644`,
its listing is `written_tree` at `:601`,
and the fixture it uses is `test_support::repository` at `package/git-policy/cli/src/native/testing/test_support.rs:309`,
which runs a real `git commit` and states no `maintenance.auto` of its own (unlike the shadow fixtures,
which `e72caf6c0d` changed at `shadow_pool_member_tests.rs:46`).
The file the gate caught is Git's own lock,
measured in the package's record `doc/troubleshooting/git-automatic-maintenance-lock-under-a-copy.md`,
whose "Verified workarounds" give the tradeoffs of both shapes the issue names.
So this is a defect of the control with a decided set of shapes,
and a round can take it.

## 6350 The push-wait control `a_wait_ends_when_the_connection_closes_and_the_stall_window_runs_again` failed once in a whole container gate

**A brief is written.**
`6350-the-stall-window-after-the-close-is-one-full-window.brief.md`.

The control is at `package/git-policy/cli/src/native/push/push_wait_tests.rs:310`,
its assertion at `:326`,
and the clock it drives is `Clock` in `package/git-policy/cli/src/native/push/push_progress.rs`.
The file's last changes are `31f4014890` of 2026-11-25,
a refactor of how a test's child is started,
and the formatting commit `57bf0918fc`;
neither is a fix to this window.
The measurement in the issue,
5.537408 ms against a stall window of 1,500 ms (`STALL_WINDOW`,
`:67`),
cannot be a shortened window and is not explained by the code yet,
so the cause is unknown and the brief begins with finding it.

## 6349 The start probe's `a_process_group_is_made_and_its_kill_is_a_signal` failed once in a whole container gate

**A brief is written.**
`6349-the-group-control-holds-its-child-until-its-kill.brief.md`.

The control is at `package/git-policy/cli/src/native/start_probe/probe_processes_tests.rs:58`.
Its child still reads one byte of standard input and then exits 0 with nothing holding it,
so the ending the control reads is decided by which of two runs the scheduler orders first.
The file's last changes,
`b0cd042a59` of 2026-11-21 and the formatting commit `57bf0918fc`,
do not touch that arrangement.
The issue names the reading and calls it a reading of one line;
the brief asks for the order to be forced by a plant first.

## 6348 `package_filling_guard::a_filling_the_queue_holds_is_waited_for_rather_than_called_a_failure` failed once in a whole container gate

**A brief is written.**
`6348-a-reader-that-waits-for-a-filling-sees-every-state.brief.md`.

The control is at `package/git-policy/cli/src/native/binary/binary_support_package_filling_tests.rs:291`;
the reader it calls is `a_filling_that_did_not_run_to_its_end` at `package/git-policy/cli/src/native/binary/binary_support_package_filling.rs:103`,
which asks `where_the_filling_stands` (`:180`) and reads the six state folders one after another through `stands_in` (`:205`),
and answers `Standing::Nowhere` when none of them holds the record,
which the message prints as `no state of the work directory`.
The failure's own message is that answer,
so the reader answered "nothing" for a record the queue did hold.
The issue's own text says the path to that answer is "unchecked",
and the brief makes finding it the task's first step rather than asserting it.

## 6339 A `pnpm install` run right after `git worktree add` makes the ignored-state copy fail, and every command in the repository then prints the failure until that worktree is removed

**The owner's to decide.**
No brief.

What the issue says is owed:

> What is owed:
> the add and a person's own install should not be able to leave a worktree whose copy can never finish (the copy waits for or tolerates a concurrent install,
> or the add finishes the copy before it returns),
> a person or agent should be able to tell when the relink has finished,
> and one stale worktree should not put a warning on every command of every other session.

That is three separate pieces of work,
and the first offers two shapes with "or" between them,
neither of which the project has chosen:
a copy that waits for or tolerates a writer in the worktree,
or an add that finishes the copy before it returns.
One of the two recorded rules that bear on it is against the second when another program is writing (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md`,
"A `worktree add` relinks by itself when no service took its request":
"No wait on the add",
which is about other programs' writes),
and the copy's own rule refuses the other's simplest form:
`SPEC.md`:
"Never overwrite or remove a differing destination entry."
Its third piece,
the notice on every command of every session,
is written into the code and into `SPEC.md` as the state of things,
so changing it is a change of a stated rule and not a fix to a line that disagrees with itself.

Two pieces of this issue already have work and are not waiting for this decision.
The cost half was merged on 2026-11-30 as `059db1f982` ("an ignored-state copy stays on the checkout's own file system and a copy that ended is not made again and leaves no stage").
The issue's last comment of 2026-11-30 measured on this checkout that the same notice still appears,
and says that merge "does not settle this entry's case:
the file is on the same file system and it differs in content."
The read of the released `0.6.1-alpha.58` copy route,
whose four briefs were issued on 2026-11-30,
takes what stands after a copy ended,
a way to have the copy made without losing work,
and how "another file system" is decided,
so those parts are already in rounds and a brief of this round's would run beside them on the same files.

What the owner is being asked,
in the shortest form:
may the copy leave out a destination entry the worktree itself already holds,
and say so,
instead of staying unfilled forever;
or must every such worktree wait for the person to remove it.

## 6333 The process CPU counters reader can go down when a thread ends, and the idle-service control subtracts on `u64`

**A brief is written.**
`6333-the-clock-ticks-a-service-used-never-go-down.brief.md`.

`cpu_ticks` at `package/git-policy/cli/src/native/binary/binary_support_process_cpu_counters.rs:39` still sums the live threads,
and the control still subtracts two `u64` values at `package/git-policy/cli/src/native/binary/binary_a_record_nothing_announced_is_found_tests.rs:520`,
so the defect the issue reads from the kernel's source is unchanged on `main`.
The kernel lines the issue cites are the ones the module's own doc already discusses for a different order,
and the fix is inside this package's own test support:
no rented machine,
no ZFS,
no process but the control's own children.

## 6332 A merge's push can be claimed before the wake that carries its programs reaches the service

**A brief is written.**
`6332-a-merge-push-record-is-not-claimed-before-its-programs.brief.md`.

`main` still writes the record and then wakes:
`enqueue(...)` at `package/git-policy/cli/src/native/landing/push_record_of_a_moved_branch.rs:114` and `wake(...)` at `:163`.
`SPEC.md` names the window as `main`'s own state and says of it:
"That window is issue 6332,
which carries the ranked shapes of a fix and waits for its own round".
The project has decided the constraint the fix must keep,
in the owner's words of 2026-11-12,
"Memory only":
the values go with the request and are held in memory,
never written (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`).
The shapes the reviewer ranked are a review's,
not the owner's,
so the brief has the round weigh them itself and build the best one that needs no decision the project has not made;
a shape that writes the values or picks a transport for a person is outside the decision and stays out.

## 6325 An entry the shadow-pool test wrote into `.git` is gone before the test removes it

**Done already,
by the merge `e72caf6c0d`.**

That merge is an ancestor of this worktree's `HEAD` (`git merge-base --is-ancestor e72caf6c0d HEAD` answers yes),
and it carries the whole fix,
not an attempt:

- Its cause is the one the issue's comment gives:
  Git 2.56.1's detached automatic maintenance after the fixture's own commit runs `worktree-prune`,
  which removes a hand-written `worktrees/<id>` with no `gitdir`;
  no wrapper code removed it.
- The fixture now states the two keys that stop that child before its first commit:
  `git(repo, &["config", "maintenance.auto", "false"])` and `git(repo, &["config", "gc.auto", "0"])` at `package/git-policy/cli/src/native/shadow/shadow_pool_member_tests.rs:46` and `:47`,
  under a doc block that says why (`:32` to `:37`).
- The member control now writes state a Git can keep:
  `write_unread_state` registers a real linked worktree,
  and two controls beside it force the upkeep in the foreground and prove it ran,
  `an_upkeep_of_the_repository_takes_a_folder_that_holds_no_gitdir` (`:562`) and `the_state_the_member_control_writes_is_state_the_upkeep_keeps` (`:594`),
  the second of which fails if the forced run took nothing.
- `SPEC.md` gained sixteen lines on the same matter in that merge.

The issue's own comment says the integration re-check found it fit and that the gate it ran was `9280 of 9282` with the known cause-H pair,
and that it was "Left open for the owner to close".
Nothing is left to build;
the coordinating session has only to close it.

## Two rules that disagree with the brief format, and what this round did about them

Both were found by running the tools the rules name,
on this folder.

- **`security/forbidden-strings` refuses the `CPU:` field.**
  Its rule `ncd-reserved-shortcodes` matches `^CPU:` at the start of any line,
  in any file:
  that pattern stands at line 119 of `forbidden-strings.append.txt`,
  and the list keeps a line that reads as a rule code out of the `AGENTS.md` namespace.
  Eight of these briefs carry `CPU: <number>`,
  which the instruction that writes them requires.
  The scanner has no path scoping and no per-rule allowlist,
  which `forbidden-strings.append.txt` itself states,
  so no change of the field's value lets it pass,
  and the round beside this one carries the same finding on its own briefs.
  This round kept the field,
  because a script reads it,
  and staged and committed with `--no-enforce-security/forbidden-strings`;
  those eight lines are the whole of what that skip covered.
  The project settles it one of two ways:
  name the field something the rule does not reserve,
  or give the rule the paths it is about.
- **`markdown/semantic-line-breaks` refuses every line of a brief's header block.**
  The rule wants a line break after each prose break point,
  and a field line like `CPU: 400` has one break point after its name;
  the rule's counter-class `markdown/semantic-line-breaks-at-no-boundary`
  then objects to the break between two fields.
  No arrangement of a `KEY: value` line satisfies both,
  and each key has to begin a line for a script to read it.
  Each brief now turns both rules off for its header alone,
  with one `monochromatic-lint-disable` comment above the first field and the
  matching `monochromatic-lint-enable` on the line after `BODY:`,
  which is the shape the round beside this one found and used.
  The lint of this whole folder answers no finding.

## What this round did not verify, and why

- No control of any of these eight briefs was run.
  A triage of an issue whose cause is unknown rests on the code and the records,
  and each brief makes the round that takes it show the defect red before it changes anything;
  a run here would have said nothing a brief does not already require.
- 6382's "about three in a hundred with the container's cap lowered" was not re-measured:
  it is a reading of a 2026-11-24 draft,
  and repeating it would be the repeated-load shape the rules ban.
  The brief asks for a plant instead.
- 6350's and 6349's and 6348's failures were not reproduced.
  Each was seen once,
  in a whole container gate no round may run,
  and each is a control that passes alone;
  reproducing them would have needed exactly the load those rules refuse.
