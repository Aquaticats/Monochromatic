//! What:
//!  Rebuilds the built files a merge conflicts on,
//!  when every conflicted path is a built file named by a configured pattern:
//!  it checks out the merge tree in a separate folder,
//!  runs the configured task for each conflicted set there,
//!  refuses any file the task wrote outside that set,
//!  and returns a tree with the built bytes in place of the conflict markers.
//! Why:
//!  The owner's answer of 2026-12-16:
//!  built files in conflict are built again,
//!  as pnpm settles its lockfile;
//!  a build that fails,
//!  runs too long or writes another file makes the merge a real conflict.
//!  The main checkout is untouched until the merge lands,
//!  because this step reads objects and writes only the separate folder.
//!  Without the setting it does nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = await resolveBuiltFileConflicts({ session, root, tree, conflicts });
//! // { kind: 'resolved', tree } | { kind: 'not-built-files-only' } | { kind: 'failed', reason }
//! ```

/// Reading the merge's settings from the repository's configuration file.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::load_repository_config;
/// The built-file section's entry and its gitignore matcher.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::built_files_settings::{
    BuiltFileEntry,
    compile_pattern,
    pattern_matches,
};
/// One conflicted path and its stages from `git merge-tree`.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_conflicts::Conflict;
/// The questions an isolated merge asks Git,
/// awaited from the merge's runtime task.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_git_runner::{
    ContextRunner,
    config_options,
};
/// Writing a blob and one tree with files replaced,
/// through Git's own commands.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_objects::{
    tree_with_files,
    write_blob,
};
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The separate folder,
/// its snapshots and its built-file reader.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::built_files_in_conflict_folder::{
    ChangeKind,
    ChangedPath,
    changes_between,
    materialize_build_folder,
    read_built_file,
    built_file_mode,
    snapshot_of,
};
/// Running the task under the measured bounds.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::built_files_in_conflict_task::{
    BUILT_FILE_TASK_BOUNDS,
    run_task_under_bounds,
    task_command,
};
/// Real Git's context type.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Filesystem work is handed to the blocking pool from the merge's task.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget;
/// Owned operating-system text and filesystem paths.
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
/// The set of built paths a task wrote,
/// kept sorted for one deterministic tree update.
use std::collections::BTreeSet;

/// The tag every line of this step carries.
pub(crate) const TAG: &str = "builtFilesConflict";

/// What:
///  What the rebuilt-file step decided about one conflicted merge.
/// Why:
///  The merge tree code needs to tell a resolved tree from a merge the setting does not cover and from an attempt that failed;
///  a failure has already said why on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuiltFilesOutcome = { kind: 'resolved'; tree: string } | { kind: 'not-built-files-only' } | { kind: 'failed'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum BuiltFilesOutcome {
    /// Every conflict was rebuilt and `tree` replaces the conflicted bytes.
    Resolved {
        /// The merge tree with the rebuilt files written.
        tree: String,
    },
    /// The conflict is not one the setting covers,
    /// so the merge's ordinary conflict path takes it.
    NotBuiltFilesOnly,
    /// A covered conflict could not be rebuilt;
    /// the reason is said on standard error and the ordinary conflict path takes the merge.
    Failed {
        /// What stopped the rebuild.
        reason: String,
    },
}

/// Say one line on standard error through the program's diagnostic output.
fn say_line(message: &str) {
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::install_the_output_layer();
    tracing::info!(tag = TAG, message = message);
}

/// Report a failed rebuild on standard error and return the failed outcome.
fn failed(reason: String) -> BuiltFilesOutcome {
    say_line(format!("git merge: rebuilding built files failed: {reason}").as_str());
    return BuiltFilesOutcome::Failed {
        reason,
    };
}

/// The conflict path as `/`-separated text,
/// or nothing when its bytes are not UTF-8.
fn conflict_text(conflict: &Conflict) -> Option<String> {
    return std::str::from_utf8(conflict.path.as_slice())
        .ok()
        .map(String::from);
}

/// The configured entries that name at least one conflicted path,
/// with a compiled matcher for each.
fn entries_for_conflicts(
    entries: &[BuiltFileEntry],
    conflicts: &[Conflict],
) -> Result<Option<Vec<(BuiltFileEntry, ignore::gitignore::Gitignore)>>, String> {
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
    let mut compiled: Vec<(BuiltFileEntry, ignore::gitignore::Gitignore)> = Vec::new();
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
    let mut matched: Vec<(BuiltFileEntry, ignore::gitignore::Gitignore)> = Vec::new();
    for (index, pair) in compiled.into_iter().enumerate() {
        if chosen[index] {
            matched.push(pair);
        }
    }
    for path in &paths {
        let covered: bool = matched
            .iter()
            .any(|(_, matcher)| return pattern_matches(matcher, path.as_str()));
        if !covered {
            return Ok(None);
        }
    }
    if matched.is_empty() {
        return Ok(None);
    }
    return Ok(Some(matched));
}

/// List the changed paths a task wrote outside its pattern,
/// and the built paths it wrote inside it,
/// or the reason it deleted a built file.
fn judge_changes(
    task: &str,
    matcher: &ignore::gitignore::Gitignore,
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

/// What:
///  Rebuild the built files a conflicted merge-tree result names,
///  when every conflicted path is covered by the repository's `builtFiles` setting.
/// Why:
///  Called at the conflict branch of `merge_tree_awaiting`, before the word pass and before native Git,
///  so a built-file-only conflict becomes a resolved tree and anything else keeps the ordinary conflict path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await resolve_built_file_conflicts(session, root, environment, repository, tree, conflicts);
/// ```
pub(crate) async fn resolve_built_file_conflicts(
    session: &Session,
    root: &Path,
    environment: &[(OsString, OsString)],
    repository: &[OsString],
    tree: &str,
    conflicts: &[Conflict],
) -> BuiltFilesOutcome {
    let loaded = match load_repository_config(root) {
        Ok(found) => found,
        Err(_) => return BuiltFilesOutcome::NotBuiltFilesOnly,
    };
    if loaded.config.built_files.is_empty() {
        return BuiltFilesOutcome::NotBuiltFilesOnly;
    }
    let matched = match entries_for_conflicts(loaded.config.built_files.as_slice(), conflicts) {
        Ok(Some(found)) => found,
        Ok(None) => return BuiltFilesOutcome::NotBuiltFilesOnly,
        Err(reason) => {
            say_line(format!("git merge: {reason}").as_str());
            return BuiltFilesOutcome::Failed {
                reason,
            };
        }
    };
    let top_context: GitContext = GitContext {
        global_prefix: config_options(&session.context.global_prefix),
        ..session.context.clone()
    };
    let runner: ContextRunner<'_> = ContextRunner {
        context: &top_context,
        cwd: root,
        without_prefix: false,
        repository: repository.to_vec(),
        object_directory: None,
        environment: Vec::new(),
    };
    let folder = match materialize_build_folder(environment, tree, &runner, root).await {
        Ok(found) => found,
        Err(error) => return failed(format!("its build folder could not be made: {error}")),
    };
    let mut produced: BTreeSet<String> = BTreeSet::new();
    for (entry, matcher) in &matched {
        say_line(
            format!(
                "git merge: rebuilding conflicted built files by running task {}",
                entry.task
            )
            .as_str(),
        );
        let before_root: PathBuf = folder.root.clone();
        let before = match run_blocking_job_within_the_budget(move || {
            return snapshot_of(before_root.as_path());
        })
        .await
        {
            Ok(Ok(found)) => found,
            Ok(Err(error)) => {
                return failed(format!(
                    "task {} could not be prepared: {error}",
                    entry.task
                ));
            }
            Err(refusal) => {
                return failed(format!(
                    "task {} could not be prepared: {refusal}",
                    entry.task
                ));
            }
        };
        let mut command = match task_command(entry.task.as_str(), folder.root.as_path()) {
            Ok(found) => found,
            Err(error) => return failed(format!("task {} could not run: {error}", entry.task)),
        };
        if let Err(error) = run_task_under_bounds(&mut command, BUILT_FILE_TASK_BOUNDS).await {
            return failed(format!("task {} failed: {error}", entry.task));
        }
        let after_root: PathBuf = folder.root.clone();
        let after = match run_blocking_job_within_the_budget(move || {
            return snapshot_of(after_root.as_path());
        })
        .await
        {
            Ok(Ok(found)) => found,
            Ok(Err(error)) => {
                return failed(format!("task {} could not be checked: {error}", entry.task));
            }
            Err(refusal) => {
                return failed(format!(
                    "task {} could not be checked: {refusal}",
                    entry.task
                ));
            }
        };
        let changes = changes_between(&before, &after);
        match judge_changes(entry.task.as_str(), matcher, changes.as_slice()) {
            Ok(paths) => {
                for path in paths {
                    produced.insert(path);
                }
            }
            Err(error) => return failed(error),
        }
    }
    for conflict in conflicts {
        let Some(path) = conflict_text(conflict) else {
            return BuiltFilesOutcome::NotBuiltFilesOnly;
        };
        if !produced.contains(path.as_str()) {
            return failed(format!(
                "no configured task wrote the conflicted built file {path}"
            ));
        }
    }
    let root_for_read: PathBuf = folder.root.clone();
    let produced_for_read: Vec<String> = produced.into_iter().collect();
    let files: Vec<(String, Vec<u8>, u32)> = match run_blocking_job_within_the_budget(move || {
        let mut found: Vec<(String, Vec<u8>, u32)> = Vec::new();
        for path in produced_for_read {
            let full: PathBuf = root_for_read.join(path.as_str());
            let bytes: Vec<u8> = read_built_file(full.as_path())?;
            let mode: u32 = built_file_mode(full.as_path())?;
            found.push((path, bytes, mode));
        }
        return Ok::<Vec<(String, Vec<u8>, u32)>, String>(found);
    })
    .await
    {
        Ok(Ok(found)) => found,
        Ok(Err(error)) => return failed(format!("the built files could not be read: {error}")),
        Err(refusal) => return failed(format!("the built files could not be read: {refusal}")),
    };
    let mut written: Vec<(String, u32, String)> =
        Vec::<(String, u32, String)>::with_capacity(files.len());
    for (path, bytes, mode) in &files {
        match write_blob(&runner, bytes.as_slice()).await {
            Ok(oid) => written.push((path.clone(), *mode, oid)),
            Err(error) => {
                return failed(format!("the built file {path} could not be saved: {error}"));
            }
        }
    }
    let mut tuple_files: Vec<(&[u8], u32, &str)> = Vec::with_capacity(written.len());
    for (path, mode, oid) in &written {
        tuple_files.push((path.as_bytes(), *mode, oid.as_str()));
    }
    match tree_with_files(
        &runner,
        tree,
        tuple_files.as_slice(),
        folder.index.as_path(),
    )
    .await
    {
        Ok(resolved) => {
            return BuiltFilesOutcome::Resolved {
                tree: resolved,
            };
        }
        Err(error) => return failed(format!("the rebuilt tree could not be written: {error}")),
    }
}

/// Controls of the built-file conflict step stay out of the release executable.
#[cfg(test)]
#[path = "built_files_in_conflict_tests.rs"]
mod tests;
