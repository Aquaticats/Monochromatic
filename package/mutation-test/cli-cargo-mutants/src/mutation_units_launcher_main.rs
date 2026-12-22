//! What:
//!  Run a launcher main function and turn operator-fixable tooling errors into plain output.
//! Why:
//!  A bad option,
//!  a missing image or a refused launch carries a sentence written for the person at the terminal,
//!  while any other failure is a defect or host fault and propagates unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runLauncherMain } from './launcher-main.ts';
//! ```

/// Import the failure classification the launcher main asks of an error.
use crate::mutation_units_failure::LauncherFailure;
/// Import the future type produced by the main closure.
use std::future::Future;

/// What:
///  Exit status of a launch that a tooling error stopped.
/// Why:
///  A refusal before any unit starts is a failed launch,
///  not a defect exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toolingErrorExitCode = 1;
/// ```
const TOOLING_ERROR_EXIT_CODE: i32 = 1;

/// What:
///  Run a launcher main function and turn tooling refusals into reported text and exit one.
///  `main` is the launch future the caller builds once;
///  `report` receives each tooling message without adding a newline.
/// Why:
///  A `CargoMutantsToolingError` prints only its message,
///  while any unexpected error returns to the caller with its name and message intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await main(); }
/// catch (error) {
///   if (!(error instanceof CargoMutantsToolingError)) throw error;
///   report(error.message);
///   return 1;
/// }
/// ```
pub async fn run_launcher_main<Fut, E>(
    main: Fut,
    report: &mut dyn FnMut(&str),
) -> Result<i32, E>
where
    Fut: Future<Output = Result<i32, E>>,
    E: LauncherFailure,
{
    // What: Await the launch main function's result.
    // Why: A successful launch returns its exit code and a failure is classified below.
    let outcome: Result<i32, E> = main.await;
    // What: Match success against a tooling or unexpected failure.
    // Why: Only tooling messages are printed and turned into exit status one.
    let error: E = match outcome {
        Ok(code) => {
            return Ok(code);
        }
        Err(failure) => failure,
    };
    // What: Copy the optional tooling message out before moving the error.
    // Why: The report callback borrows the text while the unexpected branch returns the error value.
    let tooling_message: Option<String> = error.tooling_message().map(String::from);
    if let Some(message) = tooling_message {
        // What: Print only the tooling error's message.
        // Why: The person receives the actionable sentence without a stack trace.
        report(message.as_str());
        return Ok(TOOLING_ERROR_EXIT_CODE);
    }
    // What: Propagate an unexpected error unchanged.
    // Why: A defect or host failure keeps its own type,
    //  name and message for its caller.
    return Err(error);
}
