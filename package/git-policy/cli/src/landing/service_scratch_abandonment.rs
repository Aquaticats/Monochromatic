//! What:
//!  Which commit scratch trees a later command removes,
//!  and which it leaves alone because the command that made them may still be reading them.
//! Why:
//!  The wrapper never removes what it did not create,
//!  and it must not remove a tree a live command still uses:
//!  a commit can hold its tree for as long as a person leaves an editor open in the scratch repository,
//!  so a tree is kept fresh for as long as its command lives
//!  (`service_scratch_renewal.rs`)
//!  and no reader of the tree is asked whether it is done.
//!  Age is therefore the only evidence a collection has,
//!  and a tree is old enough only once nothing that named it can still read it:
//!  a request whose client went away keeps its tree for the same request sent again,
//!  a landing that is reading a tree has it fresh for its own span,
//!  so a tree goes when it has not been written for `SCRATCH_TREE_ABANDONED_AFTER`
//!  and no request this service holds still names it
//!  (the record `HeldSends` below,
//!  which the service writes through `note` and `release`),
//!  and the same decision removes the other entries a scratch place holds.
//!  Reading the process that made a tree instead asked `/proc` a question that cannot answer this:
//!  a killed client's tree was collected at once,
//! from under the landing that still needed it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const mayGo = (entry, metadata, now, day) => age(metadata, now) > (isACommitTree(entry) ? TWO_HOURS : day);
//! ```

/// The prefix of a commit's scratch tree,
/// and what an identity in a name may hold.
use crate::foundation::wrapper_names_old_and_new::{
    SERVICE_SCRATCH_PREFIX,
    is_identity_byte,
};
/// The name of a tree,
/// and what keeps the record of one process's requests to itself.
use std::ffi::OsString;
/// A path,
/// a moment and a span of time.
use std::path::Path;
use std::sync::Mutex;
use std::time::{
    Duration,
    SystemTime,
};

/// How old a commit scratch tree must be before any command may remove it.
///  Measured:
/// the longest whole commit in the commit timing log of 2026-11-03 was 750.6 s,
///  and `ANSWER_CEILING`
///  (`wait_ceilings.rs`)
///  ends every wait of a commit at 20 minutes;
///  a live command renews its tree every `SCRATCH_REFRESH_EVERY`,
///  so only a tree whose command is gone reaches this age,
///  the longest a landing reads one (a whole commit at `ANSWER_CEILING`) is far below it,
///  and a tree this service still holds for a queued request is kept against every collection of it
///  (`service_scratch_trees_of_queued_requests.rs`).
///  Two hours is six times that ceiling.
pub const SCRATCH_TREE_ABANDONED_AFTER: Duration = Duration::from_secs(2 * 60 * 60);
/// The most entries one sweep removes,
/// so collecting what earlier commands left never becomes the work this command is doing.
///  Measured:
/// a commit's scratch tree of 2026-11-09 held 9,081,951 bytes in three files on this host,
///  so eight of them are about 73 MiB,
///  and the next command removes the next eight.
pub const SCRATCH_TREES_REMOVED_PER_COMMAND: usize = 8;

/// What:
///  One identity this service has not finished with.
/// Why:
///  The record needs the name of the tree the identity's newest send named,
///  and how many of its sends are still noted:
///  a release is one send's end,
///  so the last release is the one that gives the tree back to the age rule.
pub(crate) struct HeldSends {
    /// The request identity,
    /// as the client sends it.
    pub(crate) id: String,
    /// The name of the tree the newest send of this identity named,
    /// which is the name a collection sees the tree by.
    pub(crate) tree: OsString,
    /// How many sends of this identity the service has noted and not finished with.
    pub(crate) sends: usize,
}

/// Lock kept:
///  the trees of this service's queued and in-flight requests,
///  each as the identity of the request that named it,
///  the name of the tree its newest send named,
///  and how many of its sends are still noted:
/// the sections are one removal and one addition of an entry,
/// or one count,
/// and nothing is read from or written to the device under the lock,
/// so a connection that queues a request and a landing that answers one never wait on storage,
/// and a collection reads the record while both keep serving.
pub(crate) static HELD: Mutex<Vec<HeldSends>> = Mutex::new(Vec::new());

/// What:
///  Whether a request this service holds named the tree at `path`.
/// Why:
///   A collection asks this of every entry of a scratch place,
///  so the answer is one comparison against the requests in flight,
///  never a question to the device.
///  The name of a tree carries the identity of the command that made it and the number of its attempt,
///  so no two trees of one host share it,
///  and a tree is spared by its name alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isHeld(path); // whether a request this service holds still lands on the tree
/// ```
pub fn is_held(path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let held = HELD.lock().expect("the trees the queued requests hold");
    for entry in held.iter() {
        if entry.tree.as_os_str() == name {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether the entry at `path`,
/// listed with `metadata`,
/// may be removed now.
/// Why:
///   Two rules that disagree undo each other,
///  so the sweep of a scratch place and every other collection ask this one question.
///  A commit tree goes once it has not been written for `SCRATCH_TREE_ABANDONED_AFTER`
///  and no request this service holds still names it:
///  its command renews it while it lives,
///  the landing that reads it does so inside that age,
///  and a request whose answer was lost before it landed keeps its tree out of a collection's reach
///  however old it is,
///  until the service is done with that request.
///  Every other entry of a scratch place is the wrapper's own and goes by the age the caller gives it,
///  because nothing else ever collects it.
///  An entry whose age cannot be told,
///  and one dated in the future,
///  is never old enough:
/// a wrong clock must not delete live files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mayGo(entry, metadata, now, day) // true when nothing may still read it
/// ```
pub fn may_go(
    path: &Path,
    metadata: &std::fs::Metadata,
    now: SystemTime,
    max_age: Duration,
) -> bool {
    let age: Option<Duration> = age_before(metadata, now);
    let tree: bool = names_a_trees_file(path) && metadata.is_dir();
    // A tree one of this service's requests still lands on is nobody's but that request's, however long its queue.
    if tree && crate::service::service_scratch_trees_of_queued_requests::is_held(path) {
        return false;
    }
    let allowed: Duration = if tree {
        SCRATCH_TREE_ABANDONED_AFTER
    } else {
        max_age
    };
    return match age {
        Some(found) => found > allowed,
        None => false,
    };
}

/// Whether `path` is named as one of the wrapper's commit scratch trees:
/// the prefix and an identity of letters,
/// digits and dashes.
fn names_a_trees_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(std::ffi::OsStr::to_str) else {
        return false;
    };
    let Some(identity) = name.strip_prefix(SERVICE_SCRATCH_PREFIX) else {
        return false;
    };
    return !identity.is_empty() && identity.as_bytes().iter().all(is_identity_byte);
}

/// How long before `now` the entry was last modified,
/// or nothing when the time cannot be told or lies in the future.
fn age_before(
    metadata: &std::fs::Metadata,
    now: SystemTime,
) -> Option<Duration> {
    let modified: SystemTime = metadata.modified().ok()?;
    return now.duration_since(modified).ok();
}

/// The decision is controlled in the test module.
#[cfg(test)]
#[path = "service_scratch_abandonment_tests.rs"]
mod tests;
