//! What:
//!  The walk that reads every tracked path below a held root on several threads:
//!  contiguous slices of the ordered entries,
//!  one job of the process's blocking pool each,
//!  each with its own cached folder,
//!  and the first refusal in the entries' order.
//! Why:
//!  The capture and the proof both read one entry per tracked path,
//!  and one thread waits for each folder and file read in turn.
//!  Contiguous slices keep neighbouring entries in one slice,
//!  so neighbouring paths share a cached folder the way they do on one thread,
//!  and the answers are joined in slice order,
//!  so the entries and their digests stay in the index's order.
//!  Every job takes a place of the process's bound on blocking jobs,
//!  so two walks side by side stay within the one budget of the process.
//!  A refusal in one slice lets the slices whose entries come after it stop at their next entry,
//!  while a slice with earlier entries finishes them,
//!  so the refusal a person reads is the first refused path in the entries' order,
//!  whichever thread met a refusal first.
//!  A tree with fewer entries than the file-tree jobs' measured break-even starts no thread.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outputs = walkInSlices({ root, items, visitor, workers });
//! ```

use super::add_capture_tree::FoundFacts;
use super::add_capture_tree::PathWalk;
use super::add_capture_tree::examine_one_path;
use super::add_capture_tree::open_walk_root;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::{
    HostResources,
    PARALLEL_BREAK_EVEN_ENTRIES,
    sliced_workers,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_on_the_runtime::run_all_side_by_side_on_the_runtime;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "captureAndProofWalk";

/// What:
///  The most threads one walk takes:
///  the same ceiling the two folder walks of one add use (`add_proof_watching_every_folder.rs`,
///  `worktree_trash_leave_out_walk.rs`).
/// Why:
///  On this project's workstation at a load of 31 to 35 on 30 processors,
///  the folder-watch walk of a checkout of about two million entries took 16.5 to 60.3 s with eight threads
///  and 13.2 to 35.8 s with sixteen,
///  turns taken in one run,
///  so sixteen showed no gain beyond the spread,
///  measured 2026-12-24.
///  These walks read the same metadata through the same folder cache,
///  so they share that ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WALK_MAX_WORKERS = 8;
/// ```
const WALK_MAX_WORKERS: usize = 8;

/// What:
///  How many threads a walk of `entries` entries uses:
///  one below the file-tree jobs' measured break-even,
///  else the host's budget under the walk's ceiling.
/// Why:
///  A short walk pays less than the threads it would start,
///  and the budget keeps the CPUs' margin and a container's quota,
///  with the memory of one slice charged at `SLICE_MEMORY`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workers = entries < PARALLEL_BREAK_EVEN_ENTRIES ? 1 : slicedWorkers(entries, WALK_MAX_WORKERS, host);
/// ```
pub(super) fn walk_workers(
    entries: usize,
    host: &HostResources,
) -> usize {
    if entries < PARALLEL_BREAK_EVEN_ENTRIES {
        return 1;
    }
    return sliced_workers(entries, WALK_MAX_WORKERS, host);
}

/// What:
///  The first refused entry's position in the entries' order,
///  shared by every job of one walk.
/// Why:
///  A job refuses only the entries whose position is before the earliest refusal it knows,
///  so a refusal in a later slice stops every job whose next entry is later still,
///  while an earlier slice finishes its own earlier entries and can find the refusal that belongs first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WalkControl { earliestRefusal = Infinity; noteRefusal(i) { this.earliestRefusal = Math.min(this.earliestRefusal, i); } shouldStop(i) { return i > this.earliestRefusal; } }
/// ```
struct WalkControl {
    /// The earliest refused entry's position,
    /// `usize::MAX` while no job refused one.
    earliest_refusal: AtomicUsize,
}

impl WalkControl {
    /// A control that has seen no refusal yet.
    fn new() -> WalkControl {
        return WalkControl {
            earliest_refusal: AtomicUsize::new(usize::MAX),
        };
    }

    /// Record a refusal at the entry's position,
    /// keeping the earlier position when two are known.
    fn refused_at(
        &self,
        position: usize,
    ) {
        let _previous: usize = self.earliest_refusal.fetch_min(position, Ordering::SeqCst);
    }

    /// Whether a job should stop before reading the entry at `position`.
    fn should_stop(
        &self,
        position: usize,
    ) -> bool {
        return position > self.earliest_refusal.load(Ordering::SeqCst);
    }
}

/// What:
///  One slice's job:
///  the entries from `start` to `end`,
///  with the held root and the shared walker.
/// Why:
///  A blocking job of the process's runtime must own what it reads,
///  so the shared values travel as counted references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SliceJob<V> = { root, walker, items, start, end, control };
/// ```
struct SliceJob<V: PathWalk> {
    /// The root every path is read below.
    root: Arc<std::fs::File>,
    /// The capture or proof walker this walk serves.
    walker: Arc<V>,
    /// Every tracked item of the walk.
    items: Arc<[V::Item]>,
    /// The first entry this job reads.
    start: usize,
    /// One past the last entry this job reads.
    end: usize,
    /// The earliest refusal every job shares.
    control: Arc<WalkControl>,
}

impl<V: PathWalk> Clone for SliceJob<V> {
    /// One more reference to the same slice's shared state.
    fn clone(&self) -> SliceJob<V> {
        return SliceJob {
            root: Arc::clone(&self.root),
            walker: Arc::clone(&self.walker),
            items: Arc::clone(&self.items),
            start: self.start,
            end: self.end,
            control: Arc::clone(&self.control),
        };
    }
}

/// What:
///  What one slice's job answers:
///  its completed output,
///  the first refusal it met,
///  or neither when a later slice's refusal stopped it.
/// Why:
///  The caller joins completed outputs in slice order and picks the refusal with the smallest entry position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SliceOutcome<V> = { output?; refusal? };
/// ```
struct SliceOutcome<V: PathWalk> {
    /// The slice's output once every entry of it was read.
    output: Option<V::Output>,
    /// The entry's position and the refusal it met.
    refusal: Option<(usize, String)>,
}

/// The state one entry's visit receives from the slice loop.
struct SliceVisit<'a, V: PathWalk> {
    /// The shared walker.
    walker: &'a V,
    /// The slice's own state.
    slice: &'a mut V::Slice,
    /// The earliest refusal every job shares.
    control: Option<&'a WalkControl>,
    /// The entry's position in the whole walk.
    position: usize,
    /// The entry being visited.
    item: &'a V::Item,
}

/// Visit one examined path for its slice,
/// unless a refusal in the entries' order stops this entry first.
fn visit_one_entry<V: PathWalk>(
    state: SliceVisit<'_, V>,
    path: &Path,
    found: &FoundFacts,
    parent: Option<&std::fs::File>,
    name: &OsStr,
) -> Option<Result<(), String>> {
    if let Some(limit) = state.control {
        if limit.should_stop(state.position) {
            return None;
        }
    }
    return Some(
        state
            .walker
            .visit(state.slice, state.item, path, found, parent, name),
    );
}

/// What:
///  Read the entries `start` up to `end` on this thread,
///  with one cached folder,
///  and answer the completed output or the refusal.
/// Why:
///  The serial walk is the same loop with no control and one range,
///  so the two ways of reading an entry cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runOneSlice(root, items, walker, start, end, control): SliceOutcome<V>
/// ```
fn run_one_slice<V: PathWalk>(
    root: &std::fs::File,
    items: &[V::Item],
    walker: &V,
    start: usize,
    end: usize,
    control: Option<&WalkControl>,
) -> SliceOutcome<V> {
    // The inner `None` is a folder that is not there, held so its other paths are not opened again.
    let mut cached: Option<(PathBuf, Option<std::fs::File>)> = None;
    let mut slice: V::Slice = walker.new_slice();
    for position in start..end {
        if let Some(limit) = control {
            if limit.should_stop(position) {
                return SliceOutcome {
                    output: None,
                    refusal: None,
                };
            }
        }
        let item: &V::Item = &items[position];
        let state: SliceVisit<'_, V> = SliceVisit {
            walker,
            slice: &mut slice,
            control,
            position,
            item,
        };
        let step: Result<Option<Result<(), String>>, String> = examine_one_path(
            root,
            &mut cached,
            walker.path_of(item),
            state,
            visit_one_entry::<V>,
        );
        match step {
            Err(reason) => {
                if let Some(limit) = control {
                    limit.refused_at(position);
                }
                return SliceOutcome {
                    output: None,
                    refusal: Some((position, reason)),
                };
            }
            Ok(None) => {
                return SliceOutcome {
                    output: None,
                    refusal: None,
                };
            }
            Ok(Some(Ok(()))) => {}
            Ok(Some(Err(reason))) => {
                if let Some(limit) = control {
                    limit.refused_at(position);
                }
                return SliceOutcome {
                    output: None,
                    refusal: Some((position, reason)),
                };
            }
        }
    }
    return SliceOutcome {
        output: Some(walker.finish(slice)),
        refusal: None,
    };
}

/// The job function one slice of a parallel walk runs.
fn run_slice_job<V: PathWalk + 'static>(state: SliceJob<V>) -> SliceOutcome<V> {
    return run_one_slice(
        state.root.as_ref(),
        state.items.as_ref(),
        state.walker.as_ref(),
        state.start,
        state.end,
        Some(state.control.as_ref()),
    );
}

/// What:
///  Walk one item per tracked path below `root_path`,
///  with the worker count the host's budget gives.
/// Why:
///  The capture and the proof name only the walker,
///  and this is the one place that reads the host and chooses the workers.
///
/// # Errors
/// A path is not a plain relative path,
/// a folder on the way cannot be opened without a link,
/// or the caller's visit refused.
pub(super) fn walk_paths_through_visitor<V: PathWalk + 'static>(
    root_path: &Path,
    items: Vec<V::Item>,
    visitor: V,
) -> Result<Vec<V::Output>, String> {
    let host: HostResources = HostResources::read();
    let workers: usize = walk_workers(items.len(), &host);
    return walk_paths_through_visitor_with_workers(root_path, items, visitor, workers);
}

/// What:
///  Walk one item per tracked path below `root_path` on `workers` threads at most,
///  or on the calling thread when there is one worker or no entry.
/// Why:
///  A control states the worker count it wants to compare,
///  and the shipped walk gives it the host's budget.
///
/// # Errors
/// A path is not a plain relative path,
/// a folder on the way cannot be opened without a link,
/// or the caller's visit refused.
pub(super) fn walk_paths_through_visitor_with_workers<V: PathWalk + 'static>(
    root_path: &Path,
    items: Vec<V::Item>,
    visitor: V,
    workers: usize,
) -> Result<Vec<V::Output>, String> {
    let root: std::fs::File = open_walk_root(root_path)?;
    let workers: usize = workers.max(1);
    if items.is_empty() || workers == 1 {
        let outcome: SliceOutcome<V> =
            run_one_slice(&root, items.as_slice(), &visitor, 0, items.len(), None);
        if let Some((_position, reason)) = outcome.refusal {
            return Err(reason);
        }
        let Some(output) = outcome.output else {
            return Err(String::from("the walk stopped without a refusal"));
        };
        return Ok(vec![output]);
    }
    let workers: usize = workers.min(items.len());
    let root_handle: Arc<std::fs::File> = Arc::new(root);
    let items_handle: Arc<[V::Item]> = Arc::from(items);
    let walker_handle: Arc<V> = Arc::new(visitor);
    let control: Arc<WalkControl> = Arc::new(WalkControl::new());
    let slice_length: usize = items_handle.len().div_ceil(workers).max(1);
    let mut jobs: Vec<SliceJob<V>> = Vec::new();
    let mut start: usize = 0;
    while start < items_handle.len() {
        let end: usize = start.saturating_add(slice_length).min(items_handle.len());
        jobs.push(SliceJob {
            root: Arc::clone(&root_handle),
            walker: Arc::clone(&walker_handle),
            items: Arc::clone(&items_handle),
            start,
            end,
            control: Arc::clone(&control),
        });
        start = end;
    }
    let started: Result<Vec<Result<SliceOutcome<V>, BlockingJobError>>, _> =
        run_on_runtime(async move {
            return run_all_side_by_side_on_the_runtime(jobs, run_slice_job::<V>).await;
        });
    let answers: Vec<Result<SliceOutcome<V>, BlockingJobError>> = match started {
        Ok(answers) => answers,
        Err(refusal) => {
            debug(
                TAG,
                format!("the paths are read on one thread, because {refusal}").as_str(),
            );
            let outcome: SliceOutcome<V> = run_one_slice(
                root_handle.as_ref(),
                items_handle.as_ref(),
                walker_handle.as_ref(),
                0,
                items_handle.len(),
                None,
            );
            if let Some((_position, reason)) = outcome.refusal {
                return Err(reason);
            }
            let Some(output) = outcome.output else {
                return Err(String::from("the walk stopped without a refusal"));
            };
            return Ok(vec![output]);
        }
    };
    let mut outcomes: Vec<SliceOutcome<V>> = Vec::new();
    for answer in answers {
        match answer {
            Ok(outcome) => outcomes.push(outcome),
            Err(error) => {
                return Err(format!("a worker of the walk did not finish ({error})"));
            }
        }
    }
    let mut earliest_refusal: Option<(usize, String)> = None;
    for outcome in &outcomes {
        if let Some((position, reason)) = outcome.refusal.as_ref() {
            let earlier: bool = match earliest_refusal.as_ref() {
                None => true,
                Some((best, _earlier_reason)) => position < best,
            };
            if earlier {
                earliest_refusal = Some((*position, reason.clone()));
            }
        }
    }
    if let Some((_position, reason)) = earliest_refusal {
        return Err(reason);
    }
    let mut outputs: Vec<V::Output> = Vec::with_capacity(outcomes.len());
    for outcome in outcomes {
        let Some(output) = outcome.output else {
            return Err(String::from(
                "a worker of the walk stopped without a refusal",
            ));
        };
        outputs.push(output);
    }
    return Ok(outputs);
}
