# The shelves the target folders stand under, and the uses between them

Measured 2026-12-07T23:03:08-05:00,
unapproved and non-final,
on `27f49c04be`,
the commit that wrote `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`.
The owner declares completion and the owner's veto stands open.
Every count below was taken again on `8d9480cdb2`,
after both merges of `origin/main` this round made,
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

The first script in `package/git-policy/cli/doc/the-shelves-2026-12-08-the-scripts.txt`
counts the three row sources of the planning data
(`after_the_reformat.placements`,
`.folder_placement` and `.new_target_folders`):

- 1,581 rows under `placements`,
  naming 123 target folders,
  and no row places a file at a crate's root.
- 60 source folders under `folder_placement`,
  whose rows name the same 123 target folders.
- 32 entries under `new_target_folders`,
  all of them among those 123.
- 122 target folders appear as a key or a value of `target_folder_uses`;
  the one the uses never name is `cli/the_dataset_the_checkout_sits_on`,
  whose two files nothing uses and which uses nothing.
- Of the 123,
  110 are program folders and 13 are library folders of the eight library crates.

The record holds one row for each of the 123.

## What the map of 2026-11-07 covers, counted

The second script in that file counts `after_adopted_crates.program_groups.groups`:

- 78 folders,
  all of them still named by the placement data.
- The map names 78 of the 110 program folders;
  32 are new since 2026-11-07,
  and all 32 are the ZFS route's folders plus `checking_the_repository_link`,
  `the_references_kept_for_unlanded_commits`,
  `relaying_what_git_writes_while_a_typed_command_runs` and `repairs_the_service_runs_for_a_new_worktree`.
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
  The record keeps nine of them as entries,
  under the folders' own names,
  and puts `checking_that_your_setup_works` under the doctor shelf;
  the entry `relaying_what_git_writes_while_a_typed_command_runs` is new,
  so the record still holds 10.

## The shelves the record makes

33 shelves:
23 groups of two or more folders and 10 entries of one folder.
The 117 program folders after the move stand in the 23 groups and the 10 entries.
13 of the 33 shelves hold at least one folder the map of 2026-11-07 does not name,
and this is what each of them takes:
`making_and_mounting_a_worktree_clone` 8 of 8,
`removing_a_worktree_clone_and_settling_what_it_leaves` 7 of 7,
`the_root_run_handlers_and_the_scans_they_make` 5 of 5,
`linux_file_and_disk_calls` 3 of 3,
`the_boot_units_and_the_underlay_they_read` 2 of 2,
`the_link_between_a_worktree_and_its_git_registration` 2 of 2,
`extra_working_folders_for_one_project` 2 of 9,
`the_background_commit_helper` 2 of 6,
`the_doctor_report_of_your_setup` 2 of 3,
`waits_logs_names_and_checksums_used_everywhere` 3 of 13,
`a_hidden_copy_of_git_data_for_preparing_commits` 1 of 3,
`rules_about_what_a_command_may_do` 1 of 4,
and the entry `relaying_what_git_writes_while_a_typed_command_runs`,
1 of 1.

## Every folder whose shelf differs from the map of 2026-11-07

One folder moves between shelves:

- `checking_that_your_setup_works` stood as its own entry in the map.
  It is now a child of `the_doctor_report_of_your_setup`,
  because doctor grew two report folders after 2026-11-07
  (`the_doctor_report_of_the_zfs_route`,
  23 files,
  and `the_doctor_report_of_sanoid_coverage`,
  8),
  and three folders that print one report belong under one shelf.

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
  nothing uses the relay folder,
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

The four folded crate names put their folders on shelves of the program.
Until the fold,
each of them still stands under the folder named for its crate,
which is what the mover of a source
folder reads and what another round already wrote into `src/native` (`safe_file_saving/` holds
`saving_files_so_a_crash_leaves_no_half_file/` on `d451a78a36`);
the fold moves the folder into the shelf its row names,
and the record's `until_the_fold` keeps both places.
Where each folded folder goes:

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

Each of those four had to be measured rather than read:
`talking-to-the-systemd-user-manager`'s one folder uses
`parallel-work-within-a-budget/running_independent_jobs_side_by_side` and is used by five program folders,
and neither use closes a loop with the shelf chosen for it,
which the measurement below confirms:
no shelf pair in the answer names it.

## The new names, for the veto

Eight shelf names and nine library spellings did not exist before this round.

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
- `the_root_run_handlers_and_the_scans_they_make`:
  the modes that run as root for the clone route,
  the start probe and the kernel gate before them,
  and their scans.
- `the_boot_units_and_the_underlay_they_read`:
  the boot and shutdown units,
  and the underlay entry a boot reads before it attaches a clone.
- `the_link_between_a_worktree_and_its_git_registration`:
  the pointer a prune reads,
  and the report of a link that broke.
- `relaying_what_git_writes_while_a_typed_command_runs`,
  an entry of one folder,
  which keeps the folder's own name:
  the pseudo-terminal relay of a typed network command's error stream.

The library spellings,
which are the crate names with each hyphen written as an underscore,
because a crate name with hyphens is no folder name of a Rust module tree:

- `dependent_version_bump_check`,
  `fix_packages_after_copying_a_folder`,
  `parallel_work_within_a_budget`,
  `starting_and_watching_programs`,
  and `disposable_test_folders`,
  which holds no target folder of the placement data today.
- The four folded names,
  `safe_file_saving`,
  `linux_file_and_disk_calls`,
  `text_time_and_log_line_formats` and `talking_to_the_systemd_user_manager`,
  are spelled in the record too,
  though only `linux_file_and_disk_calls` becomes a folder:
  the other three become no folder at all,
  because their folders join shelves of the program.

## The uses between the shelves

`python3` runs `package/git-policy/cli/doc/the-shelves-2026-12-08-the-uses.py` from the worktree root in a capped scope.

- 993 uses between two folders of two different shelves.
  147 more uses stay inside one shelf and are not counted here.
- 306 directions between shelves have at least one use behind them.
- 93 of the reads a program folder makes leave the program for a lifted library,
  which is the count the plan's round 5 closes.
- 70 pairs of shelves use each other.

The whole list of the 70 pairs,
with the folder pairs behind each direction,
is `the-shelves-2026-12-08-the-uses.txt`,
which is that script's own output.
The uses each of the folders this page names one by one makes,
and the shelves that reach each of them,
are the third script in `package/git-policy/cli/doc/the-shelves-2026-12-08-the-scripts.txt`.

## The fewest uses that would have to go

All 33 shelves have at least one use to or from another shelf,
and 31 of them form one set that reaches each other.
The two that stand outside it are `relaying_what_git_writes_while_a_typed_command_runs`,
which five shelves use and which uses six,
and `the_boot_units_and_the_underlay_they_read`,
whose two folders are used by nobody and use only their own shelf
and the root modes.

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
from the bottom,
which a later round writes as the shelves' own order:

1.  `the_commit_command`
2.  `the_doctor_report_of_your_setup`
3.  `removing_a_worktree_clone_and_settling_what_it_leaves`
4.  `what_happens_when_you_type_a_command`
5.  `the_link_between_a_worktree_and_its_git_registration`
6.  `the_root_run_handlers_and_the_scans_they_make`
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
since it uses 18 of the other 30 shelves in 47 folder uses and only 8 of them use it back in 10.
A later round that wants an order that reads the way the program reads has to put its own weights in,
and the script it edits is kept beside this page for that.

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
  A shelf's fit rests on the placement data's one-sentence purpose for the folder
  and on the files the placement data puts in it,
  which are named in the record's `why`.
- The count of 133 rests on `target_folder_uses`,
  which is a rescan's reading of the tree at `aba76005c3`.
  A use the rescan does not see (a `self::` path,
  a macro-generated path,
  a trait implementation,
  a sidecar) is missing from it,
  and the scan says so of itself.
- The order above was not chosen to be readable;
  only its count was asked for.
