//! What:
//!  The values a commit's preparation and the service's landing share about the repository state they work on:
//! the base,
//!  the symbolic head,
//! the private index mode,
//! the sequencer conclusion,
//! the ref storage format and a policy-added path.
//! Why:
//!  The records the earlier transaction wrote into its registry (preparing,
//! prepared,
//! ref-updated,
//! landing and index-lock
//!  records) are gone with the transaction;
//! only the types the service route still passes between its steps remain.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Base = { kind: 'unborn' } | { kind: 'commit'; oid: string };
//! ```

/// The sync figure a landing records for each sync it made or handed on.
use crate::landing::service_durable_syncs::SyncFigure;
/// The sync a landing queued to the background thread.
use crate::landing::service_durable_the_background_sync_thread::Pending;
/// The markers made ahead for the next batches of a landing.
use crate::landing::service_index_prestage_the_markers_made_ahead::Slot;
/// The identity of a lock,
/// which the state of a landing names.
use crate::lock::index_lock_evidence::LockMetadata;
/// A cell,
/// and a cell that lends its contents to the landing's own code.
use std::cell::{
    Cell,
    RefCell,
};
use std::collections::HashMap;
/// `PathBuf` is the owned form of a filesystem path,
/// whose borrowed sibling is `Path`.
use std::path::PathBuf;
/// What:
///  The stamp of a capture finished now:
/// nanoseconds of `CLOCK_MONOTONIC`,
/// zero where the platform has none.
/// Why:
///   That clock is the host's,
/// one for every process,
/// and never steps back,
/// so a capture made later by another wrapper
///  process gets a larger stamp (`service_captures.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.hrtime.bigint()
/// ```
pub fn capture_stamp() -> u64 {
    #[cfg(unix)]
    {
        let mut now = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `clock_gettime` writes one `timespec` through a valid pointer.
        let read: i32 = unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &raw mut now) };
        if read != 0 {
            return 0;
        }
        let seconds: u64 = u64::try_from(now.tv_sec).unwrap_or(0);
        let nanoseconds: u64 = u64::try_from(now.tv_nsec).unwrap_or(0);
        return seconds
            .saturating_mul(1_000_000_000)
            .saturating_add(nanoseconds)
            .max(1);
    }
    #[cfg(not(unix))]
    {
        return 0;
    }
}

/// What:
///  `Rc<[u8]>` is a shared handle to a byte string nothing may change,
///  as `Rc<String>` would be for text.
/// Why:
///   The bytes a correction replaced and the bytes it made are the pass's own,
///  so a record shares them instead of copying them,
///  and a `Vec<u8>` here would copy every corrected file a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedBytes = Uint8Array; // one array, handed to every reader
/// ```
use std::rc::Rc;
/// How long a wait for a lock lasted.
use std::time::Duration;

tokio::task_local! {
    /// The state of the landing the current task (or the scoped synchronous call) runs.
    pub(crate) static LANDING: LandingState;
}

/// The lock that outlasted a wait,
/// and how long that wait was.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Refused {
    /// Device,
    /// inode and change time of the lock file.
    pub(crate) identity: LockMetadata,
    /// How long the commits that waited for this file waited in all.
    pub(crate) waited: Duration,
}

/// What one landing remembers,
/// each item named for the module that owns its meaning.
pub struct LandingState {
    /// The sentence of the last Git step this landing ended at its ceiling (`service_land_git_steps_and_import_stream.rs`).
    pub(crate) ceiling_step: RefCell<Option<String>>,
    /// The tip a batch built whose own side reference did not keep it,
    /// and why,
    /// so the landing that answers the batch keeps it and tells the person where
    /// (`service_land_git_steps_and_import_stream.rs`,
    /// `keep_what_a_side_reference_write_left`).
    pub(crate) unproven_side_ref_tip: RefCell<Option<(String, String)>>,
    /// Why the write of this batch's own scratch reference was not proven,
    /// for the batch that lands without it
    /// (`service_land_without_its_scratch_reference.rs`).
    pub(crate) without_its_scratch_reference: RefCell<Option<String>>,
    /// The claims this landing placed that could not be read back,
    /// with the marker text each was written from
    /// (`service_index_claim.rs`).
    pub(crate) abandoned_claims: RefCell<Vec<(PathBuf, String)>>,
    /// The lock this landing last gave up on (`service_index_refused_lock.rs`).
    pub(crate) refused_lock: RefCell<Option<Refused>>,
    /// How many locks this landing's holders could not settle (`service_index_ownership.rs`).
    pub(crate) unsettled_locks: Cell<usize>,
    /// How many name comparisons the proofs of this landing made (`service_built_checks.rs`),
    /// counted by controls only.
    #[cfg(test)]
    pub(crate) name_steps: Cell<u64>,
    /// The markers made ahead for the next batches (`service_index_prestage.rs`):
    /// the one the next landing takes and the one after it.
    pub(crate) prestaged_markers: RefCell<Vec<Slot>>,
    /// Whether this landing queues its syncs (`true`) or makes them where it asks (`false`) (`service_durable.rs`).
    pub(crate) deferring_syncs: Cell<bool>,
    /// Whether the index this landing writes is flushed before it is installed.
    pub(crate) index_hardened: Cell<bool>,
    /// The syncs this landing has queued so far.
    pub(crate) queued_syncs: RefCell<Vec<Pending>>,
    /// Every sync this landing made or handed to the background so far,
    /// in the order it asked for them (`service_durable.rs`).
    pub(crate) syncs: RefCell<Vec<SyncFigure>>,
    /// The bytes of each commit this landing already asked Git for,
    /// by commit name,
    /// so one commit read for its objects and again for its reflog row costs one Git start
    /// (`service_object_questions_left_to_git.rs`).
    /// It holds one landing's reads at a time:
    /// the landing begins with `forget_the_commits_read_by_an_earlier_landing`,
    /// because this state belongs to the service's whole loop
    /// (`service_land.rs`,
    /// `land_batch_timed`),
    /// and the readers of that memory stand in `landing/landing_state_carried_by_its_task.rs`,
    /// so this one field is reachable from there.
    pub(crate) commits_read: RefCell<HashMap<String, Vec<u8>>>,
}

impl LandingState {
    /// The state of a landing that has done nothing yet:
    /// nothing remembered,
    /// syncs made where they are asked for,
    /// and the index hardened.
    pub(crate) fn new() -> Self {
        return Self {
            ceiling_step: RefCell::new(None),
            unproven_side_ref_tip: RefCell::new(None),
            without_its_scratch_reference: RefCell::new(None),
            abandoned_claims: RefCell::new(Vec::new()),
            refused_lock: RefCell::new(None),
            unsettled_locks: Cell::new(0),
            #[cfg(test)]
            name_steps: Cell::new(0),
            prestaged_markers: RefCell::new(Vec::new()),
            deferring_syncs: Cell::new(false),
            index_hardened: Cell::new(true),
            queued_syncs: RefCell::new(Vec::new()),
            syncs: RefCell::new(Vec::new()),
            commits_read: RefCell::new(HashMap::new()),
        };
    }
}

/// A state that belongs to no landing:
/// what a read outside a landing is given.
pub(crate) fn state_of_no_landing() -> LandingState {
    return LandingState::new();
}

/// What:
///  Applies `apply` to the state of the landing this code runs in and `arguments`;
/// outside any landing it applies it to a fresh state that is dropped afterwards.
/// Why:
///  A read outside a landing answers the default and a write is not kept:
/// the wrapper's own commands and the service's other threads never began a landing,
/// as a thread that never wrote a thread-local read its initial value.
/// A named function and its arguments,
/// not a closure,
/// because the closure lint asks for that;
/// `LocalKey::try_with` accepts only a callable,
/// so this one function carries the closure
/// (`package/git-policy/cli/doc/closure-lint-suppressions.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// apply(landing.getStore() ?? new LandingState(), arguments)
/// ```
pub fn on_the_landing_state<Arguments, Output>(
    arguments: Arguments,
    apply: fn(&LandingState, Arguments) -> Output,
) -> Output {
    // The arguments wait in an `Option`: whichever of the two paths runs takes them.
    let mut waiting: Option<Arguments> = Some(arguments);
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "`tokio::task::LocalKey::try_with` accepts only a callable taking the value, and it must carry the arguments and the function; see package/git-policy/cli/doc/closure-lint-suppressions.md"
        )
    )]
    let inside: Option<Output> = LANDING
        .try_with(|state| {
            let Some(carried) = waiting.take() else {
                unreachable!("the closure runs once")
            };
            return apply(state, carried);
        })
        .ok();
    return match inside {
        Some(output) => output,
        None => {
            let Some(carried) = waiting.take() else {
                unreachable!("a missed scope never ran the closure")
            };
            apply(&state_of_no_landing(), carried)
        }
    };
}

/// What:
///  The target at invocation,
///  or the expected old target of a landing.
/// Why:
///   An unborn branch has no commit;
///  compare-and-swap then expects the all-zero OID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparationBase = { kind: 'unborn' } | { kind: 'commit'; oid: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Base {
    /// The target names no commit yet.
    Unborn,
    /// The target names this commit.
    Commit(String),
}

/// What:
///  The symbolic `HEAD` target at invocation.
/// Why:
///   A branch switch between preparation and landing fails the commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SymbolicHeadTarget = { kind: 'branch'; ref: string } | { kind: 'detached' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SymbolicHead {
    /// `HEAD` is symbolic to this ref,
    /// by the bytes Git printed for its name.
    Branch(crate::foundation::ref_name::RefName),
    /// `HEAD` is detached.
    Detached,
}

/// What:
///  How the commit selects its content.
/// Why:
///   Explicit-path commits build the tree from the base plus selected paths;
///  index
///       commits use the captured index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TransactionMode = 'explicit-path' | 'index';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransactionMode {
    /// `git commit -- <paths>` with commit-only semantics.
    ExplicitPath,
    /// A commit of the index.
    Index,
}

/// What:
///  The commit kind that decides whether a moved target fails instead of replaying.
/// Why:
///   An amend or a conclusion cannot replay onto a moved branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConclusionKind = 'none' | 'amend' | 'merge' | 'cherry-pick' | 'revert';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Conclusion {
    /// An ordinary commit.
    None,
    /// `--amend`.
    Amend,
    /// The conclusion of a merge.
    Merge,
    /// The conclusion of a cherry-pick.
    CherryPick,
    /// The conclusion of a revert.
    Revert,
}

/// What:
///  The ref storage backend of the real repository.
/// Why:
///   The shadow ref snapshot and the conclusion pseudorefs differ by backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefStorageFormat = 'files' | 'reftable';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefFormat {
    /// Loose refs and `packed-refs`.
    Files,
    /// The reftable backend.
    Reftable,
}

/// What:
///  One policy-added path,
///  or one selected path whose worktree copy receives settled
///       bytes:
///  its mode,
///  the blob before the commit,
///  and the bytes the commit lands.
/// Why:
///   After landing,
///  the worktree copy is replaced only while it still holds the original,
///  and the bytes both sides of that comparison are the correction's own,
///  so the install writes them and reads no object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddedPathRecord = { path: string; gitMode: '100644' | '100755'; originalOid: string; original: Uint8Array; intended: Uint8Array };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddedPath {
    /// Repository-relative path,
    /// the exact bytes Git reported.
    pub path: Vec<u8>,
    /// `100644` or `100755`.
    pub git_mode: String,
    /// Blob at `HEAD`,
    ///  in the real index and in the worktree before the commit.
    pub original_oid: String,
    /// The bytes the worktree copy holds,
    ///  which the correction replaced.
    pub original: Rc<[u8]>,
    /// The bytes the commit lands and the worktree copy receives.
    pub intended: Rc<[u8]>,
}
