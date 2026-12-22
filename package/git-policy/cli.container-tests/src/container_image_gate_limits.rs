//! What:
//!  The container limits of the wrapper's release gate.
//! Why:
//!  The gate's suite runs one test per CPU and each test thread needs a measured process count,
//!  so the gate's CPU count decides its process floor;
//!  the build,
//!  suite and Clippy containers also keep their own measured memory bounds unless a person passes `--memory`.
//!  Captured from `package/git-policy/cli/bin/native-gate-container-limits.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import * as gate from './native-gate-container-limits.ts';
//! ```

/// Import the disk-weight inputs used when building complete Podman argument arrays.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;
/// Import the started-container argument builder shared with every container runner.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::run_limit_arguments;
/// Import the container limit types and default values.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimitFlag,
    ContainerLimits,
    default_container_limits,
};

/// CPUs the gate's container may use.
pub const GATE_CONTAINER_CPUS: u32 = 4;
/// Memory the gate's image build may use.
pub const GATE_BUILD_MEMORY: &str = "8g";
/// Memory the gate's Clippy container may use.
pub const GATE_CLIPPY_MEMORY: &str = "8g";
/// Memory the gate's suite container may use.
pub const GATE_SUITE_MEMORY: &str = "4g";
/// Processes one test thread of the suite was measured to need.
pub const PROCESSES_PER_TEST_THREAD: u64 = 256;
/// The gate's own default option text,
/// before the person's arguments.
pub const GATE_CONTAINER_LIMIT_OPTIONS: [&str; 2] = ["--cpus", "4"];

/// The limits of each gate container and the line explaining a raised process bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateLimits = { limits: ContainerLimits; clippyLimits: ContainerLimits; buildLimits: ContainerLimits; raised?: string };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct GateLimits {
    /// Limits every container of the gate runs under.
    pub limits: ContainerLimits,
    /// Limits Clippy's container runs under.
    pub clippy_limits: ContainerLimits,
    /// Limits the image build runs under.
    pub build_limits: ContainerLimits,
    /// The sentence explaining a raised process bound,
    /// or nothing when none was raised.
    pub raised: Option<String>,
}

/// Both gate containers' complete Podman bounds:
/// shared flags,
/// then each container's own limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateContainerBounds = { suite: string[]; clippy: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateContainerBounds {
    /// Complete argument array for the suite container.
    pub suite: Vec<String>,
    /// Complete argument array for the Clippy container.
    pub clippy: Vec<String>,
}

/// Processes the gate's containers may run at a given CPU count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processesForTestThreads(cpus: number): number { return Math.ceil(cpus) * 256; }
/// ```
pub fn processes_for_test_threads(cpus: f64) -> u64 {
    let threads: u64 = cpus.ceil() as u64;
    return threads * PROCESSES_PER_TEST_THREAD;
}

/// The gate's limits from the ones its parser read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateLimitsFrom({ given, givenFlags }: { given: ContainerLimits; givenFlags: ContainerLimitFlag[] }): GateLimits
/// ```
pub fn gate_limits_from(
    given: &ContainerLimits,
    given_flags: &[ContainerLimitFlag],
) -> GateLimits {
    let needed_processes: u64 = processes_for_test_threads(given.cpus);
    let mut person_named_memory: bool = false;
    for flag in given_flags {
        if *flag == ContainerLimitFlag::Memory {
            person_named_memory = true;
            break;
        }
    }
    // Limits shared by every gate container, with the process floor and memory default applied.
    let mut shared_limits: ContainerLimits = given.clone();
    if shared_limits.pids_limit < needed_processes {
        shared_limits.pids_limit = needed_processes;
    }
    if !person_named_memory {
        shared_limits.memory = GATE_SUITE_MEMORY.to_string();
    }
    // Clippy's own memory bound or the person's memory.
    let mut clippy_limits: ContainerLimits = shared_limits.clone();
    if !person_named_memory {
        clippy_limits.memory = GATE_CLIPPY_MEMORY.to_string();
    }
    // The image build's own memory bound or the person's memory.
    let mut build_limits: ContainerLimits = shared_limits.clone();
    if !person_named_memory {
        build_limits.memory = GATE_BUILD_MEMORY.to_string();
    }
    // The sentence explaining a process bound raised above what was given, absent when kept.
    let raised: Option<String> = if given.pids_limit >= needed_processes {
        None
    } else {
        Some(format!(
            "The gate runs {} test threads at once, which need {needed_processes} processes, so its containers get that: this gate's process bound follows its test-thread count, and the --pids-limit it was given was {}.",
            given.cpus, given.pids_limit
        ))
    };
    return GateLimits {
        limits: shared_limits,
        clippy_limits,
        build_limits,
        raised,
    };
}

/// The gate's default limits,
/// with the gate's CPU count and the process floor it needs.
pub fn gate_container_limits() -> ContainerLimits {
    let mut given: ContainerLimits = default_container_limits();
    given.cpus = GATE_CONTAINER_CPUS as f64;
    let result: GateLimits = gate_limits_from(&given, &[]);
    return result.limits;
}

/// The line a gate prints to name which memory bound each container runs under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildMemoryLine(input: { limits: ContainerLimits; clippyLimits: ContainerLimits; buildLimits: ContainerLimits }): string
/// ```
pub fn build_memory_line(
    limits: &ContainerLimits,
    clippy_limits: &ContainerLimits,
    build_limits: &ContainerLimits,
) -> String {
    if build_limits.memory == limits.memory && clippy_limits.memory == limits.memory {
        return format!(
            "The image build, the suite's container and Clippy's are bounded at {}, the memory this gate was given.",
            limits.memory
        );
    }
    return format!(
        "The image build is bounded at {}, its own measured bound; the suite's container at {}, its own; Clippy's at {}, its own measured bound. A --memory after the task name bounds all three.",
        build_limits.memory, limits.memory, clippy_limits.memory
    );
}

/// Both gate containers' complete `podman run` bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateContainerBounds({ shared, limits, clippyLimits }): GateContainerBounds
/// ```
pub fn gate_container_bounds(
    shared: &[String],
    limits: &ContainerLimits,
    clippy_limits: &ContainerLimits,
    options: &mut DiskWeightOptions<'_>,
) -> GateContainerBounds {
    let mut suite_arguments: Vec<String> = shared.to_vec();
    suite_arguments.extend(run_limit_arguments(limits, true, options));
    let mut clippy_arguments: Vec<String> = shared.to_vec();
    clippy_arguments.extend(run_limit_arguments(clippy_limits, true, options));
    return GateContainerBounds {
        suite: suite_arguments,
        clippy: clippy_arguments,
    };
}

/// Sidecar tests for the gate container limits.
#[cfg(test)]
#[path = "container_image_gate_limits_tests.rs"]
mod tests;
