//! What:
//!  Selects a replayable window of committed trace commits and names trace paths.
//! Why:
//!  Replay starts from a seeded window of consecutive eligible commits,
//!  where eligibility requires at least one change,
//!  no more than the change cap,
//!  and only regular or executable file modes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tracePath, isReplayable, selectTraceWindow
//! ```

/// Import the deterministic source whose one draw chooses the window start.
/// What:
///     `SeededRandom` is the Mulberry32 generator with `integer`,
///     whose validation rejects fractional bounds before advancing state.
/// Why:
///     Window selection consumes exactly one inclusive integer draw when inputs are valid,
///     and the captured corpus checks both the chosen window and the following state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture';
/// ```
use crate::seeded_random::{
    SeededRandom,
    SeededRandomError,
};
/// Import JavaScript number spelling for repository path IDs.
/// What:
///     `javascript_number_to_string` formats a float as ECMAScript `String(value)` does.
/// Why:
///     `tracePath` templates an ID into `trace/p<id>` with the reference's number spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { javascript_number_to_string } from './seeded-random-number-text';
/// ```
use crate::seeded_random_number_text::javascript_number_to_string;
/// Import the committed trace boundary this planner reads.
/// What:
///     `TraceReplayTrace`,
/// `TraceReplayCommitShape` and `TraceReplayShapeMode`
///     are the replay path's typed view of the miner's records.
/// Why:
///     The boundary keeps miner parsing and validation outside this planner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommitShape, CommitShapeTrace } from './commit-shape-trace-fixture';
/// ```
use crate::trace_replay_committed_shapes::{
    TraceReplayCommitShape,
    TraceReplayShapeChange,
    TraceReplayShapeMode,
    TraceReplayTrace,
};
/// Import the shared JavaScript array slice endpoint rules.
/// What:
///     `javascript_slice_bounds` resolves `Array.prototype.slice(start, start + length)` bounds.
/// Why:
///     Captured negative and fractional lengths retain JavaScript slice clamping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { javascript_slice_bounds } from './trace-replay-array-slice';
/// ```
use crate::trace_replay_array_slice::javascript_slice_bounds;

/// What:
///  Repository path for an anonymous trace path ID.
/// Why:
///  Replayed files live under `trace/p<id>`,
///  and JavaScript number spelling reproduces the reference for every numeric ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function tracePath(id: number): string {
///   return `trace/p${String(id)}`;
/// }
/// ```
pub fn trace_path(id: f64) -> String {
    // What: Format the JavaScript number spelling after the `trace/p` prefix.
    // Why: The reference template string uses `String(id)`, including exponent or sign spellings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `trace/p${javascript_number_to_string(id)}`;
    // ```
    return format!(
        "trace/p{}",
        javascript_number_to_string(id)
    );
}

/// What:
///  Tell whether one change's mode is a plain file that replay can write.
/// Why:
///  Gitlinks and symlinks need Git features replay does not synthesize,
///  so only regular files and executable files pass eligibility.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// change.mode === 'file' || change.mode === 'executable'
/// ```
fn is_plain_file_change(change: &TraceReplayShapeChange) -> bool {
    // What: Match the change's typed mode against the four Git tree entry kinds.
    // Why: An exhaustive match keeps every mode explicit, including the two rejected kinds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (change.mode) {
    //   case 'file': case 'executable': return true;
    //   case 'gitlink': case 'symlink': return false;
    // }
    // ```
    let plain: bool = match change.mode {
        TraceReplayShapeMode::File => true,
        TraceReplayShapeMode::Executable => true,
        TraceReplayShapeMode::Gitlink => false,
        TraceReplayShapeMode::Symlink => false,
    };
    // What: Return the mode verdict.
    // Why: The caller ANDs this answer with the change-count rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return plain;
    // ```
    return plain;
}

/// What:
///  Report whether a trace commit can be replayed.
/// Why:
///  Empty,
///  oversized,
///  gitlink and symlink commits are skipped before a seeded window is selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isReplayable({ commit, maxChanges }): boolean {
///   return commit.changes.length > 0 && commit.changes.length <= maxChanges && commit.changes.every(change => change.mode === 'file' || change.mode === 'executable');
/// }
/// ```
fn is_replayable(
    commit: &TraceReplayCommitShape,
    max_changes: f64,
) -> bool {
    // What: Read the commit's change count.
    // Why: Both the non-empty rule and the cap compare this length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = commit.changes.length;
    // ```
    let change_count: usize = commit.changes.len();
    // What: Convert the count to a JavaScript number for the cap comparison.
    // Why: `maxChanges` is a JavaScript number and may be fractional or negative in protocol captures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const countNumber = count;
    // ```
    let count_number: f64 = change_count as f64;
    // What: Reject a commit with no changes or more changes than the cap.
    // Why: The reference requires `length > 0 && length <= maxChanges`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (count === 0 || countNumber > maxChanges) return false;
    // ```
    if change_count == 0 || count_number > max_changes {
        // What: Return not replayable.
        // Why: The commit cannot become an operation under these bounds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What: Visit each change and reject the commit on the first non-plain mode.
    // Why: The reference uses `changes.every(...)` over all changes in diff order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const change of commit.changes) {
    //   if (!(change.mode === 'file' || change.mode === 'executable')) return false;
    // }
    // ```
    for change in &commit.changes {
        // What: Check whether this change has a replayable file mode.
        // Why: A single gitlink or symlink makes the whole commit ineligible.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!isPlain(change)) return false;
        // ```
        if !is_plain_file_change(change) {
            // What: Return not replayable.
            // Why: The commit contains an entry kind replay cannot synthesize.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            return false;
        }
    }
    // What: Return replayable after every rule passed.
    // Why: The commit has a valid change count and only plain files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}

/// What:
///  Select consecutive replayable trace commits from a seeded start.
/// Why:
///  A replay window is a contiguous slice of eligible commits in trace order,
///  and one seeded draw chooses where the slice starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function selectTraceWindow({ trace, random, length, maxChanges }): readonly CommitShape[] {
///   const eligible = trace.commits.filter(commit => isReplayable({ commit, maxChanges }));
///   const start = random.integer({ min: 0, max: Math.max(0, eligible.length - length) });
///   return eligible.slice(start, start + length);
/// }
/// ```
pub fn select_trace_window(
    trace: &TraceReplayTrace,
    random: &mut SeededRandom,
    length: f64,
    max_changes: f64,
) -> Result<Vec<TraceReplayCommitShape>, SeededRandomError> {
    // What: Collect replayable commits in their original trace order.
    // Why: The window is taken from this filtered list, not by commit position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const eligible = trace.commits.filter(commit => isReplayable({ commit, maxChanges }));
    // ```
    let mut eligible: Vec<&TraceReplayCommitShape> = Vec::new();
    for commit in &trace.commits {
        // What: Test this commit against the replayability guard.
        // Why: Only eligible commits can enter the window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isReplayable({ commit, maxChanges })) eligible.push(commit);
        // ```
        if is_replayable(
            commit,
            max_changes,
        ) {
            // What: Keep a borrowed reference to the eligible commit.
            // Why: The slice below copies the chosen commits after drawing its start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // eligible.push(commit);
            // ```
            eligible.push(commit);
        }
    }
    // What: Compute how many start positions leave room for the window.
    // Why: The reference draws from zero through `Math.max(0, eligible.length - length)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remaining = eligible.length - length;
    // ```
    let remaining: f64 = (eligible.len() as f64) - length;
    // What: Pass NaN through and clamp negative remaining room at zero.
    // Why: JavaScript `Math.max(0, NaN)` stays NaN and the integer draw then rejects it;
    //  `f64::max` alone would ignore NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const maxStart = Number.isNaN(remaining) ? Number.NaN : Math.max(0, remaining);
    // ```
    let max_start: f64 = if remaining.is_nan() {
        f64::NAN
    } else {
        remaining.max(0.0)
    };
    // What: Draw the inclusive window start index.
    // Why: This single draw advances the seeded source and rejects fractional bounds first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = random.integer({ min: 0, max: maxStart });
    // ```
    let start_drawn: i64 = random.integer(
        0.0,
        max_start,
    )?;
    // What: Widen the drawn start to a JavaScript number for slice endpoint arithmetic.
    // Why: The reference adds `length` to the start as a double before slicing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = startDrawn;
    // ```
    let start: f64 = start_drawn as f64;
    // What: Resolve the clamped JavaScript slice bounds for the selected window.
    // Why: The reference calls `eligible.slice(start, start + length)`, including negative and fractional lengths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bounds = javascript_slice_bounds(start, start + length, eligible.length);
    // ```
    let end: f64 = start + length;
    let bounds: std::ops::Range<usize> = javascript_slice_bounds(
        start,
        end,
        eligible.len(),
    );
    // What: Clone the commits inside the selected bounds in trace order.
    // Why: The caller owns the window and does not need to borrow the input trace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return eligible.slice(bounds.start, bounds.end).map(commit => commit);
    // ```
    let mut selected: Vec<TraceReplayCommitShape> = Vec::new();
    for index in bounds {
        // What: Clone this eligible commit into the result window.
        // Why: The result owns its commits while preserving trace order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // selected.push(eligible[index]);
        // ```
        selected.push(eligible[index].clone());
    }
    // What: Return the chosen window with its commits oldest first.
    // Why: Operation planning consumes the window in trace order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return selected;
    // ```
    return Ok(selected);
}

/// What:
///  Unit tests for trace path naming and window selection against the captured corpus.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see trace_replay_window_tests.rs
/// ```
#[cfg(test)]
#[path = "trace_replay_window_tests.rs"]
mod tests;
