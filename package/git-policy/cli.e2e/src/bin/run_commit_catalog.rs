//! Run the Git commit catalog in the concurrent image.
//! The outer command supplies the seed and selection through the existing environment.
//! Git hooks and editors are sibling binaries. Report lines go to stdout and launch errors to stderr.

use git_policy_cli_container_tests::fuzz_command_environment::process_environment;
use git_policy_cli_e2e::concurrent_catalog_consumer::{
    CONTAINER_WORK_ROOT, load_commit_shape_trace, run_concurrent_suite,
};
use git_policy_cli_e2e::concurrent_live_catalog::LiveCatalog;
use git_policy_cli_e2e::seeded_random::seed_is_supplied;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

/// The image provides the versioned trace in the read-only suite fixture.
const TRACE: &str = "/fixture/e2e/commit-shape-trace.json";

/// Sample the entire unsigned seed range only when a seed was not supplied.
/// The seed is printed by the consumer before it starts the scenarios.
fn fresh_seed() -> Result<f64, String> {
    let mut bytes = [0_u8; size_of::<u32>()];
    let mut source = File::open("/dev/urandom")
        .map_err(|error| return format!("open the random seed source: {error}"))?;
    source.read_exact(&mut bytes)
        .map_err(|error| return format!("read the scenario seed: {error}"))?;
    return Ok(f64::from(u32::from_ne_bytes(bytes)));
}

/// Resolve the helper programs in the same installation as the consumer.
async fn run() -> Result<(), String> {
    let executable = std::env::current_exe()
        .map_err(|error| return format!("locate the concurrent suite: {error}"))?;
    let Some(directory) = executable.parent() else {
        return Err(format!("no helper directory for {}", executable.display()));
    };
    let environment = process_environment();
    let supplied = environment.get("E2E_SEED").is_some_and(|text| return seed_is_supplied(text));
    let fresh = if supplied { None } else { Some(fresh_seed()?) };
    let runner = LiveCatalog::new(directory, environment.clone());
    let trace = load_commit_shape_trace(Path::new(TRACE))?;
    let mut output = std::io::stdout().lock();
    run_concurrent_suite(
        &runner,
        &environment,
        Path::new(CONTAINER_WORK_ROOT),
        &trace,
        || return fresh.expect("only an empty seed requests fresh randomness"),
        &mut output,
    ).await?;
    return Ok(());
}

/// Preserve the nonzero exit of an invalid selection or any failed scenario.
#[tokio::main]
async fn main() -> ExitCode {
    return match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    };
}
