//! Run the Git commit catalog in the concurrent image.
//! The outer command supplies the seed and selection through the existing environment.
//! Git hooks and editors are sibling binaries.
//! Report lines go to stdout and launch errors to stderr.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the path the run's trace file is written to.
///
/// What:
///     `TRACE_PATH` is the path inside the container the shared programs trace their calls to;
///     its sibling a path in this crate would name a file the container never sees.
/// Why:
///     the catalog binary reads the trace file the run's helpers wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TRACE_PATH } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::concurrent_image_programs::TRACE_PATH;
/// Import the reader of this process's environment.
///
/// What:
///     `process_environment` reads this process's environment into one owned map;
///     its sibling `std::env::var` would read one variable at a time.
/// Why:
///     the catalog binary forwards the seed and selection from its environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { processEnvironment } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::fuzz_command_environment::process_environment;
/// Import the catalog consumer's work root and its readers.
///
/// What:
///     `CONTAINER_WORK_ROOT` is the container work root directory,
///     `load_commit_shape_trace` reads and validates one committed commit-shape trace file,
///     and `run_concurrent_suite` runs the suite inside the container;
///     their sibling inlining the suite would bloat this binary.
/// Why:
///     this binary is the consumer the outer command runs in the image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONTAINER_WORK_ROOT, loadCommitShapeTrace, runConcurrentSuite } from './concurrent-catalog-consumer.ts';
/// ```
use git_policy_cli_e2e::concurrent_catalog_consumer::{
    CONTAINER_WORK_ROOT,
    load_commit_shape_trace,
    run_concurrent_suite,
};
/// Import the live catalog the run appends its scenarios to.
///
/// What:
///     `LiveCatalog` is the inputs held for the life of the inner suite;
///     its sibling a static list would miss the scenarios the run adds.
/// Why:
///     the catalog binary hands the live catalog to the suite it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LiveCatalog } from './concurrent-live-catalog.ts';
/// ```
use git_policy_cli_e2e::concurrent_live_catalog::LiveCatalog;
/// Import the test of whether the caller supplied a seed.
///
/// What:
///     `seed_is_supplied` answers whether the environment names a seed;
///     its sibling reading the value alone would confuse an empty value with a seed.
/// Why:
///     a seed is sampled only when the caller supplied none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { seedIsSupplied } from './seeded-random.ts';
/// ```
use git_policy_cli_e2e::seeded_random::seed_is_supplied;
/// Import the file handle the random seed is read from.
///
/// What:
///     `File` is an open file handle the process reads bytes from;
///     its sibling `fs::read` would read the whole random device at once.
/// Why:
///     a fresh seed is read from the system's random source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, readSync } from 'node:fs';
/// ```
use std::fs::File;
/// Import the `Read` trait that gives a file handle its reading methods.
///
/// What:
///     `Read` is the trait with a byte source's reading methods;
///     its sibling `BufReader` would buffer bytes this read wants exactly.
/// Why:
///     the random source is read for exactly the bytes of one seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readSync(fd, bytes);
/// ```
use std::io::Read;
/// Import the borrowed filesystem path type.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     its sibling a `&str` would keep the platform separator in the path text.
/// Why:
///     the trace and work root paths are read as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readonly paths
/// ```
use std::path::Path;
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns and flushes its streams before it;
///     its sibling `process::exit` would end the process without flushing.
/// Why:
///     the binary reports a launch error as a nonzero exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// Sample the entire unsigned seed range only when a seed was not supplied.
/// The seed is printed by the consumer before it starts the scenarios.
fn fresh_seed() -> Result<f64, String> {
    let mut bytes = [0_u8; size_of::<u32>()];
    let mut source = File::open("/dev/urandom")
        .map_err(|error| return format!("open the random seed source: {error}"))?;
    source
        .read_exact(&mut bytes)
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
    let supplied = environment
        .get("E2E_SEED")
        .is_some_and(|text| return seed_is_supplied(text));
    let fresh = if supplied { None } else { Some(fresh_seed()?) };
    let runner = LiveCatalog::new(directory, environment.clone());
    let trace = load_commit_shape_trace(Path::new(TRACE_PATH))?;
    let mut output = std::io::stdout().lock();
    run_concurrent_suite(
        &runner,
        &environment,
        Path::new(CONTAINER_WORK_ROOT),
        &trace,
        || return fresh.expect("only an empty seed requests fresh randomness"),
        &mut output,
    )
    .await?;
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
