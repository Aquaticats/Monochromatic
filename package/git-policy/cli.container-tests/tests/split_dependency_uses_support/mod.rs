//! What:
//!  Shared fixture materialization and corpus replay helpers for the split
//!  dependency uses tests.
//! Why:
//!  Every reference case reads one committed fixture base into a disposable
//!  folder,
//!  calls the public Rust port and compares its normalized envelope with the
//!  captured TypeScript answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mod split_dependency_uses_support;
//! ```

#[path = "split_dependency_uses_fixture_tree.rs"]
mod split_dependency_uses_fixture_tree;
#[path = "split_dependency_uses_outcome.rs"]
mod split_dependency_uses_outcome;

pub use split_dependency_uses_outcome::run_case;
