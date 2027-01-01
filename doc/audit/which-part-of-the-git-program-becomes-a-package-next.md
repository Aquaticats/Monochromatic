# Which part of the Git program becomes a package next

**Written by Claude**.
Unapproved and non-final.
Decided by none.
No owner acceptance,
edit or rejection yet.
Read on 2027-01-01 at commit `aeb664d7d77dc32f5dfbde82cd5d69a78f311c70`
and measured on rented machines between `2027-01-01T03:26:17-05:00` and `2027-01-01T03:45:00-05:00`.
No package code changed in this task.

## What the 2026-12 pages said, checked today

- `package/git-policy/cli/Cargo.toml:142-184` lists the path dependencies taken out of the program before this page.
- `package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json` names the lifted libraries:
  `disposable-test-folders`,
  `parallel-work-within-a-budget`,
  `dependent-version-bump-check`,
  `starting-and-watching-programs` and `fix-packages-after-copying-a-folder`.
- The 2026-12 documents gave counts from their own trees.
  On this tree,
  `package/git-policy/cli/src` has 274 folders holding `.rs` files.
  238 of them carry a `uses/` folder with links,
  and 36 carry none,
  for example `the_programs_a_machine_start_runs_and_the_dataset_it_reads`
  and many folders under `waits_logs_names_and_checksums_used_everywhere`.
  The `uses/` links therefore undercount uses in those 36 folders;
  the wrong-way figures in this page add a textual scan of `crate::<top>::` paths in non-comment code lines,
  counted as call places,
  and say which source they come from.
  A `git_policy_cli::` scan was not needed because no library module of the
  crate is named that way in its own library target.

## How the measurements were taken

- Rented machine:
  `mvm --backend auto run-commit --commit aeb664d7d77 --name pk-... --as-normal-user --vcpus 16`.
  Toolchain:
  `cargo 1.103.0-nightly (02e765c49 2026-12-25)`,
  `rustc 1.103.0-nightly (6537fe452 2026-12-31)`.
  A second rented run measured the clean phase breakdown on a fresh target
  folder because the phase run in the first machine reused the incremental cache written by the timed build.
- Program build:
  `cargo build --locked --bin monochromatic-git-policy-cli --timings`,
  twice on unchanged sources,
  the package cleaned with `cargo clean --package monochromatic-git-policy-cli`
  and its `incremental/monochromatic_git_policy_cli-*` folder removed before the second run.
  Library test build:
  `cargo test --locked --lib --no-run --timings`,
  twice the same way.
  The unit duration and its `frontend` and `codegen` sections come from the
  `UNIT_DATA` array of the `cargo build --timings` HTML file.
  For the test library target Cargo gave no `sections`,
  so its phase split comes from `rustc -Z time-passes -Z time-passes-format=json` on a clean target folder.
- `-Z print-mono-items` counted generated functions by the first module path segment,
  with `other_or_dependency` for dependency paths,
  in the clean phase runs of both targets.
  `-Z self-profile` is supported by this nightly and was run on a clean library test build;
  it took 200.26 s and wrote an 8,256,279,719-byte `mm_profdata` file;
  the machine has no `summarize` tool,
  so its data was not summarized.
  The phase bucket and the shares in this section are the measured inputs;
  per-folder seconds are a derived estimate and not a separate timer per folder.

### Measured crate times and spread

- Program library unit:
  run one 47.84 s,
  run two 45.15 s
  (frontend 36.79 s and 33.72 s,
  codegen 11.05 s and 11.43 s).
  Program binary unit:
  0.74 s and 0.75 s.
  Total build wall time with dependencies:
  73.94 s and 46.08 s.
- Library test unit:
  run one 133.44 s,
  run two 135.68 s.
  Total build wall time with dependencies:
  157.26 s and 135.87 s.
  The second run of the same unchanged input was 1.7 percent shorter than the first,
  while the program library unit differed by 5.6 percent.
- Clean phase run on the second machine:
  program library total 39.57 s,
  library test total 118.50 s.
  The program and test totals are lower than the first machine's units,
  so the ranking uses the first machine's unit durations scaled by the clean-run phase fractions;
  the phase fractions are:
  program library source-weighted passes 21.73 s (54.9 percent) and function-weighted passes 17.84 s (45.1 percent);
  library test source-weighted passes 37.76 s (31.9 percent) and function-weighted passes 80.74 s (68.1 percent).
  Function-weighted passes are `monomorphization_collector_graph_walk`,
  `codegen_crate`,
  `partition_and_assert_distinct_symbols` and `compile_first_CGU_batch`.
  The remaining passes are source-weighted.
  Source-weighted passes are scaled by source-line share;
  function-weighted passes by generated-function share.
  `codegen_to_LLVM_IR` and `LLVM_passes` are nested inside `codegen_crate`
  and were not added again.

## Share of source lines and generated functions per top folder

Each line gives release code lines and their share of 411,321 release lines,
test code lines and their share of 1,010,237 lines compiled in the library test build,
program generated functions and their share of 16,229 own items,
and library test generated functions and their share of 62,141 own items.
`the_fixtures_and_controls_a_test_of_the_built_program_uses` holds 185,220 test code lines,
but it is the separate `native_binary` target (`Cargo.toml:104-107`) and neither measured build compiled it,
so its share there is zero and it is left out of the test-line denominator.
`reading_what_a_commit_would_save/scanning_those_bytes_for_forbidden_strings/candidate_consumer_tests.rs`
is the separate `native_candidates` target (`Cargo.toml:109-111`) and its lines
are also outside the numerator and denominator.

- `extra_working_folders_for_one_project`:
  release 63,560 (15.5%),
  test 93,833 (15.6%),
  program mono 2,203 (13.6%),
  test mono 8,396 (13.5%).
- `the_background_commit_helper`:
  release 48,423 (11.8%),
  test 76,368 (12.4%),
  program mono 1,888 (11.6%),
  test mono 7,999 (12.9%).
- `removing_a_worktree_clone_and_settling_what_it_leaves`:
  release 41,050 (10.0%),
  test 67,505 (10.7%),
  program mono 1,380 (8.5%),
  test mono 5,736 (9.2%).
- `making_and_mounting_a_worktree_clone`:
  release 30,845 (7.5%),
  test 28,430 (5.9%),
  program mono 1,130 (7.0%),
  test mono 3,568 (5.7%).
- `the_parts_that_run_as_root_and_the_scans_they_make`:
  release 24,275 (5.9%),
  test 25,028 (4.9%),
  program mono 830 (5.1%),
  test mono 3,016 (4.9%).
- `merging_without_touching_your_files`:
  release 20,373 (5.0%),
  test 17,372 (3.7%),
  program mono 889 (5.5%),
  test mono 1,896 (3.1%).
- `what_happens_when_you_type_a_command`:
  release 14,790 (3.6%),
  test 21,921 (3.6%),
  program mono 443 (2.7%),
  test mono 1,740 (2.8%).
- `running_the_real_git_program`:
  release 13,083 (3.2%),
  test 23,528 (3.6%),
  program mono 635 (3.9%),
  test mono 2,479 (4.0%).
- `running_every_check_in_order`:
  release 13,897 (3.4%),
  test 19,136 (3.3%),
  program mono 524 (3.2%),
  test mono 1,933 (3.1%).
- `waits_logs_names_and_checksums_used_everywhere`:
  release 13,068 (3.2%),
  test 18,104 (3.1%),
  program mono 833 (5.1%),
  test mono 2,673 (4.3%).
- `pushing_after_a_commit_and_pushing_by_hand`:
  release 11,958 (2.9%),
  test 18,185 (3.0%),
  program mono 519 (3.2%),
  test mono 1,855 (3.0%).
- `the_doctor_report_of_your_setup`:
  release 12,187 (3.0%),
  test 16,265 (2.8%),
  program mono 380 (2.3%),
  test mono 1,968 (3.2%).
- `the_commit_command`:
  release 11,281 (2.7%),
  test 14,991 (2.6%),
  program mono 351 (2.2%),
  test mono 1,453 (2.3%).
- `waiting_your_turn_to_change_git_files`:
  release 7,311 (1.8%),
  test 13,346 (2.0%),
  program mono 414 (2.6%),
  test mono 2,030 (3.3%).
- `converting_the_main_checkout`:
  release 8,410 (2.0%),
  test 12,151 (2.0%),
  program mono 348 (2.1%),
  test mono 1,303 (2.1%).
- `asking_the_commit_service_to_save_a_commit`:
  release 7,171 (1.7%),
  test 12,638 (2.0%),
  program mono 284 (1.7%),
  test mono 1,155 (1.9%).
- `a_hidden_copy_of_git_data_for_preparing_commits`:
  release 9,046 (2.2%),
  test 10,568 (1.9%),
  program mono 414 (2.6%),
  test mono 1,245 (2.0%).
- `checking_the_source_tree_against_the_rules`:
  release 0 (0.0%),
  test 19,609 (1.9%),
  program mono 0 (0.0%),
  test mono 1,499 (2.4%).
- `reading_what_git_saved_on_disk`:
  release 8,618 (2.1%),
  test 9,361 (1.8%),
  program mono 405 (2.5%),
  test mono 1,132 (1.8%).
- `what_the_wrapper_and_the_commit_helper_say_to_each_other`:
  release 6,875 (1.7%),
  test 9,229 (1.6%),
  program mono 406 (2.5%),
  test mono 1,390 (2.2%).
- `reading_what_a_commit_would_save`:
  release 5,562 (1.4%),
  test 9,654 (1.5%),
  program mono 233 (1.4%),
  test mono 905 (1.5%).
- `understanding_the_git_command_you_typed`:
  release 5,116 (1.2%),
  test 8,008 (1.3%),
  program mono 156 (1.0%),
  test mono 787 (1.3%).
- `combining_two_versions_of_the_same_file`:
  release 6,437 (1.6%),
  test 6,569 (1.3%),
  program mono 291 (1.8%),
  test mono 857 (1.4%).
- `rules_about_what_a_command_may_do`:
  release 4,596 (1.1%),
  test 6,613 (1.1%),
  program mono 203 (1.3%),
  test mono 714 (1.1%).
- `uploading_large_files`:
  release 4,194 (1.0%),
  test 6,378 (1.0%),
  program mono 211 (1.3%),
  test mono 653 (1.1%).
- `linux_file_and_disk_calls`:
  release 3,899 (0.9%),
  test 4,328 (0.8%),
  program mono 189 (1.2%),
  test mono 548 (0.9%).
- `saving_copies_of_what_a_command_would_throw_away`:
  release 3,250 (0.8%),
  test 4,299 (0.7%),
  program mono 135 (0.8%),
  test mono 481 (0.8%).
- `the_real_git_and_the_stand_ins_a_control_starts`:
  release 0 (0.0%),
  test 7,314 (0.7%),
  program mono 0 (0.0%),
  test mono 555 (0.9%).
- `your_settings_for_this_wrapper`:
  release 2,306 (0.6%),
  test 3,928 (0.6%),
  program mono 80 (0.5%),
  test mono 386 (0.6%).
- `the_programs_a_machine_start_runs_and_the_dataset_it_reads`:
  release 2,034 (0.5%),
  test 3,341 (0.5%),
  program mono 107 (0.7%),
  test mono 447 (0.7%).
- `reviewing_landed_commits_against_standards`:
  release 1,763 (0.4%),
  test 3,309 (0.5%),
  program mono 86 (0.5%),
  test mono 466 (0.7%).
- `names_kept_from_the_earlier_release`:
  release 2,169 (0.5%),
  test 2,756 (0.5%),
  program mono 97 (0.6%),
  test mono 317 (0.5%).
- `relaying_what_git_writes_while_a_typed_command_runs`:
  release 1,269 (0.3%),
  test 1,782 (0.3%),
  program mono 45 (0.3%),
  test mono 218 (0.4%).
- `what_a_landed_commit_owes_the_index`:
  release 1,302 (0.3%),
  test 841 (0.2%),
  program mono 77 (0.5%),
  test mono 148 (0.2%).
- `the_link_between_a_worktree_and_its_git_registration`:
  release 939 (0.2%),
  test 926 (0.2%),
  program mono 28 (0.2%),
  test mono 83 (0.1%).
- `starting_our_own_push_and_clearing_the_locks_before_it`:
  release 235 (0.1%),
  test 1,514 (0.2%),
  program mono 15 (0.1%),
  test mono 110 (0.2%).
- `the_fields_of_a_commit_kept_off_its_branch`:
  release 23 (0.0%),
  test 0 (0.0%),
  program mono 0 (0.0%),
  test mono 0 (0.0%).
- `whether_a_settlement_may_clear_a_reference_lock`:
  release 6 (0.0%),
  test 0 (0.0%),
  program mono 0 (0.0%),
  test mono 0 (0.0%).
- `the_fixtures_and_controls_a_test_of_the_built_program_uses`:
  release 0 (0.0%),
  test 185,220 (separate target,
  0.0%),
  program mono 0 (0.0%),
  test mono 0 (0.0%).

## The ranking by measured compile time saved

Each line gives the measured program library saving plus the measured library test saving,
the library test saving applied to the 110 s figure in the task,
and the wrong-way call places as release/test counts defined in the next section.
Describing a part as a package means its measured share of the crate's
compile time moves out of the program crate's rustc run.
The top two keep their order after subtracting the about-to-go target folders:
`extra_working_folders_for_one_project` loses 3.84 s of `copying_ignored_files_into_a_stage` to 22.06 s and
`the_background_commit_helper` loses 1.77 s of `repairs_the_service_runs_for_a_new_worktree` to 20.70 s.

1.  `extra_working_folders_for_one_project`:
    25.9 s (6.8 program,
    19.1 test),
    15.6 s of 110 s,
    wrong way 2040/1969.
2.  `the_background_commit_helper`:
    22.5 s (5.4 program,
    17.1 test),
    14.0 s of 110 s,
    wrong way 2199/2332.
3.  `removing_a_worktree_clone_and_settling_what_it_leaves`:
    17.4 s (4.3 program,
    13.1 test),
    10.7 s of 110 s,
    wrong way 709/707.
4.  `making_and_mounting_a_worktree_clone`:
    11.2 s (3.4 program,
    7.8 test),
    6.4 s of 110 s,
    wrong way 262/191.
5.  `the_parts_that_run_as_root_and_the_scans_they_make`:
    9.1 s (2.6 program,
    6.5 test),
    5.3 s of 110 s,
    wrong way 321/278.
6.  `waits_logs_names_and_checksums_used_everywhere`:
    7.2 s (1.9 program,
    5.3 test),
    4.3 s of 110 s,
    wrong way 6/140.
7.  `running_the_real_git_program`:
    6.8 s (1.6 program,
    5.2 test),
    4.3 s of 110 s,
    wrong way 291/362.
8.  `merging_without_touching_your_files`:
    6.8 s (2.4 program,
    4.4 test),
    3.6 s of 110 s,
    wrong way 703/361.
9.  `running_every_check_in_order`:
    5.8 s (1.5 program,
    4.3 test),
    3.5 s of 110 s,
    wrong way 492/345.
10. `what_happens_when_you_type_a_command`:
    5.6 s (1.5 program,
    4.1 test),
    3.4 s of 110 s,
    wrong way 1015/722.
11. `pushing_after_a_commit_and_pushing_by_hand`:
    5.4 s (1.4 program,
    4.0 test),
    3.3 s of 110 s,
    wrong way 368/343.
12. `the_doctor_report_of_your_setup`:
    5.4 s (1.2 program,
    4.1 test),
    3.4 s of 110 s,
    wrong way 211/233.
13. `waiting_your_turn_to_change_git_files`:
    4.9 s (1.0 program,
    3.9 test),
    3.2 s of 110 s,
    wrong way 182/197.
14. `the_commit_command`:
    4.4 s (1.2 program,
    3.3 test),
    2.7 s of 110 s,
    wrong way 628/316.
15. `converting_the_main_checkout`:
    3.8 s (1.0 program,
    2.8 test),
    2.3 s of 110 s,
    wrong way 110/116.
16. `a_hidden_copy_of_git_data_for_preparing_commits`:
    3.8 s (1.1 program,
    2.7 test),
    2.2 s of 110 s,
    wrong way 338/224.
17. `what_the_wrapper_and_the_commit_helper_say_to_each_other`:
    3.7 s (1.0 program,
    2.7 test),
    2.2 s of 110 s,
    wrong way 144/140.
18. `reading_what_git_saved_on_disk`:
    3.5 s (1.1 program,
    2.4 test),
    2.0 s of 110 s,
    wrong way 60/113.
19. `asking_the_commit_service_to_save_a_commit`:
    3.4 s (0.8 program,
    2.5 test),
    2.1 s of 110 s,
    wrong way 378/456.
20. `checking_the_source_tree_against_the_rules`:
    3.0 s (0.0 program,
    3.0 test),
    2.5 s of 110 s,
    wrong way 0/98.
21. `reading_what_a_commit_would_save`:
    2.6 s (0.6 program,
    2.0 test),
    1.6 s of 110 s,
    wrong way 119/155.
22. `combining_two_versions_of_the_same_file`:
    2.6 s (0.8 program,
    1.8 test),
    1.5 s of 110 s,
    wrong way 137/79.
23. `understanding_the_git_command_you_typed`:
    2.2 s (0.5 program,
    1.7 test),
    1.4 s of 110 s,
    wrong way 1/35.
24. `rules_about_what_a_command_may_do`:
    2.1 s (0.5 program,
    1.5 test),
    1.3 s of 110 s,
    wrong way 81/69.
25. `uploading_large_files`:
    1.9 s (0.5 program,
    1.4 test),
    1.2 s of 110 s,
    wrong way 93/77.
26. `linux_file_and_disk_calls`:
    1.6 s (0.5 program,
    1.2 test),
    0.9 s of 110 s,
    wrong way 13/41.
27. `saving_copies_of_what_a_command_would_throw_away`:
    1.4 s (0.4 program,
    1.0 test),
    0.8 s of 110 s,
    wrong way 82/59.
28. `the_programs_a_machine_start_runs_and_the_dataset_it_reads`:
    1.2 s (0.3 program,
    0.9 test),
    0.7 s of 110 s,
    wrong way 0/31.
29. `the_real_git_and_the_stand_ins_a_control_starts`:
    1.1 s (0.0 program,
    1.1 test),
    0.9 s of 110 s,
    wrong way 0/52.
30. `reviewing_landed_commits_against_standards`:
    1.1 s (0.2 program,
    0.9 test),
    0.7 s of 110 s,
    wrong way 13/28.
31. `your_settings_for_this_wrapper`:
    1.1 s (0.2 program,
    0.8 test),
    0.7 s of 110 s,
    wrong way 19/45.
32. `names_kept_from_the_earlier_release`:
    0.9 s (0.3 program,
    0.7 test),
    0.6 s of 110 s,
    wrong way 73/40.
33. `relaying_what_git_writes_while_a_typed_command_runs`:
    0.6 s (0.1 program,
    0.5 test),
    0.4 s of 110 s,
    wrong way 47/25.
34. `what_a_landed_commit_owes_the_index`:
    0.5 s (0.2 program,
    0.3 test),
    0.3 s of 110 s,
    wrong way 64/24.
35. `the_link_between_a_worktree_and_its_git_registration`:
    0.3 s (0.1 program,
    0.2 test),
    0.2 s of 110 s,
    wrong way 18/18.
36. `starting_our_own_push_and_clearing_the_locks_before_it`:
    0.3 s (0.0 program,
    0.2 test),
    0.2 s of 110 s,
    wrong way 17/33.
37. `the_fields_of_a_commit_kept_off_its_branch`:
    0.0 s (0.0 program,
    0.0 test),
    0.0 s of 110 s,
    wrong way 1/0.
38. `whether_a_settlement_may_clear_a_reference_lock`:
    0.0 s (0.0 program,
    0.0 test),
    0.0 s of 110 s,
    wrong way 0/0.
39. `the_fixtures_and_controls_a_test_of_the_built_program_uses`:
    0.0 s (0.0 program,
    0.0 test),
    0.0 s of 110 s,
    wrong way 0/13.

## What the wrong-way uses are

A wrong-way use is a call place in a folder that would become a package
naming another top folder that stays in the program,
written as `crate::<other top folder>::`.
The counts are occurrences in non-comment code lines of `.rs` files,
split into release files and files compiled only under `cfg(test)`.
They were measured with a textual scan of `package/git-policy/cli/src` and
checked against the `uses/` folders of the top folders that have them.
A caller in the program naming the hypothetical package is allowed and is not counted;
a test that moves into the package and names the program is counted.
The test helper folder `the_real_git_and_the_stand_ins_a_control_starts` is itself a `cfg(test)` module of the program,
so test call places that name it must also be cut or that helper must move to a test-support package first.

## Details of the top of the ranking

Each block gives what the folder is,
its lines,
its `uses/` links,
its wrong-way call places with the largest target folders,
the tests that move with it,
its measured saving,
and what the saving cannot include.

### `extra_working_folders_for_one_project`

- Job:
  making,
  filling,
  converting,
  cleaning and removing linked worktrees,
  and the doctor command (`src/extra_working_folders_for_one_project/mod.rs:1-7`).
- Lines:
  63,560 release code lines and 93,833 test code lines in 642 files,
  196 of them test files.
- Uses from `uses/`:
  its folders link to other top folders;
  the top folders whose `uses/` link to it are `merging_without_touching_your_files`,
  `repair`,
  `the_background_commit_helper`,
  `the_commit_command`,
  `what_a_landed_commit_owes_the_index`,
  `what_happens_when_you_type_a_command`,
  `worktree_clone_cancel_and_settle_commands`,
  `worktree_clone_link_repair`,
  `worktree_clone_unmount` and `worktree_clone_watch_rebinding`.
- Wrong-way call places:
  2,040 release and 1,969 test in 565 files.
  Largest targets:
  `waits_logs_names_and_checksums_used_everywhere` 735/255 in 359 files,
  `linux_file_and_disk_calls` 339/313 in 192 files,
  `the_real_git_and_the_stand_ins_a_control_starts` 0/576 in 155 files,
  `running_the_real_git_program` 197/115 in 148 files,
  `making_and_mounting_a_worktree_clone` 176/85 in 61 files,
  `removing_a_worktree_clone_and_settling_what_it_leaves` 53/165 in 57 files.
- Tests moving with it:
  the 196 test files and test-support files under its folders,
  plus its `#[cfg(test)]` sidecars;
  no integration test target path is under this top folder.
- Saving:
  6.8 s of the program library unit and 19.1 s of the library test unit,
  measured as 15.5% of release lines and 13.6% of program generated functions in program,
  and 15.6% of test lines and 13.5% of test generated functions in the library test unit;
  15.6 s of the 110 s figure.
  After subtracting the about-to-go `extra_working_folders_for_one_project/copying_ignored_files_into_a_stage`
  (3.84 s),
  22.06 s remains.
- What it cannot save:
  the new package still compiles from scratch in a fresh
  worktree because the filling drops every local package's unit folders and a
  path package outside the workspace hashes its checkout path
  (`doc/audit/reusing-our-own-compiled-packages-in-a-new-worktree.md`).
  The 0.74 s binary unit and the link remain in the program crate;
  generic instantiations used by the program stay in the program's generated functions;
  guests,
  the separate `native_binary` target and dependency monomorphizations are outside this measurement.

### `the_background_commit_helper`

- Job:
  the background commit helper,
  its landing,
  pushes,
  upkeep,
  service units
  and new-worktree package repair
  (`src/the_background_commit_helper/mod.rs:1-9`).
- Lines:
  48,423 release code lines and 76,368 test code lines in 488 files,
  156 of them test files.
- Uses from `uses/`:
  its folders link to other top folders;
  the top folders whose `uses/` link to it are `merging_without_touching_your_files`,
  `the_commit_command` and `what_happens_when_you_type_a_command`.
- Wrong-way call places:
  2,199 release and 2,332 test in 438 files.
  Largest targets:
  `what_the_wrapper_and_the_commit_helper_say_to_each_other` 389/457 in 193 files,
  `waits_logs_names_and_checksums_used_everywhere` 442/331 in 260 files,
  `making_and_mounting_a_worktree_clone` 331/188 in 122 files,
  `the_real_git_and_the_stand_ins_a_control_starts` 6/437 in 111 files,
  `a_hidden_copy_of_git_data_for_preparing_commits` 125/171 in 96 files,
  `extra_working_folders_for_one_project` 179/70 in 91 files.
- Tests moving with it:
  its 156 test files and test-support files,
  plus the `#[cfg(test)]` sidecars in its folders;
  its `repairs_the_service_runs_for_a_new_worktree` folder holds 12 test files.
- Saving:
  5.4 s of the program library unit and 17.1 s of the library test unit;
  11.8% of release lines and 11.6% of program generated functions in program,
  12.4% of test lines and 12.9% of test generated functions in the library test unit;
  14.0 s of the 110 s figure.
  It loses 1.77 s of the about-to-go `the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree`,
  leaving 20.70 s.
- What it cannot save:
  the fresh-worktree recompilation and the program binary unit remain for the same reason as the first block;
  its wrong-way call places into `what_the_wrapper_and_the_commit_helper_say_to_each_other`,
  `making_and_mounting_a_worktree_clone` and the test helper are part of the measured saving only after they are cut.

### `removing_a_worktree_clone_and_settling_what_it_leaves`

- Job:
  removing a worktree's ZFS clone,
  its proofs,
  snapshots,
  records,
  root sweep and holder scans
  (`src/removing_a_worktree_clone_and_settling_what_it_leaves/mod.rs:1-9`).
- Lines:
  41,050 release code lines and 67,505 test code lines in 486 files,
  198 of them test files.
- Uses from `uses/`:
  its folders link to other top folders;
  the top folders whose `uses/` link to it are `extra_working_folders_for_one_project`,
  `the_background_commit_helper`,
  `the_doctor_report_of_your_setup`,
  `what_happens_when_you_type_a_command`,
  `worktree_clone_forced_removal` and `worktree_clone_origin_cleanup`.
- Wrong-way call places:
  709 release and 707 test in 327 files.
  Largest targets:
  `making_and_mounting_a_worktree_clone` 307/346 in 229 files,
  `the_parts_that_run_as_root_and_the_scans_they_make` 240/155 in 146 files,
  `waits_logs_names_and_checksums_used_everywhere` 105/37 in 82 files,
  `the_real_git_and_the_stand_ins_a_control_starts` 0/106 in 81 files,
  `converting_the_main_checkout` 16/25 in 25 files,
  `linux_file_and_disk_calls` 28/9 in 26 files.
- Tests moving with it:
  its 198 test files and test-support files;
  the ZFS clone and removal tests need real Git and fixtures,
  so their call places to the test helper are among the cuts.
- Saving:
  4.3 s of the program library unit and 13.1 s of the library test unit;
  10.0% of release lines and 8.5% of program generated functions in program,
  10.7% of test lines and 9.2% of test generated functions in the library test unit;
  10.7 s of the 110 s.
- What it cannot save:
  fresh-worktree recompilation,
  the binary unit and link,
  and its 1,048 call places to the two ZFS neighbours wait on
  (`making_and_mounting_a_worktree_clone` and
  `the_parts_that_run_as_root_and_the_scans_they_make`) and on the test helper
  before the package can stand alone.

### `making_and_mounting_a_worktree_clone`

- Job:
  making a worktree as a ZFS clone,
  mounting and unmounting it,
  and keeping its slot records and receipts
  (`src/making_and_mounting_a_worktree_clone/mod.rs:1-4`).
- Lines:
  30,845 release code lines and 28,430 test code lines in 354 files,
  130 of them test files.
- Uses from `uses/`:
  its folders link to other top folders;
  the top folders whose `uses/` link to it include `removing_a_worktree_clone_and_settling_what_it_leaves`,
  `the_background_commit_helper`,
  `the_parts_that_run_as_root_and_the_scans_they_make`,
  `extra_working_folders_for_one_project`,
  `the_doctor_report_of_your_setup`,
  `what_happens_when_you_type_a_command` and its clone-route neighbours.
- Wrong-way call places:
  262 release and 191 test in 180 files.
  Largest targets:
  `waits_logs_names_and_checksums_used_everywhere` 138/21 in 84 files,
  `linux_file_and_disk_calls` 99/35 in 68 files,
  `the_real_git_and_the_stand_ins_a_control_starts` 0/116 in 69 files,
  `running_the_real_git_program` 9/10 in 10 files,
  `removing_a_worktree_clone_and_settling_what_it_leaves` 0/6 in 3 files.
- Tests moving with it:
  its 130 test files and test-support files;
  its 21 incoming `uses/` links mean most of its callers are in the program and do not move.
- Saving:
  3.4 s of the program library unit and 7.8 s of the library test unit;
  7.5% of release lines and 7.0% of program generated functions in program,
  5.9% of test lines and 5.7% of test generated functions in the library test unit;
  6.4 s of the 110 s.
- What it cannot save:
  fresh-worktree recompilation,
  the binary unit and link,
  and the 116 test call places to the test helper;
  its two `uses/` targets `waits_logs...` and `linux_file...` account for
  293 of its 453 wrong-way call places and can become allowed dependencies if those bottom shelves are packaged first.

### `the_parts_that_run_as_root_and_the_scans_they_make`

- Job:
  root-mode handlers,
  the start probe and kernel gate,
  and the scans of mounts and mount namespaces
  (`src/the_parts_that_run_as_root_and_the_scans_they_make/mod.rs:1-6`).
- Lines:
  24,275 release code lines and 25,028 test code lines in 306 files,
  117 of them test files.
- Uses from `uses/`:
  its folders link to other top folders;
  the top folders whose `uses/` link to it include `removing_a_worktree_clone_and_settling_what_it_leaves`,
  `the_doctor_report_of_your_setup`,
  `extra_working_folders_for_one_project`,
  `the_programs_a_machine_start_runs_and_the_dataset_it_reads`,
  `what_happens_when_you_type_a_command` and its clone-route neighbours.
- Wrong-way call places:
  321 release and 278 test in 198 files.
  Largest targets:
  `making_and_mounting_a_worktree_clone` 168/114 in 107 files,
  `the_real_git_and_the_stand_ins_a_control_starts` 0/106 in 72 files,
  `linux_file_and_disk_calls` 46/24 in 47 files,
  `waits_logs_names_and_checksums_used_everywhere` 63/3 in 47 files,
  `the_programs_a_machine_start_runs_and_the_dataset_it_reads` 21/13 in 20 files.
- Tests moving with it:
  its 117 test files and test-support files;
  its root-mode tests include guest arms and real-Git fixtures that name the test helper.
- Saving:
  2.6 s of the program library unit and 6.5 s of the library test unit;
  5.9% of release lines and 5.1% of program generated functions in program,
  4.9% of test lines and 4.9% of test generated functions in the library test unit;
  5.3 s of the 110 s.
- What it cannot save:
  fresh-worktree recompilation,
  the binary unit and link;
  its 168 release call places into `making_and_mounting_a_worktree_clone`
  make the ZFS mount package a dependency that must be extracted or cut first.

## Parts that are about to go, not counted

- The copying of Cargo build folders into a new worktree:
  the task excludes it,
  and the decision `doc/decision/a-build-folder-is-copied-at-the-first-build-of-its-package.md`
  says the Git program stops copying once the new `cargo-shadow` is installed.
  The program target folder is `src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree`,
  whose `package_repair_prewarm_job.rs:208-216` calls
  `monochromatic_cargo_build_folder_copy::copying_a_build_folder::build_folder_filling::fill_one`
  and whose 12 test files hold the filling controls;
  its measured saving is 1.77 s and it was subtracted from `the_background_commit_helper`.
- Shell quoting:
  `origin/refactor/shell-words-core-rust-quoting-a-word-for-every-shell-is-a-package-of-its-own`
  moves `shell_quotes.rs` from the copying package into `package/quoting-a-word-for-every-shell/core-rust`;
  the program only imports it,
  so no program folder is a shell-quoting part.
- The catalog package:
  `package/git-policy/cli/src/running_every_check_in_order/the_built_in_policies/policy_catalog_specifiers*.rs`
  (1,738 lines) is the policy that asks `chromapm`'s `catalog-specifiers` command,
  and the repository already has the path dependency `monochromatic-catalog-specifier` at `Cargo.toml:175`;
  it is not one of the measured parts,
  and `running_every_check_in_order` ranks at 5.8 s with the policy still in it.

## What was not checked

- No per-folder timer was taken;
  the per-folder seconds are the measured phase buckets times measured line and generated-function shares,
  so they are estimates with the stated formula.
- The separate `native_binary` target
  (`the_fixtures_and_controls_a_test_of_the_built_program_uses`,
  339 files,
  185,220 code lines) and the `native_candidates` target were not built in either measured build;
  their compile time is not in the 110 s figure here,
  and the fresh-worktree 118 to 130 s figure of the audit in
[the reuse audit](reusing-our-own-compiled-packages-in-a-new-worktree.md) is not remeasured.
- The raw self-profile `mm_profdata` was written but not summarized because the machine has no `summarize` tool;
  no phase was named that `time-passes` did not show.
- `uses/` folders exist in 238 of 274 source folders,
  so the 36 without one were counted only by the textual `crate::` scan;
  a macro-built path,
  a path through a re-export facade,
  or a path written without `crate::` is not in the wrong-way counts.
- The clean phase run was on a second machine whose crate times were 12 to 15 percent lower;
  the spread of two same-machine runs is in the measured-times section,
  and the ranking uses same-machine unit durations with the clean-run phase fractions.

## Recommendation and the first change in an hour

Make `waits_logs_names_and_checksums_used_everywhere` the next package.
It ranks after the two biggest saving shelves,
but it has only 6 release wrong-way call places and 140 test ones,
where the top three shelves have 709 to 2,332,
and many top folders already name it through `uses/`.
It is the bottom shelf the top three repeatedly name:
`extra_working_folders_for_one_project` names it 990 times,
`the_background_commit_helper` 773 times and `removing_a_worktree_clone_and_settling_what_it_leaves` 142 times.
Its own release call places are:
- `the_proof_that_says_which_process_holds_a_lock/lock_holder_records.rs:306`
  and `the_checked_message_values_and_the_commands_a_failure_gives/service_protocol_messages_and_name_checks.rs:22`
  use `the_programs_a_machine_start_runs_and_the_dataset_it_reads`;
- `the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run/hooks_off.rs:35`,
  `transaction_git_request_and_reply_types.rs:279` and `:331`,
  and `why_the_engine_failed_and_where_a_policy_runs/points_at_which_policies_run.rs:27`
  use `understanding_the_git_command_you_typed`;
- `how_long_the_program_waits_for_git_steps/longest_waits.rs:432` uses `the_commit_command`,
  but sits under `#[cfg(all(test, target_os = "linux"))]` at line 431 and is therefore test-only,
  not a release call place.
The exact first change in one hour:
create `package/waits-logs-and-checksums/core-rust` with a `Cargo.toml` and `src/lib.rs`,
move those release call sites to values passed in or cut them,
move its test files with it and cut their 140 wrong-way test call places,
starting with the 77 call places to `the_real_git_and_the_stand_ins_a_control_starts` in
`waits_logs_names_and_checksums_used_everywhere`,
then leave `Cargo.toml:142-184` and the program's own `Cargo.toml` for the next writer.
This first change names existing paths and lines in this tree;
no file of it was written in this task.

### What the first change did, and what it found

Step one,
cutting the six release call places and moving what they needed,
is done on branch `refactor/git-policy-cli-the-folder-everything-uses-names-no-other-folder`;
no package is made.
The six release call places were cut:
- `the_proof_that_says_which_process_holds_a_lock/lock_holder_records.rs:306` uses `digest_of_bytes`,
  which moved to `the_proof_that_says_which_process_holds_a_lock/service_index_identity.rs`;
- `the_checked_message_values_and_the_commands_a_failure_gives/service_protocol_messages_and_name_checks.rs:22` uses `ReviewKey`,
  whose folder `the_review_credential_that_hides_its_value` moved under the waits shelf;
- `the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run/hooks_off.rs:35` uses `global_layout` and `GlobalOutcome`,
  so the callers now pass `command_start` into `hooks_off_arguments` and `add_arguments`;
- `the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run/transaction_git_request_and_reply_types.rs:279` and `:331` use `MODE_VARIABLES` and `without_pathspec_mode_options`,
  so `own_pathspecs` and `full_arguments` are plain functions in `understanding_the_git_command_you_typed/what_each_git_command_accepts/global_arguments_pathspec_modes.rs`;
- `why_the_engine_failed_and_where_a_policy_runs/points_at_which_policies_run.rs:27` uses `PolicyId`,
  so `policy_triggers` and `policy_runs_on` moved to `understanding_the_git_command_you_typed/the_control_words_policy_names_and_process_start_directory/names_of_the_built_in_policies.rs`.

The seventh line,
`how_long_the_program_waits_for_git_steps/longest_waits.rs:432`,
is inside `#[cfg(all(test, target_os = "linux"))]` at line 431,
so it is not release code and is left for the next writer.

No `impl` block in another folder has a self type declared in `waits_logs_names_and_checksums_used_everywhere`,
including tests.
The trait impls in other folders that name a waits type as a type argument or bound are:
- `asking_the_commit_service_to_save_a_commit/what_one_commit_is_made_of_and_the_record_of_its_attempt/commit_transaction.rs:142` (`impl From<GitFailure> for TransactionStop`);
- `asking_the_commit_service_to_save_a_commit/what_one_commit_is_made_of_and_the_record_of_its_attempt/commit_transaction.rs:149` (`impl From<PhaseMarkerError> for TransactionStop`);
- `extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_install.rs:348` (`impl From<WorktreeCopyError> for InstallFailure`);
- `running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/transaction_git.rs:179` (`impl RefusableStart<GitOutput> for RefusableGitRun<'_>`);
- `running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/transaction_git_awaiting.rs:162` (`impl RefusableAwaitingStart<GitOutput> for RefusableGitRun<'_>`);
- `the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_selection_staging_failure.rs:47` (`impl From<GitFailure> for SelectionStagingFailure`);
- `running_the_real_git_program/what_one_ignored_file_copy_is_handed_and_answers/worktree_copy_lifecycle_tests.rs:63` (generic bound naming `WorktreeCopyError`);
- `extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_remove_hand_over_queue_and_wake_hand_over.rs:95` (where bound naming `GitContext`).
All eight have a local self type and need no repair.
No trait declared in another top folder is implemented inside `waits_logs_names_and_checksums_used_everywhere`.

`pub(crate)` and `pub(super)` declarations in the folder,
counted by grep:
226 functions,
68 fields,
40 types (27 structs,
10 enums,
2 type aliases,
1 trait),
32 consts,
10 statics and 16 modules.
Names reached from another folder through a `use crate::waits_logs_names_and_checksums_used_everywhere` or `crate::waits_logs_names_and_checksums_used_everywhere::` path:
115 functions,
24 types (15 structs,
7 enums,
2 type aliases) and 0 traits;
field reads found with `.field` in a file that imports the containing type:
22 fields.
These stay `pub(crate)` or `pub(super)` for the package step to make `pub`.

**Written by Claude** on 2027-01-01.
The measurements in this page stand;
the cuts and the recommendation are not accepted or final.

### What the bottom-folder tests branch did, and what is left for the package

Branch `test/git-policy-cli-the-last-tests-of-the-bottom-folder-stand-alone`
makes the bottom folder name no other top folder of the program and leaves the package extraction for the next change.
No package is made yet.

What this branch changed:

- `src/waits_logs_names_and_checksums_used_everywhere` has no code line naming another top folder of the program.
  `src/checking_the_source_tree_against_the_rules/no_file_of_the_bottom_folder_names_another_top_folder_tests.rs`
  reads every source file of the folder,
  tests included,
  and ignores comment lines.
- The source scans that read files of other folders moved to `src/checking_the_source_tree_against_the_rules/`:
  `the_shared_byte_questions_declare_one_copy_tests.rs`,
  `the_commit_path_uses_the_notice_stream_tests.rs`,
  `the_private_record_publish_uses_no_link_tests.rs`,
  `the_add_step_sentences_name_every_step_tests.rs`,
  `no_file_holds_hand_written_calendar_arithmetic_tests.rs`,
  `longest_waits_tests.rs` and
  `no_switch_is_read_without_its_feature_tests.rs`.
- Program-free test helpers moved to
  `package/git-policy-test-fixtures/core-rust/src/the_fixtures_a_git_policy_test_starts/`:
  `making_a_named_pipe.rs`,
  `copying_a_fixture_git.rs` and
  `running_a_future_on_the_test_runtime.rs`.
- `parse_git_version` moved from
  `src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/git_version.rs`
  to `src/waits_logs_names_and_checksums_used_everywhere/`
  `the_chain_of_starts_and_the_cached_git_version/git_version_cache.rs`.
- `make_fifo` left release code.
  `src/converting_the_main_checkout/subvolume_sync_copy_one_entry.rs`
  calls `rustix::fs::mkfifoat` directly;
  the control helper stays in the fixtures package.
- The stall ceiling test seam moved to
  `src/waits_logs_names_and_checksums_used_everywhere/`
  `how_long_the_program_waits_for_git_steps/longest_waits_control_window.rs`,
  compiled only under `cfg(all(test, target_os = "linux"))`;
  `longest_waits.rs` exposes it as `the_stall_ceiling_control`.
- The moved and new files have their rows under `layout-placement/decided/`;
  `source_guard/items_nameable_from_outside_release.txt` names `parse_git_version`
  under its new module and omits `make_fifo`.

What is left for making `waits_logs_names_and_checksums_used_everywhere` a package:

- Create `package/waits-logs-and-checksums/core-rust` with `Cargo.toml`,
  `BUILD`,
  `README.md`,
  `LICENSES/` and `src/lib.rs`,
  and move the folder's files there.
  The dependency names are the ones
  `rg -o 'monochromatic_[a-z0-9_]+' package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere | sort -u`
  reports,
  with `serde_json`,
  `rustix`,
  `tokio` and `tracing` as the other crates its imports name.
- Make `pub` every item another folder of the program or its tests names,
  and export each from the new crate's `lib.rs`.
  The places to read are
  `rg -o 'crate::waits_logs_names_and_checksums_used_everywhere::[A-Za-z0-9_:]+' package/git-policy/cli/src`
  with `--glob '!waits_logs_names_and_checksums_used_everywhere/**'`
  and the `git_policy_cli::waits_logs_names_and_checksums_used_everywhere::` paths in
  `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/`.
- Expose the test-only stall ceiling seam publicly behind the package's test feature,
  because `src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/`
  `native_commit_waiting_notice_control_window.rs`
  names `longest_waits::the_stall_ceiling_control::plant_the_stall_ceiling` and `clear_the_stall_ceiling`.
- Retarget or move the source checks that read bottom-folder paths once those files leave the program crate:
  `checking_the_source_tree_against_the_rules/no_file_of_the_bottom_folder_names_another_top_folder_tests.rs`,
  `the_shared_byte_questions_declare_one_copy_tests.rs`,
  `the_private_record_publish_uses_no_link_tests.rs`,
  `the_add_step_sentences_name_every_step_tests.rs`,
  `no_file_holds_hand_written_calendar_arithmetic_tests.rs`,
  `longest_waits_tests.rs` and
  `no_switch_is_read_without_its_feature_tests.rs`.
- Update `layout-placement/decided/`,
  `layout-placement/the-group-of-each-target-folder.json`,
  `doc/planning/cli-git-source-layout-groups.json` and `layout-allow-list/`
  to place the moved files in the new crate,
  then run
  `container-tests source_layout source_move live_tree_reader source_groups`.
- Update `package/git-policy/cli/src/source_guard/items_nameable_from_outside_release.txt`
  so it drops the entries whose definitions left the program crate,
  and update any test ledger under `source_guard/` that names a moved test file.
- Update `package/git-policy/cli/Cargo.toml`,
  `package/git-policy/cli/src/lib.rs`,
  `package/git-policy/cli/src/main.rs` and `package/git-policy/cli/BUILD`
  to depend on the new crate and stop compiling its modules inside the program;
  regenerate `package/git-policy/cli/Cargo.lock` with its package manager and inspect the diff.
- Run `compile`,
  `siblings`,
  the tests of the changed modules and the four container tests above,
  and confirm the new crate's release build without test switches keeps
  `longest_waits_control_window.rs` out and the `mkfifoat` call in place.
