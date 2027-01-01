//! What:
//!  The refusals of an isolated merge,
//! as the finding events a caller reads,
//! each naming the paths involved and every valid way forward.
//! Why:
//!  A merge that cannot proceed changes nothing,
//! and the person (or the agent) who ran it must learn which files
//!  stand in the way and what to do next without reading the wrapper's source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! renderPolicyEvents(1, [{ kind: 'core-finding', coreId: 'merge-isolation', code: 'staged-overlap', message }]);
//! ```

/// The cut between the entries of a `-z` listing.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The status commands restricted to the paths asked about.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_dirty_paths::status_commands;
/// The early ending of a round.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::Bail;
/// One Git start and what it wrote.
/// The request with its pathspecs declared the wrapper's own.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_pathspec_modes::own_pathspecs;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitOutput,
    GitRequest,
};
/// The same start,
/// awaited by a task of the runtime.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_awaiting;
/// What `status` lists,
/// looked up by path.
use std::collections::HashMap;
/// Owned operating-system text of the repository selection and Git arguments.
use std::ffi::OsString;
/// The folder the start runs in.
use std::path::Path;
/// A path's bytes as the text a message holds.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text;
/// The finding event and its rendering.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::events_of_a_policy_pass::render_policy_events;

/// The finding family of every refusal here.
pub const CORE_ID: &str = "merge-isolation";

/// Code of the refusal when the merge conflicts textually.
pub const CONFLICT_CODE: &str = "merge-conflict";

/// Code of the refusal when Git refused the last step.
pub const APPLY_REFUSED_CODE: &str = "not-applied";

/// What:
///  Render one finding as a JSONL line.
/// Why:
///   Every refusal is a core finding of the merge-isolation family;
/// the message carries the ways forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// renderPolicyEvents(1, [finding])
/// ```
fn render(
    code: &'static str,
    message: String,
) -> String {
    return render_policy_events(
        1,
        &[PolicyEvent::CoreFinding {
            core_id: CORE_ID,
            code,
            message,
        }],
    );
}

/// What:
///  Why a conflicted merge could not be left in the checkout for resolving.
/// Why:
///  Each reason has its own ways forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhyNotStopped = { work: Array<[string, Work]> } | 'another-merge-is-open' | { reason: string };
/// ```
pub(crate) enum WhyNotStopped {
    /// Files the merge writes hold uncommitted work:
    /// each path with what it holds.
    WorkInTheWay(Vec<(String, Work)>),
    /// A merge another command left open stands in this checkout.
    AnotherMergeIsOpen,
    /// Something else,
    /// stated in words.
    Other(String),
}

/// What a file in the way holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Work {
    /// Its index entry differs from the branch's.
    Staged,
    /// The file differs from its index entry.
    Edited,
    /// Both.
    StagedAndEdited,
    /// Git tracks no file at this path.
    NotTracked,
}

impl Work {
    /// The words for it in a sentence.
    fn words(self) -> &'static str {
        return match self {
            Work::Staged => "staged",
            Work::Edited => "edited, not staged",
            Work::StagedAndEdited => "staged, and edited since",
            Work::NotTracked => "not tracked",
        };
    }
}

/// What:
///  Say for each path in the way what `git status` shows of it.
/// Why:
///  The person is told whether to commit,
/// and whether to `git add` first.
/// A path `status` lists nothing for holds an edit it was told not to compare,
/// or an ignored file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workInTheWay(session, root, repository, paths): Array<[string, Work]>;
/// ```
pub(crate) async fn work_in_the_way(
    session: &Session,
    root: &Path,
    repository: &[OsString],
    paths: &[Vec<u8>],
) -> Result<Vec<(String, Work)>, Bail> {
    let mut listed: HashMap<Vec<u8>, Work> = HashMap::new();
    for arguments in status_commands(paths, &["--no-renames", "--ignored=matching"]) {
        let mut request: GitRequest = own_pathspecs(GitRequest::new::<&str>(root, &[]));
        request.without_prefix = true;
        request.repository_selection = repository.to_vec();
        request.arguments = arguments;
        let status: GitOutput = match run_git_awaiting(&session.context, &request).await {
            Ok(found) => found,
            Err(error) => {
                return Err(Bail::from(format!("git status could not start: {error}")));
            }
        };
        for entry in status.stdout.split(is_nul_byte) {
            if entry.len() < 4 {
                continue;
            }
            let work: Work = match (entry[0], entry[1]) {
                (b'?', _) | (b'!', _) => Work::NotTracked,
                (b' ', _) => Work::Edited,
                (_, b' ') => Work::Staged,
                _ => Work::StagedAndEdited,
            };
            listed.insert(entry[3..].to_vec(), work);
        }
    }
    let mut found: Vec<(String, Work)> = Vec::new();
    for path in paths {
        let work: Work = listed.get(path.as_slice()).copied().unwrap_or(Work::Edited);
        found.push((path_message_text(path.as_slice()), work));
    }
    return Ok(found);
}

/// What:
///  The refusal for a merge that conflicts textually and cannot be left to resolve here.
/// Why:
///  The merge was computed from objects alone,
/// so nothing was changed;
/// the message names what stands in the way and the ways forward,
/// with staying in this worktree first where that is possible.
/// It never says whose work a file holds,
/// which the wrapper does not know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function conflictFinding({ reference, paths, why }): string;
/// ```
pub(crate) fn conflict_finding(
    reference: &str,
    paths: &[String],
    why: &WhyNotStopped,
) -> String {
    // The branch or commit word, after the mark that ends Git's options.
    let merge_operand: String = monochromatic_quoting_a_word_for_every_shell::shell_quotes::operand_after_the_end_of_options(reference.as_bytes());
    let elsewhere: String = format!(
        "merge in another linked worktree (`git worktree add -b merge-work ../merge-work <this branch>`, then `git merge {merge_operand}` \
         there, resolve, commit, and bring the result back with `git merge --ff-only merge-work` here)"
    );
    let rest: String = match why {
        WhyNotStopped::WorkInTheWay(work) => {
            let mut listed: Vec<String> = Vec::new();
            let mut named: Vec<String> = Vec::new();
            let mut untracked: Vec<String> = Vec::new();
            for (path, held) in work {
                listed.push(format!("{path} ({})", held.words()));
                named.push(quoted(path.as_str()));
                if *held == Work::NotTracked {
                    untracked.push(quoted(path.as_str()));
                }
            }
            let add: String = if untracked.is_empty() {
                String::new()
            } else {
                format!("`git add -- {}`, then ", untracked.join(" "))
            };
            format!(
                "The merge also writes files that hold uncommitted work: {}. Git cannot leave the conflict beside that work, \
                 so nothing was changed. Ways forward: commit that work here ({add}`git commit --message <message> -- {}`) \
                 and run `git merge {merge_operand}` here again; or {elsewhere}.",
                listed.join(", "),
                named.join(" ")
            )
        }
        WhyNotStopped::AnotherMergeIsOpen => format!(
            "Another merge is open in this checkout, so nothing was changed. Ways forward: run `git merge {merge_operand}` \
             here again once that merge is committed or aborted; or {elsewhere}."
        ),
        WhyNotStopped::Other(reason) => format!(
            "The conflict could not be left in this checkout ({reason}), so nothing was changed. Ways forward: {elsewhere}; \
             or rebase or adjust {reference} so that it no longer conflicts."
        ),
    };
    return render(
        CONFLICT_CODE,
        format!(
            "git merge {reference} was not run: merging it into the current branch conflicts in {}. {rest}",
            paths.join(", ")
        ),
    );
}

/// A word as a shell reads it back.
fn quoted(word: &str) -> String {
    return monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote(
        word.as_bytes(),
    );
}

/// What:
///  The refusal for a merge commit that was made but that Git refused to apply to the worktree.
/// Why:
///   The last step is Git's own,
/// and it can still refuse (an untracked file in the way,
/// a path changed after the check);
/// the branch,
/// the index and the worktree are then as they were,
/// and the commit stays unreachable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notAppliedFinding({ reference, detail }): string;
/// ```
pub fn not_applied_finding(
    reference: &str,
    detail: &str,
) -> String {
    return render(
        APPLY_REFUSED_CODE,
        format!(
            "git merge {reference} was not applied: Git refused to move the checkout to the merge ({detail}). The \
             branch, the index and the worktree are as they were. Valid ways forward: remove or move the files Git \
             names and merge again; or merge in a clean linked worktree and bring the result back with \
             `git merge --ff-only`."
        ),
    );
}

/// Finding text and the paths it names.
#[cfg(test)]
#[path = "merge_isolation_report_tests.rs"]
mod tests;
