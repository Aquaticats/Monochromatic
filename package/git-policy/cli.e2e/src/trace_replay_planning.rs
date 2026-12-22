//! What:
//!  Turns a trace window into replay operations and the seed files they need.
//! Why:
//!  Each commit becomes one operation with repository paths,
//!  staged additions,
//!  explicitly selected paths,
//!  and a first-reference table that names which paths must exist before the window starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // TraceOperation, planTraceOperations
//! ```

/// Import the seeded random source's absence marker for the first-reference model.
/// What:
///     This module needs no random draws;
///     the imported item is only the trace path naming function used for repository paths.
/// Why:
///     Keeping path naming in the window module gives one spelling for every trace path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tracePath } from './trace-replay-fixture';
/// ```
use crate::trace_replay_window::trace_path;
/// Import JavaScript number spelling for operation labels.
/// What:
///     `javascript_number_to_string` formats a float as ECMAScript `String(value)` does.
/// Why:
///     The label template `t${String(index)}` spells the array index like the reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { javascript_number_to_string } from './seeded-random-number-text';
/// ```
use crate::seeded_random_number_text::javascript_number_to_string;
/// Import the committed trace boundary read by this planner.
/// What:
///     `TraceReplayCommitShape` and `TraceReplayShapeChange` are the replay path's typed change records.
/// Why:
///     The planner consumes only the boundary records and stays independent of the miner's document types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommitShape, ShapeChange } from './commit-shape-trace-fixture';
/// ```
use crate::trace_replay_committed_shapes::{
    TraceReplayChangeKind,
    TraceReplayCommitShape,
    TraceReplayShapeChange,
};

/// What:
///  One path change with its repository path attached.
/// Why:
///  Operations carry the repository paths to write and stage while keeping the original shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OperationChange = Readonly<{ path: string; from?: string; shape: ShapeChange }>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct TraceOperationChange {
    /// What:
    ///  Repository path of the changed side.
    /// Why:
    ///  Replay writes content to this path and adds and selects it by name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path: string;
    /// ```
    pub path: String,
    /// What:
    ///  Repository path of a rename source,
    ///  when the change names one.
    /// Why:
    ///  A rename writes its destination and removes this source,
    ///  and the explicit commit selects both paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// from?: string;
    /// ```
    pub from: Option<String>,
    /// What:
    ///  The original trace change.
    /// Why:
    ///  Content synthesis branches on kind,
    ///  binary and size from this record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// shape: ShapeChange;
    /// ```
    pub shape: TraceReplayShapeChange,
}

/// What:
///  One trace commit turned into worker operations.
/// Why:
///  Replay executes each operation as its own explicit-path commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TraceOperation = Readonly<{ label: string; changes: readonly OperationChange[]; adds: readonly string[]; selected: readonly string[] }>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct TraceOperation {
    /// What:
    ///  Unique operation label.
    /// Why:
    ///  Logs,
    ///  attempt labels and content forks name the operation by this label.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// label: string;
    /// ```
    pub label: String,
    /// What:
    ///  Path changes in trace order.
    /// Why:
    ///  Replay applies them in this order so edits see earlier writes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changes: readonly OperationChange[];
    /// ```
    pub changes: Vec<TraceOperationChange>,
    /// What:
    ///  Paths to stage with `git add` before committing.
    /// Why:
    ///  Added and renamed destinations need to exist in the index before the explicit commit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// adds: readonly string[];
    /// ```
    pub adds: Vec<String>,
    /// What:
    ///  Paths the explicit commit selects.
    /// Why:
    ///  The wrapper commits exactly these paths,
    ///  including rename sources and destinations.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// selected: readonly string[];
    /// ```
    pub selected: Vec<String>,
}

/// What:
///  One file that must exist before a replay window starts.
/// Why:
///  Paths first referenced as existing need seeded content so modifications and deletes find them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Seed = Readonly<{ path: string; binary: boolean; size: number }>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct TraceReplaySeed {
    /// What:
    ///  Repository path of the seed file.
    /// Why:
    ///  Replay writes initial bytes at this path before the window begins.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path: string;
    /// ```
    pub path: String,
    /// What:
    ///  Whether the seed holds binary bytes.
    /// Why:
    ///  Binary seeds synthesize NUL-leading bytes rather than canonical text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// binary: boolean;
    /// ```
    pub binary: bool,
    /// What:
    ///  Target byte size recorded by the first reference.
    /// Why:
    ///  Seed synthesis uses this shape size.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// size: number;
    /// ```
    pub size: f64,
}

/// What:
///  Operations and seed files planned from a trace window.
/// Why:
///  The caller writes seeds first and then runs the operations in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TracePlan = Readonly<{ operations: readonly TraceOperation[]; seeds: readonly Seed[] }>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct TraceReplayPlan {
    /// What:
    ///  Planned operations in window order.
    /// Why:
    ///  Replay executes one operation per window commit,
    ///  oldest first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// operations: readonly TraceOperation[];
    /// ```
    pub operations: Vec<TraceOperation>,
    /// What:
    ///  Paths that must exist before the window starts.
    /// Why:
    ///  Replay writes these files before the first operation commits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seeds: readonly Seed[];
    /// ```
    pub seeds: Vec<TraceReplaySeed>,
}

/// What:
///  Whether a path's first reference in window order is an addition or pre-existing.
/// Why:
///  Only existing paths need seed files before replay starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirstReferenceKind = 'add' | 'existing';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FirstReferenceKind {
    /// What:
    ///  The window adds the path,
    ///  or renames another path onto it.
    /// Why:
    ///  An added path needs no seed file before the window.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'add'
    /// ```
    Add,
    /// What:
    ///  The window first sees the path as a pre-existing source or modified path.
    /// Why:
    ///  An existing path gets a seed file so replay finds it at the start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'existing'
    /// ```
    Existing,
}

/// What:
///  First reference information for one path ID in window order.
/// Why:
///  Seeds take their binary flag and size from the change that first referenced the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirstReference = Readonly<{ kind: 'add' | 'existing'; change: ShapeChange }>;
/// ```
#[derive(Clone, Debug, PartialEq)]
struct FirstReference {
    /// What:
    ///  Whether this first reference is an addition or a pre-existing path.
    /// Why:
    ///  Only pre-existing paths become seeds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kind: FirstReferenceKind;
    /// ```
    kind: FirstReferenceKind,
    /// What:
    ///  The change that first referenced the path.
    /// Why:
    ///  Its binary flag and size become the seed's binary flag and size.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// change: ShapeChange;
    /// ```
    change: TraceReplayShapeChange,
}

/// What:
///  A path ID with its first reference,
///  in map insertion order.
/// Why:
///  JavaScript `Map` preserves insertion order,
///  and seed order follows first-reference order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirstReferenceEntry = readonly [number, FirstReference];
/// ```
#[derive(Clone, Debug, PartialEq)]
struct FirstReferenceEntry {
    /// What:
    ///  The anonymous trace path ID used as the map key.
    /// Why:
    ///  Lookups compare this number with the same-value-zero rule JavaScript `Map` uses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// id: number;
    /// ```
    id: f64,
    /// What:
    ///  The first reference recorded for this path.
    /// Why:
    ///  The reference retains the first change's kind,
    ///  binary flag and size.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reference: FirstReference;
    /// ```
    reference: FirstReference,
}

/// What:
///  Compare two path IDs with JavaScript `Map` same-value-zero equality.
/// Why:
///  Zero and negative zero name the same key,
///  and NaN is a key equal to itself,
///  while Rust's float equality alone would treat NaN as different every time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameValueZero(left: number, right: number): boolean {
///   return left === right || (Number.isNaN(left) && Number.isNaN(right));
/// }
/// ```
fn same_value_zero(
    left: f64,
    right: f64,
) -> bool {
    // What: Treat equal numbers, including zero and negative zero, as the same key.
    // Why: JavaScript `Map` uses same-value-zero without distinguishing the zero signs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (left === right) return true;
    // ```
    if left == right {
        // What: Return a match.
        // Why: Equal numbers name the same map key.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }
    // What: Treat two NaN values as the same key.
    // Why: Same-value-zero says NaN equals NaN for map lookups.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number.isNaN(left) && Number.isNaN(right);
    // ```
    return left.is_nan() && right.is_nan();
}

/// What:
///  Find the insertion index of a path ID in the first-reference entries.
/// Why:
///  A linear search preserves JavaScript map insertion order without reordering keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findEntry(entries, id): number {
///   return entries.findIndex(([key]) => sameValueZero(key, id));
/// }
/// ```
fn first_reference_index(
    entries: &[FirstReferenceEntry],
    id: f64,
) -> Option<usize> {
    // What: Scan entries in insertion order looking for the key.
    // Why: JavaScript map lookup is by key regardless of its position,
    //  but seed order later follows insertion order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < entries.length; index += 1) {
    //   if (sameValueZero(entries[index][0], id)) return index;
    // }
    // ```
    for (index, entry) in entries.iter().enumerate() {
        // What: Compare the stored ID with the queried ID.
        // Why: A matching key means the path was already referenced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sameValueZero(entry.id, id)) return index;
        // ```
        if same_value_zero(
            entry.id,
            id,
        ) {
            // What: Return the present insertion index.
            // Why: The caller only asks whether an entry exists,
            //  and this index proves it does.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return index;
            // ```
            return Some(index);
        }
    }
    // What: Return absence when no key matched.
    // Why: A new path must be inserted at the end of the insertion order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return -1;
    // ```
    return None;
}

/// What:
///  Append a path to a list only when it is not already present.
/// Why:
///  JavaScript `new Set(...)` keeps the first occurrence order and drops duplicates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushUnique(list, value): void {
///   if (!list.includes(value)) list.push(value);
/// }
/// ```
pub(crate) fn push_unique_path(
    list: &mut Vec<String>,
    value: &str,
) {
    // What: Check whether the list already holds the exact path text.
    // Why: The selected list is the de-duplicated `Set` of paths in first-seen order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let present = false;
    // for (const item of list) { if (item === value) { present = true; break; } }
    // if (!present) push(list, value);
    // ```
    let mut present: bool = false;
    for item in list.iter() {
        if item.as_str() == value {
            present = true;
            break;
        }
    }
    if !present {
        // What: Append an owned copy of the path.
        // Why: The selected list owns its path strings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // list.push(value);
        // ```
        list.push(value.to_owned());
    }
}

/// What:
///  Return the first-reference kind for a change's own path.
/// Why:
///  Additions and renames introduce their destination,
///  while modifications and deletions reference an existing path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function referenceKindFor(change): FirstReferenceKind {
///   return change.kind === 'add' || change.kind === 'rename' ? 'add' : 'existing';
/// }
/// ```
fn reference_kind_for(change: &TraceReplayShapeChange) -> FirstReferenceKind {
    // What: Match the change kind to the kind its first path reference records.
    // Why: The reference expression names only add and rename as introducing a path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (change.kind) {
    //   case 'add': case 'rename': return 'add';
    //   case 'modify': case 'delete': return 'existing';
    // }
    // ```
    return match change.kind {
        TraceReplayChangeKind::Add => FirstReferenceKind::Add,
        TraceReplayChangeKind::Rename => FirstReferenceKind::Add,
        TraceReplayChangeKind::Modify => FirstReferenceKind::Existing,
        TraceReplayChangeKind::Delete => FirstReferenceKind::Existing,
    };
}

/// What:
///  Record a first reference when the path has none yet.
/// Why:
///  Both rename sources and change paths share one insertion-order table whose first entry wins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordFirst(entries, id, kind, change): void {
///   if (!entries.has(id)) entries.set(id, { kind, change });
/// }
/// ```
fn record_first_reference(
    entries: &mut Vec<FirstReferenceEntry>,
    id: f64,
    kind: FirstReferenceKind,
    change: &TraceReplayShapeChange,
) {
    // What: Check whether the path ID already has a first reference.
    // Why: Later references must not replace the first change's kind,
    //  binary flag or size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (entries.has(id)) return;
    // ```
    let known: bool = first_reference_index(
        entries,
        id,
    )
    .is_some();
    if known {
        // What: Leave the existing first reference in place.
        // Why: The first reference in window order owns the seed data.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What: Append the new entry with the supplied kind and the cloned change.
    // Why: The table keeps the original shape so its binary flag and size are available.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.set(id, { kind, change });
    // ```
    entries.push(FirstReferenceEntry {
        id,
        reference: FirstReference {
            kind,
            change: change.clone(),
        },
    });
}

/// What:
///  Turn a window into operations and the seed files they need.
/// Why:
///  Planning is pure and deterministic:
///  paths,
///  stage lists,
///  commit selections and seed files derive from the window alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function planTraceOperations(window: readonly CommitShape[]): Readonly<{ operations: readonly TraceOperation[]; seeds: readonly Seed[] }>
/// ```
pub fn plan_trace_operations(window: &[TraceReplayCommitShape]) -> TraceReplayPlan {
    // What: Collect first references in window and change order.
    // Why: Seeds follow this insertion order and only the first change per path supplies seed data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstReference = new Map();
    // ```
    let mut first_references: Vec<FirstReferenceEntry> = Vec::new();
    for commit in window {
        for change in &commit.changes {
            // What: Record a rename or other source path as a pre-existing reference when first seen.
            // Why: A source path exists before the window unless an earlier change already referenced it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (change.from !== undefined && !firstReference.has(change.from))
            //   firstReference.set(change.from, { kind: 'existing', change });
            // ```
            if let Some(from_id) = change.from {
                // What: Insert the source path's first reference if absent.
                // Why: The source is treated as existing before the window starts.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // recordFirst(entries, fromId, 'existing', change);
                // ```
                record_first_reference(
                    &mut first_references,
                    from_id,
                    FirstReferenceKind::Existing,
                    change,
                );
            }
            // What: Derive the destination path's first-reference kind from the change kind.
            // Why: Additions and renames introduce a path while modifications and deletions keep one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const kind = change.kind === 'add' || change.kind === 'rename' ? 'add' : 'existing';
            // ```
            let dest_kind: FirstReferenceKind = reference_kind_for(change);
            // What: Insert the destination path's first reference if absent.
            // Why: The first change that names a path decides whether replay seeds it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // recordFirst(entries, change.path, kind, change);
            // ```
            record_first_reference(
                &mut first_references,
                change.path,
                dest_kind,
                change,
            );
        }
    }
    // What: Plan one operation per commit in window order.
    // Why: Replay runs one explicit-path commit for each trace commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const operations = [];
    // ```
    let mut operations: Vec<TraceOperation> = Vec::with_capacity(window.len());
    for (index, commit) in window.iter().enumerate() {
        // What: Map each change to its repository path and optional rename source path.
        // Why: Operations work on `trace/p<id>` paths rather than anonymous IDs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changes = commit.changes.map(change => ({ path: tracePath(change.path), ...(change.from === undefined ? {} : { from: tracePath(change.from) }), shape: change }));
        // ```
        let mut changes: Vec<TraceOperationChange> = Vec::with_capacity(commit.changes.len());
        for change in &commit.changes {
            // What: Name the destination repository path.
            // Why: Content writes and `git add` use this path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const path = tracePath(change.path);
            // ```
            let path: String = trace_path(change.path);
            // What: Name the source repository path when a source ID exists.
            // Why: Renames write and select both source and destination.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const from = change.from === undefined ? undefined : tracePath(change.from);
            // ```
            let from: Option<String> = change.from.map(trace_path);
            // What: Store the operation change with its original shape.
            // Why: Content synthesis needs the shape's kind,
            //  binary and size later.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // changes.push({ path, ...(from === undefined ? {} : { from }), shape: change });
            // ```
            changes.push(TraceOperationChange {
                path,
                from,
                shape: change.clone(),
            });
        }
        // What: Collect the paths to stage as additions and rename destinations.
        // Why: `git add -- <paths>` needs every path created by the commit, in change order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const adds = changes.filter(change => change.shape.kind === 'add' || change.shape.kind === 'rename').map(change => change.path);
        // ```
        let mut adds: Vec<String> = Vec::new();
        for change in &changes {
            // What: Test whether this change creates its destination path.
            // Why: Only added paths and rename destinations need staging.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (change.shape.kind === 'add' || change.shape.kind === 'rename') adds.push(change.path);
            // ```
            let creates_path: bool = match change.shape.kind {
                TraceReplayChangeKind::Add => true,
                TraceReplayChangeKind::Rename => true,
                TraceReplayChangeKind::Modify => false,
                TraceReplayChangeKind::Delete => false,
            };
            if creates_path {
                // What: Keep the created path in change order.
                // Why: The stage command receives all created paths in trace order.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // adds.push(change.path);
                // ```
                adds.push(change.path.clone());
            }
        }
        // What: Collect the explicit commit paths in first-seen order without duplicates.
        // Why: The reference flattens source and destination paths into a `Set`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const selected = [...new Set(changes.flatMap(change => change.from === undefined ? [change.path] : [change.from, change.path]))];
        // ```
        let mut selected: Vec<String> = Vec::new();
        for change in &changes {
            // What: Add the source path before the destination path when a source exists.
            // Why: The flatMap returns `[from, path]` for a present source and `[path]` otherwise.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (change.from !== undefined) pushUnique(selected, change.from);
            // pushUnique(selected, change.path);
            // ```
            if let Some(from_path) = &change.from {
                // What: Add the rename source path to the selected list.
                // Why: The explicit commit must name the source path it removes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // pushUnique(selected, from_path);
                // ```
                push_unique_path(
                    &mut selected,
                    from_path,
                );
            }
            // What: Add the destination path to the selected list.
            // Why: The explicit commit must name the path it writes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pushUnique(selected, change.path);
            // ```
            push_unique_path(
                &mut selected,
                &change.path,
            );
        }
        // What: Spell the operation label as `t` plus the window index.
        // Why: Labels identify operations and fork content generators deterministically.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const label = `t${String(index)}`;
        // ```
        let label: String = format!(
            "t{}",
            javascript_number_to_string(index as f64)
        );
        // What: Assemble and store this commit's operation.
        // Why: The plan returns one operation per window commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // operations.push({ label, changes, adds, selected });
        // ```
        operations.push(TraceOperation {
            label,
            changes,
            adds,
            selected,
        });
    }
    // What: Collect seeds from pre-existing first references only.
    // Why: Added paths are created during the window and need no seed file beforehand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seeds = [...firstReference].filter(([, reference]) => reference.kind === 'existing').map(([id, reference]) => ({ path: tracePath(id), binary: reference.change.binary, size: reference.change.size }));
    // ```
    let mut seeds: Vec<TraceReplaySeed> = Vec::new();
    for entry in &first_references {
        // What: Test whether this first reference names a pre-existing path.
        // Why: Only existing paths get a seed file before the window starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry.reference.kind !== 'existing') continue;
        // ```
        if entry.reference.kind == FirstReferenceKind::Existing {
            // What: Build the seed record from the first reference's path ID and change data.
            // Why: Replay synthesizes initial bytes from the seed's binary flag and size.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // seeds.push({ path: tracePath(id), binary: binary, size: size });
            // ```
            seeds.push(TraceReplaySeed {
                path: trace_path(entry.id),
                binary: entry.reference.change.binary,
                size: entry.reference.change.size,
            });
        }
    }
    // What: Return the finished plan.
    // Why: The caller receives both operations and seeds from one pure call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { operations, seeds };
    // ```
    return TraceReplayPlan {
        operations,
        seeds,
    };
}

/// What:
///  Unit tests for trace operation planning against the captured corpus.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see trace_replay_planning_tests.rs
/// ```
#[cfg(test)]
#[path = "trace_replay_planning_tests.rs"]
mod tests;
