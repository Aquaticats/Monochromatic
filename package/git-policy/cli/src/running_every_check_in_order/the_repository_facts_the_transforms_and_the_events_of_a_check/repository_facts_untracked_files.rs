//! What:
//!  The untracked-and-tracked fact of the real-Git provider:
//!  the worktree's untracked files whose paths a revision's tree also tracks.
//! Why:
//!   An abort restores a tree with a reset,
//!  and Git refuses that reset while an untracked file stands where the tree has one,
//!  naming the files:
//!  "The following untracked working tree files would be overwritten by reset".
//!  Nothing is lost then,
//!  and the command does not run,
//!  so a wrapper that saved a copy and said the abort runs would be describing something that did not happen.
//!  Measured with Git 2.56.0 for every abort form,
//!  including an untracked file whose content is the tree's own.
//!  The query and its reading live beside the provider,
//!  as `repository_facts_ignored_files.rs` holds its sibling fact,
//!  so the provider's own file stays the interface and the order of its answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // untrackedFilesTheTreeTracks(facts, 'rebase-merge/orig-head') => ['victim.txt']
//! ```

/// The tree resolution this fact shares with the entries question.
use super::repository_facts_the_tree_word_resolution::paths_the_word_writes;
/// How the stored revision is resolved,
/// with no branch,
/// tag or guess reading.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::TreeWordForm;
/// The readings of one `git ls-files --others` answer over the asked paths.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::{
    nul_separated_paths,
    replaced_answers,
    untracked_paths_queries,
    with_ancestors,
};
/// The provider whose Git,
///  global options and environment answer the queries.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// The captured-query runner's output type.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
/// `OsStr` is borrowed operating-system text of raw bytes.
use std::ffi::OsStr;

/// What:
///  The worktree's untracked files whose paths the given revision's tree also tracks,
///  as Git printed them.
/// Why:
///   The revision is the one the command's own abort restores,
///  read by the caller from the same state the abort reads;
///  a tree that cannot be read is a failure,
///  never an empty answer,
///  because the refusal it earns must not read as clean.
///  A tree creates the directories its paths need,
///  so every directory on the way to a tracked path is asked about too:
///  an untracked file where one of them must go is lost to the same reset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function untrackedFilesTheTreeTracks(facts: GitFacts, revision: string): Promise<string[]>;
/// ```
pub(crate) fn untracked_files_the_tree_tracks(
    facts: &mut GitFacts,
    revision: &OsStr,
    written_paths: Option<&[Vec<u8>]>,
) -> Result<Vec<String>, String> {
    // The revision the abort restores; a tree Git did not list is a failure that names the word and the opt-out.
    let Some(mut tracked): Option<Vec<Vec<u8>>> =
        paths_the_word_writes(facts, revision, TreeWordForm::AS_A_STORED_OBJECT)?
    else {
        return Err(format!(
            "Git could not read the tree of a revision: the operation's own record names `{}`, which is no object this repository holds",
            revision.to_string_lossy()
        ));
    };
    if let Some(only) = written_paths {
        // A set lets each tree path be compared with the paths the write can touch in one lookup.
        let wanted: std::collections::BTreeSet<&[u8]> = only.iter().map(Vec::as_slice).collect();
        let mut only_written: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(tracked.len());
        for path in std::mem::take(&mut tracked) {
            if wanted.contains(path.as_slice()) {
                only_written.push(path);
            }
        }
        tracked = only_written;
    }
    if tracked.is_empty() {
        return Ok(Vec::<String>::new());
    }
    let with_directories: Vec<Vec<u8>> = with_ancestors(tracked.as_slice());
    // A directory no tree names is left out, so a pathspec never makes Git walk an ignored build folder.
    let asked: Vec<Vec<u8>> =
        super::repository_facts_abort_discard_worktree_entries::paths_a_write_could_replace(
            facts,
            with_directories.as_slice(),
            tracked.as_slice(),
        );
    // Git answers for these paths alone, so no query walks the worktree.
    let mut shared: Vec<String> = Vec::<String>::new();
    for query in untracked_paths_queries(facts.global_prefix.as_slice(), asked.as_slice()) {
        let output: MetadataOutput = facts.query(query, "the untracked files")?;
        if !output.success {
            let detail: String = String::from_utf8_lossy(output.stderr.as_slice())
                .lines()
                .next()
                .unwrap_or_default()
                .trim()
                .to_string();
            return Err(format!("Git could not read the untracked files: {detail}"));
        }
        for path in replaced_answers(
            asked.as_slice(),
            tracked.as_slice(),
            nul_separated_paths(output.stdout.as_slice()).as_slice(),
        ) {
            shared.push(String::from_utf8_lossy(path.as_slice()).into_owned());
        }
    }
    return Ok(shared);
}

/// The tree readings and the answers over them.
#[cfg(test)]
#[path = "repository_facts_untracked_files_tests.rs"]
mod tests;
