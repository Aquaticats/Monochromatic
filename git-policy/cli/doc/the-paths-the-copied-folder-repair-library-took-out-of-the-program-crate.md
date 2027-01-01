# The paths the copied-folder repair library took out of the program crate

Unapproved and non-final:
this page is the lift's own record of where each file went,
written by the round that moved them,
with the owner's veto open.
Every path here is read from the repository's top level.

The last lift of the crate split's round 11 took the library `fix-packages-after-copying-a-folder`
out of `package/git-policy/cli`,
and into `package/fix-packages-after-copying-a-folder/core-rust`
as `monochromatic-fix-packages-after-copying-a-folder`
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Which libraries are lifted").
The placement data gives every one of its files the one target folder `repairing_installed_packages`,
so the old path named the source folder the file stood in,
and the new path names that target folder inside the package.

A record that cites an old path keeps its words,
as rule `WR6` requires,
and this page is where a reader of such a citation is sent.

## Each file, by the path it stood at and the path it stands at now

```text
src/repair/package_repair.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair.rs
src/repair/package_repair_cargo.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_cargo.rs
src/repair/package_repair_cargo_build_state_plan.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_cargo_build_state_plan.rs
src/repair/package_repair_cargo_clean_arguments.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_cargo_clean_arguments.rs
src/repair/package_repair_cargo_concurrent.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_cargo_concurrent.rs
src/repair/package_repair_cargo_concurrent_tests.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_cargo_concurrent_tests.rs
src/repair/package_repair_cargo_jobs.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_cargo_jobs.rs
src/repair/package_repair_cargo_lock.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_cargo_lock.rs
src/repair/package_repair_cargo_lock_keeping_the_bytes.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_cargo_lock_keeping_the_bytes.rs
src/repair/package_repair_cargo_lock_names.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_cargo_lock_names.rs
src/repair/package_repair_cargo_lock_never_replacing.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_cargo_lock_never_replacing.rs
src/repair/package_repair_cargo_one_workspace.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_cargo_one_workspace.rs
src/repair/package_repair_cargo_workspaces.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_cargo_workspaces.rs
src/repair/package_repair_command.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_command.rs
src/repair/package_repair_command_answers.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_command_answers.rs
src/repair/package_repair_command_finding_the_program.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_command_finding_the_program.rs
src/repair/package_repair_command_the_childs_end.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_command_the_childs_end.rs
src/repair/package_repair_command_words.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_command_words.rs
src/repair/package_repair_pnpm.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_pnpm.rs
src/repair/package_repair_prewarm_entry.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_entry.rs
src/repair/package_repair_prewarm_entry_tests.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_entry_tests.rs
src/repair/package_repair_prewarm_job_filling.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_job_filling.rs
src/repair/package_repair_prewarm_job_names.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_job_names.rs
src/repair/package_repair_prewarm_job_staged_state.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_job_staged_state.rs
src/repair/package_repair_relink_here.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_relink_here.rs
src/repair/package_repair_relink_words.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_relink_words.rs
src/repair/package_repair_relink_words_tests.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_relink_words_tests.rs
src/repair/package_repair_report.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_report.rs
src/repair/package_repair_report_tests.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_report_tests.rs
src/repair/package_repair_request.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_request.rs
src/repair/package_repair_start.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_start.rs
src/repair/package_repair_start_gate.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_start_gate.rs
src/repair/package_repair_step_times.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_step_times.rs
src/repair/package_repair_the_programs_own_part.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_the_programs_own_part.rs
src/repair/package_repair_toolchain.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_toolchain.rs
src/repair/package_repair_toolchain_copy_removal.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_toolchain_copy_removal.rs
src/repair/package_repair_toolchain_copy_removal_tests.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_toolchain_copy_removal_tests.rs
src/repair/package_repair_toolchain_install.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_toolchain_install.rs
src/repair/package_repair_toolchain_launcher_records.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_toolchain_launcher_records.rs
src/repair/package_repair_toolchain_names_and_bounds.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_toolchain_names_and_bounds.rs
src/repair/package_repair_toolchain_object_identity.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_toolchain_object_identity.rs
src/repair/package_repair_touches_only_its_own_worktree.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_touches_only_its_own_worktree.rs
src/repair/package_repair_tree_clone.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_tree_clone.rs
src/repair/package_repair_tree_clone_entries_and_places.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_tree_clone_entries_and_places.rs
src/repair/package_repair_tree_clone_placing.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_tree_clone_placing.rs
src/repair/package_repair_tree_clone_walk.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_tree_clone_walk.rs
src/repair/the_commands_a_repair_prints.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/the_commands_a_repair_prints.rs
src/worktree/shell_quote.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/quoting_bytes_for_a_shell_command.rs
src/worktree/shell_quote_tests.rs  ->  package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/quoting_bytes_for_a_shell_command_tests.rs
```

## What else the lift wrote

- The package's own `Cargo.toml`,
  `Cargo.lock`,
  `README.md`,
  `mise.toml`,
  `LICENSES/` folder,
  and its two layout allow lists stand beside the folder,
  at `package/fix-packages-after-copying-a-folder/core-rust/`.
- `src/repairing_installed_packages/mod.rs` is the folder's index:
  it declares the library's modules and lists its release files in dependency order.
- `src/lib.rs` declares the one folder.

## The two names the lift changed

- `src/worktree/shell_quote.rs` was the one spelling of a path or a word inside a command a person reads,
  and its row names it `quoting_bytes_for_a_shell_command`,
  because a library may name no worktree of the program it repairs.
  Its sidecar followed it and is `quoting_bytes_for_a_shell_command_tests.rs`.
- The five `package_repair_toolchain_*` children and `package_repair_cargo_jobs` kept their names
  but are still declared by the file that owns them,
  with the `#[path]` lines they had.
