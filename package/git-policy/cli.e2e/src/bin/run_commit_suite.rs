//! Build and run the compiled concurrent commit catalog.
//! The task accepts the same seed,
//! scenario and Git filters as the workspace command.
//! Only the run action selects a workload.
//! The base and image actions prepare its inputs.

use clap::{Parser, ValueEnum};
use git_policy_cli_container_tests::concurrent_image_actions::{
    USAGE_GIT_VARIABLE, USAGE_SCENARIO_VARIABLE, USAGE_SEED_VARIABLE,
};
use git_policy_cli_container_tests::concurrent_image_arguments::{
    USAGE_CPUS_VARIABLE, USAGE_MEMORY_VARIABLE,
};
use git_policy_cli_container_tests::concurrent_image_host::run_image_command;
use git_policy_cli_container_tests::concurrent_image_programs::installed_consumer;
use git_policy_cli_container_tests::concurrent_image_request::ConcurrentSuiteConsumer;
use git_policy_cli_container_tests::fuzz_command_environment::process_environment;
use std::process::ExitCode;

/// The outer program's existing image lifecycle.
#[derive(Clone, Copy, Debug, ValueEnum)]
enum Action {
    /// Build the end-to-end base image.
    Base,
    /// Build the wrapper and the full test suite into the same image.
    Image,
    /// Run the suite in a network-disabled container.
    Run,
}

/// The last value of a repeated flag wins,
/// as in the task argument forwarder.
#[derive(Debug, Parser)]
#[command(args_override_self = true)]
struct Options {
    /// Choose which step runs.
    action: Action,
    /// Replay an unsigned 32-bit scenario seed.
    /// Empty requests a fresh seed.
    #[arg(long)]
    seed: Option<String>,
    /// Select comma-separated scenario names.
    #[arg(long)]
    scenario: Option<String>,
    /// Select comma-separated installed Git versions.
    #[arg(long)]
    git: Option<String>,
    /// Restrict container memory.
    #[arg(long)]
    memory: Option<String>,
    /// Restrict container CPUs.
    #[arg(long)]
    cpus: Option<String>,
}

/// Dispatch one step.
/// The inner consumer validates selected names against the full catalog.
fn main() -> ExitCode {
    let options = Options::parse();
    let mut environment = process_environment();
    for (key, setting) in [
        (USAGE_SEED_VARIABLE, options.seed),
        (USAGE_SCENARIO_VARIABLE, options.scenario),
        (USAGE_GIT_VARIABLE, options.git),
        (USAGE_MEMORY_VARIABLE, options.memory),
        (USAGE_CPUS_VARIABLE, options.cpus),
    ] {
        if let Some(value) = setting {
            environment.insert(key.to_owned(), value);
        }
    }
    let action = match options.action {
        Action::Base => "base",
        Action::Image => "image",
        Action::Run => "run",
    };
    return run_image_command(
        &[action.to_owned()],
        environment,
        ConcurrentSuiteConsumer::RustEntry {
            program: installed_consumer(),
            arguments: Vec::new(),
        },
    );
}
