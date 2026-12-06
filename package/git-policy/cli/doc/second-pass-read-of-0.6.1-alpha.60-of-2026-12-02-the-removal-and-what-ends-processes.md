# The second-pass read of the Git wrapper's `0.6.1-alpha.60`: the removal, and what ends processes

Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-02 as the reader wrote it,
with its own line breaks;
what was done about each finding is recorded by the rounds that mend them.
The coordinating session read the source lines the two High findings and finding L1 rest on,
at the release's tag,
and they are as the reader quotes them;
nothing here was run.

Second pass (same vendor),
not an independent review;
unapproved and non-final
FINDINGS:
2 High,
2 Medium,
7 Low

## Read of monochromatic-git-policy-cli 0.6.1-alpha.60: the removal of a ZFS clone worktree and what ends processes

Read on 2026-12-02 (plain `date`:
09:39 EST).
Read only:
no build,
no test,
no binary of this repository,
no mount,
no clock change.

## Tags read, and how I know each thing

- Tags `monochromatic-git-policy-cli-v0.6.1-alpha.59` (`5ac217d8ba`) and `monochromatic-git-policy-cli-v0.6.1-alpha.60` (`02efd3fb62`) both exist locally.
  Both trees were exported with `git archive` into folders of the scratch folder;
  every line number below is a line of the file as the newer tag holds it
  (`src/native/` is `package/git-policy/cli/src/native/`;
  `forced/` is `src/native/worktree_clone_forced_removal/`;
  `order/` is `src/native/worktree_clone_removal_proof_and_plan/`).
- "read" means I read the lines cited.
  "reasoned" means I derived it from lines I read and did not run it.
  One sample of this machine's state:
  `/proc/sys/kernel/pid_max` answered 4194304 (used in finding H2 only).
- The plan (`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`) was read at its Status hand notes,
  "What the last merge already built",
  rounds A1,
  B1 to B6,
  C1 to C7,
  D1,
  D2,
  E1 to E3,
  and "The order".
- The merges between the tags that touch my part (`git log --merges --first-parent`):
  rounds A1,
  B1,
  B2,
  B3,
  B4,
  B5,
  B6,
  C1,
  C2,
  C3 (seat only),
  E2,
  and the issue rounds
  6793,
  6808,
  6810,
  6814,
  6816,
  6817,
  6818,
  6819,
  6820,
  6821,
  6822,
  6823,
  6824,
  6825,
  6828,
  6832,
  6833,
  6835,
  6836,
  6850,
  6860,
  6864,
  6874,
  6883,
  6886, 6557.
  Rounds C4,
  C5,
  C6,
  C7,
  D1,
  D2,
  E1,
  E3 have not merged.

## Verdict in one paragraph

Two High findings,
both in code this release added,
and neither met by a real run on record.
H1:
round B6 bounded the command's wait for the detached child,
and the refusal it produced does not hand the claim over,
so a slow child that has already taken the claim
has it overwritten as "released" by its own parent,
and the person is told "nothing was ended" and offered `cancel-worktree-removal`,
the second writer the claim exists to stop.
H2:
the test for "the kernel locked this namespace" reads the namespace of the one process the scan kept as evidence and never checks that process is still in the namespace it is the evidence for;
if it has changed namespace,
every task of an ordinary holder namespace is ended with no read that it holds the clone.
Apart from those two,
every route that sends a signal goes through one pin (`pidfd_open`,
number and start time proved either side,
read in `process/member_signalled_through_its_pidfd.rs:277-297`) and ends a process only on a read that showed it holds the clone,
or a task of a namespace the kernel locked
(the owner's own decision,
not counted).
The Mediums are two sentences that tell a person the opposite of the state:
after a two-force removal deleted a person's lock,
the new refusal before the unmount says "Nothing was changed" (M1),
and at the resumed entry it says "no destruction plan was written" while one stands (M2).
The release's own subject line says three things that no removal does yet:
the read of the command's own namespace (C1),
the endings before the plan (C2) and the hand-over to a new program (C3) are merged and called by no release code (L1).
A removal that meets a state a later round handles is mostly refused truthfully (a shell standing in the clone stops the unmount and the sentence says no force count reaches it,
`order/removal_stop_sentences.rs:296`);
the two states that go on as if the later round existed are the lock answer before the read (C5's subject,
M1) and the resumed entry's clause (C6's subject,
M2).

## What the code at the newer tag does with a process (read)

Routes by which this release signals a process,
stops a unit,
unmounts,
destroys a dataset or deletes a tree,
in my part:

1. Signal:
   `forced/blocker_end.rs:269-364` `end_the_blockers` through `PinnedMember::open` and `pin.signal(ASK)` / `pin.signal(KILL)`.
   I read `process/member_signalled_through_its_pidfd.rs:60-400` and the diff between the tags does not touch that file:
   `open` proves the start time,
   opens `pidfd_open`,
   proves the start time again,
   and refuses (`Gone` / `Unproven`) on any difference;
   `signal_through` is `pidfd_send_signal` on that descriptor;
   only `ESRCH` is read as gone.
   `end_the_holders_the_request_names` (`blocker_end.rs:464-548`) refuses the whole request past 1,024 holders or for a kind the table does not end by ending its blockers,
   and pins the requester first.
   Callers in release code:
   `forced/the_acts_shapes_and_endings.rs:195` (`end_here`),
   reached from the command (`forced/the_act_the_removal_asks_for.rs:461`) and from the detached child (`forced/the_childs_act.rs:525`).
   Not called by release code:
   `forced/the_path_holders_the_command_ends.rs:271` (round C2;
   `rg` over `src/native` finds no caller outside its own tests and the `items_nameable_from_outside_release.txt` list).
2. What a read proves before the signal (read):
   `forced/the_tasks_the_act_weighs.rs:330-532`.
   For each task of each holder namespace:
   record read and not exited (:370-387,
   number and start time taken here);
   its mount-namespace link equals the scan's namespace now (:400-418);
   one read shows the clone in cwd,
   root,
   an open descriptor or a mapping (`forced/the_live_process_table.rs:why_this_task_holds`),
   or the namespace is locked and every task counts (:419-423,
   and finding H2);
   its control-group line is readable (:447-462,
   a refused read is passed over and named,
   not ended);
   a kind the table ends by ending blockers (:472-486).
   Then `forced/the_weighing_the_act_makes.rs:215-255` adds the never-end set's half.
   The pin at signal time proves the number still names the process whose start time the weighing read,
   so a number recycled between the weighing and the signal is never signalled.
3. Who the never-end set spares (read,
   `forced/the_never_end_set.rs:296-395`):
   the command (number and start time),
   pid 1,
   tasks the kernel lists in the command's own unit,
   the command's own control group and groups below it,
   and everything above the unit
   (including a path that climbs out of the control-group namespace's root,
   :455-472,
   587-589).
   The command refuses the halves no arm ends before it forks (`forced/the_act_the_removal_asks_for.rs:144-161, 428-436`);
   the child ends the unit half (`forced/the_acts_shapes_and_endings.rs:141`).
4. Unmount:
   only through the root handler's request in `order/removal_entry_unmount_and_plan.rs` and `order/removal_resume.rs:330-341`;
   nothing in my part unmounts by itself.
5. Destroy:
   `order/removal_head_destroy.rs` and the plan steps,
   not changed by this diff (I read `:307-322`,
   which compares the clone's GUID and nothing else before it asks;
   the rest not re-read,
   the alpha.59 read read them).
6. Unit stop:
   none in my part.
   `the_tasks_the_act_weighs.rs:463-471` refuses a locked task of the account's own manager's unit,
   because the stop through the manager (round E1) is not built.
7. Delete:
   `worktree/worktree_removal_the_folder_a_removal_left.rs:537-632` (see "Lost work" below);
   the person's lock `order/removal_forced_acts.rs:110-134`;
   records `order/removal_records_end.rs:290`;
   an unfilled-copy record `worktree_copying/worktree_copy_unfilled_record.rs` (`remove_file_if_present` of the record of a worktree that is gone).
8. Self-signal:
   `worktree_clone_add_route/add_route_plan.rs:365` `libc::raise(SIGKILL)` is a fault-injection switch armed from the environment (`Stops::from_environment`,
   :258);
   it ends the wrapper itself and no other process.
   Unchanged by the diff;
   named,
   not counted.

## Lost work, at no fault and at one fault (read, reasoned where marked)

- Commits,
  tracked edits and untracked files of a worktree on the ZFS route:
  the destroy is unchanged and runs only after the plan's proofs;
  a two-force removal destroys a changed worktree by the owner's decision ("Three guards stay under two forces",
  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`),
  so that is accepted and not counted.
  The one new way a clone could be destroyed that a person did not want is finding H1 (a cancel racing the child's destroy),
  reasoned.
- The look at the freed name (`worktree_removal_the_folder_a_removal_left.rs`):
  a folder is taken (whole tree,
  by `remove_tree_beneath`,
  which follows no link and refuses a foreign volume) only when every name at its top is a name a record of the wrapper says one of its writers writes there
  (`a_record_shows_our_writer_left_this`,
  :472-511;
  the copy's journal names,
  :295-332,
  a filling's work item,
  :350-398;
  a relink names none,
  so nothing of it is taken).
  Any other folder stays and is named.
  One fault (a record unreadable) makes the folder stay.
  I found no way a person's file goes except through a name a record lists.
- The copy's interrupted-checkout recovery (`worktree_copying/worktree_copy_interrupted_checkout.rs:is_the_adds_unfilled_copy`) lets Git's checkout fill a file of zero bytes at a name the source holds a file at;
  nothing of one byte or more is replaced.
  Zero bytes is no work.
- The migration's `--remove-old` carry now leaves `.git/cli-git-lock-holders` out whole (`subvolume/subvolume_run.rs:own_record_folder`);
  that folder holds this program's own bookkeeping,
  so no person's file is skipped by it.
- A person's lock on the registration is deleted by two forces before any read of the holders (finding M1).
  The lock file holds the person's own words;
  the line that names the deletion is lost at the new refusal.
  This is the one certain loss of a person's own data I found,
  and it is a lock and not a commit or file.
- For the other changed files of `worktree_copying/`,
  `worktree/` and `subvolume/` I read the diff and searched its added lines for `remove_file`,
  `remove_dir`,
  `unlink`,
  `rename`,
  `kill`,
  `SIGKILL` and `umount`:
  the only added delete is the record removal named in route 7.

## What a person is told, against what the code did

Sentences I read against the code:
the hand-over line (`forced/the_childs_act.rs:248-288`),
the refusal of a child that could not be started (:196-209),
the three refusals after the plan (state clause `forced/the_refusal_sentences.rs:354-356`,
true),
the refusals before the unmount (`NothingYet`,
:350-353),
the act that ended some and not all (`forced/the_acts_shapes_and_endings.rs:563-618`,
true),
the unmount refusal (`order/removal_stop_sentences.rs:296`,
true:
it says no read names a holder of the command's own namespace and no force count ends one),
the two holder-scan stops (`order/removal_stop_sentences_for_the_holders.rs:58-104`),
the folder that came back (`worktree/worktree_remove_reports.rs:a_folder_that_came_back_report`).
The false or unfaithful ones are findings H1,
M1,
M2 and L2 to L4 and L6.

## Findings

### High

#### H1. A parent that gives up on a slow child releases the claim over the child's own record, and tells the person nothing was ended

- Where (read).
  Round B6 bounds the parent's wait (`forced/the_detached_child.rs:769-792`,
  `window.give_up()` is 4 heartbeats of 1,000 ms,
  `forced_arm_numbers.rs:89, 130, 348-349`) and answers `ChildRefusal { calling: THE_NOTHING_SAID_STEP, said: "the child did not say which session it started within {} ms, so the act may be running: ..." }`.
  The same refusal type answers "the line the child wrote is not text" (:798-802) and a child that ended before it said (the doc of `detach`,
  :669-681,
  lists these three as "the act may be running").
  The caller turns every refusal into "two forces were given,
  and {reason},
  and the child that may end it could not be started ({calling}:
  {said}),
  so nothing was ended.\n{state}" with the state clause "Nothing was destroyed,
  and the clone has left its slot ... `cancel-worktree-removal` ... puts the clone back" (`forced/the_childs_act.rs:196-209`).
  That refusal travels as `TheForcedArmMadeNoEnding` (`forced/the_holders_a_force_ends.rs:155-160`,
  `order/removal_act_the_order_asks_for.rs:170-174`) and out of `complete_the_removal` by `Err(stop) => return Err(stop)` (`order/removal_completion.rs:116`);
  only `TheActWentToAChildOfItsOwnSession` calls `hand_the_claim_to_the_child` (:108-115).
  So the command's claim drops:
  `OwnerClaim::drop` calls `release` (`lock/single_owner_claim.rs:341-364`),
  which calls `rewrite_as_released` (`lock/single_owner_claim_files.rs:224-234`):
  a rename of a "released" record over the claim file,
  with no look at who owns the file now.
- The child's order (read,
  `the_detached_child.rs:904-937`;
  `lock/single_owner_claim.rs:388-448`):
  `take_claim_over` writes a private file and syncs it,
  renames it over the claim path (`rewrite_as_owned`,
  `single_owner_claim_files.rs:209-220`),
  then syncs the directory and reads the generations again;
  only then `writes_the_session_it_started`.
  The rename comes before the directory sync.
  A slow sync (this repository counts a slow fsync as normal) that carries the child past the parent's 4 seconds after the rename leaves the child owning the claim and the parent giving up:
  the parent's `release` then overwrites the child's record with "released".
  The child never reads the claim again (nothing after :915 reads it);
  it writes its line to a pipe nobody reads (dropped,
  the control at `the_detached_child_tests.rs:1409-1413` asserts the child "went on and made the act"),
  ends the holders and makes the rest of the removal.
  The other order (the stall before the rename) is safe:
  the child's takeover then finds the released file still the newest generation and rewrites it,
  or refuses if a newer generation exists.
- Quoted,
  the comment that names this harm for the one path that avoids it:
  "a release here would put a released record over the child's own claim and let a second command destroy the same clone while the child still works" (`order/removal_completion.rs:99-103`).
  B6 added a path to it.
- Faults:
  none needed.
  Two slow syncs of about 2 to 4 seconds each (file,
  then directory) already put the rename before the 4 seconds and the line after them.
- A real run met it:
  not on record.
  The round's control plants the stall on purpose and asserts the child goes on;
  no control reads the sentence or the claim file after the parent's drop.
- Lost (reasoned,
  not run):
  the slot's claim says free while a child ends holders and destroys.
  The sentence the person reads says nothing was ended and names `cancel-worktree-removal`;
  `cancel-worktree-removal`,
  `git worktree add` and a second removal all take a new generation of the claim and meet no busy owner.
  I found no re-read of the plan,
  the intent or the claim between the child's takeover and its destroy (`order/removal_completion_head_present.rs` has no such read;
  `order/removal_head_destroy.rs:307-322` compares the clone's GUID only).
  So a cancel that puts the clone back is followed by the child's destroy of a dataset with the same GUID,
  unless the dataset is busy.
  What I did not read is what the pool does with a destroy of a clone that a cancel re-attached;
  the lost thing is the person's re-attached worktree.
  The statement "nothing was ended" is also false of the processes the child then ends.
- Smallest mend:
  for the three "may be running" refusals,
  call `hand_the_claim_to_the_child` on the command's claim before it returns,
  so the drop never rewrites the file (a child that has not taken the claim yet finds it the newest generation and takes it,
  or finds a newer one and stops,
  `take_claim_over`),
  and print the sentence for that state:
  the child may be running,
  the receipt and lines files are the record,
  no cancel until it ends.
  Controls:
  the stall after the rename (claim file still names the child after the command returns),
  and the sentence.

#### H2. The locked-namespace test reads a process the scan kept as evidence and never checks it is still in the holder's namespace

- Where (read):
  `forced/the_tasks_the_act_weighs.rs:345` `let locked: bool = namespaces.is_locked(holder.task.as_path());` and `forced/the_live_process_table.rs:is_locked` (:185-192):
  `read_the_owner(<holder.task>/ns/mnt)` then `owner.locked()`;
  a failed read answers false.
  `holder.task` is the one process the scan recorded as evidence (`clone_holder_scan/namespace_holder.rs:41-42`,
  `/proc/<pid>` in its example;
  `order/the_scan_as_the_arm_asks_about_it.rs:71-76`).
  Every other read of a task is compared with `holder.namespace` (:400-418);
  this one is not.
  When `locked` is true every task whose link equals the holder's counts as holding it (:422) with the kind `LockedHolder` (:565-577) and is ended (the owner's rule for a locked namespace,
  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1106`,
  which is not in question).
- Reasoned (not run):
  if the evidence process,
  between the scan and the weighing (one command,
  milliseconds to seconds),
  changes its own mount namespace into one a new user namespace owns (`unshare` or `setns`,
  as a sandbox launcher does),
  or exits and its number is taken by a process of such a namespace,
  `locked` is true for a holder namespace that is not locked,
  and every other task of that ordinary namespace is ended whether or not a read shows it holds the clone.
  The pin proves each task's own number and start time;
  the reason the task counts is borrowed from another thing.
- Faults:
  one event outside the tool:
  the evidence process changes namespace or ends and its number is reused (the second needs the pid counter to wrap;
  `pid_max` is 4194304 here,
  so the first is the reachable one).
  By the brief's rule a read that could be of another thing,
  ending a process,
  at one event,
  is High.
  The window is the milliseconds between the scan and the weighing,
  and the process must be the one the scan happened to keep.
- A real run met it:
  no,
  not on record.
  Lost:
  processes of the person's session in a mount namespace that held a copy of the clone and were not shown to hold it.
- Smallest mend:
  read the owner from a task whose `ns/mnt` link was just checked equal to `holder.namespace` (the loop's own `task`,
  after :416),
  or compare the evidence process's current link with `holder.namespace` and answer "not locked" on a mismatch.
  One control with a stand-in table whose evidence task names another namespace.

### Medium

#### M1. A two-force removal deletes a person's lock, and the new refusal before the unmount then says nothing was changed

- Where (read):
  the order is `order/removal_entry.rs:enter_the_removal_over` (:336-389).
  `prepare_the_removal_over_a_plan` (:480-511) calls `the_locks_answer` (`order/the_lock_a_removal_refuses.rs:113-131`),
  which for two forces calls
  `delete_the_persons_lock` (`order/removal_forced_acts.rs:110-134`:
  `std::fs::remove_file(path)` of the lock file);
  only afterwards (:358-364) `refuse_the_holders_a_read_sees_before_the_unmount` runs.
  Its refusal is `RemovalStop::TheForcedArmMadeNoEnding { said }` (`order/the_holder_refusals_before_the_unmount.rs:165-170`) with the clause `what_the_removal_has_changed(slot, NothingYet)` (`forced/the_refusal_sentences.rs:350-353`):
  "Nothing was changed and nothing was ended:
  the clone,
  its snapshots and the Git registration are as they were,
  the worktree stands mounted at ...,
  and no destruction plan was written."
  The acts of force the preparation made travel out only through `the_stop_naming_what_force_did`,
  applied inside `prepare_the_removal_over_a_plan` (:504-510) and at the head-present path (`order/removal_completion.rs:219-220`);
  this refusal is returned by `?` at :364 and the post-plan act's refusals by `?` at `order/removal_completion.rs:205`,
  so none of them names the lock.
  The resumed entry (`order/removal_resume.rs:285-318`) runs the same lock answer first.
- The code quoted,
  the order:
  `the_locks_answer(...)?` then `forced.lines.push(line)` (:497-503) ... `refuse_the_holders_a_read_sees_before_the_unmount(...)?` (:358).
  No control joins the two (`rg 'NothingYet'` over the tests finds none that plants a lock;
  `removal_entry_tests.rs:805-873` deletes the lock and enters).
- Faults:
  none.
  Needs two forces,
  a lock on the registration whose words are not the add's,
  and any refusal the read makes (a holder's record this account may not read,
  a refused hold read of a non-dumpable process,
  a locked holder that is the account's manager's unit,
  a command the manager started with no unit in its line).
- A real run met it:
  not on record.
  The plan names the state as a defect it leaves for round C5 ("today the lock is deleted before any read",
  plan lines 1452-1455);
  no issue names it (`gh issue list --search` on the lock,
  the read and the clause answered nothing;
  issue 6793 is the open parent of the order).
- Lost:
  the person's lock (their reason for locking,
  which Git's `worktree lock` stores) and any protection it gave;
  and the person is told the opposite of what happened,
  with no line that says the lock went.
- Smallest mend:
  make the refusal at :358 and the post-plan refusals carry `the_stop_naming_what_force_did(stop, &prepared.forced)`;
  or run the read before the lock answer (round C5).
  One control:
  lock plus a refusing holder,
  assert the sentence names the deleted lock.

#### M2. At the resumed entry the refusal before the unmount says no plan was written while a plan stands

- Where (read):
  `order/removal_resume.rs:adopt_the_removal` (:285-384) takes `standing` (a plan an earlier run left,
  :297-302),
  then calls `refuse_the_holders_a_read_sees_before_the_unmount` at :312-318.
  Its refusal appends `WhatTheRemovalHasChanged::NothingYet` (`order/the_holder_refusals_before_the_unmount.rs:165-170` over `forced/the_refusals_before_the_clone_leaves_its_slot.rs:257-268`),
  whose text (`forced/the_refusal_sentences.rs:350-353`) says "the worktree stands mounted at ...,
  and no destruction plan was written".
  The same read is called from the forced start past an unreadable plan (`order/removal_forced_start.rs:90-94`),
  where an unreadable plan file stands.
- Quoted:
  "...the worktree stands mounted at {slot},
  and no destruction plan was written."
  The README repeats it:
  "A sentence a read prints before the unmount says the worktree stands mounted at its slot with no plan written" (README diff,
  the removal section).
- Two halves.
  "No destruction plan was written" is false at every adopted plan (read:
  `standing` is `Some`).
  "The worktree stands mounted" is false where the earlier run stopped with the clone unmounted and the plan standing;
  it is true where the earlier run was cancelled (the plan is kept and the clone is back at its slot,
  per `order/removal_resume.rs:5-9`).
  The state I can name from the code's own sentences is the first:
  a removal that stopped after the plan ("the clone stays unmounted ... run `git worktree remove --force --force` again",
  `order/removal_stop_sentences_for_the_holders.rs:68, 100`),
  then the second run meets a refusing read.
  The sentence then says the opposite and offers no `cancel-worktree-removal`.
  Reasoned for the unmounted half,
  read for the plan half.
- Faults:
  none.
  A real run met it:
  not on record.
  The plan records it as a defect of the release that round C6 mends (plan lines 1498-1510,
  "So today a refusal at the resumed entry tells a person 'no destruction plan was written' while one stands").
- Lost:
  nothing is lost by this run (nothing changed in it);
  a person told "mounted" for an unmounted worktree may work in the slot's underlay.
- Smallest mend:
  a third clause for this state (C6's own words),
  or pass the entry's own state (`standing.is_some()`) into the read so it says which clause.
  One control per entry.

### Low

#### L1. The release's own subject names three things the code does not do

- `git log` subject of the release commit:
  "Two forces read the holders in the command's own namespace before the first unmount,
  refuse or end them before the plan,
  and hand the removal to a new program".
  Code at the newer tag:
  the read (`forced/the_path_holders_in_the_commands_namespace.rs:84`,
  round C1) and the ending (`forced/the_path_holders_the_command_ends.rs:223`,
  round C2) have no caller;
  the seat for the hand-over
  (`foundation/the_holders_a_forced_removal_hands_over.rs:244` `the_place_of_the_act_before_the_plan`) has no caller and no program starts (`rg 'the_start_before_the_plan'` finds nothing;
  the plan's own note says C3 "merged a seat and no start",
  plan lines 38-53,
  1267-1298).
  A shell standing in the clone still stops the unmount,
  and the README and SPEC,
  the unmount sentence and the plan all say so truthfully.
  `forced/mod.rs:291-295` lists `the_path_holders_the_command_ends.rs` as "the path holders ... that a two-force removal ends before its plan" in the present tense,
  in the same doc whose first paragraph (:21-23) says nothing in the folder ends a holder except the act's caller and the child.
  I read `the_path_holders_the_command_ends.rs` and `the_path_holders_in_the_commands_namespace.rs` whole against their sections (they match);
  the three other files of rounds C1 and C2 I did not open.
- Faults:
  none.
  A real run met it:
  not on record.
  Lost:
  nothing;
  a person reading the release line expects a shell in the clone to be ended and meets the unmount sentence instead.
- Smallest mend:
  the release line says what is wired (the read before the unmount,
  the refusals,
  the pieces for a later round);
  `mod.rs` says "built,
  called by no command yet".

#### L2. The new holder sentences print the cancel command with the slot unquoted, and one clause prints it without the end-of-options mark

- `order/removal_stop_sentences_for_the_holders.rs:68` and `:100` print `cancel-worktree-removal {slot}` with `slot` taken raw (`order/removal_completion_holder_scan.rs:87, 93`,
  `String::from(input.entry.slot)`).
  A slot name may hold `;`,
  `$`,
  `&`,
  `(` or a quote and may begin with `-` (`worktree_clone_mount/slot_name.rs:24-44` refuses only empty,
  `.`,
  `..`,
  `/`,
  a leading dot,
  whitespace and controls).
  `forced/the_refusal_sentences.rs:355` quotes the slot (`quoted(slot)`) but not with `--`;
  the cancel parser reads a first word that begins with `-` as an option (`worktree_clone_removal_cancel/cancel_arguments.rs:202`) and accepts `--` (:189).
  The alpha.59 L4 (issue 6818) mended four commands (`the_childs_act.rs:272`,
  `the_acts_shapes_and_endings.rs:606`,
  `the_failed_acts_receipt_sentence.rs`),
  and a guard holds those four;
  these are the same class in the sentences the same release added.
- Faults:
  none.
  A real run met it:
  no (a slot with a metacharacter or a leading dash is rare).
  Lost:
  a printed command that errors or runs something else.
- Smallest mend:
  `cancel-worktree-removal -- {quoted}` in all three,
  and add the three sentences to the guard that holds the four.

#### L3. The hand-over line calls a file a folder and does not name the file that holds the report

- `forced/the_childs_act.rs:275`:
  "files its own answer in the receipts folder at {receipt}" where `{receipt}` is `request.trace.receipt`,
  a file under `forced-acts/` of the wrapper's own record,
  not the handler's receipts folder.
  The lines file (`request.trace.lines`),
  where this release now files the endings and a finished removal's report (`the_childs_act.rs:593-594`),
  is named nowhere in the line;
  the README says a person reads it (README diff,
  "the lines it files beside that receipt").
  This is the part of alpha.59's M3 that its round did not mend (the reason was mended,
  the folder/file wording was not).
- Faults:
  none.
  Lost:
  a person looking for the report of a finished handed-on removal has no pointer to it (the owner's answer of 2026-12-01T08:32 leaves the pointer to round C7).
- Smallest mend:
  "files its answer at {receipt} and the lines of what it ended and destroyed at {lines}".

#### L4. The sentence for a folder no record names offers `rm --recursive` on weaker words than the README and SPEC promise

- Code (`worktree/worktree_remove_reports.rs:a_folder_that_came_back_report`,
  the last `format!`):
  "... Once nothing writes there,
  `rm --recursive {operand_target}` takes it,
  and the `git worktree add` you want then finds the path free."
  For the case the same function names ("no record of this program names it any more,
  so a program outside it wrote there",
  "Nothing in it was deleted,
  so this command kept it"),
  README says the line gives "the command that takes it once you are sure it holds nothing of yours" and SPEC "once the person is sure it holds nothing of theirs".
  The code's condition is that nothing writes there,
  which is not the condition the docs state.
- Faults:
  none.
  A real run met it:
  no. Lost:
  a person may delete a folder another program wrote because the sentence asked only that nothing writes there.
- Smallest mend:
  put the docs' words in the sentence for the kept-because-no-record case.

#### L5. Two module docs still say the act writes no journal

- `forced/the_acts_journal_lines.rs:18` "This build's act runs in the wrapper's own process and writes no journal",
  `forced/forced_receipt.rs:18` "and no journal is written".
  Round E2 (`ed1e6867ff`) files one journal entry per ending
  (`forced/the_journal_entry_of_one_ending.rs:57-94`,
  called at `the_acts_shapes_and_endings.rs:277`);
  README and SPEC say so.
  The plan's hand note names the first as owed to round E1.
- Faults:
  none.
  Lost:
  nothing.

#### L6. The refusal reason for the unit half still says its tasks are never ended

- `forced/the_refusal_sentences.rs:139-142`:
  for `SparedBy::Caller | SparedBy::RequesterUnit` the reason is "that process is a task of the unit {},
  which runs the removal and whose tasks a removal never ends".
  The child ends the unit's tasks (`the_acts_shapes_and_endings.rs:141`;
  README and SPEC now say so).
  Today the sentence is printed only for `Caller` (the command's own process):
  a `RequesterUnit` holder always forks first.
  It names a rule the code does not keep.
  Alpha.59 section 3 named it;
  not mended.
- Faults:
  none.
  Lost:
  nothing.

#### L7. The never-end set's refusals are made after the unmount and the plan, for a reason that is not true

- `forced/the_weighing_the_act_makes.rs:6-8, 13-22` says the set "is read from the command's own unit and its recorded caller,
  and the command's own record exists only after the plan wrote the request,
  so this half runs where the plan is".
  The set's inputs are the command's own `/proc/self` record (`the_act_the_removal_asks_for.rs:369`),
  its unit line and its own-group line (:344-411);
  the read before the unmount already reads the last two (`forced/the_refusals_before_the_clone_leaves_its_slot.rs:183-204`).
  The nonce the plan carries is only the requester's authority for a signal.
  So a removal that the set will refuse (the account's manager,
  pid 1,
  a group above the command,
  the command itself) first unmounts the clone and writes the plan,
  then refuses with a true sentence (`forced/the_acts_shapes_and_endings.rs:155-162`).
  The owner's "Refuse first" (2026-11-30) asks for refusals a read can make before the unmount.
  The plan assigns this to round C4 ("the command's own refusals from round B1 ... all before the plan"),
  so it is named,
  not decided.
- Faults:
  none.
  A real run met it:
  not on record.
  Lost:
  nothing;
  the worktree is out of its slot and `cancel-worktree-removal` puts it back (the sentence says so).
- Smallest mend:
  build the set from the pre-unmount read and make the same refusals there.

### Half-built: each merged round against the code, and what a state meant for a later round does

- A1:
  record only (not opened beyond the plan's account).
- B1:
  in code (`the_act_the_removal_asks_for.rs:144-161, 428-436`);
  B2:
  controls exist (`the_acts_shapes_and_endings_tests.rs:256-266, 479, 521, 625`,
  `the_child_refuses_the_halves_no_force_count_ends`;
  I did not run them red);
  B3:
  the guest arm asserts `!reading.holder_ended` (`binary/binary_zfs_removal_force_guest_holders_tests.rs:643, 692, 782`),
  not run by me;
  B4:
  the three refusals carry the state (`the_weighing_the_act_makes.rs:277-291`,
  `the_acts_shapes_and_endings.rs:155-162`;
  the blind-scan sentence no longer exists by decision,
  6820);
  B5:
  in code (`the_childs_act.rs:593-594`,
  `order/removal_completion.rs:265-316`);
  B6:
  the parent's wait is bounded (H1 is what that bound produced).
- C1,
  C2:
  the two files I read match their sections;
  called by no release code.
  C3:
  a defaulted method with no caller,
  no program.
  E2:
  in code (both callers of the line go through one file;
  the pre-plan one is unwired).
- A removal meeting a state a later round handles:
  a shell in the clone (C1/C2/C4) is refused by the unmount with a true sentence;
  a never-end-set holder (C4) is refused after the plan with a true sentence (L7);
  a locked unit of the account's manager (E1) is refused,
  with the sentence "no stop is made here";
  the lock (C5) is deleted before the read and the sentence is false (M1);
  the resumed entry (C6) gets the wrong clause (M2);
  a finished handed-on removal's report (C7) is filed and no command says so (the plan and the owner's answer keep that open).
  So two states go on as if the later round existed (M1,
  M2);
  the others are refused.

## Findings of the alpha.59 read in my part: is each mended here

- M1 (report dropped by a finished detached removal):
  mended in the record:
  `order/removal_completion.rs:286` keeps the report,
  `the_childs_act.rs:593-594` files it,
  `forced/forced_receipt.rs` publishes it whole.
  The notice to a person is left open by the owner's answer of 2026-12-01T08:32 and round C7 (not merged):
  no command points at the lines file.
- M2 (three refusals after the plan say "nothing else was changed"):
  mended.
  `the_weighing_the_act_makes.rs:277-291`,
  `the_acts_shapes_and_endings.rs:155-162`;
  the blind-scan refusal is gone by decision (6820).
- M3 (hand-over line gives the wrong reason):
  mended for the reason (`the_childs_act.rs:435-480`,
  one read decides whether and why);
  the wording "receipts folder at {file}" and the unnamed lines file are not mended (L3 here);
  `why_no_count_ends_it` still says "never ends" (L6 here).
- M4 (refusals the command could make before it forks):
  mended.
  `the_act_the_removal_asks_for.rs:144-161, 428-436`.
- M5 (child's refusal of the never-ended halves has no control):
  mended.
  `the_acts_shapes_and_endings_tests.rs:256-266` builds the detached act,
  :521 `the_child_refuses_the_halves_no_force_count_ends`.
  Not shown red by me.
- M6 (guest arm 7c asserts what the weighing removed):
  mended in source (`binary_zfs_removal_force_guest_holders_tests.rs:643, 692, 782` assert the holder is not ended);
  not run by me.
- M7 (records contradict the code):
  mended for what I sampled:
  README and SPEC now say the unit's tasks go to the child,
  the lock refusal,
  the journal entry,
  the progress file in a root-owned folder,
  and the order.
  Two module docs still say no journal (L5 here).
- M8 (the child's work before the parent is told;
  unbounded wait):
  the bound is mended (`the_detached_child.rs:769-792`) and what it produces is H1.
  The fork hazard is not mended:
  the child still allocates and writes after the fork (`the_detached_child.rs:904-915`),
  the record `bbf7cec743` measured 11 threads at the fork,
  and the module doc keeps "the risk the crate already carries" (:56-64).
  Left open by that record;
  not counted again.
- L1 (own control-group read fails open):
  mended.
  `forced/the_requesters_unit.rs` returns a refusal (`NoGroupNamesThisCommand`),
  `forced/the_unit_a_two_force_removal_reads.rs:279-336` refuses at both placements when no unit was named.
- L2 (path that climbs out of the root):
  mended.
  `the_never_end_set.rs:455-472, 505-536, 573-589`.
- L3 (receipt and lines written in place):
  mended for the write:
  `forced/forced_receipt.rs:write_the_whole_file` stages and renames through `replace_private_file`.
  A second act replacing the first act's two files and nothing removing a `forced-acts/` entry are the owner's,
  named by the round.
- L4 (printed commands name the slot unquoted):
  mended for the four named lines;
  the class is back in the new sentences (L2 here).
- L5 (bounds):
  `MAPPINGS_LIMIT` and `LINES_LIMIT` and `MOST_BLOCKERS_ONE_ACT_HOLDS` now cite a measurement in their docs (`the_tasks_a_holder_namespace_has.rs:72-98`,
  `forced_act_traces.rs:62-90`,
  `blocker_end.rs:66-97`);
  the value of `LINES_LIMIT` is stated to hold 439 endings,
  so an act of 440 or more leaves a record a person cannot read:
  left open by the owner's choice (issue 6819 closed with the statement).
  `the_scan_fell_short` is gone by decision (6820).
- L6 (tasks the weighing skips in silence):
  mended.
  `the_tasks_the_act_weighs.rs:400-415, 447-462` push `ATaskTheActCouldNotWeigh`,
  `said()` (:250-264);
  the act and the child file the lines (`the_acts_shapes_and_endings.rs:125-128, 321`,
  `the_childs_act.rs:552`).
- L7 (stale names and claims):
  mended for the names I searched (`weigh_the_holders`,
  `the_failed_acts_line_of_the_live_slot`,
  the progress-file claim in `forced/mod.rs`);
  the `receipts folder, alone` wording is replaced in the SPEC.
- L8 (control that depends on where it runs):
  mended.
  `the_holders_a_force_ends_tests.rs:248-310` states the group the set spares (`the_group_the_never_end_set_spares`).
- L9 (system-bus guard):
  mended for spellings:
  `service/systemd_dbus_session_address.rs:is_the_system_bus` compares by device and inode as well as text.
  The manager's own private socket is not that socket and stays outside it.
- L10 (a copied mount namespace read as another folder):
  mended.
  `worktree/worktree_process_mount_namespace.rs:the_same_folder_is_at_the_path` compares the covering mount's device and root.

Not mended:
1 (M8's fork hazard,
left open by a record).
Mended only in part:
M1 (notice),
M3 (wording),
L3 (owner's two items),
L4 (class returned).

## README and SPEC: every changed sentence of my part against the code

Read against the code and true as written:
the order paragraph "the removal's order asks the forced arm twice" (`order/removal_completion.rs:146-157, 190-205`);
the list of refusals before the unmount (`forced/the_refusals_before_the_clone_leaves_its_slot.rs:183-228`,
`the_tasks_the_act_weighs.rs:330-532`);
"reads the holders twice";
the paragraph on a task whose link or group line is refused (passed over,
signalled nothing,
named:
`the_tasks_the_act_weighs.rs:400-415, 447-462`);
the two lines of an ending and the journal entry (`the_acts_shapes_and_endings.rs:249-279`,
`the_journal_entry_of_one_ending.rs`);
the halves of the never-end set and the climb out of the root (`the_never_end_set.rs`);
the child's routes (`the_acts_shapes_and_endings.rs:141`,
`the_childs_act.rs:435-480`);
the unit-less line refusal and the unreadable-line refusal (`the_unit_a_two_force_removal_reads.rs:180-336`);
the locked-holder paragraph ("counts every task ... refuses where one of those tasks is a service unit of this account's own user manager",
`the_tasks_the_act_weighs.rs:419-423, 463-471`);
the root paragraph (`names_the_accounts_own_unit` reads the effective user);
the look at a freed name (three looks,
only record-named names,
`worktree_removal_the_folder_a_removal_left.rs:183, 472-511, 537-632`);
the lock-holder folder left out of the carry (`subvolume/subvolume_run.rs:own_record_folder`);
the SPEC's "does not refuse the whole act for a read the holder scan could not finish" (`order/the_scan_as_the_arm_asks_about_it.rs:53-79`,
no incomplete in the rows).

Says more or less than the code:
- "A refusal there leaves the worktree mounted at its slot,
  with no plan written and no process ended" and "A sentence a read prints before the unmount says the worktree stands mounted at its slot with no plan written":
  false at the resumed entry (M2) and silent about a deleted lock (M1).
- The README and SPEC say the child "files its answer" and a person reads the receipt and the lines;
  no sentence says what a command that gave up on a slow child leaves (H1).
- The folder-that-came-back sentence's caution (L4 here).
- SPEC says the child "files two files in the `forced-acts` folder" and the line prints "receipts folder" (L3).
- `forced/mod.rs` (:291-295) is a present-tense claim (L1).
  The README has no sentence that says C1 to C3 are wired;
  it says the opposite where it speaks of the unmount (true).
- Release note (commit subject):
  L1.

## What I did not verify

- Nothing was run:
  no build,
  test,
  guest arm,
  ZFS call or `systemd` call.
  Every "reasoned" above stays unshown.
  H1's order of the two syncs,
  H2's namespace change and M2's unmounted half were derived,
  not reproduced.
  H1's last link (what the pool does with a destroy of a clone another command re-attached) I did not read.
- Kernel behaviour I took from memory and did not probe:
  the text a `readlink` of another namespace's `cwd`,
  `fd` and `maps` shows against the scan's mount-point spelling when the holder is chrooted or pivoted (`is_under` compares as text);
  glibc's fork handling of its allocator in the child.
- Whether `parse_remove_plan` (`worktree/worktree_remove_plan.rs:121-125`) returning nothing when `a_registration_names` cannot read the registry (it answers false then,
  `worktree_remove_registry.rs:301-305`) hands a command wholly to Git that the wrapper would have guarded;
  I read the diff and the two functions,
  not their callers.
- The guest arms and the `e2e/` driver (the arm assertions I cited are lines of source,
  not results).
- Whether the controls of rounds B2,
  B4,
  B5,
  C1,
  C2,
  E2 are red without their change;
  I read the names and a few bodies (listed below),
  not their red runs.

Files of my part I read whole at the newer tag:
`forced/the_act_the_removal_asks_for.rs`,
`the_tasks_the_act_weighs.rs`,
`the_weighing_the_act_makes.rs`,
`the_never_end_set.rs`,
`the_unit_a_two_force_removal_reads.rs`,
`the_acts_shapes_and_endings.rs`,
`the_childs_act.rs`,
`the_detached_child.rs`,
`the_holders_a_force_ends.rs`,
`the_refusals_before_the_clone_leaves_its_slot.rs`,
`the_refusal_sentences.rs`,
`the_journal_entry_of_one_ending.rs`,
`the_path_holders_the_command_ends.rs`,
`the_path_holders_in_the_commands_namespace.rs`;
`order/removal_act_the_order_asks_for.rs`,
`removal_completion.rs`,
`removal_resume.rs`,
`removal_resume_live_intent.rs`,
`the_holder_refusals_before_the_unmount.rs`,
`the_scan_as_the_arm_asks_about_it.rs`,
`removal_stop_sentences_for_the_holders.rs`;
`worktree/worktree_removal_the_folder_a_removal_left.rs`.
Read in part (line ranges named in the text):
`forced/blocker_end.rs` (96 to 635),
`the_tasks_a_holder_namespace_has.rs` (60 to 388),
`the_live_process_table.rs` (60 to 222),
`namespace_owner.rs` (1 to 120),
`order/removal_entry.rs` (268 to 639;
the rest through the diff),
`worktree/shell_quote.rs` (1 to 420),
`lock/single_owner_claim.rs` (290 to 480),
`lock/single_owner_claim_files.rs` (196 to 234),
`order/removal_slot_claim.rs` (150 to 225),
`process/member_signalled_through_its_pidfd.rs` (60 to 400),
`clone_holder_scan/namespace_holder.rs` (1 to 33),
`forced/forced_arm_numbers.rs` (lines found by search),
`worktree_clone_removal_cancel/cancel_arguments.rs` (100 to 260),
tests:
`the_acts_shapes_and_endings_tests.rs` (225 to 420),
`the_detached_child_tests.rs` (1320 to 1435),
`the_holders_a_force_ends_tests.rs` (240 to 310).
Read only through the diff between the tags:
`forced/the_requesters_unit.rs`,
`forced_receipt.rs`,
`holder_endings.rs`,
`holder_preflight.rs`,
`caller_chain_walk.rs`,
`taskless_namespace_walk.rs`,
`removal_progress_file.rs`,
both `mod.rs`,
`order/removal_command_path.rs`,
`removal_stop.rs`,
`removal_stop_sentences.rs`,
`removal_completion_holder_scan.rs`,
`removal_start_inputs.rs`,
`removal_forced_start.rs`,
`order/forced_act_traces.rs`;
in `worktree/`:
`worktree_process_inside.rs`,
`worktree_process_mount_namespace.rs`,
`worktree_remove_plan.rs`,
`worktree_remove_registry.rs`,
`worktree_remove_reports.rs`,
`worktree_remove_around.rs`,
`worktree_remove_hand_over_queue_and_wake.rs`,
`worktree_finish_commands.rs`,
`worktree_kept_notices.rs`,
`worktree_landed_sweep_notice.rs`,
`worktree_removal_held_commits_words.rs`,
`worktree_removal_leavings_a_command_queues_again.rs`,
`worktree_slow_route_unclean.rs`;
in `worktree_copying/`:
`worktree_copy_interrupted_checkout.rs`,
`worktree_copy_interrupted_add_settlement.rs`,
`worktree_copy_owed_copy.rs`,
`worktree_copy_unfilled_record.rs`;
`subvolume/subvolume_run.rs`,
`subvolume_remove.rs`,
`subvolume_remove_walk_boundary_and_refusal.rs`,
`subvolume_index_files.rs`;
README and SPEC (the whole diff of both,
748 and 1,111 lines,
read;
passages of other parts not judged).
Searched for deletes and signals in the added lines only (not read):
`worktree_copying/worktree_copy_stage_left_out.rs`,
`worktree_copy_recovery.rs`,
`worktree_copy_synchronize.rs`,
`worktree_copy_source_still_being_filled.rs`,
`worktree_copy_recovery_lines_said_once.rs`,
the three `worktree_copy_unfilled_record_*` files,
`a_bound_slots_removal_sentences.rs`,
`a_worktrees_cleanliness_sentence.rs`,
`forced/the_progress_file_writes.rs`,
`forced/the_acts_journal_lines.rs`,
`worktree/worktree_removal_goes_around_a_foreign_volume_reports.rs`,
`worktree/worktree_clone_rung_limits.rs`,
`worktree/worktree_clone_partial_tracked.rs`.
Not opened (changed by the diff,
in my part):
`forced/the_reads_of_one_process_of_the_commands_namespace.rs`,
`the_path_holders_the_commands_namespace_has.rs`,
`the_lines_of_the_endings_before_the_plan.rs`,
`the_sentences_of_a_stop_before_the_plan.rs`,
`the_copy_taken_out_of_a_namespace.rs`,
`the_units_tasks_ended_where_the_stop_did_not.rs`,
`forced_removal_words.rs`,
`worktree/worktree_clone.rs`,
`worktree_clone_add_route/` (seven files;
the quoting diff and `add_route_plan.rs:355-366` only),
`subvolume/` unchanged files,
`order/removal_stop_tests.rs` and every `_tests.rs` not listed,
the guest arm files,
`lock/` except the two claim files.
