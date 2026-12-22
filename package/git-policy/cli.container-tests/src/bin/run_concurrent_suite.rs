//! Run the original container command against the captured TypeScript consumer during migration.
//! The compiled entry point in cli.e2e uses this same host adapter.

use git_policy_cli_container_tests::concurrent_image_host::run_image_command;
use git_policy_cli_container_tests::concurrent_image_request::ConcurrentSuiteConsumer;
use git_policy_cli_container_tests::fuzz_command_environment::process_environment;
use std::process::ExitCode;

/// Preserve the reference command while the two consumers are compared.
fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    return run_image_command(
        arguments.as_slice(),
        process_environment(),
        ConcurrentSuiteConsumer::TypeScriptEntry,
    );
}
