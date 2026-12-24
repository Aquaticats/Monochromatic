//! Lock rebuilding from the actor's listings and the cache's records.
//!
//! What:
//! slices a unit's lock rebuild so the actor answers lookups between bounded batches,
//! takes each file's size and times from the scan listing,
//! and reads each known file's content ID from the cache instead of opening the music file.
//! Why:
//! the owner's rule of 2026-12-23 forbids opening or statting the library's files one by one to
//! build or renew locks during normal operation,
//! and the actor thread answers every lookup and track start,
//! so one large unit must never hold it for a long stretch.

/// Import the set of paths changed since the last relock began.
/// What:
///     `HashSet<PathBuf>` keeps one entry per path without order.
///     Its siblings are `Vec<PathBuf>`,
/// which keeps duplicates and order,
/// and `BTreeSet<PathBuf>`,
/// which sorts.
/// Why:
///     the actor answers membership tests for changed paths while gathering rows,
///     so a hash set beats a list or sorted tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Set<string> is the direct analogue.
/// ```
use std::collections::HashSet;
/// Import the owned path type used by the slice job and its rows.
/// What:
///     `PathBuf` is an owned filesystem path.
///     Its siblings are `Path`,
/// a borrowed view,
/// and `String`,
/// which cannot hold non-UTF-8 file names.
/// Why:
///     the job owns its path list and row keys past the caller's slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Import shared ownership for the unlock path slice.
use std::sync::Arc;

/// Import the content format and listing row shared with the true-peak crate.
/// What:
///     `ContentFormat` classifies a file name as Opus,
/// FLAC or other,
///     and `PrivacyCacheListed` is one scan listing row.
/// Why:
///     only Opus files need a content ID in their lock,
/// and the scan listing supplies size and times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContentFormat, PrivacyCacheListed } from "truepeak-core";
/// ```
use truepeak_core::{
    ContentFormat,
    PrivacyCacheListed,
};

/// Import the actor state this module extends.
use super::actor::ActorState;

/// The number of rows one relock slice visits before the actor loop checks reads again.
/// What:
///     `const RELOCK_SLICE_ROWS: usize = 256` bounds one slice's rows.
/// Why:
///     two hundred fifty-six hash and cache lookups keep one slice short enough that a lookup waits only briefly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELOCK_SLICE_ROWS = 256;
/// ```
const RELOCK_SLICE_ROWS: usize = 256;

/// The last relocked listing and content of one track.
/// What:
///     `struct RelockedRow` stores the size,
/// times and optional content ID the last successful relock saw.
/// Why:
///     comparing against it tells whether a file's time lock or Opus lock needs rebuilding,
///     without opening or statting the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RelockedRow = { size: number; mtimeNs: bigint; btimeNs: bigint | null; content: bigint | null };
/// ```
pub(super) struct RelockedRow {
    /// File length in bytes used by the time lock.
    pub(super) size: u64,
    /// Modified timestamp in nanoseconds since the Unix epoch.
    pub(super) mtime_ns: i128,
    /// Creation timestamp in nanoseconds,
    /// when the filesystem reports one.
    pub(super) btime_ns: Option<i128>,
    /// Content ID last taken from the cache,
    /// or `None` while the cache did not know the file.
    pub(super) content: Option<u128>,
}

/// One gathered track row waiting for its content lookup or relock.
/// What:
///     `struct RelockRow` pairs a track's path with the listing row the actor already holds.
/// Why:
///     the final relock needs the listing slice and the path only for snapshot keys and logging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RelockRow = { path: string; listed: PrivacyCacheListed };
/// ```
struct RelockRow {
    /// Absolute path of the track on disk.
    path: PathBuf,
    /// Size,
    /// times,
    /// name and relative folder components from the scan.
    listed: PrivacyCacheListed,
}

/// The sliced state of one whole-unit lock rebuild.
/// What:
///     `struct RelockJob` carries the paths to visit,
/// the changed-path snapshot,
/// the gathered rows,
///     and the cursor of each slice phase.
/// Why:
///     holding the partial result on the actor lets each loop turn run one bounded slice and answer reads between slices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RelockJob = { paths: string[]; changed: Set<string>; rows: RelockRow[]; contents: (bigint | null)[]; fresh: boolean[]; wasKnown: boolean[]; gatherNext: number; lookupNext: number; gatherDone: boolean; needsLookup: boolean };
/// ```
pub(super) struct RelockJob {
    /// All paths the caller asked to relock,
    /// in request order.
    paths: Vec<PathBuf>,
    /// Paths that changed or were newly measured since the last relock started.
    changed: HashSet<PathBuf>,
    /// Valid rows gathered so far,
    /// with their current listing.
    rows: Vec<RelockRow>,
    /// Content ID per gathered row,
    /// from the cache lookup or the prior snapshot.
    contents: Vec<Option<u128>>,
    /// Whether each gathered row needs its folder's locks rebuilt.
    fresh: Vec<bool>,
    /// Whether each gathered row already had a relock snapshot before this job.
    was_known: Vec<bool>,
    /// Index of the next path the gather phase reads.
    gather_next: usize,
    /// Index of the next gathered row the lookup phase reads.
    lookup_next: usize,
    /// Whether the gather phase finished and unlock was checked.
    gather_done: bool,
    /// Whether any gathered row still needs a cache lookup for its content.
    needs_lookup: bool,
}

/// Methods that build,
/// compare and update the relock snapshots.
impl RelockedRow {
    /// Report whether this snapshot has the same listing fields as a current listing.
    /// Why:
    ///     a size or time change means the file's time lock members changed and its folder needs new locks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sameListing(other: PrivacyCacheListed): boolean {
    ///   return this.size === other.size && this.mtimeNs === other.mtime_ns && this.btimeNs === other.btime_ns;
    /// }
    /// ```
    fn same_listing(
        &self,
        other: &PrivacyCacheListed,
    ) -> bool {
        // What:     Compare the three metadata fields the lock digests use. Tail expression.
        // Why:      the name and folder never change a member digest when the path is the same.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.size === other.size && this.mtimeNs === other.mtimeNs && this.btimeNs === other.btimeNs;
        // ```
        return self.size == other.size
            && self.mtime_ns == other.mtime_ns
            && self.btime_ns == other.btime_ns;
    }
}

/// The slice job's begin,
/// slice and finish methods.
impl RelockJob {
    /// Build a job that starts at the gather phase with the given changed-path snapshot.
    /// Why:
    ///     taking the changed set when the job starts leaves changes arriving during the job in the actor for the next relock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RelockJob(paths, changed) { this.paths = paths; this.changed = changed; /* empty arrays and zero cursors */ }
    /// ```
    fn new(
        paths: Vec<PathBuf>,
        changed: HashSet<PathBuf>,
    ) -> Self {
        // What:     Construct the job with empty gathered vectors and zero cursors.
        // Why:      both slice phases fill their vectors in bounded steps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { paths, changed, rows: [], contents: [], fresh: [], wasKnown: [], gatherNext: 0, lookupNext: 0, gatherDone: false, needsLookup: false };
        // ```
        return Self {
            paths,
            changed,
            rows: Vec::new(),
            contents: Vec::new(),
            fresh: Vec::new(),
            was_known: Vec::new(),
            gather_next: 0,
            lookup_next: 0,
            gather_done: false,
            needs_lookup: false,
        };
    }

    /// Report whether any gathered row still needs processing.
    /// Why:
    ///     the actor loop asks this before selecting the next slice as idle work.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wantsWork(): boolean { return this.rows.length > 0 || this.paths.length > 0; }
    /// ```
    fn wants_work(&self) -> bool {
        // What:     One unfinished phase means the job still has work. Tail expression.
        // Why:      finished jobs are dropped by the actor instead of kept pending.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.gather_next < this.paths.length || (this.gather_done && this.lookup_next < this.rows.length);
        // ```
        return self.gather_next < self.paths.len()
            || (self.gather_done && self.lookup_next < self.rows.len());
    }
}

/// What:
///     `fn content_of_relocked_row(row: &RelockedRow) -> Option<u128>` reads one relock snapshot's stored content ID.
/// Why:
///     a named function replaces the closure that copied this field per gathered row,
///     so lookup and gather code can share it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const contentOfRelockedRow = (row: RelockedRow): bigint | null => row.content;
/// ```
fn content_of_relocked_row(row: &RelockedRow) -> Option<u128> {
    // What:     Copy the optional content ID out of the snapshot. Tail expression.
    // Why:      The caller compares it with the cache's current content or keeps it for a skipped lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return row.content;
    // ```
    return row.content;
}

/// What:
///     `fn row_content_missing(row: &RelockedRow) -> bool` reports whether a relock snapshot has no content ID yet.
/// Why:
///     a named function replaces the closure that checked this per gathered row,
///     so an Opus row with unknown content still asks the cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowContentMissing = (row: RelockedRow): boolean => row.content === null;
/// ```
fn row_content_missing(row: &RelockedRow) -> bool {
    // What:     Return true when the snapshot stores no content ID. Tail expression.
    // Why:      Only an Opus row with a changed listing or missing content needs a cache lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return row.content === null;
    // ```
    return row.content.is_none();
}

/// What:
///     `fn fresh_row(value: &bool) -> bool` reads one row's freshness flag from the parallel fresh vector.
/// Why:
///     a named function replaces the closure that inspected each freshness flag after gathering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const freshRow = (value: boolean): boolean => value;
/// ```
fn fresh_row(value: &bool) -> bool {
    // What:     Copy the bool out of the borrowed flag. Tail expression.
    // Why:      An unchanged unit with no fresh rows and no lookup does nothing at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return *value;
}

/// What:
///     `fn path_of_row((path, _listed): (PathBuf, PrivacyCacheListed)) -> PathBuf` takes a catalog row apart
///     and keeps its path.
/// Why:
///     A named function serves as the `map` step over every catalog row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathOfRow = ([path]: [string, PrivacyCacheListed]): string => path;
/// ```
fn path_of_row((path, _listed): (PathBuf, PrivacyCacheListed)) -> PathBuf {
    return path;
}

/// What:
///     `fn copied_listing(row: &RelockRow) -> PrivacyCacheListed` clones one gathered row's listing for the final relock.
/// Why:
///     a named function replaces the closure that cloned each listing before the core lock rebuild.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copiedListing = (row: RelockRow): PrivacyCacheListed => ({ ...row.listed });
/// ```
fn copied_listing(row: &RelockRow) -> PrivacyCacheListed {
    // What:     Clone the row's listing. Tail expression.
    // Why:      The core relock call takes its own owned view of every gathered listing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...row.listed };
    // ```
    return row.listed.clone();
}

/// Sliced lock rebuilding over the actor state.
impl ActorState {
    /// Queue one whole-unit lock rebuild from the actor loop.
    /// What:
    ///     `pub(super) fn start_relock_unit(&mut self, paths)` starts a sliced job,
    ///     or queues it behind the job already pending.
    /// Why:
    ///     the actor must answer lookups between slices instead of blocking on one complete rebuild.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startRelockUnit(paths: string[]): void {
    ///   if (paths.length === 0) return;
    ///   if (this.pendingRelock) { this.queuedRelocks.pushBack(paths); return; }
    ///   this.beginRelockJob(paths);
    /// }
    /// ```
    pub(super) fn start_relock_unit(
        &mut self,
        paths: Vec<PathBuf>,
    ) {
        // What:     Ignore an empty path list.
        // Why:      a unit with no tracks has no locks to build.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (paths.length === 0) return;
        // ```
        if paths.is_empty() {
            return;
        }
        // What:     Ignore a request while a folder is being listed.
        // Why:      the catalog holds only a part of the folder then, and the listing asks again when it ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.listingActive) return;
        // ```
        if self.listing_active {
            return;
        }
        // What:     Keep a second request queued while a job is already being sliced.
        // Why:      two sweeps must not overwrite each other's pending relock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pendingRelock) { this.queuedRelocks.pushBack(paths); return; }
        // ```
        if self.pending_relock.is_some() {
            self.queued_relocks.push_back(paths);
            return;
        }
        // What:     Begin the sliced job now. Tail call.
        // Why:      no job is pending, so the actor can start gathering rows on its next idle slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.beginRelockJob(paths);
        // ```
        self.begin_relock_job(paths);
    }

    /// Start one sliced job from `paths`,
    /// taking the changed paths accumulated so far.
    /// Why:
    ///     changed paths belong to the job that consumes them,
    /// while later changes stay in the actor for the next job.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beginRelockJob(paths) { this.pendingRelock = new RelockJob(paths, this.takeChanged()); }
    /// ```
    fn begin_relock_job(
        &mut self,
        paths: Vec<PathBuf>,
    ) {
        // What:     Move every path changed since the last job began into the new job.
        // Why:      a change during this job then belongs to the next job instead of being lost.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changed = this.relockChanged; this.relockChanged = new Set();
        // ```
        let changed: HashSet<PathBuf> = std::mem::take(&mut self.relock_changed);
        // What:     Widen the asked paths to every track of the listed folder.
        // Why:      core writes the folder's locks from exactly these rows, and a sweep asks with a part of them
        //           (the changed files, or all but the track being played), which would replace good locks
        //           with locks for that part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unit = this.unitPaths(paths);
        // ```
        let unit: Vec<PathBuf> = self.unit_paths(paths);
        // What:     Install the new sliced job as the actor's pending relock.
        // Why:      the scheduling function sees it and runs one bounded slice when no read or write waits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingRelock = new RelockJob(paths, changed);
        // ```
        self.pending_relock = Some(RelockJob::new(unit, changed));
    }

    /// What:
    ///     `fn unit_paths(&self, asked: Vec<PathBuf>) -> Vec<PathBuf>` answers every listed path in catalog order,
    ///     followed by the asked paths the catalog does not hold.
    ///     `&self` only reads the actor,
    ///     and `asked` is taken over by this function.
    /// Why:
    ///     The catalog holds the whole folder,
    ///     which the locks are made from.
    ///     A file a watcher found after the listing is only among the asked paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unitPaths(asked: string[]): string[] {
    ///   return [...this.pages.allRows().map(([path]) => path), ...asked.filter((p) => !this.pages.rowOfPath(p))];
    /// }
    /// ```
    fn unit_paths(
        &self,
        asked: Vec<PathBuf>,
    ) -> Vec<PathBuf> {
        // What:     Collect the path of every catalog row. `into_iter().map(..).collect()` is an array `map`.
        // Why:      Only the paths are kept; the gather phase reads each listing again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unit = this.pages.allRows().map(([path]) => path);
        // ```
        let mut unit: Vec<PathBuf> = self
            .pages
            .all_rows()
            .into_iter()
            .map(path_of_row)
            .collect();
        // Add the asked paths without a catalog row. `is_none` is "not found".
        for path in asked {
            if self.pages.row_of_path(&path).is_none() {
                unit.push(path);
            }
        }
        // The last statement hands the list back.
        return unit;
    }

    /// What:
    ///     `pub(super) fn drop_relock_jobs(&mut self)` forgets the pending and queued renewals
    ///     and keeps their changed paths for the next one.
    /// Why:
    ///     A new listing empties the catalog,
    ///     so a job gathered across it would hold a part of a folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dropRelockJobs() { if (this.pendingRelock) addAll(this.relockChanged, this.pendingRelock.changed); this.pendingRelock = null; this.queuedRelocks = []; }
    /// ```
    pub(super) fn drop_relock_jobs(&mut self) {
        // What:     `take()` moves the job out and leaves `None` (nothing) behind; `if let Some(job)` runs only
        //           when there was one.
        // Why:      Changes the dropped job had taken over must reach the next job.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pendingRelock !== null) addAll(this.relockChanged, this.pendingRelock.changed);
        // ```
        if let Some(job) = self.pending_relock.take() {
            self.relock_changed.extend(job.changed);
        }
        self.queued_relocks.clear();
    }

    /// Report whether a relock slice is waiting.
    /// Why:
    ///     the actor loop selects a relock slice only when one is pending,
    ///     and reads and queued writes still run first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// relockWantsWork(): boolean { return this.pendingRelock !== null && this.pendingRelock.wantsWork(); }
    /// ```
    pub(super) fn relock_wants_work(&self) -> bool {
        // What:     Check for a pending job that still has a gather or lookup slice. Tail expression.
        // Why:      the scheduler must stop returning relock slices once the job finished.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.pendingRelock !== null && this.pendingRelock.wantsWork();
        // ```
        return self
            .pending_relock
            .as_ref()
            .is_some_and(RelockJob::wants_work);
    }

    /// Run one bounded slice of the pending lock rebuild.
    /// What:
    ///     `pub(super) fn run_relock_slice(&mut self)` advances the gather phase or one lookup slice,
    ///     and performs the final relock once every row is ready.
    /// Why:
    ///     the actor loop calls this between reads so one large unit never blocks lookups for long.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runRelockSlice(): void { ... }
    /// ```
    pub(super) fn run_relock_slice(&mut self) {
        // What:     Take the pending job out while the actor state is also changed.
        // Why:      Rust cannot lend the actor and a field of it mutably at the same time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const job = this.pendingRelock; this.pendingRelock = null; if (!job) return;
        // ```
        let Some(mut job) = self.pending_relock.take() else {
            return;
        };
        // What:     Run the gather phase until it reaches its cursor or finishes.
        // Why:      gathered rows and snapshots determine whether any cache lookup is needed at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!job.gatherDone) { ... return; }
        // ```
        if !job.gather_done {
            let end: usize = (job.gather_next + RELOCK_SLICE_ROWS).min(job.paths.len());
            while job.gather_next < end {
                // What:     Borrow the next requested path by its cursor.
                // Why:      the loop advances one path per iteration and keeps its index for cursor updates.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const path = job.paths[job.gatherNext];
                // ```
                let path: PathBuf = job.paths[job.gather_next].clone();
                job.gather_next += 1;
                // What:     Find the actor's current listing for this path without statting the file.
                // Why:      the scan or watcher already reported size and times, and the owner forbids another stat for locks.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const listing = this.listingOfPath(path);
                // ```
                let held_listing: Option<PrivacyCacheListed> = match self.pages.listed_of_path(&path) {
                    Some(found) => Some(found.clone()),
                    None => self.refreshed_listings.get(&path).cloned(),
                };
                // What:     Skip a path with no held listing and drop its stale gain.
                // Why:      statting just to renew locks is forbidden, and a vanished path has no lock row.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!listed) { this.forgetGain(path); continue; }
                // ```
                let Some(listed) = held_listing else {
                    self.forget_gain(&path);
                    continue;
                };
                // What:     Read the previous relock snapshot for this path.
                // Why:      a changed listing or a newly known content needs its folder's locks rebuilt.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const previous = this.relockedRows.get(path);
                // ```
                let previous = self.relocked_rows.get(&path);
                // What:     Report whether this path had a relock snapshot before.
                // Why:      a row with no snapshot still needs a cache lookup to learn whether the cache knows it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const wasKnown = previous !== undefined;
                // ```
                let was_known: bool = previous.is_some();
                // What:     Report whether the listing changed since the last relock.
                // Why:      time locks depend on size and times, so a changed listing marks its folder fresh.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const listingChanged = previous !== undefined && !previous.sameListing(listed);
                // ```
                let listing_changed: bool = match previous {
                    Some(row) => !row.same_listing(&listed),
                    None => false,
                };
                // What:     Mark a row fresh when the watcher named it or its listing changed.
                // Why:      core relock rebuilds only folders with fresh rows when a unit is not rebuilt whole.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const forceFresh = job.changed.has(path) || listingChanged;
                // ```
                let force_fresh: bool = job.changed.contains(&path) || listing_changed;
                // What:     Decide whether this row needs a cache lookup for its content ID.
                // Why:      only Opus content enters Opus locks; a row whose known content and listing did not change needs none.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const isOpus = ContentFormat.fromName(listed.name) === ContentFormat.Opus;
                // const needsLookup = !wasKnown || (isOpus && (forceFresh || previous.content === null));
                // ```
                let is_opus: bool = ContentFormat::from_name(&listed.name) == ContentFormat::Opus;
                let row_needs_lookup: bool = !was_known
                    || (is_opus
                        && (force_fresh || previous.is_some_and(row_content_missing)));
                // What:     Keep the previous content ID for a row that skips lookup.
                // Why:      its snapshot keeps that content for the next change comparison.
                //
                // In TS you'd write(pseudocode):
                // ```ts
                // const keptContent = previous?.content ?? null;
                // ```
                let kept_content: Option<u128> = previous.and_then(content_of_relocked_row);
                // What:     Record that any row will need a lookup.
                // Why:      the actor skips lookup entirely when no gathered row needs one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // job.needsLookup = job.needsLookup || rowNeedsLookup;
                // ```
                if row_needs_lookup {
                    job.needs_lookup = true;
                }
                // What:     Append the gathered row and its bookkeeping entries.
                // Why:      the lookup phase and final relock expect parallel vectors.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // job.rows.push({ path, listed }); job.fresh.push(forceFresh); job.wasKnown.push(wasKnown); job.contents.push(rowNeedsLookup ? null : keptContent);
                // ```
                job.rows.push(RelockRow {
                    path,
                    listed,
                });
                job.fresh.push(force_fresh);
                job.was_known.push(was_known);
                job.contents.push(if row_needs_lookup {
                    None
                } else {
                    kept_content
                });
            }
            // What:     Keep the job pending when more paths remain to gather.
            // Why:      the next slice must continue from the saved cursor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (job.gatherNext < job.paths.length) { this.pendingRelock = job; return; }
            // ```
            if job.gather_next < job.paths.len() {
                self.pending_relock = Some(job);
                return;
            }
            job.gather_done = true;
            // What:     Finish at once when every row is unchanged and needs no lookup.
            // Why:      the owner asked that a relock with nothing changed since the last one do nothing at all.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const anyFresh = job.fresh.some(Boolean);
            // if (!job.needsLookup && !anyFresh) { this.startNextQueuedRelock(); return; }
            // ```
            let any_fresh: bool = job.fresh.iter().any(fresh_row);
            if job.rows.is_empty() || (!job.needs_lookup && !any_fresh) {
                self.start_next_queued_relock();
                return;
            }
            // What:     Build the path slice and listing view the unlock fallback may need.
            // Why:      ensure_unlocked keeps these rows for an asynchronous keystore answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const unlockPaths = job.rows.map((r) => r.path);
            // const unlockListed = job.rows.map((r) => r.listed);
            // ```
            let mut unlock_path_vec: Vec<PathBuf> = Vec::with_capacity(job.rows.len());
            let mut unlock_listed: Vec<PrivacyCacheListed> = Vec::with_capacity(job.rows.len());
            for row in &job.rows {
                unlock_path_vec.push(row.path.clone());
                unlock_listed.push(row.listed.clone());
            }
            // What:     Share the owned path slice with the unlock helper.
            // Why:      ensure_unlocked takes an Arc slice so the fallback can keep its own copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const unlockPaths: string[] = unlockPathVec;
            // ```
            let unlock_paths: Arc<[PathBuf]> = Arc::from(unlock_path_vec);
            // What:     Check the store is open, asking the keystore quietly when it is closed.
            // Why:      lock records and cache lookups need the library secret; a closed store answers at once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!this.ensureUnlocked(unlockPaths, unlockListed)) { this.relockChanged = union(...); this.startNextQueuedRelock(); return; }
            // ```
            if !self.ensure_unlocked(&unlock_paths, &unlock_listed) {
                self.relock_changed.extend(job.changed);
                self.start_next_queued_relock();
                return;
            }
            self.pending_relock = Some(job);
            return;
        }
        // What:     Run one lookup slice over gathered rows.
        // Why:      each slice asks the cache for content IDs and yields the actor to queued reads afterwards.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = Math.min(job.lookupNext + RELOCK_SLICE_ROWS, job.rows.length);
        // ```
        let end: usize = (job.lookup_next + RELOCK_SLICE_ROWS).min(job.rows.len());
        let mut slice_listed: Vec<PrivacyCacheListed> = Vec::new();
        let mut slice_clusters: Vec<u64> = Vec::new();
        let mut slice_indices: Vec<usize> = Vec::new();
        while job.lookup_next < end {
            // What:     Read the current lookup index.
            // Why:      the index names parallel entries in rows, contents and fresh.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const index = job.lookupNext;
            // ```
            let index: usize = job.lookup_next;
            // What:     Ask the actor for the row's page cluster.
            // Why:      stat records are clustered by page, and the lookup must derive the same ID.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const cluster = this.clusterForPath(row.path, row.listed);
            // ```
            let row_cluster: Option<u64> = self.cluster_for_path(&job.rows[index].path, &job.rows[index].listed);
            job.lookup_next += 1;
            // What:     Mark a fresh row whose cluster cannot be derived.
            // Why:      a row the cache cannot key still rebuilds its folder's time locks from the listing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (cluster == null) { job.fresh[index] = true; continue; }
            // ```
            let Some(cluster) = row_cluster else {
                job.fresh[index] = true;
                continue;
            };
            slice_listed.push(job.rows[index].listed.clone());
            slice_clusters.push(cluster);
            slice_indices.push(index);
        }
        // What:     Look up the slice's content IDs in the open cache when the slice is not empty.
        // Why:      one cache lookup gives the content IDs of many rows without opening any music file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sliceListed.length > 0) { const found = this.library.lookup(sliceListed, sliceClusters); ... }
        // ```
        if !slice_listed.is_empty() {
            let found = match self.library.as_mut() {
                Some(library) => library.lookup(&slice_listed, &slice_clusters),
                None => {
                    self.relock_changed.extend(job.changed);
                    self.start_next_queued_relock();
                    return;
                }
            };
            match found {
                Ok(tracks) => {
                    for (position, index) in slice_indices.iter().enumerate() {
                        // What:     Take the cached content ID when the cache knows the row.
                        // Why:      a row the cache does not know yet has no content to enter the Opus lock.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const content = tracks[position]?.content ?? null;
                        // ```
                        let content: Option<u128> = match tracks.get(position) {
                            Some(Some(track_row)) => Some(track_row.content),
                            _ => None,
                        };
                        // What:     Read the snapshot's previous content ID.
                        // Why:      a content change after a measurement must mark the Opus lock fresh.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const previousContent = this.relockedRows.get(row.path)?.content ?? null;
                        // ```
                        let previous_content: Option<u128> = self
                            .relocked_rows
                            .get(&job.rows[*index].path)
                            .and_then(content_of_relocked_row);
                        // What:     Mark a row the cache still does not know or whose content changed.
                        // Why:      its folder's Opus lock must follow when its content first arrives or changes.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if ((content === null && !job.wasKnown[index]) || (previousContent !== null && previousContent !== content)) job.fresh[index] = true;
                        // ```
                        if (content.is_none() && !job.was_known[*index])
                            || (previous_content.is_some() && previous_content != content)
                        {
                            job.fresh[*index] = true;
                        }
                        job.contents[*index] = content;
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, rows = slice_indices.len(), "peak cache relock lookup failed");
                    self.relock_changed.extend(job.changed);
                    self.start_next_queued_relock();
                    return;
                }
            }
        }
        // What:     Keep the job pending while lookup rows remain.
        // Why:      the next loop turn runs the next bounded slice and checks reads first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (job.lookupNext < job.rows.length) { this.pendingRelock = job; return; }
        // ```
        if job.lookup_next < job.rows.len() {
            self.pending_relock = Some(job);
            return;
        }
        // What:     Build the final listing view for the whole-unit relock call.
        // Why:      core relock expects one view in the same order as fresh and contents.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = job.rows.map((row) => row.listed);
        // ```
        let listed: Vec<PrivacyCacheListed> = job.rows.iter().map(copied_listing).collect();
        // What:     Rebuild the unit locks from listings, freshness and content IDs.
        // Why:      core builds the records without opening a single music file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = this.library.relock(listed, job.fresh, job.contents);
        // ```
        let outcome = match self.library.as_mut() {
            Some(library) => library.relock(&listed, &job.fresh, &job.contents),
            None => {
                self.relock_changed.extend(job.changed);
                self.start_next_queued_relock();
                return;
            }
        };
        match outcome {
            Ok(written) => {
                tracing::debug!(tracks = listed.len(), written, "rebuilt unit locks");
                // What:     Remember the listing and content each row had when the locks were written.
                // Why:      the next relock compares against this snapshot and skips unchanged rows.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let i = 0; i < job.rows.length; i++) this.relockedRows.set(job.rows[i].path, { ...job.rows[i].listed, content: job.contents[i] });
                // ```
                for (index, row) in job.rows.iter().enumerate() {
                    self.relocked_rows.insert(
                        row.path.clone(),
                        RelockedRow {
                            size: row.listed.size,
                            mtime_ns: row.listed.mtime_ns,
                            btime_ns: row.listed.btime_ns,
                            content: job.contents[index],
                        },
                    );
                }
            }
            Err(error) => {
                tracing::warn!(%error, tracks = listed.len(), "failed to rebuild unit locks");
                self.relock_changed.extend(job.changed);
            }
        }
        self.start_next_queued_relock();
    }

    /// Start the next queued relock request,
    /// or leave the actor idle.
    /// Why:
    ///     a second sweep that arrived during the slice job must still rebuild its unit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startNextQueuedRelock(): void { const next = this.queuedRelocks.shift(); if (next) this.beginRelockJob(next); }
    /// ```
    fn start_next_queued_relock(&mut self) {
        // What:     Take the oldest queued request and begin its sliced job when there is one.
        // Why:      arrival order keeps an older path list from running after a newer one and rebuilding from stale rows;
        //           an empty queue leaves pending_relock as None so the scheduler stops returning slices.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = this.queuedRelocks.popFront(); if (next) this.beginRelockJob(next);
        // ```
        if let Some(next) = self.queued_relocks.pop_front() {
            self.begin_relock_job(next);
        }
    }
}

/// Unit tests for sliced relock request ordering.
#[cfg(test)]
#[path = "actor_relock_tests.rs"]
mod tests;
