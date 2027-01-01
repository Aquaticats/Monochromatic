//! What:
//! Reads one known lock file and parses the install names and rows it declares.
//! Why:
//! The known locks of other folders live on file systems that may stall,
//! so each lock's read and parse is a job of its own run side by side with the rest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-the-known-locks-name/the-lock-reads-side-by-side.ts
//! export type LockToRead = { file: string; namedByCaller: boolean; family?: OsFamily };
//! export type LockReadAnswer =
//!   | { kind: 'read'; file: string; names: NamesInLock }
//!   | { kind: 'missing' }
//!   | { kind: 'unreadable'; lock: UnreadableLock }
//!   | { kind: 'caller-file-missing'; message: string };
//! export function readOneLock(state: LockToRead): LockReadAnswer;
//! ```

/// Imports the file-system and error-kind modules the read and its missing states use.
use std::{
    fs,
    io::ErrorKind,
};

/// Imports the path type a lock file is named by.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the OS family a row may be restricted to.
use super::super::super::model::OsFamily;
/// Imports the shape of a lock the run could not read.
use super::super::super::worktrees::{
    UnreadableLock,
    the_state_of_a_lock_that_is_there_and_cannot_be_read_through,
};
/// Imports the names a lock declares and the parser that reads them.
use super::{
    NamesInLock,
    names_in_lock,
    the_remedy_for_a_lock_that_cannot_be_read,
    the_remedy_for_a_lock_that_is_not_a_lock,
};
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// One lock file to read,
/// and the facts its read depends on.
/// Why:
/// A job of the blocking pool owns its state,
/// and every lock's read needs the same family and caller flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockToRead = { file: string; namedByCaller: boolean; family?: OsFamily };
/// ```
#[derive(Clone)]
pub(super) struct LockToRead {
    /// The lock file to read.
    pub(super) file: PathBuf,
    /// Whether a person named this path with `--lockfile`.
    pub(super) named_by_caller: bool,
    /// The OS family a row is judged against.
    pub(super) family: Option<OsFamily>,
}

/// What:
/// What one lock read answered.
/// Why:
/// The caller files each answer into the named installs,
/// the unreadable list,
/// or the one refusal for a named file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockReadAnswer =
///   | { kind: 'read'; file: string; names: NamesInLock }
///   | { kind: 'missing' }
///   | { kind: 'unreadable'; lock: UnreadableLock }
///   | { kind: 'caller-file-missing'; message: string };
/// ```
pub(super) enum LockReadAnswer {
    /// The lock was read and parsed.
    Read {
        /// The lock file that was read.
        file: PathBuf,
        /// The install names and rows it declares.
        in_lock: NamesInLock,
    },
    /// A discovered lock that was not there names nothing.
    Missing,
    /// A lock the run could not read or parse,
    /// with its words.
    Unreadable {
        /// The lock file and the words about its state and remedy.
        lock: UnreadableLock,
    },
    /// The `--lockfile` file a person named is not there.
    CallerFileMissing {
        /// The refusal naming the file and both ways out.
        message: String,
    },
}

/// What:
/// Reads one known lock,
/// parses its names,
/// and answers what the caller files.
/// Why:
/// Every lock is read once on its own pool job,
/// and a lock read as naming nothing protects nothing,
/// so the answer names the state and remedy rather than returning an empty set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOneLock(state): LockReadAnswer {
///   const text = readFileSync(state.file, 'utf8');
///   if (missing && !state.namedByCaller) { ... }
///   try { return { kind: 'read', file: state.file, names: namesInLock(text, state.file, state.family) }; }
///   catch (error) { return { kind: 'unreadable', lock: { file: state.file, state: error.message, remedy: ... } }; }
/// }
/// ```
pub(super) fn read_one_lock(state: LockToRead) -> LockReadAnswer {
    let file: &Path = &state.file;
    let text: String = match fs::read_to_string(file) {
        Ok(text) => {
            #[cfg(test)]
            super::super::super::the_calls_a_run_makes::one_lock_read();
            text
        }
        Err(error) if error.kind() == ErrorKind::NotFound && !state.named_by_caller => {
            let Some(state_word) =
                the_state_of_a_lock_that_is_there_and_cannot_be_read_through(file, &error)
            else {
                return LockReadAnswer::Missing;
            };
            return LockReadAnswer::Unreadable { lock: UnreadableLock {
                file: file.to_path_buf(),
                state: state_word,
                remedy: "check where the link points and put its target back, or replace the link with the lock \
                         itself"
                    .to_string(),
            } };
        }
        Err(error) if state.named_by_caller => {
            return LockReadAnswer::CallerFileMissing {
                message: format!(
                    "the --lockfile file {} cannot be read: {error}; restore the file or correct its --lockfile path and retry",
                    shown_in_a_sentence(file)
                ),
            };
        }
        Err(error) => {
            return LockReadAnswer::Unreadable {
                lock: UnreadableLock {
                    file: file.to_path_buf(),
                    state: format!("cannot be read ({error})"),
                    remedy: the_remedy_for_a_lock_that_cannot_be_read(&error),
                },
            };
        }
    };
    let in_lock: NamesInLock = match names_in_lock(&text, file, state.family) {
        Ok(parsed) => parsed,
        Err(error) => {
            return LockReadAnswer::Unreadable {
                lock: UnreadableLock {
                    file: file.to_path_buf(),
                    state: error.text(),
                    remedy: the_remedy_for_a_lock_that_is_not_a_lock(file),
                },
            };
        }
    };
    return LockReadAnswer::Read {
        file: file.to_path_buf(),
        in_lock,
    };
}
