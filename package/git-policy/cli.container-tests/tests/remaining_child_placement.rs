//! What:
//!  Tests for the remaining child placement and folder allow-list cases of the crate split.
//! Why:
//!  The ported placement reading and round nine must keep the behavior the
//!  TypeScript unit cases assert for a folder index child,
//!  a sidecar,
//!  a `#[path]` child and the four deleted dead-link allow-list lines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-a-path-declared-child-module.unit.test.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-read-from-the-tree.unit.test.ts
//! ```

use monochromatic_empty_home as _;

/// Shared fixture,
/// capture and case modules.
#[path = "remaining_child_placement_support/mod.rs"]
mod support;
