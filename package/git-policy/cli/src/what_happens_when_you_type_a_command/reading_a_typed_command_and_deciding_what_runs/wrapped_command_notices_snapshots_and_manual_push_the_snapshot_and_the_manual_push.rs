//! What:
//!  The snapshot taken before a linked worktree is removed,
//!  the sweep of the shadow pools a worktree Git no longer lists left behind,
//!  and the discovery a manual push's scope is read from.
//! Why:
//!  Each of them runs beside the guarded stages of a wrapped command and decides none of its endings,
//!  and none of them reads the notices the same command shows,
//!  so they stand in a file of their own before the file that shows those notices.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // snapshotBeforeWorktreeRemoval(stripped, checks); sweepShadowPoolsOfGoneWorktrees(checks); prepareManualPush(checks, environment, words)
//! ```

/// Import standard error as a stream whose whole lines a thread of its own writes,
///  so the command that says one never waits for the reader of it.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::{
    StandardErrorHand,
    StandardErrorOffTheCallingThread,
};
/// Import the overlay a Git child is given on top of this process's own environment.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay;
/// Import the shipped checks and the facts provider they ask.
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::ShippedChecks;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Import what the command offers its content policies,
///  which the discovery fills with the push's own scope.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent;
/// Import the request the manual push's scope is handed on as.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
/// Import the Git program one push at a time is run with.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
/// Import the repository selection of a global prefix,
///  its absolute options and its environment variables.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::{
    from_global_options,
    repository_variables_for,
    without_repository_selection,
};
/// Import the cause and the failure a manual push's discovery answers with.
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::why_a_push_scope_is_unknown::ManualPushCause;
use crate::relaying_what_git_writes_while_a_typed_command_runs::the_scope_of_each_update_of_one_typed_push::manual_push_lifecycle::{
    ManualPushFailure,
    manual_push_scope_with_destination,
};
/// Import the Git context every question of these steps is asked with.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import the identity of the worktree a command runs in,
///  and the two directories a manual push's discovery may run in.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::{
    WorktreeIdentity,
    common_directory,
    worktree_root,
};
/// Import the words a command carries,
///  and the command word and region they hold.
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::{
    StrippedInvocation,
    command_region,
    command_word,
};
/// Import the rescue of the records a removal would delete,
///  and the snapshot that keeps them.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::snapshot_linked_worktrees;
/// What:
///  `std::io::Write` is the trait that gives a stream `write_all` and `flush`,
///  which the `writeln!` macro calls.
///  Its siblings are `Read` and `Seek`,
///  which this file does not use.
/// Why:
///   A saved record's word is written as a whole line,
///  and the macro needs the trait in scope to reach the method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the interface console.error satisfies
/// ```
use std::io::Write;
/// What:
///  `OsString` is owned operating-system text of raw OS bytes
///  (the sibling `String` must be valid UTF-8).
/// Why:
///   A manual push's words and the environment Git is given are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string[], but byte-preserving.
/// ```
use std::ffi::OsString;
/// What:
///  `Path` and `PathBuf` are a borrowed and an owned filesystem path of raw OS bytes.
/// Why:
///  The repository a discovery runs in is a directory Git named,
///  which is a byte string on a Unix system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving and with path rules.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Before `git worktree remove` or `git worktree prune`,
/// copies the records of the linked worktrees into snapshots that survive the removal,
/// keeps the commit of every held batch where a removal cannot reach it,
/// and answers the words that stop the command when one such commit cannot be kept at all.
/// Why:
///   Git deletes a removed worktree's Git directory,
/// and with it the failed pushes nobody was told about and the pushes the service had not run yet;
/// the process is handed to Git,
/// so only a copy made first can keep them.
/// Which worktrees go is decided later,
/// from whether each still exists (`worktree_removal_rescue.rs`).
///  A held commit that no reference of the repository can be made to hold must not reach Git,
/// which would delete the only references that name it
///  (`worktree_removal_held_commits.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (command === 'worktree' && ['remove', 'prune'].includes(region[0])) return await snapshotThenKeep(commonDir);
/// ```
pub(crate) fn snapshot_before_worktree_removal<F: RepositoryFacts>(
    stripped: &StrippedInvocation,
    checks: &mut ShippedChecks<F>,
) -> Option<String> {
    if command_word(stripped) != b"worktree" {
        return None;
    }
    let removes: bool = match command_region(stripped).first() {
        Some(word) => matches!(word.as_encoded_bytes(), b"remove" | b"prune"),
        None => false,
    };
    if !removes {
        return None;
    }
    if let Some(common_dir) = checks.facts.known_common_dir() {
        // What: One stream for the words this step says before Git runs, and each line is handed to the thread that writes it.
        // Why:  A record that could not be saved is the person's to know before Git deletes the worktree, and a reader that
        //       stopped draining must not keep the removal from running.
        let mut notes: StandardErrorOffTheCallingThread<StandardErrorHand> =
            StandardErrorOffTheCallingThread::new();
        // A record that could not be saved is lost with the worktree, so the person is told before Git runs.
        for problem in snapshot_linked_worktrees(common_dir.as_path()) {
            // A closed terminal is not a reason to stop the command the person asked for.
            let _written = writeln!(notes, "{problem}");
        }
        // A commit a reference lock holds in a linked worktree is held by that worktree's own Git directory and by a
        //  per-worktree reference, both of which the removal deletes; it is kept where a removal cannot reach it, and the person
        //  is told, before Git runs (`worktree_removal_held_commits.rs`).
        let context: GitContext = checks.facts.transaction_context();
        let kept: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_commits::KeptCommits =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_commits::keep_held_commits(
                common_dir.as_path(),
                &context,
            );
        for said in kept.said {
            let _written = writeln!(
                notes,
                "{}: {said}",
                crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::PROGRAM.current
            );
        }
        let _flushed = notes.flush();
        if !kept.refused.is_empty() {
            // A command that must stop names what it kept and where, whatever the terminal does with the words.
            let mut stderr: String = String::new();
            for refused in kept.refused {
                stderr.push_str(
                    format!(
                        "{}: {refused}\n",
                        crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::PROGRAM.current
                    )
                    .as_str(),
                );
            }
            return Some(stderr);
        }
    }
    return None;
}

/// What:
///  Removes the shadow pool of every worktree Git no longer lists,
///  before the command runs.
/// Why:
///  A worktree removed by a route this program cannot see
/// (`git worktree prune`,
/// a registration deleted by hand) leaves the pool its commits filled,
///  and that pool is named after the worktree's own Git directory:
///  no commit can claim a member once the directory is gone
/// (`shadow_pool.rs`,
/// `sweep_gone_worktrees`).
///  The command is the named event that collects it,
///  so the next command in the repository removes what the prune left,
///  and no timer and no age is needed for a folder that is provably dead.
///  It reads the common directory,
///  the pool folder and the folder of drawn shadows and starts no Git,
///  so a command that has no pool pays two `read_dir`s that find nothing.
///  A folder that cannot be removed is left for the next command:
///  nothing here can fail the command the person asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sweepShadowPoolsOfGoneWorktrees(checks); // unknown folders and live worktrees stay
/// ```
pub(crate) fn sweep_shadow_pools_of_gone_worktrees<F: RepositoryFacts>(
    checks: &mut ShippedChecks<F>
) {
    let Some(common_dir) = checks.facts.known_common_dir() else {
        return;
    };
    let _removed: Vec<PathBuf> =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool_sweeps::sweep_gone_worktrees(common_dir.as_path());
    // What: The finished shadows the service drew ahead of commits and nothing renewed are collected by their age.
    // Why:  A command killed after it was handed one leaves a tree no other rule reaches: a drawn tree is used where it
    //       stands, and the pool's own removal takes the pool's folder and never this one. The command is the named event
    //       that collects it, and a command whose repository has none pays one `read_dir` that finds nothing.
    let _swept: Vec<PathBuf> = crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn::sweep_drawn(
        common_dir.as_path(),
        std::time::SystemTime::now(),
    );
}

/// What:
///  The directory a manual push's discovery runs Git in,
///  for the repository shape the invocation selects.
/// Why:
///   Every query of the discovery (`for-each-ref`,
/// `cat-file --batch-check`,
/// `rev-list`) names no repository of its own,
///  so Git resolves the one its working directory is in.
///  A worktree has its top level for that answer;
///  a bare repository has no worktree and is itself the directory whose refs and objects the push publishes,
///  so a push from a bare repository that ran these queries in the process's directory outside every repository
///  failed with `content-unavailable` before it reached Git.
///  Nothing is answered for a command outside every repository:
///  there the process's own directory stands,
/// and Git refuses the push itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directory = identity.worktreeRoot ?? identity.commonDir ?? undefined;
/// ```
pub(crate) fn manual_push_directory(identity: &WorktreeIdentity) -> Option<&Path> {
    if let Some(root) = worktree_root(identity) {
        return Some(root);
    }
    return common_directory(identity);
}

/// Lifecycle order,
///  fact use and every ending stay out of the release executable.
/// What:
///  Discover the scope of a manual push and hand it to the manual-push stage as its candidates.
/// Why:
///   The stage reads only what the push publishes,
/// and the discovery runs against the repository the command targets,
/// with the invocation's global options and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scope = await manualPushScope({ gitPath, cwd, args }); // then the manual-push stage reads it
/// ```
pub(crate) fn prepare_manual_push<F: RepositoryFacts>(
    checks: &mut ShippedChecks<F>,
    environment: &[(OsString, OsString)],
    post_subcommand: &[OsString],
) -> Result<(), ManualPushFailure> {
    let location = match checks.facts.location() {
        Ok(found) => found,
        Err(message) => {
            return Err(ManualPushFailure::step(
                ManualPushCause::SelfExplained,
                message,
            ));
        }
    };
    let repository: Option<PathBuf> =
        manual_push_directory(&location.identity).map(Path::to_path_buf);
    let context = checks.facts.transaction_context();
    let cwd = match repository {
        Some(directory) => directory,
        None => match checks.start_directory.path() {
            Some(directory) => directory.to_path_buf(),
            None => {
                return Err(ManualPushFailure::step(
                    ManualPushCause::SelfExplained,
                    format!(
                        "the working directory could not be read: {}",
                        checks
                            .start_directory
                            .reason()
                            .unwrap_or("the caller named none")
                    ),
                ));
            }
        },
    };
    // The probe runs where the repository is known and repeats the caller's options as absolute paths,
    //  so `-C`, a relative `--git-dir` or a relative `--work-tree` is applied once and never twice.
    let starting: &Path = checks.start_directory.path().unwrap_or(cwd.as_path());
    let mut probe_prefix: Vec<OsString> =
        without_repository_selection(context.global_prefix.as_slice());
    probe_prefix.extend(from_global_options(
        starting,
        context.global_prefix.as_slice(),
    ));
    let base_environment = environment_with_overlay(environment, context.overlay.as_slice());
    let repository_variables = repository_variables_for(
        &location.identity,
        context.global_prefix.as_slice(),
        base_environment.as_slice(),
    );
    let git = PushGit {
        real_git: context.real_git,
        cwd,
        environment: environment_with_overlay(
            base_environment.as_slice(),
            repository_variables.as_slice(),
        ),
        // The scope probe is a dry-run push; an upload during it would run before any policy has decided.
        lfs: false,
    };
    let scope = manual_push_scope_with_destination(&git, probe_prefix.as_slice(), post_subcommand)?;
    let (pushed, destination) = scope;
    checks.candidates = LifecycleContent::Requested(CandidateRequest::Pushed(pushed));
    checks.push_destination = destination;
    return Ok(());
}
