//! What:
//!  The word-level second pass over the files a line merge could not settle,
//!  and the notice the person reads for the parts it merged.
//! Why:
//!   Git's line merge and the subsumption rules both had their say;
//!  what is left is conflicts of adjacent lines and of different words,
//!  which the owner decided (2026-11-03) the wrapper's own merges re-merge by word,
//!  all or none.
//!  A merge that leaves one path uncombined leaves them all,
//!  so a person never gets half of their change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const combined = wordPass(site, tip, { tree, conflicts }, paths); // { combined: { tree, files } } | { conflict: paths }
//! ```

use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_replay_the_captured_change::{
    MergeSite,
    Merged,
};

use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_conflicts::Conflict;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_git_runner::ContextRunner;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::Merged as MergedFile;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree_attributes::{AttributeProbe, attribute_tree_variables_on_the_runtime};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree::{announce, resolve_tree_on_the_runtime};
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::writing_to_the_system_journal::CLIENT_IDENTIFIER;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git_checked;
use std::ffi::OsString;
use std::path::PathBuf;

/// What:
///  The event that tells the person which files the word pass merged for a replayed commit,
/// or nothing when none were.
/// Why:
///   The replayed commit carries the person's own message,
/// which is not changed;
/// the parts are told next to the commit's other
///  events,
/// and the journal gets one entry per file at the same time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wordMergeNotice(files) // { type: 'word-merged', lines } | undefined
/// ```
pub fn word_merge_notice(files: &[MergedFile]) -> Option<PolicyEvent> {
    if files.is_empty() {
        return None;
    }
    return Some(PolicyEvent::WordMerged {
        lines: announce("", (CLIENT_IDENTIFIER, "commit-replay"), files),
    });
}

/// What:
///  The top of the worktree Git printed,
/// with its line break removed and nothing else.
/// Why:
///   A directory may end in a space,
/// and trimming the line Git printed takes that space with it,
/// so every command of the second pass would
///  run in a directory that does not exist and the commit would be refused as an uncombinable change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const top = stdout.toString().replace(/\r?\n$/, '');
/// ```
pub(crate) fn toplevel_of(stdout: &[u8]) -> PathBuf {
    let text: String = String::from_utf8_lossy(stdout).into_owned();
    // Exactly one terminator goes, so a directory whose name ends in a line break keeps it.
    let without_terminator: &str = match text.strip_suffix("\r\n") {
        Some(rest) => rest,
        None => text.strip_suffix('\n').unwrap_or(text.as_str()),
    };
    return PathBuf::from(without_terminator);
}

/// What:
///  The last resort for a merge that still conflicts:
/// the word-level second pass over its conflicted files.
/// Why:
///   Git's line merge and the subsumption rules have both had their say;
/// what is left is conflicts of adjacent lines and of different words,
/// which the owner decided (2026-11-03) the wrapper's own merges re-merge by word,
/// all or none.
/// The attributes of the landed tip apply,
/// because the merge reads no worktree.
/// The repository the command line named is resolved once,
///  from the directory the command ran in,
/// and every Git of the pass is handed it:
///  the pass runs at the top of the work tree,
/// so a selection resolved there would read a relative `--git-dir` a second time and name another repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wordPass(site, tip, { tree, conflicts }, paths) // { combined: { tree, files } } | { conflict: paths }
/// ```
pub(crate) fn word_pass(
    site: &MergeSite<'_>,
    tip: &str,
    merge: (&str, &[Conflict]),
    paths: Vec<Vec<u8>>,
) -> Merged {
    let (tree, conflicts): (&str, &[Conflict]) = merge;
    // The commit may have been run from a subdirectory; the second pass reads paths from the top of the worktree.
    // The repository the command line named, resolved once from the directory the command runs in: Git reads a relative
    //  `--git-dir` after its last `-C`, so a selection resolved at the top of the work tree would apply that directory
    //  change a second time and name a repository that does not exist (`repository_selection::from_global_options`).
    let repository: Vec<OsString> = crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::from_global_options(
        site.cwd,
        site.context.global_prefix.as_slice(),
    );
    let mut top_request: GitRequest = GitRequest::new(site.cwd, &["rev-parse", "--show-toplevel"]);
    top_request.without_prefix = true;
    top_request.repository_selection.clone_from(&repository);
    let top: PathBuf = match run_git_checked(site.context, &top_request) {
        Ok(found) => toplevel_of(found.stdout.as_slice()),
        Err(_) => return Merged::Conflict(paths),
    };
    let process_environment: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let variables: Vec<(OsString, OsString)> = environment_with_overlay(
        process_environment.as_slice(),
        site.context.overlay.as_slice(),
    );
    // The replay runs at the top of the worktree and keeps none of the caller's other options, so the repository the line named is
    //  carried here: a Git directory beside the work tree is found only when it is named, and this is the same selection the
    //  top was asked for, resolved before any directory Git discovered was reached.
    let probing: ContextRunner<'_> = ContextRunner {
        context: site.context,
        cwd: top.as_path(),
        without_prefix: true,
        repository: repository.clone(),
        object_directory: None,
        environment: Vec::new(),
    };
    let probe: AttributeProbe<'_> = AttributeProbe {
        directory: top.as_path(),
        global_prefix: &[],
        variables: variables.as_slice(),
        runner: &probing,
    };
    let runner: ContextRunner<'_> = ContextRunner {
        context: site.context,
        cwd: top.as_path(),
        without_prefix: true,
        repository,
        object_directory: Some(site.object_directory),
        environment: attribute_tree_variables_on_the_runtime(tip, &probe),
    };
    return match resolve_tree_on_the_runtime(&runner, site.common_dir, tree, conflicts, &probe) {
        Some(resolved) => Merged::Combined {
            tree: resolved.tree,
            files: resolved.merged,
        },
        None => Merged::Conflict(paths),
    };
}
