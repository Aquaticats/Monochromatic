//! Fixture comparisons for the guest execution group.

use monochromatic_empty_home as _;

// Share the fixture readers and disposable case builders.
#[path = "guest_execution_fixture_support/mod.rs"]
mod support;

// Compare whole-run lifecycle cases.
#[path = "guest_execution_cases/whole_run.rs"]
mod whole_run;

// Compare host command, recipe and snapshot push cases.
#[path = "guest_execution_cases/host_command.rs"]
mod host_command;

// Compare production step executor cases.
#[path = "guest_execution_cases/step_executor.rs"]
mod step_executor;

// Compare live-step watch and signal cases.
#[path = "guest_execution_cases/live_steps.rs"]
mod live_steps;

// Compare guest CLI hook cases.
#[path = "guest_execution_cases/guest_cli_hooks.rs"]
mod guest_cli_hooks;

// Check runner completion and clap option hooks.
#[path = "guest_execution_cases/runner_completion.rs"]
mod runner_completion;

// Compare live-step watch cases.
#[path = "guest_execution_cases/live_steps_watch.rs"]
mod live_steps_watch;

// Negative controls for production timeouts, descendants and refusals.
#[path = "guest_execution_cases/production_cleanup.rs"]
mod production_cleanup;
