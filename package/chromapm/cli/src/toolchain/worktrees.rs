//! What:
//! The locks the toolchain judges what is shared by:
//! this scope's own lock,
//! the lock of every folder chromapm recorded as installed for,
//! the entries it cannot read,
//! the versions a missing folder's recorded lock still names,
//! and the locks a caller named.
//! Why:
//! The cleanup of unnamed versions reads each living folder's lock,
//! the retirement of a manager install asks whether any of those locks still names it,
//! and the removal of old copies reads each living folder's link directories;
//! all three read the one folder record chromapm keeps,
//! so none starts Git.
//! A lock this run cannot read is not an error:
//! it is a lock that says nothing either way,
//! so it is carried out with the words a person needs and nothing that depended on it is removed
//! (the second-pass read of `0.2.7-alpha.25`,
//! F1).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lock-paths.ts
//! export function knownLocks(scope: Scope, extra: string[]): KnownLocks
//! ```

/// Imports `fs` from `std`,
/// which asks a path's own metadata without following a symbolic link.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::PathBuf;

/// Imports `serde_json` values,
/// which a recorded lock snapshot is rendered through.
use serde_json::Value;

/// The record of the folders chromapm installed for.
use super::installed_folders::{
    FolderEvidence,
    evidence_of,
};
/// A checkout may still use the previous lock or carry both names during an upgrade.
use super::scope::LOCK_FILE_NAME;
/// The record of the locks a run of this tool has read or written,
/// which is the only witness for a lock whose folder it cannot reach.
mod the_locks_this_tool_has_read;
/// What a missing machine-wide lock means,
/// and the line a person reads when the run may not rest on it.
mod the_machine_wide_lock_that_is_not_there;
/// What this process's mount table says is mounted now.
mod the_mounts_this_process_sees;
/// The record of the machine-wide lock a run wrote or read,
/// and the sentence a run says when that record does not name it.
mod the_records_a_machine_wide_run_leaves;
/// The words for a lock the run could not read,
/// which every role of a lock is judged by.
mod the_state_of_a_lock_that_cannot_be_read;

/// Imports what the machine-wide lock's absence means,
/// so the list of known locks asks its one question in one place.
use self::the_machine_wide_lock_that_is_not_there::the_word_for_the_scope;
/// Re-exports that this run read the machine-wide lock,
/// which the verbs whose removal step runs write down for a later run.
pub use self::the_records_a_machine_wide_run_leaves::record_that_this_run_read_the_machine_wide_lock;
/// Re-exports that this run wrote the machine-wide lock,
/// and the failure a writing run reports when the record does not name the lock it left.
pub use self::the_records_a_machine_wide_run_leaves::{
    record_that_this_run_wrote_the_machine_wide_lock,
    record_the_machine_wide_lock_a_writing_run_left,
};
/// Re-exports the words for a lock the run could not read,
/// which the two readers of a lock file and every caller of the folder record ask for.
pub use self::the_state_of_a_lock_that_cannot_be_read::the_state_of_a_lock_that_is_there_and_cannot_be_read_through;

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports the runner type the callers pass through,
/// which this read starts no program with.
use super::runner::Runner;
/// Imports the scope whose folders are recorded.
use super::scope::Scope;
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// One known lock a run could not read,
/// with what is wrong with it and what a person does about it.
/// Why:
/// A lock that cannot be read names nothing,
/// and a lock read as naming nothing is a lock that protects nothing:
/// so a run that meets one keeps every install the lock might have asked for,
/// and the sentence about each has to name the file,
/// the state and a remedy that works for that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnreadableLock = { file: string; state: string; remedy: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnreadableLock {
    /// The lock the run could not read,
    /// or the folder record entry it could not read.
    pub file: PathBuf,
    /// What is wrong with it,
    /// as a clause that reads after the file's path.
    pub state: String,
    /// What a person does about it,
    /// as a clause that names a command or an edit that works for this state.
    pub remedy: String,
}

/// Whether two paths name one place,
/// directly or after links resolve.
fn same_path(
    left: &std::path::Path,
    right: &std::path::Path,
) -> bool {
    if left == right {
        return true;
    }
    let (Ok(left_path), Ok(right_path)) = (fs::canonicalize(left), fs::canonicalize(right)) else {
        return false;
    };
    return left_path == right_path;
}

/// What:
/// Whether a recorded folder is the one this run works in,
/// or its lock is the other scope's.
/// Why:
/// Both locks are read by ways of their own,
/// so the entry must not add a second reading of them.
fn is_this_scopes_or_the_other_scopes(
    scope: &Scope,
    folder: &std::path::Path,
    lock: &std::path::Path,
) -> bool {
    if same_path(folder, &scope.root) {
        return true;
    }
    return scope
        .other_scope_lock
        .as_ref()
        .is_some_and(|other| return same_path(lock, other));
}

/// The methods of `UnreadableLock`.
impl UnreadableLock {
    /// What:
    /// The whole thing in one line,
    /// for a command that refuses rather than carries on.
    /// Why:
    /// `store prune` deletes version directories and keeps its refusal,
    /// so it needs the same words with the outcome it had.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refusal(): string
    /// ```
    pub fn refusal(&self) -> String {
        return format!(
            "the lock {} {}, so nothing was deleted; {}",
            self.file.display(),
            self.state,
            self.remedy
        );
    }
}

/// What:
/// The tool rows one recorded lock holds as a lock text,
/// for a folder whose own lock cannot be read.
/// Why:
/// The readers of a lock all parse the same JSON shape,
/// so a missing folder's recorded rows travel as that shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedLock = { file: string; text: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordedLock {
    /// The lock path the rows were recorded for.
    pub file: PathBuf,
    /// A lock document carrying those rows.
    pub text: String,
}

/// What:
/// One recorded tool row set rendered as lock JSON.
/// Why:
/// The lock readers expect `tools` under a lock document,
/// and the snapshot is the object the folder entry stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockTextOf(tools: object): string { return JSON.stringify({ schemaVersion: 1, tools }) }
/// ```
fn lock_text_of(tools: &serde_json::Map<String, Value>) -> String {
    let mut document: serde_json::Map<String, Value> = serde_json::Map::new();
    document.insert("schemaVersion".to_string(), Value::Number(1u64.into()));
    document.insert("tools".to_string(), Value::Object(tools.clone()));
    return serde_json::to_string(&Value::Object(document)).unwrap_or_default();
}

/// What:
/// The locks a decision about what a scope shares with the rest of the machine reads:
/// the locks the folder record names,
/// the files a caller named,
/// the recorded rows of a folder whose lock cannot be read,
/// and the ones the run could not name at all.
/// Why:
/// The lists differ in what an absent file means.
/// A lock of a recorded living folder is read from its file,
/// a lock a caller named with `--lockfile` may not be missing,
/// and a lock in a folder that is missing or gone keeps only the versions its entry recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KnownLocks = { discovered: string[]; explicit: string[]; unreadable: UnreadableLock[]; recorded: RecordedLock[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct KnownLocks {
    /// This scope's own lock,
    /// then the lock of every living recorded folder.
    pub discovered: Vec<PathBuf>,
    /// Every lock a caller named,
    /// which may not be missing.
    pub explicit: Vec<PathBuf>,
    /// Every lock the run could not even name,
    /// with the words about it.
    pub unreadable: Vec<UnreadableLock>,
    /// The recorded tool rows of every folder whose lock cannot be read.
    pub recorded: Vec<RecordedLock>,
}

/// What:
/// Every lock the toolchain root's cleanup and the retirement of a manager install judge an install by:
/// this scope's own lock,
/// the `chromapm.lock.json` of every folder chromapm recorded as installed for,
/// each file given with `--lockfile`,
/// the recorded rows of a folder whose lock cannot be read,
/// and the ones the run could not name.
/// Why:
/// What a manager installs under its own home is one install for the whole account,
/// used by the machine-wide scope and by every checkout,
/// so only the same list of locks the version cleanup already reads can say whether it is still wanted.
/// The folder record is read for both scopes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function knownLocks(scope: Scope, runner: Runner, extra: string[], command: string): KnownLocks
/// ```
pub fn known_locks(
    scope: &Scope,
    runner: &dyn Runner,
    extra_locks: &[PathBuf],
    command: &str,
) -> Result<KnownLocks, ToolchainError> {
    let evidence: FolderEvidence = evidence_of(scope, false)?;
    return known_locks_with_evidence(scope, runner, extra_locks, command, Some(&evidence));
}

/// What:
/// `known_locks` for a caller that already read the folder record evidence.
/// Why:
/// The folder record is read once per run and every reader of the same list uses that answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function knownLocksWithEvidence(scope, runner, extra, command, evidence): KnownLocks
/// ```
pub fn known_locks_with_evidence(
    scope: &Scope,
    _runner: &dyn Runner,
    extra_locks: &[PathBuf],
    _command: &str,
    evidence: Option<&FolderEvidence>,
) -> Result<KnownLocks, ToolchainError> {
    let mut discovered: Vec<PathBuf> = vec![scope.lock_file.clone()];
    let mut unreadable: Vec<UnreadableLock> = Vec::new();
    let mut recorded: Vec<RecordedLock> = Vec::new();
    let read_evidence: FolderEvidence = match evidence {
        Some(found) => found.clone(),
        None => evidence_of(scope, false)?,
    };
    let mut seen: std::collections::BTreeSet<PathBuf> = std::collections::BTreeSet::new();
    let own_physical: PathBuf = fs::canonicalize(&scope.lock_file)
        .or_else(|_| {
            return fs::canonicalize(&scope.root).map(|root| return root.join(LOCK_FILE_NAME));
        })
        .unwrap_or_else(|_| return scope.lock_file.clone());
    seen.insert(own_physical);
    let root_physical: PathBuf =
        fs::canonicalize(&scope.root).unwrap_or_else(|_| return scope.root.clone());
    let other_physical: Option<PathBuf> = scope
        .other_scope_lock
        .as_ref()
        .and_then(|other| return fs::canonicalize(other).ok());
    for entry in &read_evidence.existing {
        let lock: PathBuf = entry.folder.join(LOCK_FILE_NAME);
        let folder_physical: PathBuf =
            fs::canonicalize(&entry.folder).unwrap_or_else(|_| return entry.folder.clone());
        if folder_physical == root_physical {
            continue;
        }
        if scope.other_scope_lock.as_ref() == Some(&lock) {
            continue;
        }
        if lock.symlink_metadata().is_err() {
            if !entry.tools.is_empty() {
                recorded.push(RecordedLock {
                    file: lock,
                    text: lock_text_of(&entry.tools),
                });
            }
            continue;
        }
        let physical: PathBuf = fs::canonicalize(&lock).unwrap_or_else(|_| return lock.clone());
        if other_physical
            .as_ref()
            .is_some_and(|other| return *other == physical)
        {
            continue;
        }
        if seen.insert(physical) {
            discovered.push(lock);
        }
    }
    for entry in &read_evidence.kept {
        let lock: PathBuf = entry.folder.join(LOCK_FILE_NAME);
        if is_this_scopes_or_the_other_scopes(scope, &entry.folder, &lock) {
            continue;
        }
        if !entry.tools.is_empty() {
            recorded.push(RecordedLock {
                file: lock,
                text: lock_text_of(&entry.tools),
            });
            continue;
        }
        let folder: String =
            monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote_on_one_line(
                entry.folder.as_os_str().as_encoded_bytes(),
            );
        unreadable.push(UnreadableLock {
            file: lock,
            state: format!(
                "is behind the folder {}, which is missing and whose lock was not recorded when the record was made, \
                 so what it might name cannot be read",
                shown_in_a_sentence(&entry.folder)
            ),
            remedy: format!(
                "mount that disk if the folder is on one, or run `chromapm forget {folder}` if it is gone"
            ),
        });
    }
    for file in &read_evidence.unreadable {
        unreadable.push(UnreadableLock {
            file: file.clone(),
            state: "is not a folder record entry this release can read".to_string(),
            remedy: "restore it from a copy, or delete it and run `chromapm install` again"
                .to_string(),
        });
    }
    // What: the machine-wide scope's lock, which no folder entry may have recorded yet.
    // Why: it asks for the same account-wide installs this scope's rows do,
    //  so reading it is the one way a checkout learns that a row it dropped is still wanted;
    //  a lock that is not there names nothing, which is the state before anyone ran `--global`.
    //  That second sentence is true only of a lock that is really not there:
    //  the folder above it can be a link to nothing, a folder this account cannot list, or a mount point whose file
    //  system is away, and each answers the same absence for a lock that may name any install,
    //  so the absence is asked about before it is read as naming nothing
    //  (F1 of the second-pass read of `0.2.7-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (scope.otherScopeLock) {
    //   discovered.push(scope.otherScopeLock);
    //   if (!symlinkMetadataOk(scope.otherScopeLock)) { const word = theWordForTheScope(scope); if (word) unreadable.push(word); }
    // }
    // ```
    if let Some(other) = &scope.other_scope_lock {
        let physical: PathBuf = fs::canonicalize(other).unwrap_or_else(|_| return other.clone());
        if seen.insert(physical) {
            discovered.push(other.clone());
        }
        // What: whether that path can be reached at all, without following a link.
        // Why: a path whose own metadata fails is the one state this rule decides, and a path the reader names (a link,
        //  a folder this account may not search) is left to the reader so one state does not earn two lines.
        if other.symlink_metadata().is_err()
            && let Some(word) = the_word_for_the_scope(scope, _command)
        {
            unreadable.push(word);
        }
    }
    return Ok(KnownLocks {
        discovered,
        explicit: extra_locks.to_vec(),
        unreadable,
        recorded,
    });
}
