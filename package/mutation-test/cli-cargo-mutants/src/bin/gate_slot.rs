//! What:
//!  Run one heavy command under the host-wide gate slot limit.
//! Why:
//!  Parallel campaigns share one slot cap so they do not exceed the host CPU hold,
//!  and this executable keeps the existing flags,
//!  notices and exit status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // bin/gate-slot.ts: parse args with clap, run the command in a slot, exit with its status.
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the clap parser trait used to read the typed option fields.
use clap::Parser;
/// Import the option parser pieces shared with the library tests.
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_arguments::{
    canonical_arguments_for_clap,
    options_from_flags,
    split_gate_slot_arguments,
};
/// Import the clap raw fields type.
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_cli_flags::GateSlotFlags;
/// Import running the gated command at the lowest priority.
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_command::run_niced_command;
/// Import the typed failure type.
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_errors::GateSlotError;
/// Import the slot run loop with production environment defaults.
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_run::run_in_slot_production;
/// Import the exact usage text for a missing command.
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_usage::GATE_SLOT_USAGE;
/// Import the shared environment map type.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::Environment;
/// Import path conversion for diagnostics and directory creation.
use std::path::PathBuf;

/// What:
///  Runs the gate and returns the command's exit status.
/// Why:
///  Errors print once at the top level while a command status becomes the process status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await main();
/// ```
async fn run() -> Result<i32, GateSlotError> {
    // What: Read the arguments after the program name.
    // Why: Clap expects a synthetic program name and the caller's words after it.
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    // What: Split the options and command with the exact TypeScript grammar.
    // Why: Unknown options and missing values must keep the same diagnostics.
    let split = split_gate_slot_arguments(arguments.as_slice())?;
    if split.command.is_empty() {
        return Err(GateSlotError::tooling(format!(
            "A command is required.\n\n{GATE_SLOT_USAGE}"
        )));
    }
    // What: Parse the validated words through clap's typed fields.
    // Why: The command-line contract stays declared as clap arguments.
    let canonical: Vec<String> = canonical_arguments_for_clap(&split);
    // What: Put the synthetic program name before clap's arguments.
    // Why: Clap always consumes its first item as the binary name.
    let mut clap_arguments: Vec<String> = Vec::with_capacity(canonical.len() + 1);
    clap_arguments.push(String::from("gate-slot.ts"));
    clap_arguments.extend(canonical);
    let flags: GateSlotFlags = match GateSlotFlags::try_parse_from(clap_arguments) {
        Ok(parsed) => parsed,
        Err(error) => return Err(GateSlotError::tooling(error.to_string())),
    };
    // What: Read the process environment into the injected environment map.
    // Why: The limiter defaults read only the variables it documents.
    let environment: Environment = std::env::vars().collect();
    // What: Read the home directory for the default lock directory.
    // Why: The shared slot directory lives under the current user's home.
    let home: String = match std::env::var("HOME") {
        Ok(value) => value,
        Err(_) => String::from("/"),
    };
    // What: Read the current working directory for relative lock paths.
    // Why: TypeScript's `path.resolve` resolves relative values against it.
    let current = std::env::current_dir();
    let working_directory: PathBuf = match current {
        Ok(found) => found,
        Err(error) => return Err(GateSlotError::from_io(error)),
    };
    let working_text: String = working_directory.to_string_lossy().into_owned();
    let options = options_from_flags(&flags, &environment, home.as_str(), working_text.as_str())?;
    // What: Create the lock directory recursively before taking a slot.
    // Why: A first gate creates the shared slot directory.
    let created = std::fs::create_dir_all(options.lock_directory.as_str());
    if let Err(error) = created {
        return Err(GateSlotError::from_io(error));
    }
    // What: Run the command inside a slot and return its status.
    // Why: The slot is held for the command's whole lifetime and released afterwards.
    let status: i32 = run_in_slot_production(&options, |_slot, command| {
        let owned: Vec<String> = command.to_vec();
        return async move {
            return Ok(run_niced_command(owned.as_slice()).await);
        };
    })
    .await?;
    return Ok(status);
}

/// What:
///  Starts the gate and exits with its result or a one-line tooling diagnostic.
/// Why:
///  A rejected option prints `CargoMutantsToolingError: <message>` and exits with status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runInSlot(...);
/// ```
#[tokio::main]
async fn main() {
    let outcome: Result<i32, GateSlotError> = run().await;
    match outcome {
        Ok(status) => std::process::exit(status),
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            std::process::exit(1);
        }
    }
}
