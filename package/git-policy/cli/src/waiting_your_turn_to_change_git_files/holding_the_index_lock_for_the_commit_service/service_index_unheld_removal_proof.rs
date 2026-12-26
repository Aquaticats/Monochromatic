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

use std::path::PathBuf;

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
}

/// What:
///  Which evidence of disuse a removal acts on.
/// Why:
///   The service removes a lock no living record or live Git using this index stands behind,
/// while a merge that waited on a PID file naming a number this table does not have removes that very lock;
/// both are the owner's,
/// from 2026-11-07 ("Service removes it") and from the answer for a held `index.lock`,
/// and only the requirement on the PID file differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Disuse = 'pid-file-of-a-gone-process' | 'unowned';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Disuse {
    /// The Git lock PID file names a number this process table does not have,
    /// which is what a Git that was killed leaves.
    PidFileOfAGoneProcess,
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
    return format!(
        "removing the empty index lock {} (device {}, inode {}, {} bytes): it carries no marker of the service, {} and the scan of every process \
         this service could read found no process with it open (unreadable processes: {}); the owner chose this removal on 2026-11-07 (\"Service removes it\")",
        proof.lock.display(),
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
    return match (proof.disuse, proof.gone_pid) {
        (Disuse::PidFileOfAGoneProcess, Some(pid)) => format!(
            "its Git lock PID file names PID {pid}, which this process table does not have,"
        ),
        (Disuse::PidFileOfAGoneProcess, None) => {
            String::from("its Git lock PID file names a process this process table does not have,")
        }
        (Disuse::Unowned, _) => String::from(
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
    return format!(
        "monochromatic-git-policy-cli: removed the empty index lock {}, because no process this service could read had it open and {}, \
         so nothing proved a program was still using it; the command goes on. It was set aside at {}; the scan cannot see a process in another user namespace or one it may not read; \
         if a Git there was starting a command in this repository, run its command again.\n",
        proof.lock.display(),
        told_disuse_words(proof),
        proof
            .set_aside
            .first()
            .map(|p| return p.display().to_string())
            .unwrap_or_else(|| return String::from("no path"))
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
    return match (proof.disuse, proof.gone_pid) {
        (Disuse::PidFileOfAGoneProcess, Some(pid)) => {
            format!("its Git lock PID file named PID {pid}, which this process table does not have")
        }
        (Disuse::PidFileOfAGoneProcess, None) => {
            String::from("its Git lock PID file named a process this table does not have")
        }
        (Disuse::Unowned, _) => String::from(
            "no Git lock PID file named a live maker of it and no live Git process started at or before it",
        ),
    };
}
