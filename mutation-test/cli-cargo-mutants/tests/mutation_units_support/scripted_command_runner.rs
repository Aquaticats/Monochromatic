//! What:
//!  An inert command runner that records calls and replays captured results.
//! Why:
//!  Tests exercise argument and message logic without starting host programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const runner = { calls: [], run: async (call) => responses.shift() };
//! ```

/// Import the boxed future type of the runner seam.
use std::future::Future;
/// Import the pinned box used by the object-safe future return.
use std::pin::Pin;

/// Import the captured result and command call records.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::{
    CapturedResult,
    CommandCall,
    CommandRunner,
};
/// Import the failure carrier.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError;

/// What:
///  A command runner that records each call and returns scripted responses in order.
/// Why:
///  Captured rows replay through an inert stand-in rather than a real program.
pub struct ScriptedCommandRunner {
    /// Calls received in order.
    pub calls: Vec<CommandCall>,
    /// Responses returned in order.
    pub responses: Vec<CapturedResult>,
    /// Optional configured program-start failure.
    pub start_failure: Option<String>,
}

/// What:
///  Record one call and answer the next scripted response.
/// Why:
///  Tests assert the exact program,
///  arguments,
///  capture flag and environment.
impl CommandRunner for ScriptedCommandRunner {
    fn run<'call>(
        &'call mut self,
        call: CommandCall,
    ) -> Pin<Box<dyn Future<Output = Result<CapturedResult, MutationUnitsError>> + Send + 'call>>
    {
        return Box::pin(async move {
            // What: Record the call before answering.
            // Why: Call assertions inspect this list after the function returns.
            self.calls.push(call);
            // What: Check for a configured start failure.
            // Why: This tests unexpected-error propagation without a missing program.
            if let Some(program) = self.start_failure.clone() {
                return Err(MutationUnitsError::unexpected(
                    "Error",
                    format!("starting {program}: scripted start failure"),
                ));
            }
            // What: Pop the next scripted response.
            // Why: Captured outcomes replay in call order.
            if self.responses.is_empty() {
                return Err(MutationUnitsError::unexpected(
                    "Error",
                    "scripted runner had no response",
                ));
            }
            return Ok(self.responses.remove(0));
        });
    }
}
