//! The rented try command line:
//! one worktree's wrapper check on a rented machine.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the command line parser,
/// which makes the options out of the fields of one type,
/// so the help text and the checks cannot drift apart.
use clap::Parser;
/// Import the try itself,
/// which rents the machine and judges the log.
use git_policy_cli_container_tests::remote_try_run::run_try;
/// Import the owned path the log folder is kept in.
use std::path::PathBuf;
/// Import the exit status `main` answers,
/// which is 0 only for a green try.
use std::process::ExitCode;

/// The command line flags of one try call.
#[derive(Debug, Parser)]
#[command(
    name = "run_remote_try",
    about = "Runs one try of a worktree's wrapper on a rented machine.",
    disable_version_flag = true
)]
struct RunRemoteTryCommand {
    /// The worktree whose pushed commit is tried.
    #[arg(long = "worktree", value_name = "PATH")]
    worktree: Option<String>,
    /// The pushed revision to test instead of the worktree HEAD.
    #[arg(long = "commit", value_name = "REVISION")]
    commit: Option<String>,
    /// The rented machine's name.
    #[arg(long = "name", value_name = "NAME")]
    name: Option<String>,
    /// The folder the whole log is written in.
    #[arg(long = "log-dir", value_name = "FOLDER")]
    log_dir: Option<String>,
    /// The step word and,
    /// for tests,
    /// the words of test names.
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "WORDS"
    )]
    words: Vec<String>,
}

/// Parse the command line and run one try call.
fn run_command_line(raw_args: &[String]) -> Result<i32, String> {
    let mut words: Vec<String> = Vec::with_capacity(raw_args.len() + 1);
    words.push(String::from("run_remote_try"));
    words.extend(raw_args.iter().cloned());
    let parsed = match RunRemoteTryCommand::try_parse_from(words) {
        Ok(parsed) => parsed,
        Err(error) => return Err(error.to_string()),
    };
    let Some(worktree) = parsed.worktree else {
        return Err(String::from("--worktree <path> is required"));
    };
    let Some(name) = parsed.name else {
        return Err(String::from("--name <machine name> is required"));
    };
    let Some(log_dir_word) = parsed.log_dir else {
        return Err(String::from("--log-dir <folder> is required"));
    };
    let log_dir: PathBuf = PathBuf::from(log_dir_word);
    return run_try(
        worktree.as_str(),
        parsed.commit.as_deref(),
        name.as_str(),
        log_dir.as_path(),
        parsed.words.as_slice(),
    );
}

/// Read the process arguments,
/// run the call and answer its exit status.
fn main() -> ExitCode {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    return match run_command_line(raw_args.as_slice()) {
        Ok(status) => {
            let code: u8 = u8::try_from(status).unwrap_or(1);
            ExitCode::from(code)
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(1)
        }
    };
}
