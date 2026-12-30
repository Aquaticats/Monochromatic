//! The GitHub runner command line of the wrapper's release check.
//!
//! What:
//!  Prepares a GitHub runner,
//!  runs the gate or the checks script on it,
//!  and prints the final verdict from the two uploaded logs.
//! Why:
//!  All work and its refusals live in the tested library,
//!  and the workflow only calls this one program.

/// Import clap's parser and subcommand derives.
use clap::{
    Parser,
    Subcommand,
};
/// Import the shared gate summary and proof readers printed in the gate job log.
use git_policy_cli_container_tests::gate_podman_shadow_record::podman_shadow_verdict_lines_of;
/// Import the shells verdict reader printed in the gate job log.
use git_policy_cli_container_tests::gate_shells_record::shells_verdict_lines_of;
/// Import the checker that compares the gate shares and writes their one gate log.
use git_policy_cli_container_tests::github_release_check_shares::write_checked_shares;
/// Import the gate final-status,
/// exit-marker,
/// answer and verdict helpers.
use git_policy_cli_container_tests::github_release_check_verdict::{
    GithubVerdictInput,
    append_gate_exit_status_to,
    gate_final_status_of,
    run_github_verdict,
};
/// Import the gate program path name the runner prepares.
use git_policy_cli_container_tests::remote_prepare_gate_prepare_script::GATE_PREPARATION_ALREADY_LINE;
/// Import the script builders for the gate and checks jobs on a runner.
use git_policy_cli_container_tests::remote_prepare_gate_runner_scripts::{
    checks_script_on_a_runner_of,
    gate_script_on_a_runner_with_suite_partition_of,
};
/// Import the pins and runner preparation script builder.
use git_policy_cli_container_tests::remote_prepare_machine_pins::repository_rented_machine_pins;
/// Import the runner preparation script builder.
use git_policy_cli_container_tests::remote_prepare_runner_prepare_script::runner_prepare_script_of;
/// Import the step report reader.
use git_policy_cli_container_tests::remote_prepare_steps_beside_each_other::step_report_lines_of;
/// Import the rented log paths.
use git_policy_cli_container_tests::remote_verdict_script_constants::{
    RENTED_GATE_CHECKS_LOG,
    RENTED_GATE_LOG,
    RENTED_GATE_SAMPLES_FILE,
    RENTED_GATE_TIMELINE,
    RENTED_MACHINE_ROOT,
};
/// Import the shell quote helper.
use git_policy_cli_container_tests::rented_commit_shell_quote::shell_quote;
/// Import the summary readers.
use git_policy_cli_container_tests::rented_options_summary::{
    btrfs_not_run_verdict_lines_of,
    not_run_control_lines_of,
    pid_namespace_control_lines_of,
    stage_lines_of,
};
/// Import the borrowed filesystem path type for the log checks.
use std::path::Path;
/// Import the command runner and exit code type main returns.
use std::process::{
    Command,
    ExitCode,
};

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
        /// The ordinary account the machine runs commands as.
        #[arg(long = "account", default_value = "runner")]
        account: String,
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

/// Run one shell script through bash with its whole output kept in a stream log.
fn run_shell_script(
    script: &str,
    script_path: &str,
    stream_log: &str,
) -> i32 {
    if let Some(parent) = Path::new(script_path).parent() {
        let _made = std::fs::create_dir_all(parent);
    }
    if let Err(error) = std::fs::write(script_path, script) {
        eprintln!("the script {script_path} could not be written: {error}");
        return 1;
    }
    let line: String = format!(
        "bash {} 2>&1 | tee {}",
        shell_quote(script_path),
        shell_quote(stream_log)
    );
    return match Command::new("bash")
        .args(["-o", "pipefail", "-c", line.as_str()])
        .status()
    {
        Ok(status) => status.code().unwrap_or(1),
        Err(error) => {
            eprintln!("bash could not run {script_path}: {error}");
            1
        }
    };
}

/// Print the gate job log summary lines and the proof lines the gate wrote.
fn print_gate_report() {
    let log_text: String = std::fs::read_to_string(RENTED_GATE_LOG).unwrap_or_default();
    let samples_text: String =
        std::fs::read_to_string(RENTED_GATE_SAMPLES_FILE).unwrap_or_default();
    let timeline_text: String = std::fs::read_to_string(RENTED_GATE_TIMELINE).unwrap_or_default();
    for line in stage_lines_of(
        log_text.as_str(),
        samples_text.as_str(),
        timeline_text.as_str(),
    ) {
        println!("{line}");
    }
    for line in step_report_lines_of(timeline_text.as_str()) {
        println!("{line}");
    }
    for line in pid_namespace_control_lines_of(log_text.as_str()) {
        println!("{line}");
    }
    for line in not_run_control_lines_of(log_text.as_str()) {
        println!("{line}");
    }
    for line in btrfs_not_run_verdict_lines_of(log_text.as_str()) {
        println!("{line}");
    }
    let (shadow_lines, _accepted) = podman_shadow_verdict_lines_of(log_text.as_str());
    for line in shadow_lines {
        println!("{line}");
    }
    let (shell_lines, _shells_accepted) = shells_verdict_lines_of(log_text.as_str());
    for line in shell_lines {
        println!("{line}");
    }
}

/// Run the parsed subcommand and return its exit status.
fn run_command(command: GithubSubcommand) -> i32 {
    match command {
        GithubSubcommand::Prepare {
            workspace,
            ready_program,
            account,
        } => {
            let pins = match repository_rented_machine_pins() {
                Ok(found) => found,
                Err(error) => {
                    eprintln!("{}", error.message());
                    return 1;
                }
            };
            let script: String = runner_prepare_script_of(
                &pins,
                workspace.as_str(),
                ready_program.as_deref(),
                account.as_str(),
            );
            let _made = std::fs::create_dir_all(RENTED_MACHINE_ROOT);
            let status: i32 = run_shell_script(
                script.as_str(),
                format!("{RENTED_MACHINE_ROOT}/github-release-prepare.sh").as_str(),
                format!("{RENTED_MACHINE_ROOT}/prepare.log").as_str(),
            );
            if status == 0 {
                let prepare_log: String =
                    std::fs::read_to_string(format!("{RENTED_MACHINE_ROOT}/prepare.log"))
                        .unwrap_or_default();
                if !prepare_log.contains(GATE_PREPARATION_ALREADY_LINE) {
                    eprintln!("the runner preparation ended without its gate-pieces line");
                    return 1;
                }
            }
            return status;
        }
        GithubSubcommand::Gate {
            ready_program,
            suite_partition,
            account,
        } => {
            let script: String = gate_script_on_a_runner_with_suite_partition_of(
                Some(ready_program.as_str()),
                account.as_str(),
                suite_partition.as_deref(),
            );
            let script_status: i32 = run_shell_script(
                script.as_str(),
                format!("{RENTED_MACHINE_ROOT}/github-release-gate.sh").as_str(),
                format!("{RENTED_MACHINE_ROOT}/rented-gate-stream.log").as_str(),
            );
            let log_text: String = std::fs::read_to_string(RENTED_GATE_LOG).unwrap_or_default();
            let final_status: i32 = gate_final_status_of(log_text.as_str(), script_status);
            if let Err(error) = append_gate_exit_status_to(RENTED_GATE_LOG, final_status) {
                eprintln!("the gate exit status could not be written: {error}");
                return 1;
            }
            print_gate_report();
            return final_status;
        }
        GithubSubcommand::CheckShares {
            share_count,
            shares_dir,
            gate_log,
        } => {
            return write_checked_shares(share_count, shares_dir.as_str(), gate_log.as_str());
        }
        GithubSubcommand::Checks {
            commit,
            checks_deadline_seconds,
            account,
        } => {
            let script: String = checks_script_on_a_runner_of(
                checks_deadline_seconds,
                commit.as_str(),
                account.as_str(),
            );
            let status: i32 = run_shell_script(
                script.as_str(),
                format!("{RENTED_MACHINE_ROOT}/github-release-checks.sh").as_str(),
                format!("{RENTED_MACHINE_ROOT}/rented-checks-stream.log").as_str(),
            );
            let timeline_text: String =
                std::fs::read_to_string(RENTED_GATE_TIMELINE).unwrap_or_default();
            for line in step_report_lines_of(timeline_text.as_str()) {
                println!("{line}");
            }
            if !Path::new(RENTED_GATE_CHECKS_LOG).is_file() {
                eprintln!("the checks script ended without writing {RENTED_GATE_CHECKS_LOG}");
                return 1;
            }
            return status;
        }
        GithubSubcommand::Verdict {
            gate_log,
            checks_log,
            commit,
            gate_result,
            checks_result,
            checks_deadline_seconds,
        } => {
            return run_github_verdict(&GithubVerdictInput {
                gate_log: gate_log.as_str(),
                checks_log: checks_log.as_str(),
                commit: commit.as_str(),
                gate_result_ok: gate_result == "success",
                checks_result_ok: checks_result == "success",
                checks_deadline_seconds,
            });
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
