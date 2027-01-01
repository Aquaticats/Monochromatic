//! What:
//!  The latency program CLI that measures the wrapper's added Git latency.
//! Why:
//!  This is the Rust entry point replacing `package/git-policy/cli/bin/native-perf.ts`,
//!  keeping its flags,
//!  report artifact and verdict behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { values } = parseArgs({ options: { ... } }); ... assertPerfVerdict({ failures, violations });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  `Parser` turns command-line arguments into the validated command struct.
/// Why:
///  the accepted port plan parses the flags with clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// What:
///  `serialize_document` writes the report JSON text with two-space indentation.
/// Why:
///  `--output` receives that exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${JSON.stringify(document, undefined, 2)}\n`
/// ```
use git_policy_cli_bench::measure_git_document::serialize_document;
/// What:
///  `SystemClock` reads production monotonic nanoseconds.
/// Why:
///  real samples measure elapsed time without an external clock library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.hrtime.bigint();
/// ```
use git_policy_cli_bench::measure_git_git::SystemClock;
/// What:
///  `MeasureGitCommand` and `validate_command` parse and validate the flags.
/// Why:
///  invalid input produces the captured rejection messages before measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { values } = parseArgs({ options: { ... } });
/// ```
use git_policy_cli_bench::measure_git_options::{
    MeasureGitCommand,
    validate_command,
};
/// What:
///  `measure_program` runs fixtures,
///  services,
///  scenarios,
///  evidence and cleanup.
/// Why:
///  the entry point stays thin and the run logic is tested with fixed inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const evidence = await measureAll();
/// ```
use git_policy_cli_bench::measure_git_program::measure_program;
/// What:
///  `RandomSource` and `SystemRandom` supply the commit edit line decimals.
/// Why:
///  production edit lines receive fresh random text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.random();
/// ```
use git_policy_cli_bench::measure_git_sample_edits::{
    RandomSource,
    SystemRandom,
};
/// What:
///  `iso_timestamp_now` formats the document date as UTC ISO 8601.
/// Why:
///  the report records when the run produced its document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date().toISOString();
/// ```
use git_policy_cli_bench::measure_git_timestamp::iso_timestamp_now;
/// What:
///  `PathBuf` owns the optional output path kept across the run.
/// Why:
///  the binary writes the document after the program cleaned its scratch tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// values.output
/// ```
use std::path::PathBuf;
/// What:
///  `Arc` shares the production random source with the edits record.
/// Why:
///  the sample edits record owns a shareable trait object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Math.random is process-wide.
/// ```
use std::sync::Arc;

/// What:
///  Parse the flags,
///  run the measurement and emit its report and exit status.
/// Why:
///  one async entry point starts the runtime the program awaits on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level await of native-perf.ts
/// ```
#[tokio::main]
async fn main() {
    // What: Exit with the code the run chose.
    // Why:  `std::process::exit` sets the process status the reference throws give Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exitCode = code;
    // ```
    let status: i32 = run().await;
    std::process::exit(status);
}

/// What:
///  Run the complete CLI path and return its process exit status.
/// Why:
///  every error prints its message on standard error and returns status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
async fn run() -> i32 {
    // What: Parse the command line into the raw clap struct.
    // Why:  clap handles option syntax and missing values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { values } = parseArgs({ options: { ... } });
    // ```
    let command: MeasureGitCommand = MeasureGitCommand::parse();
    // What: Validate the parsed flags and resolve their paths.
    // Why:  validation errors print the captured reference sentences.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (values.binary === undefined) throw new Error(...);
    // ```
    let options = match validate_command(command) {
        Ok(validated) => validated,
        Err(error) => {
            // What: Print the validation failure on standard error.
            // Why:  the rejected process reports its reason and exits nonzero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            eprintln!("Error: {error}");
            return 1;
        }
    };
    // What: Keep the output path before the options move into the run.
    // Why:  the document is written after the run returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // values.output
    // ```
    let output_path: Option<PathBuf> = options.output.clone();
    // What: Build the production clock and random source.
    // Why:  the run needs measured time and fresh edit text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // production clocks and Math.random
    // ```
    let clock: SystemClock = SystemClock;
    let random: Arc<dyn RandomSource + Send + Sync> = Arc::new(SystemRandom);
    // What: Format the current UTC timestamp once for the document.
    // Why:  the report's date field records this run's time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // date: new Date().toISOString()
    // ```
    let timestamp: String = iso_timestamp_now();
    // What: Run the complete measurement and cleanup.
    // Why:  the output contains the document, report lines and verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidence = await measureAll();
    // ```
    let output = match measure_program(options, &clock, random, timestamp, "ssh-keygen").await {
        Ok(finished) => finished,
        Err(error) => {
            // What: Print the run failure on standard error.
            // Why:  a failed run reports its first error and exits nonzero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            eprintln!("Error: {error}");
            return 1;
        }
    };
    if let Some(path) = output_path.as_ref() {
        // What: Serialize the report document text.
        // Why:  `--output` writes pretty JSON followed by one newline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = `${JSON.stringify(document, undefined, 2)}\n`;
        // ```
        let text: String = match serialize_document(&output.document) {
            Ok(serialized) => serialized,
            Err(error) => {
                // What: Print a document serialization failure.
                // Why:  the run's artifact could not be formed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw error;
                // ```
                eprintln!("Error: {error}");
                return 1;
            }
        };
        // What: Write the report text to the requested path.
        // Why:  the artifact is written before printed lines and the verdict error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeFile(values.output, text);
        // ```
        if let Err(error) = std::fs::write(path, text) {
            // What: Print the file write failure.
            // Why:  a missing or unwritable report path fails the run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            eprintln!("Error: {error}");
            return 1;
        }
    }
    for line in output.report_lines {
        // What: Print one scenario report line to standard output.
        // Why:  the printed lines are the run's evidence before its verdict.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log(reportLine(entry));
        // ```
        println!("{line}");
    }
    return match output.verdict {
        Ok(()) => 0,
        Err(error) => {
            // What: Print the verdict failure on standard error.
            // Why:  a failed sample or exceeded bound exits nonzero with its reason.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            eprintln!("Error: {error}");
            1
        }
    };
}
