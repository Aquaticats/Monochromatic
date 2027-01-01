//! What:
//!  A native inert stand-in program for the step 22 CLI caller tests.
//!  It records its program name and arguments in one JSON line and ends with a scripted status.
//! Why:
//!  The CLI caller tests exercise the real binary's argument parsing,
//!  child start,
//!  log folder creation and error output without a guest or shell script.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
//! process.exit(status);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the shared stand-in call recorder and invoked name reader.
use git_policy_cli_container_tests::stand_in_program_calls_and_answers::{
    append_program_call,
    invoked_program_name,
};
/// What:
///  `Path` extracts the program's base name from the started word.
/// Why:
///  A symlink named `node` must record `node` rather than the stand-in path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename } from 'node:path';
/// ```
use std::path::Path;

/// What:
///  `ExitCode` is the status this program reports to its caller.
/// Why:
///  A scripted failure status reaches the driver's error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(status);
/// ```
use std::process::ExitCode;

/// What:
///  The environment variable naming the JSONL call record file.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The test puts the file inside its disposable case folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CALLS_VARIABLE = 'MEASURE_GUEST_ZFS_STEP_22_STAND_IN_CALLS';
/// ```
const CALLS_VARIABLE: &str = "MEASURE_GUEST_ZFS_STEP_22_STAND_IN_CALLS";

/// What:
///  The environment variable giving the status this program exits with.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  A case that feeds a recipe refusal scripts that status without another program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATUS_VARIABLE = 'MEASURE_GUEST_ZFS_STEP_22_STAND_IN_STATUS';
/// ```
const STATUS_VARIABLE: &str = "MEASURE_GUEST_ZFS_STEP_22_STAND_IN_STATUS";

/// What:
///  Append one call record to the configured JSONL file.
/// Why:
///  The CLI caller test compares the exact intended arguments the binary sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.env[CALLS_VARIABLE]) appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
/// ```
fn record_call(
    program: &str,
    argument_words: &[String],
) {
    let Ok(calls_path) = std::env::var(CALLS_VARIABLE) else {
        return;
    };
    let _recorded = append_program_call(Path::new(calls_path.as_str()), program, argument_words);
}

/// What:
///  Record this program's invocation and exit with the scripted status.
/// Why:
///  The binary under test starts this program as `node` or another command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordCall(program, args); process.exit(status);
/// ```
fn main() -> ExitCode {
    // Read the full command line so the started name keeps its symlink name.
    // Why: The test expects the call record to name the program it invoked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv;
    // ```
    let program: String = invoked_program_name();
    let argument_words: Vec<String> = std::env::args().skip(1).collect();
    // Record the call before exiting.
    // Why: The test observes the call even when a scripted failure status follows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // recordCall(program, args);
    // ```
    record_call(program.as_str(), argument_words.as_slice());
    // Read the scripted status, defaulting to zero.
    // Why: A case without a status variable expects success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = Number(process.env[STATUS_VARIABLE] ?? '0');
    // ```
    let status: i32 = match std::env::var(STATUS_VARIABLE) {
        // Parse the configured decimal status.
        // Why: A non-numeric value falls back to zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parsed = Number(text);
        // ```
        Ok(text) => text.parse::<i32>().unwrap_or(0),
        // Zero when no status was configured.
        // Why: A successful stand-in exits zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = 0;
        // ```
        Err(_) => 0,
    };
    // Limit the status to the process's one-byte exit range.
    // Why: `ExitCode` carries a u8 status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(status & 0xff);
    // ```
    let code: u8 = u8::try_from(status & 0xff).unwrap_or(1);
    return ExitCode::from(code);
}
