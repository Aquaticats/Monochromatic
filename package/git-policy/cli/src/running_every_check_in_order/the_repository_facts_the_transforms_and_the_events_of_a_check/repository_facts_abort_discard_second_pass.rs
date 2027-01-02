//! What:
//!  Which paths whose worktree or index differs from Git's recorded conflict result are Git's own work:
//!  exactly what the word-level second merge pass wrote itself,
//!  or the postimage a recorded `rerere` resolution put there.
//! Why:
//!  The pass stages its own resolution and says so,
//!  and the same merge makes that same resolution again,
//!  so an abort would lose nothing by discarding it.
//!  The record keeps what the pass staged under the merge result it belongs to;
//!  a path whose index entry is not the recorded blob,
//!  or whose worktree differs from the index by a byte,
//!  is the person's own work and stays counted.
//!  One staged listing and one diff listing answer for every path together,
//!  so the abort starts Git a fixed number of times however many files the pass joined.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = withoutGitsOwnResolutions({ facts, autoMerge, worktree, index });
//! ```

use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_message::read_resolved_by_pass;
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_abort_discard_rerere::paths_a_recorded_rerere_resolution_put_there;
/// The interface whose `location` names the Git directory of this invocation.
/// What:
///     `RepositoryFacts` answers the repository location every fact asks for.
/// Why:
///     The record of the pass lives in the invocation's Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const location = facts.location();
/// ```
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_staged_entries::listing_arguments;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::git_directory;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_metadata::path_from_git_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::{
    is_nul_byte,
    is_space_byte,
};
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::ffi::OsString;

/// Whether one byte is the tab that ends a stage record's header.
fn is_tab(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// What:
///  The stage-0 blob object name of each path in one `git ls-files --stage -z` answer.
/// Why:
///  `--stage -z` prints one record per stage,
///  and the resolved entry the pass staged is stage 0;
///  one listing holds every path's record,
///  so no path needs a start of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oids = stagedOids('100644 abc 0\ta.txt\0'); // Map { 'a.txt' => 'abc' }
/// ```
fn staged_oids(answer: &[u8]) -> BTreeMap<Vec<u8>, Vec<u8>> {
    let mut oids: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::<Vec<u8>, Vec<u8>>::new();
    for record in answer.split(is_nul_byte) {
        if record.is_empty() {
            continue;
        }
        let Some(tab) = record.iter().position(is_tab) else {
            continue;
        };
        let mut words = record[..tab].split(is_space_byte);
        let (Some(_mode), Some(oid), Some(stage)) = (words.next(), words.next(), words.next())
        else {
            continue;
        };
        if stage == b"0" {
            oids.insert(record[tab + 1..].to_vec(), oid.to_vec());
        }
    }
    return oids;
}

/// What:
///  The argument list of one `git diff --name-only -z` over exactly these paths.
/// Why:
///  `:(top,literal)` matches each repository-relative name byte for byte from any folder,
///  `--no-relative` names every answer from the top,
///  and `--name-only -z` names every path whose worktree differs from its index entry in one answer,
///  so the paths whose worktree still holds exactly what the index holds are the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = [...pre, '--no-optional-locks', 'diff', '--no-relative', '--name-only', '-z', '--no-renames', '--', ':(top,literal)a.txt'];
/// ```
fn diff_arguments(
    global_prefix: &[OsString],
    paths: &[Vec<u8>],
) -> Option<Vec<OsString>> {
    let mut arguments: Vec<OsString> = global_prefix.to_vec();
    for token in [
        "--no-optional-locks",
        "diff",
        "--no-relative",
        "--name-only",
        "-z",
        "--no-renames",
        "--",
    ] {
        arguments.push(OsString::from(token));
    }
    for path in paths {
        let native = path_from_git_bytes(path)?;
        let mut literal: OsString = OsString::from(":(top,literal)");
        literal.push(native.as_os_str());
        arguments.push(literal);
    }
    return Some(arguments);
}

/// What:
///  The worktree and index paths kept when a recorded rerere postimage
///  or the word pass's own staged resolution is Git's own work.
/// Why:
///  The abort carve-out reads both lists once and asks these comparisons in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [worktree, index] = withoutGitsOwnResolutions(facts, autoMerge, worktreePaths, indexPaths);
/// ```
pub(super) fn without_gits_own_resolutions(
    facts: &mut GitFacts,
    auto_merge: &str,
    worktree_paths: Vec<Vec<u8>>,
    index_paths: Vec<Vec<u8>>,
) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
    let rerere: Vec<Vec<u8>> =
        paths_a_recorded_rerere_resolution_put_there(facts, worktree_paths.as_slice());
    let mut worktree: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(worktree_paths.len());
    for path in worktree_paths {
        if !rerere.contains(&path) {
            worktree.push(path);
        }
    }
    let excused: Vec<Vec<u8>> = paths_the_second_pass_resolved(
        facts,
        auto_merge,
        worktree.as_slice(),
        index_paths.as_slice(),
    );
    let mut kept_worktree: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(worktree.len());
    for path in worktree {
        if !excused.contains(&path) {
            kept_worktree.push(path);
        }
    }
    let mut kept_index: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(index_paths.len());
    for path in index_paths {
        if !excused.contains(&path) {
            kept_index.push(path);
        }
    }
    return (kept_worktree, kept_index);
}

/// What:
///  The candidate paths whose staged entry is the blob the second pass recorded
///  and whose worktree still holds exactly what the index holds.
/// Why:
///  A path that differs from the record by a byte,
///  or whose index entry was replaced,
///  is the person's work and must keep the abort refused.
///  One staged listing and one worktree diff answer for every recorded candidate together,
///  so the number of Git starts does not grow with the files the pass joined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsTheSecondPassResolved({ facts, autoMerge, worktreePaths, indexPaths }) { const record = readResolvedByPass(gitDir, autoMerge); const candidates = unique([...worktreePaths, ...indexPaths]).filter((p) => record.has(p)); const staged = stagedOids(lsFilesStage(candidates)); const changed = diffNameOnly(candidates); return candidates.filter((p) => staged.get(p) === record.get(p) && !changed.has(p)); }
/// ```
pub(super) fn paths_the_second_pass_resolved(
    facts: &mut GitFacts,
    auto_merge: &str,
    worktree_paths: &[Vec<u8>],
    index_paths: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    let Some(location) = facts.location().ok() else {
        return Vec::new();
    };
    let Some(git_dir) = git_directory(&location.identity) else {
        return Vec::new();
    };
    let Some(recorded) = read_resolved_by_pass(git_dir, auto_merge) else {
        return Vec::new();
    };
    let expected: BTreeMap<Vec<u8>, String> = recorded.into_iter().collect();
    let mut candidates: Vec<Vec<u8>> = Vec::new();
    for path in worktree_paths.iter().chain(index_paths.iter()) {
        if expected.contains_key(path) && !candidates.contains(path) {
            candidates.push(path.clone());
        }
    }
    if candidates.is_empty() {
        return Vec::new();
    }
    let Ok(listing) = listing_arguments(
        facts.global_prefix.as_slice(),
        "--stage",
        candidates.as_slice(),
    ) else {
        return Vec::new();
    };
    let Ok(staged_listing) = facts.query(listing, "the entries the second pass recorded") else {
        return Vec::new();
    };
    if !staged_listing.success {
        return Vec::new();
    }
    let staged_by_path: BTreeMap<Vec<u8>, Vec<u8>> = staged_oids(staged_listing.stdout.as_slice());
    let Some(comparison) = diff_arguments(facts.global_prefix.as_slice(), candidates.as_slice())
    else {
        return Vec::new();
    };
    let Ok(diff) = facts.query(
        comparison,
        "the worktree beside what the second pass staged",
    ) else {
        return Vec::new();
    };
    if !diff.success {
        return Vec::new();
    }
    let mut changed: BTreeSet<Vec<u8>> = BTreeSet::<Vec<u8>>::new();
    for path in diff.stdout.split(is_nul_byte) {
        if !path.is_empty() {
            changed.insert(path.to_vec());
        }
    }
    let mut excused: Vec<Vec<u8>> = Vec::new();
    for path in &candidates {
        let Some(oid) = staged_by_path.get(path) else {
            continue;
        };
        let Some(expected_oid) = expected.get(path) else {
            continue;
        };
        if oid.as_slice() == expected_oid.as_bytes() && !changed.contains(path) {
            excused.push(path.clone());
        }
    }
    return excused;
}
