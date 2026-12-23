//! What:
//!  The public typed inputs of one live gate checks pair run.
//! Why:
//!  The suite and Clippy containers need the checked limits,
//!  run containers,
//!  manifest,
//!  toolchain,
//!  image,
//!  filter,
//!  environment and hooks,
//!  so one struct states the joint contract without loose arguments.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The fields passed to runGateChecks and its two runGateContainer calls.
//! ```

/// Import the ordered child environment map.
///
/// What:
///  `BTreeMap` holds environment names and values in deterministic order;
///  its sibling `HashMap` iterates in arbitrary order.
/// Why:
///  The child environment is passed as one borrowed map to both container clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, string>
/// ```
use std::collections::BTreeMap;

/// Import the checked gate limits record.
///
/// What:
///  `GateLimits` holds the suite,
///  Clippy and build container limit records;
///  its sibling `GateContainerBounds` holds complete argument arrays.
/// Why:
///  This group reads the checked limits without re-deriving the memory and process rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateLimits } from './native-gate-container-limits.ts';
/// ```
use crate::container_image_gate_limits::GateLimits;
/// Import the Clippy toolchain record.
///
/// What:
///  `ClippyToolchain` holds the locked toolchain name and sysroot;
///  its sibling a bare path string would lose the toolchain name.
/// Why:
///  The Clippy container mounts this sysroot and prints its toolchain line elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ClippyToolchain } from './native-gate-clippy-toolchain.ts';
/// ```
use crate::gate_arguments_clippy_toolchain::ClippyToolchain;
/// Import the child naming and memory hook traits.
///
/// What:
///  `GateChildContainerNaming` supplies run identities and lines,
///  and `GateChildMemoryMeter` starts one container watch;
///  their siblings are the concrete identity and measurement modules.
/// Why:
///  The live pair receives both hooks as typed inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // naming and watchMemory callbacks of runGateContainer
/// ```
use crate::gate_child_memory_hook::GateChildMemoryMeter;
/// Import the container naming hook.
///
/// What:
///  `GateChildContainerNaming` supplies each run container's identity and the lines printed about it;
///  its sibling `GateChildMemoryMeter` is imported on the line above and starts the memory watch.
/// Why:
///  the live pair receives both hooks as typed inputs,
///  so a control can name and watch its containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // naming and watchMemory callbacks of runGateContainer
/// ```
use crate::gate_child_naming_hook::GateChildContainerNaming;
/// Import the run containers record.
///
/// What:
///  `GateChildRunContainers` holds the suite and Clippy identities,
///  ID files and role recording methods;
///  its sibling the manifest run container type emits JSON records.
/// Why:
///  Both container requests take their identity and ID file from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateRunContainers } from './native-gate-run-containers.ts';
/// ```
use crate::gate_child_run_containers::GateChildRunContainers;
/// Import the run manifest handle.
///
/// What:
///  `GateRunManifest` records container IDs and writes the evidence manifest;
///  its sibling `GateRunManifestFields` holds the immutable manifest inputs.
/// Why:
///  Each Started event records its container ID through this handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateRunManifest } from './native-gate-run-manifest.ts';
/// ```
use crate::gate_manifest_run_manifest::GateRunManifest;

/// The real inputs of one live gate checks pair run.
///
/// What:
///  `GateLivePairInputs` holds the image,
///  toolchain,
///  optional filter,
///  checked limits,
///  shared Podman flags,
///  run containers,
///  manifest,
///  environment and naming and memory hooks;
///  its sibling a loose argument list would let roles or hooks be omitted.
/// Why:
///  The top-level call builds both container bounds and layers from one typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateLivePairInputs = {
///   image: string; toolchain: ClippyToolchain; filter?: string;
///   limits: GateLimits; shared: readonly string[];
///   run: GateRunContainers; manifest: GateRunManifest;
///   environment?: NodeJS.ProcessEnv;
///   naming: GateChildContainerNaming; memory: GateChildMemoryMeter;
/// };
/// ```
pub struct GateLivePairInputs<'a> {
    /// The modeled image ID passed to both containers.
    pub image: &'a str,
    /// The locked Rust toolchain whose sysroot the Clippy container mounts.
    pub toolchain: &'a ClippyToolchain,
    /// The optional nextest name filter appended to the suite command.
    pub filter: Option<&'a str>,
    /// The checked suite,
    /// Clippy and build limits from the sibling gate limits module.
    pub limits: &'a GateLimits,
    /// The shared Podman flags both containers take before their own limits.
    pub shared: &'a [String],
    /// The run containers whose identities and ID files both clients use.
    pub run: &'a GateChildRunContainers,
    /// The run manifest whose recording callback receives each Started ID.
    pub manifest: &'a GateRunManifest,
    /// The child environment both container clients run in,
    /// or the inherited environment when absent.
    pub environment: Option<&'a BTreeMap<String, String>>,
    /// The naming hook providing run IDs,
    /// identities and printed container lines.
    pub naming: &'a dyn GateChildContainerNaming,
    /// The memory meter started for each container that reports an ID.
    pub memory: &'a dyn GateChildMemoryMeter,
}
