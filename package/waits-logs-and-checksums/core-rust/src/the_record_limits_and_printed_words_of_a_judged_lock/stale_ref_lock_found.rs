//! What:
//!  The record of one judged reference lock,
//! and the outcome of one clearing pass.
//! Why:
//!  The callers decide what to do from the outcome (run the command again only when a lock was cleared) and the notice is
//!  worded from the same record,
//! so what was printed is what was decided.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Outcome = { cleared: Found[]; left: Found[]; displaced: string[] };
//! ```

/// Owned filesystem paths of the lock,
/// its companions and displaced files.
use std::path::PathBuf;
/// The time a lock was born,
/// as the file system records it.
use std::time::SystemTime;

/// What the pid file beside a lock says.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PidFile {
    /// No pid file,
    /// or one that holds no readable number yet.
    Absent,
    /// A pid file born strictly before the lock:
    /// written by an earlier holder,
    /// so it names nobody who holds this lock.
    Older(
        /// The process number the earlier pid file names.
        i64,
    ),
    /// A pid file born strictly after the lock:
    /// naming the process that took this lock.
    Names(
        /// The process number the later pid file names.
        i64,
    ),
    /// A pid file whose birth cannot be told apart from the lock's,
    /// or one whose time,
    /// or the lock's,
    /// the file system does not record:
    /// nothing shows whether it was written for this lock,
    /// so it proves nothing either way.
    /// The reference-lock judgement reads that as "leave it",
    /// because nothing else binds the file to the lock there;
    /// the removal of a lock file judges one more fact,
    /// whether a record of this repository's own commands names that number,
    /// and clears an equal birth under such a record
    /// (`abandoned_lock_proving.rs`,
    /// `evidence_of_the_pid_file`).
    Unproven(
        /// The process number the pid file names,
        /// which proves nothing here.
        i64,
    ),
}

/// Why a lock may be removed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Proof {
    /// The staging file `packed-refs.new` has no lock beside it,
    /// and Git creates it only while holding that lock.
    OrphanStaging,
}

/// What a judgement concluded.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Verdict {
    /// Younger than the margin,
    /// or not a regular file:
    /// left,
    /// and not mentioned.
    TooNew,
    /// A running process holds it;
    /// the text names the process and how that is known.
    Held(
        /// The words naming the running process and how it is known to hold the lock.
        String,
    ),
    /// Nothing proves the holder gone;
    /// the text says why.
    Unproven(
        /// The words saying why nothing proves the holder gone.
        String,
    ),
    /// Removable,
    /// on this proof.
    Stale(
        /// The proof on which the lock may be removed.
        Proof,
    ),
}

/// One judged reference lock.
#[derive(Clone, Debug)]
pub struct Found {
    /// The lock file.
    pub lock: PathBuf,
    /// What the judgement concluded.
    pub verdict: Verdict,
    /// The size of the lock when it was judged.
    pub size: u64,
    /// When the lock was born,
    /// where the file system keeps it.
    pub born: Option<SystemTime>,
    /// The pid file beside the lock.
    pub pid_file: PidFile,
    /// The files that go with the lock and are removed or named with it:
    /// its pid file and,
    /// for `packed-refs.lock`,
    /// the staging file `packed-refs.new`.
    /// Only those that exist.
    pub companions: Vec<PathBuf>,
}

/// The result of one clearing pass.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    /// Locks that were removed.
    pub cleared: Vec<Found>,
    /// Locks that were left alone,
    /// with the reason each was not removed.
    pub left: Vec<Found>,
    /// Files that were set aside and could not be put back or removed because the path had been taken again.
    pub displaced: Vec<PathBuf>,
}

/// What the clearing pass hands back and the one question its callers ask of it.
impl Outcome {
    /// Whether a lock was removed,
    /// which is the one reason to run the blocked command again.
    pub fn cleared_any(&self) -> bool {
        return !self.cleared.is_empty();
    }
}
