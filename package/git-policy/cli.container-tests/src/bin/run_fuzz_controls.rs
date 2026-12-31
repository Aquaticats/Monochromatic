//! What:
//!  Run the planted controls over a fresh disposable copy of the repository inputs.
//! Why:
//!  This is the Rust executable equivalent of `package/git-policy/cli.fuzz/bin/planted-controls.ts`.
//!  It resolves the source repository from its own location,
//!  uses the caller's working directory for retained evidence,
//!  runs the tested planted workflow through the shared supervisor,
//!  and reports stdout lines,
//!  one stderr refusal line and exit status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node package/git-policy/cli.fuzz/bin/planted-controls.ts
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the process-backed output sink and its error-line writer.
///
/// What:
///     `ProcessOutput` writes to this process's streams;
///     its sibling `BufferedOutput` only collects text for tests.
/// Why:
///     the executable prints each report line and refusal to the caller's real streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.error(`${name}: ${message}`);
/// ```
use git_policy_cli_container_tests::fuzz_command_output::{
    ProcessOutput,
    stderr_line,
};
/// Import the location resolver.
///
/// What:
///     `process_locations` reads the running executable path and working directory and resolves the source repository;
///     its sibling a working-directory-only lookup would fail when the binary is copied into a fixture.
/// Why:
///     the executable mirrors `import.meta.dirname` source resolution and `process.cwd()` evidence resolution.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository = resolve(import.meta.dirname, '../../../..');
/// const evidenceRoot = join(process.cwd(), 'target', 'verification');
/// ```
use git_policy_cli_container_tests::fuzz_controls_executable_location::process_locations;
/// Import the executable workflow binding and its controls deadline.
///
/// What:
///     `run_controls_executable` runs the tested planted workflow and prints its lines;
///     `generator_controls_deadline` gives the bounded child-run ceiling.
/// Why:
///     the binary stays a thin entry over the tested executable body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level await of planted-controls.ts
/// ```
use git_policy_cli_container_tests::fuzz_controls_executable_run::{
    generator_controls_deadline,
    run_controls_executable,
};
/// Import the supervised generator controls runner.
///
/// What:
///     `SupervisedGeneratorControls::cargo` builds the production runner for the `cargo` word;
///     its sibling a fixed recorded outcome is for tests only.
/// Why:
///     the executable invokes the generator controls through the shared process supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const controls = ({ root }) => runCommand({ command: 'cargo', args: ['nextest', ...] });
/// ```
use git_policy_cli_container_tests::fuzz_controls_planted_run::SupervisedGeneratorControls;
/// Import the process argument reader.
///
/// What:
///     `std::env::args` yields the program name and words after it;
///     its sibling `args_os` would need conversion for the owned word list.
/// Why:
///     the command accepts and ignores every word after the program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2);
/// ```
use std::env;
/// Import the typed process exit status.
///
/// What:
///     `ExitCode` is Rust's typed process status;
///     its sibling `std::process::exit` skips stream flushing.
/// Why:
///     the binary exits zero on a successful run and one on every refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 0;
/// ```
use std::process::ExitCode;

/// What:
///  Run the fuzz controls executable and return its process status.
/// Why:
///  The process contract is the printed report,
///  the one refusal line and exit status zero or one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // node package/git-policy/cli.fuzz/bin/planted-controls.ts
/// ```
fn main() -> ExitCode {
    // What: `arguments` owns every word after the program name.
    // Why:  The clap-backed argument collector accepts and ignores them like the TypeScript script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments_ = process.argv.slice(2);
    // ```
    let arguments: Vec<String> = env::args().skip(1).collect();
    // What: `output` writes report lines and refusals to this process's real streams.
    // Why:  The binary uses ProcessOutput while the runner stays sink-injectable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = { stdoutLine: console.log, stderrLine: console.error };
    // ```
    let mut output: ProcessOutput = ProcessOutput;
    // What: `locations` resolves the source repository and caller working directory.
    // Why:  Source copies and retained evidence come from separate roots.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const locations = { repository: resolve(import.meta.dirname, '../../../..'), workingDirectory: process.cwd() };
    // ```
    let locations = match process_locations() {
        Ok(found) => found,
        Err(error) => {
            // What: Write the typed location refusal line to standard error.
            // Why:  The binary cannot run the workflow without both locations.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(`${error.name}: ${error.message}`);
            // ```
            let line: String = format!("{}: {}", error.name(), error);
            stderr_line(&mut output, line.as_str());
            // What: Return exit status one for the location refusal.
            // Why:  Every refusal exits one as an uncaught TypeScript error does.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exitCode = 1;
            // ```
            return ExitCode::from(1);
        }
    };
    // What: Build the production controls runner over the `cargo` word and bounded deadline.
    // Why:  The shared supervisor owns starts, captures and deadline stops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controls = cargoControls(generatorControlsDeadline());
    // ```
    let controls: SupervisedGeneratorControls =
        SupervisedGeneratorControls::cargo(generator_controls_deadline());
    // What: Run the workflow and map its result to the process exit status.
    // Why:  The runner has already printed every stdout line and the stderr refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await runPlantedControls(...); process.exitCode = 0; }
    // catch (error) { process.exitCode = 1; }
    // ```
    return match run_controls_executable(arguments.as_slice(), &locations, &controls, &mut output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_error) => ExitCode::from(1),
    };
}
