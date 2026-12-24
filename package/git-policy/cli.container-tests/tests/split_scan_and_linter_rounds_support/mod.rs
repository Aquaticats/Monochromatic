//! What:
//!  Shared helpers for the split scan and linter reference corpus tests.
//! Why:
//!  Tree materialization,
//!  outcome normalization,
//!  runner replay and index checks stay in focused sibling modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { checkTreeCase } from './support/runner.ts';
//! ```

/// Fixture index integrity checks.
#[path = "checks.rs"]
pub mod checks;
/// Disposable fixture-tree materialization helpers.
#[path = "fixture_tree.rs"]
pub mod fixture_tree;
/// Recording linter runner and round two request replay helpers.
#[path = "linter_replay.rs"]
pub mod linter_replay;
/// Outcome normalization helpers.
#[path = "outcome.rs"]
pub mod outcome;
/// Case replay helpers.
#[path = "runner.rs"]
pub mod runner;
