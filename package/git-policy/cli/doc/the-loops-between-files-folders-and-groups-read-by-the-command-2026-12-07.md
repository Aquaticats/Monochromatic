# The loops between files, target folders and groups, read by the command

Unapproved and non-final.
This page records what `mise run //package/git-policy/cli:split:loops` prints on `main`,
and how its numbers differ from the approximate ones the coordinating session took by hand on 2026-12-07.
The numbers are those of the tree `19a0da14b8`,
which is the branch's tip after the last merge of `main` when this page was written.
The owner declares completion.

The command is the one the plan asks for
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 9's real size:
the folder loop,
and the group level the move must create"):
it prints the loops between the files,
between the target folders the placement data gives those files,
and between the groups of those folders,
each use followed to the file that defines the item it names,
and for every pair of target folders that use each other the uses of both directions and the word that ends it,
`ROW` when moving the fewest files ends the pair and `CODE` when a change of code does.
Its reading is `package/git-policy/cli/bin/the-crate-split-loops-from-the-tree.ts`,
and its controls are `package/git-policy/cli/bin/the-crate-split-loops-from-the-tree.unit.test.ts`.

## What the command printed

The whole output is kept as the run's log for the tree `19a0da14b8`,
and the numbers below are copied from it and from the `--json` file it wrote.

- 4,565 source files read:
  2,571 the build compiles and 1,994 only a test-gated declaration reaches,
  and no `.rs` file that no `mod` declaration reaches.
- 30,880 paths written by the release files,
  and 25,727 uses followed to the file that defines the item.
  Sixteen paths named only names of the file that writes them,
  1,255 named a file no placement row covers,
  and 42 named a file only tests compile.
- 24,430 uses stand between two files the placement covers,
  which is what the three graphs are built from.
- 77 release files stand at a path no placement row covers,
  and every one of them is a folder's old `mod.rs`,
  which the plan replaces with an index file of the new folder rather than moving.
- Loops between files:
  14 of two or more,
  holding 116 of the 2,571 release files.
- Loops between target folders:
  one,
  holding 110 of the 126 folders the placement data gives the release files,
  and that loop spans eight crates.
- Loops between groups:
  one,
  holding 34 of the 40 groups the group data names,
  read from `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`.
  One folder of the graph stands in no group of that data:
  `cli`,
  the crate's own root.
- Pairs of target folders that use each other:
  123,
  of which `CODE` ends 85 and `ROW` ends 38.
  All 85 of the `CODE` pairs end that way because a loop between files holds them,
  and none because no set of files ends it without moving every file of one folder.
- The 38 rows name 104 files in all,
  of which 20 are a folder's single file to move.
  The largest set moves 18 files,
  and every one of the 38 leaves one of the pair's two directions with no use at all,
  the first direction for 15 of them.

The command exits 1 on this tree,
which is what it does while any loop of any kind stands.

## What the command does not print

Two limits of the reading,
which its lines and its data do not say:

- 5,129 of the 30,880 paths name another crate:
  a path of the standard library,
  such as `std::path::Path`,
  or of a dependency.
  Those are no use of this crate,
  so they are counted nowhere,
  and the `read` block of the `--json` file carries the count as `pathsOfAnotherCrate`.
- A `cfg` other than `test` is read as compiled.
  A module behind `#[cfg(unix)]` or `#[cfg(target_os = "linux")]` is part of the release build in this reading,
  and only `cfg(test)`,
  or an `all(...)` listing `test`,
  keeps a module out of it.
  So a use that only a Linux build makes is counted as a use of the crate,
  and a module a gate removes from the build this reading ran on is still read.

## The ten largest loops between files

Each loop is named by its size and the uses that stand inside it,
and then by its files.

### Loop 1: 53 files and 237 uses

- `native/command/rule_linked_worktree_nested_repository_messages.rs`
- `native/commit/commit_index_listings.rs`
- `native/commit/commit_stop_reason.rs`
- `native/commit/commit_timing.rs`
- `native/commit/commit_transaction.rs`
- `native/conflict/abort_recheck.rs`
- `native/conflict/conflict_sides.rs`
- `native/conflict/discarded_nested_repository.rs`
- `native/conflict/discarded_prune.rs`
- `native/conflict/discarded_report.rs`
- `native/foundation/earlier_names_folded_into_current.rs`
- `native/foundation/kept_names_in_the_git_directories.rs`
- `native/landing/claim_time.rs`
- `native/landing/earlier_service_journal_adopted.rs`
- `native/landing/held_commit_replay.rs`
- `native/landing/held_commit_settle.rs`
- `native/landing/held_commit_settle_carrying_the_change.rs`
- `native/landing/held_commit_settle_move.rs`
- `native/landing/held_commit_settle_what_stands_in_the_way.rs`
- `native/landing/held_commit_settle_what_the_move_owes.rs`
- `native/landing/owed_index_update.rs`
- `native/landing/push_record_waiting_for_its_programs.rs`
- `native/landing/service_amend.rs`
- `native/landing/service_amend_replayed.rs`
- `native/landing/service_amend_replayed_the_commit_made_again.rs`
- `native/landing/service_claim_renewal.rs`
- `native/landing/service_commit_input_notes_and_embedded_commit.rs`
- `native/landing/service_commit_stop_without_a_route.rs`
- `native/landing/service_land_finish.rs`
- `native/landing/service_land_finish_after_the_move.rs`
- `native/landing/service_land_finish_branch_questions.rs`
- `native/landing/service_land_finish_replay_gate.rs`
- `native/landing/service_message.rs`
- `native/landing/service_message_the_identity.rs`
- `native/landing/service_message_what_a_commit_says.rs`
- `native/landing/service_prepare_ready_shapes.rs`
- `native/landing/service_replay_the_captured_change.rs`
- `native/landing/service_work_acceptable_records_and_claims.rs`
- `native/landing/work_item_claim_taking.rs`
- `native/landing/work_item_holding.rs`
- `native/landing/work_item_holding_the_verdicts_and_the_promotion.rs`
- `native/landing/work_item_settling.rs`
- `native/landing/work_item_state_directories_and_claim_names.rs`
- `native/repo_read/repository_facts_git_provider.rs`
- `native/running_every_check_in_order/the_built_in_policies/policy_linked_worktree.rs`
- `native/running_every_check_in_order/the_built_in_policies/policy_linked_worktree_abort_carve_out.rs`
- `native/running_every_check_in_order/the_built_in_policies/policy_linked_worktree_nested_repositories.rs`
- `native/running_every_check_in_order/the_list_of_checks_every_commit_runs/the_list_of_shipped_checks.rs`
- `native/service/service_journal.rs`
- `native/service/service_journal_record_age.rs`
- `native/service/service_journal_records_read_from_the_journal.rs`
- `native/service/service_server_land_group_owed_pushes.rs`
- `native/service/service_server_land_group_the_batches_left_open.rs`

### Loop 2: 24 files and 116 uses

- `native/config/config_snapshot.rs`
- `native/config/invocation_config.rs`
- `native/health/hooks_path_values.rs`
- `native/health/traditional_hook_warning.rs`
- `native/repo_read/git_metadata.rs`
- `native/repo_read/repo_read_diff.rs`
- `native/repo_read/repo_read_hook.rs`
- `native/repo_read/repo_read_layout.rs`
- `native/repo_read/repo_read_layout_git_entry_and_head.rs`
- `native/repo_read/repo_read_odb.rs`
- `native/repo_read/repo_read_query.rs`
- `native/repo_read/repo_read_query_quiet.rs`
- `native/repo_read/repo_read_query_refs.rs`
- `native/repo_read/repo_read_query_request_answer_and_context.rs`
- `native/repo_read/repo_read_tree.rs`
- `native/repo_read/repo_read_tree_cached.rs`
- `native/repo_read/the_answers_about_commits_trees_and_objects.rs`
- `native/repo_read/the_answers_about_the_index_and_the_working_tree.rs`
- `native/repo_read/the_configuration_listing_and_a_remote_address.rs`
- `native/repo_read/the_environment_and_config_a_content_answer_needs.rs`
- `native/running_every_check_in_order/running_policies_and_settling_their_corrections/messages_as_json_lines.rs`
- `native/transaction/transaction_git.rs`
- `native/transaction/transaction_git_awaiting.rs`
- `native/worktree/worktree_identity.rs`

### Loop 3: 7 files and 16 uses

- `native/foundation/a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs`
- `native/foundation/diagnostic_lines_off_the_calling_thread.rs`
- `native/foundation/diagnostic_log.rs`
- `native/foundation/scratch_entry_removal.rs`
- `native/foundation/scratch_location.rs`
- `native/service/service_protocol_messages_and_name_checks.rs`
- `native/service/wait_ceilings.rs`

### Loop 4: 5 files and 8 uses

- `native/worktree/worktree_remove_hand_over.rs`
- `native/worktree/worktree_remove_hand_over_around_a_foreign_volume.rs`
- `native/worktree/worktree_remove_hand_over_service_removal.rs`
- `native/worktree/worktree_remove_operations.rs`
- `native/worktree/worktree_remove_when_every_condition_holds.rs`

### Loop 5: 4 files and 9 uses

- `native/invocation/action.rs`
- `native/lock/index_writer_forward.rs`
- `native/merge/merge_second_pass_worktree_watch.rs`
- `native/merge/pull_isolation.rs`

### Loop 6: 4 files and 17 uses

- `native/worktree_clone_mount/clone_slot_walk.rs`
- `native/worktree_clone_mount/clone_slot_walk_after_the_attach.rs`
- `native/worktree_clone_mount/clone_slot_walk_to_the_parent.rs`
- `native/worktree_clone_mount/clone_slot_walk_to_the_slot.rs`

### Loop 7: 3 files and 10 uses

- `native/invocation/entry.rs`
- `native/lock/index_writer_forward_after_the_run.rs`
- `native/lock/index_writer_forward_step.rs`

### Loop 8: 3 files and 12 uses

- `native/worktree_clone_forced_removal/the_copy_taken_out_of_a_namespace.rs`
- `native/worktree_clone_forced_removal/the_structural_stage.rs`
- `native/worktree_clone_forced_removal/the_unmount_stage.rs`

### Loop 9: 3 files and 3 uses

- `native/worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one.rs`
- `native/worktree/worktree_removal_git_work_it_would_destroy.rs`
- `native/worktree/worktree_removal_second_look.rs`

### Loop 10: 2 files and 7 uses

- `native/invocation/real_git.rs`
- `native/invocation/real_git_resolution.rs`

The four loops after these hold two files each:

- `native/landing/landing_location.rs` with `native/repo_read/repo_read_adapter.rs`,
- `native/lock/push_lock_clearing.rs` with `native/push/bounded_push.rs`,
- `native/worktree_clone_forced_removal/removal_progress_file.rs` with
  `native/worktree_clone_forced_removal/the_progress_file_reads.rs`,
- `native/worktree_clone_mount/slot_identity_store_publication.rs` with
  `native/worktree_clone_mount/slot_identity_store_publication_one_winner.rs`.

## The loop between groups

One loop holds 34 of the 40 groups the group data names:
each of those 34 reaches every other through the uses between its folders,
so no order of them puts the uses one way,
which is what the owner's "One level of groups" meets when the folders move.

- `a_hidden_copy_of_git_data_for_preparing_commits`
- `asking_the_commit_service_to_save_a_commit`
- `combining_two_versions_of_the_same_file`
- `converting_the_main_checkout`
- `extra_working_folders_for_one_project`
- `fix_packages_after_copying_a_folder`
- `linux_file_and_disk_calls`
- `making_and_mounting_a_worktree_clone`
- `merging_without_touching_your_files`
- `names_kept_from_the_earlier_release`
- `parallel_work_within_a_budget`
- `pushing_after_a_commit_and_pushing_by_hand`
- `reading_what_a_commit_would_save`
- `reading_what_git_saved_on_disk`
- `removing_a_worktree_clone_and_settling_what_it_leaves`
- `reviewing_landed_commits_against_standards`
- `rules_about_what_a_command_may_do`
- `running_every_check_in_order`
- `running_git_push_until_it_ends_or_stalls`
- `running_the_real_git_program`
- `saving_copies_of_what_a_command_would_throw_away`
- `starting_and_watching_programs`
- `the_background_commit_helper`
- `the_commit_command`
- `the_doctor_report_of_your_setup`
- `the_link_between_a_worktree_and_its_git_registration`
- `the_parts_that_run_as_root_and_the_scans_they_make`
- `understanding_the_git_command_you_typed`
- `uploading_large_files`
- `waiting_your_turn_to_change_git_files`
- `waits_logs_names_and_checksums_used_everywhere`
- `what_happens_when_you_type_a_command`
- `what_the_wrapper_and_the_commit_helper_say_to_each_other`
- `your_settings_for_this_wrapper`

The six groups the data names that the loop leaves out are these:
`dependent_version_bump_check`,
`disposable_test_folders`,
`relaying_what_git_writes_while_a_typed_command_runs`,
`the_fixtures_and_controls_a_test_of_the_built_program_uses`,
`the_programs_a_machine_start_runs_and_the_dataset_it_reads`,
and `the_real_git_and_the_stand_ins_a_control_starts`.

## How these numbers differ from the session's approximate ones, and why

The session measured two numbers by hand on 2026-12-07:
"the largest loop between files outside tests holds at most 281 files,
and 49 of 63 pairs of folders that use each other hold no two files of one file loop"
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 9's real size:
the folder loop,
and the group level the move must create").
Its own page records why they were approximate:
"the scripts place files by the plan's file-by-file page and not by the rows of the planning data,
and do not follow the entries of a brace list"
(`package/git-policy/cli/doc/the-folder-loop-that-split-round-9-must-break-and-the-missing-group-level-measured-2026-12-07.md`,
"What the coordinating session did with this report").

The command reads 53 files for the largest loop,
and 38 of 123 mutual pairs a row can end.
The session's own scripts were run again on the tree `759019b806`,
which was this branch's tip before `main` moved,
and they gave the largest loop as 852 files before their re-export step and 84 after it,
and the mutual pairs as 61 before that step and 62 after it,
of which 28 and 52 are ended by a row.
So the session's 281 sat between the two arms of its own script,
and its "49 of 63" matched the arm that follows re-exports.
Four differences explain the rest,
and each is measured by a line of that output.

- A use that names no item never leaves its module's file.
  Of the 43,453 uses the session's scan read,
  21,850 were counted as "names a module,
  or a list",
  and 445 more could not be found in the file the scan reached.
  Those land on the module's own file,
  which for a folder is its `mod.rs`,
  and a `mod.rs` re-exports from its children,
  so every folder became a hub that reaches and is reached by its own children.
  The command follows a re-export to the file that defines the item,
  through as many re-exports as stand between,
  and it left 8 of 25,727 uses unfollowed.
- A brace list is one use per entry in the command and one path in the session's scan,
  which is where most of those 21,850 uses came from.
- What counts as a test file.
  The session's scan kept 2,606 files by a name heuristic,
  while the build compiles 2,571 in release:
  the command reads the crate's own `mod` tree and the `cfg` gates on it,
  so a test-only support file a release file names is counted apart rather than as a release file.
- Where a file's placement comes from.
  The session's scan read the plan's file-by-file page and placed 4,001 of 4,564 files,
  while the command reads the placement data through the same reading the crate split's rounds use,
  which places every release file except the old folder index files and the files the move's own renames leave behind.

## The uses the command could not follow, by kind

Eight uses,
in two kinds,
printed with their count rather than dropped:

- "the item is defined in no file the path reaches",
  3:
  `super::Identity`,
  `super::Interrupted` and `super::Tally` in `native/conflict/discarded_store.rs`.
  They are written inside an inline `mod other { }` for a system without descriptor-relative removal,
  whose `super` is that inline module rather than a file,
  so no file of the crate defines the name.
- "a private `use` of the file carries the name",
  5:
  `self::removal_state::ATTEMPTS`,
  `self::removal_state::Removal`,
  `self::removal_state::TAG`,
  `self::removal_state::named_git_dir` and `self::removal_state::removal_of`,
  all in `native/worktree/worktree_removal_rescue.rs`.
  The file reaches `removal_state` through a private `use ... as removal_state;`,
  which binds a module name rather than re-exporting an item,
  so following it is a resolution this reading does not take.

## What a row and a code change cost, as the command divides them

- `CODE` ends 85 pairs.
  Each names the loop between files that holds two of the pair's files,
  and the largest such loop is the 53-file one above.
- `ROW` ends 38 pairs,
  and the files named for them are 104 in all:
  20 pairs move a folder's single file,
  7 move two,
  3 move three,
  one moves four,
  2 move five,
  3 move six,
  one moves 11 and one moves 18.
  The four that move most are
  `cli/copying_ignored_files_around_one_git_command` with `cli/copying_ignored_files_into_a_stage` (18 files),
  `cli/merging_without_touching_your_files` with `cli/recovering_a_merge_that_was_cut_short` (11),
  `cli/repairs_the_service_runs_for_a_new_worktree` with
  `fix-packages-after-copying-a-folder/repairing_installed_packages` (6),
  and the two folders of `starting-and-watching-programs` (6).
- A row's own line ends with the uses of each direction once the named files have moved,
  and one of those two counts is zero for every one of the 38.
  For 15 of them the first direction is the one that empties.
  A pair's set is the smaller of the two orientations the cut is run in,
  because which direction a cut empties depends on which folder it reads as the first.

## What this reading does not prove

- The group loop is read from the group data as it stands,
  and that data is unapproved and non-final:
  a shelf the session changes changes the loop.
  What the command does with the data is held by two cases of its unit file,
  one where the file stands and its loops are read,
  and one where it does not and the command says so.
- A use written inside a macro body is read as the path its text writes,
  which is what a `$crate::` path means,
  while a path a macro builds from its arguments at expansion time is no text of the file and is not read.
- The reading follows `pub use` of any visibility,
  a glob included,
  and it does not follow a private `use` that binds a module name,
  which is the one kind of stop the command prints as its own.
- Whether a pair a row ends is worth the move is the session's judgement,
  not this reading's:
  the command names the fewest files,
  and says nothing about what the move costs elsewhere.
- A pair reads `CODE` when its fewest files is a whole folder's,
  and a set of the same size that leaves a file of each folder would read `ROW`.
  No pair of this tree reaches that state,
  so the rule is held by no case of the unit file,
  and its sentence stands in the doc of `pairsOf`.
