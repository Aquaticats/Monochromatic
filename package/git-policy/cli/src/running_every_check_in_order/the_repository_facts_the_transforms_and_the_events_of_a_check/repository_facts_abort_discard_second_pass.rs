//! What:
//!  Which paths whose worktree or index differs from Git's recorded conflict result
//!  are exactly what the word-level second merge pass wrote itself.
//! Why:
//!  The pass stages its own resolution and says so,
//!  and the same merge makes that same resolution again,
//!  so an abort would lose nothing by discarding it.
//!  The record keeps what the pass staged under the merge result it belongs to;
//!  a path whose index entry is not the recorded blob,
//!  or whose worktree differs from the index by a byte,
//!  is the person's own work and stays counted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const excused = pathsTheSecondPassResolved({ facts, autoMerge, candidates });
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
use std::ffi::OsString;

/// Whether one byte is the tab that ends a stage record's header.
fn is_tab(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// Whether one byte is the NUL that ends a `-z` record.
fn record_ends(byte: &u8) -> bool {
    return *byte == 0;
}

/// The first stage-0 blob object name of `answer`,
///  or nothing when Git printed no stage-0 entry.
/// Why:
///  `--stage -z` prints one record per stage,
///  and the resolved entry the pass staged is stage 0.
fn stage_zero_oid(answer: &[u8]) -> Option<Vec<u8>> {
    for record in answer.split(record_ends) {
        let Some(tab) = record.iter().position(is_tab) else {
            continue;
        };
        let header: Vec<&[u8]> = record[..tab].split(|byte| return *byte == b' ').collect();
        let [_mode, oid, stage] = header.as_slice() else {
            continue;
        };
        if *stage == b"0" {
            return Some((*oid).to_vec());
        }
    }
    return None;
}

/// The argument list of one `git diff --quiet` over exactly one path.
/// Why:
///  `:(top,literal)` matches the repository-relative name byte for byte from any folder,
///  and `--quiet` answers zero only when the worktree holds exactly what the index does.
fn diff_arguments(
    global_prefix: &[OsString],
    path: &[u8],
) -> Option<Vec<OsString>> {
    let native = path_from_git_bytes(path)?;
    let mut arguments: Vec<OsString> = global_prefix.to_vec();
    for token in ["--no-optional-locks", "diff", "--quiet", "--"] {
        arguments.push(OsString::from(token));
    }
    let mut literal: OsString = OsString::from(":(top,literal)");
    literal.push(native.as_os_str());
    arguments.push(literal);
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
    let rerere = paths_a_recorded_rerere_resolution_put_there(facts, worktree_paths.as_slice());
    let worktree: Vec<Vec<u8>> = worktree_paths
        .into_iter()
        .filter(|path| return !rerere.contains(path))
        .collect();
    let excused = paths_the_second_pass_resolved(facts, auto_merge, worktree.as_slice(), index_paths.as_slice());
    return (
        worktree.into_iter().filter(|path| return !excused.contains(path)).collect(),
        index_paths.into_iter().filter(|path| return !excused.contains(path)).collect(),
    );
}

/// What:
///  The candidate paths whose staged entry is the blob the second pass recorded
///  and whose worktree still holds exactly what the index holds.
/// Why:
///  A path that differs from the record by a byte,
///  or whose index entry was replaced,
///  is the person's work and must keep the abort refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsTheSecondPassResolved({ facts, autoMerge, worktreePaths, indexPaths }) { const record = readResolvedByPass(gitDir, autoMerge); return candidates.filter((p) => record.get(p) === stagedOid(p) && worktreeMatchesIndex(p)); }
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
    let mut candidates: Vec<Vec<u8>> = Vec::new();
    for path in worktree_paths.iter().chain(index_paths.iter()) {
        if !candidates.contains(path) {
            candidates.push(path.clone());
        }
    }
    let mut excused: Vec<Vec<u8>> = Vec::new();
    for path in &candidates {
        let Some((_, expected_oid)) = recorded
            .iter()
            .find(|(recorded_path, _)| return recorded_path == path)
        else {
            continue;
        };
        let Ok(listing) = listing_arguments(
            facts.global_prefix.as_slice(),
            "--stage",
            std::slice::from_ref(path),
        ) else {
            continue;
        };
        let Ok(staged) = facts.query(listing, "the entry the second pass recorded") else {
            continue;
        };
        if !staged.success {
            continue;
        }
        let Some(oid) = stage_zero_oid(staged.stdout.as_slice()) else {
            continue;
        };
        if oid != expected_oid.as_bytes() {
            continue;
        }
        let Some(quiet_arguments) = diff_arguments(facts.global_prefix.as_slice(), path.as_slice())
        else {
            continue;
        };
        let Ok(diff) = facts.query(
            quiet_arguments,
            "the worktree beside what the second pass staged",
        ) else {
            continue;
        };
        if diff.code == Some(0) {
            excused.push(path.clone());
        }
    }
    return excused;
}
