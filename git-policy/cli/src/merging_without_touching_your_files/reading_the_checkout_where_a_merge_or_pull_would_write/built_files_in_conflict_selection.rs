//! What:
//!  Which conflicts a built-files setting covers,
//!  and whether a task changed only the paths its pattern names.
//! Why:
//!  The owner's answer of 2026-12-16 covers a merge only when every conflicted path is a built file,
//!  and counts a task that writes another file as a real conflict;
//!  both questions are answered here without reading or writing anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const matched = entriesForConflicts(entries, conflicts); // [{ entry, matcher }] | undefined
//! const inside = judgeChanges(task, matcher, changes);    // paths or reason
//! ```

/// One configured built-file entry and its compiled matcher.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::built_files_settings::{
    BuiltFileEntry,
    compile_pattern,
    pattern_matches,
};
/// One conflicted path from `git merge-tree`.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_conflicts::Conflict;
/// The snapshot change records a task's files are judged as.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::built_files_in_conflict_snapshot::{
    ChangeKind,
    ChangedPath,
};
/// Git's own pattern matcher.
use ignore::gitignore::Gitignore;

/// The conflict path as `/`-separated text,
/// or nothing when its bytes are not UTF-8.
pub(crate) fn conflict_text(conflict: &Conflict) -> Option<String> {
    return std::str::from_utf8(conflict.path.as_slice())
        .ok()
        .map(String::from);
}

/// Whether at least one chosen entry's pattern covers `path`.
fn covered_by(
    matched: &[(BuiltFileEntry, Gitignore)],
    path: &str,
) -> bool {
    for (_, matcher) in matched {
        if pattern_matches(matcher, path) {
            return true;
        }
    }
    return false;
}

/// What:
///  The configured entries that name at least one conflicted path,
///  with a compiled matcher for each,
///  or nothing when some conflict is outside every pattern.
/// Why:
///  Only those entries whose patterns match a conflicted path run,
///  and a conflict outside them keeps the merge a real conflict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entriesForConflicts(entries, conflicts): [{ entry, matcher }] | undefined;
/// ```
pub(crate) fn entries_for_conflicts(
    entries: &[BuiltFileEntry],
    conflicts: &[Conflict],
) -> Result<Option<Vec<(BuiltFileEntry, Gitignore)>>, String> {
    if conflicts.is_empty() {
        return Ok(None);
    }
    let mut paths: Vec<String> = Vec::<String>::with_capacity(conflicts.len());
    for conflict in conflicts {
        let Some(text) = conflict_text(conflict) else {
            return Ok(None);
        };
        paths.push(text);
    }
    let mut compiled: Vec<(BuiltFileEntry, Gitignore)> = Vec::new();
    let mut chosen: Vec<bool> = vec![false; entries.len()];
    for (index, entry) in entries.iter().enumerate() {
        let matcher = compile_pattern(entry.pattern.as_str())?;
        for path in &paths {
            if pattern_matches(&matcher, path.as_str()) {
                chosen[index] = true;
            }
        }
        compiled.push((entry.clone(), matcher));
    }
    let mut matched: Vec<(BuiltFileEntry, Gitignore)> = Vec::new();
    for (index, pair) in compiled.into_iter().enumerate() {
        if chosen[index] {
            matched.push(pair);
        }
    }
    for path in &paths {
        if !covered_by(matched.as_slice(), path.as_str()) {
            return Ok(None);
        }
    }
    if matched.is_empty() {
        return Ok(None);
    }
    return Ok(Some(matched));
}

/// What:
///  List the changed paths a task wrote outside its pattern,
///  and the built paths it wrote inside it,
///  or the reason it deleted a built file.
/// Why:
///  A task may only write files its pattern names;
///  anything else makes the merge a real conflict and names the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judgeChanges(task, matcher, changes): string[]; // throws a reason naming task and paths
/// ```
pub(crate) fn judge_changes(
    task: &str,
    matcher: &Gitignore,
    changes: &[ChangedPath],
) -> Result<Vec<String>, String> {
    let mut outside: Vec<String> = Vec::new();
    let mut inside: Vec<String> = Vec::new();
    for change in changes {
        if !pattern_matches(matcher, change.path.as_str()) {
            outside.push(change.path.clone());
            continue;
        }
        if change.kind == ChangeKind::Deleted {
            return Err(format!(
                "task {task} deleted the built file {}",
                change.path
            ));
        }
        inside.push(change.path.clone());
    }
    if !outside.is_empty() {
        return Err(format!(
            "task {task} wrote other files: {}",
            outside.join(", ")
        ));
    }
    return Ok(inside);
}

/// Selection controls stay out of the release executable.
#[cfg(test)]
#[path = "built_files_in_conflict_selection_tests.rs"]
mod tests;
