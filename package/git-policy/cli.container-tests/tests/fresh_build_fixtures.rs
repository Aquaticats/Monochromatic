//! What:
//!  Replays the committed fresh-build TypeScript oracle against the Rust port.
//! Why:
//!  one test crate holds the shared fixture helpers and every captured pure,
//!  command-line,
//!  task-order and build-step case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('fresh build fixtures', async () => { ... });
//! ```

use monochromatic_empty_home as _;

/// Shared fixture reading and disposable-root helpers.
#[path = "fresh_build_support/mod.rs"]
mod fresh_build_support;

/// Captured profile and workspace cases.
#[path = "fresh_build_cases/fresh_build_profile_workspace_cases.rs"]
mod fresh_build_profile_workspace_cases;

/// Captured CLI rejections and package task declarations.
#[path = "fresh_build_cases/fresh_build_cli_tasks_cases.rs"]
mod fresh_build_cli_tasks_cases;

/// Command success and refusal printing over disposable crates.
#[path = "fresh_build_cases/fresh_build_command_cases.rs"]
mod fresh_build_command_cases;

/// Captured buildFresh step cases over disposable crates and stand-ins.
#[path = "fresh_build_cases/fresh_build_step_cases.rs"]
mod fresh_build_step_cases;
