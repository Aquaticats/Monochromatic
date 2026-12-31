//! What:
//!  The step 22 guest measurement CLI:
//!  reads the process command line and environment,
//!  resolves the backend and guest home and runs one driver step through the shared program supervisor.
//! Why:
//!  This is the Rust replacement for `package/git-policy/cli/e2e/zfs-step-22-measurements-guest.ts`.
//!  It starts no guest in tests,
//!  while a real run keeps the TypeScript flags,
//!  defaults,
//!  order and failure lines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runTheStep(options({ argumentsRead: runArguments({ argv: process.argv.slice(2) }) }));
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  `BTreeMap` copies the process environment so the driver reads it as one record.
///  Sibling `HashMap` is unordered and `Vec` would need lookup.
/// Why:
///  The driver and child-environment helpers take an environment map as input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = { ...process.env };
/// ```
use std::collections::BTreeMap;

/// What:
///  `SupervisorProgramRunner` runs guest commands through the accepted shared supervisor.
/// Why:
///  The port runs programs through `starting-and-watching-programs/core-rust`
///  and never through a shell or a second process framework.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;

/// What:
///  `TerminalGuestRunReporter` prints the whole-run keep and failure lines to the terminal.
/// Why:
///  A person running `all` reads the destruction failure line on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`git-policy guest run: destroying '${chosen.name}' also failed: ${String(destruction)}`);
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;

/// What:
///  The reusable driver entry,
///  its configuration and the checkout root helpers.
/// Why:
///  The binary stays a thin caller of the tested driver module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { options, runTheStep } from './zfs-step-22-measurements-guest.ts';
/// ```
use git_policy_cli_e2e::measure_guest_zfs_step_22::{
    Step22DriverConfig,
    checkout_package_root,
    default_driver_log_folder,
    default_guest_name,
    resolve_driver_backend,
    run_driver,
};

/// What:
///  The shared check-home runner builder and home resolver.
/// Why:
///  Children of a check run receive the check folders and no session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = await environmentAGuestDriversChildIsGiven();
/// ```
use git_policy_cli_e2e::guest_check_home::{
    process_home_directory,
    resolve_guest_home,
    supervisor_runner_from_environment,
};

/// What:
///  Copy the current process's variables into the driver's environment map.
///  The answer owns every name and value.
/// Why:
///  The driver never reads process state itself and tests supply their own map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = { ...process.env };
/// ```
fn process_environment() -> BTreeMap<String, String> {
    // Gather every variable this process holds.
    // Why: The driver reads `MVM_BACKEND`,
    // `CHECK_HOME`,
    // `HOME` and provider settings from this map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { ...process.env };
    // ```
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in std::env::vars() {
        environment.insert(name, value);
    }
    return environment;
}

/// What:
///  Read the command line words after the program name.
///  The returned list owns each word.
/// Why:
///  The driver parses the step and flags with the shared guest scanner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = process.argv.slice(2);
/// ```
fn command_line_words() -> Vec<String> {
    // Skip the program name and keep every argument word.
    // Why: The TypeScript driver reads `process.argv.slice(2)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.argv.slice(2);
    // ```
    return std::env::args().skip(1).collect();
}

/// What:
///  Run the driver and print one refusal line on failure.
///  The answer is the process exit code:
///  zero or one.
/// Why:
///  A refused step ends the process nonzero and names the class and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await runTheStep(chosen); } catch (error) { console.error(`${error.name}: ${error.message}`); process.exit(1); }
/// ```
fn run() -> std::process::ExitCode {
    // Read the words and environment once.
    // Why: The driver and all child helpers read these two records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = process.argv.slice(2);
    // const environment = { ...process.env };
    // ```
    let argv: Vec<String> = command_line_words();
    let environment: BTreeMap<String, String> = process_environment();
    // Resolve the package root and process home without side effects.
    // Why: A missing backend must still refuse before any check-home folder is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = resolve(import.meta.dirname, '../../..');
    // ```
    let package_root = match checkout_package_root() {
        Ok(found) => found,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            return std::process::ExitCode::from(1);
        }
    };
    let process_home: String = match process_home_directory(&environment) {
        Ok(found) => found,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            return std::process::ExitCode::from(1);
        }
    };
    // Check the backend first,
    // as the imported arm modules do in TypeScript.
    // Why: A missing or unknown backend creates no check-home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    if let Err(error) = resolve_driver_backend(
        argv.as_slice(),
        environment.get("MVM_BACKEND").map(String::as_str),
    ) {
        eprintln!("{}: {}", error.name(), error.message());
        return std::process::ExitCode::from(1);
    }
    // Resolve the guest home next,
    // which makes the check-home tree when `CHECK_HOME` names one.
    // Why: The TypeScript driver reads its home before creating the log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = await theHomeAGuestDriverReadsTheShareUnder();
    // ```
    if let Err(error) = resolve_guest_home(&environment) {
        eprintln!("{}: {}", error.name(), error.message());
        return std::process::ExitCode::from(1);
    }
    // Build the production runner now that the backend and home resolved.
    // Why: Every child receives the check folders and no session bus when one is named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const given = await environmentAGuestDriversChildIsGiven();
    // spawn(program, args, { env: given.kind === 'this-run-named-a-home' ? given.variables : process.env });
    // ```
    let mut runner: SupervisorProgramRunner = match supervisor_runner_from_environment(&environment)
    {
        // A built runner carries the named check home or inherits this process's environment.
        // Why: One shared helper owns both branches.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new SupervisorProgramRunner({ environment });
        // ```
        Ok(built) => built,
        // A folder failure is reported as a plain Error line.
        // Why: No guest command should start when the child home cannot be made.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw error;
        // ```
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            return std::process::ExitCode::from(1);
        }
    };
    // Build the configuration the driver resolves its inputs from.
    // Why: The driver reads no process state itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = options({ argumentsRead: runArguments({ argv }) });
    // ```
    let config: Step22DriverConfig = Step22DriverConfig {
        default_name: default_guest_name(),
        default_log_dir: default_driver_log_folder(package_root.as_path()),
        package_root,
        process_home,
        environment,
    };
    // Run the driver with the terminal reporter.
    // Why: `all` destruction failure lines print on standard error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runTheStep(chosen);
    // ```
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    return match run_driver(argv.as_slice(), &config, &mut runner, &mut reporter) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            std::process::ExitCode::from(1)
        }
    };
}

/// What:
///  The program entry point of the step 22 measurement driver.
/// Why:
///  The OS calls this to run one driver step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level await runTheStep(chosen);
/// ```
fn main() -> std::process::ExitCode {
    return run();
}
