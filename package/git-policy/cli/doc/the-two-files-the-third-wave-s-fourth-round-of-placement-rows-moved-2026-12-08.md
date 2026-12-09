# The two files the third wave's fourth round of placement rows moved

Status:
unapproved and non-final.
Only the owner declares completion.
Every row here is the coordinating session's to answer for under the owner's
"Make decisions yourself until after the split.",
recorded at `2026-12-07T19:20:04-05:00`,
at `doc/planning/cli-git-source-layout-target-tree.md:7070` to `:7071`,
and each is open to the owner's veto:
a veto of one move is that file's row put back.

A placement row says which target folder the tool that moves folders will later put a source file in.
No file moved with this round.
The round wrote two rows,
one sentence and this page:
no Rust file changed,
no file of `bin/` changed,
and every path below is written as it stands under `package/git-policy/cli/src/`.

The rows are in `doc/planning/cli-git-source-layout-groups.json`,
under `after_the_reformat.placements`,
in the shape its neighbours have:
the crate,
the folder and the file.
That is the map today's modules resolve to,
and the top-level `target` map is not:
the `_note` beside `placements` says "The keys above are the record of 2026-11-07 and are left as they were;
placements is what today's modules resolve to.",
`layout-placement/README.md:15` to `:19` names `placements` as the map a file's placement is read from,
and the mover's dry run places both files by their rows and places nothing by a row written in `target`.

The round also retired one row source:
`layout-placement/decided/native__landing.json` no longer holds a decided row for
`landing/push_record_waiting_for_its_programs.rs`.
A planning row is read before a decided row,
so the two would name two folders for that one file,
and the crate's source guard reads a decided row first:
`bin/the-two-readers-of-the-placement-data-place-every-file-alike.unit.test.ts` refuses that state and names the file
and the two folders,
which is the state this round read first,
and commit `0e658f2f74` of 2026-12-08 retired three decided rows for the same reason.
The retired row's reason is kept here word for word:
"It is one field of the push record of a moved branch,
and that record is decided and pushed from this folder."
The two rows and that retirement are one decision:
the field a held push carries belongs to the record the queue keeps,
and the record's folder is `cli/work_left_for_the_service_to_finish_later`.

## The rules the rows serve

- The package's own rule `LYL`,
  at `AGENTS.md:1240` to `:1241`:
  "Two source folders never use each other,
  and the package's lint fails when a folder's `uses/` folder of links and its code disagree."
- The plan's decision at `2026-12-07T22:39:43-05:00`,
  at `doc/planning/cli-git-source-layout-target-tree.md:8433` to `:8435`:
  "A pair of folders whose files share no file loop is ended by a placement row,
  which costs a move of that file and no change of code."
- The order a placement is read in,
  at `package/git-policy/cli/layout-placement/README.md:15` to `:19`:
  "Under `after_the_reformat` it holds `placements`,
  one row for each module it knows:
  the crate,
  the target folder and the file name."

## What the command read before and after

`mise run //package/git-policy/cli:split:loops` read an export of `origin/main` at `c079f4207a` and this branch's tree
after `origin/main` was merged into it,
with the one command both times,
each under its own capped scope:

- pairs of target folders that use each other:
  41 on both;
- of those,
  pairs only a change of code can end:
  1 on both,
  and pairs a placement row can end:
  40 on both;
- one pair gone,
  `cli/landing_commits` with `cli/the_service_program`,
  and one pair new,
  `cli/messages_between_the_wrapper_and_the_commit_service` with `cli/work_left_for_the_service_to_finish_later`;
- loops between files:
  1 on both,
  the same loop of 4 of the 2563 release files;
- the loop between target folders:
  1 on both,
  the same 108 of the 126 folders the placement data gives the release files;
- the loop between groups:
  1 on both,
  the same 34 groups,
  and 1 folder of the graph is in no group of that data;
- release files no placement covers:
  27 on both;
- uses the reading could not follow:
  8 on both;
- the exit status:
  1 on both,
  for the loops that stand.

So the count of pairs does not fall by one on this tree:
one pair ends and one opens,
and the section "What stands after this round" names the new pair and its cut.
The brief for this round expected 89 pairs before and 88 after,
four loops between files holding 17 files,
and the folder loop holding 110 folders.
The two arms of this round read 41 pairs,
one loop of 4 files,
and 108 folders,
and the records of the rows that landed between that brief's base and this branch's base
say the same of their own trees:
the third wave's third round read 85 pairs at `620d0bfc19`,
and the merges after it took the others.

The 8 uses the pair was ended by ran from `cli/landing_commits` to one file of `cli/the_service_program`:

- `landing/held_commit_settle_what_the_move_owes.rs` to `service/service_server_land_group_owed_pushes.rs`,
  the item `hold_the_pushes_of`;
- `landing/service_land_attempt_index_lock.rs` to the same file,
  `forget_what_a_batch_owes`;
- `landing/service_land_attempt_owed_and_witness.rs` to the same file,
  `what_a_batch_owes`;
- `landing/service_land_attempt_refused_move.rs` to the same file,
  `forget_what_a_batch_owes`,
  twice;
- `landing/service_land_finish.rs` to the same file,
  `forget_the_pushes_of` and `hold_the_pushes_of`;
- `landing/service_land_hold_a_batch.rs` to the same file,
  `forget_what_a_batch_owes`.

The other direction read 46 uses,
and 39 once that file leaves `cli/the_service_program`;
the command reads it as gone because that direction alone no longer makes a pair.

Three standing pairs count differently,
because a file either side of them reads has changed folder:

- `cli/pushing_what_the_commit_service_saved` with `cli/work_left_for_the_service_to_finish_later`:
  39 and 4 uses before,
  40 and 1 after;
- `cli/after_commit_work_of_the_service` with `cli/work_left_for_the_service_to_finish_later`:
  95 and 9 uses before,
  103 and 9 after;
- `cli/landing_commits` with `cli/the_commit_command`:
  29 and 38 uses before,
  29 and 40 after.

Every other standing pair reads the same counts on both arms.

## The files whose row names another folder now

- `service/service_server_land_group_owed_pushes.rs`:
  its row named `cli/the_service_program`,
  and names `cli/landing_commits` now;
  the mover's dry run sent it to `the_background_commit_helper/the_service_program/` before,
  and sends it to `the_background_commit_helper/landing_commits/` now,
  by the planning data's row for this module.
  The pair its move ends:
  `cli/landing_commits` with `cli/the_service_program`.
  Its first doc line,
  at `service/service_server_land_group_owed_pushes.rs:2` to `:4`:
  "What a batch of landings owes,
  and takes before its branch moves:
  the record of its index update and the held push of every commit it would land."
  The receiving folder holds,
  at `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json:562`:
  "Lands a batch of prepared commits on a branch and updates the index without starting Git."
  Why it belongs there:
  the file's whole subject is what one batch of landings owes and takes before its branch moves,
  which is that sentence's own act,
  and the folder it leaves is the program that accepts the batch and answers,
  not the landing the batch is.
- `landing/push_record_waiting_for_its_programs.rs`:
  it had no row of the planning data,
  and has the key `push_record_waiting_for_its_programs` now;
  its folder was `cli/pushing_what_the_commit_service_saved` by its decided row,
  and is `cli/work_left_for_the_service_to_finish_later` by the row.
  The mover's dry run sent it,
  and the sidecar that follows it,
  to `pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/` before,
  by "the decided row of another folder,
  which sends this file here already",
  and sends both to
  `what_the_wrapper_and_the_commit_helper_say_to_each_other/work_left_for_the_service_to_finish_later/` now,
  by the planning data's row for this module.
  The pair its move ends:
  `cli/landing_commits` with `cli/pushing_what_the_commit_service_saved`,
  which the first row alone opens:
  read with that row alone,
  the pair stands at 2 uses one way and 3 the other,
  and this row takes the 2 away,
  so that pair never stands once both rows do.
  Its first doc line,
  at `landing/push_record_waiting_for_its_programs.rs:2` to `:3`:
  "The one field a push record of a moved branch carries while the programs its push must run with are still on their
  way,",
  and the rest of that What block names the rule that keeps a round from claiming such a record before they arrive,
  the memory of the values each push in flight still has,
  and the sentence a command says about one.
  The receiving folder holds,
  at `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json:1136`:
  "Keeps the small files that say a landed commit still needs a push,
  the field each of them carries while the programs its push must run with are still on their way,
  the work directory one queue of those items lives in,
  what a handler of one work item came to,
  and the lease a claim of it is held for,
  so a crash loses nothing."
  Why it belongs there:
  the small file the folder keeps is the record whose field this file is,
  and the file reads that record's own files:
  `landing/work_item_record.rs` for `WorkItem`,
  `landing/work_item_state_directories_and_claim_names.rs` for `state_directory`,
  `PENDING` and `entries_oldest_first`,
  and `landing/work_item_kinds_and_their_names.rs` for `WorkKind`,
  which all stand in the receiving folder.
  The decided row it retires put it beside the record's decision and its push,
  which is the act that runs a record and not the record the queue keeps;
  that reason is quoted in this page's opening and is the one the veto would restore.
  The sentence this round widened for that folder,
  with its text before and after,
  stands in the section below.

## The sentence this round widened

The file `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json` holds that folder's row,
and the row of `cli/work_left_for_the_service_to_finish_later` widened its `what_it_holds`,
and no other member of that row and no other row of the file changed.
It read:

"Keeps small files that say "this landed commit still needs a push" so a crash loses nothing,
the work directory one queue of those items lives in,
what a handler of one work item came to,
and the lease a claim of it is held for."

and it reads:

"Keeps the small files that say a landed commit still needs a push,
the field each of them carries while the programs its push must run with are still on their way,
the work directory one queue of those items lives in,
what a handler of one work item came to,
and the lease a claim of it is held for,
so a crash loses nothing."

The widening names the file this round puts in the folder.
It keeps every fact the sentence already carried:
the queue's work directory,
what a handler of one work item came to,
the claim's lease,
and that a crash loses nothing.
It stays one sentence of one line,
as that file's check asks.

The command the file's own check runs is
`mise run //package/git-policy/cli:test:unit -- package/git-policy/cli/bin/the-group-of-each-target-folder.unit.test.ts`.
It is red by name with that sentence split in two on this row,
where it says:
"the row cli/work_left_for_the_service_to_finish_later says what it holds in more than one sentence",
and it exits 0 with no finding as the sentence stands.
That case's suite is named with an empty line,
so a passing run prints no line of its own and the exit status is the whole of its green:
the red run on the same row is what proves the case reads this file at all.

## What the mover's dry run reads

`mise run //package/git-policy/cli:native:move:every-source-folder -- --dry-run`,
read on this branch's tree after the rows,
places 4562 files of 70 folders,
with 7 refused and 4 folders of another crate,
and names the planning data's row for each of the two files:

- `service/service_server_land_group_owed_pushes.rs`,
  to `the_background_commit_helper/landing_commits/`;
- `landing/push_record_waiting_for_its_programs.rs`,
  to `what_the_wrapper_and_the_commit_helper_say_to_each_other/work_left_for_the_service_to_finish_later/`,
  with `landing/push_record_waiting_for_its_programs_tests.rs` following it there by the sidecar rule.

Read on this branch's tree before the rows,
with the same tool on both arms,
exactly three of its placement lines differ between the two arms,
and those three are the ones above:
the first stood at `the_background_commit_helper/the_service_program/`,
by the planning data's row for this module,
and the second and its sidecar stood at
`pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/`,
by "the decided row of another folder,
which sends this file here already".

## What `split:left` reads

`mise run //package/git-policy/cli:split:left` prints the same thirteen lines on an export of `origin/main` at
`c079f4207a` and on this branch's tree,
and the closing line saying 5 rounds read done and 8 not done is equal on both:
twelve of the thirteen lines are byte for byte the same,
and round 2's differs only in the path spelling the export arm reads,
so no count of the split's thirteen rounds moved with these rows.
Round 7's line reads the same 2628 of 2691 release files at another path than their placement names,
the same 1794 sidecars with 1 that names no subject and 1753 at another folder than their placement names,
the same 73 old index files in a folder the move has emptied,
and the same 130 target folders with their shelf,
on both arms.

## What stands after this round

The new pair is this round's own doing and needs a decision the two rows do not make:
the work item's folder now reads one message of the protocol the wrapper and the service speak,
and the protocol folder reads two files of the work item's folder.
The pair's one-file cut is named below with the other 40.

Every pair the command prints after the change,
with the files its cut names and why this round did not take it:

- `cli/landing_commits` with `safe-file-saving/saving_files_so_a_crash_leaves_no_half_file`,
  the loop between files:
  `foundation/a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs`,
  `foundation/scratch_location.rs`,
  `foundation/wrapper_names_old_and_new.rs`,
  `landing/service_scratch_abandonment.rs`,
  and the two directions read 49 and 2 uses.
  No part of this round:
  it names one of the two folders these rows change,
  and its cut is a file the decision did not name.
- `cli/after_commit_work_of_the_service` with `cli/removing_a_linked_worktree`,
  a placement row's cut of `landing/service_work_kinds_and_a_wake.rs`,
  and the two directions read 1 and 1 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/after_commit_work_of_the_service` with `cli/what_happens_when_you_type_a_command`,
  a placement row's cut of `landing/service_hold_retry.rs`,
  and the two directions read 1 and 2 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/answering_questions_without_starting_git` with `cli/running_git_for_a_transaction`,
  a placement row's cut of `repo_read/the_output_a_captured_query_gives.rs`,
  and the two directions read 1 and 3 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/asking_the_commit_service_to_save_a_commit` with `cli/the_commit_command`,
  a placement row's cut of `commit/commit_timing_submit.rs`,
  and the two directions read 2 and 39 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/asking_the_commit_service_to_save_a_commit` with `cli/the_hidden_second_git_folder`,
  a placement row's cut of `service/service_client_shadow_hand_out.rs`,
  and the two directions read 3 and 1 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/copying_ignored_files_around_one_git_command` with `cli/making_a_worktree_quickly`,
  a placement row's cut of `worktree_copying/worktree_copy.rs`,
  and the two directions read 14 and 17 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/copying_ignored_files_into_a_stage` with `cli/the_trash_a_worktree_removal_sets_aside`,
  a placement row's cut of `worktree_copying/worktree_copy_stage_prefix.rs`,
  and the two directions read 2 and 1 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/finding_the_git_folders` with `cli/what_the_wrapper_asks_git_about_a_repository`,
  a placement row's cut of `landing/landing_location.rs`,
  and the two directions read 2 and 3 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/holding_the_index_lock_for_the_commit_service` with `cli/syncing_files_off_the_waiting_path`,
  a placement row's cut of `landing/service_durable.rs`,
  and the two directions read 4 and 2 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/hooks_a_repository_configures` with `cli/starting_git_and_describing_a_run`,
  a placement row's cut of `health/hooks_path_values.rs`,
  and the two directions read 1 and 2 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/how_long_the_program_waits_for_git_steps` with `cli/messages_between_the_wrapper_and_the_commit_service`,
  a placement row's cut of `service/wait_ceilings.rs`,
  and the two directions read 1 and 2 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/how_long_the_program_waits_for_git_steps` with `cli/running_git_for_a_transaction`,
  a placement row's cut of `transaction/transaction_git_step_words.rs`,
  and the two directions read 1 and 15 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/making_a_clone_of_a_worktree_with_zfs` with `cli/what_happens_when_you_type_a_command`,
  a placement row's cut of `worktree_copying/worktree_copy_forward_outcome.rs`,
  and the two directions read 1 and 1 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/messages_between_the_wrapper_and_the_commit_service` with `cli/the_commit_command`,
  a placement row's cut of `service/service_protocol_decode_lines_to_messages.rs`,
  and the two directions read 1 and 46 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/messages_between_the_wrapper_and_the_commit_service` with `cli/work_left_for_the_service_to_finish_later`,
  a placement row's cut of `service/service_protocol_programs_of_a_request.rs`,
  and the two directions read 2 and 1 uses.
  This round opens this pair:
  its cut is `service/service_protocol_programs_of_a_request.rs`,
  a message of the protocol the wrapper and the service speak,
  which is the folder it stands in,
  and this round decides no file of that protocol.
- `cli/pushing_what_the_commit_service_saved` with `cli/work_left_for_the_service_to_finish_later`,
  a placement row's cut of `push/push_retry_pauses.rs`,
  and the two directions read 40 and 1 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/reading_and_writing_the_index_file_of_git` with `cli/reading_saved_commits_and_files`,
  a placement row's cut of `repo_read/repo_read_object.rs`,
  and the two directions read 1 and 7 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/rerunning_a_merge_word_by_word` with `cli/what_happens_when_you_type_a_command`,
  a placement row's cut of `lock/index_writer_forward_run_types.rs`,
  and the two directions read 2 and 14 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/rules_about_where_a_command_may_run` with `cli/saving_copies_of_what_a_command_would_throw_away`,
  a placement row's cut of `command/rule_linked_worktree_nested_repository_messages.rs`,
  and the two directions read 2 and 15 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/running_policies_and_settling_their_corrections` with `cli/scanning_those_bytes_for_forbidden_strings`,
  a placement row's cut of `running_every_check_in_order/running_policies_and_settling_their_corrections/messages_as_json_lines.rs`,
  and the two directions read 8 and 1 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/running_policies_and_settling_their_corrections` with `cli/the_commit_command`,
  a placement row's cut of `commit/prepare_work_spans.rs`,
  and the two directions read 4 and 60 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/running_policies_and_settling_their_corrections` with `cli/the_settings_file_cli_git_config_jsonc`,
  a placement row's cut of `running_every_check_in_order/running_policies_and_settling_their_corrections/messages_as_json_lines.rs`,
  and the two directions read 1 and 4 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/the_commit_command` with `cli/the_hidden_second_git_folder`,
  a placement row's cut of `commit/commit_build_part_durations.rs`,
  and the two directions read 21 and 6 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/after_commit_work_of_the_service` with `cli/work_left_for_the_service_to_finish_later`,
  a placement row's cut of:
  `landing/service_claim_watch.rs`,
  `landing/service_claim_watch_reading_the_store.rs`,
  and the two directions read 103 and 9 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/copying_ignored_files_into_a_stage` with `cli/planning_a_worktree_add_and_what_git_made`,
  a placement row's cut of:
  `worktree_copying/worktree_copy_error.rs`,
  `worktree_copying/worktree_copy_owner.rs`,
  and the two directions read 27 and 4 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/finding_who_holds_a_lock_file` with `cli/holding_the_index_lock_for_the_commit_service`,
  a placement row's cut of:
  `landing/service_index_found.rs`,
  `lock/index_lock_evidence.rs`,
  and the two directions read 19 and 23 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/how_long_the_program_waits_for_git_steps` with
  `starting-and-watching-programs/watching_a_started_program_until_it_stops_making_progress`,
  a placement row's cut of:
  `push/push_deadline_and_patience_settings.rs`,
  `service/wait_ceilings.rs`,
  and the two directions read 1 and 1 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/landing_commits` with `cli/the_hidden_second_git_folder`,
  a placement row's cut of:
  `landing/service_scratch_abandonment.rs`,
  `landing/service_scratch_renewal.rs`,
  and the two directions read 4 and 2 uses.
  No part of this round:
  it names one of the two folders these rows change,
  and its cut is a file the decision did not name.
- `cli/pushing_what_the_commit_service_saved` with `cli/uploading_large_files`,
  a placement row's cut of:
  `lfs/lfs_pre_push.rs`,
  `lfs/lfs_pre_push_host_key_refusal.rs`,
  and the two directions read 5 and 19 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/running_git_for_a_transaction` with `cli/what_each_git_command_accepts`,
  a placement row's cut of:
  `command/command_config.rs`,
  `repo_read/the_output_a_captured_query_gives.rs`,
  and the two directions read 12 and 3 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/starting_git_and_describing_a_run` with
  `starting-and-watching-programs/starting_programs_catching_signals_and_keeping_their_output`,
  a placement row's cut of:
  `invocation/forwarding.rs`,
  `invocation/hooks_off.rs`,
  and the two directions read 3 and 7 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/the_hidden_second_git_folder` with `cli/the_service_program`,
  a placement row's cut of:
  `service/service_scratch_release_removal.rs`,
  `shadow/shadow_create.rs`,
  and the two directions read 3 and 16 uses.
  No part of this round:
  it names one of the two folders these rows change,
  and its cut is a file the decision did not name.
- `starting-and-watching-programs/starting_programs_catching_signals_and_keeping_their_output` with
  `starting-and-watching-programs/which_programs_are_running_and_since_when`,
  a placement row's cut of:
  `process/open_file_of_a_descriptor_in_a_child.rs`,
  `push/start_retry.rs`,
  and the two directions read 14 and 2 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/cleaning_up_the_origin_of_a_zfs_clone` with `cli/proving_a_zfs_clone_may_be_removed`,
  a placement row's cut of:
  `worktree_clone_origin_cleanup/mod.rs`,
  `worktree_clone_origin_cleanup/origin_cleanup_look.rs`,
  `worktree_clone_removal_proof_and_plan/canonical_decimal.rs`,
  `worktree_clone_removal_proof_and_plan/started_moment.rs`,
  and the two directions read 9 and 20 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/naming_the_service_of_one_worktree` with `cli/the_service_program`,
  a placement row's cut of:
  `service/service_address_takeover_claim.rs`,
  `service/service_host_of_a_worktree.rs`,
  `service/service_server_socket_binding.rs`,
  `service/service_unit_folders_and_the_worktree_of_an_instance.rs`,
  `service/service_units_of_removed_worktrees.rs`,
  and the two directions read 18 and 37 uses.
  No part of this round:
  it names one of the two folders these rows change,
  and its cut is a file the decision did not name.
- `starting-and-watching-programs/starting_programs_catching_signals_and_keeping_their_output` with
  `starting-and-watching-programs/watching_a_started_program_until_it_stops_making_progress`,
  a placement row's cut of:
  `process/output_capture.rs`,
  `process/wait_after_the_stop_saying_the_kernel_holds_it.rs`,
  `push/child_watch.rs`,
  `push/child_watch_one_shot_run.rs`,
  `push/child_watch_output_watched_on_the_runtime.rs`,
  and the two directions read 52 and 23 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/repairs_the_service_runs_for_a_new_worktree` with
  `fix-packages-after-copying-a-folder/repairing_installed_packages`,
  a placement row's cut of:
  `repair/package_repair.rs`,
  `repair/package_repair_cargo.rs`,
  `repair/package_repair_cargo_jobs.rs`,
  `repair/package_repair_cargo_one_workspace.rs`,
  `repair/package_repair_toolchain_copy_removal.rs`,
  `repair/package_repair_toolchain_install.rs`,
  and the two directions read 46 and 10 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/making_a_worktree_quickly` with `cli/removing_a_linked_worktree`,
  a placement row's cut of:
  `worktree/worktree_landed_after_a_merge.rs`,
  `worktree/worktree_landed_removal.rs`,
  `worktree/worktree_landed_removal_last_look.rs`,
  `worktree/worktree_landed_removal_one_candidate.rs`,
  `worktree/worktree_landed_sweep_notice.rs`,
  `worktree/worktree_move_source.rs`,
  `worktree/worktree_process_mount_namespace.rs`,
  and the two directions read 22 and 16 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/merging_without_touching_your_files` with `cli/recovering_a_merge_that_was_cut_short`,
  a placement row's cut of:
  `merge/merge_isolation.rs`,
  `merge/merge_isolation_apply.rs`,
  `merge/merge_isolation_apply_moved.rs`,
  `merge/merge_isolation_apply_stops.rs`,
  `merge/merge_isolation_changes.rs`,
  `merge/merge_isolation_journal.rs`,
  `merge/merge_isolation_recovery_index_lock.rs`,
  `merge/merge_isolation_recovery_place.rs`,
  `merge/merge_isolation_round.rs`,
  `merge/merge_isolation_round_writes.rs`,
  and the two directions read 100 and 74 uses.
  No part of this round:
  its cut is a file the decision did not name.
- `cli/landing_commits` with `cli/the_commit_command`,
  a placement row's cut of:
  `commit/commit_facts.rs`,
  `commit/commit_transaction.rs`,
  `commit/private_index_request.rs`,
  `landing/held_commit_replay.rs`,
  `landing/held_commit_settle.rs`,
  `landing/held_commit_settle_carrying_the_change.rs`,
  `landing/held_commit_settle_move.rs`,
  `landing/held_commit_settle_what_the_move_owes.rs`,
  `landing/service_branch_shows.rs`,
  `landing/service_land.rs`,
  `landing/service_land_attempt_after_the_move.rs`,
  `landing/service_land_batch_body.rs`,
  `landing/service_land_finish.rs`,
  `landing/service_land_finish_after_the_move.rs`,
  `landing/service_land_finish_replay_gate.rs`,
  `landing/service_land_follow.rs`,
  `landing/service_landed_aftermath.rs`,
  and the two directions read 29 and 40 uses.
  No part of this round:
  it names one of the two folders these rows change,
  and its cut is a file the decision did not name.

## What is open

- Whether the pair this round opens should be ended by a row,
  which would move `service/service_protocol_programs_of_a_request.rs`,
  a message of the protocol,
  into `cli/work_left_for_the_service_to_finish_later`,
  or by a change of code,
  is the session's decision and not this round's.
- The owner may veto either row,
  and a veto of one put its decided row back and left the pair that file would open standing.
