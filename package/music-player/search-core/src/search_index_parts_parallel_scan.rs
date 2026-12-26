//! Scanning a snapshot's parts on several threads by candidate work.
//!
//! What:
//! a multi-part query of two characters or more measures each part's chosen candidate count,
//! cuts the ordered candidate work into at most `SCAN_THREADS` consecutive shares,
//! and scans each share on its own thread;
//! a part larger than a thread's share is split at candidate boundaries and small parts are grouped.
//! Why:
//! sharing by the work each thread must look at keeps every part shape as fast as the whole index,
//! while joining shares in library order keeps candidates in the whole index's order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function scanPartsInParallel(parts: Part[], work: number[], terms: string[], joined: string): [Ranked[], number] { /* plan, spawn, join */ }
//! ```

/// Imports the shared pointer that lets threads read immutable parts.
use std::sync::Arc;
/// Imports the thread module whose scope shares a snapshot's parts among workers.
use std::thread;

/// Imports the immutable part type whose storage and library offset a share reads.
use crate::search_index_parts::Part;
/// Imports the thread count and range tiering that scan one part's candidate work without changing matching.
use crate::search_index_query_scan::{
    SCAN_THREADS,
    tier_candidate_range,
};
/// Imports the ranked candidate type that each share returns.
use crate::search_index_rank::Ranked;

/// What:
/// `ScanSlice` is one consecutive range of candidate work inside the part at `part_index`.
/// Why:
/// a thread share is made of whole small parts and slices cut from a large part,
/// so its candidate order stays the library's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScanSlice = { partIndex: number; start: number; end: number };
/// ```
struct ScanSlice {
    /// Index of the part in the snapshot's part list.
    part_index: usize,
    /// First local candidate position of this slice in the part's chosen candidate work.
    start: usize,
    /// Position just past the last local candidate of this slice.
    end: usize,
}

/// What:
/// `plan_scan_shares` cuts the ordered candidate work of every part into at most `SCAN_THREADS` shares
/// of nearly equal candidate count and returns each share's consecutive slices.
/// Why:
/// a search shares work by how many candidates each thread must look at,
/// splitting a part larger than a thread's share and grouping small parts,
/// while the slices stay in library order so joining shares in order keeps the candidate order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planScanShares(work: number[]): ScanSlice[][] {
///   const total = work.reduce((sum, count) => sum + count, 0);
///   const target = Math.max(1, Math.ceil(total / SCAN_THREADS));
///   const shareCount = Math.max(1, Math.ceil(total / target));
///   // Walk parts and cut a share between part candidates whenever it reaches target.
///   return shares;
/// }
/// ```
fn plan_scan_shares(work_per_part: &[usize]) -> Vec<Vec<ScanSlice>> {
    // Sum the measured candidate members of every part in library order.
    let total_work: usize = work_per_part.iter().sum();
    // Aim for at most SCAN_THREADS shares holding nearly equal counts of candidates.
    let share_target: usize = total_work.div_ceil(SCAN_THREADS).max(1);
    let share_count: usize = total_work.div_ceil(share_target).max(1);
    tracing::debug!(
        parts = work_per_part.len(),
        total_work,
        share_target,
        share_count,
        "sharing a snapshot's parts among threads by candidate work"
    );
    // Walk parts and candidate ranges in library order, cutting a share when it reaches its target.
    let mut shares: Vec<Vec<ScanSlice>> = Vec::with_capacity(share_count);
    let mut current_share: Vec<ScanSlice> = Vec::new();
    let mut current_work: usize = 0;
    for (part_index, &part_work) in work_per_part.iter().enumerate() {
        let mut offset: usize = 0;
        while offset < part_work {
            // Close a full share unless this is already the last share, which takes all remaining work.
            let is_last_share: bool = shares.len() + 1 == share_count;
            if !is_last_share && current_work == share_target {
                // Move the full share out and leave an empty share for the work that follows.
                shares.push(std::mem::take(&mut current_share));
                current_work = 0;
            }
            // Take up to the remaining budget, or the rest of the work when this is the last share.
            let remaining_in_share: usize = if shares.len() + 1 == share_count {
                usize::MAX
            } else {
                share_target - current_work
            };
            let take: usize = (part_work - offset).min(remaining_in_share);
            current_share.push(ScanSlice {
                part_index,
                start: offset,
                end: offset + take,
            });
            offset += take;
            current_work += take;
        }
    }
    // Keep the last partial share when it holds any work.
    if !current_share.is_empty() {
        shares.push(current_share);
    }
    return shares;
}

/// What:
/// `scan_share` scans one worker's consecutive slices on the calling thread
/// and shifts each part-local candidate to its library position.
/// Why:
/// each thread reads only shared part references,
/// and extending its candidate list in slice order preserves library order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanShare(parts: Part[], slices: ScanSlice[], terms: string[], joined: string): [Ranked[], number] {
///   const candidates: Ranked[] = [];
///   for (const slice of slices) {
///     const part = parts[slice.partIndex];
///     for (const candidate of tierCandidateRange(part.storage, terms, joined, slice.start, slice.end)) {
///       candidates.push({ ...candidate, id: part.start + candidate.id });
///     }
///   }
///   return [candidates, candidates.length];
/// }
/// ```
fn scan_share(
    parts: &[Arc<Part>],
    slices: &[ScanSlice],
    terms: &[String],
    joined: &str,
) -> (Vec<Ranked>, usize) {
    // Accumulate this share's candidates and match count in slice order.
    let mut candidates: Vec<Ranked> = Vec::new();
    let mut track_total: usize = 0;
    for slice in slices {
        // Tier this slice of the part's chosen candidates and shift them to library positions.
        let part: &Part = &parts[slice.part_index];
        let mut ranked: Vec<Ranked> =
            tier_candidate_range(&part.storage, terms, joined, slice.start, slice.end);
        for candidate in &mut ranked {
            candidate.id = u32::try_from(part.start + candidate.id as usize)
                .expect("a library holds under four billion tracks");
        }
        track_total += ranked.len();
        candidates.extend(ranked);
    }
    return (candidates, track_total);
}

/// What:
/// `pub(crate) fn scan_parts_in_parallel` scans a snapshot's parts in at most `SCAN_THREADS` consecutive shares
/// cut by candidate work and joins their candidates in order.
/// Why:
/// a search over parts uses the whole index's four-thread rule,
/// shares the candidate work evenly instead of cut by part count,
/// and the threads share the snapshot read-only with no lock between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanPartsInParallel(parts: Part[], work: number[], terms: string[], joined: string): [Ranked[], number] {
///   const shares = planScanShares(work);
///   return joinInOrder(shares.map((slices) => spawn(() => scanShare(parts, slices, terms, joined))));
/// }
/// ```
pub(crate) fn scan_parts_in_parallel(
    parts: &[Arc<Part>],
    work_per_part: &[usize],
    terms: &[String],
    joined: &str,
) -> (Vec<Ranked>, usize) {
    // Plan at most SCAN_THREADS consecutive shares of nearly equal candidate work.
    let shares: Vec<Vec<ScanSlice>> = plan_scan_shares(work_per_part);
    // Spawn one scoped thread per share and join their candidates in share order.
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "std::thread::scope takes only a callable bounded by the scope, and the scoped spawn takes only a callable that borrows the snapshot's parts, the share's slices, the terms and the joined text; no named function can carry them and no loop can start the threads"
        )
    )]
    return thread::scope(|scope| {
        let mut workers: Vec<thread::ScopedJoinHandle<'_, (Vec<Ranked>, usize)>> = Vec::new();
        for slices in &shares {
            workers.push(scope.spawn(move || {
                return scan_share(parts, slices, terms, joined);
            }));
        }
        let mut candidates: Vec<Ranked> = Vec::new();
        let mut track_total: usize = 0;
        for worker in workers {
            match worker.join() {
                Ok((share_ranked, share_total)) => {
                    track_total += share_total;
                    candidates.extend(share_ranked);
                }
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        return (candidates, track_total);
    });
}
