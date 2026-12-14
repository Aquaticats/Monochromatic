//! What:
//! The lock files a run of this tool has read or written,
//! kept in this tool's state directory between runs.
//! Why:
//! The machine-wide lock lives in the per-user config directory,
//! and every way a person can lose reach of a folder looks the same from outside:
//! a folder a person removed,
//! a disk that is not mounted,
//! and a machine where nobody ever ran `chromapm install --global`
//! all answer "no such file or directory" for the lock.
//! A lock read as naming nothing is a lock that protects nothing,
//! so `install`,
//! `prune` and `store prune` would remove what only that lock names
//! (F1 of the second-pass read of `0.2.7-alpha.29`).
//! The operating system says nothing about where a lock *was*,
//! so the one witness left is this tool's own memory of the locks it has read or written,
//! which is a fact no mount table and no register of mounts can supply for a path this tool chose.
//! The machine-wide lock is written by a run that never read it (`chromapm install --global`),
//! and that run is the only one that learns where the lock is before a folder stops being reachable,
//! so the run that writes the lock records it too
//! (the owner's answer of 2026-11-30,
//! `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "How `chromapm` closes the state of a mounted config folder that is away").
//! It is a record rather than a second reading of a file,
//! so it never forgets a lock:
//! a line stays after the lock goes,
//! which is what keeps a later run from reading its absence as a lock that was never there,
//! and a person removes a line when no lock will be at that path again.
//! `cargo-shadow` keeps the same kind of record for the mount points it has seen
//! (`package/cargo-shadow/cli/doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`).
//! Writing it is no privilege and no mount:
//! a run that read a lock or wrote one writes one file of this tool's own.
//! A caller imports from `worktrees` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const FILE_NAME = 'read-locks'
//! type TheLocksThisToolHasRead = { kind: 'names'; locks: Set<string> } | { kind: 'could-not-be-read'; why: string }
//! const readApart = (scope: Scope): TheLocksThisToolHasRead => ...
//! const record = (scope: Scope, lock: string): string | undefined => ...
//! ```

/// Imports the sorted set the lock paths are kept in.
use std::collections::BTreeSet;
/// Imports `fs` from `std`,
/// for the folder the file lives in and the text it holds.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// which tells a record that was never written from one this run cannot read.
use std::io::ErrorKind;
/// Imports the borrowed and owned path types a lock file is named by.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the sentence a repair prints after a person has mended the record by hand,
/// which names the command that records the machine-wide lock once more.
use super::super::the_command_a_remedy_prints::the_steps_after_the_record_is_mended;
/// Imports the write that publishes a text without a reader ever seeing half of it.
use super::super::util::write_atomically;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The name of the record inside this tool's state directory.
/// Why:
/// A name that says what the file holds is what a person reads it by,
/// and the folder above it is this tool's alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_NAME = 'read-locks'
/// ```
const FILE_NAME: &str = "read-locks";

/// What:
/// The first line of the record,
/// which says what the file is and what a person may do with a line.
/// Why:
/// A file of another shape,
/// or a record a person wrote by hand into something else,
/// must not be read as this one:
/// the header is what tells the two apart.
/// It names both ways a lock comes to be here,
/// because the run that writes the machine-wide lock records it without ever reading it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEADER = '# the lock files a run of chromapm has read or written, one to a line; delete a line when no lock will be at that path again'
/// ```
const HEADER: &str = "# the lock files a run of chromapm has read or written, one to a line; delete a line when no lock will be at that path again";

/// Preserve this header in the shared account record so old checkouts can still add their locks.
const SHARED_HEADER: &str = "# the lock files a run of mpm-shadow has read or written, one to a line; delete a line when no lock will be at that path again";

/// What:
/// The first line an earlier release of this tool wrote,
/// which named the locks a run has read and no other.
/// Why:
/// A record an earlier release wrote holds a line for every lock a run read,
/// and each of those may still be a lock behind an unreachable folder;
/// reading a file of that shape as another program's text would keep every install on the account,
/// so this release reads the older header as its own and writes the newer one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_HEADER_AN_EARLIER_RELEASE_WROTE = '# the lock files a run of mpm-shadow has read, one to a line; delete a line when no lock will be at that path again'
/// ```
const THE_HEADER_AN_EARLIER_RELEASE_WROTE: &str = "# the lock files a run of mpm-shadow has read, one to a line; delete a line when no lock will be at that path again";

/// What:
/// The first field of a line that names a lock.
/// Why:
/// Everything after this prefix is the path as it was read,
/// so a path holding a space is the file it was written for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCK_LINE_PREFIX = 'lock '
/// ```
const LOCK_LINE_PREFIX: &str = "lock ";

/// What:
/// What the record holds:
/// the lock paths a run of this tool has read or written,
/// or the reason this run could not read the record.
/// Why:
/// "The record names no lock there" and "the record could not be read" are two different answers,
/// and a run that read the second as the first would read a lock that was there and cannot be reached now
/// as a lock that names nothing,
/// which is the removal this record exists to prevent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheLocksThisToolHasRead = { kind: 'names'; locks: Set<string> } | { kind: 'could-not-be-read'; why: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::toolchain::worktrees) enum TheLocksThisToolHasRead {
    /// Every lock path the record names.
    Names(
        /// The paths,
        /// as the record spells them.
        BTreeSet<PathBuf>,
    ),
    /// The record is there and this run could not read it.
    CouldNotBeRead(
        /// The file and the system's own words for why.
        String,
    ),
}

/// What:
/// The record file inside this account's own state folder,
/// which is `chromapm` under the data home.
/// Why:
/// The record belongs to the account rather than to a scope,
/// because a machine-wide lock is one file for the account,
/// so both scopes read and write the same record;
/// it is the scope's own `state_dir` plus this file's name,
/// which is what keeps one computation of the folder rather than two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theFileIn = (stateDir: string): string => join(stateDir, FILE_NAME)
/// ```
pub(in crate::toolchain::worktrees) fn the_file_in(state_dir: &Path) -> PathBuf {
    return state_dir.join(FILE_NAME);
}

/// What:
/// What the record holds,
/// read through `file` or through the account's own record when `file` is `None`.
/// Why:
/// A record that was never written is an account where no lock has been read or written yet,
/// which names nothing and is not a fault;
/// a record that is there and cannot be read is a run that cannot tell a lock that was never there from one
/// behind a folder it cannot reach,
/// which is the direction that keeps what it cannot prove unwanted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readApart = (file: string | undefined): TheLocksThisToolHasRead => {
///   if (file === undefined) return { kind: 'names', locks: new Set() };
///   let text: string;
///   try { text = readFileSync(file, 'utf8'); } catch (error) {
///     if (error.code === 'ENOENT') return { kind: 'names', locks: new Set() };
///     return { kind: 'could-not-be-read', why: `${file}: ${error}` };
///   }
///   return locksNamed(text) ?? { kind: 'could-not-be-read', why: `${file} is not the record of the locks this tool has read or written` };
/// }
/// ```
pub(in crate::toolchain::worktrees) fn read_apart(file: Option<&Path>) -> TheLocksThisToolHasRead {
    let Some(at) = file else {
        return TheLocksThisToolHasRead::Names(BTreeSet::new());
    };
    // What: the file's whole text, or the answer this run gives instead.
    // Why: the two failures behind an absence are different states, so each gets its own answer.
    let text: String = match fs::read_to_string(at) {
        Ok(text) => text,
        // No record yet: no lock has been read or written on this account, which names nothing.
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return TheLocksThisToolHasRead::Names(BTreeSet::new());
        }
        Err(error) => {
            return TheLocksThisToolHasRead::CouldNotBeRead(format!(
                "{}: {error}",
                shown_in_a_sentence(at)
            ));
        }
    };
    return match the_locks_named(&text) {
        Some(locks) => TheLocksThisToolHasRead::Names(locks),
        None => TheLocksThisToolHasRead::CouldNotBeRead(format!(
            "{} is not the record of the locks this tool has read or written",
            shown_in_a_sentence(at)
        )),
    };
}

/// What:
/// The lock paths a record's text names,
/// or `None` when the text is not this tool's record.
/// Why:
/// The header is the one line that tells this file from any other text,
/// and a text without it is one this release must not read as an answer about where a lock was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const locksNamed = (text: string): Set<string> | undefined => {
///   const lines = text.split('\n');
///   if (lines[0] !== HEADER && lines[0] !== THE_HEADER_AN_EARLIER_RELEASE_WROTE) return undefined;
///   return new Set(lines.slice(1).filter((line) => line.startsWith(LOCK_LINE_PREFIX) && line.length > LOCK_LINE_PREFIX.length).map((line) => line.slice(LOCK_LINE_PREFIX.length)));
/// }
/// ```
fn the_locks_named(text: &str) -> Option<BTreeSet<PathBuf>> {
    let mut lines = text.split('\n');
    // What: the file's first line, which is the only line that says what the file is.
    // Why: one answer stands for both shapes this tool writes, and anything else is another program's text.
    let header: Option<&str> = lines.next();
    // What: whether that line is a header this tool wrote, in this release's spelling or an earlier one's.
    // Why: the reader of a record must not throw away the lines an earlier release wrote, and the writer says which
    //  ways a lock comes to be here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ours = header === HEADER || header === THE_HEADER_AN_EARLIER_RELEASE_WROTE;
    // ```
    let ours: bool = matches!(
        header,
        Some(HEADER | SHARED_HEADER | THE_HEADER_AN_EARLIER_RELEASE_WROTE)
    );
    if !ours {
        return None;
    }
    let mut locks: BTreeSet<PathBuf> = BTreeSet::new();
    for line in lines {
        let Some(named) = line.strip_prefix(LOCK_LINE_PREFIX) else {
            continue;
        };
        if named.is_empty() {
            continue;
        }
        locks.insert(PathBuf::from(named));
    }
    return Some(locks);
}

/// What:
/// Adds `lock` to the record of the account `scope` works for,
/// and answers the line a person needs when that could not be done.
/// Why:
/// The record is the only witness a later run has for a lock whose folder it cannot reach,
/// so a run that read a lock or wrote one and did not record it leaves that later run reading an absence as "nothing
/// there":
/// the line says so where it happens,
/// rather than a greeting months later in a state nobody connects to this run.
/// A record this run cannot read is not overwritten,
/// because overwriting it would drop exactly the evidence this run could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = (stateDir: string, lock: string): string | undefined => {
///   const file = theFileIn(stateDir);
///   const held = readApart(file);
///   if (held.kind === 'could-not-be-read') return `the record of the locks this tool has read or written, ${held.why}, so this run could not record that a lock is at ${lock}, and a later run whose folder is not reachable will read that lock as not there`;
///   if (held.locks.has(lock)) return undefined;
///   const next = new Set(held.locks); next.add(lock);
///   try { writeAtomically(file, recordText(next)); } catch (error) { return `...`; }
///   return undefined;
/// }
/// ```
pub(in crate::toolchain::worktrees) fn record(
    state_dir: &Path,
    lock: &Path,
    command: &str,
) -> Option<String> {
    let file: PathBuf = the_file_in(state_dir);
    // What: what the record holds now, which decides whether this lock has to be added at all.
    // Why: a run that read the same lock a hundred times writes the file once.
    let held: TheLocksThisToolHasRead = read_apart(Some(&file));
    let mut locks: BTreeSet<PathBuf> = match held {
        TheLocksThisToolHasRead::Names(locks) => locks,
        TheLocksThisToolHasRead::CouldNotBeRead(why) => {
            return Some(format!(
                "the record of the locks this tool has read or written could not be read ({why}), so this run could \
                 not record that a lock is at {}, and a later run that cannot reach that lock will read it as a lock \
                 that is not there; make {} readable as this tool's record, or delete it if this account has never read \
                 or written a lock, {}",
                shown_in_a_sentence(lock),
                shown_in_a_sentence(&file),
                the_steps_after_the_record_is_mended(command)
            ));
        }
    };
    if !locks.insert(lock.to_path_buf()) {
        return None;
    }
    // What: the folder the record lives in, made when it is not there yet.
    // Why: the write below publishes into an existing folder only, and a first run has none.
    if let Some(parent) = file.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Some(format!(
            "cannot create {} for the record of the locks this tool has read or written ({error}), so this run could \
             not record that a lock is at {}, and a later run that cannot reach that lock will read it as a lock that \
             is not there; check that this account may create that folder, and that the disk holding it has room, {}",
            shown_in_a_sentence(parent),
            shown_in_a_sentence(lock),
            the_steps_after_the_record_is_mended(command)
        ));
    }
    // What: the record's whole text, whose bytes are what the atomic write publishes.
    // Why: `write_atomically` takes bytes, and the text is built once so the header and the lines cannot disagree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = recordText(locks);
    // ```
    let header = if state_dir.ends_with("mpm-shadow") {
        SHARED_HEADER
    } else {
        HEADER
    };
    let text: String = the_record_text(&locks, header);
    return match write_atomically(&file, text.as_bytes()) {
        Ok(()) => None,
        Err(error) => Some(format!(
            "cannot write the record of the locks this tool has read or written, {}: {}, so this run could not \
             record that a lock is at {}, and a later run that cannot reach that lock will read it as a lock that is \
             not there; check that this account may write that file and that the disk holding it has room, {}",
            shown_in_a_sentence(&file),
            error.text(),
            shown_in_a_sentence(lock),
            the_steps_after_the_record_is_mended(command)
        )),
    };
}

/// What:
/// The record's whole text for these lock paths.
/// Why:
/// The header says what the file is,
/// one line holds one lock,
/// and a path that is not valid UTF-8 is left out because a lossy copy would name a different file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordText = (locks: Set<string>): string => [HEADER, ...[...locks].sort().filter((p) => isWellFormed(p)).map((p) => `${LOCK_LINE_PREFIX}${p}`), ''].join('\n')
/// ```
fn the_record_text(
    locks: &BTreeSet<PathBuf>,
    header: &str,
) -> String {
    let mut text: String = format!("{header}\n");
    for lock in locks {
        if let Some(named) = lock.to_str() {
            text.push_str(&format!("{LOCK_LINE_PREFIX}{named}\n"));
        }
    }
    return text;
}

/// The tests of the record's own text.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "the_locks_this_tool_has_read_tests.rs"]
mod the_locks_this_tool_has_read_tests;
