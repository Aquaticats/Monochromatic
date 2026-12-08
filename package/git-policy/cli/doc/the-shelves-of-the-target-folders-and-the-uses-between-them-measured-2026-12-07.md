# The shelves the target folders stand under, and the uses between them

Measured 2026-12-07T23:03:08-05:00,
unapproved and non-final,
on `27f49c04be`,
the commit that wrote `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`.
The owner declares completion and the owner's veto stands open.
Every count below was taken again after this resume's merge of `origin/main`,
on the commit its report names,
and each one stands.

Nothing here is a decision of the project except what it quotes with a path.
The decision this page measures is the coordinating session's,
in `doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 9's real size:
the folder loop,
and the group level the move must create":
the owner's "One level of groups" governs the move,
and the group data goes beside the placement rows with no loop between groups.

This page holds what a later round needs and cannot measure again once it has changed the file:
the counts the record starts from,
every folder whose shelf differs from the group map of 2026-11-07,
the new shelf names offered for the veto,
and the uses between the shelves that the untangling has to remove.

## What the record covers, counted

The script is `package/git-policy/cli/doc/the-shelves-2026-12-07-the-scripts.txt`,
and it prints every figure this page states.

- 1,581 rows under `after_the_reformat.placements`
  and 60 source folders under `after_the_reformat.folder_placement` name 123 target folders between them,
  and no placement row places a file at a crate's root.
- 32 entries under `after_the_reformat.new_target_folders`,
  all of them among those 123.
- 60 target folders come from the rows under `layout-placement/decided/`,
  and those are the folders of a file no rule of the placement data reaches.
  Five of them are named by a decided row alone and by no other source.
- The four sources together name 128 target folders:
  114 of the program crate and 14 of the eight library crates.
  The program has 121 folders after the move,
  because seven of the library folders are a folded crate's and become the program's.
- The record holds one row for each of the 128,
  and no row names a folder none of the four sources holds.
- 7 of the 128 folders stand under no shelf of the record:
  they are the folders of the five lifted libraries,
  which stand under the folder named for the library until its lift.
  No other folder stands under none.
- 122 of the folders appear as a key or a value of `target_folder_uses`;
  the six the uses never name are `cli/the_dataset_the_checkout_sits_on`,
  whose two files nothing uses and which uses nothing,
  and the five folders above.

## What the map of 2026-11-07 covers, counted

- 78 folders,
  all of them still named by the four row sources.
- 16 groups hold two or more folders,
  and 10 entries hold one folder only.
  Five of those 10 entries carry their folder's own name,
  and the other five are the map's draft names
  (`running_git_push_with_a_time_limit`,
  `talking_to_the_background_commit_helper`,
  `instant_folder_copies_on_btrfs_disks`,
  `uploading_big_files_kept_outside_git`,
  `keeping_what_a_command_would_throw_away`),
  which the plan reworded when it wrote the folder names.
  The record keeps nine of those 10 folders as entries,
  under the folders' own names,
  and puts `checking_that_your_setup_works` under the doctor shelf;
  the entries `relaying_what_git_writes_while_a_typed_command_runs`,
  `the_fixtures_and_controls_a_test_of_the_built_program_uses` and
  `the_real_git_and_the_stand_ins_a_control_starts` are new,
  so the record holds 12 entries.
- The map names 78 program folders;
  36 program folders are new since 2026-11-07,
  and they are the ZFS route's 29,
  the two test folders a decided row names,
  the four folders this resume measured
  (`checking_the_repository_link`,
  `the_references_kept_for_unlanded_commits`,
  `relaying_what_git_writes_while_a_typed_command_runs` and `repairs_the_service_runs_for_a_new_worktree`),
  and `the_facts_of_this_machine_the_zfs_route_report_reads`.

## The shelves the record makes

35 shelves:
23 groups of two or more folders and 12 entries of one folder.
The 121 program folders after the move stand in the 23 groups and 12 entries.
15 of the 35 shelves hold at least one folder the map of 2026-11-07 does not name,
and this is what each of them takes:
`making_and_mounting_a_worktree_clone` 8 of 8,
`removing_a_worktree_clone_and_settling_what_it_leaves` 8 of 8,
`the_parts_that_run_as_root_and_the_scans_they_make` 5 of 5,
`linux_file_and_disk_calls` 3 of 3,
`the_programs_a_machine_start_runs_and_the_dataset_it_reads` 2 of 2,
`the_link_between_a_worktree_and_its_git_registration` 2 of 2,
`the_doctor_report_of_your_setup` 3 of 4,
`extra_working_folders_for_one_project` 2 of 9,
`the_background_commit_helper` 2 of 6,
`waits_logs_names_and_checksums_used_everywhere` 3 of 13,
`a_hidden_copy_of_git_data_for_preparing_commits` 1 of 3,
`rules_about_what_a_command_may_do` 1 of 4,
and the three entries `relaying_what_git_writes_while_a_typed_command_runs`,
`the_fixtures_and_controls_a_test_of_the_built_program_uses` and `the_real_git_and_the_stand_ins_a_control_starts`,
1 of 1 each.

## Every folder whose shelf differs from the map of 2026-11-07

One folder moves between the shelves the map gives:

- `checking_that_your_setup_works` stood as its own entry in the map.
  It is now a child of `the_doctor_report_of_your_setup`,
  because doctor grew two report folders after 2026-11-07
  (`the_doctor_report_of_the_zfs_route`,
  23 files,
  `the_doctor_report_of_sanoid_coverage`,
  8,
  and `the_facts_of_this_machine_the_zfs_route_report_reads`,
  23,
  which this resume placed),
  and four folders that print one report belong under one shelf.

Five folders go into a shelf that already exists,
and one gets a shelf of one folder of its own;
every one of them is in a shelf its job fits:

- `repairs_the_service_runs_for_a_new_worktree` goes to `the_background_commit_helper`:
  the 11 files are `package_repair_prewarm*`,
  `package_repair_relink*` and `package_repair_cargo_hand_over`,
  the package repair the add hands to the commit service,
  which that shelf's own sentence now names.
- `the_references_kept_for_unlanded_commits` goes to `a_hidden_copy_of_git_data_for_preparing_commits`:
  the 10 files keep a commit reachable until it lands,
  which is the same work as keeping the hidden second Git folder's commits.
- `relaying_what_git_writes_while_a_typed_command_runs` gets an entry of one folder.
  Its job is not `running_the_real_git_program`'s:
  it runs Git with its error stream on a terminal and relays the bytes,
  which that group's sentence does not say,
  and no other shelf's sentence holds it either.
  Measured,
  no shelf uses the relay folder,
  and its five uses reach four program shelves and one lifted library's folder,
  so a group folder for it would add a level that the owner's answer does not ask for.
  The arithmetic would allow joining `running_the_real_git_program`,
  which costs no loop:
  the session may put it there instead.
- `checking_the_repository_link` goes to `rules_about_what_a_command_may_do`:
  whether the repository path is a usable link right now is a rule about where a command may run.
  Measured,
  three shelves use it in one use each,
  among them the first stop of every command and the checks a commit runs.
- `the_snapshots_a_removal_takes_before_it_goes` and `the_trash_a_worktree_removal_sets_aside`
  go to `extra_working_folders_for_one_project`:
  both are what a worktree removal does on its way out.
  Measured,
  the snapshots folder and the removal folder use each other,
  one use each way,
  and the trash folder uses `copying_ignored_files_into_a_stage` and `making_a_worktree_quickly`,
  one use each,
  so a shelf of the two would lift those uses to a new pair of shelves,
  while the removal that runs them stands in the same shelf.
- `the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record` goes to
  `removing_a_worktree_clone_and_settling_what_it_leaves`:
  its nine files are the two words this wrapper's own grammar reads,
  `cancel-worktree-removal` and `settle-worktree-clone-record`,
  with the answer each prints,
  which are the way into the cancelling and settling folders that shelf holds.
- `the_facts_of_this_machine_the_zfs_route_report_reads` goes to `the_doctor_report_of_your_setup`:
  its 23 files gather the facts the ZFS route's doctor section prints,
  which is a report that shelf prints.

Two of the five folders a decided row names are a test's,
and each gets an entry of one folder,
because the plan keeps the program's tests' folders with the program and names no group for them:

- `the_fixtures_and_controls_a_test_of_the_built_program_uses`:
  69 files,
  the built program's own test target,
  its hang guard,
  fault injections and stand-ins for the user manager.
- `the_real_git_and_the_stand_ins_a_control_starts`:
  14 files,
  the Git half of the old `testing/` folder.

Measured,
neither of the two is used by any shelf and neither uses one,
so a group around them would hold two folders no other shelf reaches.

## The folded crate names

The four names `safe-file-saving`,
`linux-file-and-disk-calls`,
`text-time-and-log-line-formats` and `talking-to-the-systemd-user-manager` fold into the program,
so no folder is named for any of them and each of their folders is written once,
where its row sends it:

- `safe-file-saving/saving_files_so_a_crash_leaves_no_half_file` goes to
  `waits_logs_names_and_checksums_used_everywhere`,
  which holds the other small things every entry uses.
- `text-time-and-log-line-formats/lines_printed_for_the_person` and
  `text-time-and-log-line-formats/text_time_and_records_written_like_javascript` go to the same shelf,
  which already holds the program's log lines and waits.
- `talking-to-the-systemd-user-manager/talking_to_the_systemd_user_manager` goes to `the_background_commit_helper`,
  the shelf that owns the unit it asks for.
- `linux-file-and-disk-calls`'s three folders form a shelf of their own,
  `linux_file_and_disk_calls`,
  because every Linux call the program makes on files,
  folders and disks belongs together and sits at the bottom.

Two folders stand at an older reading of their place today,
and each is written once where its row sends it:
`saving_files_so_a_crash_leaves_no_half_file/` stands under `src/native/safe_file_saving/`,
put there by the round that moved the `policy/` folder,
and `the_dataset_the_checkout_sits_on/` stands directly under `src/native/`,
because it was the first folder the folder-moving tool moved,
while its row sends it to `the_programs_a_machine_start_runs_and_the_dataset_it_reads`.
The tool that moves folders regroups both.

Measured,
`talking-to-the-systemd-user-manager`'s one folder uses
`parallel-work-within-a-budget/running_independent_jobs_side_by_side`
and four program shelves use it in one use each.

## The new names, for the veto

Nine shelf names and nine library spellings did not exist before this round.

The shelf names,
each with the sentence the record gives it:

- `linux_file_and_disk_calls`:
  the Linux calls the program makes on files,
  folders and disks.
- `the_doctor_report_of_your_setup`:
  what the doctor command prints about this machine and this checkout.
- `making_and_mounting_a_worktree_clone`:
  makes a worktree as a ZFS clone,
  mounts and unmounts its folder,
  and keeps the records and receipts of that route.
- `removing_a_worktree_clone_and_settling_what_it_leaves`:
  proves a removal safe,
  destroys the snapshots it verified,
  finishes or cancels a removal that stopped,
  and settles its records.
- `the_parts_that_run_as_root_and_the_scans_they_make`:
  the parts of the program that run as the machine's administrator (root) for the clone route,
  the start probe and the kernel gate they begin with,
  and the scans of this machine's mounts and other namespaces they make.
  This name replaced `the_root_run_handlers_and_the_scans_they_make`,
  whose word "handlers" a person who knows only `git commit` and `git push` may not know.
- `the_programs_a_machine_start_runs_and_the_dataset_it_reads`:
  the programs a machine's start and shutdown run to reconnect worktree clones,
  and the dataset the checkout sits on,
  read before a clone is attached.
  This name replaced `the_boot_units_and_the_underlay_they_read`,
  whose "boot unit" and "underlay" were the two terms.
- `the_link_between_a_worktree_and_its_git_registration`:
  the pointer a prune reads,
  and the report of a link that broke.
- the entries `relaying_what_git_writes_while_a_typed_command_runs`,
  `the_fixtures_and_controls_a_test_of_the_built_program_uses` and `the_real_git_and_the_stand_ins_a_control_starts`,
  each of which keeps its one folder's own name.

The library spellings,
which are the crate names with each hyphen written as an underscore,
because a crate name with hyphens is no folder name of a Rust module tree:

- `dependent_version_bump_check`,
  `fix_packages_after_copying_a_folder`,
  `parallel_work_within_a_budget`,
  `starting_and_watching_programs`,
  and `disposable_test_folders`,
  which holds the folder of the test helpers that name no Git today,
  in a decided row.
- The four folded names,
  `safe_file_saving`,
  `linux_file_and_disk_calls`,
  `text_time_and_log_line_formats` and `talking_to_the_systemd_user_manager`,
  are spelled in the record too,
  though only `linux_file_and_disk_calls` becomes a folder:
  the other three become no folder at all,
  because their folders stand on shelves of the program.

## The uses between the shelves

`python3` runs `package/git-policy/cli/doc/the-shelves-2026-12-07-the-scripts.txt`
from the worktree root in a capped scope.

- 993 uses between two folders of two different shelves.
  147 more uses stay inside one shelf and are not counted here.
- 306 directions between shelves have at least one use behind them.
- 93 of the reads a program folder makes leave the program for a lifted library,
  which is the count the plan's round 5 closes.
- 70 pairs of shelves use each other.

The whole list of the 70 pairs,
with the folder pairs behind each direction,
and each shelf's own count of the shelves and the uses it sends and receives,
is `the-shelves-2026-12-07-the-uses-between-the-shelves.txt`,
which is that script's own output.

## The fewest uses that would have to go

33 shelves send or receive a use to another shelf,
and 31 of them form one set that reaches each other.
Two shelves stand outside that set,
and neither sends nor receives a use to or from any shelf:
`the_fixtures_and_controls_a_test_of_the_built_program_uses` and `the_real_git_and_the_stand_ins_a_control_starts`.

The fewest uses that have to go is **133**.

It is exact,
not an estimate:
the answer is the optimum of a linear ordering program,
one binary for each ordered pair of shelves,
solved by `scipy.optimize.milp` at a zero gap.
A lost direction costs 1,000 for each folder use behind it and 1 more,
so the uses are minimized first and two orders losing the same uses are told apart by losing fewer directions.
The 133 uses sit behind 76 of the 306 directions,
one use in 133 different folder pairs,
so a count of directions alone would answer 76 and would weight a direction of 7 uses the same as one of 1.

The order the answer puts the 31 shelves in,
from the bottom.
It is a measurement and not a decided order:
no order of the shelves is decided while 31 of them reach each other,
and the file says so in its own `note`.

1.  `the_commit_command`
2.  `the_doctor_report_of_your_setup`
3.  `removing_a_worktree_clone_and_settling_what_it_leaves`
4.  `what_happens_when_you_type_a_command`
5.  `the_link_between_a_worktree_and_its_git_registration`
6.  `the_parts_that_run_as_root_and_the_scans_they_make`
7.  `making_and_mounting_a_worktree_clone`
8.  `the_background_commit_helper`
9.  `extra_working_folders_for_one_project`
10. `asking_the_commit_service_to_save_a_commit`
11. `converting_the_main_checkout`
12. `merging_without_touching_your_files`
13. `pushing_after_a_commit_and_pushing_by_hand`
14. `running_every_check_in_order`
15. `reading_what_a_commit_would_save`
16. `your_settings_for_this_wrapper`
17. `saving_copies_of_what_a_command_would_throw_away`
18. `a_hidden_copy_of_git_data_for_preparing_commits`
19. `combining_two_versions_of_the_same_file`
20. `names_kept_from_the_earlier_release`
21. `rules_about_what_a_command_may_do`
22. `uploading_large_files`
23. `running_git_push_until_it_ends_or_stalls`
24. `waiting_your_turn_to_change_git_files`
25. `what_the_wrapper_and_the_commit_helper_say_to_each_other`
26. `reviewing_landed_commits_against_standards`
27. `running_the_real_git_program`
28. `understanding_the_git_command_you_typed`
29. `linux_file_and_disk_calls`
30. `reading_what_git_saved_on_disk`
31. `waits_logs_names_and_checksums_used_everywhere`

The order is one of many that cost 133;
the count is the claim,
and the order is what the script printed.
That this order reads downward across the program is not a claim this page makes:
`the_commit_command` stands at the bottom because the order is cheapest that way,
since it uses 18 of the other 30 shelves in 47 folder uses and 8 of them use it back in 10.
A later round that wants an order that reads the way the program reads has to put its own weights in,
and the script beside this page is what it edits.

## What stands against the answer

The folder loop a read-only round measured on 2026-12-07 holds 83 of the 109 program folders,
and its own section "The finding that decides this round:
the folder loop" is where that count stands.
That page is under `package/git-policy/cli/doc/`,
its name being `the-folder-loop-that-split-round-9-must-break-and-the-missing-group-level-measured-2026-12-07.md`.
No grouping of folders can lower a loop that runs through the code.
What this record can do is what it did:
put every folder under the shelf its job fits,
and pay for the uses that a loop makes unavoidable with the count above.
The 133 uses sit in 133 different pairs of folders,
and a pair whose two folders share no file loop is ended by a placement row;
a pair whose files do share a loop is ended by a change of code.
The measurement says which pair costs what,
in the script's own output,
and that output is the untangling's work list.

## What this page does not prove

- No Rust file was read to place a folder.
  A shelf's fit rests on the placement data's one-sentence purpose for the folder,
  the purpose of a decided row,
  and the files the row sources put in it,
  which the record's `why` names.
- The count of 133 rests on `target_folder_uses`,
  a rescan's reading of the tree at `aba76005c3`.
  A use the rescan does not see (a `self::` path,
  a macro-generated path,
  a trait implementation,
  a sidecar) is missing from it,
  and the scan says so of itself.
- Five target folders of a decided row have no use in that reading at all,
  so their place rests on what their files do and on the shelf sentences,
  not on an edge of the graph.
