//! What:
//!  Test-only parsing of fixture trace shapes and planned operations.
//! Why:
//!  Captured trace rows become the typed boundary and plan records tests compare against.
//!  The generic JSON and draw helpers live in the reading module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parseShape, parseCommit, parseWindow, parseTrace, parseOperation, parsePlan
//! ```

/// Import JSON values parsed from the corpus.
/// What:
///     `Value` is the parsed JSON model used to read fixture objects.
/// Why:
///     Fixture rows are JSON objects and arrays read field by field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse values
/// ```
use serde_json::Value;
/// Import the committed boundary records the parsers construct.
/// What:
///     `TraceReplayTrace`,
/// `TraceReplayCommitShape`,
/// `TraceReplayShapeChange`,
///     `TraceReplayChangeKind` and `TraceReplayShapeMode` are the replay path records.
/// Why:
///     Tests convert fixture JSON into the same typed records production functions take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommitShape, CommitShapeTrace, ShapeChange, ShapeChangeKind, ShapeMode } from './commit-shape-trace-fixture';
/// ```
use crate::trace_replay_committed_shapes::{
    TraceReplayChangeKind,
    TraceReplayCommitShape,
    TraceReplayShapeChange,
    TraceReplayShapeMode,
    TraceReplayTrace,
};
/// Import the planning records the operation and plan parsers construct.
/// What:
///     `TraceOperation`,
/// `TraceOperationChange`,
/// `TraceReplayPlan` and `TraceReplaySeed`
///     are the planned operation records in the fixture.
/// Why:
///     Execution tests read carried operation rows from the corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TraceOperation } from './trace-replay-fixture';
/// ```
use crate::trace_replay_planning::{
    TraceOperation,
    TraceOperationChange,
    TraceReplayPlan,
    TraceReplaySeed,
};
/// Import the shared JSON and draw readers.
/// What:
///     `array`,
/// `field`,
/// `flag`,
/// `number` and `text` read fixture values.
/// Why:
///     Every parser reads fields through the shared readers with fixture diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { array, field, flag, number, text } from './trace-replay-fixture-reading';
/// ```
use crate::trace_replay_fixture_reading::{
    array,
    field,
    flag,
    number,
    text,
};


/// What:
///  Parse one fixture shape change into the committed shape record.
/// Why:
///  Content and planning tests build their inputs from the corpus rather than retyped literals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseShape(value: unknown): ShapeChange
/// ```
pub(crate) fn parse_shape(value: &Value) -> TraceReplayShapeChange {
    // What: Map the recorded kind word to its typed change kind.
    // Why: Unknown words are fixture defects rather than silently accepted strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = value.kind as ShapeChangeKind;
    // ```
    let kind: TraceReplayChangeKind = match text(
        value,
        "kind",
    ) {
        "add" => TraceReplayChangeKind::Add,
        "delete" => TraceReplayChangeKind::Delete,
        "modify" => TraceReplayChangeKind::Modify,
        "rename" => TraceReplayChangeKind::Rename,
        other => panic!("unknown shape kind {other}"),
    };
    // What: Map the recorded mode word to its typed tree entry mode.
    // Why: Eligibility and mode checks dispatch on the typed enum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = value.mode as ShapeMode;
    // ```
    let mode: TraceReplayShapeMode = match text(
        value,
        "mode",
    ) {
        "executable" => TraceReplayShapeMode::Executable,
        "file" => TraceReplayShapeMode::File,
        "gitlink" => TraceReplayShapeMode::Gitlink,
        "symlink" => TraceReplayShapeMode::Symlink,
        other => panic!("unknown shape mode {other}"),
    };
    // What: Read the optional rename source path ID.
    // Why: A present source ID changes seed and removal decisions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const from = value.from === undefined ? undefined : value.from;
    // ```
    let from: Option<f64> = value.get("from").map(number);
    // What: Read the numeric and boolean shape fields and return the record.
    // Why: Every later decision reads these exact recorded values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind, path: value.path, from, mode, size: value.size, binary: value.binary, added: value.added, deleted: value.deleted };
    // ```
    return TraceReplayShapeChange {
        kind,
        path: number(field(
            value,
            "path",
        )),
        from,
        mode,
        size: number(field(
            value,
            "size",
        )),
        binary: flag(
            value,
            "binary",
        ),
        added: number(field(
            value,
            "added",
        )),
        deleted: number(field(
            value,
            "deleted",
        )),
    };
}

/// What:
///  Parse one fixture commit shape into the committed commit record.
/// Why:
///  Window inputs and planned operation inputs are arrays of these commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCommit(value: unknown): CommitShape
/// ```
pub(crate) fn parse_commit(value: &Value) -> TraceReplayCommitShape {
    // What: Convert each recorded change in order.
    // Why: Change order drives staging,
    //  selections and first references.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { changes: value.changes.map(parseShape) };
    // ```
    let mut changes: Vec<TraceReplayShapeChange> = Vec::new();
    for change in array(
        value,
        "changes",
    ) {
        // What: Parse and append this change.
        // Why: The commit record owns its change list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // changes.push(parseShape(change));
        // ```
        changes.push(parse_shape(change));
    }
    // What: Return the commit with its parsed changes.
    // Why: Window selection returns clones of these records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { changes };
    // ```
    return TraceReplayCommitShape { changes };
}

/// What:
///  Parse a fixture window array into committed commit records.
/// Why:
///  Planning tests and captured window outputs are commit arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseWindow(values: unknown[]): CommitShape[]
/// ```
pub(crate) fn parse_window(values: &[Value]) -> Vec<TraceReplayCommitShape> {
    // What: Convert each commit in order.
    // Why: The planner preserves this exact order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return values.map(parseCommit);
    // ```
    let mut commits: Vec<TraceReplayCommitShape> = Vec::with_capacity(values.len());
    for value in values {
        // What: Parse and append one commit.
        // Why: The window list needs every recorded commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // commits.push(parseCommit(value));
        // ```
        commits.push(parse_commit(value));
    }
    // What: Return the parsed window.
    // Why: The planner receives the complete ordered list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return commits;
    // ```
    return commits;
}

/// What:
///  Parse one named fixture trace into the committed trace record.
/// Why:
///  Window selection reads the trace's commit list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTrace(value: unknown): CommitShapeTrace
/// ```
pub(crate) fn parse_trace(value: &Value) -> TraceReplayTrace {
    // What: Parse the trace's commits array in order.
    // Why: Window selection filters and slices this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { commits: value.commits.map(parseCommit) };
    // ```
    return TraceReplayTrace {
        commits: parse_window(array(
            value,
            "commits",
        )),
    };
}

/// What:
///  Parse one planned operation from the fixture.
/// Why:
///  Execution tests read operation records the TypeScript planner produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOperation(value: unknown): TraceOperation
/// ```
pub(crate) fn parse_operation(value: &Value) -> TraceOperation {
    // What: Convert each operation change in order.
    // Why: Path decisions inspect changes in trace order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changes = value.changes.map(change => ({ path: change.path, ...(change.from === undefined ? {} : { from: change.from }), shape: change.shape }));
    // ```
    let mut changes: Vec<TraceOperationChange> = Vec::new();
    for change in array(
        value,
        "changes",
    ) {
        // What: Read the optional source repository path.
        // Why: Removed and selected paths include a present rename source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const from = change.from === undefined ? undefined : change.from;
        // ```
        let from: Option<String> = change.get("from").map(|from_value| {
            return from_value
                .as_str()
                .expect("the operation source path is text")
                .to_owned();
        });
        // What: Append the parsed operation change.
        // Why: The path decisions need the change's name and shape kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // changes.push({ path: change.path, ...(from === undefined ? {} : { from }), shape: parseShape(change.shape) });
        // ```
        changes.push(TraceOperationChange {
            path: text(
                change,
                "path",
            )
            .to_owned(),
            from,
            shape: parse_shape(field(
                change,
                "shape",
            )),
        });
    }
    // What: Convert the recorded adds and selected path arrays.
    // Why: The operation record carries both lists in their captured order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const adds = value.adds.map(String);
    // const selected = value.selected.map(String);
    // ```
    let mut adds: Vec<String> = Vec::new();
    for add in array(
        value,
        "adds",
    ) {
        // What: Append this staged path text.
        // Why: `adds` keeps the recorded order and duplicates.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // adds.push(add);
        // ```
        adds.push(add.as_str().expect("an add path is text").to_owned());
    }
    let mut selected: Vec<String> = Vec::new();
    for path in array(
        value,
        "selected",
    ) {
        // What: Append this selected path text.
        // Why: `selected` keeps the recorded order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // selected.push(path);
        // ```
        selected.push(path.as_str().expect("a selected path is text").to_owned());
    }
    // What: Return the operation record with its label.
    // Why: Execution tests inspect every planned operation field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { label: value.label, changes, adds, selected };
    // ```
    return TraceOperation {
        label: text(
            value,
            "label",
        )
        .to_owned(),
        changes,
        adds,
        selected,
    };
}

/// What:
///  Parse a planned operation list and seed list into the plan record.
/// Why:
///  Planning tests compare the complete plan against the captured rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsePlan(value: unknown): TracePlan
/// ```
pub(crate) fn parse_plan(value: &Value) -> TraceReplayPlan {
    // What: Parse operations and seeds in recorded order.
    // Why: Plan equality checks both lists and their field contents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { operations: value.operations.map(parseOperation), seeds: value.seeds.map(parseSeed) };
    // ```
    let mut operations: Vec<TraceOperation> = Vec::new();
    for operation in array(
        value,
        "operations",
    ) {
        // What: Append this planned operation.
        // Why: The plan keeps operations in window order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // operations.push(parseOperation(operation));
        // ```
        operations.push(parse_operation(operation));
    }
    let mut seeds: Vec<TraceReplaySeed> = Vec::new();
    for seed in array(
        value,
        "seeds",
    ) {
        // What: Append this planned seed record.
        // Why: The plan keeps seeds in first-reference order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // seeds.push({ path: seed.path, binary: seed.binary, size: seed.size });
        // ```
        seeds.push(TraceReplaySeed {
            path: text(
                seed,
                "path",
            )
            .to_owned(),
            binary: flag(
                seed,
                "binary",
            ),
            size: number(field(
                seed,
                "size",
            )),
        });
    }
    // What: Return the parsed plan.
    // Why: The planner result is compared by record equality.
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
