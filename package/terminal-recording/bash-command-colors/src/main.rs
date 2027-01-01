//! What:
//! Reads a JSON list of bash commands from standard input
//! and prints a JSON list with the parts of each.
//! Why:
//! The terminal recorder has all commands of a recording at once,
//! so it starts this program once.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
/// Standard input and output.
/// Why:
/// The recorder sends the commands to one and reads the parts from the other.
use std::io::{
    self,
    Read,
    Write,
};
/// What:
/// How the program tells its caller whether it worked.
/// Why:
/// The recorder stops when the commands could not be read.
use std::process::ExitCode;

/// What:
/// The library half of this package.
/// Why:
/// It finds the parts,
/// and this file only reads and prints.
use bash_command_colors::{
    CommandPart,
    parts_of_command,
};

/// What:
/// Reads the commands and prints their parts.
/// Why:
/// Its error is printed in one place.
fn run() -> Result<(), String> {
    let mut input: String = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| return format!("standard input could not be read: {error}"))?;
    let commands: Vec<String> = serde_json::from_str(&input).map_err(|error| {
        return format!(
            "standard input must be a JSON list of texts, one for each bash command: {error}"
        );
    })?;
    let parts: Vec<Vec<CommandPart>> = commands
        .iter()
        .map(|command| return parts_of_command(command))
        .collect();
    let output: String = serde_json::to_string(&parts)
        .map_err(|error| return format!("the parts could not be written as JSON: {error}"))?;
    return writeln!(io::stdout(), "{output}")
        .map_err(|error| return format!("standard output could not be written: {error}"));
}

/// What:
/// Runs the program and turns an error into a message and exit status 1.
/// Why:
/// The recorder shows the message when it stops.
fn main() -> ExitCode {
    return match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            // Nothing is left to do when standard error is closed as well.
            let _closed = writeln!(io::stderr(), "bash-command-colors: {message}");
            ExitCode::FAILURE
        }
    };
}
