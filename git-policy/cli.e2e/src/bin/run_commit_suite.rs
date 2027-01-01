//! Build and run the compiled concurrent commit catalog.
//! The task accepts the same seed,
//! scenario and Git filters as the workspace command.
//! Only the run action selects a workload.
//! The base and image actions prepare its inputs.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's parser derive and value enum derive.
///
/// What:
///     `Parser` generates the command line parser from the structure's fields,
///     and `ValueEnum` lists the accepted values of one option with their help text;
///     their sibling a hand parser would repeat both.
/// Why:
///     the suite binary parses its action and flags from one typed structure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::{
    Parser,
    ValueEnum,
};
/// Import the three variable names the run action reads its selection from.
///
/// What:
///     `USAGE_GIT_VARIABLE`,
///     `USAGE_SCENARIO_VARIABLE` and `USAGE_SEED_VARIABLE` name the variables the runner reads the Git versions,
///     scenario and seed from;
///     their sibling literals here would drift from the mise task that writes them.
/// Why:
///     the binary hands the run action the environment for its selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { USAGE_GIT_VARIABLE, USAGE_SCENARIO_VARIABLE, USAGE_SEED_VARIABLE } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::concurrent_image_actions::{
    USAGE_GIT_VARIABLE,
    USAGE_SCENARIO_VARIABLE,
    USAGE_SEED_VARIABLE,
};
/// Import the two variable names of the container's CPU and memory limits.
///
/// What:
///     `USAGE_CPUS_VARIABLE` and `USAGE_MEMORY_VARIABLE` name the variables
///     the runner reads when its value is non-empty;
///     their sibling literals here would drift from the image commands.
/// Why:
///     the binary hands the question of the container's limits to the image command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { USAGE_CPUS_VARIABLE, USAGE_MEMORY_VARIABLE } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::concurrent_image_arguments::{
    USAGE_CPUS_VARIABLE,
    USAGE_MEMORY_VARIABLE,
};
/// Import the runner of one image lifecycle command.
///
/// What:
///     `run_image_command` runs one image action and prints `Name: message` to standard error on failure;
///     its sibling inlining the Podman calls would bloat this binary.
/// Why:
///     the binary runs the base,
///     image and suite actions through this one runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runImageCommand } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::concurrent_image_host::run_image_command;
/// Import the reader of the installed consumer's path.
///
/// What:
///     `installed_consumer` answers the program path of the consumer the image installed;
///     its sibling a fixed path would name a program the final image stage does not hold.
/// Why:
///     the run action starts the consumer the image installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installedConsumer } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::concurrent_image_programs::installed_consumer;
/// Import the record that selects one Rust consumer for the run action.
///
/// What:
///     `ConcurrentSuiteConsumer` names the consumer program the coordinator runs;
///     its sibling a bare program name would lose the selection the record carries.
/// Why:
///     the coordinator selects its consumer without changing the run action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConcurrentSuiteConsumer } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::concurrent_image_request::ConcurrentSuiteConsumer;
/// Import the reader of this process's environment.
///
/// What:
///     `process_environment` reads this process's environment into one owned map;
///     its sibling `std::env::var` would read one variable at a time.
/// Why:
///     the binary forwards the seed and selection from its environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { processEnvironment } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::fuzz_command_environment::process_environment;
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns and flushes its streams before it;
///     its sibling `process::exit` would end the process without flushing.
/// Why:
///     the binary reports a failed action as a nonzero exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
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
