//! What:
//!  Re-exports the fixture JSON,
//!  tree and Cargo stand-in helpers used by the snapshot replays.
//! Why:
//!  One small hub keeps the support files under the code line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './fixture-json.ts';
//! export * from './fixture-tree.ts';
//! export * from './fixture-cargo.ts';
//! ```

#[path = "source_snapshot_fixture_json.rs"]
mod source_snapshot_fixture_json;
pub use source_snapshot_fixture_json::*;

#[path = "source_snapshot_fixture_tree.rs"]
mod source_snapshot_fixture_tree;
pub use source_snapshot_fixture_tree::*;

#[path = "source_snapshot_fixture_cargo.rs"]
mod source_snapshot_fixture_cargo;
pub use source_snapshot_fixture_cargo::*;
