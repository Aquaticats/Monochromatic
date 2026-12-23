//! What:
//!  The gate's suite and Clippy checks bound to the workflow's run containers,
//!  manifest and complete bounds.
//! Why:
//!  The workflow computes one pair of bounds for both the manifest and the containers,
//!  so it binds the existing pair layers itself instead of letting
//!  a second bounds computation probe the disk weight again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await runGateChecks({ testRun, clippyRun })
//! ```

/// Import the ordered environment map.
use std::collections::BTreeMap;

/// Import the disk weight options record for bounds building.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;
/// Import the Clippy toolchain record.
use crate::gate_arguments_clippy_toolchain::ClippyToolchain;
/// Import the check pair runner and its options.
use crate::gate_checks_pair::{
    GateChecksOptions,
    run_gate_checks,
};
/// Import the child run containers.
use crate::gate_child_run_containers::GateChildRunContainers;
/// Import the complete bounds builder and records.
use crate::container_image_gate_limits::{
    GateContainerBounds,
    GateLimits,
    gate_container_bounds,
};
/// Import the syscall profile arguments record.
use crate::gate_profile_records::GateSyscallProfile;
/// Import the live pair input record,
/// layers,
/// naming and memory adapters.
use crate::gate_live_pair_inputs::GateLivePairInputs;
/// Import the pair layers that run both real containers.
///
/// What:
///     `GateLivePairLayers` runs the test and Clippy container pair with the bounds the workflow already computed;
///     its sibling a fresh bounds computation would probe the disk weight again.
/// Why:
///     the workflow binds one pair of bounds for both its manifest and its containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GateLivePairLayers } from './gate-live-pair-layers.ts';
/// ```
use crate::gate_live_pair_layers::GateLivePairLayers;
/// Import the production memory meter.
///
/// What:
///     `GateLivePairMemoryMeter` is the zero-sized memory meter the live pair watches each child container with;
///     its sibling a test meter would report made-up memory figures.
/// Why:
///     the pair's container memory bounds are enforced through the real cgroup watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GateLivePairMemoryMeter } from './gate-live-pair-memory.ts';
/// ```
use crate::gate_live_pair_memory::GateLivePairMemoryMeter;
/// Import the production naming adapter of the child hook.
///
/// What:
///     `GateLivePairNaming` names the containers the pair runs by their role;
///     its sibling a fixed name would collide with another run's container.
/// Why:
///     the manifest records each container ID under the role name the pair gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GateLivePairNaming } from './gate-live-pair-naming.ts';
/// ```
use crate::gate_live_pair_naming::GateLivePairNaming;
/// Import the run manifest handle.
use crate::gate_manifest_run_manifest::GateRunManifest;
/// Import the workflow refusal type.
use crate::test_container_workflow_error::TestContainerWorkflowError;

/// What:
///  The shared Podman flags both gate containers take before their own limits.
/// Why:
///  The suite and Clippy bounds both start with removal,
///  init,
///  no network and the seccomp profile arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sharedLimits = ['--rm', '--init', '--network=none', ...syscallProfile.arguments];
/// ```
pub fn shared_gate_container_limits(profile: &GateSyscallProfile) -> Vec<String> {
    let mut shared: Vec<String> = vec![
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
    ];
    shared.extend(profile.arguments.iter().cloned());
    return shared;
}

/// Build the suite and Clippy bounds once for the manifest and both runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bounds = gateContainerBounds({ shared, limits, clippyLimits });
/// ```
pub fn test_container_workflow_bounds(
    shared: &[String],
    limits: &GateLimits,
    disk_weight_options: &mut DiskWeightOptions<'_>,
) -> GateContainerBounds {
    return gate_container_bounds(
        shared,
        &limits.limits,
        &limits.clippy_limits,
        disk_weight_options,
    );
}

/// What:
///  Every input one workflow check pair run needs.
/// Why:
///  One borrowed record joins the built image,
///  toolchain,
///  filter,
///  limits,
///  run containers,
///  manifest,
///  bounds and output sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckRun = { image; toolchain; filter; limits; shared; run; manifest; bounds; print };
/// ```
pub struct TestContainerWorkflowChecksInput<'a> {
    /// Content-addressed ID of the tested image.
    pub image: &'a str,
    /// Locked Clippy toolchain and mounted sysroot.
    pub toolchain: &'a ClippyToolchain,
    /// Optional nextest name filter.
    pub filter: Option<&'a str>,
    /// Checked gate limits.
    pub limits: &'a GateLimits,
    /// Shared Podman flags before each container's limits.
    pub shared: &'a [String],
    /// Child run containers receiving each started ID.
    pub run: &'a GateChildRunContainers,
    /// Manifest recording each started ID.
    pub manifest: &'a GateRunManifest,
    /// Complete suite and Clippy bounds.
    pub bounds: &'a GateContainerBounds,
    /// Complete child environment for both container clients.
    pub environment: &'a BTreeMap<String, String>,
    /// Pair deadline and stop grace.
    pub options: GateChecksOptions,
    /// Receives every line the pair and its containers print.
    pub print: &'a mut dyn FnMut(&str),
}

/// Start both gate containers through the live pair layers and judge them.
///
/// What:
///  builds the live pair input record from the workflow's bound values,
///  runs the existing pair layer implementation with the already computed bounds,
///  and forwards its refusals as workflow errors.
/// Why:
///  Both checks must run beside each other and record IDs before their callbacks return,
///  without probing the disk weight twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runChecks(input) {
///   const layers = { testRun, clippyRun };
///   await runGateChecks(layers);
/// }
/// ```
pub async fn run_test_container_workflow_checks(
    input: &mut TestContainerWorkflowChecksInput<'_>,
) -> Result<(), TestContainerWorkflowError> {
    let naming = GateLivePairNaming;
    let memory = GateLivePairMemoryMeter;
    let pair_inputs = GateLivePairInputs {
        image: input.image,
        toolchain: input.toolchain,
        filter: input.filter,
        limits: input.limits,
        shared: input.shared,
        run: input.run,
        manifest: input.manifest,
        environment: Some(input.environment),
        naming: &naming,
        memory: &memory,
    };
    let layers = GateLivePairLayers::new(&pair_inputs, input.bounds.clone(), input.print);
    let mut collect = |line: &str| {
        layers.push_printed_line(line);
    };
    match run_gate_checks(&layers, input.options, &mut collect).await {
        Ok(()) => return Ok(()),
        Err(error) => {
            return Err(TestContainerWorkflowError::Checks(error));
        }
    }
}
