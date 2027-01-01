//! What:
//!  Replay the captured fuzz command corpus against the Rust implementation.
//! Why:
//!  Every captured standard output,
//!  error sentence,
//!  evidence file,
//!  cleanup list,
//!  generated Containerfile and invocation array must keep its TypeScript result.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const case of fixture.cliCases) assert.deepEqual(await run(case), case.outcome);
//! ```

use monochromatic_empty_home as _;

#[path = "fuzz_command_capture_tests/fuzz_command_pure_tests.rs"]
mod fuzz_command_pure_tests;
mod fuzz_command_support;

#[path = "fuzz_command_capture_tests/fuzz_command_cli_cases.rs"]
mod fuzz_command_cli_cases;

#[path = "fuzz_command_capture_tests/fuzz_command_binary_cases.rs"]
mod fuzz_command_binary_cases;
