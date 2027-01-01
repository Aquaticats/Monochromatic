//! The GitHub runner command line of the wrapper's release check.
//!
//! What:
//!  Parses the command line and hands each subcommand to the tested library.
//! Why:
//!  All work and its refusals live in the library,
//!  and the workflow only calls this one program.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's parser and subcommand derives.
use clap::{
    Parser,
    Subcommand,
};
/// Import the tested command helpers.
use git_policy_cli_container_tests::github_release_check_commands::{
    run_check_shares_command,
    run_checks_command,
    run_gate_command,
    run_merge_checks_command,
    run_prepare_command,
    run_verdict_command,
};
/// Import the command runner and exit code type main returns.
use std::process::ExitCode;

/// The command line of the GitHub release check.
#[derive(Debug, Parser)]
#[command(
    name = "run_github_release_check",
    about = "Prepares a GitHub runner and runs one part of the wrapper release check.",
    disable_version_flag = true
)]
struct RunGithubReleaseCheckCommand {
    /// The subcommand and its options.
    #[command(subcommand)]
    command: GithubSubcommand,
}

/// One subcommand of the GitHub release check.
#[derive(Debug, Subcommand)]
enum GithubSubcommand {
    /// Prepare the runner:
    /// packages,
    /// fixtures,
    /// tools and the checkout link.
    Prepare {
        /// The checked-out repository folder.
        #[arg(long = "workspace")]
        workspace: String,
        /// The gate program binary already built in that checkout.
        #[arg(long = "ready-program")]
        ready_program: Option<String>,
        /// The ordinary account the machine runs commands as.
        #[arg(long = "account", default_value = "runner")]
        account: String,
    },
    /// Run the gate stages:
    /// controls,
    /// image,
    /// compile,
    /// suite and Clippy.
    Gate {
        /// The prepared copy of the gate program.
        #[arg(long = "ready-program")]
        ready_program: String,
        /// The nextest hash partition this share runs,
        /// absent for the whole suite.
        #[arg(long = "suite-partition", value_name = "EXPR")]
        suite_partition: Option<String>,
        /// Run only the stages that run once beside the shares,
        /// without the suite.
        #[arg(long = "without-suite")]
        without_suite: bool,
        /// The ordinary account the machine runs commands as.
        #[arg(long = "account", default_value = "runner")]
        account: String,
    },
    /// Check every gate share and merge their logs into one gate log.
    CheckShares {
        /// How many shares the run started.
        #[arg(long = "share-count")]
        share_count: usize,
        /// The folder the downloaded share artifacts stand in.
        #[arg(long = "shares-dir")]
        shares_dir: String,
        /// The merged gate log path to write.
        #[arg(long = "gate-log")]
        gate_log: String,
    },
    /// Run the Rust and package checks beside the gate.
    Checks {
        /// The commit both jobs checked.
        #[arg(long = "commit")]
        commit: String,
        /// Seconds each check may run.
        #[arg(long = "checks-deadline-seconds", default_value_t = 3_600)]
        checks_deadline_seconds: u64,
        /// Which checks part this job runs,
        /// numbered from one.
        #[arg(long = "part", default_value_t = 1)]
        part: usize,
        /// How many checks parts the run split the checks into.
        #[arg(long = "part-count", default_value_t = 1)]
        part_count: usize,
        /// The ordinary account the machine runs commands as.
        #[arg(long = "account", default_value = "runner")]
        account: String,
    },
    /// Check every checks part and merge their logs into one checks log.
    MergeChecks {
        /// How many checks parts the run started.
        #[arg(long = "part-count")]
        part_count: usize,
        /// The folder the downloaded checks part artifacts stand in.
        #[arg(long = "parts-dir")]
        parts_dir: String,
        /// The commit both jobs checked.
        #[arg(long = "commit")]
        commit: String,
        /// The merged checks log path to write.
        #[arg(long = "checks-log")]
        checks_log: String,
    },
    /// Print the final verdict from the uploaded gate and checks logs.
    Verdict {
        /// The downloaded gate log.
        #[arg(long = "gate-log")]
        gate_log: String,
        /// The downloaded checks log.
        #[arg(long = "checks-log")]
        checks_log: String,
        /// The commit both jobs checked.
        #[arg(long = "commit")]
        commit: String,
        /// Whether the gate job ended successfully.
        #[arg(long = "gate-result")]
        gate_result: String,
        /// Whether the checks job ended successfully.
        #[arg(long = "checks-result")]
        checks_result: String,
        /// The deadline the checks ran with.
        #[arg(long = "checks-deadline-seconds", default_value_t = 3_600.0)]
        checks_deadline_seconds: f64,
    },
}

/// Run the parsed subcommand and return its exit status.
fn run_command(command: GithubSubcommand) -> i32 {
    match command {
        GithubSubcommand::Prepare {
            workspace,
            ready_program,
            account,
        } => {
            return run_prepare_command(
                workspace.as_str(),
                ready_program.as_deref(),
                account.as_str(),
            );
        }
        GithubSubcommand::Gate {
            ready_program,
            suite_partition,
            without_suite,
            account,
        } => {
            return run_gate_command(
                ready_program.as_str(),
                suite_partition.as_deref(),
                without_suite,
                account.as_str(),
            );
        }
        GithubSubcommand::CheckShares {
            share_count,
            shares_dir,
            gate_log,
        } => {
            return run_check_shares_command(share_count, shares_dir.as_str(), gate_log.as_str());
        }
        GithubSubcommand::Checks {
            commit,
            checks_deadline_seconds,
            part,
            part_count,
            account,
        } => {
            return run_checks_command(
                commit.as_str(),
                checks_deadline_seconds,
                part,
                part_count,
                account.as_str(),
            );
        }
        GithubSubcommand::MergeChecks {
            part_count,
            parts_dir,
            commit,
            checks_log,
        } => {
            return run_merge_checks_command(
                part_count,
                parts_dir.as_str(),
                commit.as_str(),
                checks_log.as_str(),
            );
        }
        GithubSubcommand::Verdict {
            gate_log,
            checks_log,
            commit,
            gate_result,
            checks_result,
            checks_deadline_seconds,
        } => {
            return run_verdict_command(
                gate_log.as_str(),
                checks_log.as_str(),
                commit.as_str(),
                gate_result.as_str(),
                checks_result.as_str(),
                checks_deadline_seconds,
            );
        }
    }
}

/// Parse the command line and report its status as an exit code.
fn main() -> ExitCode {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let mut words: Vec<String> = Vec::with_capacity(raw_args.len() + 1);
    words.push(String::from("run_github_release_check"));
    words.extend(raw_args);
    let parsed = match RunGithubReleaseCheckCommand::try_parse_from(words) {
        Ok(found) => found,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(1);
        }
    };
    let status: i32 = run_command(parsed.command);
    return match u8::try_from(status) {
        Ok(code) => ExitCode::from(code),
        Err(_error) => ExitCode::from(1),
    };
}
