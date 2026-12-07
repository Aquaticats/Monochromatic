# The second-pass read of the Git wrapper's 0.6.1-alpha.63: the removal and what ends processes

Second pass (same vendor),
not an independent review;
unapproved and non-final

FINDINGS:
0 High,
0 Medium,
10 Low

## Tags and merges read, and how I know each thing

- Tags `monochromatic-git-policy-cli-v0.6.1-alpha.62` (`c2a49086ce`)
  and `monochromatic-git-policy-cli-v0.6.1-alpha.63` (`375fdc56e3`) both exist locally.
  I exported `package/git-policy/cli` of both with `git archive` into `keep/alpha62` and `keep/alpha63` of my scratch
  folder.
  Every line number in this page is a line of the file as the alpha.63 tag holds it,
  except where a line says it is alpha.62's.
  `N/` stands for `package/git-policy/cli/src/native/`.
- "Read" means I read the lines cited.
  "Reasoned" means I derived it from lines I read and did not run it.
  Nothing was built,
  run,
  mounted or timed,
  and no binary was run.
- The alpha.62 read of my part was read first,
  with its severity scale
  (`package/git-policy/cli/doc/second-pass-read-of-0.6.1-alpha.62-of-2026-12-06-the-removal-and-what-ends-processes.md`).
- The range holds 483 commits.
  `git log --merges --first-parent <alpha.62 tag>..<alpha.63 tag> -- package/git-policy/cli` lists 22 merges on main,
  and the same without `--first-parent` lists 78,
  the rest being merges of main into round branches.
  Under `package/git-policy/cli/src` the range changes 192 files,
  8342 lines added and 1397 removed (`git diff --numstat`),
  of which 105 files are not test files,
  binary-target files or the `testing/` helpers.
  In the folders `worktree_clone_forced_removal`,
  `worktree_clone_removal_proof_and_plan`,
  `service`,
  `invocation`,
  `lock`,
  `process`,
  `command`,
  `shadow`,
  `worktree_copying`,
  `landing` and `foundation` the non-test files are 60,
  with 1527 added and 298 removed.
- I read the full message of these merges,
  saved in `keep/merges/`:
  `52c011f0c7` (every stop after a forced act names what force did),
  `f6ab443d08` (the pid note names its boot),
  `944531e595` (a forced `checkout-index`'s absolute word),
  `d2d1914e27` (the guard's reads from the worktree's top),
  `237a0ebc1f` (guest arms of the typed two-force removal),
  `f2d1327193` (the program link a leftover unit names),
  `f814c247e3` (a branch-switch commit's attempt tree),
  `25208ce6de` (no library file names the program),
  `f5c05d0d33` (lint debt),
  `f071b3da5c` (the words about the commit service),
  `f4b0a34ea6` (the landed removal's control) and `8d9ae94561` (the add-record control's reader).
  The others I classified by subject and a search of each message for my part's words:
  `72a175c61b`,
  `5e5ac9f2ce`,
  `5efb1ec84a` (it names finding L6 of the other read),
  `0b1eeb1ce7`,
  `9acd8e7afe`,
  `f4531f4a90`,
  `1ef5a57414`,
  `1fe3e401bd`,
  `be3c0a7270` and `de2a93c2cf` belong to the other part,
  to test support or to CI.
- These folders of my part have no changed file between the tags (`git diff --numstat` lists none):
  `worktree_clone_shutdown_unmount_pass`,
  `checkout_boot_units`,
  `machine_route_facts`,
  `worktree_clone_mount_handler`,
  `worktree` (the Git work a removal keeps,
  the screen locker's list,
  the removal files),
  `worktree_clone_binding_record` and `worktree_removal_deferred_origin_check`;
  `subvolume` changed one doc line (`subvolume_index_files.rs`).
  So the ZFS route's boot and shutdown passes and the doctor report are byte-equal to what the alpha.62 read opened,
  and I did not re-read them.
- What did change in my part,
  by diff of each file:
  comment line breaks and label renames in `N/lock/`,
  `N/process/` (four labels),
  `N/foundation/` (five files),
  `N/subvolume/`,
  `N/shadow/` and most files of `N/worktree_clone_forced_removal/`;
  `Cadence::from_environment` and `is_requested` now take the variable's name,
  and each call site passes the same constant (`NOTICE_INTERVAL_VARIABLE` still `CLI_GIT_WAIT_NOTICE_SECONDS`);
  the sentences and entries listed under the cases and findings;
  `N/service/` (the pid note's boot,
  the pinned handle,
  the gone-after-a-stop reading,
  the program link);
  `N/invocation/management_service_stop.rs`;
  `N/command/command_discard_written_paths*.rs`.
  The `N/binary/` files that changed are all test-target files or support files that `binary_tests.rs` mounts.
- The six findings of the alpha.62 read of my part:
  M1 (three refusals say "Nothing was changed" whatever the state) is answered for those three sentences;
  its residual is L3 here.
  L1 (a stop at the unmount or the plan write drops the lock's line)
  is answered for the stops of the unmount and for the plan-write stops of both entries;
  one site,
  `removal_completion.rs:164-172`,
  still drops the lines,
  and it is named inside L1 here.
  L2 (the resumed entry says "stands mounted") stands,
  and is L2 here.
  L3 (the record folder's window) stands,
  unchanged,
  and is L4 here.
  L4 (the pid note names a process by its tick alone) is answered for the boot,
  which was the case it named,
  by merge `f6ab443d08`;
  its residual is L6 here.
  L5 (a service removes its note by reading then unlinking) stands,
  unchanged,
  and is L5 here.
  The session's prompt lists L4 under the other read,
  while the content of merge `f6ab443d08` (its message says "finding L4 of the read of 0.6.1-alpha.62")
  is this part's L4,
  the pid note.
  Of the ten findings below,
  L2,
  L4 and L5 are carried from alpha.62 unchanged,
  L3 and L6 are residuals of its M1 and L4,
  and L1,
  L7,
  L8,
  L9 and L10 are new in this read.
  The `FINDINGS` line counts all ten,
  because each is true of the alpha.63 tag.

## High

None found.
The code that signals or stops a process in my part is unchanged in who it ends:
`N/process/` changed four labels only;
the non-test diff of `N/worktree_clone_forced_removal/` is comments,
`the_sentences_of_a_stop_before_the_plan.rs`,
`the_refusal_sentences.rs` and two argument lists (`the_path_holders_the_command_ends.rs:350, 409`,
`the_holders_the_arm_ends_before_the_plan.rs:339, 348`);
every ending of a service goes through `end_the_service` (`N/service/service_ended_through_a_pinned_handle.rs:180`),
whose one signal is `end_through_a_handle` at `:233`,
through a pidfd made for the note's number and tick (`:327-370`).
The plain `libc::kill` sites outside it are `N/invocation/forwarding.rs:494` (a `Child` this command holds and has not
reaped,
so its number cannot be reused),
`N/worktree/worktree_clone_conversion_size_read_answer.rs:291` (a window the code's own comment in
`N/push/child_watch_one_shot_run.rs:354-361` names,
in the add's path and not the removal's) and `N/service/service_fault.rs:114` (a test hook that kills its own process).

## Medium

None found.
The Low that comes nearest is L1,
and I weigh it there against the alpha.62 read's M1.

## Low

### L1. The plan-write stop says the removal unmounted nothing, after it unmounted the clone

- What is wrong.
  `N/worktree_clone_removal_proof_and_plan/removal_force_refusal_sentences.rs:65-70` prints,
  for `PlanUnreadable` of kind `HaveItsFolderMade` or `BePublished`,
  "this removal unmounted nothing and destroyed nothing" and "A person who runs it with one force or with two meets
  this same stop".
  The three producers in `removal_entry_unmount_and_plan.rs` stand after a verified unmount.
  Fresh entry:
  the staging folder `:192`,
  the intent `:193`,
  the unmount request `:194-196`,
  the verified answer `:197-203`,
  the registration proof `:207`,
  then the plan folder `:217-226` and the publish `:227-234`.
  Resumed entry:
  the request `:295-297`,
  the verified answer `:298-304`,
  the folder `:314-323`,
  and a publish refusal `:324-329`,
  which prints `ThePlanCouldNotHoldTheAnswer` (`removal_stop_sentences.rs:170-177`:
  "could not hold an answer the kernel gave ... No further request was sent"),
  a sentence written for a destroy answer and not for a plan rewrite after an unmount.
  Two more producers reach the same sentence with a plan standing and this run's unmount behind them:
  `removal_completion.rs:164-172`,
  after the start at `:152-163`,
  which is also reached with `TheStart::Gone` (`:174`),
  where this run unmounted nothing,
  and `removal_destruction.rs:201-211`,
  which has no release caller (`rg` finds it only in the module's re-export `mod.rs:418` and its own doc).
  The first of those is not wrapped by `the_stop_naming_what_force_did`:
  its `map_err` at `:163` is `at_the_unmount` and wraps the call before it,
  so a stop there drops the lines of what force did.
- Which faults meet it.
  `read_an_existing_plan` (`plan_reading.rs:339-356`)
  refuses before the unmount only for a plan file whose `lstat` fails other than as not found
  (`removal_entry.rs:588-603`,
  kind `BeRead`).
  A plans folder that is absent and cannot be made,
  or that exists with a mode or an owner `check_the_folder` refuses (`plan_publication.rs:81-91`),
  is first met after the unmount,
  and so is a refused write (`:140-142`).
- What the next act meets.
  The sentence says to run the removal again.
  A clone that is mounted nowhere,
  with no plan and a record in phase `Mounted` or `Filled`,
  is classified `KnownUnmountedClone` (`N/worktree_clone_slot_state/slot_state_classification.rs:391-397`),
  and a removal with no force is refused for it (`N/worktree_copying/worktree_removal_of_a_bound_clone.rs:358-364`)
  by `an_unmounted_clones_sentence` (`a_bound_slots_removal_sentences.rs:174-180`),
  which is true:
  it says the clone is unmounted,
  that nothing reads whether it holds changes,
  and that the ways on are to mount the clone at its slot or to run one force,
  which destroys it.
  A removal with a force goes on (`:347`) and the first run's sentence never said why.
  The design page's point 10 (lines 1043-1052 of
  `doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md` at the tag)
  says the state is "mounted nowhere ... no plan",
  and that a later unmount request is answered as a scan.
- No test I found reaches it:
  no `_tests.rs` file names the two kinds or asserts the sentence;
  the one use of `WhatThePlanCouldNotDo` in tests is `BeRead` at `removal_stop_tests.rs:119`.
  `removal_reading_tests.rs:456` and `add_route_run_tests.rs:249` name `PlanUnreadable` without a kind,
  and I did not read them.
  The resumed entry's wrap with the lines of force has no control either (`rg` finds no test naming
  `the_plan_a_resumed_removal_writes`),
  as merge `52c011f0c7` says.
- A real run met it:
  not on record.
- What a person loses.
  They are told nothing was unmounted while the slot shows its underlay,
  and the run the sentence asks for is refused with a different sentence that names the unmount.
  A person who works in the underlay in between has files that the next mount covers.
  If the first run was plain,
  it read the worktree clean while the clone was mounted (`worktree_removal_of_a_bound_clone.rs:366-382`),
  so the force the second sentence offers destroys what was read clean;
  if the first run carried a force,
  the person had chosen one.
- Why Low and not Medium.
  The alpha.62 read's L2 had the same loss and was Low,
  and under two forces the lines of what force did are printed before the sentence (`a_stops_first_act.rs:86-93`).
  Its M1 was Medium because a deleted lock and an ended process were lost for good;
  here nothing is lost that the person did not ask to lose,
  and the next refusal tells the truth.
  If the coordinating session weighs a sentence that denies an unmount,
  and sends a person to a refusal,
  as it weighed M1,
  it is a Medium.
- Smallest mend:
  a clause for these two kinds that names the unmounted clone and the way on (`cancel-worktree-removal` where a plan
  stands,
  the mount or one force where none does),
  and one control per kind.

### L2. The resumed entry says the worktree "stands mounted" where a sibling says it stays unmounted (carried)

- `removal_resume.rs:315` and `:348` ask `the_state_the_arm_is_told(true, ...)`,
  which answers `TheCloneStandsAtItsSlot { an_earlier_runs_plan_stands: true }`
  (`N/worktree_clone_removal_proof_and_plan/the_holder_refusals_before_the_unmount.rs:306-316`).
  Its clause says "the worktree stands mounted at {slot}"
  (`N/worktree_clone_forced_removal/the_refusal_sentences.rs:475-478`),
  and the new clause beside the endings says the same (`the_sentences_of_a_stop_before_the_plan.rs:467-469`).
  The stops after the unmount say "the clone stays unmounted"
  (`N/worktree_clone_removal_proof_and_plan/removal_stop_sentences_for_the_holders.rs:84, 127`).
  A plan stands in two states,
  a cancelled removal (mounted) and a removal stopped after its unmount (unmounted).
- A real run met it:
  not on record.
  A person told "mounted" may work in the slot's underlay.

### L3. A clause says the Git registration is as it was, in the state a deleted lock builds (residual of M1)

- `the_state_the_arm_is_told` (`the_holder_refusals_before_the_unmount.rs:310-315`)
  answers `TheCloneStandsAtItsSlot` exactly when the acts of force left a line or a plan stands.
  Two forces delete a person's lock as a `remove_file` of the `locked` file under the registration's directory
  (`N/worktree_clone_removal_proof_and_plan/removal_forced_acts.rs:44, 112`).
  The clauses of that state say "the clone,
  its snapshots and the Git registration are as they were" (`the_refusal_sentences.rs:475`,
  `the_sentences_of_a_stop_before_the_plan.rs:467`),
  in a message that names the deleted lock before it.
  The control `the_clause_beside_the_endings_never_says_nothing_was_changed`
  (`the_sentences_of_a_stop_before_the_plan_tests.rs:75`) refuses the phrase "Nothing was changed" and not this one.
- A real run met it:
  not on record.
  What a person loses:
  nothing the lock's own line does not already say;
  the clause says more than the code.

### L4. The record folder's window is swept only for gone holders (carried from alpha.62's L3)

- `N/lock/lock_holder_record_reads.rs:142` takes the first `MOST_ENTRIES_READ` entries of the folder's own listing,
  `:164` leaves out a record that names nobody,
  and `sweep` (`:287`) removes only records whose holders are all gone.
  `README.md:6201-6202` and `SPEC.md:17352-17355` say a folder "shrinks by one window per command that takes a lock".
  The file differs from alpha.62 in doc line breaks only (diff of the tags).
  A window's worth of records that read as unknown (another PID namespace or machine,
  `:10-13` of the module doc) is never swept,
  and the records behind it are never read (reasoned).
- A real run met it:
  not on record (the records of issue 6923 were a broken command's).
  What a person loses:
  the clearing of an abandoned lock,
  so the bounded wait they already meet.

### L5. A service removes its note by reading it and then unlinking it (carried from alpha.62's L5)

- `N/service/service_server_pid_note_of_an_instance.rs:787-815`:
  `remove` reads the text (`:805`),
  compares,
  then unlinks (`:814`).
  A second service of the instance that renames its own note in between loses its note (reasoned).
  Never met;
  the loss is that `service stop` finds no note and tells the person to end the process by hand.

### L6. The note's proof compares the boot and not the namespace or the machine (residual of L4)

- `text` writes the identity with all four parts (`service_server_pid_note_of_an_instance.rs:273-290`,
  `N/lock/lock_holder_records.rs:199-225`).
  `the_boot_a_note_names` (`service_server_pid_note_of_an_instance.rs:569-621`)
  and `end_the_service` (`service_ended_through_a_pinned_handle.rs:180-233`) prove the boot,
  and `member_of_a_note` (`service_ended_through_a_pinned_handle.rs:283`) takes the tick alone.
  A note of this boot written by a service in another PID namespace that shares the runtime folder names a number of
  that namespace;
  the pidfd opens that number in the reader's namespace,
  and only the tick must then agree (reasoned).
  Merge `f6ab443d08` names this as its item (b).
- A real run met it:
  no. What a person loses if met:
  a process of theirs that has the same number and the same start tick,
  which is a coincidence this account cannot reach in one namespace.
  The lock records already read the namespace and the machine as unknown,
  so the mend has a model.

### L7. The absolute-word refusal says Real Git writes nothing there, where the code's own note says Git would write

- `N/command/command_discard_written_paths_from_the_top.rs:104-148` compares the word with the top lexically (the next
  cites in this item are lines of that file unless a file is named).
  The doc says a word spelled through a symbolic link that names the top is refused "where Git's own `real_path` arm
  (`setup.c:80-95`) would find the top and write inside the worktree" (`:92-94`),
  and `N/command/command_discard_written_paths_refusals.rs:47-48` tells the person "Real Git writes nothing at such a
  word either".
  The top is taken from the location answer (`N/repo_read/repository_facts_entries_in_the_way.rs:138`),
  which asks `--show-toplevel` (reasoned from `repository_location.rs:206-215`;
  I did not read `IDENTITY_QUERY`),
  the resolved path.
  So a word spelled through the logical working directory,
  such as the shell's `$PWD` under a linked home folder,
  is refused with that sentence.
  A top at the filesystem root normalises to nothing (`:126`),
  and every absolute word then fails at `:144`.
  I did not run Git on either;
  for the root top I rely on merge `944531e595`'s statement that Git would write.
- A real run met it:
  not on record.
  What a person loses:
  one refused command,
  whose sentence names the word and the top and says to write the path from the top;
  nothing is written.

### L8. The frozen-service answer's one remedy ends nothing in three states

- `N/landing/service_route_what_the_status_answers.rs:225-229` tells a person whose service took a connection and said
  nothing "End it with `service stop`",
  whatever the address or the note.
  In three states that command sends nothing:
  a note an earlier release wrote,
  which has no boot part (`service_server_pid_note_of_an_instance.rs:585-587` answers `Unreadable`,
  `service_ended_through_a_pinned_handle.rs:209` answers `Unproven`);
  a service at an abstract name,
  which writes no note (`service_server_pid_note_of_an_instance.rs:706`,
  `SPEC.md:22849`);
  and a host whose boot identifier cannot be read,
  where this release's own note holds no boot this reader accepts (`lock_holder_records.rs:214-225`,
  `holder_identity_parts_and_the_readers_own_facts.rs:132-147`).
  The stop's refusal (`N/invocation/management_service_stop.rs:364-390`) says "nothing was sent ...
  end that process yourself",
  but its cause clause says the note "names no process that is still running" for an abstract name that has no note
  (`:519-523`),
  and `NOT_PROVEN` says "a note this command could not prove" for a note that is only old (`:330`).
  The frozen replacement at a commit does the same:
  `service_commit_starts_the_server.rs:115-162` replaces nothing for these notes.
- A real run met it:
  not on record;
  merges `f071b3da5c` (its item a) and `f6ab443d08` (its item a) name two of the states.
  What a person loses:
  one command and a failed commit until they end the process by hand.

### L9. The release removal's warning names a sweep that does not reach a shadow tree it also removes

- `HandedShadow::drop` (`N/shadow/shadow_drawn.rs:583-591`)
  and `shadow_create.rs:291` release a drawn tree through `service_scratch_release_removal::start`,
  which is a `spawn_on_runtime` task (`N/service/service_scratch_release_removal.rs:85-93`).
  Its warning says "the sweep of the repository scratch directory removes what is left" (`:110`),
  while `shadow_drawn.rs:335-336` says "no sweep of the repository scratch directory" reaches a drawn tree.
  A drawn tree is swept only by `sweep_drawn` (`service_shadow_draw.rs:253`,
  `wrapped_command_notices_snapshots_and_manual_push.rs:729`,
  `worktree_removal_clears_the_pool.rs:198`) a bound after its last mark,
  which is two hours (`N/landing/service_scratch_abandonment.rs:54`).
- A real run met it:
  not on record (case 4 of this page).
  What a person loses:
  they are sent to the wrong sweep,
  for a leftover tree that goes within hours.

### L10. The locked unit's name is read from the holder's number with no proof of its start tick

- The holder carries a number and a start tick (`N/worktree_clone_forced_removal/holder_preflight.rs:254-264`),
  and the doc says "a number alone is a number another process can take".
  `the_unit_the_stop_names` (`the_stop_of_one_locked_unit.rs:296-345`) reads `/proc/<number>/cgroup` (`:311, :322`)
  through a seam that reads one file (`the_seams_of_a_stop.rs:105-109`),
  and the stop asks the manager to stop the unit that line names (`the_stop_of_one_locked_unit.rs:177`,
  `N/process/a_service_unit_stopped_through_the_accounts_manager.rs:422`).
  The pinned ending of the other holders checks the tick (the alpha.62 read's evidence,
  which I did not re-read;
  the requester's own check is `the_seams_of_a_stop.rs:123-125`);
  this site checks neither the tick nor the mount namespace again,
  after the weighing's check (`the_tasks_the_act_weighs.rs:365`)
  and before the stop (`the_acts_shapes_and_endings.rs:263`).
  If the holder ended and its number went to a process of another service unit of the same manager in that span,
  that unit is stopped (reasoned).
- A real run met it:
  no. What a person loses if met:
  a service of their own account stopped,
  which its manager can start again.
  It needs two forces and a locked unit holder,
  and a number reused inside a span of milliseconds to seconds.
- Smallest mend:
  read the tick and the namespace again before the cgroup read,
  as `caller_alive` does for the requester.

## The four cases the session asked

### Case 1: the plan-write stop and the order of the unmount

The state can be reached,
and the sentence is wrong in it.
The unmount request comes before the plan folder is written in both entries,
at `removal_entry_unmount_and_plan.rs:194-196` and `:295-297`,
and the folder and the publish come after it (L1).
A person meets "this removal unmounted nothing and destroyed nothing" with the clone unmounted and no plan written
(fresh entry),
or with the earlier plan standing (resumed entry).
Nothing is destroyed.
The run the sentence asks for is refused when it carries no force,
with a true sentence about the unmounted clone,
and goes on when it carries one.

### Case 2: the lexical absolute-word refusal

Both states can be reached.
A word spelled through a symbolic link that names the top is refused where Git writes inside the worktree (the doc at
`command_discard_written_paths_from_the_top.rs:92-94` says so),
and a worktree whose top is the filesystem root refuses every absolute word (reasoned from
`command_discard_written_paths_from_the_top.rs:126, 136, 144`).
A person meets a refusal that names the word and the top and says the command was not run;
nothing is written.
The refusal's "Real Git writes nothing at such a word either" is not true of the first (L7).

### Case 3: a service an earlier release started

Every note an earlier release wrote is `{pid} linux:{tick}` (alpha.62's `text`,
`service_server_pid_note_of_an_instance.rs:235-251` in `keep/alpha62`),
which this release reads as `Unreadable`,
so no ending of this release signals that process:
not the stop,
not the replacement of a frozen service,
not the sweep of a removed worktree (`end_the_service` at `service_commit_starts_the_server.rs:115`,
`service_server_start_by_the_wrapper.rs:266`,
`service_units_of_removed_worktrees.rs:197`,
`management_service_stop.rs:482`).
This release writes such a note itself only on a host that cannot read `/proc/sys/kernel/random/boot_id`.
What a person meets depends on the service and on the command.

- A service that still greets,
  met by a commit or by `service stop`,
  is not left serving.
  The first commit of this release finds an older release in the greeting and sends it a retire
  (`N/service/service_client_reach_service.rs:150-247`);
  alpha.62's service takes it and exits after its batch (`keep/alpha62/.../service_server_batch_read.rs:142`,
  `service_timing_life_lines.rs:48`);
  `service stop` sends the same ask first (`management_service_stop.rs:714-722`);
  and the service leaves by itself when idle or when its worktree is gone (`ExitReason::Idle`,
  `ExitReason::WorktreeGone` in alpha.62's `service_timing_life_lines.rs`).
- A frozen service,
  which greets nothing,
  is the state that keeps serving:
  nothing of this release ends it,
  the commit fails,
  the status answer sends the person to `service stop` (L8),
  and that command prints the note's path,
  the address and "end that process yourself".
- The sweep of a removed worktree sends no retire.
  `stop_units` (`service_units_of_removed_worktrees.rs:197`) only asks `end_the_service_the_note_names`,
  so a greeting earlier-release service of the removed worktree is left running as well,
  and so is a frozen one.
  The removal itself succeeds and prints a warning "the service of the removed worktree ... was not ended ...
  a later sweep tries again" (`N/worktree/worktree_removal_stops_units.rs:229-262`),
  through `diagnostic_log::warn`,
  which writes to the diagnostic stream unless `MONOCHROMATIC_WARN` is exactly `false`
  (`N/foundation/diagnostic_log.rs:80-90`;
  I did not read which stream).
  Every later sweep gets the same answer until the service leaves by itself.
  This follows every upgrade that leaves a service of an earlier release behind a removed worktree.

`README.md:11637-11638` says "a service an earlier release started keeps serving until it ends by itself or a person
ends its process";
it is exact for the frozen service and for the removal sweep,
and silent on the retire.

### Case 4: the shadow tree release as a task the exit can lose

Still true at the tag.
`HandedShadow::drop` (`shadow_drawn.rs:583-591`)
and the refused-tree path (`shadow_create.rs:291`) call the same `spawn_on_runtime` task,
which returns nothing when there is no multi-threaded worker (`service_scratch_release_removal.rs:85-93`),
and the process ends in `std::process::exit` (`N/main.rs:146-153`) after waiting only for log lines.
It is reached only when the service did not take the tree (`the_service_removes_it` unset,
`shadow_drawn.rs:583-591`),
that is a commit that failed or whose tree the commit refused.
A person meets nothing at the time;
one drawn tree stays in the drawn folder until `sweep_drawn` removes it two hours after its last mark
(`service_scratch_abandonment.rs:54`),
at the service's next draw (`service_shadow_draw.rs:253`).
A leftover tree does not hold the draw back:
`DRAWN_LIMIT` bounds the service's in-memory stock (`service_shadow_draw.rs:198`),
not the folder.
The only wrong sentence is L9's.

## What holds

- Merge `52c011f0c7`'s claim that the three sentences take the state:
  `the_sentence_of_an_ending_that_did_not_finish`
  (`N/worktree_clone_forced_removal/the_sentences_of_a_stop_before_the_plan.rs:146-190`),
  `the_sentence_before_the_plan` (`:206-215`) and `a_holder_could_not_be_weighed` (`:407-419`) take `changed`,
  and the callers pass it (`the_path_holders_the_command_ends.rs:350, 404-410`,
  `the_holders_the_arm_ends_before_the_plan.rs:336-349`).
  The sentence that prints "It ended:"
  is the only one that prints the endings' lines,
  and its clause says "Nothing was destroyed" (`the_sentences_of_a_stop_before_the_plan.rs:443-471`).
  `rg` for "Nothing was changed" in the removal folders finds the sentence only in the `NothingYet` arm
  (`the_refusal_sentences.rs:446`),
  which the entries reach only when no act line and no earlier plan stand
  (`the_holder_refusals_before_the_unmount.rs:310`).
  The controls the merge names exist (`the_sentences_of_a_stop_before_the_plan_tests.rs:75`,
  `removal_completion_forced_arm_tests.rs:4219`);
  I ran none.
- The same merge's wrap of both entries' later stops,
  answering alpha.62's L1:
  `removal_entry.rs:415-423` and `removal_resume.rs:362` call `unmount_and_write_the_plan` and
  `the_plan_a_resumed_removal_writes`,
  whose steps are wrapped once (`removal_entry_unmount_and_plan.rs:158-159, 268-269`).
  The endings join the acts before the later steps (`removal_entry.rs:401`,
  `removal_resume.rs:351`).
  The resumed steps keep the order of the code they replaced (compared in the diff of `removal_resume.rs`).
  One control reaches the fresh entry's unmount stop with a deleted lock and an ending (`removal_entry_tests.rs:1246`,
  asserts at its end).
- Merge `f6ab443d08`:
  the boot proof stands in `end_the_service` before any handle (`service_ended_through_a_pinned_handle.rs:180-233`)
  and the one signal is at `:233`;
  a note with no boot part,
  a boot that is not 32 lowercase hex digits and a host with no readable boot all answer `Unreadable`
  (`service_server_pid_note_of_an_instance.rs:585-607`);
  a note of another boot answers `AnotherBoot`,
  which the replacement logs and acts on as no ending (`service_commit_starts_the_server.rs:131-149`)
  and the stop names as "names another boot" (`management_service_stop.rs:525-532`);
  `a_note_names_a_living_process` compares only the birth part (`service_is_gone_after_a_stop.rs:204-205`),
  which keeps a note of the new four-part shape from reading as a process that is gone;
  the one spelling of the parts is shared with the locks (`holder_identity_parts_and_the_readers_own_facts.rs`).
- Merge `944531e595`,
  all cites in `N/command/command_discard_written_paths_from_the_top.rs`:
  the word reading drops dots and takes back double dots in one pass (`:42-75`),
  relative words are joined to the caller's prefix (`:118-119`),
  a word that only shares the top's letters is refused (`:136-148`),
  and an answer with no top gives an empty top,
  which refuses every absolute word (`:219-231`).
- Merge `f814c247e3`'s disclosure of the shadow tree release is accurate (case 4).
- Merge `f2d1327193`:
  `the_program_link_a_service_unit_runs.rs` leaves a link that leads to a file alone (`:153-155`),
  points a leftover link at this release's program by a new link under a name of this process and one rename
  (`:172-196`),
  removes that name when the rename fails (`:192`),
  and logs one warning when it cannot point it (`:98-130`).
- Merges `25208ce6de` and `f5c05d0d33`:
  the renamed thread and memfd labels (`diagnostic-lines`,
  `notice-lines`,
  `bounded-work`,
  `child-reaper`,
  `quiet-measure`,
  `output`) have no reader in the tree (`rg` for the old spellings finds none),
  and the changed files of my part differ from alpha.62 in line breaks and names only.
- Merge `237a0ebc1f` and `f4b0a34ea6` change test-target files only.
- Issue 6923's reading is unchanged (L4's lines).
- The ZFS route's boot and shutdown passes,
  the doctor report,
  the screen locker's list and the Git work a removal keeps are byte-equal to alpha.62 (no changed file in their
  folders),
  so the alpha.62 read's evidence for them holds as it stood.

## Not checked

- Nothing was run:
  no build,
  test,
  guest arm,
  ZFS call,
  `systemd` call or Git call on a probe.
  Every "reasoned" in this page stays unshown.
- The merge messages' red-by-name logs,
  scans and kept logs are their owners' statements,
  which I did not open.
- I did not fetch Git's `setup.c`;
  the Git behaviour in case 2 is the merge owner's measurement and the code's own doc.
- Not read in this pass:
  `N/worktree/worktree_removal_a_notes_merge_that_stopped.rs`,
  the Btrfs subvolume removal files,
  the service's removal queue (`N/landing/service_work_worktree_upkeep.rs`,
  `worktree_remove_hand_over_queue_and_wake`),
  `the_detached_child.rs`,
  `the_childs_act.rs` and the forced act's guest arms,
  which no diff of this range touches.
- Read in code lines only,
  comments left out:
  `worktree_removal_hidden_edits.rs`,
  `worktree_removal_detached_head.rs`,
  `worktree_removal_nested_repository.rs`,
  `the_stop_of_one_locked_unit.rs`,
  `a_service_unit_stopped_through_the_accounts_manager.rs`,
  `service_ended_through_a_pinned_handle.rs`,
  `the_program_link_a_service_unit_runs.rs`.
  The hidden-edit proof fails closed on a split index (`repo_read_index.rs:277`,
  which returns nothing for `link`).
- Not read:
  how a person mounts the clone again in L1's state,
  which `an_unmounted_clones_sentence` asks for (`slot_state_next_actions.rs:212-219` prints an `intent_sentence` I
  did not read),
  and whether `cancel-worktree-removal` has anything to cancel when no plan stands.
- `split_identity` cuts by position on the separator (`holder_identity_parts_and_the_readers_own_facts.rs:365-373`),
  so a boot left out leaves the scope in the boot's place,
  which `is_boot_id` refuses;
  that is read,
  not run.
- Not decided:
  whether a plan folder that exists with a mode `check_the_folder` refuses is a state a real account reaches (L1 needs
  one,
  or a full disk,
  or a read-only common directory).
- Not decided:
  whether a pid number can be reused inside the span L10 describes on this machine's pid space.
