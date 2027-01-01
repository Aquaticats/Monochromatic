//! Run the original container command against the captured TypeScript consumer during migration.
//! The compiled entry point in cli.e2e uses this same host adapter.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the host adapter that runs one captured image command.
///
/// What:
///     `run_image_command` takes the command's arguments,
///     the environment and the consumer to use,
///     runs the image command and answers its status.
/// Why:
///     `main` calls it so the captured command runs the reference consumer over the real args.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runImageCommand } from './concurrent-image-host.ts';
/// ```
use git_policy_cli_container_tests::concurrent_image_host::run_image_command;
/// Import the choice of which consumer answers the command.
///
/// What:
///     `ConcurrentSuiteConsumer` names the implementation that runs a concurrent image command:
///     the captured TypeScript entry or a Rust program;
///     its sibling a plain string would let a misspelling stand for no consumer at all.
/// Why:
///     `main` asks for `TypeScriptEntry`,
///     so this binary preserves the reference command while the two consumers are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Consumer = { kind: 'typescript' } | { kind: 'rust'; program: string; arguments: string[] };
/// ```
use git_policy_cli_container_tests::concurrent_image_request::ConcurrentSuiteConsumer;
/// Import the process environment reader.
///
/// What:
///     `process_environment` copies this process's environment variables into the map the command host passes on;
///     its sibling `std::env::var` reads one named variable only.
/// Why:
///     `main` hands the command the environment the test started it with,
///     so the captured command sees exactly the switches the test set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...process.env };
/// ```
use git_policy_cli_container_tests::fuzz_command_environment::process_environment;
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` answers the image command's status as the process's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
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
