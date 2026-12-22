//! A disposable `rustup` stand-in for the gate Clippy toolchain tests.
//! Records its argument array and answers from environment variables.
//! Never reads a real toolchain or runs rustup.

use std::fs::OpenOptions;
use std::io::Write;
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
