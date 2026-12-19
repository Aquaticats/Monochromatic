//! Dispatch the command chosen by clap.
//! Cache cleanup needs no project and store cleanup has its own lock discovery.

/// Environment variables that select the Cargo home.
use std::env;

/// Imports `cargo_home` from `crate::cargo_home`.
use crate::cargo_home::cargo_home;
/// Imports `USAGE_EXIT_CODE` from `crate::constants`.
use crate::constants::USAGE_EXIT_CODE;
/// Imports `prune_stale_own_crates` from `crate::prune`.
use crate::prune::prune_stale_own_crates;
/// Public grammar shared with the tests and the help output.
pub use crate::toolchain::commands::build_command;
/// Run a command that needs a scope.
use crate::toolchain::commands::dispatch;
/// Run a prune against the selected store or package managers.
use crate::toolchain::prune_cargo::run_prune_command;
/// Imports the environment view and the toolchain roots.
use crate::toolchain::scope::{
    EnvMap,
    toolchain_roots,
};
/// Imports the owned path type.
use std::path::PathBuf;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Parse one invocation,
/// using the same parser for direct and linked invocations.
/// Why:
/// Only `cache delete` may remove cached crates,
/// and only a specific prune may remove installations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = parse(args);
/// return run(command.name, command.options);
/// ```
pub fn run_cli(arguments: Vec<std::ffi::OsString>) -> i32 {
    if let Err(problem) = crate::privileges::drop_root_to_sudo_caller() {
        crate::notices::say(&format!("chromapm: {problem}"));
        return 1;
    }
    let matches = build_command().get_matches_from(arguments);
    return match matches.subcommand() {
        Some(("cache", _)) => prune_now(),
        Some(("prune", flags)) => run_prune_command(flags, true),
        Some(("store", store)) => match store.subcommand() {
            Some(("prune", flags)) => run_prune_command(flags, false),
            Some(("status", flags)) => dispatch("status", flags).unwrap_or(USAGE_EXIT_CODE),
            _ => USAGE_EXIT_CODE,
        },
        Some((name, flags)) => dispatch(name, flags).unwrap_or(USAGE_EXIT_CODE),
        None => USAGE_EXIT_CODE,
    };
}

/// Clean superseded cached registry copies,
/// preserving all installed versions.
fn prune_now() -> i32 {
    let mut environment: EnvMap = EnvMap::from_process();
    if let Some(home) = crate::privileges::dropped_sudo_caller_home() {
        environment = environment.with("HOME", &home);
    }
    let Some(directory) = cargo_home(
        env::var("CARGO_HOME").ok(),
        environment.get("HOME").map(str::to_string),
    ) else {
        crate::notices::say(
            "chromapm: neither CARGO_HOME nor HOME is set, so cargo's home cannot be found",
        );
        return 1;
    };
    let roots: Vec<PathBuf> = toolchain_roots(&environment);
    let deleted = prune_stale_own_crates(&directory, &roots);
    for path in &deleted {
        crate::notices::report_line(&format!("deleted stale {}", shown_in_a_sentence(path)));
    }
    if deleted.is_empty() {
        crate::notices::report_line(&format!(
            "nothing stale under {}",
            shown_in_a_sentence(&directory)
        ));
    }
    return 0;
}
