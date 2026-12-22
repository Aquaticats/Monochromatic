//! What:
//!  The injected environment,
//!  working folder and output sink one fuzz command run shares.
//! Why:
//!  Every child starts with the same isolated environment and directory,
//!  and every progress or warning line reaches one caller-chosen sink.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.env, process.cwd(), console.log and console.warn shared by the runner.
//! ```

/// Import the ordered environment map.
use crate::fuzz_command_environment::FuzzEnvironment;
/// Import the output sink trait.
use crate::fuzz_command_output::FuzzCommandOutput;
/// Import borrowed path type for the working folder.
use std::path::Path;

/// What:
///  `FuzzCommandRuntime` bundles the inputs every runner step needs.
/// Why:
///  Tests inject a disposable folder,
///  a stand-in PATH and a buffer,
///  while production uses the real process environment and streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Runtime = { environment: Environment; workingDirectory: string; output: Output };
/// ```
pub struct FuzzCommandRuntime<'context> {
    /// Environment every child receives.
    pub environment: &'context FuzzEnvironment,
    /// Working folder every child starts in.
    pub working_directory: &'context Path,
    /// Sink for progress lines and warnings.
    pub output: &'context mut dyn FuzzCommandOutput,
}
