//! What:
//! Deletion of claimed folders in the order they were set aside,
//! by several workers,
//! and the stop at the run's deadline that leaves unstarted claims in the trash for the next run.
//! Why:
//! The claim into the trash is fast and takes the locks;
//! deleting a claimed tree is the slow part and runs in a background job after the locks are released,
//! while the other steps of the run go on.
//! A run that reaches its deadline stops starting new deletions:
//! the claims it did not start stay in the trash,
//! are not counted as removed,
//! and the next run finishes them first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ClaimDeleter = (path: string, identity: ClaimIdentity) => Deleted
//! export function deleteOrdered(items: OrderedItem[], deleter: ClaimDeleter, deadline: Deadline): DeletionResult[]
//! ```
/// Imports the run's deadline.
use crate::lean_identity::Deadline;
/// Imports the identity a trash entry's name records and the identity of a claim.
use crate::lean_removal::ClaimIdentity;
/// Imports the deletion,
/// its byte count and its refusals.
use crate::lean_removal::{
    Deleted,
    Refusal,
    allocated_bytes_of,
    delete_claimed,
};
/// Imports the path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the shared counter and result lock for the worker threads.
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicUsize,
        Ordering,
    },
};

/// What:
/// The upper bound on deletion workers.
/// Why:
/// The brief asks for several workers.
/// The measured 10,000-folder run used eight workers and finished its judgment and set-aside under a minute.
const WORKER_LIMIT: usize = 8;

/// What:
/// The deletion a worker runs for one claimed path.
/// Why:
/// It is a seam tests use to pause or fail one folder,
/// and production uses the identity-checked walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type ClaimDeleter = (path: string, identity: ClaimIdentity) => Deleted
/// ```
pub type ClaimDeleter = Arc<dyn Fn(&Path, ClaimIdentity) -> Result<Deleted, Refusal> + Send + Sync>;

/// What:
/// `pub fn default_claim_deleter() -> ClaimDeleter` is the identity-checked deletion of one claimed folder.
/// Why:
/// Every production worker uses the one removal primitive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const defaultClaimDeleter = (): ClaimDeleter => (path, identity) => deleteClaimed(path, identity, allocatedBytesOf)
/// ```
pub fn default_claim_deleter() -> ClaimDeleter {
    return Arc::new(|path, identity| {
        return delete_claimed(path, identity, allocated_bytes_of);
    });
}

/// One path in the ordered deletion queue and the identity judged for it.
#[derive(Clone, Debug)]
pub struct OrderedItem {
    /// Where the claimed entry is now.
    pub path: PathBuf,
    /// The identity recorded at the claim.
    pub identity: ClaimIdentity,
}

/// What deleting one ordered item did.
#[derive(Clone, Debug)]
pub enum DeletionResult {
    /// The whole claim was deleted.
    Removed {
        /// What was deleted.
        deleted: Deleted,
    },
    /// Part of the claim was deleted and part stayed.
    PartlyRemoved {
        /// What was deleted and what stayed.
        deleted: Deleted,
    },
    /// Another owner had removed the claimed entry.
    Gone,
    /// The deletion was refused and nothing more was learned.
    Refused {
        /// The refusal text.
        reason: String,
    },
    /// The deadline passed before this worker started the deletion.
    NotStarted,
}

/// What:
/// `fn worker_count(items: usize) -> usize` is how many deletion workers this batch gets.
/// Why:
/// A worker count of one for one entry avoids a thread for nothing,
/// and several workers are used when there are at least two entries and the machine allows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workerCount = (items: number): number => Math.min(items, Math.max(2, Math.min(8, availableParallelism())))
/// ```
pub(super) fn worker_count(items: usize) -> usize {
    if items <= 1 {
        return items.max(1);
    }
    let available: usize = std::thread::available_parallelism().map_or(2, |count| {
        return count.get();
    });
    return available.clamp(2, WORKER_LIMIT).min(items);
}

/// What:
/// `fn in_parallel<T, F>(count: usize, work: F) -> Vec<(usize, T)>` runs `work` for every index on several threads,
/// and answers each `(index, result)` in index order.
/// Why:
/// One worker pool serves deletion of the claims of this pass and of claims left in the trash by an earlier pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inParallel<T>(count: number, work: (index: number) => T): [number, T][] { const next = new AtomicUsize(0); const results = []; await Promise.all(Array.from({ length: workerCount(count) }, async () => { for (;;) { const i = next.fetchAdd(1); if (i >= count) break; results.push([i, work(i)]); } })); return results.sort((a, b) => a[0] - b[0]); }
/// ```
fn in_parallel<T, F>(
    count: usize,
    work: F,
) -> Vec<(usize, T)>
where
    T: Send,
    F: Fn(usize) -> T + Sync,
{
    if count == 0 {
        return Vec::new();
    }
    let next: AtomicUsize = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, T)>> = Mutex::new(Vec::with_capacity(count));
    let workers: usize = worker_count(count);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            let work_ref = &work;
            let next_ref = &next;
            let results_ref = &results;
            scope.spawn(move || {
                loop {
                    let index: usize = next_ref.fetch_add(1, Ordering::Relaxed);
                    if index >= count {
                        break;
                    }
                    let produced: T = work_ref(index);
                    results_ref
                        .lock()
                        .expect("deletion result lock is not poisoned")
                        .push((index, produced));
                }
            });
        }
    });
    let mut ordered: Vec<(usize, T)> = results
        .into_inner()
        .expect("deletion result lock is not poisoned");
    ordered.sort_by_key(|(index, _)| return *index);
    return ordered;
}

/// What:
/// `pub fn delete_ordered(items: &[OrderedItem], deleter: &ClaimDeleter, deadline: &Deadline) -> Vec<DeletionResult>`
/// starts deleting in the order the items were set aside,
/// with several workers,
/// and does not start an item after the deadline passed.
/// Why:
/// Room is counted only once a deletion has run,
/// so the coordinator starts older claims before younger ones and reads the room anew after each deletion.
/// An item whose deletion did not start answers `NotStarted` and stays in the trash for the next run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function deleteOrdered(items, deleter, deadline) { const results = new Array(items.length); const next = new AtomicUsize(0); await Promise.all(Array.from({length: workerCount(items.length)}, async () => { for (;;) { const i = next.fetchAdd(1); if (i >= items.length) break; results[i] = deadline.passed() ? notStarted : deleter(items[i].path, items[i].identity); } })); return results; }
/// ```
pub fn delete_ordered(
    items: &[OrderedItem],
    deleter: &ClaimDeleter,
    deadline: &Deadline,
) -> Vec<DeletionResult> {
    let completed: Vec<(usize, DeletionResult)> = in_parallel(items.len(), |index| {
        if deadline.passed() {
            return DeletionResult::NotStarted;
        }
        let item: &OrderedItem = &items[index];
        return match deleter(&item.path, item.identity) {
            Ok(deleted) => DeletionResult::Removed {
                deleted,
            },
            Err(Refusal::Gone(_)) => DeletionResult::Gone,
            Err(Refusal::PartlyRemoved {
                deleted,
                ..
            }) => DeletionResult::PartlyRemoved {
                deleted,
            },
            Err(refusal) => DeletionResult::Refused {
                reason: refusal.to_string(),
            },
        };
    });
    let mut results: Vec<DeletionResult> = Vec::with_capacity(items.len());
    results.resize(items.len(), DeletionResult::NotStarted);
    for (index, result) in completed {
        results[index] = result;
    }
    return results;
}
