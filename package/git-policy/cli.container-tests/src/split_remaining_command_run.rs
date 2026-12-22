//! What:
//!  Running the split remaining-rounds command over one repository root and
//!  reporting its printed lines and exit status.
//! Why:
//!  The binary and the fixture tests share one command core,
//!  including the option refusals,
//!  path resolution and the count line.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-read-from-the-tree.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.exitCode = await runGateMain({ main });
//! ```

/// Import the command options and refusals.
use crate::split_remaining_command_arguments::{
    parse_options,
    refuse_positional_words,
};
/// Import the line printer and count helpers.
use crate::split_remaining_command_line::{
    line_of,
    rounds_done,
    summary_line,
};
/// Import the whole round reading.
use crate::split_remaining_command_reading::{
    ROUNDS_IN_THE_ORDER,
    read_every_round_with_runner,
};
/// Import the shared reading context and source refusal.
use crate::split_placement_inputs::ReadingContext;
/// Import round two's shared runner and the runner seam.
use crate::split_scan_and_linter_rounds::{
    LinterRunner,
    SharedLinterRunner,
};
/// Import the gate refusal type.
use crate::gate_verdict_error::NativeGateError;
/// Import the lexical Node-style path resolution.
use crate::source_move_visibility_source_paths::{
    normalize_path,
    resolve_path,
};
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What one command run wrote and the status it earned.
/// Why:
///  The binary writes the captured streams and returns the status,
///  while tests compare the same record without touching process streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: number; stdout: string; stderr: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitRemainingCommandOutcome {
    /// The exit status the command returns.
    pub status: i32,
    /// Everything printed to standard output.
    pub stdout: String,
    /// Everything printed to standard error.
    pub stderr: String,
}

// Turn one refusal into the captured refusal outcome.
fn refusal_outcome(refusal: &NativeGateError) -> SplitRemainingCommandOutcome {
    return SplitRemainingCommandOutcome {
        status: 1,
        stdout: String::new(),
        stderr: format!("{}\n", refusal.message()),
    };
}

/// What:
///  The repository root the command reads when no option names one.
/// Why:
///  The TypeScript command resolves four folders above its own file,
///  which is this crate's package parent three levels up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', '..', '..', '..')
/// ```
pub fn default_repository_root() -> PathBuf {
    // The package folder this crate is built from.
    let package_folder: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The repository root three folders above the package folder.
    return normalize_path(&package_folder.join("..").join("..").join(".."));
}

/// What:
///  Run the command with the shared supervisor as its linter runner.
/// Why:
///  This is the production entry point the binary calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await main();
/// ```
pub fn run_command(
    argv: &[String],
    default_repository: &Path,
    working_directory: &Path,
) -> SplitRemainingCommandOutcome {
    return run_command_with_runner(
        argv,
        default_repository,
        working_directory,
        &SharedLinterRunner,
    );
}

/// What:
///  Run the command with an injected linter runner.
/// Why:
///  Tests replay captured linter responses without starting host programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await main({ lintProgram });
/// ```
pub fn run_command_with_runner(
    argv: &[String],
    default_repository: &Path,
    working_directory: &Path,
    runner: &dyn LinterRunner,
) -> SplitRemainingCommandOutcome {
    // The parsed command line, or the captured refusal.
    let options = match parse_options(argv) {
        Ok(found) => found,
        Err(refusal) => {
            return refusal_outcome(&refusal);
        }
    };
    if !options.positionals.is_empty() {
        return refusal_outcome(&refuse_positional_words());
    }
    // The root text the command line names or the default.
    let requested: String = match &options.repository {
        Some(value) => value.clone(),
        None => default_repository.to_string_lossy().into_owned(),
    };
    // The resolved repository root.
    let root: PathBuf = resolve_path(working_directory, Path::new(requested.as_str()));
    // The context every round reads against.
    let context: ReadingContext = ReadingContext::new(root);
    // The thirteen readings, or a source walk failure.
    let readings = match read_every_round_with_runner(&context, runner) {
        Ok(found) => found,
        Err(error) => {
            return SplitRemainingCommandOutcome {
                status: 1,
                stdout: String::new(),
                stderr: format!("{error}\n"),
            };
        }
    };
    if readings.len() != ROUNDS_IN_THE_ORDER {
        let refusal = NativeGateError::new(format!(
            "split:left read {} rounds where the order holds {}, so no count of them is a count of the order.",
            readings.len(),
            ROUNDS_IN_THE_ORDER
        ));
        return refusal_outcome(&refusal);
    }
    // The printed result lines.
    let mut stdout: String = String::new();
    for reading in &readings {
        stdout.push_str(line_of(reading).as_str());
        stdout.push('\n');
    }
    // How many rounds read done from a reading that read something.
    let done: usize = rounds_done(readings.as_slice());
    stdout.push_str(summary_line(done).as_str());
    stdout.push('\n');
    return SplitRemainingCommandOutcome {
        status: if done == ROUNDS_IN_THE_ORDER { 0 } else { 1 },
        stdout,
        stderr: String::new(),
    };
}
