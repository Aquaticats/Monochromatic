//! What:
//!  The structural walk that finds every step's `run:` and `shell:` in a workflow or composite action.
//! Why:
//!  A regular expression on `run:` would also hit `defaults.run` and an action input named `run`,
//!  so the walk tracks the key path by indentation and reads a `run:` only where a step's key sits.
//!  Forms it cannot place are refused,
//!  so the rules never pass a step they could not read.
//!  The keys and sequence items that stay open between lines are kept in `workflow_walk_frames`,
//!  which this file asks instead of moving that stack itself.
//!  Anchors and aliases are resolved through `workflow_anchors`,
//!  because GitHub reads them in workflow and action files and refuses a merge key or an alias with no earlier anchor.
//!  Alias handling lives in `workflow_walk_alias_values`,
//!  key-line handling in `workflow_walk_key_lines`,
//!  line stepping in `workflow_walk_line_steps`,
//!  and value extents in `workflow_walk_value_extents`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function walk(text: string): Workflow; // throws WalkError
//! ```

/// Import the anchor table and its constructor.
use crate::workflow_anchors::Anchors;
/// Import the line reader and the first-line parser.
use crate::workflow_lines::read_lines;
/// Import the records the walk returns.
use crate::workflow_model::{
    WalkError,
    Workflow,
};
/// Import the open keys and the state that one walk keeps.
use crate::workflow_walk_frames::Walker;

/// What:
///  Build a refusal at a workflow byte offset.
/// Why:
///  Every unsupported form must name the byte where it starts,
///  so a finding or a test can point at the exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuse(offset: number, message: string): WalkError;
/// ```
pub(crate) fn refuse(
    offset: usize,
    message: &str,
) -> WalkError {
    return WalkError {
        offset,
        message: String::from(message),
    };
}

/// What:
///  Walk a workflow or composite action and collect its steps.
/// Why:
///  One pass over the lines;
///  the result lists every step with its script,
///  its own shell and the default shells above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walk(text: string): Workflow; // throws WalkError
/// ```
pub(crate) fn walk(text: &str) -> Result<Workflow, WalkError> {
    let mut walker: Walker<'_> = Walker {
        lines: read_lines(text)?,
        frames: Vec::new(),
        found: Workflow::default(),
        runs_on: None,
        content_seen: false,
        anchors: Anchors::new(),
    };
    let mut index: usize = 0;
    while index < walker.lines.len() {
        index = walker.step(index)?;
    }
    return Ok(walker.found);
}

/// Structure walk controls stay outside release artifacts.
#[cfg(test)]
#[path = "workflow_walk_tests.rs"]
mod tests;
