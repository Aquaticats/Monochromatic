//! A disposable `rustup` stand-in for the gate Clippy toolchain tests.
//! Records its argument array and answers from environment variables.
//! Never reads a real toolchain or runs rustup.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the file opening builder for appending the argument log.
///
/// What:
///     `OpenOptions` builds how a file is opened (create,
///     append and so on),
///     where `std::fs::write` always truncates;
///     its sibling `std::fs::File` alone only opens an existing file for reading.
/// Why:
///     several clippy toolchain probes share one log file and each appends its own argument line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(logPath, line);
/// ```
use std::fs::OpenOptions;
/// Import the stream writing trait.
///
/// What:
///     `Write` is the trait whose `write_all` puts bytes on a stream;
///     its sibling `println!` always writes the process's own standard output and adds a newline.
/// Why:
///     the stand-in writes the prepared output text with no added newline,
///     so the fixture sees exactly the bytes it set in `CASE_RUSTUP_STDOUT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
use std::io::Write;
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` returns the status the fixture set in `CASE_RUSTUP_EXIT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// Environment variable holding the stand-in's argument log path.
const LOG_VARIABLE: &str = "CASE_RUSTUP_LOG";
/// Environment variable holding standard output text.
const STDOUT_VARIABLE: &str = "CASE_RUSTUP_STDOUT";
/// Environment variable holding standard error text.
const STDERR_VARIABLE: &str = "CASE_RUSTUP_STDERR";
/// Environment variable holding the exit status.
const EXIT_VARIABLE: &str = "CASE_RUSTUP_EXIT";

/// Main program of the disposable stand-in.
fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let log_path: String = std::env::var(LOG_VARIABLE).unwrap_or_default();
    if !log_path.is_empty() {
        let line: String = format!(
            "{}\n",
            serde_json::to_string(&arguments).expect("the argument array always serializes")
        );
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_path.as_str())
            .expect("the test prepared the argument log");
        file.write_all(line.as_bytes())
            .expect("the argument log accepts one line");
    }
    let standard_output: String = std::env::var(STDOUT_VARIABLE).unwrap_or_default();
    let standard_error: String = std::env::var(STDERR_VARIABLE).unwrap_or_default();
    std::io::stdout()
        .write_all(standard_output.as_bytes())
        .expect("standard output accepts the prepared text");
    std::io::stderr()
        .write_all(standard_error.as_bytes())
        .expect("standard error accepts the prepared text");
    let status_text: String = std::env::var(EXIT_VARIABLE).unwrap_or_default();
    let status: u8 = status_text.parse::<u8>().unwrap_or(0);
    return ExitCode::from(status);
}
