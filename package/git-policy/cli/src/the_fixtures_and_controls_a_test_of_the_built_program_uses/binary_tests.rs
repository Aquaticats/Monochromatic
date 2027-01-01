//! What:
//!  Consumer-level controls that start the built native executable.
//! Why:
//!  Forwarding,
//!  self-exclusion,
//!  policy decisions and refusals are promises about the program a caller runs as `git`,
//!  so they are checked through that program against real Git 2.56.0,
//!  never only through library functions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const wrapped = spawnSync(join(fixture, 'bin/git'), ['--version'], { env });
//! ```
#![cfg(unix)]

use monochromatic_empty_home as _;

/// Fixtures and bounded process helpers shared by every binary-level control.
/// Whether the guest loaded the AppArmor `zed` profile in enforce mode.
/// The suite installs it so the root half runs under the same rules as the workstation.
pub fn zfs_zed_profile_is_enforced() -> bool {
    if std::env::var_os("CLI_GIT_ZFS_ADD_GUEST").is_none()
        && std::env::var_os("CLI_GIT_ZFS_SWEEP_GUEST").is_none()
    {
        return false;
    }
    return std::fs::read_to_string("/sys/kernel/security/apparmor/profiles")
        .map(|text| return text.lines().any(|line| return line == "zed (enforce)"))
        .unwrap_or(false);
}

#[path = "binary_support.rs"]
mod support;

/// A pipe whose ends are closed on `exec`,
/// and the path of a pseudo-terminal's slave side,
/// in the call each system needs.
#[path = "binary_support_pipes_and_pseudo_terminals.rs"]
mod support_pipes_and_pseudo_terminals;

/// Running a command in a fixture and reading what its caller saw:
/// real Git under the bound of one fixture command,
/// a repository with one empty commit,
/// the wrapper and a direct run,
/// and the exit status and two streams a finished command left.
#[path = "binary_support_running_a_command_and_reading_the_answer.rs"]
mod support_running_a_command_and_reading_the_answer;

/// A machine a control of the earlier release's units is made on:
/// one repository whose single file is committed and then edited,
/// a short runtime directory,
/// the subject of the newest commit,
/// and the removal of both however the control ends.
#[path = "binary_support_an_edited_repository_with_a_short_runtime_directory.rs"]
mod binary_support_an_edited_repository_with_a_short_runtime_directory;

/// The unit files the releases before this one left on a machine,
/// written once and included here by `#[path]`
/// as the unit tests include it:
/// the folder they were written in,
/// and the two names of the shared service,
/// as that release spelled them.
#[path = "../the_background_commit_helper/the_unit_files_an_earlier_release_left/the_unit_files_an_earlier_release_left.rs"]
mod the_unit_files_an_earlier_release_left;

/// What:
/// Bring the clone mount and removal modules into this test crate's root.
/// Why:
/// The planted plan is also compiled inside the library.
/// Its `crate::` paths reach the same writers here without an alias in the library index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makingAndMountingAWorktreeClone, removingAWorktreeClone } from './git-policy-cli.ts';
/// ```
use git_policy_cli::{
    making_and_mounting_a_worktree_clone,
    removing_a_worktree_clone_and_settling_what_it_leaves,
    waits_logs_names_and_checksums_used_everywhere,
};

/// The destruction plan a control plants,
/// published by the removal's own writer;
/// the same file the unit tests use,
/// which this crate includes because the library's own modules are private to it.
#[path = "../removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/the_destruction_plan_a_control_plants.rs"]
mod the_destruction_plan_a_control_plants;

/// The processes still in a helper's process group,
/// and the leaders' own read of this process's ancestry.
#[path = "binary_support_process_group_members.rs"]
mod support_process_group_members;

/// The real Git processes still at work in one fixture repository,
/// and the wait until none is left before a verdict on the repository is taken.
#[path = "binary_support_git_processes_of_a_repository.rs"]
mod support_git_processes_of_a_repository;

/// A standard error nobody drains,
/// the bounded wait for a command given one,
/// and the bytes still waiting in it.
#[path = "binary_support_a_full_standard_error.rs"]
mod support_a_full_standard_error;

/// The executable,
/// words and runtime directory a fixture's service starts with,
/// the two roads to this machine's journal it is kept off,
/// and the manager's restart.
#[path = "binary_support_fixture_service_start.rs"]
mod support_fixture_service_start;

/// The control that a fixture's service reaches neither road to this machine's journal,
/// and that the service still says its words where a control reads them.
#[path = "binary_support_fixture_service_start_tests.rs"]
mod support_fixture_service_start_guard;

/// Ending the programs that run from a fixture's own folder,
/// the commit services its commands started among them.
#[path = "binary_support_fixture_ends_started_services.rs"]
mod support_fixture_ends_started_services;

/// The control that a fixture which ends leaves no commit service its commands started.
#[path = "binary_support_fixture_ends_started_services_tests.rs"]
mod support_fixture_ends_started_services_guard;

/// Holding a wrapped commit between its preparation and its landing,
/// and landing another session's commit in that window.
#[path = "binary_hold_at_prepare_support.rs"]
mod hold_at_prepare;

/// The names of the two programs a control starts and the time bound every wrapped command runs under.
#[path = "binary_support_program_names_and_time_bound.rs"]
mod support_program_names_and_time_bound;

/// The real `git-lfs` a control proves the upload against,
/// and what a control does in a run that has none.
#[path = "../the_real_git_and_the_stand_ins_a_control_starts/real_git_lfs_the_run_requires.rs"]
mod real_git_lfs_the_run_requires;

/// The native Git command a control starts,
/// its bound,
/// and the read that keeps its streams in files.
#[path = "binary_support_native_git_command.rs"]
mod support_native_git_command;

/// The names a wrapped command left behind in a repository's two scratch places,
/// waited for within a bound.
#[path = "binary_support_scratch_left_behind.rs"]
mod support_scratch_left_behind;

/// The limits a control puts on a fixture service process,
/// and how it applies them.
#[path = "binary_support_resource_limits.rs"]
mod support_resource_limits;

/// The fixture of a control and the resident service process it may start.
#[path = "binary_support_fixture_service.rs"]
pub(crate) mod support_fixture_service;

/// The services that fixture holds,
/// one for each worktree under it,
/// and the acts that start one,
/// stop them all and forget the ones that ended.
#[path = "binary_support_fixture_services_of_the_worktrees.rs"]
mod support_fixture_services_of_the_worktrees;

/// The folder a binary control's sockets stand in,
/// and the short runtime directory one of them holds.
#[path = "binary_support_socket_folders.rs"]
mod support_socket_folders;

/// How a fixture tells that its service is at work and that it is ready.
#[path = "binary_support_fixture_service_readiness.rs"]
mod support_fixture_service_readiness;

/// The controls of the wait for an ended service's address to fall silent:
/// a service outside the fixture's list that serves,
/// and a dying service that is still waited out.
#[path = "binary_support_fixture_service_readiness_tests.rs"]
mod support_fixture_service_readiness_guard;

/// What a fixture's services write on their standard error:
/// the pipe that keeps it while they run,
/// and the end of it that a failure carries.
#[path = "binary_support_fixture_service_log.rs"]
mod support_fixture_service_log;

/// Making and removing the disposable directory of a fixture and the wrapper link inside it.
#[path = "binary_support_fixture_directories.rs"]
pub(crate) mod support_fixture_directories;

/// The wait for the after-commit work a landed commit leaves to the commit service:
/// the folders a record of its queue is in flight in,
/// the step a control installs to move one between two reads,
/// and the listing a failure names.
#[path = "binary_support_observation_waiting_for_the_after_commit_work.rs"]
mod support_observation_waiting_for_the_after_commit_work;

/// Running a wrapped command with a time bound and reading what it did.
#[path = "binary_support_observation.rs"]
mod support_observation;

/// The installed ZED history event's name in this control's own folder,
/// and the words the other root modes are reached through.
#[path = "binary_support_installed_name.rs"]
mod support_installed_name;

/// What a wait under a bound answers with:
/// the two bounds a command's own line gives it,
/// who ended it,
/// and the sentence a refused answer prints.
#[path = "binary_support_observation_bound_what_the_wait_answers_with.rs"]
mod support_observation_bound_what_the_wait_answers_with;

/// The exit this wait reads,
/// whether the line's own bound ended it,
/// and how much of the bound is left from the command's own start.
#[path = "binary_support_observation_bound_the_exit_and_the_remaining_bound.rs"]
mod support_observation_bound_the_exit_and_the_remaining_bound;

/// The bound one observed command is given,
/// who ended it,
/// and the two pipes its output came through.
#[path = "binary_support_observation_bound.rs"]
mod support_observation_bound;

/// The one place a control says that it needs a btrfs fixture root,
/// and what it does where there is none.
#[path = "binary_support_btrfs_controls.rs"]
mod support_btrfs_controls;

/// The one place a control says that it needs a ZFS fixture root,
/// the ZFS fixture's datasets and mounted clone,
/// and the pool's block-clone counters.
#[path = "binary_support_zfs_controls.rs"]
mod support_zfs_controls;

/// The one place a control says that it needs a fixture root on which a file can be reflinked,
/// which a btrfs host,
/// a ZFS host and an XFS host with reflink answer.
#[path = "binary_support_reflink_controls.rs"]
mod support_reflink_controls;

/// The one place a control asks whether the fixture root's filesystem gives the clone rung's whole-tree limit a value,
/// and what it does where the project's answer gives none.
#[path = "binary_support_whole_tree_limit_controls.rs"]
mod support_whole_tree_limit_controls;

/// The physical address of a file's first extent,
/// which two files share when one is a clone of the other.
#[path = "binary_support_first_physical_extent.rs"]
mod support_first_physical_extent;

/// The clock ticks one process used,
/// summed over every thread of it,
/// and the two moments a listing and its reading are.
#[path = "binary_support_process_cpu_counters.rs"]
mod support_process_cpu_counters;

/// The filling of a new worktree's copied build state,
/// what became of it,
/// and the ending a control may give its clean.
#[path = "binary_support_package_filling.rs"]
mod support_package_filling;

/// The moves a filling's record makes between the states of one work directory,
/// the order a look at that queue reads them in,
/// and the watch that says whether the queue moved while a look read.
#[path = "binary_support_a_fillings_record_moves.rs"]
mod support_a_fillings_record_moves;

/// The numbers the hang guard judges by:
/// how long a tree may show nothing,
/// how much processor time it may use,
/// how long the backstop waits,
/// how often the monitor looks and how long a kill may stay unclaimed.
#[path = "binary_supervisor_limits.rs"]
mod supervisor_limits;

/// The judgement of one watched command:
/// what its last look showed,
/// since when nothing moved,
/// and the reason that ends it.
#[path = "binary_supervisor_judge.rs"]
mod supervisor_judge;

/// The one registry of watched commands this process keeps,
/// and the holds a thread takes on a command's entry.
#[path = "binary_supervisor_registry.rs"]
mod supervisor_registry;

/// The record of a command the monitor ended,
/// and the abort and exit status of a record nobody claims.
#[path = "binary_supervisor_kills.rs"]
mod supervisor_kills;

/// Which commands run under the shared bound every test shares.
#[path = "binary_supervisor_shared_bound_commands.rs"]
mod supervisor_shared_bound_commands;

/// What a control may ask about one watched command:
/// whether it is watched,
/// how many looks found it waiting for the disk,
/// and how many looks it has had.
#[path = "binary_supervisor_what_the_monitor_saw.rs"]
mod supervisor_what_the_monitor_saw;

/// The monitor thread,
/// which finds the shared-bound commands and ends the ones the judge gives a reason for.
#[path = "binary_supervisor_monitor.rs"]
mod supervisor_monitor;

/// The hang guard:
/// a thread that ends a wrapped command whose process tree shows no progress or burns too much processor time,
/// and the parts above re-exported so every control keeps naming them through this one module.
#[path = "binary_supervisor.rs"]
mod supervisor;

/// The readers of `/proc` the hang guard judges by:
/// stat,
/// io,
/// every task's state,
/// the tree,
/// and one look at it.
#[path = "binary_supervisor_proc.rs"]
mod supervisor_proc;

/// The pinned identity of a process the hang guard may signal,
/// and the ending of a tree through those identities.
#[path = "binary_supervisor_pin.rs"]
mod supervisor_pin;

/// The supervisor's judge,
/// readers and monitor,
/// and real commands that loop,
/// deadlock,
/// wait and crawl.
#[path = "binary_supervisor_tests.rs"]
mod supervisor_guard;

/// The one copy of the built executable per build that fixtures on another filesystem link.
#[path = "binary_wrapper_store.rs"]
mod wrapper_store;

/// The wait one caller makes for a copy another caller is writing:
/// the stored name it looks for,
/// the copies in progress it reads,
/// and the three ways the wait can end.
#[path = "binary_support_wrapper_store_waiting_for_a_publisher.rs"]
mod support_wrapper_store_waiting_for_a_publisher;

/// The stored copy's name,
/// its lock-free publish,
/// its pruning and the sharing of one wrapper file by fixtures.
#[path = "binary_wrapper_store_tests.rs"]
mod wrapper_store_guard;

/// Where fixtures live and that they go away however their test ends.
#[path = "binary_fixture_tests.rs"]
mod fixture_guard;

/// The readers of one process's processor time:
/// a thread that ends between the listing and its own read is no process that ended,
/// and the sum over live threads falls where the process-wide number does not.
#[path = "binary_support_process_cpu_counters_tests.rs"]
mod process_cpu_counters_guard;

/// The ending a run gives a filling's clean:
/// it is the signal the runner words as one it did not send,
/// and every other run reaches the real Cargo.
#[path = "binary_support_package_filling_tests.rs"]
mod package_filling_guard;

/// Exact forwarding of arguments,
///  streams,
///  exit codes,
///  signals and environment.
#[path = "binary_forwarding_tests.rs"]
mod forwarding;

/// The lines added after Git's answer to `--version`,
/// `-v`,
/// `--help` and `-h`.
#[path = "binary_announced_tests.rs"]
mod announced;

/// Wrapper self-exclusion and recursion prevention on PATH.
#[path = "binary_resolution_tests.rs"]
mod resolution;

/// The wrapper never starts itself as Git:
/// launchers,
/// links,
/// copies and other releases behind counting stand-ins.
#[path = "binary_never_self_start_tests.rs"]
mod never_self_start;

/// With no real Git after the wrapper on `PATH`,
/// the wrapper falls back to the Git its commit service was set up with
///  when that record passes the `PATH` candidate checks,
/// and otherwise keeps its stop.
#[path = "binary_installed_git_fallback_tests.rs"]
mod installed_git_fallback;

/// Configuration loading and the read-only fast path.
#[path = "binary_policy_tests.rs"]
mod policy;

/// Wrapper controls,
///  escape hatches and commands Git refuses.
#[path = "binary_controls_tests.rs"]
mod controls;

/// The refusal frontier:
///  commands that need work this executable does not do.
#[path = "binary_frontier_tests.rs"]
mod frontier;

/// The pre-forward built-in policies and the fixed transforms.
#[path = "binary_builtin_tests.rs"]
mod builtin;

/// The optional name-description policy:
///  a short branch or worktree name is refused and makes nothing,
///  and the policy runs only where a repository lists it.
#[path = "binary_name_description_tests.rs"]
mod name_description;

/// The optional worktree-place policy:
///  an add or move outside the repository's place is refused and makes nothing,
///  and the policy runs only where a repository lists it.
#[path = "binary_worktree_place_tests.rs"]
mod worktree_place;

/// The optional forced-push policy:
///  every force spelling that targets `main` is refused with its opt-out,
///  other refs and deletions pass,
///  and an unforced push starts no extra Git.
#[path = "binary_forced_push_tests.rs"]
mod forced_push;

/// A fetch or pull that would cut the history every linked worktree shares:
///  each spelling is refused with its opt-out,
///  and where nothing is shared it passes.
#[path = "binary_shallow_fetch_tests.rs"]
mod shallow_fetch;

/// A repository whose wrapper state stands under this account's home:
///  a command from a throwaway home is refused with its variable and both ways out,
///  and its opt-out and a throwaway repository pass.
#[path = "binary_real_home_tests.rs"]
mod real_home;

/// The command a Git alias really runs,
///  compared with the command real Git runs for the same configuration.
#[path = "binary_alias_expansion_tests.rs"]
mod alias_expansion;

/// A word that names no command goes to Git with autocorrection switched off,
///  so the command Git guessed never runs and the edit the person made stands.
#[path = "binary_autocorrection_tests.rs"]
mod autocorrection;

/// Every place a guarded command behind a `!` alias acts in:
///  the files of the worktree its words name,
///  and the index and `HEAD` of the repository Git's exported `GIT_DIR` keeps.
#[path = "binary_shell_alias_acts_in_two_places_tests.rs"]
mod shell_alias_acts_in_two_places;

/// Taking one side of a conflicted file during a merge,
/// rebase,
/// cherry-pick or revert:
/// what is refused by name,
/// that nothing is saved,
/// and conflicted paths only.
#[path = "binary_conflict_side_tests.rs"]
mod conflict_side;

/// Every command form that can discard uncommitted state:
/// rejected,
/// allowed in a clean linked worktree,
/// or hatched.
/// A `git checkout` that overwrites is the one form a main worktree runs while its status lists nothing.
#[path = "binary_discard_tests.rs"]
mod discard;

/// The remote settings every worktree of a repository shares:
/// refused from a linked worktree,
/// unchanged in the main checkout,
/// and readable everywhere.
#[path = "binary_shared_remote_tests.rs"]
mod shared_remote;

/// A clone made with `--no-checkout` has no index file,
/// and the guard of uncommitted work lets its first checkout run.
#[path = "binary_no_checkout_clone_tests.rs"]
mod no_checkout_clone;

/// A clone a build script made in its own output directory belongs to the build step,
/// so the guard of uncommitted work exempts it.
#[path = "binary_build_script_clone_tests.rs"]
mod build_script_clone;

/// The worktree guard's cache-folder exemption from chromapm's answer,
///  asked only when a guarded command needs it.
#[path = "binary_worktree_guard_cache_folders_tests.rs"]
mod worktree_guard_cache_folders;

/// The hints of blocks outside the discard guard reach the caller beside an unchanged message.
#[path = "binary_hint_tests.rs"]
mod hints;

/// Every command a message prints as a remedy runs as printed,
/// in the state that prints it.
#[path = "binary_printed_remedies_tests.rs"]
mod printed_remedies;

/// `markdown/autofix` with the linter built from this repository,
///  a missing one and a failing one.
#[path = "binary_markdown_tests.rs"]
mod markdown;

/// `pathBytes` and `changedPathBytes` for a file whose name is not UTF-8.
#[path = "binary_event_path_tests.rs"]
mod event_path;

/// The program under its new name and its earlier names:
/// the command word,
/// the settings file and the kept folders.
#[path = "binary_program_rename_tests.rs"]
mod program_rename_guard;

/// `git monochromatic-git-policy-cli convert-worktree-to-subvolume` started the way a person starts it,
/// with no forward-target variable.
#[path = "binary_convert_tests.rs"]
mod convert;
/// The `git monochromatic-git-policy-cli` management namespace.
#[path = "binary_management_tests.rs"]
mod management;
/// `git monochromatic-git-policy-cli migrate-to-subvolume` and the doctor's filesystem section through the executable.
#[path = "binary_subvolume_tests.rs"]
mod subvolume;

#[path = "binary_coordination_tests.rs"]
mod coordination;
/// The dependent-version policy on direct check and fix.
#[path = "binary_dependent_version_tests.rs"]
mod dependent_version;
/// No external hook runs,
/// and configured hooks are reported.
#[path = "binary_external_hook_tests.rs"]
mod external_hooks;

/// A merge over a file whose mode the person set:
/// the merge writes the mode real Git writes for the entry,
/// a path the merge leaves alone keeps the mode they set,
/// and a path the merge deletes while their file stays keeps every bit the capture read.
#[path = "binary_merge_mode_tests.rs"]
mod merge_mode;

/// A true merge in a checkout whose index holds another session's staged work:
/// equal to native Git's merge on a clean copy,
/// nothing of the other work disturbed,
/// refusals that change nothing,
/// and recovery after a kill.
/// A merge saved behind a held `index.lock` leaves one record,
/// and what later commands print and do with it,
/// the two records an earlier release left included.
#[path = "binary_merge_saved_behind_index_lock_records_tests.rs"]
mod merge_saved_behind_index_lock_records;

#[path = "binary_merge_isolation_tests.rs"]
mod merge_isolation;

/// A merge saved behind a held `index.lock` whose target moves before the lock is free:
/// made again on the moved target,
/// or named in the worktree of the merged branch.
#[path = "binary_merge_saved_then_target_moved_tests.rs"]
mod merge_saved_then_target_moved;

#[path = "binary_merge_at_once_endings_tests.rs"]
mod merge_at_once_endings;

/// Built files in conflict are rebuilt by the configured task and taken into the merge,
/// while a failed task or one writing other files is a real conflict.
#[path = "binary_built_files_in_conflict_tests.rs"]
mod built_files_in_conflict;
/// Two merges at once in one checkout whose checkout writes overlap:
/// the index equals the branch and both merges land.
#[path = "binary_merge_at_once_index_tests.rs"]
mod merge_at_once_index;

/// A merge that meets another merge installing in the same worktree past its bound:
/// saved on a side ref,
/// and landed by the next command.
#[path = "binary_merge_saved_behind_an_install_tests.rs"]
mod merge_saved_behind_an_install;

/// A commit of named paths that arrives while an isolated merge is part-way installed:
/// it lands,
/// the merge lands on the head it made,
/// and the index equals the branch.
#[path = "binary_merge_commit_during_install_tests.rs"]
mod merge_commit_during_install;

/// A merge over the person's own unsaved or staged work in the paths it changes:
/// the merge lands,
/// their bytes are carried forward,
/// a conflict keeps both sides in the file,
/// and a kill at each step of the carry leaves either the checkout as it was or the whole result.
#[path = "binary_merge_carries_edits_tests.rs"]
mod merge_carries_edits;

/// A conflicting merge in a linked worktree beside uncommitted work in a file it does not touch:
/// the conflict is recorded as Git records it,
/// and the other file stays as it was.
#[path = "binary_merge_conflict_beside_staged_work_tests.rs"]
mod merge_conflict_beside_staged_work;

/// The kill controls of the carry:
/// one phase per step of the carry,
/// and the next command's recovery.
#[path = "binary_merge_carries_edits_kill_tests.rs"]
mod merge_carries_edits_kill;

/// Another command landing a commit on the branch while a landed merge still carries:
/// the later commit stands,
/// and the person's work is merged onto the branch as it is now.
#[path = "binary_merge_carries_edits_moved_tests.rs"]
mod merge_carries_edits_moved;

/// A lock another program takes in the window between a merge's look at the index and its last step:
/// the merge saved behind a live holder,
/// and a lock a killed Git left cleared so the merge lands.
#[path = "binary_merge_lock_after_the_clear_tests.rs"]
mod merge_lock_after_the_clear;

/// The branch moving between a merge's preparation and its landing,
/// while another command holds the index:
/// the merge refuses instead of saving itself,
/// and the next run lands it on the branch as it is now.
#[path = "binary_merge_the_branch_moved_before_its_save_tests.rs"]
mod merge_the_branch_moved_before_its_save;

/// The word-level second merge pass after a merge,
/// rebase,
/// cherry-pick or revert that Git stops with a conflict.
#[path = "binary_word_merge_tests.rs"]
mod word_merge;

/// The stand-in Git that holds the second pass at its own attribute query,
/// so a control of the pass acts inside the pass itself.
#[path = "binary_word_merge_pass_gate.rs"]
mod word_merge_pass_gate;

/// The gate's own control:
/// a command that never asks for the attribute leaves the control woken by the command's end.
#[path = "binary_word_merge_pass_gate_tests.rs"]
mod word_merge_pass_gate_guard;

/// The finish after the second pass:
/// the operation ends like a clean run,
/// and `--no-commit`,
/// `--squash` and `--edit` stop it.
#[path = "binary_word_merge_finish_tests.rs"]
mod word_merge_finish;

/// The harness that acts on a repository when a running command shows a line on standard error.
#[path = "binary_held_lock_support.rs"]
mod held_lock_support;

/// A `git pull` that merges:
/// completed in isolation like `git merge`,
/// and every other pull left to native Git.
#[path = "binary_pull_isolation_tests.rs"]
mod pull_isolation;

/// A merge that waits for a held `index.lock` and lands on a branch that moved underneath it.
#[path = "binary_merge_never_fails_tests.rs"]
mod merge_never_fails;

/// An `index.lock` that stands before a command begins:
/// removed when nothing holds it,
/// left alone otherwise.
#[path = "binary_dead_index_lock_tests.rs"]
mod dead_index_lock;

/// An empty `index.lock` that stands without a living Git of this checkout,
/// met by the real commit service and by forwarded commands while it runs.
#[path = "binary_dead_index_lock_while_the_service_lands_tests.rs"]
mod dead_index_lock_while_the_service_lands;

/// The lines a merge prints about a path it kept whole,
/// and the commands in them,
/// run as the person's shell reads them.
#[path = "binary_merge_notice_tests.rs"]
mod merge_notice;

/// Real commits through the transaction:
/// landing,
/// policies,
/// replay and conflict.
#[path = "binary_commit_tests.rs"]
mod commit;

/// The commit forms real Git refuses,
/// each refused with Git's own status and words.
#[path = "binary_commit_form_refusal_tests.rs"]
mod commit_form_refusal;

/// Every message route refuses a closing word before an issue reference.
#[path = "binary_commit_message_closing_keyword_tests.rs"]
mod commit_message_closing_keyword;

/// A commit whose policies correct many files at once:
/// one blob write and one entry write for the pass,
/// and the corrected tree in both the commit and the worktree.
#[path = "binary_correction_pass_tests.rs"]
mod correction_pass;

/// Every commit shape issue 6358 names lands the same tree and the same parent as real Git's own commit of the same
/// change set,
/// and a path an ignore rule covers is refused or taken exactly as before.
#[path = "binary_commit_shape_tree_tests.rs"]
mod commit_shape_tree;

/// A named commit takes every named file whose content the rules of this commit rewrite,
/// with a changed `.gitattributes` in the commit or in the worktree above a named path.
#[path = "binary_commit_changed_attributes_tests.rs"]
mod commit_changed_attributes;

/// The Git version text a commit records in the user's cache directory,
/// and when it trusts it.
#[path = "binary_version_cache_tests.rs"]
mod version_cache;

/// What:
///  `strace`'s rule,
///  which the budget,
///  fault,
///  child-bound and stop-lock controls run a wrapped command under,
///  and the decision each of them follows when this run has none.
/// Why:
///  The library decides whether to run,
///  skip or fail.
///  The wrapper hands it this run's settings even when a test checks for `strace` before making a fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as strace from './support_fixture_directories/the_statements_of_the_run';
/// ```
use crate::support_fixture_directories::the_statements_of_the_run as strace;

/// Reads a `strace` trace of a wrapped commit into process starts and sync calls per program,
/// for the budget controls.
#[path = "binary_budget_trace.rs"]
mod budget_trace;

/// Ratchet budgets:
/// the process starts and fsync-class calls of a wrapped commit can only go down.
#[path = "binary_budget_tests.rs"]
mod budget;

/// A start whose answer takes no lock reads no record of the repository and lists no folder of Git's own,
/// and a start that takes one still clears a killed command's lock.
#[path = "binary_a_start_that_takes_no_lock_reads_no_record_tests.rs"]
mod a_start_that_takes_no_lock;

/// A forwarded command makes no thread or child of its own before Git replaces the wrapper,
/// so a runtime is never built for it.
#[path = "binary_forwarded_command_makes_no_thread_tests.rs"]
mod forwarded_command_makes_no_thread;

/// The runtime build finishes and the command carries on under a process limit and under address-space limits,
/// with Git as the control.
#[path = "binary_runtime_build_under_limits_tests.rs"]
mod runtime_build_under_limits;

/// Content a parent commit's tree already holds is not scanned again by forbidden-strings.
#[path = "binary_known_content_tests.rs"]
mod known_content;

/// `pathBytes` for a file whose name is not UTF-8 through the commit path.
#[path = "binary_event_path_commit_tests.rs"]
mod event_path_commit;

/// The step each `final-newline` hint names,
/// run through the built executable in a fixture,
/// with the bytes that result read back.
#[path = "binary_final_newline_hint_steps_tests.rs"]
mod final_newline_hint_steps;

/// `mono/catalog-specifiers` through real commits and direct checks,
/// and the repository's own configuration.
#[path = "binary_catalog_specifiers_tests.rs"]
mod catalog_specifiers;

/// The linked-worktree ignored-state copy:
/// the rules file reaches new worktrees,
/// and an interrupted copy recovers.
#[path = "binary_worktree_copy_tests.rs"]
mod worktree_copy;

/// What a record of an interrupted copy does to the next command when a crash left it empty or cut short:
/// it is moved aside,
/// and the command runs.
#[path = "binary_worktree_copy_unreadable_record_tests.rs"]
mod worktree_copy_unreadable_record;

/// Which worktree a line about a worktree whose ignored-state copy ended is said in:
/// the worktree it names,
/// and no other,
/// through the built executable.
#[path = "binary_worktree_copy_ended_record_tests.rs"]
mod worktree_copy_ended_record;

/// A measurement for the handover,
/// not a control:
/// what one flush of each record costs on this host,
/// with the same arm measured twice as the control,
/// and what an add of 2,000 ignored files costs beside it.
#[path = "binary_worktree_copy_flush_measurement_tests.rs"]
mod worktree_copy_flush_measurement;

/// Worktree commands beside an add whose real Git still runs:
/// none waits,
/// and each new worktree gets exactly its own copy.
#[path = "binary_worktree_copy_concurrent_tests.rs"]
mod worktree_copy_concurrent;

/// The copy for every form of `git worktree add` that Git accepts,
/// and none for each form Git rejects.
#[path = "binary_worktree_copy_forms_tests.rs"]
mod worktree_copy_forms;

/// The cheap-worktree ladder:
/// new worktrees are subvolumes,
/// a forwarded removal destroys them,
/// other forms stay Git's.
#[path = "binary_worktree_ladder_tests.rs"]
mod worktree_ladder;

/// An add whose own environment names an object store,
/// alternate directories or a replacement base proves its source as it did before:
/// the snapshot rung is decided by the filesystem,
/// never by the reader.
#[path = "binary_worktree_add_source_proof_tests.rs"]
mod worktree_add_source_proof;

/// A removal goes around a subvolume or a mount point it did not make:
/// the worktree and its registration go,
/// what was not the removal's stays as it stood,
/// and the person is told what frees the path.
#[path = "binary_worktree_removal_around_a_volume_tests.rs"]
mod worktree_removal_around_a_volume;

/// A typed `git worktree remove` keeps Git work a destroy would leave named by nothing,
/// through the copy run and through the skip that sends the command straight to real Git,
/// while real Git's own forced removal goes through.
#[path = "binary_worktree_removal_git_work_tests.rs"]
mod worktree_removal_git_work;

/// A typed `git worktree remove` waits for the wrapper's own commit service to finish relinking,
/// refuses after the bound with that job named,
/// and still refuses at once for a foreign program.
#[path = "binary_worktree_removal_own_service_wait_tests.rs"]
mod worktree_removal_own_service_wait;

/// An ordinary worktree removal answers after one rename,
/// a held service deletes the files later,
/// an add reuses the path at once,
/// a kill is finished by the next command,
/// and the command's unlink calls do not grow with the files.
#[path = "binary_worktree_removal_plain_hand_over_tests.rs"]
mod worktree_removal_plain_hand_over;

/// A typed `git worktree remove` beside the commit service's copy of many package folders pauses
/// the copy between folders,
/// and a refused or killed removal leaves every folder to be filled.
#[path = "binary_worktree_removal_copy_pause_tests.rs"]
mod worktree_removal_copy_pause;

/// A hidden folder a removal left for the service is left out by the add's ignored-state copy,
/// `doctor`,
/// the landed sweep,
/// and `git worktree list` after an add at the same path.
#[path = "binary_worktree_removal_hidden_folder_tests.rs"]
mod worktree_removal_hidden_folder;

/// A removal of a worktree ends by asking `chromapm forget` for the folder it removed.
#[path = "binary_worktree_removal_forgets_folder_tests.rs"]
mod worktree_removal_forgets_folder;

/// A typed removal of a folder whose `.git` file names a missing registration of this repository:
/// the forced command the interrupted-add notice prints removes it,
/// an unforced removal leaves it and names that command,
/// and a folder without that pointer or with another repository's stays Git's refusal.
#[path = "binary_worktree_removal_a_missing_registration_tests.rs"]
mod worktree_removal_a_missing_registration;

/// A folder without the write bit does not stop a removal,
/// typed or made by the commit service.
#[path = "binary_read_only_folder_removal_tests.rs"]
mod read_only_folder_removal;

/// Both ways of delegating an ordinary removal keep the caller's ignored file names.
#[path = "binary_ignored_files_on_delegated_removal_tests.rs"]
mod ignored_files_on_delegated_removal;

/// A ZFS clone's kept trash is left by the built wrapper and its commit service:
/// no record names it,
/// no notice names it,
/// and its copied Git administration stays until the worktree is removed.
#[path = "binary_worktree_kept_trash_tests.rs"]
mod worktree_kept_trash;

/// Rung 1 of the cheap-worktree ladder:
/// a snapshot of a clean subvolume worktree equals Git's own checkout.
#[path = "binary_worktree_snapshot_tests.rs"]
mod worktree_snapshot;

/// Rung 2 of the cheap-worktree ladder:
/// clones of a clean worktree's tracked files equal Git's own checkout,
/// and the whole-tree limit's answer follows the fixture root's filesystem.
#[path = "binary_worktree_clone_tests.rs"]
mod worktree_clone;

/// Rung 2 on ZFS:
/// clones serve one dataset,
/// and a second dataset,
/// a mounted clone and a dataset without block cloning each end in Git's checkout.
#[path = "binary_worktree_clone_zfs_tests.rs"]
mod worktree_clone_zfs;

/// Rung 2 under Git's checkout conversions:
/// one control per conversion class,
/// each comparing the worktree the clone rung served with real Git's own checkout of the same commit.
#[path = "binary_worktree_clone_conversion_tests.rs"]
mod worktree_clone_conversion;

/// A measurement for the plan,
/// not a control:
/// what one clean same-dataset add on ZFS saves on disk against Git's own checkout of the same tree.
#[path = "binary_worktree_clone_zfs_measurement_tests.rs"]
mod worktree_clone_zfs_measurement;

/// The line that says why an add took the slow way:
/// the cause,
/// the remedy,
/// `--quiet`,
/// and the journal entry.
#[path = "binary_worktree_slow_route_tests.rs"]
mod worktree_slow_route;

/// A main checkout with uncommitted changes is snapshotted and restored to what Git's own checkout makes.
#[path = "binary_worktree_dirty_snapshot_tests.rs"]
mod worktree_dirty_snapshot;

/// The checkout of a new worktree gets Git's parallel checkout only where the person's configuration sets no `checkout.workers`.
#[path = "binary_worktree_checkout_workers_tests.rs"]
mod worktree_checkout_workers;

/// The commit a reference lock holds in a linked worktree:
/// a removal or a prune keeps it where Git cannot reach it,
/// and a removal stops when no reference can hold it.
#[path = "binary_worktree_removal_held_commit_tests.rs"]
mod worktree_removal_held_commit;

/// A leftover registration whose folder cannot be told:
/// it keeps only the worktree it may stand in.
#[path = "binary_unreadable_registration_tests.rs"]
mod unreadable_registration;

/// A rules file this release refuses,
/// in a worktree whose base branch holds it repaired:
/// the refusal names the merge and the merge goes through.
#[path = "binary_an_old_rules_file_is_repaired_by_a_merge_tests.rs"]
mod an_old_rules_file_is_repaired_by_a_merge;

/// A merge between a branch and the branch it was made from:
/// which of the two worktrees the sweep may remove.
#[path = "binary_worktree_landed_base_branch_tests.rs"]
mod worktree_landed_base_branch;

/// Which checkout the ignored files of a landed worktree are compared with,
/// whichever worktree the looking command runs in.
#[path = "binary_worktree_landed_compared_checkout_tests.rs"]
mod worktree_landed_compared_checkout;

/// The environment of the Git children the auto-push and the manual-push probe start.
#[path = "binary_push_environment_tests.rs"]
mod push_environment;

/// An explicit push that lost a race to another session:
/// the merge is published by a push planned and run inside the same process.
#[path = "binary_push_stacking_tests.rs"]
mod push_stacking;

/// A typed push that the commit service's push of the same branch overtakes,
/// for each thing a typed push can ask for.
#[path = "binary_typed_push_overtaken_by_the_service_tests.rs"]
mod typed_push_overtaken_by_the_service;

/// The Git LFS upload before a push:
/// every push the executable starts carries it,
/// and a failure stops the push.
#[path = "binary_lfs_pre_push_tests.rs"]
mod lfs_pre_push;

/// `git lfs install` through the executable:
/// inside a repository it runs with `--skip-repo` and says why no hook is needed.
#[path = "binary_lfs_install_tests.rs"]
mod lfs_install;

/// The parent that owns an LFS push explains a failed upload from Git's own trace,
/// and no wrapper is started for it.
#[path = "binary_lfs_parent_tests.rs"]
mod lfs_parent;

/// The manual-push probe through the whole wrapper:
/// verbosity cannot bypass a policy,
/// and upstream options publish.
#[path = "binary_push_probe_tests.rs"]
mod push_probe;

/// A push that Git itself refuses (an absent branch to delete,
/// a refspec naming nothing,
/// no such remote) ends as Git ends it.
#[path = "binary_push_refusal_tests.rs"]
mod push_refusal;

/// A push the wrapper cannot scope fails with the hint of its cause,
/// not the one hint of its code.
#[path = "binary_push_scope_tests.rs"]
mod push_scope;

/// The same upload with the real `git-lfs` against an LFS server written inline.
#[path = "binary_lfs_server_tests.rs"]
mod lfs_server;

/// A typed command over `ssh://` at a real terminal asks no SSH key passphrase:
/// the terminal shows the question for a control,
/// and the wrapper's rule ends the run instead.
#[path = "binary_ssh_terminal_tests.rs"]
mod ssh_terminal;

/// The configuration of a push,
/// given on its command line,
/// reaches the real `git-lfs` upload,
/// so an object reaches the remote the ref is published to.
#[path = "binary_lfs_command_scope_tests.rs"]
mod lfs_command_scope;

/// Traditional hooks never run through the wrapper,
/// and `git monochromatic-git-policy-cli doctor` explains the Git LFS shims.
#[path = "binary_hooks_off_tests.rs"]
mod hooks_off;

/// A configuration cannot make a Git the wrapper started run a hook through an alias,
/// a monitor program or an editor.
#[path = "binary_hooks_off_escape_tests.rs"]
mod hooks_off_escape;

/// A Git command typed in the folder of a `git worktree add` that is still at work,
/// or in the folder a failed add left,
/// is refused before Git starts.
#[cfg(target_os = "linux")]
#[path = "binary_unfinished_add_folder_tests.rs"]
mod unfinished_add_folder;

/// The notices of a commit that waits:
/// what it waits for,
/// who holds it,
/// the repeat,
/// and the bound.
#[path = "binary_wait_notice_tests.rs"]
mod wait_notice;

/// A commit whose standard error is a full pipe nobody drains:
/// the command returns and the commit lands.
#[path = "binary_commit_stalled_standard_error_tests.rs"]
mod commit_stalled_standard_error;

/// A named pipe standing where this program keeps a record:
/// the wrapped command answers instead of holding for a writer.
#[path = "binary_named_pipe_in_a_record_folder_tests.rs"]
mod named_pipe_in_a_record_folder;

/// The fault injection and the recovery invariants of the operating conditions in the README.
#[path = "binary_fault_support.rs"]
mod fault;

/// The wrapper run with no `timeout` in front of it,
/// in a process group of its own,
/// for controls that signal or limit it.
#[path = "binary_fault_run.rs"]
mod fault_run;

/// A stand-in for the user manager a fixture has none of,
/// which starts again any service of the fixture that ends,
/// and a program that stands where that manager's own client would,
/// so the start a command makes runs under a tracer.
#[path = "binary_fault_run_a_stand_in_for_the_manager.rs"]
mod fault_run_a_stand_in_for_the_manager;

/// A sweep of fault cases:
/// the batches it runs in,
/// and the message a failure carries with the fixture's service log.
#[path = "binary_fault_run_a_sweep_of_fault_cases.rs"]
mod fault_run_a_sweep_of_fault_cases;

/// The hang guard of those runs:
/// a command that keeps moving is left alone,
/// and one that stops moving is ended with the words that name the silence.
#[path = "binary_fault_run_tests.rs"]
mod fault_run_guard;

/// Signals sent to the wrapper alone and to its process group.
#[path = "binary_fault_signal_tests.rs"]
mod fault_signal;

/// Descriptor,
/// process and address-space limits near exhaustion on the wrapper and on the service,
/// and a single processor.
#[path = "binary_fault_limits_tests.rs"]
mod fault_limits;

/// Slow storage,
/// a full disk,
/// failing writes and kills at any call,
/// injected with `strace` into the service and the wrapper's flows.
#[path = "binary_fault_trace_tests.rs"]
mod fault_trace;

/// A Git query a fault sweep makes after a killed run,
/// held by a pipe where a file it reads should be:
/// the window it fails in,
/// and the words a person reads when it does.
#[path = "binary_fault_trace_a_query_after_a_kill_tests.rs"]
mod fault_trace_a_query_after_a_kill;

/// Standard streams that are closed,
/// unread or full.
#[path = "binary_fault_stream_tests.rs"]
mod fault_stream;

/// Remote trouble met by the push after a commit and by an explicit push.
#[path = "binary_fault_remote_tests.rs"]
mod fault_remote;

/// Controls for the least traffic a push's connection must carry and still count as progress:
/// a hung hook kept alive by keepalives,
/// a dripped answer,
/// a slowly read upload,
/// an honest slow push,
/// and a silent phase after the upload.
#[path = "binary_push_minimum_rate_tests.rs"]
mod push_minimum_rate;

/// The experiments behind the hang verdict for the post-commit auto-push with a Git LFS upload.
#[path = "binary_lfs_hang_tests.rs"]
mod lfs_hang;

/// The wrapped commit command through the resident service,
/// compared with native Git.
#[path = "binary_service_commit_tests.rs"]
mod service_commit;

/// The built program beside an unfinished ZFS add that cannot be finished:
/// a command elsewhere reads nothing of it and the service tries once.
#[path = "binary_unfinished_add_beside_other_worktrees_tests.rs"]
mod unfinished_add_beside_other_worktrees;

/// What the built program refuses where the ref store stands at a path of its own.
#[path = "binary_moved_ref_store_tests.rs"]
mod moved_ref_store;

/// A commit made through the service where the runtime directory's path is long,
/// and the short one it is compared with.
#[path = "binary_long_runtime_directory_tests.rs"]
mod long_runtime_directory;

/// A commit whose command line names the repository:
/// `--git-dir` with `--work-tree`,
/// `GIT_DIR` with `GIT_WORK_TREE`,
/// and a relative `-C`.
#[path = "binary_repository_naming_commit_tests.rs"]
mod repository_naming_commit;

/// A commit whose branch another command moved while it was prepared:
/// a first commit on a branch that did not exist yet,
/// a `--patch` selection,
/// and a line that borrows its message and author.
#[path = "binary_moved_branch_commit_tests.rs"]
mod moved_branch_commit;

/// The service as a mode of the one executable:
/// refused starts,
/// the wrapper as `--git`,
/// and the words behind a global option.
#[path = "binary_service_mode_tests.rs"]
mod service_mode;

/// The `service stop` word as a person runs it:
/// a worktree whose service answers nothing,
/// the help's own sentence for the word,
/// and the usage a fifth word is refused with.
#[path = "binary_service_stop_tests.rs"]
mod service_stop;

/// A commit whose prepared content was pruned before it landed:
/// not prepared again,
/// and then a plain failure that says what happened.
#[path = "binary_service_pruned_tests.rs"]
mod service_pruned;

/// A commit whose private index went while it was staged:
/// the index file removed,
/// its scratch tree emptied or replaced,
/// the same loss under `--amend`,
/// and the road real Git builds on a checked-out branch.
#[path = "binary_private_index_lost_tests.rs"]
mod private_index_lost;

/// The perturbed empty-tree commit matrix of issue 6380:
/// both routes a commit takes,
/// three repository states,
/// six commit shapes,
/// four losses,
/// and the tree every exit-zero commit left compared with real Git's.
#[path = "binary_empty_tree_commit_matrix_tests.rs"]
mod empty_tree_commit_matrix;

/// Two commits of one file in one worktree,
/// the second landing behind the first:
/// its captured bytes merged,
/// never re-read.
#[path = "binary_service_replay_tests.rs"]
mod service_replay;

/// How long the service remembers a finished request:
/// a request sent again after more landings than the journal keeps,
/// and the age and the count a record must both pass before it goes.
#[path = "binary_service_finished_record_retention_tests.rs"]
mod service_finished_record_retention;

/// A serving service sweeps the folder of lock-holder records of its repository.
#[path = "binary_service_sweeps_lock_holder_records_tests.rs"]
mod service_sweeps_lock_holder_records;

/// A commit whose branch write meets a reference lock:
/// the wait for a live holder,
/// and the lock that nothing proves gone,
/// named with the command that clears it.
#[path = "binary_service_reference_lock_tests.rs"]
mod service_reference_lock;

/// A held commit that lands later keeps what the person did meanwhile:
/// staged index entries,
/// a detached HEAD moved away,
/// and a change already on the branch.
#[path = "binary_held_settlement_keeps_person_work_tests.rs"]
mod held_settlement_keeps_person_work;

/// A backup push the service made after a commit returned and the remote refused,
/// shown by the next wrapper command.
#[path = "binary_push_failure_tests.rs"]
mod push_failure;

/// A branch whose upstream has another name is backed up under its own name,
/// and reconciles with its own remote branch when that moved on.
#[path = "binary_auto_push_of_a_branch_tracking_another_name_tests.rs"]
mod auto_push_of_a_branch_tracking_another_name;

/// A landed commit whose wrapper was killed between promoting its held push and waking the service:
/// the next command says the push is queued,
/// and a service that starts pushes it with no further commit.
#[path = "binary_push_queued_after_a_killed_wrapper_tests.rs"]
mod push_queued_after_a_killed_wrapper;

#[path = "binary_push_service_killed_claim_tests.rs"]
mod push_service_killed_claim;

/// A record that waits and nothing announced it:
/// a running service finds every kind of record by itself,
/// acts on it once,
/// and does nothing while there is nothing to do.
#[path = "binary_a_record_nothing_announced_is_found_tests.rs"]
mod a_record_nothing_announced_is_found;

/// The programs and transport settings of the command that asked for a push,
/// held only in the memory of the commit service that runs it:
/// nothing of them on any disk,
/// a push that uses its own command's settings,
/// a push a restarted service stops with the command that sends it,
/// and the record of an unreleased branch removed.
#[path = "binary_push_programs_held_in_memory_tests.rs"]
mod push_programs_held_in_memory;

#[path = "binary_push_programs_end_to_end_tests.rs"]
mod push_programs_end_to_end;

/// A held push whose commit a later push of the branch carried to the remote:
/// the record is settled on Git's proof,
/// so no command says the opposite of `git status`.
#[path = "binary_held_push_carried_by_a_later_push_tests.rs"]
mod held_push_carried_by_a_later_push;

/// A landed commit whose command died before it settled the push record:
/// the verdict it left settles the record,
/// and a record with none names the command and what sends the commit.
#[path = "binary_held_push_settled_by_the_verdict_tests.rs"]
mod held_push_settled_by_the_verdict;

/// A commit a post-commit gate refused:
/// it stays local past the next commit of its branch,
/// and every command names the commit and the check that hold the branch back.
#[path = "binary_push_stops_before_a_refused_commit_tests.rs"]
mod push_stops_before_a_refused_commit;

/// The report a reconcile owes when it published a merge but could not move the local branch,
/// or moved it beside uncommitted work,
/// shown once by a later command.
#[path = "binary_reconcile_report_shown_once_tests.rs"]
mod reconcile_report_shown_once;

/// A fetch that met another fetch of the same repository:
/// it asks again and ends with Git's own success.
#[path = "binary_fetch_overtaken_by_another_fetch_tests.rs"]
mod fetch_overtaken_by_another_fetch;
/// Merge,
/// pull's merge,
/// cherry-pick,
/// revert and am hand the push to the service,
/// as a commit does;
/// a rebase does not.
#[path = "binary_push_trigger_tests.rs"]
mod push_trigger;

/// A fetch after a Git was killed while it held reference locks:
/// removed on a proof,
/// described and kept otherwise.
#[path = "binary_stale_ref_lock_tests.rs"]
mod stale_ref_lock;

/// The lock files a killed wrapper command leaves:
/// cleared when the wrapper's own record proves the holder gone,
/// kept when it does not.
#[path = "binary_killed_holder_lock_tests.rs"]
mod killed_holder_lock;

/// The message and identity options through the service,
/// compared with native Git field by field.
#[path = "binary_service_options_tests.rs"]
mod service_options;

/// Index commits and `commit -a` through the service,
/// compared with native Git including what is left behind.
#[path = "binary_service_selection_tests.rs"]
mod service_selection;

/// Amends through the service,
/// compared with native Git field by field including what is left behind.
#[path = "binary_service_amend_tests.rs"]
mod service_amend;

/// What a repository holds after a command,
/// as labelled text:
/// its head,
/// its references,
/// the fields of its newest commit,
/// the index and the two diffs,
/// and the state files an unfinished operation leaves.
#[path = "binary_service_landing_support_what_a_repository_holds.rs"]
mod service_landing_support_what_a_repository_holds;

/// The finished record a landing writes,
/// the wait a control makes for it,
/// and what a control says when it does not arrive.
#[path = "binary_service_landing_support_the_record_a_landing_writes.rs"]
mod service_landing_support_the_record_a_landing_writes;

/// The twin harness of the landing controls:
/// native Git in one byte copy,
/// the service in the other,
/// every field compared.
#[path = "binary_service_landing_support.rs"]
mod service_landing_support;

/// Selection command lines (`-i`,
/// `-p`,
/// `--interactive`,
/// a pathspec file) and the dry run,
/// compared with native Git.
#[path = "binary_service_landing_selection_tests.rs"]
mod service_landing_selection;

/// States that used to be declined (a conclusion,
/// a detached head,
/// a branch not yet born,
/// an unmerged index,
/// nothing to commit,
/// a rewrite,
/// awkward change lists),
/// compared with native Git.
#[path = "binary_service_landing_state_tests.rs"]
mod service_landing_state;

/// A landing while a foreign `git commit` holds the index lock:
/// the wait,
/// the order,
/// and the limit.
#[path = "binary_service_landing_lock_tests.rs"]
mod service_landing_lock;

/// The counts of opens,
/// stats and reads the service makes while it holds the index lock,
/// in a small repository and a larger one.
#[path = "binary_service_landing_index_hold_tests.rs"]
mod service_landing_index_hold;

/// The abort forms while the operation they undo waits for its conflicts:
/// what runs,
/// what is refused with nothing saved,
/// and what is left to Git.
#[path = "binary_abort_during_an_operation_tests.rs"]
mod abort_during_an_operation;

/// The rerere cache a concluded merge leaves behind,
/// compared with real Git.
#[path = "binary_merge_rr_cleanup_tests.rs"]
mod merge_rr_cleanup;

/// The bounds of the native Git commands this harness runs for its own oracles:
/// a command that carries none,
/// and a read that outlives its bound waiting for a stream a hook of Git left held.
#[path = "binary_native_git_bound_tests.rs"]
mod native_git_bound;

/// The timing record of a wrapped commit and the service's log lines,
/// which split a slow commit by phase.
#[path = "binary_commit_timing_tests.rs"]
mod commit_timing;

/// What a fresh commit service's first commit costs beside the later commits of that same service,
/// read from the two records the wrapper and the service already write,
/// and the two index-lock markers the service makes ahead.
#[path = "binary_fresh_service_commit_timing_measurement_tests.rs"]
mod fresh_service_commit_timing_measurement;

/// A landing that waits for a foreign index lock in one repository,
/// beside a landing in another.
#[path = "binary_service_lane_tests.rs"]
mod service_lane;

/// The scratch directory of a commit in preparation,
/// removed by the service when the client's connection closes.
#[path = "binary_service_scratch_tests.rs"]
mod service_scratch;

/// The pool of finished shadow repositories of a worktree Git no longer lists:
/// a wrapped command removes it,
/// and one of a worktree Git lists never.
#[path = "binary_shadow_pool_tests.rs"]
mod shadow_pool;

/// A pooled shadow member the commit refuses:
/// nothing on the terminal,
/// and the refusal named in the commit's own timing record.
#[path = "binary_shadow_pool_refusal_tests.rs"]
mod shadow_pool_refusal;

/// What a commit does when the finished shadow it was handed goes between its hand-out and its last write:
/// the commit builds once more in another tree and lands.
#[path = "binary_shadow_drawn_tests.rs"]
mod shadow_drawn;

/// The ends of the waits on the commit path:
/// a commit withdrawn at its bound never lands,
/// not even after a restart of the service.
#[path = "binary_service_withdraw_tests.rs"]
mod service_withdraw;

/// A commit service whose runtime build outlasted its deadline:
/// the commit lands through it,
/// and its log names the stand-in.
#[path = "binary_service_late_runtime_build_tests.rs"]
mod service_late_runtime_build;

/// The client's wait for the commit service:
/// heartbeats,
/// silence,
/// a start the manager reports failed,
/// a late start.
#[path = "binary_service_heartbeat_tests.rs"]
mod service_heartbeat;

/// The connections the service holds open,
/// counted against its threads:
/// a connection is a task.
#[path = "binary_service_connections_without_a_thread_each_tests.rs"]
mod service_connections_tasks;

/// Commits real Git builds for the service (an editor,
/// a signature),
/// compared with the transaction's commit.
#[path = "binary_service_native_tests.rs"]
mod service_native;

/// A commit with named paths during a revert,
/// a cherry-pick or a merge,
/// compared with real Git.
#[path = "binary_service_sequencer_tests.rs"]
mod service_sequencer;

/// A commit of named paths while another session's merge is unfinished lands,
/// and the merge is carried forward.
#[path = "binary_commit_during_merge_tests.rs"]
mod commit_during_merge;

/// A commit that concludes a merge,
/// a cherry-pick or a revert,
/// and an amend,
/// whose branch another command moved while the commit waited.
#[path = "binary_conclusion_on_a_moved_branch_tests.rs"]
mod conclusion_on_a_moved_branch;

/// Guard:
/// no option of the wrapper's follows the person's `--` in any Git start,
/// and no `--quiet` is added.
#[path = "binary_option_order_guard_tests.rs"]
mod option_order_guard;

/// A machine with no service manager lands a commit by starting the service itself;
/// a directory with no repository gets Git's words.
#[path = "binary_service_no_manager_tests.rs"]
mod service_no_manager;

/// A commit whose worktree has no service starts the service itself:
/// the first commit starts it,
/// the next finds it,
/// two starts at once leave one,
/// and a start that cannot greet names its log.
#[path = "binary_service_starts_tests.rs"]
mod service_starts;

/// A commit whose service stopped reading,
/// stopped answering,
/// or stopped altogether:
/// the bound each step ends at,
/// the words a person reads,
/// and that nothing is left half done.
#[path = "binary_commit_when_the_service_stops_tests.rs"]
mod commit_when_the_service_stops;

/// The upgrade from the 0.5.4 release,
/// whose units and running service the base start retires:
/// the earlier release's files go,
/// its socket unit is stopped in the manager's own words,
/// and the signed commit is served by this release.
#[path = "binary_service_earlier_release_units_tests.rs"]
mod service_earlier_release_units;

/// What a toolchain update leaves between two releases:
/// the manager holds the units an earlier release wrote,
/// their `ExecStart=` names the per-user program link,
/// and the link names the release folder the update deleted.
/// The commit that needs the service there lands on its first attempt,
/// served by the program the link is pointed at.
#[path = "binary_service_program_link_of_a_leftover_unit_tests.rs"]
mod service_program_link_of_a_leftover_unit;

/// The resident commit service as a real process:
/// kills at each point of a batch,
/// requests sent again,
/// late and older services.
#[path = "binary_service_tests.rs"]
mod service;

/// A Git step past its class bound is stopped,
/// named with its class,
/// and the repository recovers.
#[path = "binary_child_bound_tests.rs"]
mod child_bound;

/// What the person's terminal shows of a commit the service landed:
/// warnings,
/// one summary line,
/// the waits.
#[path = "binary_client_service_tests.rs"]
mod client_service;

/// A stop of the commit service during a landing:
/// the shutdown ends the Gits it waits on within a bound,
/// gives up the index lock and keeps the commit's work on its side ref.
#[path = "binary_service_stop_ends_its_gits_tests.rs"]
mod service_stop_ends_its_gits;

/// What a person reads from a commit the service refuses:
/// the summary of a commit Git built,
/// then a refusal that says what stands of it and names it.
#[path = "binary_refused_commit_tells_what_stands_tests.rs"]
mod refused_commit_tells_what_stands;

/// A commit the service refused because the record it writes before it lands one could not be written:
/// the folder and the operating system's own answer a person reads,
/// and the index and worktree left as they were.
#[path = "binary_a_commit_whose_record_cannot_be_written_tests.rs"]
mod a_commit_whose_record_cannot_be_written;

/// The package-manager repair of a new worktree:
/// pnpm,
/// Cargo and the toolchain launchers work at the new location.
#[path = "binary_package_repair_tests.rs"]
mod package_repair;

/// The references the wrapper keeps commits on,
/// listed by `git monochromatic-git-policy-cli kept-references`
/// and pruned by the pass that follows them.
#[path = "binary_kept_references_tests.rs"]
mod kept_references;

/// A commit and its push made while the service is inside a batch of the repository's own housekeeping records:
/// how long each waited,
/// measured for the record and not asserted as a control.
#[path = "binary_housekeeping_beside_a_commit_tests.rs"]
mod housekeeping_beside_a_commit;

/// The release's one executable on a machine without OpenZFS:
/// it starts,
/// its root modes refuse every mode whose step has not landed,
/// and the file links no CDDL library.
#[path = "binary_mount_git_worktree_clone_datasets_tests.rs"]
mod mount_git_worktree_clone_datasets;

/// The administrator's adoption end to end in the throwaway guest:
/// the replacement is recorded,
/// and each mismatch is refused without recording anything.
#[path = "binary_zfs_adoption_guest_tests.rs"]
mod zfs_adoption_guest;

/// Adds over a main checkout where a tracked path is not what the index records.
#[path = "binary_zfs_add_changed_kind_guest_tests.rs"]
mod zfs_add_changed_kind_guest;
/// Plan step 10's add route in the throwaway guest:
/// the whole add,
/// a kill at each phase and its resume,
/// and the pool's full answer at the clone.
#[path = "binary_zfs_add_guest_tests.rs"]
mod zfs_add_guest;
/// What an add writes and reads over a checkout that holds many large files,
/// measured in the same throwaway guest.
/// It stands beside the add's arms rather than inside them,
/// because the guest recipe requires every test of those arms to be named in its own lists.
#[path = "binary_zfs_add_large_files_guest_tests.rs"]
mod zfs_add_large_files_guest;
#[path = "binary_zfs_landed_untouched_ignored_file_guest_tests.rs"]
mod zfs_landed_untouched_ignored_file_guest;
#[path = "binary_zfs_sweep_guest_tests.rs"]
mod zfs_sweep_guest;

/// Plan step 19's lost-event cases in a guest with a real ZED:
/// an event a ZED start replays,
/// a dropped event with and without a live caller,
/// zedlets run at once,
/// a stale receipt,
/// and a pending unmount across a restart,
/// driven through this crate's own event filter and merge device.
#[path = "binary_zfs_lost_event_triggers_guest_tests.rs"]
mod zfs_lost_event_triggers_guest;

/// Plan step 22's guest measurements:
/// the add against ordinary Git,
/// the waits,
/// the sweep's cost,
/// retention and the request budget.
#[path = "binary_zfs_step_22_measurement_guest_tests.rs"]
mod zfs_step_22_measurement;

#[path = "binary_zfs_step_21_dependency_fixtures.rs"]
mod zfs_step_21_dependency_fixtures;
#[path = "binary_zfs_step_21_guest_tests.rs"]
mod zfs_step_21_guest;
#[path = "binary_zfs_step_21_guest_fixture.rs"]
mod zfs_step_21_guest_fixture;
/// Plan step 21's guest arms,
/// in one throwaway guest:
/// the layout their adds work on,
/// the pnpm and Cargo preparation each beside a control on the checkout's own dataset,
/// the mise launcher repair,
/// the watch rebinding after a clone's fill,
/// and the queued repair beside the inline one.
#[path = "binary_zfs_step_21_guest_layout.rs"]
mod zfs_step_21_guest_layout;
#[path = "binary_zfs_step_21_guest_repository.rs"]
mod zfs_step_21_guest_repository;
#[path = "binary_zfs_step_21_launcher_arm.rs"]
mod zfs_step_21_launcher_arm;
#[path = "binary_zfs_step_21_pnpm_and_cargo_arms.rs"]
mod zfs_step_21_pnpm_and_cargo_arms;
#[path = "binary_zfs_step_21_queued_arm.rs"]
mod zfs_step_21_queued_arm;
#[path = "binary_zfs_step_21_queued_service.rs"]
mod zfs_step_21_queued_service;
#[path = "binary_zfs_step_21_repair_readings.rs"]
mod zfs_step_21_repair_readings;
#[path = "binary_zfs_step_21_watch_arm.rs"]
mod zfs_step_21_watch_arm;

/// Plan step 22's sweep cost past 64 clones in the throwaway guest:
/// the spread on unchanged input first,
/// then every count beside the record's own largest one in the same round.
#[path = "binary_zfs_step_22_large_parent_guest_tests.rs"]
mod zfs_step_22_large_parent;

/// Plan step 22's pinned-output arm in the throwaway guest:
/// incompressible bytes pinned by an hourly snapshot and overwritten after it,
/// and what a clone's removal and the snapshot's expiry free.
#[path = "binary_zfs_step_22_pinned_output_guest_tests.rs"]
mod zfs_step_22_pinned_output;

/// The refusal path of the installed name and the words,
/// and the marker a start that reached the wrapper writes.
#[path = "binary_root_mode_name_tests.rs"]
mod root_mode_name;

/// Plan step 9's staging mechanics in the throwaway guest.
#[path = "binary_zfs_unmount_guest_tests.rs"]
mod zfs_unmount_guest;

/// Plan step 19's shutdown pass as root against a real pool:
///  the idle clone unmounted,
///  the busy one kept and named,
///  and this boot's readiness withdrawn
/// before either.
#[path = "binary_zfs_shutdown_unmount_guest_tests.rs"]
mod zfs_shutdown_unmount_guest;

/// Plan step 19's stop line in a real shutdown of the round's own machine.
/// This boot's readiness is published.
/// One idle clone stands mounted at a slot.
/// One clone is held by a process the arm starts.
/// The guest is rebooted.
/// The previous boot's journal is then read for the gate's stop line.
#[path = "binary_zfs_shutdown_stop_line_guest_tests.rs"]
mod zfs_shutdown_stop_line_guest;

/// Plan step 13's managed Git lock in the throwaway guest:
/// Git's own lock,
/// the clone mounted over the slot,
/// the pointer's loss,
/// and the three prune commands.
#[path = "binary_zfs_managed_lock_guest_tests.rs"]
mod zfs_managed_lock_guest;

/// Plan step 9's holder-scan arms in the throwaway guest:
/// the built scan against the design's layout and the clone the built sweep attached,
/// a second mount namespace holding it,
/// a namespace made after the attach under both intents,
/// a thread with a mount namespace of its own,
/// a task whose leader has ended,
/// a namespace whose lowest task is chrooted,
/// a confined consumer,
/// task churn,
/// a detached mount pinned by a working directory,
/// a pinned namespace with no live member,
/// and one scan's cost against the number of live tasks.
#[path = "binary_zfs_holder_scan_guest_tests.rs"]
mod zfs_holder_scan_guest;

/// Plan step 18's `doctor` checks for steps 2 to 9 in the throwaway guest.
#[path = "binary_zfs_doctor_route_guest_tests.rs"]
mod zfs_doctor_route_guest;

/// Plan step 20's Sanoid coverage,
/// exclusions,
/// prune and guard scope in the throwaway guest:
/// Sanoid 2.3.0 with the Ubuntu package's 2.2.0 beside it.
#[path = "binary_zfs_sanoid_coverage_guest_tests.rs"]
mod zfs_sanoid_coverage_guest;

/// Plan step 7's guest arms,
/// moved here so the add suite's archive runs them.
#[path = "binary_zfs_mount_protocol_guest_tests.rs"]
mod mount_protocol_arm_tests;

/// The removal-side doctor lines' guest arm,
/// moved here so the add suite's archive runs it.
#[path = "binary_zfs_clone_lines_guest_tests.rs"]
mod clone_lines_guest_arm_tests;

/// The gatherer's guest arm,
/// moved here so the add suite's archive runs it.
#[path = "binary_zfs_clone_facts_guest_tests.rs"]
mod clone_facts_guest_arm_tests;

/// The immutable covered entry's guest arm,
/// moved here so the add suite's archive runs it.
#[path = "binary_zfs_underlay_entry_immutable_guest_tests.rs"]
mod underlay_entry_immutable_guest_tests;

/// The boot and shutdown units' guest arm,
/// moved here so the add suite's archive runs it.
/// Its library child `reboot_tests` stays where it stands for the restart branch.
#[path = "binary_zfs_boot_unit_guest_tests.rs"]
mod boot_unit_guest_tests;

/// The live pool and repository fixture the doctor and removal guest arms build,
/// whose source is compiled for the library's unit tests and included here so the binary archive runs them.
#[path = "../removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_live_fixtures_tests.rs"]
mod removal_live_fixtures;

/// Plan step 12's slot classes and `git worktree move` refusal in the throwaway guest.
#[path = "binary_zfs_slot_state_guest_fixture.rs"]
mod zfs_slot_state_guest_fixture;

/// The origin-side inventory the add records for one slot,
/// read from the throwaway guest's own pool.
#[path = "binary_zfs_origin_inventory_guest_fixture.rs"]
mod zfs_origin_inventory_guest_fixture;

/// Plan step 12's arms:
/// one real clone's mounted and unmounted class,
/// a pending add and removal,
/// and the refusal beside Git's own answer.
#[path = "binary_zfs_slot_state_guest_tests.rs"]
mod zfs_slot_state_guest;

/// The management grammar's two ZFS route words in the throwaway guest:
/// the cancel command's refusals and its reversal of a removal a kill left,
/// and the settling command's refusal and its two settlements,
/// each through the built wrapper.
#[path = "binary_zfs_grammar_commands_guest_tests.rs"]
mod zfs_grammar_commands_guest;

/// Plan step 14's refusal arms through the built wrapper's `git worktree remove`:
/// the healthy proof and its loss,
/// a promotion's refusal with every protected object surviving,
/// the reverse promotion's proof,
/// the inherited history a promotion leaves,
/// a stale bookmark refused by name,
/// and a same-name replacement clone refused on its GUID.
#[path = "binary_zfs_removal_refusal_guest_tests.rs"]
mod zfs_removal_refusal_guest;

/// The slot-unmount guest arm:
/// the built handler's whole removal with a shared checkout,
/// an idle and an open-file follower namespace,
/// an old private checkout,
/// and a cut-off retry.
#[path = "binary_zfs_removal_slot_unmount_guest_tests.rs"]
mod zfs_removal_slot_unmount_guest;

/// The refused-removal guest arms:
/// a refused unmount whose command ended,
/// and one killed mid-way,
/// each followed by the shipped handler's own sweep.
#[path = "binary_zfs_refused_removal_guest_tests.rs"]
mod zfs_refused_removal_guest;

/// The momentary-holder guest scenes of issue 7256:
/// a holder that leaves during a removal's wait,
/// one that stays,
/// and a kill during the wait.
#[path = "binary_zfs_momentary_holder_guest_tests.rs"]
mod zfs_momentary_holder_guest;

/// The enclosed-unit guest arm of issue 7037:
/// a unit enclosed like a run holds a copy of every worktree mount while another worktree is removed.
#[path = "binary_zfs_enclosed_unit_guest_tests.rs"]
mod zfs_enclosed_unit_guest;

/// The forced removal's guest arms' own fixture:
/// one pool,
/// one real registration and one real clone,
/// the records an add writes,
/// and the two children an arm drives.
#[path = "binary_zfs_removal_force_guest_fixture.rs"]
mod zfs_removal_force_guest_fixture;

/// What the forced removal's arms' own pool and handler answer,
/// and the sweeper a forced removal waits beside.
#[path = "binary_zfs_removal_force_guest_pool.rs"]
mod zfs_removal_force_guest_pool;

/// The built wrapper started the way a person's shell starts it.
#[path = "binary_zfs_removal_force_guest_wrapper.rs"]
mod zfs_removal_force_guest_wrapper;

/// The records an add leaves beside one slot,
/// and the two records an arm plants.
#[path = "binary_zfs_removal_force_guest_records.rs"]
mod zfs_removal_force_guest_records;

/// The forced removal's arms on a real pool and a real mount:
/// a clone an interrupted removal left on the staging folder,
/// the forced run's live proof and its snapshot batch,
/// and a clone the wrapper cannot prove.
#[path = "binary_zfs_removal_force_guest_arms_tests.rs"]
mod zfs_removal_force_guest_arms;

/// The forced removal's arms whose subject is a destruction plan that cannot be read:
/// the settling command beside the removal with no force,
/// one force and two.
#[path = "binary_zfs_removal_force_guest_plan_tests.rs"]
mod zfs_removal_force_guest_plan;

/// The forced removal's arms whose subject is what a person left on the slot:
/// a lock Git wrote,
/// and a worktree holding a change.
#[path = "binary_zfs_removal_force_guest_lock_and_changes_tests.rs"]
mod zfs_removal_force_guest_lock_and_changes;

/// The typed command against a clone a child of the run holds:
/// a working directory in the clone,
/// a file of the clone open,
/// and a mount namespace of its own whose copy of the slot's mount is the only one left.
#[path = "binary_zfs_removal_force_guest_holders_tests.rs"]
mod zfs_removal_force_guest_holders;
