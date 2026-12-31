//! Even a faulty chain of launcher records must terminate within a bounded time.

use monochromatic_empty_home as _;

/// The parent process can stop an accidental cycle before it wedges the suite.
#[path = "never_start_another_shadow/fixtures_and_bounded_runs.rs"]
mod fixtures_and_bounded_runs;

/// Close file descriptors before starting a freshly copied program.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// Exercise both cycles and valid launcher chains through the executable.
#[path = "never_start_another_shadow/launchers_that_must_not_start_themselves.rs"]
mod launchers_that_must_not_start_themselves;
