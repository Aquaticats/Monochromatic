//! What:
//!  The word-level second pass for a merge computed from objects:
//! given the tree `git merge-tree` wrote and the stages of its conflicted paths,
//! the tree the merge would have if every conflicted file resolves by word,
//! or nothing.
//!  It also names the attribute tree those merges read,
//! so the `union` line of `.gitattributes` applies without a worktree,
//! and the tree the second pass reads the `merge` attribute from.
//! Why:
//!  The isolated merge,
//! the auto-push reconcile merge and the commit replay merge never touch a worktree.
//! They publish or commit a merge only when it is whole,
//! so a tree is returned only when every conflicted path resolved;
//! one path left over keeps the conflict as Git reported it,
//! and nothing is written for it except the unreferenced objects.
//!  Without a worktree Git finds no `.gitattributes` unless it is told where to read them (`GIT_ATTR_SOURCE`,
//!  `git --attr-source`,
//! `attr.tree`;
//! `doc/planning/cli-git-merge-auto-resolution.md`,
//! "Does git merge-tree honour a merge driver").
//! The tree of the first side's tip is the one the person's own checkout of that branch reads,
//! and it is what `git merge-tree` itself reads.
//! The tree the merge produced is what the second pass reads
//! (`git check-attr --source=<tree>`),
//! so a `merge` rule the merge itself introduces governs the pass;
//! a `.gitattributes` that merge left conflicted names no source,
//! so no candidate of it is merged.
//!
//! Where that attribute tree is read from lives in `merge_second_pass_tree_attributes.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const resolved = await resolveTree(runner, { commonDir, tree, conflicts }); // { tree, merged } | undefined
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places_repository::prepare_repository_scratch;
/// The jobs of the blocking pool that make this step's file calls,
/// so a disk that makes them wait holds no worker of the runtime
/// (`doc/planning/git-policy-cli-full-tokio.md`,
/// "Blocking files,
/// fsync and the runtime's own shutdown").
/// The names the scratch places are made under,
///  which this program states and the library spells none of.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::second_pass;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_conflicts::Conflict;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_git_runner::GitRunner;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_objects::{
    tree_with_files,
    write_blob,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_report::{
    INPUTS_HINT,
    journal_merged,
    report_lines,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree_attributes::AttributeProbe;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree_attributes::merge_attribute_source;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::{
    AttributeSource,
    Left,
    Merged,
    Verdict,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text;
use std::path::Path;

/// Import the tag this module's diagnostics carry.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree_attributes::TAG;

/// A merge tree whose every conflicted file resolved.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Resolved {
    /// The tree with the merged files in place of the conflicted ones.
    pub tree: String,
    /// The files that were merged,
    /// with their parts.
    pub merged: Vec<Merged>,
}

/// What:
///  What the word-level pass made of the conflicts of one merge tree:
///  the tree with the resolved files in place when at least one resolved,
///  the files it settled,
///  and the paths still in conflict.
/// Why:
///  A parked merge keeps the files the pass settled in its saved tree,
///  names their parts on standard error,
///  and lists only the files still in conflict for the person to resolve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreePass = { tree: string | undefined; merged: Merged[]; left: Uint8Array[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TreePass {
    /// The tree with the merged files written,
    /// or nothing when no file was merged.
    pub tree: Option<String>,
    /// The files the pass settled,
    /// with their parts.
    pub merged: Vec<Merged>,
    /// The conflicted paths still left to the person.
    pub left: Vec<Vec<u8>>,
}

/// What:
///  The tree a merge's conflicted files resolve to by word where they can,
/// and which paths remain conflicted.
/// Why:
///  See the module comment.
///  A path left unresolved keeps its conflict and makes no tree change itself.
/// Every failure goes to the diagnostic log with the path it concerns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveTreeKeepingLeft(runner, commonDir, tree, conflicts): Promise<TreePass | undefined>;
/// ```
pub async fn resolve_tree_keeping_left(
    runner: &dyn GitRunner,
    common_dir: &Path,
    tree: &str,
    conflicts: &[Conflict],
    probe: &AttributeProbe<'_>,
) -> Option<TreePass> {
    if conflicts.is_empty() {
        return None;
    }
    let source: AttributeSource<'_> = merge_attribute_source(tree, conflicts, probe).await;
    let verdicts: Vec<Verdict> = match second_pass(runner, conflicts, source).await {
        Ok(found) => found,
        Err(reason) => {
            debug(
                TAG,
                format!("the second pass could not run, so the conflicts stay: {reason}").as_str(),
            );
            return None;
        }
    };
    let mut merged: Vec<Merged> = Vec::new();
    let mut left: Vec<String> = Vec::new();
    let mut left_paths: Vec<Vec<u8>> = Vec::new();
    for verdict in verdicts {
        match verdict {
            Verdict::Merged(file) => merged.push(*file),
            Verdict::Left {
                path,
                why,
            } => {
                left_paths.push(path.clone());
                left.push(format!(
                    "{} ({})",
                    path_message_text(path.as_slice()),
                    left_words(&why)
                ));
            }
        }
    }
    if !left.is_empty() {
        debug(
            TAG,
            format!(
                "the merge stays conflicted; left to the person: {}",
                left.join(", ")
            )
            .as_str(),
        );
    }
    if merged.is_empty() {
        return Some(TreePass {
            tree: None,
            merged,
            left: left_paths,
        });
    }
    let mut oids: Vec<String> = Vec::new();
    for file in &merged {
        match write_blob(runner, file.bytes.as_slice()).await {
            Ok(oid) => oids.push(oid),
            Err(reason) => {
                debug(
                    TAG,
                    format!(
                        "the merged blob of {} could not be written: {reason}",
                        path_message_text(file.path.as_slice())
                    )
                    .as_str(),
                );
                return None;
            }
        }
    }
    // Making the scratch directory, and the sweep of the repository scratch it makes, are file calls and a walk that can wait
    //  on a disk, so a job of the blocking pool makes them.
    let common_directory: std::path::PathBuf = common_dir.to_path_buf();
    let scratch = match run_blocking_job_within_the_budget(move || {
        return prepare_repository_scratch(common_directory.as_path(), SCRATCH_PLACES);
    })
    .await
    {
        Ok(Ok(found)) => found,
        Ok(Err(reason)) => {
            debug(
                TAG,
                format!("no scratch directory for the second pass: {reason}").as_str(),
            );
            return None;
        }
        // The system gave the pool no thread, so no scratch directory was made and the second pass has none.
        Err(refused) => {
            debug(
                TAG,
                format!("no scratch directory for the second pass: {refused}").as_str(),
            );
            return None;
        }
    };
    let name: String = match random_uuid() {
        Ok(found) => found,
        Err(reason) => {
            debug(
                TAG,
                format!("no unique name for the scratch index: {}", reason.0).as_str(),
            );
            return None;
        }
    };
    let index = scratch.join(format!("second-pass-{name}.index"));
    let mut files: Vec<(&[u8], u32, &str)> = Vec::new();
    for (file, oid) in merged.iter().zip(oids.iter()) {
        files.push((file.path.as_slice(), file.mode, oid.as_str()));
    }
    let rewritten: Result<String, String> =
        tree_with_files(runner, tree, files.as_slice(), index.as_path()).await;
    // The removal of the scratch index is a file call that can wait on a disk, so a job of the blocking pool makes it.
    let removing: std::path::PathBuf = index.clone();
    let removed = run_blocking_job_within_the_budget(move || {
        return std::fs::remove_file(removing.as_path());
    })
    .await;
    match removed {
        // The index went, which is all this step asks of the removal.
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            debug(TAG, format!("the scratch index could not be removed ({error}); the repository scratch sweep collects it").as_str());
        }
        // The name may still be there, and the repository scratch sweep is what collects it.
        Err(refused) => {
            debug(TAG, format!("the scratch index could not be removed ({refused}); the repository scratch sweep collects it").as_str());
        }
    }
    return match rewritten {
        Ok(found) => Some(TreePass {
            tree: Some(found),
            merged,
            left: left_paths,
        }),
        Err(reason) => {
            debug(
                TAG,
                format!("the merged tree could not be built: {reason}").as_str(),
            );
            None
        }
    };
}

/// What:
///  The tree of a merge whose conflicted files all resolve by word,
/// or `None` when any does not or Git fails.
/// Why:
///   See the module comment.
/// Every reason for `None` goes to the diagnostic log with the path it concerns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveTree(runner, commonDir, tree, conflicts): Promise<Resolved | undefined>;
/// ```
pub async fn resolve_tree(
    runner: &dyn GitRunner,
    common_dir: &Path,
    tree: &str,
    conflicts: &[Conflict],
    probe: &AttributeProbe<'_>,
) -> Option<Resolved> {
    let pass: TreePass =
        resolve_tree_keeping_left(runner, common_dir, tree, conflicts, probe).await?;
    if !pass.left.is_empty() {
        return None;
    }
    return match pass.tree {
        Some(resolved_tree) => Some(Resolved {
            tree: resolved_tree,
            merged: pass.merged,
        }),
        None => None,
    };
}

/// What:
///  The same tree for a caller that is not inside the runtime,
/// entered on the runtime once.
/// Why:
///   The isolated merge and the commit replay merge compute their merge on a thread of their own,
/// which enters the runtime for every Git start it makes;
/// this face is the same one entry,
/// and the pass,
/// the questions and the logs are the awaited face's,
/// so a merge from objects resolves the same way however it was reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runOnRuntime(() => resolveTree(runner, commonDir, tree, conflicts, probe))
/// ```
pub fn resolve_tree_on_the_runtime(
    runner: &dyn GitRunner,
    common_dir: &Path,
    tree: &str,
    conflicts: &[Conflict],
    probe: &AttributeProbe<'_>,
) -> Option<Resolved> {
    return match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(resolve_tree(
        runner, common_dir, tree, conflicts, probe,
    )) {
        Ok(found) => found,
        Err(refusal) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
                TAG,
                format!("the second pass could not be run, so the conflicts stay: {refusal}")
                    .as_str(),
            );
            None
        }
    };
}

/// Why a path was left,
/// in words for the diagnostic log.
fn left_words(why: &Left) -> String {
    return match why {
        Left::MissingStage => String::from("a stage is missing"),
        Left::NotAPlainFile => String::from("not a plain file with one mode"),
        Left::Binary => String::from("binary"),
        Left::TooLarge => String::from("too large"),
        Left::Driver(value) => format!("merge attribute {value}"),
        Left::Overlap(count) => format!(
            "{count} regions hold two changes of the same words, or a word merge of one would write a doubled word or a line no side holds, or a region's split-shaped line is not the only one that could be Git's"
        ),
        Left::UnknownAttributes => {
            String::from("a .gitattributes of the merge is itself conflicted")
        }
    };
}

/// The lines that list the parts of the merged files,
/// and the sentence that says how to read an input they name,
/// without sending anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = [...merged.flatMap((file) => reportLines(prefix, file)), ...(merged.some((file) => file.parts.length > 0) ? [`${prefix}${INPUTS_HINT}`] : [])];
/// ```
pub fn report(
    prefix: &str,
    merged: &[Merged],
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut parts: usize = 0;
    for file in merged {
        parts += file.parts.len();
        lines.extend(report_lines(prefix, file));
    }
    if parts > 0 {
        lines.push(format!("{prefix}{INPUTS_HINT}"));
    }
    return lines;
}

/// What:
///  Send the journal entries for the merged files and return the lines that list their parts.
/// Why:
///   The entries are sent only when the merge is used,
/// so the journal never says a merge happened that was discarded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function announce(prefix: string, sender: [identifier: string, operation: string], merged: Merged[]): string[];
/// ```
pub fn announce(
    prefix: &str,
    sender: (&str, &str),
    merged: &[Merged],
) -> Vec<String> {
    let (identifier, operation): (&str, &str) = sender;
    for file in merged {
        journal_merged(identifier, operation, file);
    }
    return report(prefix, merged);
}

/// Controls for the attribute source and for the tree of a resolved merge.
#[cfg(test)]
#[path = "merge_second_pass_tree_tests.rs"]
mod tests;
