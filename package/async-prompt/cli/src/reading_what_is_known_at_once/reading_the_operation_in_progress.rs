//! What:
//! Reads the marker files Git keeps for an operation in progress.
//! Why:
//! This follows `git-prompt.sh` as installed on this machine
//! (`/usr/share/git/completion/git-prompt.sh:357-391` and `:507-534`):
//! `rebase-merge`,
//! `rebase-apply`,
//! `MERGE_HEAD`,
//! `CHERRY_PICK_HEAD`,
//! `REVERT_HEAD`,
//! `sequencer/todo`,
//! and `BISECT_LOG`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readOperationInProgress(gitFolder: string): OperationInProgress | undefined;
//! ```

/// Import the file functions.
/// What:
/// `fs` is the standard library part that reads files and their metadata.
/// Its functions return a `Result` instead of throwing.
/// Why:
/// Every marker is a file or folder below the Git folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, statSync } from 'node:fs';
/// ```
use std::fs;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path lent to a function.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// The reader only looks inside the borrowed Git folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function readOperationInProgress(gitFolder: string): OperationInProgress | undefined;
/// ```
use std::path::Path;

/// Import the operation shapes.
/// What:
/// `OperationInProgress`,
/// `OperationKind` and `OperationProgress` describe the answer.
/// Why:
/// The caller receives a typed description instead of a formatted label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OperationInProgress, OperationKind, OperationProgress } from './what_operation_is_in_progress.ts';
/// ```
use crate::reading_what_is_known_at_once::what_operation_is_in_progress::{
    OperationInProgress,
    OperationKind,
    OperationProgress,
};

/// The word `git-prompt.sh` matches for a short cherry-pick line in `sequencer/todo`.
const SEQUENCER_PICK_SHORT: &str = "p";

/// The word `git-prompt.sh` matches for a long cherry-pick line in `sequencer/todo`.
const SEQUENCER_PICK_LONG: &str = "pick";

/// The word `git-prompt.sh` matches for a revert line in `sequencer/todo`.
const SEQUENCER_REVERT: &str = "revert";

/// The first separator `git-prompt.sh` accepts after a todo verb.
const SEQUENCER_SPACE: char = ' ';

/// The second separator `git-prompt.sh` accepts after a todo verb,
/// a tab.
const SEQUENCER_TAB: char = '\t';

/// What:
/// Reads the first line of one small file as text.
/// Why:
/// `__git_eread` in `git-prompt.sh:357-360` reads one line into a variable,
/// and this is that step for a Rust string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstLine(path: string): string | undefined {
///   const text = tryReadFile(path);
///   if (text === undefined) return undefined;
///   return text.split('\n')[0];
/// }
/// ```
fn first_line(path: &Path) -> Option<String> {
    // What:
    // `fs::read_to_string` reads the whole file.
    // `.ok()?` turns a read failure into an absent answer.
    // Why:
    // A missing or unreadable marker file holds no line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = tryReadFile(path);
    // if (text === undefined) return undefined;
    // ```
    let text: String = fs::read_to_string(path).ok()?;
    // What:
    // `.lines()` yields lines without their endings, and `.next()` takes the first.
    // Why:
    // The shell read takes one line and ignores the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = text.split('\n')[0];
    // ```
    let line: Option<&str> = text.lines().next();
    // `?` returns `None` for an empty file.
    let value: &str = line?;
    // What: `.to_string()` owns a copy of the first line.
    // Why: The answer must outlive the borrowed file text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return Some(value.to_string());
}

/// What:
/// Reads the step and total progress of a rebase or mailbox apply.
/// Why:
/// `git-prompt.sh:587-588` appends progress only when both values are non-empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readProgress(folder: string, stepFile: string, totalFile: string): OperationProgress | undefined {
///   const step = firstLine(join(folder, stepFile));
///   const total = firstLine(join(folder, totalFile));
///   if (step === undefined || total === undefined) return undefined;
///   if (step === '' || total === '') return undefined;
///   return { step, total };
/// }
/// ```
fn read_progress(
    folder: &Path,
    step_file_name: &str,
    total_file_name: &str,
) -> Option<OperationProgress> {
    // The step file is `msgnum` for a merge rebase or `next` for a mailbox apply.
    let step: Option<String> = first_line(&folder.join(step_file_name));
    // The total file is `end` or `last`, paired with the step file.
    let total: Option<String> = first_line(&folder.join(total_file_name));
    // `?` gives no progress when the step file is missing or empty.
    let step_text: String = step?;
    // `?` gives no progress when the total file is missing or empty.
    let total_text: String = total?;
    // What:
    // `is_empty` checks each read line for no characters.
    // `||` accepts either empty line as missing progress.
    // Why:
    // `git-prompt.sh` requires both variables to be non-empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stepText === '' || totalText === '') return undefined;
    // ```
    if step_text.is_empty() || total_text.is_empty() {
        // One side is empty, so there is no progress to report.
        return None;
    }
    // What:
    // The struct literal builds the progress and the tail expression returns it.
    // Why:
    // Both sides are present and non-empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { step: stepText, total: totalText };
    // ```
    return Some(OperationProgress {
        step: step_text,
        total: total_text,
    });
}

/// What:
/// Says whether a `sequencer/todo` line starts with one word and a separator.
/// Why:
/// `git-prompt.sh:379-388` matches `p` or `pick` or `revert`,
/// then a space or tab.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startsWithWordAndSeparator(line: string, word: string): boolean {
///   if (!line.startsWith(word)) return false;
///   const next = line[word.length];
///   return next === ' ' || next === '\t';
/// }
/// ```
fn starts_with_word_and_separator(
    line: &str,
    word: &str,
) -> bool {
    // What:
    // `.strip_prefix(word)` answers the rest when the line starts with the word.
    // `let ... else` returns false when it does not.
    // Why:
    // The word must stand at the start of the line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!line.startsWith(word)) return false;
    // const rest = line.slice(word.length);
    // ```
    let Some(rest) = line.strip_prefix(word) else {
        return false;
    };
    // What:
    // `.chars().next()` takes the first character after the word.
    // Why:
    // The shell matches one space or tab after the word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const next = rest.length > 0 ? rest[0] : undefined;
    // ```
    let next_character: Option<char> = rest.chars().next();
    // `let ... else` returns false when the word ends the line.
    let Some(separator) = next_character else {
        return false;
    };
    // What: `==` and `||` test the two accepted separators.
    // Why: Both space and tab match `git-prompt.sh`'s bracket expression.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return separator === ' ' || separator === '\t';
    // ```
    return separator == SEQUENCER_SPACE || separator == SEQUENCER_TAB;
}

/// What:
/// Reads a cherry-pick or revert operation from the sequencer files.
/// Why:
/// `git-prompt.sh:362-391` checks `CHERRY_PICK_HEAD`,
/// `REVERT_HEAD`,
/// and the first line of `sequencer/todo`,
/// in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSequencerKind(gitFolder: string): OperationKind | undefined {
///   if (isFile(join(gitFolder, 'CHERRY_PICK_HEAD'))) return 'cherry-pick';
///   if (isFile(join(gitFolder, 'REVERT_HEAD'))) return 'revert';
///   const todo = firstLine(join(gitFolder, 'sequencer/todo'));
///   if (todo === undefined) return undefined;
///   if (startsWithWordAndSeparator(todo, 'p') || startsWithWordAndSeparator(todo, 'pick')) return 'cherry-pick';
///   if (startsWithWordAndSeparator(todo, 'revert')) return 'revert';
///   return undefined;
/// }
/// ```
fn read_sequencer_kind(git_folder: &Path) -> Option<OperationKind> {
    // A `CHERRY_PICK_HEAD` file reports a cherry-pick.
    if git_folder.join("CHERRY_PICK_HEAD").is_file() {
        // The file is present, so the kind is a cherry-pick.
        return Some(OperationKind::CherryPick);
    }
    // A `REVERT_HEAD` file reports a revert.
    if git_folder.join("REVERT_HEAD").is_file() {
        // The file is present, so the kind is a revert.
        return Some(OperationKind::Revert);
    }
    // The todo file is read when neither head file exists.
    let todo: Option<String> = first_line(&git_folder.join("sequencer").join("todo"));
    // `?` gives no operation when the todo file is missing or empty.
    let todo_line: String = todo?;
    // What:
    // `||` checks the two cherry-pick verbs.
    // Why:
    // `git-prompt.sh` matches both `p` and `pick` followed by a separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (startsWithWordAndSeparator(todoLine, 'p') || startsWithWordAndSeparator(todoLine, 'pick')) {
    // ```
    if starts_with_word_and_separator(&todo_line, SEQUENCER_PICK_SHORT)
        || starts_with_word_and_separator(&todo_line, SEQUENCER_PICK_LONG)
    {
        // A pick line reports a cherry-pick.
        return Some(OperationKind::CherryPick);
    }
    // A `revert` verb followed by a separator reports a revert.
    if starts_with_word_and_separator(&todo_line, SEQUENCER_REVERT) {
        // A revert line reports a revert.
        return Some(OperationKind::Revert);
    }
    // What: `None` means the todo line starts with no known pick or revert verb.
    // Why: The sequencer is not doing a cherry-pick or revert.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
/// Reads the Git operation in progress from one Git folder's marker files.
/// Why:
/// The owner chose to reuse the Git folder found for `HEAD`,
/// so this runs no second `git` process
/// and follows `git-prompt.sh:507-534` for the exact files and order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOperationInProgress(gitFolder: string): OperationInProgress | undefined {
///   const rebaseMerge = join(gitFolder, 'rebase-merge');
///   if (isDirectory(rebaseMerge)) return { kind: 'rebase', progress: readProgress(rebaseMerge, 'msgnum', 'end') };
///   const rebaseApply = join(gitFolder, 'rebase-apply');
///   if (isDirectory(rebaseApply)) {
///     if (isFile(join(rebaseApply, 'rebasing'))) kind = 'rebase';
///     else if (isFile(join(rebaseApply, 'applying'))) kind = 'apply-mailbox';
///     else kind = 'apply-mailbox-or-rebase';
///     return { kind, progress: readProgress(rebaseApply, 'next', 'last') };
///   }
///   if (isFile(join(gitFolder, 'MERGE_HEAD'))) return { kind: 'merge', progress: undefined };
///   const sequencer = readSequencerKind(gitFolder);
///   if (sequencer !== undefined) return { kind: sequencer, progress: undefined };
///   if (isFile(join(gitFolder, 'BISECT_LOG'))) return { kind: 'bisect', progress: undefined };
///   return undefined;
/// }
/// ```
pub fn read_operation_in_progress(git_folder: &Path) -> Option<OperationInProgress> {
    // What:
    // `join` builds the `rebase-merge` folder path,
    // and `.is_dir()` tests for a directory.
    // Why:
    // `git-prompt.sh:511-515` checks this folder first and reads its progress files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rebaseMerge = join(gitFolder, 'rebase-merge');
    // if (isDirectory(rebaseMerge)) {
    // ```
    let rebase_merge: std::path::PathBuf = git_folder.join("rebase-merge");
    if rebase_merge.is_dir() {
        // `read_progress` reads `msgnum` and `end` beside the folder.
        let progress: Option<OperationProgress> = read_progress(&rebase_merge, "msgnum", "end");
        // What:
        // `OperationInProgress` owns the kind and progress.
        // Why:
        // The caller gets the rebase with its optional progress.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: OperationKind.Rebase, progress };
        // ```
        return Some(OperationInProgress {
            kind: OperationKind::Rebase,
            progress,
        });
    }
    // What:
    // `join` builds the `rebase-apply` folder path,
    // and `.is_dir()` tests for a directory.
    // Why:
    // `git-prompt.sh:517-527` checks this folder second and reads its progress files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rebaseApply = join(gitFolder, 'rebase-apply');
    // if (isDirectory(rebaseApply)) {
    // ```
    let rebase_apply: std::path::PathBuf = git_folder.join("rebase-apply");
    if rebase_apply.is_dir() {
        // What:
        // `if`/`else if`/`else` picks the three `rebase-apply` kinds.
        // Why:
        // `git-prompt.sh:520-527` checks `rebasing`, then `applying`, then neither.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let kind;
        // if (isFile(join(rebaseApply, 'rebasing'))) kind = OperationKind.Rebase;
        // else if (isFile(join(rebaseApply, 'applying'))) kind = OperationKind.ApplyMailbox;
        // else kind = OperationKind.ApplyMailboxOrRebase;
        // ```
        let kind: OperationKind = if rebase_apply.join("rebasing").is_file() {
            // The `rebasing` marker names a rebase.
            OperationKind::Rebase
        } else if rebase_apply.join("applying").is_file() {
            // The `applying` marker names a mailbox apply.
            OperationKind::ApplyMailbox
        } else {
            // Neither marker names an apply or rebase.
            OperationKind::ApplyMailboxOrRebase
        };
        // The progress files are `next` and `last`.
        let progress: Option<OperationProgress> = read_progress(&rebase_apply, "next", "last");
        // The apply kind and its progress are the answer.
        return Some(OperationInProgress {
            kind,
            progress,
        });
    }
    // What:
    // `join("MERGE_HEAD")` and `.is_file()` test for a merge marker file.
    // Why:
    // `git-prompt.sh:528-529` checks this file next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isFile(join(gitFolder, 'MERGE_HEAD'))) return { kind: OperationKind.Merge, progress: undefined };
    // ```
    if git_folder.join("MERGE_HEAD").is_file() {
        // A merge has no progress files in `git-prompt.sh`.
        return Some(OperationInProgress {
            kind: OperationKind::Merge,
            progress: None,
        });
    }
    // What:
    // `read_sequencer_kind` answers a cherry-pick or revert when one is in progress.
    // `if let` returns early with that kind.
    // Why:
    // `git-prompt.sh:530-531` checks the sequencer before bisect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sequencer = readSequencerKind(gitFolder);
    // if (sequencer !== undefined) return { kind: sequencer, progress: undefined };
    // ```
    let sequencer: Option<OperationKind> = read_sequencer_kind(git_folder);
    if let Some(kind) = sequencer {
        // The sequencer operation has no progress files in `git-prompt.sh`.
        return Some(OperationInProgress {
            kind,
            progress: None,
        });
    }
    // What:
    // `join("BISECT_LOG")` and `.is_file()` test for the bisect marker.
    // Why:
    // `git-prompt.sh:532-533` checks this file last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isFile(join(gitFolder, 'BISECT_LOG'))) return { kind: OperationKind.Bisect, progress: undefined };
    // ```
    if git_folder.join("BISECT_LOG").is_file() {
        // A bisect has no progress files in `git-prompt.sh`.
        return Some(OperationInProgress {
            kind: OperationKind::Bisect,
            progress: None,
        });
    }
    // What: `None` means no marker file named an operation.
    // Why: The prompt shows no operation in progress.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}
