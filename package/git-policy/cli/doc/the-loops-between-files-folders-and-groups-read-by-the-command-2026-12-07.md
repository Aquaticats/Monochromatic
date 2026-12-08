# The loops between files, target folders and groups, read by the command

Unapproved and non-final.
This page records what `mise run //package/git-policy/cli:split:loops` prints on `main`,
and how its numbers differ from the approximate ones the coordinating session took by hand on 2026-12-07.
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
`ROW` when moving the fewest files ends the pair and `CODE` when a loop between files does.
Its reading is `package/git-policy/cli/bin/the-crate-split-loops-from-the-tree.ts`,
and its controls are `package/git-policy/cli/bin/the-crate-split-loops-from-the-tree.unit.test.ts`.

## What the command printed

The whole output is kept as the run's log for the tree `ccc14929d0`,
which is the branch's tip after the last merge of `main` when this page was written,
and the numbers below are copied from it and from the `--json` file it wrote.

- 4,565 source files read:
  2,571 the build compiles and 1,994 only a test-gated declaration reaches,
  and no `.rs` file that no `mod` declaration reaches.
- 30,880 paths written by the release files,
  and 25,727 uses followed to the file that defines the item.
  Sixteen paths named only names of the file that writes them,
  659 named a file no placement row covers,
  and 42 named a file only tests compile.
- 25,026 uses stand between two files the placement covers,
  which is what the three graphs are built from.
- Loops between files:
  14 of two or more,
  holding 70 of the 2,571 release files.
- Loops between target folders:
  one,
  holding 109 of the 125 folders the placement data gives the release files,
  and that loop spans eight crates.
- Loops between groups:
  none printed,
  because `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`
  does not stand on this tree yet,
  and the command says so in a line of its own.
- Pairs of target folders that use each other:
  119,
  of which `CODE` ends 53 and `ROW` ends 66.
  All 53 of the `CODE` pairs end that way because a loop between files holds them,
  and none because no set of files ends it without moving every file of one folder.
- The 66 rows name 151 files in all,
  of which 36 are a folder's single file to move.
  The largest set moves 18 files,
  and every one of the 66 leaves one of the pair's two directions with no use at all.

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

### Loop 1: 20 files and 102 uses

- `native/config/config_snapshot.rs`
- `native/health/hooks_path_values.rs`
- `native/health/traditional_hook_warning.rs`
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
- `native/transaction/transaction_git.rs`
- `native/transaction/transaction_git_awaiting.rs`

### Loop 2: 11 files and 28 uses

- `native/foundation/earlier_names_folded_into_current.rs`
- `native/foundation/kept_names_in_the_git_directories.rs`
- `native/landing/earlier_service_journal_adopted.rs`
- `native/landing/held_commit_settle.rs`
- `native/landing/held_commit_settle_move.rs`
- `native/landing/held_commit_settle_what_stands_in_the_way.rs`
- `native/landing/held_commit_settle_what_the_move_owes.rs`
- `native/landing/service_land_finish.rs`
- `native/landing/service_work_acceptable_records_and_claims.rs`
- `native/service/service_server_land_group_owed_pushes.rs`
- `native/service/service_server_land_group_the_batches_left_open.rs`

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

The command reads 20 files for the largest loop,
and 66 of 119 pairs a row can end.
The session's own scripts were run again on the same tree,
`759019b806`,
to say which reading each number came from.
Their output is kept as this run's log for those scripts,
and it gives:

- the largest loop between files:
  852 files before the script's re-export step,
  and 84 files after it.
- the mutual pairs of target folders:
  61 before that step,
  of which 28 are ended by a row,
  and 62 after it,
  of which 52 are ended by a row.
- 2,606 files outside tests and 89 target folders,
  against the command's 2,571 release files and 125 folders.

So the session's 281 sits between the two arms of its own script,
and its "49 of 63" matches the arm that follows re-exports (52 of 62 today).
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
  The session's scan keeps 2,606 files by a name heuristic,
  while the build compiles 2,571 in release:
  the command reads the crate's own `mod` tree and the `cfg` gates on it,
  so a test-only support file a release file names is counted apart rather than as a release file.
- Where a file's placement comes from.
  The session's scan reads the plan's file-by-file page and places 4,001 of 4,564 files,
  while the command reads the placement data through the same reading the crate split's rounds use,
  which places every release file except 65 old folder index files,
  and those it names in a line of its own.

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

- `CODE` ends 53 pairs.
  Each names the loop between files that holds two of the pair's files,
  and the largest such loop is the 20-file one above,
  which alone holds files of 5 pairs.
- `ROW` ends 66 pairs,
  and the files named for them are 151 in all:
  36 pairs move a folder's single file,
  13 move two,
  8 move three,
  2 move four,
  2 move five,
  3 move six,
  one moves 11 and one moves 18.
  The five that move most are
  `cli/copying_ignored_files_around_one_git_command` with `cli/copying_ignored_files_into_a_stage` (18 files),
  `cli/merging_without_touching_your_files` with `cli/recovering_a_merge_that_was_cut_short` (11),
  `cli/converting_a_linked_worktree` with `cli/converting_the_main_checkout` (6),
  `cli/repairs_the_service_runs_for_a_new_worktree` with
  `fix-packages-after-copying-a-folder/repairing_installed_packages` (6),
  and the two folders of `starting-and-watching-programs` (6).
- A row's own line ends with the uses of each direction once the named files have moved,
  and one of those two counts is zero for every one of the 66.
  For 26 of them the first direction is the one that empties.
  A pair's set is the smaller of the two orientations the cut is run in,
  because which direction a cut empties depends on which folder it reads as the first.

## What this reading does not prove

- The group level is untested on the real tree,
  because the data it reads
  (`package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`)
  is written by the round beside this one and did not stand when this page was written.
  What the command does with it is held by two cases of its unit file:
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
