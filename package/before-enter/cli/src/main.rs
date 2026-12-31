//! What:
//! Where the program starts.
//! Why:
//! It only hands the arguments to the library,
//! so everything else can be tested without starting a process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exit(runCli(process.argv));
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
/// Runs the command line and ends the program with its exit code.
/// Why:
/// A hook reads the exit code,
/// and lets the line run as typed unless it is 0.
fn main() {
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let exit_code: i32 =
        before_enter::answering_the_shell_and_the_person::running_the_command_line::run_cli(
            arguments,
        );
    std::process::exit(exit_code);
}
