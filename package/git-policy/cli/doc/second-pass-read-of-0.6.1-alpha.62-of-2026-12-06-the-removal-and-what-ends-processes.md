# The second-pass read of the Git wrapper's 0.6.1-alpha.62: the removal and what ends processes

Second pass (same vendor),
not an independent review;
unapproved and non-final FINDINGS:
0 High,
1 Medium,
5 Low

## Tags and merges read, and how I know each thing

- Tags `monochromatic-git-policy-cli-v0.6.1-alpha.60` (`02efd3fb62`),
  `...-alpha.61` (`7ef41e4e31`,
  inside the range) and `...-alpha.62` (`c2a49086ce`) all exist locally.
  I exported alpha.60 and alpha.62 of `package/git-policy/cli` with `git archive` into folders of my scratch folder.
  Every line number in this page is a line of the file as the alpha.62 tag holds it.
  `N/` stands for `package/git-policy/cli/src/native/`.
- "Read" means I read the lines cited.
  "Reasoned" means I derived it from lines I read and did not run it.
  Nothing was built,
  run,
  mounted or timed,
  and no binary was run.
- The range holds 151 first-parent merges that touch the package
  (`git log --merges --first-parent <alpha.60 tag>..<alpha.62 tag> -- package/git-policy/cli`),
  1,020 changed files and 168,492 added lines,
  so I read by risk and not whole.
  I read the full message of these merges of my part:
  `8b447cb8f4` (issue 6923,
  the record folder),
  `e43e442b95` (the relative-part runtime directory),
  `f004b23c0f` (the screen locker),
  `4c248fb9ff` (round C4,
  endings before the plan),
  `569318daa1` (round C5,
  the fresh entry's order),
  `1669113606` (round C6,
  the resumed entry),
  `f80b731579` (issue 6900),
  `87f2dad8ac` (issue 6899),
  `b3cd68a4ea` (issue 6373,
  Git work a removal keeps),
  `ff91533e47` (an earlier release's units retired),
  `edb2f3f2aa` (a frozen service),
  `d2324e0d7d` (the service stop word).
  The other merges of my part I took by branch name and `git diff --shortstat <m>^1 <m>` only:
  the shutdown unmount pass (`efe6496e4f`,
  `26ab6378ac`),
  the doctor report (`2a0a2933ec`),
  the boot lines (`c0f49c2575`,
  `fb3bdb6e0f`,
  `70788a74b5`),
  the pid note (`d6c43b2950`),
  the locked unit stop (`906984403c`) and the removal files split under the line limit.
- The two release commits' subjects are claims too.
  Alpha.62's "a frozen service serves once" is `N/landing/service_commit.rs:338-351`
  (one replacement per command,
  `the.replaced_a_frozen_service` set before the call).
  Its "ZFS route's doctor report and shutdown unmount" are wired
  (`N/worktree_clone_mount_handler/handler_mode_dispatch.rs:462`,
  `N/checkout_boot_units/boot_gate_unit_text.rs:97, 122`,
  the unit's `ExecStopPost` line).
  Alpha.61's "a removal keeps Git work and names a locked holder" is `N/worktree/worktree_removal_keeps_git_work.rs`
  and the locked-holder refusal of merge `ff286a571f`,
  which I did not open.
- The alpha.60 read of my part
  (`doc/second-pass-read-of-0.6.1-alpha.60-of-2026-12-02-the-removal-and-what-ends-processes.md`)
  and its severity scale were read first.
  Its findings H1,
  H2,
  M1,
  M2,
  L2,
  L3,
  L5 and L6 were looked up again at alpha.62 (see "What holds").
  Its L1 (the subject naming rounds nothing called) is answered by merge `4c248fb9ff`,
  which wires C1 and C2 and removes C3's seat;
  its L4 and L7 I did not re-read.

## High

None found.
The signal and stop sites new in this range that I read each prove their target first or name a unit by a constant:
the service ending through the note and a pinned handle,
the replacement of a frozen service,
the earlier release's `systemctl --user stop` of three named socket units,
and the endings before the plan.
For those endings,
"weighed,
then pinned,
then signalled" rests on the alpha.60 read of `blocker_end.rs` and `process/member_signalled_through_its_pidfd.rs`;
`git diff --stat` between the tags shows both unchanged,
and also `the_never_end_set.rs` and `the_requesters_unit.rs`.
`the_weighing_the_act_makes.rs` changed in comments only (I read that diff).
The locked unit stop and the manager client I did not open (see "Not checked").

## Medium

### M1. Three refusals of the arm still say "Nothing was changed and nothing was ended" whatever the state

- What is wrong.
  `N/worktree_clone_forced_removal/the_sentences_of_a_stop_before_the_plan.rs`
  builds the sentences of a stop before the plan.
  Only `the_refusal_of_a_holder_the_command_may_not_end_by_name` (:357-379) takes the state the removal is in
  (`changed`,
  :361,
  :373).
  The other three print the `NothingYet` clause at a fixed site:
  `the_sentence_of_an_ending_that_did_not_finish` (:137-178,
  clause at :176),
  `the_sentence_before_the_plan` (:192-201,
  :199) and `a_holder_could_not_be_weighed` (:393-401,
  :399).
  Their callers are `the_path_holders_the_command_ends.rs:401` (an ending that did not finish),
  `:347` (the signal stage refused the request whole) and `the_holders_the_arm_ends_before_the_plan.rs:336, 344`
  (a holder that could not be weighed,
  at both positions).
  The clause (`the_refusal_sentences.rs:446`) reads "Nothing was changed and nothing was ended:
  the clone,
  its snapshots and the Git registration are as they were,
  the worktree stands mounted at {slot},
  and no destruction plan was written".
- Why it prints after a deleted lock.
  At the second position the lock's answer has already run
  (`N/worktree_clone_removal_proof_and_plan/removal_entry.rs:534-540`) and the endings come after it (`:395-400`),
  and that stop is wrapped with the lines of what force did
  (`a_stops_first_act.rs:88`:
  "what force did before this removal stopped,
  in the order it did it:
  ...
  then this removal stopped:
  ...").
  So one printed message names the deleted lock,
  and for an ending that did not finish the processes under "It ended:",
  and then says nothing was changed,
  nothing was ended and the Git registration is as it was.
  The question the arm is asked already carries the state (`the_holders_the_arm_ends_before_the_plan.rs:419`).
- The merges say it is mended.
  Merge `1669113606` says "The second position's refusal after a person's lock was deleted by the same command
  no longer says that nothing was changed",
  and merge `569318daa1` had named the state as its item (4):
  "a refusal at the second position (a pin it cannot prove,
  more holders than one act holds) still says nothing was changed while a lock may already be gone,
  a state nobody has met".
  The control that merge names,
  `a_removal_refused_after_a_persons_lock_was_deleted_names_that_lock` (`removal_completion_forced_arm_tests.rs:4211`),
  drives `AnArmThatRefusesOverTheStateItWasHanded` (:4222),
  whose sentence is built from the state it is handed,
  and asserts that sentence holds no "Nothing was changed" (:4245).
  It does not run the three sentences of the release arm that this finding names.
  The control `a_holder_whose_ask_the_kernel_refused_is_reported_beside_the_endings_it_made`
  (`the_path_holders_the_command_ends_tests.rs:659-720`) asserts "It ended:"
  and does not assert the clause away.
- The same three sentences at the resumed entry say "no destruction plan was written"
  while a plan an earlier run left stands,
  because the clause is fixed.
  `adopt_the_removal` reaches `a_holder_could_not_be_weighed` at both its positions
  (through `the_holders_the_read_sees`),
  and the other two at its second.
  Alpha.60's M2 plan half is therefore mended only for the one sentence that takes `changed`.
- A real run met it:
  not on record (the merge messages call the state one nobody has met).
- What a person loses:
  they are told the opposite of what happened,
  in the message that names it.
  Their lock is gone and,
  in the partial-ending case,
  a process was ended;
  or a plan stands that they are told was never written.
- Why Medium:
  it is alpha.60's M1 again,
  a sentence that tells a person the opposite of the state.
  The state needs two forces,
  a lock the add did not write,
  and a refusal of the weighing or the signal stage.
- Smallest mend:
  pass `changed` into the three sentences,
  which the request already holds,
  and one control per sentence over the release arm and not a stand-in.

## Low

### L1. A stop at the unmount or the plan write drops the lock's line and the endings' printed lines

- At both entries the endings are made after the last refusal a read can make and before the unmount
  (`N/worktree_clone_removal_proof_and_plan/removal_entry.rs:395-401`,
  `removal_resume.rs:354-360`).
  The line of the lock's deletion (`removal_entry.rs:534-540`) and the lines of the endings
  sit in `prepared.forced.lines`,
  and only a success or a stop wrapped by `the_stop_naming_what_force_did` carries them out.
  That wrap stands before the endings or inside the arm (`removal_entry.rs:371, 400, 547`;
  `removal_resume.rs:359`).
  Every exit after the endings is a bare `?`:
  at the fresh entry `unmount_and_write_the_plan` (`removal_entry.rs:410-418`;
  `removal_entry_unmount_and_plan.rs:134-190` makes the staging folder,
  the intent,
  `request_the_unmount` at :153,
  the answer's proof,
  the registration proof and the plan write at :184),
  and at the resumed entry a run of them from the staging folder to the plan write (`removal_resume.rs:372-408`).
  The stop prints its own sentence,
  for an unmount refusal `removal_stop_sentences.rs:296`:
  "the unmount step ... did not prove the clone absent (...),
  so the removal stops before it records a destruction plan
  and before the forced act is asked.
  Nothing was destroyed,
  ...".
  It names no lock and no ending,
  and `at_the_unmount` (`removal_self_cancelling_step.rs:115-164`) carries lines
  only from a stop that is already wrapped.
- The code's own contract says otherwise.
  `removal_completion.rs:89-92` says "every act of force travels out of the step that made it,
  so a stop names the lock where the entry had already deleted it",
  and `N/worktree_clone_forced_removal/the_sentences_of_a_stop_before_the_plan.rs:128` says
  "the lines of what the act already ended are the part no later command restores".
- No control reaches it.
  I opened the two `UnmountFailed` uses of `removal_entry_tests.rs`:
  :191 is a scripted unmount that refuses,
  and :653 (`an_unmount_that_is_not_proved_stops_before_the_plan_is_written`) enters with no force and no arm.
  `an_unmount_the_slot_refuses_stops_the_removal_before_the_act_is_asked`
  (`removal_completion_forced_arm_tests.rs:759-790`) uses `ScriptedForcedArm::ending_nothing()` and plants no lock.
  The other uses are in `removal_resume_guest_arm_tests.rs` (:150,
  :156),
  `unmount_request_tests.rs` and `removal_stop_tests.rs`,
  which I did not open.
- A real run met it:
  not on record in the merge messages,
  plan,
  README or SPEC that I searched (I searched no issue).
  Reasoned that the state is reachable:
  two forces,
  a holder the arm may end,
  and an unmount the handler then refuses (a holder that came after the read,
  or one still leaving after its signal).
- What a person loses.
  The line that says their lock was deleted is the only record that it went
  (`removal_forced_acts.rs:110-134` is a `remove_file` and a returned line,
  and the word "journal" is in neither that file nor `the_lock_a_removal_refuses.rs`).
  The printed lines of the processes the command signalled are lost too,
  though each ending is also filed as a journal entry
  (`N/worktree_clone_forced_removal/the_lines_of_the_endings_before_the_plan.rs:42`,
  `the_line_and_its_entry`).
  The sentence tells the person to "find what holds the clone,
  release it,
  and run the removal again",
  and the holder may be a process the command itself ended.
- Why Low:
  no sentence says the opposite here,
  so by the scale this is a sentence that says less than the code.
  If the coordinating session weighs the lost record of the lock more,
  it is a Medium.
- Smallest mend:
  map the later `?` of both entries through `the_stop_naming_what_force_did(stop, &prepared.forced)`.
  One control:
  an arm that ends a holder,
  then an unmount the slot refuses,
  and an assertion on the lines.

### L2. The resumed entry says the worktree "stands mounted" where a sibling sentence says it stays unmounted

- Reasoned.
  `adopt_the_removal` calls `the_state_the_arm_is_told(true, ...)` at both positions (`removal_resume.rs:324, 357`),
  which answers `TheCloneStandsAtItsSlot { an_earlier_runs_plan_stands: true }`
  (`the_holder_refusals_before_the_unmount.rs:306-315`).
  That prints "the worktree stands mounted at {slot},
  and the destruction plan an earlier run left stands" (`the_refusal_sentences.rs:488`).
  The stop a removal makes after the plan says "the clone stays unmounted ... run the removal again,
  which adopts that plan" (`removal_stop_sentences_for_the_holders.rs:84, 127`).
  So the adopted plan has two states behind it,
  a cancelled removal (mounted) and a removal stopped after the unmount.
  Alpha.60's M2 half about the plan is mended for the one sentence that takes the state (this page's M1 has the rest);
  its half about "mounted" is not.
- A real run met it:
  not on record (merge `1669113606` says the whole printed sentence was never printed from a run).
  What a person loses:
  told "mounted",
  they may work in the slot's underlay.

### L3. The record folder shrinks by one window per command only for gone holders

- `README.md:6202-6206` and `SPEC.md:17523-17536` say the sweep "removes the records of gone holders in that window"
  and that a folder of many records "shrinks by one window per command that takes a lock".
  The window is the first `MOST_ENTRIES_READ` (512) entries of the folder's own listing,
  before any filter
  (`N/lock/lock_holder_record_reads.rs:142`).
  The sweep removes a record only when every holder in it is gone and no standing lock names its number (:286-305).
  A record whose holder is of another PID namespace or another machine answers unknown and is kept
  (module doc :10-13;
  :293-296),
  and so are a running holder's record and a zero-length one (:164).
  Reasoned:
  a window's worth of such records at the front of the listing is never swept,
  the records behind them are never read,
  so no lock they would explain is proved abandoned,
  and each such lock keeps its bounded wait and its report (the safe side).
  A reboot clears the records of another boot.
- The round's own page uses this state as its measurement fixture:
  records that "the proof reads as unknown,
  so that no pass of any arm sweeps them" (package `doc/`,
  `the-record-folder-one-pass-lists-a-bounded-window-and-later-passes-walk-the-rest-2026-12-06.md:112-123`).
  It measures the cost of the window and does not say what such records do to the records behind them.
- A real run met it:
  not on record (the 1,756,015 records of issue 6923 were a broken command's).
  The state needs a checkout shared with other PID namespaces,
  such as containers that each leave a record per Git start.
  What a person loses:
  the automatic clearing of an abandoned lock,
  so the wait they already meet for a lock no record explains.

### L4. The pid note names a process by its start tick alone, and its doc says the locks do the same

- `N/service/service_server_pid_note_of_an_instance.rs:19` says "every lock in this program already records an owner
  this way".
  The lock records add the boot,
  the PID namespace and the machine to the birth
  (`N/lock/lock_holder_records.rs:179-225`),
  and a record of another boot is gone by that part.
  The note is `{pid} linux:{tick}` (`N/process/process_identity.rs:279`;
  `service_server_pid_note_of_an_instance.rs:235-252`),
  and `member_of_a_note` (`service_ended_through_a_pinned_handle.rs:229`) proves the tick and nothing of the boot.
- Within one boot a pid and a start tick name one process,
  so the pinned handle fails closed on a reused number
  (`service_ended_through_a_pinned_handle.rs:271-316`).
  Reasoned:
  a note that outlives a reboot could name a pid and tick that a process of the new boot also has,
  and `SIGKILL` then goes to it.
  A note outlives a reboot where the runtime directory is the account's home fallback
  (`N/service/service_host_of_a_worktree.rs:189-201`,
  used when no `XDG_RUNTIME_DIR` is set).
- A real run met it:
  no,
  and the coincidence is rare.
  What would be lost if met:
  a stranger's process.
  The mend is the boot part the locks already carry.

### L5. A service removes its note by reading it and then unlinking it

- `N/service/service_server_pid_note_of_an_instance.rs:666-676` reads the note,
  compares,
  then removes.
  A second service of the same instance that renames its own note into place between the read and the unlink
  has its note unlinked (the module doc names two services of one instance at once as a state that happens).
  Never met;
  the loss is that `service stop` then finds no note and says to end the process by hand.

## What holds

- Alpha.60's H1 (a parent that gave up released the claim over a child that may be running) is mended.
  `N/worktree_clone_forced_removal/the_detached_child.rs:221-230, 437-460, 503-508` answers `TheActMayBeRunning`
  for every refusal once a child exists (no line in time,
  a poll error,
  a line that is not text,
  a line it cannot read) and `NoActFollows` only before the fork or for the child's own "failed" line.
  `N/worktree_clone_removal_proof_and_plan/removal_completion.rs:114-121` hands the claim to the child for the variant
  that carries it.
  `the_childs_act.rs:233-237, 354-379` prints a sentence that names the plan,
  the receipt file and the lines file,
  and holds the cancel back.
  A child that fails after it took the claim (`getcwd`,
  `the_line_the_child_says_its_session_in.rs:115-121`) ends,
  so the parent's release then frees a claim nothing works under (reasoned).
  The second mend,
  the child writing its own kernel birth identity,
  is `N/lock/single_owner_claim_liveness.rs:144-149, 170-173`.
- Alpha.60's H2 (the locked-namespace test read an evidence process not shown to be in the namespace) is mended at its
  one caller:
  `the_tasks_the_act_weighs.rs:364-366` asks `the_namespace_of(holder.task) == Ok(holder.namespace)` first.
  Two reads remain (the link,
  then the owner),
  which merge `f80b731579` names.
- Alpha.60's M1 and the plan half of M2,
  for the sentences that take the state:
  `removal_entry.rs:359-371` makes the read and its refusals before the lock answer;
  `:534-547` and `:400` carry the lock's line out of later refusals;
  `removal_resume.rs:315-325, 354-359` does the same for the resumed entry;
  `the_refusal_sentences.rs:471-492` has the third state.
  The other refusal sentences are this page's M1.
- Alpha.60's L2,
  L3,
  L5 and L6 are mended.
  The cancel command is printed with `--` and a quoted slot
  (`the_refusal_sentences.rs:466`,
  `removal_stop_sentences_for_the_holders.rs:84, 127`);
  the hand-over line names the receipt file and the lines file (`the_childs_act.rs:309`);
  `rg` over the forced folder finds neither "writes no journal" nor "whose tasks a removal never ends".
- The service stop word ends a process only through the note and a pinned handle.
  `N/invocation/management_service_stop.rs:421-507` reads the note,
  calls `end_the_service`,
  and tells the four answers (sent,
  gone,
  unproven,
  not ours) apart;
  a process the note's identity does not prove is left alone (`service_ended_through_a_pinned_handle.rs:271-316`).
- A frozen service is replaced once per command,
  and only after `Ended::Sent` and a free address
  (`N/service/service_commit_starts_the_server.rs:103-149`;
  `N/landing/service_commit.rs:338-351`).
- The retirement of an earlier release's units removes a unit file only where it carries the wrapper's own marker
  (`N/service/service_server_earlier_release_units.rs`,
  `earlier_unit_files`),
  stops through `systemctl --user stop` of the three socket units `stop_unit_names` gives
  (the earlier release's instance,
  its shared `cli-git.socket` and this release's own unit name) within one bound,
  and does nothing when a service of this release or a newer one answers (`a_service_this_build_keeps_answers`).
- The shutdown unmount pass unmounts with `umount2(..., 0)` through a held descriptor
  (`N/worktree_clone_shutdown_unmount_pass/shutdown_unmount_sources.rs:259`),
  answers "held" on `EBUSY` and says that nothing was forced or detached (`one_mounts_unmount.rs:144-153`),
  and counts no readiness record of another boot (`the_boots_readiness.rs:193`).
- The doctor's covered-entry line does not turn a failed account read into a verdict:
  `N/machine_route_facts/the_route_section.rs:284-310` replaces the check's line by the unknown,
  so the sentinel owner `u32::MAX` in `the_covered_entry_read.rs` never prints.
- The Git work a removal keeps fails closed.
  `N/worktree/worktree_removal_git_work_it_would_destroy.rs:99-113` turns each unproved read into a reason that keeps
  the worktree;
  `worktree_removal_what_no_surviving_name_reaches.rs` counts every non-commit object a worktree's own state
  names as stranded and refuses on any Git error;
  `worktree_removal_the_names_that_survive_it.rs:265-296` counts a reflog entry only where Git's own expiry keeps it
  and the logs read the same before and after.
- Issue 6923's reading:
  `lock_holder_record_reads.rs:142` stops the listing at the bound,
  `:164` leaves out a record that names nobody,
  and `:286-305` removes only all-gone records no standing lock names.
  `abandoned_locks.rs` keeps `MOST_ENTRIES` (8,192) and drops only the `searched.complete` guard of the sweep
  (diff of the two tags),
  which its comment and the README say.
- The screen locker's list holds one name of fifteen characters,
  compared after the kernel's own cut
  (`N/worktree/worktree_process_inside.rs:302-374`),
  and the notice says the removal went on past a listed program (`worktree_landed_sweep_notice.rs:110`).
- The relative-part runtime-directory merge `e43e442b95` changes no release code
  (its diff of `src` holds two deleted test-support files,
  three lines of source-guard lists and test code).

## Not checked

- Nothing was run:
  no build,
  test,
  guest arm,
  ZFS call or `systemd` call.
  Every "reasoned" in this page stays unshown.
- Read in full with the comment lines left out:
  `the_boots_readiness.rs`,
  `service_ended_through_a_pinned_handle.rs`,
  `service_server_earlier_release_units.rs`,
  its `_the_stop.rs` and `the_covered_entry_read.rs`.
  Read in ranges:
  `the_detached_child.rs` (200-514),
  `the_childs_act.rs` (150-379),
  `the_line_the_child_says_its_session_in.rs` (40-348),
  `lock_holder_record_reads.rs` (1-363),
  `management_service_stop.rs` (1-135,
  205-855),
  `removal_entry.rs` (320-610),
  `removal_resume.rs` (1-40,
  160-431),
  `removal_completion.rs` (60-320),
  `the_tasks_the_act_weighs.rs` (325-585),
  `service_server_pid_note_of_an_instance.rs` (196-770),
  `the_holders_the_arm_ends_before_the_plan.rs` (380-610),
  `the_path_holders_the_command_ends.rs` (290-420),
  the Git-work files named under "What holds" by function,
  and the README and SPEC passages cited.
- Not opened:
  `the_stop_of_one_locked_unit.rs` and the manager client (merges `906984403c`,
  `56c1836a61`),
  `the_never_end_set.rs` and `the_weighing_the_act_makes.rs` (not re-read at alpha.62),
  `worktree_removal_hidden_edits.rs`,
  `worktree_removal_detached_head.rs`,
  `worktree_removal_nested_repository.rs`,
  `worktree_removal_a_notes_merge_that_stopped.rs`,
  the Btrfs subvolume removal files,
  the doctor's other lines,
  `service_server_start_through_the_manager.rs`,
  the ZFS boot units' text,
  every guest arm and every `_tests.rs` not named.
- Not decided:
  whether a service that takes the connection and greets nothing for the whole start wait can be a healthy
  service busy in a landing (`reach` in `service_client_reach_service_the_waits_own_steps.rs` ends the wait at that
  silence);
  I read the greeting site (`service_server_connection_handling.rs:118`,
  an async task) and not the runtime that carries it.
- Not decided:
  whether `a_typed_removal_of_git_work_refused` (`worktree_removal_git_work_it_would_destroy.rs:192`)
  letting a command go to Git when `registered_worktree` cannot read the registration (`.ok()?`) ever differs from what
  Git itself does with that registration;
  I read the function and not Git's side.
- Kernel behaviour taken from the code's own comments and not probed:
  the `TASK_COMM_LEN` cut,
  `statx` and the immutable flag,
  and `umount2` with no flag on a busy mount.
