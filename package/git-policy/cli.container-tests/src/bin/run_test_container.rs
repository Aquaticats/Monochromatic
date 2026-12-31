//! What:
//!  The runnable CLI entry port of `package/git-policy/cli/bin/test-native-container.ts`.
//! Why:
//!  It runs the complete gate test-container workflow from the process working directory and environment,
//!  prints each line to standard output or standard error,
//!  and exits one with the stage's TypeScript class name and sentence on refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node package/git-policy/cli/bin/test-native-container.ts [options]
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import standard output and error writers.
use std::io::Write;
/// Import exit status type.
use std::process::ExitCode;

/// Import the callable workflow driver.
use git_policy_cli_container_tests::test_container_workflow_driver::run_test_container_workflow_cli;

/// Write one printed line and its newline to a stream.
fn write_line(
    stream: &mut dyn Write,
    line: &str,
) {
    let _written = stream.write_all(line.as_bytes());
    let _newline = stream.write_all(b"\n");
}

/// Run the workflow and print its refusal class and sentence on failure.
fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let working_directory = match std::env::current_dir() {
        Ok(found) => found,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::from(1);
        }
    };
    let mut standard_output = std::io::stdout();
    let mut standard_error = std::io::stderr();
    let mut print = |line: &str| {
        write_line(&mut standard_output, line);
    };
    let mut print_error = |line: &str| {
        write_line(&mut standard_error, line);
    };
    let result = run_test_container_workflow_cli(
        arguments.as_slice(),
        working_directory.as_path(),
        &mut print,
        &mut print_error,
    );
    drop(print);
    drop(print_error);
    return match result {
        Ok(_outcome) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            ExitCode::from(1)
        }
    };
}
