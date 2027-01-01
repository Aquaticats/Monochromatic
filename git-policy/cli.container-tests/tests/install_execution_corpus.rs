//! What:
//!  Replays the committed install execution fixtures and the current
//!  `native-install.unit.test.ts` assertions against the Rust port.
//! Why:
//!  Every captured accepted and rejected install path and pure release helper
//!  is a durable oracle from the TypeScript sources.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const fixture of fixtures) for (const item of fixture.cases) assertReplay(item);
//! ```

use monochromatic_empty_home as _;

/// Shared fixture reading and text normalization.
#[path = "install_execution_cases/install_execution_case_support.rs"]
mod install_execution_case_support;
/// Replay of `install-command.json` against the install binary.
#[path = "install_execution_cases/install_execution_command_cases.rs"]
mod install_execution_command_cases;
/// Pure assertions from the current install unit test.
#[path = "install_execution_cases/install_execution_current_test_cases.rs"]
mod install_execution_current_test_cases;
/// Disposable fixture folders,
/// stand-in symlinks and plain Git setup.
#[path = "install_execution_cases/install_execution_fixture_programs.rs"]
mod install_execution_fixture_programs;
/// One disposable checkout and fake registry stand-ins for an install case.
#[path = "install_execution_cases/install_execution_install_fixture.rs"]
mod install_execution_install_fixture;
/// Post-run state reads of one disposable install fixture.
#[path = "install_execution_cases/install_execution_install_fixture_state.rs"]
mod install_execution_install_fixture_state;
/// Replay of `step-runner.json` against the step runner.
#[path = "install_execution_cases/install_execution_step_runner_cases.rs"]
mod install_execution_step_runner_cases;
