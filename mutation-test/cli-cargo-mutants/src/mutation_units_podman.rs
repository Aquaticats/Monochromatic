//! What:
//!  Running Podman without a shell and reporting its captured outcome or exact failure text.
//! Why:
//!  Campaign steps inspect images,
//!  build and start containers through Podman,
//!  and a failed command without allowance must stop the campaign with a clear sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runPodman } from './podman.ts';
//! ```

/// Import the shared `undefined` text helper for an absent first argument.
use crate::mutation_arguments_json_text::optional_text;
/// Import the typed command call and runner seam.
use crate::mutation_units_command::{
    CapturedResult,
    CommandCall,
    CommandRunner,
    SharedCommandRunner,
};
/// Import the failure carrier returned by Podman calls.
use crate::mutation_units_failure::MutationUnitsError;

/// What:
///  Run Podman with the arguments in order and wait for it.
/// Why:
///  Each argument passes as one word without a shell,
///  and a nonzero exit either returns as a result or stops the caller with the exact message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await runCaptured({ program: 'podman', args, capture });
/// if (!allowFailure && result.status !== 0)
///   throw new CargoMutantsToolingError(`Container command failed: ${args[0]} (status ${result.status}, signal ${result.signal === '' ? 'none' : result.signal}). ${result.stderr}`);
/// return result;
/// ```
pub async fn run_podman(
    args: &[String],
    capture: bool,
    allow_failure: bool,
    runner: &mut dyn CommandRunner,
) -> Result<CapturedResult, MutationUnitsError> {
    // What: Build the Podman call with the inherited environment.
    // Why: Podman uses the caller's storage and configuration unless the caller itself changed them.
    let call: CommandCall = CommandCall {
        program: String::from("podman"),
        args: args.to_vec(),
        capture,
        environment: None,
    };
    // What: Await the captured result through the injected runner.
    // Why: Tests replay inert responses while production starts Podman through the shared runner.
    let result: CapturedResult = runner.run(call).await?;
    // What: Decide whether a nonzero exit is an error.
    // Why: Some campaign steps inspect a nonzero status while the caller allows failure.
    if !allow_failure && result.status != 0 {
        // What: Read the first argument as text, or `undefined` when the list is empty.
        // Why: The captured message interpolates args[0] the way TypeScript did.
        let first_argument: &str = optional_text(args.first().map(String::as_str));
        // What: Spell an absent signal as the word none.
        // Why: A normal nonzero exit has an empty signal text.
        let signal_text: &str = if result.signal.is_empty() {
            "none"
        } else {
            result.signal.as_str()
        };
        // What: Build the tooling error with status, signal and captured stderr.
        // Why: The failure sentence must compare byte for byte with the capture.
        return Err(MutationUnitsError::tooling(format!(
            "Container command failed: {first_argument} (status {}, signal {signal_text}). {}",
            result.status, result.stderr
        )));
    }
    // What: Return the captured result unchanged.
    // Why: The caller reads status, signal and streams from it.
    return Ok(result);
}

/// What:
///  Run Podman through the shared command runner.
/// Why:
///  This is the production integration point for actual execution later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runPodman({ args, capture, allowFailure });
/// ```
pub async fn run_podman_with_shared_runner(
    args: &[String],
    capture: bool,
    allow_failure: bool,
) -> Result<CapturedResult, MutationUnitsError> {
    // What: Build the stateless shared command runner.
    // Why: Production Podman calls use the shared program-watching library.
    let mut runner: SharedCommandRunner = SharedCommandRunner;
    // What: Delegate to the injectable Podman entry point.
    // Why: One implementation covers stand-in and production calls.
    return run_podman(args, capture, allow_failure, &mut runner).await;
}
