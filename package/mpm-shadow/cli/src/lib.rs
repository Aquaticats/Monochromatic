//! What:
//! The crate root:
//! it lists the submodules of the `mpm-shadow` library.
//! The library holds all the logic
//!           (version parsing,
//! the registry scan,
//! the prune rule,
//! PATH lookup,
//! launching);
//! `main.rs` only decides which
//!           mode to start.
//! Why:
//! Keeping the logic in a library lets the unit tests call it without starting a process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './cli.ts';
//! // ...one line per module...
//! ```

/// What:
/// `pub mod cli;` declares a public submodule named `cli` whose code is in `src/cli.rs`.
/// `pub` makes it
///           visible to code outside the crate (here `main.rs` and the integration tests).
/// Why:
/// `main.rs` calls into it for the `mpm-shadow` command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './cli.ts';
/// ```
pub mod cli;

/// Cargo's home directory from the environment.
pub mod cargo_home;

/// How a path is spelled in a line this tool prints:
/// quoted for a shell inside a command a person pastes,
/// and shown with every character nobody can see escaped inside a sentence.
pub mod a_path_in_a_printed_line;

/// The line this round planted to break the guard beside it,
/// and which the next commit removes.
pub mod a_path_printed_barely;

/// The fixed values (shadowed name,
/// crate prefix,
/// exit codes).
pub mod constants;

/// Cargo's install record:
/// which version of each crate is installed.
pub mod installed;

/// The prune rule and the deletion.
pub mod prune;

/// The PATH lookup that finds the real `mpm` while skipping the shadow itself.
pub mod real_binary;

/// The interpreter a program names:
/// a script's `#!` program,
/// or a compiled program's dynamic linker.
pub mod named_interpreter;

/// The cached archives and extracted sources of this repository's own crates.
pub mod registry;

/// The line and the section the shadow adds after mpm's `--version` and `--help`.
pub mod shadow_notice;

/// The rule that a shadow never starts a shadow:
/// the identity every shadow carries,
/// the check of a candidate,
/// and the arrival marker.
pub mod shadow_identity;

/// The shadow mode:
/// lookup,
/// launch,
/// wait,
/// prune.
pub mod shim;

/// Starting a child again when the system refuses it,
/// for a host at its process limit and for a file the start needs that is being written.
pub mod start_retry;

/// The depth guard against a shadow starting itself.
pub mod nesting;

/// The one writer of every word this program says of its own:
/// the report on standard output,
/// and the lines about its own work and the sentence that ends a failure on standard error,
/// which a stream that refuses them cannot turn into a failure.
pub mod notices;

/// The text of the post-run cleanup.
pub mod cleanup_report;

/// The message for a real `mpm` that could not be started.
pub mod start_failure;

/// The toolchain plan and lock,
/// and the commands that act on them.
pub mod toolchain;

/// Crate-name and version splitting,
/// and version order.
pub mod version;

/// What:
/// `#[cfg(test)] mod version_tests;` declares a submodule that exists only when compiling tests.
///           `#[cfg(test)]` is an attribute (a compiler instruction attached to the next line) meaning "include this
///           only in test builds".
/// The code is in `src/version_tests.rs`.
/// Why:
/// The tests stay in their own file,
/// out of the production module,
/// and cost nothing in release builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // version.unit.test.ts sits beside version.ts and is excluded from the build output.
/// ```
#[cfg(test)]
mod version_tests;

/// The unit tests of the prune rule and the deletion.
#[cfg(test)]
mod prune_tests;

/// The unit tests of the PATH lookup.
/// The unit tests of the identity,
/// the launcher-record follow and the arrival marker.
#[cfg(test)]
mod shadow_identity_tests;

/// The unit tests of the PATH lookup's real-binary rules.
#[cfg(test)]
mod real_binary_tests;

/// The unit tests of the interpreter a program names.
#[cfg(test)]
mod named_interpreter_tests;

/// The unit tests of the child launch and exit-status mapping.
#[cfg(test)]
mod shim_tests;

/// The unit tests of the retry of a refused start.
#[cfg(test)]
mod start_retry_tests;

/// The unit tests of the nesting depth guard.
#[cfg(test)]
mod nesting_tests;

/// The unit tests of the text printed after a run's cleanup.
#[cfg(test)]
mod cleanup_report_tests;

/// The unit tests of the message for a real `mpm` that could not be started.
#[cfg(test)]
mod start_failure_tests;

/// The unit tests of the cargo home lookup.
#[cfg(test)]
mod cargo_home_tests;

/// Scratch directories for the unit tests,
/// placed beside the build output.
#[cfg(test)]
mod test_scratch;

/// The bytes of a compiled program,
/// built by the unit tests that need one with a linker of its own.
#[cfg(test)]
mod program_bytes;

/// The control that every limit this crate ships states a measurement,
/// an owner decision or that it has neither,
/// beside its value.
#[cfg(test)]
mod the_limits_this_crate_ships_tests;
