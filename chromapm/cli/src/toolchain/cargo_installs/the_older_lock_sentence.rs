//! What:
//! The sentence that says a scope runs a newer repository-published tool than its lock pins,
//! with the remedy for that scope,
//! and the shell quoting of the tool id that sentence carries.
//! Why:
//! One text for `install`,
//! `list`,
//! `update`,
//! `install --lockfile-only`,
//! `bin` and every run of the tool,
//! so a person searching for it finds all of them,
//! and the sentence is pure text over a tool,
//! two versions and a lock path,
//! so its wording is stated once and its tests need no file system.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function shellWord(word: string): string
//! export function olderLockMessageFor(kind: 'repo' | 'global', toolId: string, locked: string, used: string, lockFile: string): string
//! export function olderLockMessage(toolId: string, locked: string, used: string, lockFile: string): string
//! export function isNewerThanLocked(used: string, locked: string): boolean
//! export function olderLockWarnings(scope: Scope, tools: LockedTool[], family?: OsFamily): string[]
//! ```

/// Imports `Ordering` from `std::cmp`.
use std::cmp::Ordering;
/// Imports `Path` from `std::path`.
use std::path::Path;

/// Imports `compare_versions` from `crate::version`.
use crate::version::compare_versions;

/// Imports `winning_version` from `super::super::across_roots`.
use super::super::across_roots::winning_version;
/// Imports `applies_to_family` from `super::super::layout`.
use super::super::layout::applies_to_family;
/// Imports what this module uses from `super::super::model`.
use super::super::model::{
    LockedTool,
    OsFamily,
};
/// Imports what this module uses from `super::super::scope`.
use super::super::scope::{
    Scope,
    ScopeKind,
};
/// Imports `is_repository_published` from this module's parent.
use super::is_repository_published;
/// Imports the rule a path inside a printed sentence obeys,
/// so the lock this sentence names cannot add a line to the report it stands in.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// `shell_word(word)` gives `word` as one word that bash,
/// zsh,
/// ksh,
/// fish and pwsh 7+ read back unchanged,
/// on one printable line.
/// Why:
/// The older-lock hints print a command for the person to paste into a shell;
/// a tool id holding a space,
/// a quote,
/// a `;`,
/// a `$` or a line break must still name exactly that tool and run nothing else,
/// and the sentence around it stays one line.
/// The rule is the shared package's one rule for a word inside a printed command
/// (`monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote_on_one_line`),
/// and this function is where a text rather than a path reaches it,
/// because a path's bytes and a tool id's bytes are the same question to a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function shellWord(word: string): string {
///   return shellQuoteOnOneLine(Buffer.from(word, 'utf8'));
/// }
/// ```
pub fn shell_word(word: &str) -> String {
    // What: the word as the shared one-line quoting rule spells it, which takes bytes.
    // Why: a tool id's bytes and a path's bytes are the same question to a shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return shellQuoteOnOneLine(Buffer.from(word, 'utf8'));
    // ```
    return monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote_on_one_line(
        word.as_bytes(),
    );
}

/// What:
/// The sentence that says a scope runs a newer repository-published tool than its lock pins,
/// naming that lock file,
/// with the remedy for that scope as a command naming the tool:
/// `chromapm update <tool id>` for a tree's lock,
/// `chromapm update -g <tool id>` for the machine-global lock,
/// the id written as one shell word (`shell_word`).
/// Why:
/// One text for `install`,
/// `list`,
/// `update`,
/// `install --lockfile-only`,
/// `bin` and every run of the tool,
/// so a person searching for it finds all of them.
/// The file is named because a launcher and a shell read whichever lock their own record names,
/// so a warning from another checkout's launcher looks stale until the file it read is visible.
/// The remedy names the tool so it moves only that row of the lock,
/// and names a program rather than a mise task because the repository is moving away from mise.
/// The same executable repairs both scopes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function olderLockMessageFor(kind: 'repo' | 'global', toolId: string, locked: string, used: string, lockFile: string): string
/// ```
pub fn older_lock_message_for(
    kind: ScopeKind,
    tool_id: &str,
    locked: &str,
    used: &str,
    lock_file: &Path,
) -> String {
    // The tool id as one word the person can paste into a shell.
    let word: String = shell_word(tool_id);
    let lock: String = shown_in_a_sentence(lock_file);
    return match kind {
        ScopeKind::Repo => format!(
            "{tool_id} is locked at {locked} in this tree's lock, {lock}, but {used} runs, because older repository tools are never kept \
             once a newer one is installed; upgrade this tree's lock with `chromapm update {word}` or merge main"
        ),
        ScopeKind::Global => format!(
            "{tool_id} is locked at {locked} in this machine's global lock, {lock}, but {used} runs, because older repository tools are \
             never kept once a newer one is installed; upgrade the global lock with `chromapm update -g {word}`"
        ),
    };
}

/// The older-lock sentence for a tree's lock (the repository scope).
pub fn older_lock_message(
    tool_id: &str,
    locked: &str,
    used: &str,
    lock_file: &Path,
) -> String {
    return older_lock_message_for(ScopeKind::Repo, tool_id, locked, used, lock_file);
}

/// Whether `used` is newer than `locked`.
pub fn is_newer_than_locked(
    used: &str,
    locked: &str,
) -> bool {
    return compare_versions(used, locked) == Ordering::Greater;
}

/// What:
/// A warning for every repository-published tool of this host whose installed version is newer than the lock's.
/// Why:
/// Commands that resolve tools for a tree report what will run in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function olderLockWarnings(scope: Scope, tools: LockedTool[], family?: OsFamily): string[]
/// ```
pub fn older_lock_warnings(
    scope: &Scope,
    tools: &[LockedTool],
    family: Option<OsFamily>,
) -> Vec<String> {
    let mut warnings: Vec<String> = Vec::new();
    for tool in tools {
        if !is_repository_published(tool) || !applies_to_family(&tool.declaration.os, family) {
            continue;
        }
        let Some(used) = winning_version(scope, tool) else {
            continue;
        };
        if is_newer_than_locked(&used, &tool.version) {
            warnings.push(older_lock_message_for(
                scope.kind,
                &tool.declaration.id,
                &tool.version,
                &used,
                &scope.lock_file,
            ));
        }
    }
    return warnings;
}
