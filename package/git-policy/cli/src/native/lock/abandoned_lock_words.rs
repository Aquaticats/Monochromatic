//! What:
//!  The two lines the person reads about a lock:
//!  the one that says what was cleared and why,
//!  and the one that says what stands and why nothing was removed.
//! Why:
//!  A command that clears a lock must say which file went and what proved its holder gone,
//!  so no other command is needed to understand it;
//!  a command that leaves one must name the lock,
//!  what is known about the holder,
//!  and the one action that clears it.
//!  The proof itself is `abandoned_lock_proving.rs`;
//!  these are only its words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! clearanceLine(clearance); standingLockLine(lock, commonDir);
//! ```

/// The proof and the evidence a clearance acted on.
use crate::lock::abandoned_lock_proving::{
    Clearance,
    Evidence,
};
/// The record's words for a holder that is gone,
/// and the read of the records one pass judges every lock against.
use crate::lock::lock_holder_record_reads::{
    RecordedHolders,
    gone_holder_words,
};
/// How a lock's PID file is read and judged.
use crate::lock::stale_ref_lock_judge::Judge;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  The line the person reads when a lock of a dead holder was cleared.
/// Why:
///  One line says which lock went,
///  what proved its holder gone,
///  and what became of the half-written file,
///  so the person needs no other command to understand what happened.
///  A clearance that rests on the record where the lock and its PID file carry one birth stamp says
///  so:
///  a person who could not tell that removal from the removal of a live Git's lock would read it as
///  a fault.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: cleared ${lock}, whose holder is gone ...`
/// ```
pub fn clearance_line(clearance: &Clearance) -> String {
    let who: String = match clearance.evidence {
        Evidence::PidFile => format!(
            "its PID file names {}, and this repository's own record of the processes its commands started names that same process",
            gone_holder_words(clearance.pid)
        ),
        // The person was told what the file system could not say, so the line says that the record is what decided, and why the
        //  two times could not: a clearance a person cannot tell from the removal of a live Git's lock reads as a fault.
        Evidence::PidFileAtTheLocksStamp => format!(
            "its PID file names {}, and that file carries the lock's own birth stamp, so the two times prove no order; a record this repository's own commands wrote names that same process, which is what proves this lock's holder gone",
            gone_holder_words(clearance.pid)
        ),
        Evidence::ServiceMarker => format!(
            "the commit service's own marker in it names {}, and that process no longer runs",
            gone_holder_words(clearance.pid)
        ),
    };
    return format!(
        "monochromatic-git-policy-cli: cleared {}, which a Git that no longer runs left: {who}. A Git fills a lock and renames it over its target, so the file it never renamed held only that Git's unfinished copy of the index, the reference list, HEAD or the shallow file, and the repository has the file it had before.\n",
        clearance.lock.display()
    );
}

/// What:
///  The line for a lock that stands and cannot be proved abandoned,
///  when its PID file names a number a live process has now,
///  or a number no process has and which no record of this boot explains.
/// Why:
///  Those are the two states a person meets as a lock that cannot release itself:
///  a number in use means the lock may be a live program's,
///  and nothing here may prove it is not;
///  a number no record explains is a lock the wrapper did not take.
///  The line names the lock,
///  what is known about the holder,
///  and the one action that clears it.
///  A lock whose record proves its writer gone is cleared and never reaches this line.
///  The caller asks about the locks of the worktree its command runs in and of the shared common directory,
///  because another linked worktree's administrative directory is that worktree's own state:
///  its own commands meet that lock,
///  and a command of a different worktree neither waits for it nor names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// standingLockLine(lock, commonDir) // '...names PID 42, which a live process has now...' | undefined
/// ```
pub fn standing_lock_line(
    lock: &Path,
    common_dir: &Path,
) -> Option<String> {
    return standing_lock_line_against(lock, &RecordedHolders::read(common_dir));
}

/// What:
///  `standing_lock_line` for a pass that has already read the records of `common_dir`.
/// Why:
///  One pass names every lock it left,
///  and reading the folder of records once per line costs whatever the folder holds for each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// standingLockLineAgainst(lock, records) // the line, or undefined
/// ```
pub(crate) fn standing_lock_line_against(
    lock: &Path,
    records: &RecordedHolders,
) -> Option<String> {
    let born: Option<std::time::SystemTime> = crate::lock::lock_birth_times::birth_time_of(lock);
    let standing: crate::lock::stale_ref_lock_found::PidFile = Judge::pid_file_state(lock, born);
    let pid: i64 = match standing {
        crate::lock::stale_ref_lock_found::PidFile::Names(found) => found,
        // A PID file whose birth cannot be told apart from the lock's,
        //  or one the file system records no birth time for,
        //  proves nothing from the two times:
        //  a lock whose record proves the writer gone is cleared,
        //  and one that still stands is one the removal's own last look refused, or one a program holds open for
        //  writing now. The person is told which file to remove if no program is using the repository.
        //  A live writer's own lock has no record that proves it gone and stays silent.
        crate::lock::stale_ref_lock_found::PidFile::Unproven(found)
            if records.proved_gone(found).is_some() =>
        {
            found
        }
        crate::lock::stale_ref_lock_found::PidFile::Unproven(_)
        | crate::lock::stale_ref_lock_found::PidFile::Older(_)
        | crate::lock::stale_ref_lock_found::PidFile::Absent => return None,
    };
    let recorded: bool = !records.identities_of(pid).is_empty();
    let live: bool = matches!(
        crate::process::process_identity::process_birth_identity(pid),
        Ok(Some(_running))
    );
    let held: bool = crate::lock::abandoned_lock_proving::a_writer_holds_it_open(lock);
    let why: &str = match (standing, live, recorded, held) {
        // Nothing is claimed about a live number: the lock may be that program's, and its own command ends by itself.
        (_, true, _, _) => {
            "which a live process has now, so nothing here proves the lock is not its own write"
        }
        (_, false, false, _) => {
            "which no process in this process table has, and no record of the processes this repository's own commands started names that number"
        }
        // The records may be dead and the writer may still be at work: a program holding the lock open for writing keeps its
        //  name, because it can still write into the file.
        (_, false, true, true) => {
            "which no process in this process table has, and a program holds it open for writing now, so its name may not go"
        }
        // The record proves its writer gone, and the two times show no order, so the record is the whole evidence and
        //  something else kept the name.
        (crate::lock::stale_ref_lock_found::PidFile::Unproven(_), false, true, false) => {
            "which no process in this process table has, and whose record names a process that ended; its own birth time and the lock's cannot be told apart, or this file system records no birth time for one of them, and the removal's own last look is what refused it"
        }
        (_, false, true, false) => {
            "which no process in this process table has, and whose records this repository holds name a process of another boot, another PID namespace or another machine, so nothing here proves it gone"
        }
    };
    return Some(format!(
        "monochromatic-git-policy-cli: {}, whose PID file names {pid}, {why}, so nothing was removed. A Git in another PID namespace, or one on another machine that shares this repository, writes a number this table has never had. If no program is using this repository, the lock was left by a program that was killed or has ended, and removing the file {} lets the command run.\n",
        lock.display(),
        lock.display()
    ));
}
