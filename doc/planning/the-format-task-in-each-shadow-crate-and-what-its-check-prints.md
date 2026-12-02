# The format task in each shadow crate, and what its check prints

Unapproved and non-final.
This round gave each of the four shadow crates the `format:rust` task the Git wrapper's package holds,
said so in each crate's README,
and measured what each crate's check prints today.
It formatted no Rust:
about a dozen rounds worked in these crates,
and a reformat under them would collide with each.
The owner decided when the reformat ran,
and a later round made it.
"The reformat is made" says what that round did,
and "What each check printed on 2026-12-01" is the file list it read.

## The task each crate now holds

The wrapper's task is these three lines,
in `package/git-policy/cli/mise.toml`:

```toml
[tasks."format:rust"]
description = "Format the native wrapper's Rust sources as the root `rustfmt.toml` lays them out, or with `-- --check`, print every file it would rewrite and change nothing"
run = "cargo fmt"
```

Each of the four crates now holds the same task,
with a description in its own file's shorter style,
placed after `format:clippy`,
where the crate's formatting tasks sit together:

```toml
[tasks."format:rust"]
description = "Format the crate's Rust sources as the root `rustfmt.toml` lays them out; `-- --check` prints every file it would rewrite and changes nothing"
run = "cargo fmt"
```

The four files are:

- `package/cargo-shadow/cli/mise.toml`
- `package/pnpm-shadow/cli/mise.toml`
- `package/mpm-shadow/cli/mise.toml`
- `package/search-shadow/cli/mise.toml`

The run is `cargo fmt` with no working directory,
no toolchain and no lock flags,
as the wrapper's is:
mise runs a task in its own package's folder,
inherits the toolchain the root `mise.toml` and `toolchain.lock.json` give,
and passes the caller's words after `--` to the command,
so `mise run //package/<crate>/cli:format:rust -- --check` runs `cargo fmt --check`.
None of the four packages sets a working directory or a toolchain of its own,
so nothing else needed copying.

## The layout comes from one file

The root `rustfmt.toml` is the one file that decides the layout of every crate:

```toml
# rustfmt reads the nearest rustfmt.toml in the file's folder or any parent folder, so this one file covers every crate.
# `imports_layout` is unstable: it takes effect only with the nightly toolchain the repository pins and `unstable_features`.
unstable_features = true
```

Two of its options are unstable,
and its own line above them says so,
which is why the task takes the nightly `rustfmt` the lock pins:

```toml
# Every struct literal breaks onto one line per field, however short.
struct_lit_width = 0
# Every `use` with braces lists one item per line.
imports_layout = "Vertical"
```

The wrapper's package guide names the task as the one place that runs or checks the layout,
in `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`:

```text
The package's `format:rust` task is where that runs,
so no round spells the tool itself:
`mise run //package/git-policy/cli:format:rust` formats,
and `mise run //package/git-policy/cli:format:rust -- --check` is the check.
```

The four crates had no such task,
so nothing checked their layout after a merge,
and the checks below show what that cost.

## What each check printed on 2026-12-01

Each check ran through `mise run //package/<crate>/cli:format:rust -- --check`,
in its own capped scope,
once on the branch as it was cut and once again after each of two merges of `origin/main`.
Every one of the twelve runs exited 1,
which is the layout differing and not a failure of the task.
Only the last run's numbers and file lists are stated below,
because they are what the branch holds;
the three runs gave these totals,
each after a merge that moved some of the four crates:

- 2026-12-01T09:37:36-05:00,
  on the branch cut at `2596e7fd4b`:
  290 files and 1617 hunks.
- 2026-12-01T09:51:14-05:00,
  after merging `origin/main` at `a6a8b97f7f`:
  296 files and 1638 hunks.
- 2026-12-01T10:09:28-05:00,
  after merging `origin/main` at `7052521042`:
  297 files and 1653 hunks.

So these counts are a reading of the moment and not a constant:
a merge that writes Rust into one of the four crates moves them,
and a round making the reformat reads the check's own output for the files it names then.

The counts are of the `Diff in <path>:<line>:` headers `cargo fmt --check` prints,
one per hunk,
read with these two commands over each run's whole output:

```sh
# one run's output, kept where the round's report names it
rg --count-matches '^Diff in ' "<the run's log>"
rg --only-matching '^Diff in .*' "<the run's log>" | sed 's|^.*/cli/||; s|:[0-9]*:$||' | sort -u | wc --lines
```

The first counts hunks,
the second counts the files those hunks belong to,
and both were checked against the header count:
every header the twelve outputs hold is of the form `<absolute path>:<line>:`,
every absolute path is inside the crate whose check printed it,
and no line of the outputs says a configuration file was not found.

### `package/cargo-shadow/cli`

Exit status 1,
101 files and 543 hunks,
in the run whose output was written at 2026-12-01T10:09:28-05:00.
The first two runs gave 100 files and 538 hunks,
then 101 files and 543 hunks.

48 of the 101 files are named for tests (`*_tests.rs` or under `tests/`),
and 98 are under `src/`.

The files it would rewrite:

- `src/bounded_run/bound_and_error_tests.rs`
- `src/bounded_run_deadline_refusal.rs`
- `src/bounded_run_deadline_refusal_tests.rs`
- `src/bounded_run_fallback.rs`
- `src/bounded_run_retire_tests.rs`
- `src/bounded_run.rs`
- `src/bounded_run_start.rs`
- `src/bounded_run_trace_guard_tests.rs`
- `src/cargo_run.rs`
- `src/containment_record_tests.rs`
- `src/control_group_retire.rs`
- `src/control_group_route_discovery_asking_again_tests.rs`
- `src/control_group_route_discovery.rs`
- `src/control_group_route_manager_reach_tests.rs`
- `src/control_group_route_one_ask_tests.rs`
- `src/control_group.rs`
- `src/control_group_stop_listing_measure_tests.rs`
- `src/control_group_stop_listing.rs`
- `src/control_group_stop_report_tests.rs`
- `src/control_group_stop.rs`
- `src/control_group_stop_stall.rs`
- `src/control_group_stop_stall_tests.rs`
- `src/control_group_sweep_reports_tests.rs`
- `src/control_group_sweep.rs`
- `src/control_group_sweep_tests.rs`
- `src/failpoints_idle_tree_reads.rs`
- `src/git_differential_tests.rs`
- `src/git_fallback_tests.rs`
- `src/git_refs_tests.rs`
- `src/git_settings.rs`
- `src/inherited_limits_tests.rs`
- `src/journal_abandoned_scope.rs`
- `src/journal_abandoned_scope_tests.rs`
- `src/journal_recover.rs`
- `src/lean_age_lines_tests.rs`
- `src/lean_age_pass_tests.rs`
- `src/lean_age_plan.rs`
- `src/lean_age_plan_tests.rs`
- `src/lean_age_record.rs`
- `src/lean_age_record_tests.rs`
- `src/lean_build_trees/dependency_information.rs`
- `src/lean_build_trees/directory_listing.rs`
- `src/lean_build_trees/profile_directories.rs`
- `src/lean_build_trees.rs`
- `src/lean_build_trees_tests.rs`
- `src/lean_build_trees/token_readings.rs`
- `src/lean_build_trees/token_readings_tests.rs`
- `src/lean_clock.rs`
- `src/lean_clock_tests.rs`
- `src/lean_idle_trees.rs`
- `src/lean_idle_trees_tests.rs`
- `src/lean_idle_trees/tree_qualification.rs`
- `src/lean_idle_trees/workspace_guards.rs`
- `src/lean_keyed_folder.rs`
- `src/lean_keyed_folder_tests.rs`
- `src/lean_mounts/absence.rs`
- `src/lean_mounts/declared_and_mounted_tests.rs`
- `src/lean_mounts/one_folder_in_two_spellings.rs`
- `src/lean_mounts/one_folder_in_two_spellings_tests.rs`
- `src/lean_mounts/remembered_mount_points.rs`
- `src/lean_mounts/remembered_mount_points_tests.rs`
- `src/lean_mounts.rs`
- `src/lean_mounts_tests.rs`
- `src/lean_mounts/the_walk_over_the_folders_above_a_path.rs`
- `src/lean_no_recursion_tests.rs`
- `src/lean_removal_claiming.rs`
- `src/lean_removal_tests.rs`
- `src/lean_run/mechanism_dispatch.rs`
- `src/lean_run_records_glue.rs`
- `src/lean_run/retired_toolchains.rs`
- `src/lean_run.rs`
- `src/lean_run_steps.rs`
- `src/lean_run_tests.rs`
- `src/lean_run/toolchain_step.rs`
- `src/lean_run_trees.rs`
- `src/lean_rustup_toolchains/pins/pin_sources.rs`
- `src/lean_rustup_toolchains/pins/pin_sources/workspace_members/implicit_members_tests.rs`
- `src/lean_rustup_toolchains/pins/pin_sources/workspace_members/member_paths.rs`
- `src/lean_rustup_toolchains/pins/pin_sources/workspace_members/member_pattern.rs`
- `src/lean_rustup_toolchains/pins/pin_sources/workspace_members/member_pattern_tests.rs`
- `src/lean_rustup_toolchains/pins/pin_sources/workspace_members.rs`
- `src/lean_rustup_toolchains/pins/pin_sources/workspace_members/workspace_members_tests.rs`
- `src/lean_rustup_toolchains/pins.rs`
- `src/lean_rustup_toolchains.rs`
- `src/lean_rustup_toolchains_tests.rs`
- `src/lean_sweep_tests.rs`
- `src/lean_test_support.rs`
- `src/lean_unit_reader.rs`
- `src/quiescence_failure_tests.rs`
- `src/real_binary_tests.rs`
- `src/round_nine_tests.rs`
- `src/round_sixteen_tests.rs`
- `src/scope_start_mark.rs`
- `src/scope_start_mark_tests.rs`
- `src/shadow_identity_tests.rs`
- `src/shadow_identity/vetted_program.rs`
- `src/shim.rs`
- `src/test_scratch/probe_test_in_a_child.rs`
- `tests/lean.rs`
- `tests/never_start_another_shadow/the_arrival_marker.rs`
- `tests/shadow_identity_copies.rs`

### `package/pnpm-shadow/cli`

Exit status 1,
12 files and 65 hunks,
in the run whose output was written at 2026-12-01T10:09:31-05:00.
The first two runs gave 7 files and 49 hunks,
then 12 files and 65 hunks.

9 of the 12 files are named for tests,
and 7 are under `src/`.

The files it would rewrite:

- `src/lookup_skip_tests.rs`
- `src/passed_over_line.rs`
- `src/passed_over_line_tests.rs`
- `src/refused_start_tests.rs`
- `src/shadow_identity_tests.rs`
- `src/shadow_identity/vetted_program.rs`
- `src/shim.rs`
- `tests/never_start_another_shadow/the_arrival_marker.rs`
- `tests/never_start_another_shadow/the_arrival_stop_line.rs`
- `tests/shadow_identity_copies.rs`
- `tests/the_line_when_no_real_pnpm_is_found.rs`
- `tests/the_line_when_no_real_pnpm_is_found/world.rs`

### `package/mpm-shadow/cli`

Exit status 1,
150 files and 865 hunks,
in the run whose output was written at 2026-12-01T10:09:37-05:00.
The first two runs gave 149 files and 850 hunks each.

73 of the 150 files are named for tests,
and 128 are under `src/`.

The files it would rewrite:

- `src/notices.rs`
- `src/notices_tests.rs`
- `src/shadow_identity_tests.rs`
- `src/shadow_identity/vetted_program.rs`
- `src/shim.rs`
- `src/start_retry.rs`
- `src/start_retry_tests.rs`
- `src/the_limits_this_crate_ships_tests.rs`
- `src/toolchain/across_roots_tests.rs`
- `src/toolchain/agree.rs`
- `src/toolchain/archive_install_tests.rs`
- `src/toolchain/archive_staging/leftovers_of_a_killed_install.rs`
- `src/toolchain/archive_staging_tests.rs`
- `src/toolchain/archive_staging_tests/the_words_a_failed_publish_prints_tests.rs`
- `src/toolchain/a_recovery_moves_current_before_it_removes_an_older_version_tests.rs`
- `src/toolchain/a_rustup_components_row_is_read_from_the_toolchain_its_channel_names_tests.rs`
- `src/toolchain/bin_paths_tests.rs`
- `src/toolchain/cargo_git_tests.rs`
- `src/toolchain/cargo_installs_tests.rs`
- `src/toolchain/commands/the_list_verb.rs`
- `src/toolchain/exposure/the_postinstall_steps.rs`
- `src/toolchain/fakes/the_test_rig.rs`
- `src/toolchain/fixtures.rs`
- `src/toolchain/install_archive.rs`
- `src/toolchain/install_argument_tests.rs`
- `src/toolchain/install_bin.rs`
- `src/toolchain/install_cargo.rs`
- `src/toolchain/install_rust_android/the_parts_a_rust_toolchain_lacks.rs`
- `src/toolchain/install_support.rs`
- `src/toolchain/install_support/the_artifact_row_of_this_host.rs`
- `src/toolchain/install_support/the_failure_a_run_becomes.rs`
- `src/toolchain/install_support/the_temporary_link_of_an_installer.rs`
- `src/toolchain/launcher_chain_tests.rs`
- `src/toolchain/launcher/starting_it.rs`
- `src/toolchain/load.rs`
- `src/toolchain/lock_cmd.rs`
- `src/toolchain/lock_cmd_tests.rs`
- `src/toolchain/lock_tests.rs`
- `src/toolchain/managed_losers.rs`
- `src/toolchain/managed_losers/the_plan_for_one_root.rs`
- `src/toolchain/managed_losers/whether_a_removal_empties_the_root.rs`
- `src/toolchain/manager_installs.rs`
- `src/toolchain/manager_installs_tests.rs`
- `src/toolchain/manager_installs/the_manager_answer.rs`
- `src/toolchain/manager_installs/the_plan.rs`
- `src/toolchain/manager_installs/the_plan/the_entries_it_judges.rs`
- `src/toolchain/manager_installs/the_plan/the_host_tuple_it_compares_with.rs`
- `src/toolchain/manager_installs/the_plan/the_notice_about_a_question_that_could_not_be_read.rs`
- `src/toolchain/manager_installs/the_plan/the_preview.rs`
- `src/toolchain/manager_installs/the_record.rs`
- `src/toolchain/manager_installs/the_record/the_text_of_the_file.rs`
- `src/toolchain/manager_installs/the_removal.rs`
- `src/toolchain/manager_installs/the_sentences.rs`
- `src/toolchain/manager_installs/what_a_rows_fields_name.rs`
- `src/toolchain/manager_installs/what_a_rustup_name_names.rs`
- `src/toolchain/manager_installs/what_a_rustup_name_names_tests.rs`
- `src/toolchain/manager_installs/what_nothing_records.rs`
- `src/toolchain/manager_installs/what_the_known_locks_name.rs`
- `src/toolchain/model_decode/a_declaration.rs`
- `src/toolchain/model_decode/a_lock_entry.rs`
- `src/toolchain/model_decode/the_options_a_route_takes.rs`
- `src/toolchain/observe_tests.rs`
- `src/toolchain/observe/what_a_program_prints.rs`
- `src/toolchain/observe/what_a_rustup_components_row_holds.rs`
- `src/toolchain/old_copies.rs`
- `src/toolchain/old_copies/why_the_copy_stays.rs`
- `src/toolchain/plan_insert.rs`
- `src/toolchain/plan_insert_tests.rs`
- `src/toolchain/plan_tests.rs`
- `src/toolchain/prune_cargo/kept_copies_no_known_lock_names_tests.rs`
- `src/toolchain/prune_cargo.rs`
- `src/toolchain/prune_cargo_tests.rs`
- `src/toolchain/prune_cargo/the_prune_command.rs`
- `src/toolchain/prune_cargo/the_prune_itself.rs`
- `src/toolchain/prune_cargo/the_prune_itself/the_hidden_installs_it_names.rs`
- `src/toolchain/prune_cargo/the_tool_folders_no_known_lock_names.rs`
- `src/toolchain/prune_cargo/the_tool_folders_no_known_lock_names_tests.rs`
- `src/toolchain/prune_cargo/the_version_directories_under_the_toolchain_root.rs`
- `src/toolchain/prune_cargo/what_a_failed_run_says_it_removed.rs`
- `src/toolchain/prune_cargo/what_the_known_locks_name.rs`
- `src/toolchain/published_archive.rs`
- `src/toolchain/published_archive_tests.rs`
- `src/toolchain/publish.rs`
- `src/toolchain/runner/ending_a_program_at_its_deadline.rs`
- `src/toolchain/runner/ending_a_program_at_its_deadline_tests.rs`
- `src/toolchain/runner.rs`
- `src/toolchain/runner/the_bounds_on_a_wait.rs`
- `src/toolchain/runner/the_bounds_on_a_wait_tests.rs`
- `src/toolchain/runner/the_request_and_what_a_program_answers.rs`
- `src/toolchain/runner/the_request_and_what_a_program_answers_tests.rs`
- `src/toolchain/runner/the_runner_that_starts_a_real_program_tests.rs`
- `src/toolchain/runner/the_stand_ins_the_controls_of_a_wait_share_tests.rs`
- `src/toolchain/runner/waiting_for_a_program.rs`
- `src/toolchain/runner/waiting_for_a_program_tests.rs`
- `src/toolchain/scope.rs`
- `src/toolchain/segment_tests.rs`
- `src/toolchain/status_cmd.rs`
- `src/toolchain/status_tests.rs`
- `src/toolchain/sync/preparing_the_lock.rs`
- `src/toolchain/sync.rs`
- `src/toolchain/sync_tests.rs`
- `src/toolchain/sync/the_parts_step.rs`
- `src/toolchain/sync/the_sync_itself.rs`
- `src/toolchain/the_android_marker_an_install_writes_last_tests.rs`
- `src/toolchain/the_bin_names_the_exposure_folder_can_hold.rs`
- `src/toolchain/the_bin_names_the_exposure_folder_can_hold_tests.rs`
- `src/toolchain/the_command_a_remedy_prints_tests.rs`
- `src/toolchain/the_farm_removal_spares_and_names_tests.rs`
- `src/toolchain/the_packages_a_failed_package_step_left_tests.rs`
- `src/toolchain/the_repository_rust_row_names_no_unresolved_bin_tests.rs`
- `src/toolchain/the_rust_rows_own_toolchain_holds_every_bin_it_declares_tests.rs`
- `src/toolchain/the_two_questions_end_at_their_deadline_tests.rs`
- `src/toolchain/the_version_directories_under_the_toolchain_root_tests.rs`
- `src/toolchain/tool_env_tests.rs`
- `src/toolchain/update_github_prefix_tests.rs`
- `src/toolchain/update_named_tests.rs`
- `src/toolchain/update_tests.rs`
- `src/toolchain/update/the_update_entry_points.rs`
- `src/toolchain/update/the_update_itself.rs`
- `src/toolchain/worktrees.rs`
- `src/toolchain/worktrees/the_locks_this_tool_has_read.rs`
- `src/toolchain/worktrees/the_locks_this_tool_has_read_tests.rs`
- `src/toolchain/worktrees/the_machine_wide_lock_that_is_not_there.rs`
- `src/toolchain/worktrees/the_machine_wide_lock_that_is_not_there_tests.rs`
- `src/toolchain/worktrees/the_mounts_this_process_sees.rs`
- `src/toolchain/worktrees/the_mounts_this_process_sees_tests.rs`
- `src/toolchain/worktrees/the_records_a_machine_wide_run_leaves.rs`
- `src/toolchain/worktrees/the_state_of_a_lock_that_cannot_be_read.rs`
- `tests/copied_checkout_record.rs`
- `tests/launcher.rs`
- `tests/never_start_another_shadow/shadows_that_must_not_start_each_other.rs`
- `tests/no_shipped_code_reads_the_environment_as_text.rs`
- `tests/old_copies/a_machine_wide_run_moves_the_link_when_the_record_does_not_outrank.rs`
- `tests/old_copies.rs`
- `tests/old_copies/the_printed_steps_remove_the_old_copy_machine_wide.rs`
- `tests/printed_remedy/a_machine_with_both_scopes_installed.rs`
- `tests/printed_remedy/every_command_the_source_prints_is_a_listed_site.rs`
- `tests/printed_remedy/every_sentence_names_the_scope_of_the_run_that_prints_it.rs`
- `tests/printed_remedy/the_commands_of_a_machine_wide_sentence_run_outside_every_checkout.rs`
- `tests/printed_remedy/the_global_remedy_runs_as_printed_and_clears_the_warning.rs`
- `tests/printed_remedy/the_global_sentences_run_as_printed_where_they_are_pasted.rs`
- `tests/printed_remedy/the_record_repairs_run_as_printed_where_they_are_pasted.rs`
- `tests/printed_remedy/the_warning_for_a_moved_global_lock_reaches_the_shadow.rs`
- `tests/retry_lines/read_from_a_message.rs`
- `tests/shadow_identity_copies.rs`
- `tests/shim/the_path_the_shadow_is_given.rs`
- `tests/the_lock_a_global_install_wrote_keeps_its_installs.rs`
- `tests/the_manager_installs_a_row_leaves_behind.rs`
- `tests/the_report_on_standard_output.rs`
- `tests/toolchain.rs`

### `package/search-shadow/cli`

Exit status 1,
34 files and 180 hunks,
in the run whose output was written at 2026-12-01T10:09:41-05:00,
as in both runs before it.

22 of the 34 files are named for tests,
and 27 are under `src/`.

The files it would rewrite:

- `src/cli.rs`
- `src/link_tests.rs`
- `src/output_cap/carrying_a_stop_signal.rs`
- `src/output_cap/ending_by_the_callers_signal.rs`
- `src/output_cap/passing_the_output_on.rs`
- `src/output_cap.rs`
- `src/output_cap/stopping_the_tool.rs`
- `src/output_cap/stopping_the_tool_tests.rs`
- `src/output_cap/ways_to_read_less_measured_tests.rs`
- `src/output_cap/ways_to_read_less_tests.rs`
- `src/output_cap/what_a_stopped_or_failed_run_prints_tests.rs`
- `src/policy_find_tests.rs`
- `src/policy_tests.rs`
- `src/policy_walk_tests.rs`
- `src/readable_path_tests.rs`
- `src/real_binary_tests.rs`
- `src/refused_start_tests.rs`
- `src/rg_config.rs`
- `src/rg_config_tests.rs`
- `src/rg_flags_tests.rs`
- `src/rg_refusal.rs`
- `src/shadow_identity_tests.rs`
- `src/shadow_identity/vetted_program.rs`
- `src/shim.rs`
- `src/walk_part.rs`
- `src/walk_reader.rs`
- `src/widening_flag_pair_tests.rs`
- `tests/a_candidate_the_caller_may_not_execute.rs`
- `tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs`
- `tests/never_start_another_shadow/the_arrival_marker.rs`
- `tests/shadow_identity_copies.rs`
- `tests/shim.rs`
- `tests/the_output_cap.rs`
- `tests/the_signals_a_shadowed_run_keeps.rs`

### The four counts together

297 files and 1653 hunks,
in the four crates together,
on the branch as it stands after the second merge.
## A control that the check can print nothing

The wrapper's own crate passes the same task today:
`mise run //package/git-policy/cli:format:rust -- --check` exited 0 on this branch
and printed only the task's own `$ cargo fmt --check` line.
So the four nonzero statuses above are the layout of those four crates,
not a task that always fails.

A second control shows each crate's check reads the root `rustfmt.toml`,
and that the file changes the answer.
One of `package/mpm-shadow/cli/src/shim.rs`'s bytes was formatted three ways by the pinned `rustfmt`:
from the file's own place in the crate,
from a copy outside the checkout with `--config-path` naming the root file,
and from that same copy with no configuration at all.
The first two came out byte for byte the same;
both are 597 lines and the third is 517.
So `rustfmt`'s search from a crate folder reaches the root file,
and the layout the four checks report is that file's.
The same measurement on a four-construct probe file shows what the file does to a line the formatter has not seen:
with it,
one import per line,
one parameter per line and one struct field per line;
without it,
one line each.

## The reformat of that round, and why it waited

A later round made the reformat.
This section is what this one decided about it.
Running the task without `-- --check` rewrites each of those files in place,
and the check prints nothing afterwards.
It is not run in this round,
because a dozen rounds work in these crates today and a reformat under them collides with every one:
the same lines are edited twice.
When a crate's rounds have merged,
the reformat is these two commands,
and the second one is what says it is done:

```sh
mise run //package/<crate>/cli:format:rust
mise run //package/<crate>/cli:format:rust -- --check
```

Two things a round making that reformat should expect,
neither of them measured here:

- `doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`
  recorded that the same layout grew the wrapper's code lines 1.472 times
  and put 262 of its files over the linter's 300-line budget,
  so some of these 290 files will need splitting as that decision asks.
- A file rewritten whole costs any open branch that touches it a conflict,
  which is the reason the reformat waits for those branches in the first place.

## What this record rests on

- The twelve exit statuses and the twelve counts:
  the checks of 2026-12-01T09:37:36-05:00 to 10:09:41-05:00,
  read with the two commands above.
- The branch each run measured:
  the branch cut at `2596e7fd4b`,
  then the same branch after `origin/main` at `a6a8b97f7f` was merged into it,
  then after `origin/main` at `7052521042` was merged into it.
- The wrapper's crate passing:
  the same task through the same command on this branch,
  exit status 0.
- The layout being read from the root file:
  the three arms described in "A control that the check can print nothing",
  the first two of which are the same bytes.
- That no line of the outputs says a configuration file was not found:
  `rg --ignore-case 'config|ignor|not found|unstable'` over each output,
  whose only matches are lines of the diffs themselves.
- The need for a nightly `rustfmt`:
  `rustfmt --version` printed `rustfmt 1.12.0-nightly (2be539647f 2026-11-29)`
  through `mise exec` in one of the four package folders,
  and the lock's `rust` row is `nightly-2026-11-30`.
- The wrapper's guide,
  the wrapper's task and the root file:
  quoted lines copied from the three files and checked against them.

Not measured:

- whether a round in any of these crates ran `cargo fmt` by hand before its last edit,
  so which merge left each file unformatted is not claimed here;
- what the reformat does to token content,
  line counts and the linter's budget in these crates,
  which the reformat's own round measures.

## The reformat is made

Recorded 2026-12-02.
The round for issue 6877 ran each crate's `format:rust` task once,
committed its output alone per crate,
and changed no line by hand.
It began after the rounds working in these crates had merged,
so that no round has to merge a whole-file reformat into its work.

The formatter was the one measured above,
`rustfmt 1.12.0-nightly (2be539647f 2026-11-29)`,
which is the lock's `nightly-2026-11-30` row,
read with `mise exec -- cargo fmt --version` in one of the four package folders.

Each crate holds its own commit,
and each commit's own message names the files in it:

- `package/cargo-shadow/cli`:
  the check exited 1 with 118 files and 646 hunks before,
  `7a3f027ca7` holds the formatter's output,
  and the check and the clippy task both exit 0 after it.
- `package/mpm-shadow/cli`:
  exit 1 with 168 files and 917 hunks before,
  `9a8cfa9b63`,
  both exit 0 after.
- `package/pnpm-shadow/cli`:
  exit 1 with 12 files and 73 hunks before,
  `25f292e3c8`,
  both exit 0 after.
- `package/search-shadow/cli`:
  exit 1 with 40 files and 231 hunks before,
  `d7575e6a7c`,
  both exit 0 after.

Nothing but layout changed,
and it was shown two ways.
The pinned `rustfmt` was run on each file as the commit's parent holds it,
with the root `rustfmt.toml` and `skip_children`,
and its output was compared byte for byte with the file the commit holds.
The two are equal in all 338 files,
so each commit holds exactly what the formatter writes.

Read as a diff,
the run of `git diff --ignore-all-space --ignore-blank-lines` over those files holds two classes:
a moved whole item,
which is a `use` item or a `mod` declaration rustfmt sorts,
or a re-wrap of the same bytes onto other lines.
The first class is 317 of the 338 files.
The second class is a body the formatter bracketed,
which is a match arm or an `if` guard whose body moves onto its own lines and gains `{` and `}`.
So the whole of what is not a move and not a re-wrap is that second class.
That is 21 files in all:

- 17 of `cargo-shadow`'s 118 files and 101 without it;
- 10 of `mpm-shadow`'s 168 and 158 without it;
- 5 of `search-shadow`'s 40 and 35 without it;
- none of `pnpm-shadow`'s 12.

Each crate's commit names its own list of them.

The four copies of each file the crates share are still byte for byte the same:
the files of `src/shadow_identity/`,
and each of these three.

- `src/shadow_identity.rs`
- `src/shadow_identity_tests.rs`
- `tests/shadow_identity_copies.rs`

Each of the 11 files is one blob in all four crates,
read with `git hash-object` before and after.
Three of the 11 moved to a new blob,
because each was in every crate's rewrite list,
and identical bytes formatted by one formatter give identical bytes.

Two files crossed the linter's 300-code-line budget because of the reformat,
measured with the repository linter:

- `package/cargo-shadow/cli/src/control_group_sweep.rs`,
  at 301 code lines;
- `package/mpm-shadow/cli/src/toolchain/archive_staging/leftovers_of_a_killed_install.rs`,
  also at 301 code lines.

Both are over by one line,
and the owner's decision above has them split by role in a round of their own.
This round made no hand-written change,
so it did not split them.

The repository linter's closure rule could not run:
`cargo dylint` fails to build that library on the pinned compiler,
with `rustc_session::config::ErrorOutputType` no longer resolving (E0603).
So the linter exits 2 for every crate,
as it did before the reformat.
What it does report is unchanged,
and these are the four counts before the reformat:

- 2140 findings in `cargo-shadow`
- 1349 in `mpm-shadow`
- 530 in `pnpm-shadow`
- 272 in `search-shadow`

Each of the first two gained one finding after it,
and that finding is the `rust/max-lines` finding named above,
reported at a line the reformat moved.

What this section rests on:
the four commits' own numbers,
the formatter-equality comparison named above,
the two blob-identity tables,
and the linter's output read per crate before and after.

Not measured by it:
what the reformat does to token content beyond the classes named,
and whether any round still in flight in these crates has to merge a reformat into its work.

## What is open

- The reformat of the four crates is made;
  the section above names the four commits.
  The counts above are what the decision to run it weighed.
- One commit message on this branch is inaccurate in a way its own body can be read past,
  and it was not amended because the commit was pushed before the mistake was seen:
  `379ffae0a5` prints its check as `mise run //package/<crate>/cli:format:rust --- --check`,
  where the task takes `-- --check`;
  this record's own commands carry the right text,
  and this branch's later commits hold the corrected command.
- This record closes no issue on its own.
  The commit that adds it closes issue 6877,
  and its message says which sentences of that issue's "Done means" hold
  and which one is the merge owner's rather than this branch's.
