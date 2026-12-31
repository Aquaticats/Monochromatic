//! What:
//! `chromapm use`:
//! run a program built from a checkout for a tool of the lock,
//! or point the tool's program link back at the released program.
//! Why:
//! The decision `doc/decision/our-own-programs-are-installed-from-main-on-the-owners-computer.md`
//! leaves the released program in its version folder untouched and switches only the link the folder gives its program,
//! in one atomic rename,
//! so a kill at any moment leaves one of the two programs,
//! the lock file changes not at all and the way back is the same step.
//! The work is one file per part,
//! named for what it holds:
//! the installed program a switch acts on (`the_installed_program`),
//! the copy in chromapm's own folder and its record (`the_build_copy`),
//! and the switch and its undo (`the_program_switch`).
//! The system itself decides whether the copy can start when it answers `--version`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // use-program.ts
//! export * from './use_program/the_installed_program.ts';
//! export * from './use_program/the_build_copy.ts';
//! export * from './use_program/the_program_switch.ts';
//! ```

/// The copy in chromapm's own folder and the record of one switch.
mod the_build_copy;
/// The installed program of a tool that a switch acts on.
mod the_installed_program;
/// The switch to a build,
/// its undo and the question `list` asks.
mod the_program_switch;

/// Re-exports what `list` reads of a tool running from a build.
pub use self::the_program_switch::{
    BuildRun,
    use_a_build_program,
    use_the_released_program,
    what_a_tool_runs_from,
};

/// Records the released program target the install placed for a tool's program.
pub(crate) fn record_the_released_program(
    version_dir: &std::path::Path,
    program: &str,
    target: &std::path::Path,
) -> Result<(), super::error::ToolchainError> {
    return self::the_build_copy::write_released_program_record(version_dir, program, target);
}

/// The unit tests of the switch's parts.
#[cfg(test)]
#[path = "use_program_tests.rs"]
mod tests;
