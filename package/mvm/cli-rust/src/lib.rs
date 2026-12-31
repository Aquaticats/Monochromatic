//! What:
//!     The Rust `mvm` program's command line declaration.
//! Why:
//!     Help answers come from these declarations without starting Node.

/// Declare the root command and every subcommand.
/// What:
///     This module holds the `command()` builder the binary and the tests call.
/// Why:
///     One public entry point lets both ask clap for the same description.
pub mod command_line;
