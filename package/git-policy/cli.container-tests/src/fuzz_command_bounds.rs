//! What:
//!  The container bounds the fuzz campaign shares across its build and run phases.
//! Why:
//!  Every started container uses the default memory,
//!  CPUs,
//!  process cap and disk weight,
//!  while compile and lint containers use the measured build memory bound,
//!  and `podman build` uses the shared CFS quota bounds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { limits, buildLimits } from './fuzz-images.ts';
//! // import { buildLimitArguments, defaultContainerLimits } from '../../cli/bin/container-limits.ts';
//! ```

/// Import the ordered environment map.
use crate::fuzz_command_environment::FuzzEnvironment;
/// Import the fuzz build memory and CPU constants already captured for this campaign.
use crate::fuzz_options_images::{
    BUILD_CPUS,
    BUILD_MEMORY,
};
/// Import the injected disk-weight options record.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;
/// Import the shared container limit record and argument builders.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
    default_container_limits,
    run_limit_arguments,
};

/// What:
///  `FuzzCommandBounds` holds the rendered argument lists for every container kind.
/// Why:
///  Creating a container,
///  running a fuzzer and building an image each need one exact bound list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerBounds = { run: string[]; build: string[]; buildCommand: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FuzzCommandBounds {
    /// `podman create` bounds for fuzz run containers.
    pub run_limits: Vec<String>,
    /// `podman create` and `podman run` bounds for compile and lint containers.
    pub build_limits: Vec<String>,
    /// `podman build` memory and CFS bounds.
    pub build_command_limits: Vec<String>,
}

/// What:
///  Render the isolation flags and started-container limits for one limit record.
/// Why:
///  Fuzz containers always start with init,
///  no network,
///  the process cap and the shared disk weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['--init', '--network=none', ...runLimitArguments({ limits, withPidsLimit: true })];
/// ```
fn started_container_limits(
    limits: &ContainerLimits,
    environment: &FuzzEnvironment,
) -> Vec<String> {
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(environment),
        ..DiskWeightOptions::default()
    };
    let mut arguments: Vec<String> = vec![String::from("--init"), String::from("--network=none")];
    arguments.extend(run_limit_arguments(limits, true, &mut options));
    return arguments;
}

/// What:
///  Build the three bound lists one campaign uses.
/// Why:
///  Both build and run phases read one record instead of recomputing constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limits = ['--init', '--network=none', ...runLimitArguments({ limits: defaultContainerLimits, withPidsLimit: true })];
/// const buildLimits = ['--init', '--network=none', ...runLimitArguments({ limits: buildContainerLimits, withPidsLimit: true })];
/// ```
pub fn fuzz_command_bounds(environment: &FuzzEnvironment) -> FuzzCommandBounds {
    let defaults: ContainerLimits = default_container_limits();
    let mut build_defaults: ContainerLimits = defaults.clone();
    build_defaults.memory = String::from(BUILD_MEMORY);
    build_defaults.cpus = f64::from(BUILD_CPUS);
    return FuzzCommandBounds {
        run_limits: started_container_limits(&defaults, environment),
        build_limits: started_container_limits(&build_defaults, environment),
        build_command_limits: build_limit_arguments(&defaults),
    };
}
