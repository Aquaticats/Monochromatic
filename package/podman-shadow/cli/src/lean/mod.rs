//! What:
//! The `lean` subcommand of `podman-shadow`:
//! one pass over what Podman leaves behind,
//! the end of the pause processes it no longer needs,
//! and the automatic service that runs the passes while podman is used.
//! Why:
//! Its code lived in a package of its own until it moved into this crate,
//! keeping its options,
//! output and state folder.
//!
//! The files of this folder,
//! with its three subfolders holding the steps of the pause pass and the cleanup:
//! the ages,
//! the clock,
//! the printed lines,
//! the repository scan,
//! the pause processes,
//! the cleanup,
//! the real Podman,
//! one pass,
//! the service units,
//! and the command line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './age_bars.ts';
//! // ...one line per module...
//! ```

/// The ages a leftover has to reach.
pub mod age_bars;
/// The cleaning that starts with a call of podman and ends after three hours without use.
pub mod automatic_cleaning;
/// The clock this program judges ages by.
mod clock_of_this_program;
/// The `lean` subcommand's options and the actions they run.
pub mod command;
/// The words of a repository's sources that can name an image or a volume.
pub mod container_references;
/// One pass from its start to its exit status.
pub mod pass;
/// The end of rootless Podman pause processes shown to be dead.
pub mod pause_processes;
/// The removal of stopped containers,
/// images,
/// working containers and volumes.
pub mod podman_cleanup;
/// Real Podman behind the cleanup's interface.
pub mod podman_real;
/// The lines a pass prints.
pub mod report_lines;
/// The measured limits of the service and the names of the older installed units.
pub mod service_units;
/// What the tests share.
#[cfg(test)]
pub(crate) mod test_support;
