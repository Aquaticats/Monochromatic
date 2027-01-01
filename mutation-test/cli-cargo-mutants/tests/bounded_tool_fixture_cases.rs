//! What:
//!  Replay the committed bounded program fixtures against the Rust runner.
//! Why:
//!  Every captured normal and rejected call from the TypeScript support is a durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const row of fixture.cases) assert.deepEqual(run(row), row.expected);
//! ```

use monochromatic_empty_home as _;

/// Replay of the process-group fixture corpus.
#[path = "bounded_tool_fixture_cases/bounded_tool_process_group.rs"]
mod process_group;
/// Replay of the captured program corpus.
#[path = "bounded_tool_fixture_cases/bounded_tool_run_captured.rs"]
mod run_captured;
/// Replay of the fixture program corpus.
#[path = "bounded_tool_fixture_cases/bounded_tool_run_fixture_program.rs"]
mod run_fixture_program;
/// Replay of the run-program corpus.
#[path = "bounded_tool_fixture_cases/bounded_tool_run_program.rs"]
mod run_program;
/// Shared fixture readers,
/// normalizers and comparisons.
#[path = "bounded_tool_fixture_cases/bounded_tool_support.rs"]
mod support;
