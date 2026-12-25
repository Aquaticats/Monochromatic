//! One pass over what Podman leaves behind.

/// The ages a leftover has to reach.
pub mod age_bars;
/// The clock this program judges ages by.
mod clock_of_this_program;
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
/// The user units that run one pass an hour,
/// and the command that installs them.
pub mod service_units;
/// What the tests share.
#[cfg(test)]
mod test_support;
