//! What:
//!  What a removal of an unheld `index.lock` proved,
//!  which evidence of disuse it acted on,
//!  and the lines the journal and the person are told about it.
//! Why:
//!  The proof is journaled before the removal acts,
//!  and the words name what was judged and what the judgement cannot see,
//!  so a reader can tell which case removed a lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Proof = { lock: Path; disuse: Disuse; gonePid?: number; device: number; inode: number; size: number; unreadable: number; setAside: Path[] }
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote;
use std::path::{
    Path,
    PathBuf,
};

/// What the removal acted on:
/// the lock's identity as opened,
/// and how much of the machine the scan could not read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Proof {
    /// The lock that was removed.
    pub(crate) lock: PathBuf,
    /// The evidence of disuse the removal acted on.
    pub(crate) disuse: Disuse,
    /// The process a Git lock PID file named,
    /// when the removal acted on one that this table does not have.
    pub(crate) gone_pid: Option<i64>,
    /// The device of the file that was opened.
    pub(crate) device: u64,
    /// The inode of the file that was opened.
    pub(crate) inode: u64,
    /// The size in bytes of the file that was opened.
    pub(crate) size: u64,
    /// How many processes the scan could not read (their descriptors were refused),
    /// which the scan counts as unseen,
    /// not as holders.
    pub(crate) unreadable: usize,
    /// Every file this removal set aside by a rename that could overwrite nothing,
    /// with the path it now has.
    pub(crate) set_aside: Vec<PathBuf>,
}

/// What came of a look at a lock nothing is known to hold.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Unheld {
    /// The lock was removed on this proof.
    Removed(Proof),
    /// The name no longer refers to the file that was judged,
    /// or refers to nothing:
    /// the placement is worth another try.
    Changed,
    /// The lock is not proven unheld:
    /// it is left where it is and waited for as before.
    Kept,
    /// The lock has content that is not a whole index and is kept because this process stands outside
    /// the computer's first process or user namespace,
    /// so a Git outside them that is writing it is invisible here.
    KeptForAnUnseenGit,
}

/// What:
///  Which evidence of disuse a removal acts on.
/// Why:
///   The service and a merge both remove a lock no living record or live Git using this index stands behind,
/// on the owner's answer of 2026-11-07 ("Service removes it"):
/// no usable record names a live maker of this lock,
/// no PID file stands beside it or the one beside it names nobody,
/// and no live Git process using this index started at or before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Disuse = 'unowned';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Disuse {
    /// No usable record names a live maker of this lock:
    /// no PID file stands beside it,
    /// or the one beside it names nobody,
    /// and no live Git process using this index started at or before it.
    Unowned,
}

/// What:
///  The line the service journal keeps for a removal:
/// the lock,
/// its identity as opened,
/// and what the scan and the PID file said.
/// Why:
///   The removal can take a lock that was held by a program the scan cannot see;
/// the journal must say what it acted on so that a later reader can tell which case it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `removing ${lock} (device ${device}, inode ${inode}, ${size} bytes): ...`
/// ```
pub(crate) fn journal_words(proof: &Proof) -> String {
    let what: String = if proof.size == 0 {
        format!("removing the empty index lock {}", proof.lock.display())
    } else {
        format!(
            "removing the index lock {} whose content is not a whole index",
            proof.lock.display()
        )
    };
    return format!(
        "{what} (device {}, inode {}, {} bytes): it carries no marker of the service, {} and the scan of every process \
         this service could read found no process with it open (unreadable processes: {}); the owner chose this removal on 2026-11-07 (\"Service removes it\")",
        proof.device,
        proof.inode,
        proof.size,
        disuse_words(proof),
        proof.unreadable
    );
}

/// What:
///  The clause that names the evidence of disuse a removal acted on,
/// for the journal.
/// Why:
///   The two removals act on different evidence,
/// and a journal line that named the wrong one would hide which policy removed a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// disuse === 'unowned' ? 'no Git lock PID file names a live maker of it and no live Git process started at or before it,' : 'its Git lock PID file names PID N, which this table does not have,';
/// ```
fn disuse_words(proof: &Proof) -> String {
    return match proof.gone_pid {
        Some(pid) => format!(
            "its Git lock PID file names PID {pid}, which this process table does not have,"
        ),
        None => String::from(
            "no Git lock PID file names a live maker of it and no live Git process started at or before it,",
        ),
    };
}

/// What:
///  The line the person is told when a lock was removed:
/// what was removed,
/// why it was judged unheld,
/// what the judgement cannot see,
/// and what to do if that was the case.
/// Why:
///   A removal of a file the person may own must be said in plain words at the moment it happens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: removed the index lock ${lock}, ...`
/// ```
pub(crate) fn told_words(proof: &Proof) -> String {
    let what: String = if proof.size == 0 {
        format!("removed the empty index lock {},", proof.lock.display())
    } else {
        format!(
            "removed the index lock {}, whose content is not a whole index,",
            proof.lock.display()
        )
    };
    return format!(
        "monochromatic-git-policy-cli: {what} because no process this service could read had it open and {}, \
         so nothing proved a program was still using it; the command goes on. It was set aside at {}; the scan cannot see a process in another user namespace or one it may not read; \
         if a Git there was starting a command in this repository, run its command again.\n",
        told_disuse_words(proof),
        proof
            .set_aside
            .first()
            .map(|p| return p.display().to_string())
            .unwrap_or_else(|| return String::from("no path"))
    );
}

/// What:
///  The line the person or command gets when a lock with content is kept for a Git this program cannot see:
///  what was kept,
///  why it stays,
///  and the exact command that removes it.
/// Why:
///  A lock holding content that is not a whole index is kept where this process stands outside the computer's first
///  process or user namespace,
///  because a Git outside it may be writing that lock right now;
///  the person must know why the wait continues and what to do when no Git uses the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: kept the index lock ${lock} ... remove it by hand with rm -- ${shellQuote(lock)}`
/// ```
pub(crate) fn kept_for_an_unseen_git_words(lock: &Path) -> String {
    return format!(
        "monochromatic-git-policy-cli: kept the index lock {}, whose content is not a whole index, because this program cannot see every process: it stands in another process or user namespace, or cannot read where it stands, so a Git outside it that is writing the lock is invisible here. The command waits while the lock is there; if no Git command and no commit service is using this repository in any container, remove it by hand with `rm -- {}`.",
        lock.display(),
        shell_quote(lock)
    );
}

/// What:
///  The clause that tells the person which evidence of disuse removed the lock.
/// Why:
///   The person must be able to tell a lock no living record stood behind from one a Git left,
/// because the second can be removed while a Git of another PID namespace still holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// disuse === 'unowned' ? 'no Git lock PID file named a live maker of it and no live Git process started at or before it' : `its Git lock PID file named PID ${pid}, which this table does not have`;
/// ```
fn told_disuse_words(proof: &Proof) -> String {
    return match proof.gone_pid {
        Some(pid) => {
            format!("its Git lock PID file named PID {pid}, which this process table does not have")
        }
        None => String::from(
            "no Git lock PID file named a live maker of it and no live Git process started at or before it",
        ),
    };
}
