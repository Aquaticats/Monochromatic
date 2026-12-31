//! What:
//!  The native test helper process for the bounded program tests and the fixture reaper.
//!  It offers small inert modes that write chosen bytes,
//!  exit with chosen statuses,
//!  send themselves a signal,
//!  sleep,
//!  spawn a sleeping descendant,
//!  and write fixture artifacts,
//!  without a shell or Node script.
//! Why:
//!  The captured TypeScript rows ran against a temporary Node helper with the same modes;
//!  the Rust tests reach the same behavior through one native binary.
//!  The binary also carries the reaper mode its own library spawns.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [mode, ...rest] = process.argv.slice(2);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's parser and subcommand derives.
use clap::{
    Parser,
    Subcommand,
};
/// Import the mode executors.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_fixture_actions::{
    echo_stdin,
    large_output,
    linger_output,
    print_cwd,
    run_owner_fixture,
    run_reaper_mode,
    signal_named,
    spawn_sleeping_descendant,
    write_artifacts,
    write_stderr,
    write_stdout,
    write_stuck,
};
/// Import path types for owner and fixture directories.
use std::path::PathBuf;

/// What:
///  The helper's command-line modes.
/// Why:
///  Each mode is named by a plain subcommand and carries its own arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (mode) { case 'exit': ... }
/// ```
#[derive(Parser)]
#[command(name = "bounded_tool_fixture")]
struct HelperCli {
    /// The chosen helper mode.
    #[command(subcommand)]
    mode: HelperMode,
}

/// What:
///  One inert helper behavior.
/// Why:
///  Tests name the behavior and the exact bytes or code without shell quoting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Mode = { kind: 'exit'; code: number } | { kind: 'stderr'; text: string } | ...;
/// ```
#[derive(Subcommand)]
enum HelperMode {
    /// Exit with a chosen code.
    Exit {
        /// Exit status.
        code: i32,
    },
    /// Write exact text to standard error.
    Stderr {
        /// Text bytes.
        text: String,
    },
    /// Write exact text to standard output.
    Stdout {
        /// Text bytes.
        text: String,
    },
    /// Write both streams and exit with a code.
    Streams {
        /// Standard output text.
        standard_output: String,
        /// Standard error text.
        standard_error: String,
        /// Exit status.
        code: i32,
    },
    /// Write every remaining argument joined by a bar to standard error.
    JoinArgs {
        /// Arguments joined without a shell.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        arguments: Vec<String>,
    },
    /// Print two environment variables with `unset` for a missing one.
    EnvPair {
        /// First variable name.
        first: String,
        /// Second variable name.
        second: String,
    },
    /// Print one environment variable with `unset` for a missing one.
    EnvExtra {
        /// Variable name.
        name: String,
    },
    /// Send this process a named signal.
    Signal {
        /// Node-style or short signal name.
        name: String,
    },
    /// Sleep for a number of milliseconds.
    Sleep {
        /// Milliseconds to sleep.
        milliseconds: u64,
    },
    /// Write text plus a newline to standard error and exit 1.
    StderrExit1 {
        /// Text bytes.
        text: String,
    },
    /// Copy all standard-input bytes to standard output.
    EchoStdin,
    /// Write the current working directory to standard output.
    PrintCwd,
    /// Write a fixed prefix and a chosen number of `a` bytes to standard output.
    LargeOutput {
        /// Number of `a` bytes after the prefix.
        count: u64,
    },
    /// Spawn a sleeping descendant holding the output streams,
    /// print and exit.
    LingerOutput,
    /// Write text,
    /// record the process id and ignore `SIGTERM` while sleeping.
    WriteStuck {
        /// Text written to standard output before sleeping.
        text: String,
    },
    /// Write the fixture's call log,
    /// containerfiles and evidence tree.
    Artifacts,
    /// Spawn a sleeping descendant,
    /// record its pid and wait forever.
    SpawnAndWait,
    /// Spawn a sleeping descendant,
    /// record its pid and wait forever.
    SpawnAndWaitPid,
    /// Spawn a sleeping descendant,
    /// record its pid and exit at once.
    SpawnAndExit,
    /// Run the reaper child loop.
    Reaper,
    /// Run one fixture call in an existing fixture directory,
    /// for parent-kill controls.
    OwnerFixture {
        /// Existing fixture directory.
        fixture: PathBuf,
        /// Program to run in the fixture.
        program: PathBuf,
        /// Program arguments.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        arguments: Vec<String>,
    },
}

/// What:
///  Runs one helper mode and returns its exit code.
/// Why:
///  Modes write exact bytes and then return the chosen status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runMode(mode);
/// ```
fn run_mode(mode: HelperMode) -> i32 {
    match mode {
        HelperMode::Exit {
            code,
        } => return code,
        HelperMode::Stderr {
            text,
        } => return write_stderr(text.as_bytes()),
        HelperMode::Stdout {
            text,
        } => return write_stdout(text.as_bytes()),
        HelperMode::Streams {
            standard_output,
            standard_error,
            code,
        } => {
            let first: i32 = write_stdout(standard_output.as_bytes());
            if first != 0 {
                return first;
            }
            let second: i32 = write_stderr(standard_error.as_bytes());
            if second != 0 {
                return second;
            }
            return code;
        }
        HelperMode::JoinArgs {
            arguments,
        } => return write_stderr(arguments.join("|").as_bytes()),
        HelperMode::EnvPair {
            first,
            second,
        } => {
            let left: String = std::env::var(first).unwrap_or_else(|_| {
                return String::from("unset");
            });
            let right: String = std::env::var(second).unwrap_or_else(|_| {
                return String::from("unset");
            });
            return write_stdout(format!("{left} {right}").as_bytes());
        }
        HelperMode::EnvExtra {
            name,
        } => {
            let value: String = std::env::var(name).unwrap_or_else(|_| {
                return String::from("unset");
            });
            return write_stdout(value.as_bytes());
        }
        HelperMode::Signal {
            name,
        } => {
            let Some(signal) = signal_named(name.as_str()) else {
                return 125;
            };
            let _sent: Result<(), rustix::io::Errno> =
                rustix::process::kill_process(rustix::process::getpid(), signal);
            return 0;
        }
        HelperMode::Sleep {
            milliseconds,
        } => {
            std::thread::sleep(std::time::Duration::from_millis(milliseconds));
            return 0;
        }
        HelperMode::StderrExit1 {
            text,
        } => {
            let mut bytes: Vec<u8> = text.into_bytes();
            bytes.push(b'\n');
            let written: i32 = write_stderr(bytes.as_slice());
            if written != 0 {
                return written;
            }
            return 1;
        }
        HelperMode::EchoStdin => return echo_stdin(),
        HelperMode::PrintCwd => return print_cwd(),
        HelperMode::LargeOutput {
            count,
        } => return large_output(count),
        HelperMode::LingerOutput => return linger_output(),
        HelperMode::WriteStuck {
            text,
        } => return write_stuck(text.as_str()),
        HelperMode::Artifacts => return write_artifacts(),
        HelperMode::SpawnAndWait | HelperMode::SpawnAndWaitPid => {
            let mut child: std::process::Child = match spawn_sleeping_descendant(false) {
                Ok(started) => started,
                Err(code) => return code,
            };
            let _status: std::io::Result<std::process::ExitStatus> = child.wait();
            return 0;
        }
        HelperMode::SpawnAndExit => {
            let child: std::process::Child = match spawn_sleeping_descendant(false) {
                Ok(started) => started,
                Err(code) => return code,
            };
            let _pid: u32 = child.id();
            return 0;
        }
        HelperMode::Reaper => return run_reaper_mode(),
        HelperMode::OwnerFixture {
            fixture,
            program,
            arguments,
        } => return run_owner_fixture(fixture, program, arguments),
    }
}

/// What:
///  Parses the helper mode and exits with its resulting code.
/// Why:
///  Every test mode needs a real process with a chosen status and exact stream bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(runMode(mode));
/// ```
fn main() {
    let parsed: HelperCli = HelperCli::parse();
    let code: i32 = run_mode(parsed.mode);
    std::process::exit(code);
}
