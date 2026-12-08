# The policy folder is gone: its files stand in the folders their placement rows name

Unapproved and non-final.
The owner declares completion.
This page began as a measurement:
a round applied the layout plan's step 7 to `package/git-policy/cli/src/native/policy/`,
found that it adds lines to a list the owner then let only shrink,
reverted it and named the move's cost here.
The project answered on 2026-12-07 in [`cli-git-source-layout-target-tree.md`](cli-git-source-layout-target-tree.md),
section "What the layout allow-list takes when a folder is split",
deciding that the list takes every line a move writes for a use the tree held before the move,
and the move landed in the same session's second run.
So this page now says what landed,
and its measurement is kept in "The measurement that asked the question".

## What landed, and where each file went

`src/native/policy/` holds no source file.
Its 95 files moved into six target folders,
16 of them renamed to the name a row of
[`cli-git-source-layout-target-tree-files.md`](cli-git-source-layout-target-tree-files.md) gives,
each with its `_tests.rs` sidecar under the subject's new name.
Two files of `dependent_version/` moved too,
as the session's note of 2026-12-07 places them.
Every path below is under `src/native/`.

The engine's folder,
`running_every_check_in_order/running_policies_and_settling_their_corrections/`:

- `policy_content.rs` became `content_offered_to_policies.rs`;
- `policy_convergence.rs` became `repeating_a_pass_until_it_settles.rs`;
- `policy_engine.rs` became `running_policies_in_order.rs`;
- `policy_events.rs` became `events_of_a_policy_pass.rs`;
- `diagnostics.rs` became `messages_as_json_lines.rs`;
- `event_hints.rs` became `hints_after_a_finding.rs`;
- `event_path.rs` became `repository_path_in_an_event.rs`;
- `policy_trigger.rs` became `points_at_which_policies_run.rs`;
- `policy_transforms.rs` became `fixed_changes_to_a_command.rs`;
- `unported.rs` became `work_not_ported_yet.rs`;
- `policy_content_the_corrections_of_a_pass.rs` and `policy_events_kinds.rs` kept their names,
  as the prefix rule places them;
- `policy_test_support.rs` and `policy_test_support_answers.rs` kept their names and came here,
  which is the two rows of `layout-placement/decided/native__policy.json`;
- `dependent_version/policy_added_path.rs` became `may_a_fix_change_an_unselected_file.rs`,
  the name its placement row gives.

The built-in checks,
`running_every_check_in_order/the_built_in_policies/`,
each under its own name:
`direct_fix_install_attributes.rs`,
`direct_fix_install_attributes_reading.rs`,
`direct_fix_install_journal.rs`,
`direct_fix_install_journal_sweep.rs`,
`direct_fix_install_judging.rs`,
`direct_fix_install_messages.rs`,
`direct_fix_install_writes.rs`,
`policy_audited.rs`,
`policy_branch_worktree.rs`,
`policy_catalog_specifiers.rs`,
`policy_final_newline.rs`,
`policy_final_newline_canonical_objects.rs`,
`policy_forbidden_strings.rs`,
`policy_forbidden_strings_scan_outcomes.rs`,
`policy_forbidden_strings_scanner.rs`,
`policy_linked_worktree.rs`,
`policy_linked_worktree_abort_carve_out.rs`,
`policy_linked_worktree_conflicted_file_refusal.rs`,
`policy_linked_worktree_entries_in_the_way_refusal.rs`,
`policy_linked_worktree_nested_repositories.rs`,
`policy_linked_worktree_shared_settings_refusal.rs`,
`policy_linked_worktree_the_places_it_judged.rs`,
`policy_linked_worktree_work_a_form_would_discard.rs`,
`policy_linked_worktree_work_the_status_cannot_name.rs`,
`policy_root_context.rs`,
`name_description_characters.rs`,
`name_description_markers.rs`,
`name_description_namespace.rs`,
`name_description_refusal.rs`,
`name_description_thresholds.rs`,
`name_description_verdict.rs`,
`name_description_words.rs`,
`policy_name_description.rs`,
`the_answers_a_policy_gives.rs`,
beside the data folder `name_description_agreement/`.

The checks list,
`running_every_check_in_order/the_list_of_checks_every_commit_runs/`:
`policy_pass.rs` became `one_complete_policy_pass.rs`,
`direct_fix.rs` became `fixing_files_in_place_command.rs`,
and `policy_checks.rs` became `the_list_of_checks_every_commit_runs/the_list_of_shipped_checks.rs`.

The version-bump check's answers,
`running_every_check_in_order/checking_version_bumps_in_a_commit/`:
`dependent_version/policy_dependent_version_outcomes.rs` under its own name,
the one file of that folder the slot has yet.

The correction installer,
`reading_what_a_commit_would_save/putting_corrected_files_into_the_private_index/`:
`direct_fix_install.rs` became `putting_corrections_into_the_private_index.rs`,
`direct_fix_install_preparing.rs` and `direct_fix_install_records.rs` under their own names.

The wrapper's own words,
`understanding_the_git_command_you_typed/the_words_meant_for_this_wrapper/`:
`policy_registry.rs` became `names_of_the_built_in_policies.rs`.

The library,
`safe_file_saving/saving_files_so_a_crash_leaves_no_half_file/`:
`path_bytes.rs` became `paths_as_exact_bytes.rs`.
The crate folder sits under the program's own source root,
because the crate's one library root is `src/native/lib.rs`:
a module path segment is a Rust identifier,
so the plan's `src/<crate>/<folder>/<file>.rs` is spelled
`src/native/safe_file_saving/…` while the library still lives here.

## The allow list the move wrote

`layout-allow-list/folder-rule.txt` went from 952 lines to 975:
74 lines deleted,
97 written,
and `file-rule.txt` untouched.

The 74 are every line the move emptied:
34 `missing-link`,
38 `uses` and 2 `names-group`,
each naming `src/native/policy` or one of the two files that left `dependent_version/`.
The 97 are 28 `missing-link`,
66 `uses` and 3 `names-group`.

Every one of the 97 is a use the tree held before the move,
which is what the decision asks a round to prove by file.
The proof is one row per line,
with the files that make the use now and the file that made it
before,
in the round's report folder;
a script checked each row against the commit before the move and found 97 verified,
0 unproven:
for each added line,
a file that makes the use now is a file the pre-move tree held,
or one that did not move,
and the pre-move text of that file names the target module under its old path.
No line was written for a use the tree did not hold.
The 46 findings the folder rule prints on `main`,
which no line records,
stay as `main` prints them:
they involve no folder this move touched,
and recording them would grow the list for work this round did not do.

## What the lint and the tests say

The layout lint at the landed tip prints exactly what the `main` it merged prints:
the same 48 findings by file and message,
45 `rust/folder-uses-links` and 3 `rust/file-order-in-folder`,
none on a line this move wrote.
The three file-order findings came with `main`'s own last commits
(`commit/mod.rs` lists none of `commit_objects_pack.rs`,
`commit_index_named_worktree_entries.rs` is listed after `commit_index_checks.rs`,
and `worktree_removal_a_worktree_inside_keeps_the_outer_one.rs` and `worktree_removal_second_look.rs` use each other).

The crate's check and clippy pass on the rented machine at the merged tip,
the executable's target builds,
and every folder that lost or gained a file passes its own tests:
211 tests in `running_every_check_in_order`,
27 in `reading_what_a_commit_would_save`,
4 in `understanding_the_git_command_you_typed`,
3 in `safe_file_saving` and 122 in `dependent_version`,
beside the whole `source_guard` module's 275.

## The two controls this round left

- `source_guard/the_policy_folder_stands_no_more_tests.rs` holds that no folder named `policy` stands
  under `src/native` and that no allow-list line names it.
  Its ledger beside it,
  `the_policy_folder_stands_no_more.txt`,
  lost the three entries the move emptied and now holds none.
- `running_every_check_in_order/the_list_of_checks_every_commit_runs/policy_checks_registry_names_its_check_tests.rs`
  holds that the shipped checks' registry names its dependent-version check from its own import,
  wherever the registry stands,
  and that the two folders make no loop.

## The measurement that asked the question

The first run applied the whole move and measured it before keeping anything:
95 files into six target folders,
659 `crate::policy::` paths rewritten in 241 files,
and `folder-rule.txt` going from 952 lines to 982,
with the loop between `commit` and the new folders visible and 18 more lines needed to record it.
That round reverted the move,
because a round may then only shrink the list,
and asked whether the list takes the lines.
The answer,
in the section the decision names above,
is that it does,
and the landing round wrote 97 lines rather than the first run's 82,
because the two files of `dependent_version/` and the decided rows of the eleven unplaced files join the move.

## Corrections this page owes the round's brief

- The brief says the allow list holds 952 lines,
  70 of them naming `src/native/policy`,
  and 14 naming `src/native/dependent_version`.
  That held at the move's base,
  `87af40364c`.
- The brief says `main` prints the findings that the handover's list records.
  That list was read at `b9761aef43` and holds 46 bullets,
  of which the file-and-line pairs are partly stale;
  `main` printed 45 `rust/folder-uses-links` findings when this move merged.
  The list needs a pass of its own.
- The eleven modules with no recorded target now have rows in `layout-placement/decided/native__policy.json`,
  and the two test helpers among them go with the engine,
  not with the built-in checks.
