//! What:
//!  The pool difference's range records,
//!  object facts and answers.
//! Why:
//!  The request side,
//!  the change-turning side and the controls share these types,
//!  so the pool's records and answers stand in one file both can use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type DiffRecord = { kind: 'in-use' | 'free'; first: number; last: number };
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::{
    DifferenceWork,
    SnapshotChanges,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::ObjectIdentity;

/// The kind of a range of objects that are in use,
/// `DDR_INUSE` in OpenZFS `include/sys/zfs_ioctl.h`.
pub(crate) const DDR_INUSE: u64 = 0x2;

/// The kind of a range of free object slots,
/// `DDR_FREE` in OpenZFS `include/sys/zfs_ioctl.h`.
pub(crate) const DDR_FREE: u64 = 0x4;

/// The bytes of one range record:
/// kind,
/// first object,
/// last object.
pub(crate) const RECORD_BYTES: usize = 24;

/// The numerator of the share of one walk's recorded time an add may spend
/// asking the pool for the difference before it walks instead.
/// Why:
///  measured on 2026-12-26 on the checkout:
///  the walk is about 90 µs a folder
///  (5.881 s at the median for 65,357 folders) and every in-use object asks two pool requests,
///  so asking beyond a quarter of the recorded walk already costs more than the walk it replaces,
///  and one quarter leaves the rest of the walk's time as margin for reconciling the changed folders.
pub(crate) const ASKING_SHARE_NUMERATOR: u64 = 1;

/// The denominator of that share.
pub(crate) const ASKING_SHARE_DENOMINATOR: u64 = 4;

/// Why the pool refused to answer the difference request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DifferenceRefusal {
    /// The account may not ask for the difference (`EPERM`).
    PermissionDenied(String),
    /// Any other refusal.
    Other(String),
}

/// Which objects one range of the pool's answer names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RangeKind {
    /// Objects in use in the later snapshot.
    InUse,
    /// Free object slots in a block rewritten since the earlier snapshot.
    Free,
}

/// One range the pool's answer wrote.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiffRecord {
    /// In use or free.
    pub kind: RangeKind,
    /// First object number.
    pub first: u64,
    /// Last object number,
    /// inclusive.
    pub last: u64,
}

/// One object's facts in one snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolObjectFacts {
    /// Its path below the dataset root,
    /// without a leading slash.
    pub path: Vec<u8>,
    /// Its change time,
    /// seconds and nanoseconds.
    pub(crate) changed_at: [u64; 2],
    /// Its object number,
    /// generation and mode.
    pub identity: ObjectIdentity,
}

/// What the pool says about objects in the two snapshots.
pub trait ObjectsOfTwoSnapshots {
    /// The object's facts in the snapshot named by `later`,
    /// or `None` when the object does not exist there.
    fn facts(
        &mut self,
        later: bool,
        object: u64,
    ) -> Result<Option<PoolObjectFacts>, String>;

    /// The next allocated object after `after` in the named snapshot,
    /// or `None` when none follows.
    fn next_object(
        &mut self,
        later: bool,
        after: u64,
    ) -> Result<Option<u64>, String>;

    /// Many object-fact requests,
    /// answered in the order asked.
    /// Why:
    ///  On a busy pool one request waits 2.2 ms at the median,
    ///  so a live pool asks several at once;
    ///  a stand-in keeps the one-by-one loop.
    fn facts_many(
        &mut self,
        asks: &[(bool, u64)],
    ) -> Vec<Result<Option<PoolObjectFacts>, String>> {
        return asks
            .iter()
            .map(|&(later, object)| return self.facts(later, object))
            .collect();
    }
}

/// The answer the pool's ranges come to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PoolDifference {
    /// The changed paths and the work they cost.
    Changes {
        /// What changed.
        snapshot: SnapshotChanges,
    },
    /// The walk must run,
    /// with the work spent before deciding and why.
    Walk {
        /// The work the answer cost until the walk was chosen.
        work: DifferenceWork,
        /// Why the walk is cheaper or unclear.
        reason: String,
    },
}

/// What:
///  `trait AskingClock` is what tells how long the pool has been asked.
///  A trait is a list of functions a type promises to have,
///  as an interface is in TypeScript.
/// Why:
///  An add reads real time,
///  and a control tells the time it wants,
///  so the control needs no waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface AskingClock { millis(): number }
/// ```
pub(crate) trait AskingClock {
    /// Milliseconds elapsed since asking the pool began.
    fn millis(&mut self) -> u64;
}

/// What:
///  The clock of a real add:
///  the instant at which asking the pool began.
/// Why:
///  The time is read from it at each question,
///  so nothing has to be counted along.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SinceAskingBegan implements AskingClock { constructor(readonly began: number) {} }
/// ```
pub(crate) struct SinceAskingBegan(pub(crate) std::time::Instant);

/// The real time that has passed since then.
impl AskingClock for SinceAskingBegan {
    /// Milliseconds elapsed since asking the pool began.
    fn millis(&mut self) -> u64 {
        return self.0.elapsed().as_millis() as u64;
    }
}

/// What:
///  Every function without arguments that answers a number of milliseconds is a clock too.
///  `F: FnMut() -> u64` says that `F` is any such function,
///  also one that changes what it remembers.
/// Why:
///  A control writes its time as one small function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const told: AskingClock = { millis: () => 250 };
/// ```
#[cfg(test)]
impl<F: FnMut() -> u64> AskingClock for F {
    /// The milliseconds the control tells.
    fn millis(&mut self) -> u64 {
        return self();
    }
}
