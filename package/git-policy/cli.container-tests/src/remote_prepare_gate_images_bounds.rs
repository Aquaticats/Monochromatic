//! What:
//!  The container limits and complete podman run argument arrays a rented gate uses.
//! Why:
//!  The gate's own measured bounds apply on the rented machine too,
//!  with AppArmor unconfined so namespace mounts work,
//!  and disk weight dropped on a kernel that cannot set it.
//!  Captured from `package/git-policy/cli/bin/native-rented-gate-images.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gateBoundsForThisRun(), containerBoundsOf({ includeDiskWeight, syscallProfile })
//! ```

/// What:
/// imports pub crate::container_image_gate_limits::GateLimits.
/// Why:
/// the module keeps each helper it reads named at its boundary.
pub use crate::container_image_gate_limits::GateLimits;
/// What:
/// imports GATE_CONTAINER_CPUS,
/// GateContainerBounds,
/// gate_container_bounds,
/// gate_container_.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::container_image_gate_limits::{
    GATE_CONTAINER_CPUS,
    GateContainerBounds,
    gate_container_bounds,
    gate_container_limits,
    gate_limits_from,
};
/// What:
/// imports monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::LOWE.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::LOWEST_DISK_WEIGHT;
/// What:
/// imports monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::Di.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;
/// What:
/// imports ContainerLimits,
/// ContainerLimitFlag,
/// default_container_limits.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    ContainerLimitFlag,
    default_container_limits,
};

/// What:
///  `GateSyscallProfile` is the seccomp arguments and printed lines a gate run derives.
/// Why:
///  The container bounds prepend the profile's arguments to both containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateSyscallProfile = { readonly arguments: readonly string[]; readonly lines: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateSyscallProfile {
    /// Podman arguments carrying the profile and statement.
    pub arguments: Vec<String>,
    /// Lines printed about the profile.
    pub lines: Vec<String>,
}

/// What:
///  `gate_bounds_for_this_run` returns the gate's measured limits for this run.
/// Why:
///  The suite,
///  Clippy and build bounds come from the gate's own limit module,
///  never the machine's size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateBoundsForThisRun() { return gateLimitsFrom({ given: gateContainerLimits, givenFlags: [] }); }
/// ```
pub fn gate_bounds_for_this_run() -> GateLimits {
    let given: ContainerLimits = gate_container_limits();
    let given_flags: [ContainerLimitFlag; 0] = [];
    return gate_limits_from(&given, &given_flags);
}

/// What:
///  `container_bounds_of` returns both container argument arrays under the gate's bounds.
/// Why:
///  Shared flags,
///  AppArmor and the syscall profile precede each container's own limits,
///  and the disk-weight flag removes both weight arguments when asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerBoundsOf({ includeDiskWeight = true, syscallProfile }): { suite: string[]; clippy: string[] }
/// ```
pub fn container_bounds_of(
    include_disk_weight: bool,
    syscall_profile: &GateSyscallProfile,
    options: &mut DiskWeightOptions<'_>,
) -> GateContainerBounds {
    let bounds: GateLimits = gate_bounds_for_this_run();
    let mut shared: Vec<String> = vec![
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
        String::from("--security-opt"),
        String::from("apparmor=unconfined"),
    ];
    shared.extend(syscall_profile.arguments.iter().cloned());
    let complete: GateContainerBounds = gate_container_bounds(
        shared.as_slice(),
        &bounds.limits,
        &bounds.clippy_limits,
        options,
    );
    if include_disk_weight {
        return complete;
    }
    let mut weight_set: std::collections::BTreeSet<String> =
        std::collections::BTreeSet::new();
    weight_set.insert(format!("--blkio-weight={LOWEST_DISK_WEIGHT}"));
    weight_set.insert(format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}"));
    let mut suite: Vec<String> = Vec::new();
    for argument in complete.suite {
        if !weight_set.contains(&argument) {
            suite.push(argument);
        }
    }
    let mut clippy: Vec<String> = Vec::new();
    for argument in complete.clippy {
        if !weight_set.contains(&argument) {
            clippy.push(argument);
        }
    }
    return GateContainerBounds {
        suite,
        clippy,
    };
}

/// What:
///  `container_bounds_for_this_process` builds both container arguments with process disk-weight defaults.
/// Why:
///  Production callers need no injected DiskWeightOptions.
pub fn container_bounds_for_this_process(
    include_disk_weight: bool,
    syscall_profile: &GateSyscallProfile,
) -> GateContainerBounds {
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions::default();
    return container_bounds_of(include_disk_weight, syscall_profile, &mut options);
}

/// What:
///  `default_gate_limits` returns the gate suite's default limits.
/// Why:
///  Tests that need the default container limits reuse this value.
pub fn default_gate_limits() -> ContainerLimits {
    let mut given: ContainerLimits = default_container_limits();
    given.cpus = GATE_CONTAINER_CPUS as f64;
    return gate_limits_from(&given, &[]).limits;
}
