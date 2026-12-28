//! What:
//!  The merge commit of a saved merge worked out again on the target as it stands,
//!  through the tree steps and the checks of a first merge.
//! Why:
//!  A merge made again passes what a first merge passes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { merged, report } = commitTheMerge(place, session, intent, [head, tip, typed]); // throws the reason
//! ```

/// What:
///  The line that says which saved merges may be tried,
///  the record,
///  its two ways to be written and the lock look.
/// Why:
///  The records are the only list of what waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listMergeIntents, parseMergeIntent, replaceMergeIntent, ownerLiveness } from './journal';
/// ```
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
};
/// The block that names the files the word pass merged,
/// added to a message.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_message::{
    message_with_the_block,
    part_lines_block,
};
/// The lines that name those files for the person.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree::announce;
/// What the second pass did with one file.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::Merged;
/// Running Git in the worktree,
/// and its merge configuration.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::{
    GitAnswerFailure,
    Session,
    read_config,
};
/// The commit of a merge,
/// as a first merge makes it.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_apply_commit::commit_merge;
/// The merge tree of a first merge,
/// built files and second pass included.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_merge_tree::{
    TheCheckout,
    merge_tree_awaiting,
};
/// The checks a first merge's tree passes before it is committed.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_round_tree_checks_after_the_rises::{
    TheTreeChecks,
    TreeChecksAfterTheRises,
    tree_checks_after_the_rises,
};
/// The endings a merge step can have,
/// and the way version corrections are staged.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    MergeConfig,
};
/// The options of a merge.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_options::{
    MergeShape,
    ParsedMerge,
    Signing,
    parse_merge_shape,
};
/// The rule that warns about a closing word before an issue reference.
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::rule_commit_message_closing_keyword::closing_keyword_warning_sentences;
/// Reading paths out of `diff-tree`.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::paths_a_dirty_worktree_holds::diff_paths;
/// Where Git is and what it answered.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitOutput,
};
/// The number this command is known by in the journal.
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::writing_to_the_system_journal::CLIENT_IDENTIFIER;
/// An owned operating system string.
use std::ffi::OsString;
/// What:
///  The items of the sibling file.
/// Why:
///  This step is made of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WhereTheSavedMergesAre, short, path_list, the_words_of } from './saved_merge_made_again_questions';
/// ```
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::{
    AgainStop,
    WhereTheSavedMergesAre,
    short,
    path_list,
    the_words_of,
};

/// What:
///  The merge commit of `tip` onto `head` as a first merge would make it,
///  with the lines that report it,
///  or why there is none.
/// Why:
///  The tree goes through the same second pass,
///  built files and tree checks,
///  and the message is the saved commit's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commitTheMerge(place, session, intent, ends): { merged: string; report: string };  // throws the reason
/// ```
pub(super) fn commit_the_merge(
    place: &WhereTheSavedMergesAre<'_>,
    session: &Session,
    intent: &MergeIntent,
    ends: (&str, &str, &str),
) -> Result<(String, String), AgainStop> {
    let lookups: GitLookups<'_> = GitLookups {
        session,
    };
    let (head, tip, typed): (&str, &str, &str) = ends;
    // What: `map_err` turns the start failure into the reason text; `?` returns it.
    // Why:  the saved commit is where the message and the signature are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const saved = git(['cat-file', 'commit', intent.newOid]);
    // ```
    let saved: GitOutput = lookups
        .run(&["cat-file", "commit", intent.new_oid.as_str()])
        .map_err(AgainStop::from_git_answer)?;
    if !saved.succeeded() {
        return Err(AgainStop::Not(format!(
            "the saved merge commit {} cannot be read",
            intent.new_oid
        )));
    }
    // What: `windows(2)` is every pair of neighbouring bytes, `position` the first pair of line feeds.
    // Why:  a commit's message follows the first empty line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const headerEnd = saved.indexOf('\n\n');
    // ```
    let Some(header_end) = saved
        .stdout
        .windows(2)
        .position(|pair| return pair == b"\n\n")
    else {
        return Err(AgainStop::Not(format!(
            "the saved merge commit {} holds no message",
            intent.new_oid
        )));
    };
    if saved.stdout[..header_end]
        .split(|byte| return *byte == b'\n')
        .any(|line| return line.starts_with(b"gpgsig "))
    {
        return Err(AgainStop::Not(String::from(
            "the saved merge commit is signed, and it is not signed again without you",
        )));
    }
    let mut message: Vec<u8> = saved.stdout[header_end + 2..].to_vec();
    let mut shape: MergeShape = match parse_merge_shape(&[OsString::from(typed)]) {
        ParsedMerge::Supported(found) => found,
        ParsedMerge::Unsupported(reason) => return Err(AgainStop::Not(reason.to_string())),
    };
    // What: signing is switched off for this commit.
    // Why:  the saved commit was not signed, whatever `commit.gpgSign` says now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shape.signing = 'never';
    // ```
    shape.signing = Signing::Never;
    let (tree, second_pass): (String, Vec<Merged>) = the_tree(place, session, &shape, ends)?;
    let touched: Vec<Vec<u8>> = diff_paths(
        lookups
            .run(&[
                "diff-tree",
                "-r",
                "--name-only",
                "-z",
                "--no-renames",
                head,
                tip,
            ])
            .map_err(AgainStop::from_git_answer)?
            .stdout
            .as_slice(),
    );
    // What: the checks of the merged tree, whose refusal becomes the reason.
    // Why:  a merge made again passes what a first merge passes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checks = treeChecksAfterTheRises({ session, head, tree, touched, ... });
    // ```
    let checks: TreeChecksAfterTheRises = tree_checks_after_the_rises(&TheTreeChecks {
        session,
        root: place.root,
        git_dir: place.git_dir,
        common_dir: place.common_dir,
        head,
        tree: tree.as_str(),
        touched: touched.as_slice(),
        reference: short(typed),
        write_corrections: place.write_corrections,
        repository: place.repository,
        open_merge: None,
    })
    .map_err(a_tree_stop)?;
    // What: paths the merge writes that hold uncommitted work of the person's.
    // Why:  nothing of theirs is written over, and carrying it is a choice their own merge makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (checks.overlap.length > 0) throw ...;
    // ```
    if !checks.overlap.is_empty() {
        return Err(AgainStop::Wait(format!(
            "uncommitted changes to files it writes in the worktree of the target ({}), which must be committed or put aside",
            path_list(checks.overlap.as_slice())
        )));
    }
    if let Some(block) = part_lines_block(second_pass.as_slice())
        && !String::from_utf8_lossy(message.as_slice()).contains(block.as_str())
    {
        message = message_with_the_block(message.as_slice(), block.as_str());
    }
    let mut report: String = String::new();
    for sentence in closing_keyword_warning_sentences(message.as_slice()) {
        report.push_str(format!("monochromatic-git-policy-cli: warning: {sentence}\n").as_str());
    }
    if !second_pass.is_empty() {
        for line in announce(
            "monochromatic-git-policy-cli: ",
            (CLIENT_IDENTIFIER, "merge"),
            second_pass.as_slice(),
        ) {
            report.push_str(line.as_str());
            report.push('\n');
        }
    }
    if let Some(existing) = merge_already_in_upstream(
        session,
        intent.target_ref.as_deref(),
        head,
        tip,
        checks.raised_tree.as_str(),
    ) {
        return Ok((existing, report));
    }
    let config: MergeConfig = read_config(session).map_err(AgainStop::from_git_answer)?;
    let merged: String = commit_merge(
        session,
        &shape,
        &config,
        (head, tip, checks.raised_tree.as_str()),
        message,
    )
    .map_err(AgainStop::from_git_answer)?;
    return Ok((merged, report));
}

/// What:
///  A merge already on the target branch's upstream whose parents and tree are the one this merge would make.
/// Why:
///  The service or another finisher can publish a merge of the same work first under another commit id;
///  making the saved merge again beside it leaves the branch and its upstream diverged.
fn merge_already_in_upstream(
    session: &Session,
    target_ref: Option<&str>,
    head: &str,
    tip: &str,
    tree: &str,
) -> Option<String> {
    let branch: &str = target_ref?.strip_prefix("refs/heads/")?;
    let upstream: String = session
        .text(&[
            "rev-parse",
            "--verify",
            "--quiet",
            format!("{branch}@{{upstream}}").as_str(),
        ])
        .ok()?;
    if upstream.is_empty() || upstream == head {
        return None;
    }
    let upstream_tree: String = session
        .text(&["rev-parse", format!("{upstream}^{{tree}}").as_str()])
        .ok()?;
    if upstream_tree != tree {
        return None;
    }
    let first: String = session
        .text(&["rev-parse", format!("{upstream}^1").as_str()])
        .ok()?;
    let second: String = session
        .text(&["rev-parse", format!("{upstream}^2").as_str()])
        .ok()?;
    if (first == head && second == tip) || (first == tip && second == head) {
        return Some(upstream);
    }
    return None;
}

/// What:
///  The merged tree of the two commits,
///  or why there is none.
/// Why:
///  This is the tree step of a first merge,
///  asked for without its parking and without its stop in the checkout:
///  both would write for a person who is not at this command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theTree(place, session, shape, ends): { tree: string; secondPass: Merged[] };  // throws the reason
/// ```
pub(super) fn the_tree(
    place: &WhereTheSavedMergesAre<'_>,
    session: &Session,
    shape: &MergeShape,
    ends: (&str, &str, &str),
) -> Result<(String, Vec<Merged>), AgainStop> {
    // What: `run_on_runtime` waits for an asynchronous step from this ordinary function.
    //       `main_checkout: true` makes a conflict come back with the conflicted paths.
    // Why:  the tree step is written for the runtime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const computed = await mergeTree(session, shape, ends, places, repository, { mainCheckout: true });
    // ```
    let computed = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(merge_tree_awaiting(
        session,
        shape,
        ends,
        (place.common_dir, place.root, place.environment),
        place.repository,
        &TheCheckout {
            clean_for_native: false,
            main_checkout: true,
            in_the_way: &[],
            open_merge: false,
        },
    ))
    .map_err(|error| return AgainStop::Not(error.to_string()))?;
    return match computed {
        Ok(found) => Ok(found),
        Err(Bail::Conflict(_tree, paths, _report)) => Err(AgainStop::Conflict(format!(
            "what was typed conflicts with what the target now holds, in {}",
            path_list(paths.as_slice())
        ))),
        Err(stop) => Err(a_tree_stop(stop)),
    };
}

/// What:
///  One Git query whose failure carries its kind.
/// Why:
///  The kind of failure decides whether the merge waits or ends,
///  and the words alone must not decide it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = (args) => session.run(args) // throws { kind, why }
/// ```
struct GitLookups<'a> {
    /// The session whose Git runs.
    session: &'a Session,
}

impl GitLookups<'_> {
    /// Run one query and keep whether Git could not start.
    fn run(
        &self,
        arguments: &[&str],
    ) -> Result<GitOutput, GitAnswerFailure> {
        return self
            .session
            .run(arguments)
            .map_err(GitAnswerFailure::CouldNotStart);
    }
}

/// What:
///  The ending a Git answer failure gives one saved merge.
/// Why:
///  A test checks that the kind decides and the words do not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const againStopFromAGitFailure = (failure) => failure.kind === 'could-not-start' ? wait(...) : not(...);
/// ```
#[cfg(test)]
pub(crate) fn again_stop_from_a_git_failure(failure: GitAnswerFailure) -> AgainStop {
    return AgainStop::from_git_answer(failure);
}

impl AgainStop {
    /// A Git failure that could not start waits,
    /// and a refusal ends the record.
    fn from_git_answer(failure: GitAnswerFailure) -> AgainStop {
        return match failure {
            GitAnswerFailure::CouldNotStart(why) => {
                AgainStop::Wait(format!("a Git process that can start ({why})"))
            }
            GitAnswerFailure::Refused(why) => AgainStop::Not(why),
        };
    }
}

/// What:
///  What a tree step's stop means for a saved merge.
/// Why:
///  A question Git did not answer leaves the record waiting,
///  whether Git did not start or ended with an error,
///  while a tree check's refusal is permanent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aTreeStop = (stop) => stop.kind === 'forward' ? wait('an answer from Git ...') : not(wordsOf(stop));
/// ```
fn a_tree_stop(stop: Bail) -> AgainStop {
    if matches!(stop, Bail::Forward(_)) {
        return AgainStop::Wait(String::from(
            "an answer from Git about this merge, which Git did not give this time",
        ));
    }
    return AgainStop::Not(the_words_of(stop));
}
