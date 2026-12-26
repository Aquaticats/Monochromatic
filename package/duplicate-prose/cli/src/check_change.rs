//! What:
//!     Finds the passages a change touches by comparing each changed file with the same file
//!     at the merge base of `HEAD` and a base revision.
//! Why:
//!     A check looks only at prose the change added,
//!     edited,
//!     copied or brought from another file,
//!     and a rename or a passage moved within its file must not count as a change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkChange.ts
//! // touchedPassages(listed: ListedPassages, root: string, base: string): number[]
//! ```

/// Import the passage type and extractor.
/// What:
///     `passages_of_markdown` turns a file's source into its passages,
///     and `Passage` carries the normalized text;
///     their siblings are the listing scan and the passage settings.
/// Why:
///     The base revision's file must be split into passages by the same rules as the current file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { passagesOfMarkdown, type Passage } from './passages.ts';
/// ```
use crate::passages::{
    Passage,
    passages_of_markdown,
};
/// Import the listed passage type.
/// What:
///     `ListedPassages` holds the current paths and positions read once at the start of the run;
///     its sibling `PassagePosition` holds one passage's fields.
/// Why:
///     Touched indexes refer to the one list the whole check works on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ListedPassages } from './scoringIndex.ts';
/// ```
use crate::scoring_index::ListedPassages;
/// Import the maps and sets for the change map and passage texts.
/// What:
///     `HashMap` keeps path and text lookups,
///     and `HashSet` keeps the base passage texts;
///     their siblings are `BTreeMap` and `BTreeSet`,
///     which keep sorted order.
/// Why:
///     The touched check asks each changed path for its base texts and each text for membership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map() and new Set().
/// ```
use std::collections::{
    HashMap,
    HashSet,
};
/// Import the borrowed path type for the checkout root.
/// What:
///     `Path` borrows a file-system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     Every Git command runs at the checkout root supplied by the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;
/// Import the type that runs Git.
/// What:
///     `Command` starts a child program and captures its streams;
///     its sibling `Child` is a program still running.
/// Why:
///     Git is the authority on the merge base,
///     renames and the base file contents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///     Where a changed file stood at the merge base.
/// Why:
///     A modified file is compared with its own old path,
///     a renamed file with its old path,
///     and an added or copied file has no base passages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangeBase = { kind: 'absent' } | { kind: 'atPath'; path: string };
/// ```
enum ChangeBase {
    /// The path did not exist at the merge base.
    Absent,
    /// The path's old content lives at this path at the merge base.
    AtPath {
        /// Repository-relative path the file had at the merge base.
        path: String,
    },
}

/// What:
///     Runs one Git command at the checkout root and returns its standard output.
/// Why:
///     The merge base,
///     diff and base file reads all need Git's own exit status and stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runGit(root: string, args: string[]): Uint8Array
/// ```
fn run_git(
    root: &Path,
    args: &[&str],
) -> Result<Vec<u8>, String> {
    // `Command::new` starts Git with the caller's arguments at the checkout root.
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| {
            return format!(
                "git {}: cannot run git: {error}; run duplicate-prose from inside the repository's Git checkout, then run duplicate-prose check again",
                args.join(" ")
            );
        })?;
    if !output.status.success() {
        // `String::from_utf8_lossy` shows Git's diagnostic even if it holds non-UTF-8 bytes.
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice())
            .trim()
            .to_string();
        return Err(format!(
            "git {}: exited with status {}: {stderr}; check the repository and the base revision, then run duplicate-prose check again",
            args.join(" "),
            output.status
        ));
    }
    return Ok(output.stdout);
}

/// What:
///     Finds the merge base of `HEAD` and the named base revision.
/// Why:
///     The change is everything between that commit and the files as they are now,
///     including uncommitted edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveMergeBase(root: string, base: string): string
/// ```
pub(crate) fn resolve_merge_base(
    root: &Path,
    base: &str,
) -> Result<String, String> {
    // The base name is resolved to a commit first so a missing revision names itself clearly.
    let base_spec: String = format!("{base}^{{commit}}");
    let base_output: Vec<u8> = run_git(
        root,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            base_spec.as_str(),
        ],
    )
    .map_err(|error| {
        return format!(
            "base revision {base:?}: {error}; pass --base with a commit, branch or tag in this repository"
        );
    })?;
    // `String::from_utf8` turns Git's commit hash bytes into text.
    let base_commit: String = String::from_utf8(base_output).map_err(|error| {
        return format!(
            "base revision {base:?}: git printed a hash that is not UTF-8 text: {error}; check the base revision and run duplicate-prose check again"
        );
    })?;
    let merge_output: Vec<u8> = run_git(root, &["merge-base", "HEAD", base_commit.trim()])?;
    // `String::from_utf8` turns the merge-base hash bytes into text.
    let merge_base: String = String::from_utf8(merge_output).map_err(|error| {
        return format!(
            "git merge-base: printed a hash that is not UTF-8 text: {error}; check the base revision and run duplicate-prose check again"
        );
    })?;
    return Ok(merge_base.trim().to_string());
}

/// What:
///     Lists every path that differs between the merge base and the working tree,
///     with the path it had at the merge base.
/// Why:
///     Renames must compare the new path with the old one,
///     while added and copied files have no base passages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changedBasePaths(root: string, mergeBase: string): Map<string, ChangeBase>
/// ```
fn changed_base_paths(
    root: &Path,
    merge_base: &str,
) -> Result<HashMap<String, ChangeBase>, String> {
    let output: Vec<u8> = run_git(
        root,
        &["diff", "--name-status", "-M", "-z", merge_base, "--"],
    )?;
    // `String::from_utf8` checks that the NUL-separated path list is UTF-8 text.
    let text: String = String::from_utf8(output).map_err(|error| {
        return format!(
            "git diff: a changed path is not UTF-8 text: {error}; rename the path to UTF-8 text, then run duplicate-prose check again"
        );
    })?;
    // `split('\0')` gives the status and path fields without needing line breaks.
    let fields: Vec<&str> = text.split('\0').collect();
    // `HashMap::new()` maps each changed current path to its base content location.
    let mut changes: HashMap<String, ChangeBase> = HashMap::new();
    // `usize` walks the fields one Git entry at a time.
    let mut position: usize = 0;
    while position < fields.len() {
        let status: &str = fields[position];
        if status.is_empty() {
            break;
        }
        position += 1;
        if status.starts_with('R') {
            // A rename names the old path first and the new path second.
            let old_path: &str = fields[position];
            let new_path: &str = fields[position + 1];
            position += 2;
            changes.insert(
                new_path.to_string(),
                ChangeBase::AtPath {
                    path: old_path.to_string(),
                },
            );
        } else if status.starts_with('C') {
            // A copied path did not exist at the merge base, so every passage in it is new.
            let new_path: &str = fields[position + 1];
            position += 2;
            changes.insert(new_path.to_string(), ChangeBase::Absent);
        } else if status.starts_with('D') {
            // A deleted path has no current passages to touch.
            position += 1;
        } else if status.starts_with('A') {
            // An added path has no base passages.
            let path: &str = fields[position];
            position += 1;
            changes.insert(path.to_string(), ChangeBase::Absent);
        } else {
            // A modified, type-changed or otherwise changed path is compared with its own old path.
            let path: &str = fields[position];
            position += 1;
            changes.insert(
                path.to_string(),
                ChangeBase::AtPath {
                    path: path.to_string(),
                },
            );
        }
    }
    return Ok(changes);
}

/// What:
///     Reads one file from the merge base and collects the texts of its passages.
/// Why:
///     A passage is untouched when the same file at the merge base holds a passage with the same text,
///     wherever the passage sits now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function basePassageTexts(root: string, mergeBase: string, basePath: string): Set<string>
/// ```
fn base_passage_texts(
    root: &Path,
    merge_base: &str,
    base_path: &str,
) -> Result<HashSet<String>, String> {
    // `format!` builds the `<commit>:<path>` spelling Git reads as one blob.
    let spec: String = format!("{merge_base}:{base_path}");
    let output: Vec<u8> = run_git(root, &["show", spec.as_str()])?;
    // `String::from_utf8` checks the old Markdown file is UTF-8 text.
    let source: String = String::from_utf8(output).map_err(|error| {
        return format!(
            "{base_path}: the file at the merge base is not UTF-8 text: {error}; fix the file or pass another --base, then run duplicate-prose check again"
        );
    })?;
    // `passages_of_markdown` applies the same passage rules to the old file as to the current file.
    let passages: Vec<Passage> = passages_of_markdown(source.as_str());
    // `HashSet::new()` holds the old texts so a current passage is compared in one lookup.
    let mut texts: HashSet<String> = HashSet::new();
    for passage in passages {
        texts.insert(passage.text);
    }
    return Ok(texts);
}

/// What:
///     Answers which positions of the listed passages the change touches.
/// Why:
///     A passage is touched when the same file at the merge base holds no passage with the same text;
///     a renamed file is compared with its old path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function touchedPassages(listed: ListedPassages, root: string, base: string): number[]
/// ```
pub(crate) fn touched_passages(
    listed: &ListedPassages,
    root: &Path,
    base: &str,
) -> Result<Vec<usize>, String> {
    let merge_base: String = resolve_merge_base(root, base)?;
    let changes: HashMap<String, ChangeBase> = changed_base_paths(root, merge_base.as_str())?;
    // `HashSet::new()` holds the paths the scan currently lists, so unchanged paths need no Git read.
    let mut listed_paths: HashSet<&str> = HashSet::new();
    for path in listed.paths.iter() {
        listed_paths.insert(path.as_str());
    }
    // `HashMap::new()` maps each changed current path to the set of passage texts at the merge base.
    let mut base_texts_by_path: HashMap<String, HashSet<String>> = HashMap::new();
    for (current_path, base_location) in changes.iter() {
        if !listed_paths.contains(current_path.as_str()) {
            continue;
        }
        let base_texts: HashSet<String> = match base_location {
            ChangeBase::Absent => HashSet::new(),
            ChangeBase::AtPath {
                path: old_path,
            } => base_passage_texts(root, merge_base.as_str(), old_path.as_str())?,
        };
        base_texts_by_path.insert(current_path.clone(), base_texts);
    }
    // `Vec::new()` collects the positions of the one listed passage list whose text is new to their file.
    let mut touched: Vec<usize> = Vec::new();
    for (index, position) in listed.positions.iter().enumerate() {
        let path: &str = listed.paths[position.path_id].as_str();
        let Some(base_texts) = base_texts_by_path.get(path) else {
            continue;
        };
        if !base_texts.contains(&position.text) {
            touched.push(index);
        }
    }
    return Ok(touched);
}
