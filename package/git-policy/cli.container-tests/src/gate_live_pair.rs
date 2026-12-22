//! What:
//!  The top-level live gate checks pair call that binds the check layers to the
//!  actual gate container runner.
//! Why:
//!  The TypeScript task starts both gate containers through `runGateChecks`,
//!  records each Started ID in the run manifest and prints the pair lines;
//!  this module is the Rust equivalent call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runGateChecks({
//!   testRun: (deadlineMilliseconds) => runGateContainer({ /* suite */ }),
//!   clippyRun: (deadlineMilliseconds) => runGateContainer({ /* clippy */ }),
//! });
//! ```

/// Import the disk weight options for the shared container limit builder.
///
/// What:
///  `DiskWeightOptions` holds the injected environment and cgroup inputs
///  of the shared mutation engine's container options;
///  its sibling the mutation option defaults use the process environment.
/// Why:
///  The top-level call builds the complete staged container bounds from the
///  checked limits and shared flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DiskWeightOptions } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;

/// Import the complete suite and Clippy bounds record and builder.
///
/// What:
///  `GateContainerBounds` holds the complete Podman argument arrays for both roles;
///  `gate_container_bounds` appends each role's checked limits to the shared flags.
/// Why:
///  The pair layers receive complete bounds rather than re-deriving them per role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateContainerBounds } from './native-gate-container-limits.ts';
/// ```
use crate::container_image_gate_limits::{
    GateContainerBounds,
    gate_container_bounds,
};
/// Import the pair refusal type.
///
/// What:
///  `NativeVerificationError` carries the joined failure sentences of the pair;
///  its sibling the gate command refusal belongs to CLI gate operations.
/// Why:
///  The top-level call returns the refusal the TypeScript pair throws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::gate_checks_error::NativeVerificationError;
/// Import the check pair runner and options.
///
/// What:
///  `run_gate_checks` starts both check layers before awaiting either and judges
///  them under the deadline and stop grace;
///  `GateChecksOptions` holds those two bounds.
/// Why:
///  The live pair uses the sibling pair runner instead of duplicating its bounds
///  or failure wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateChecks } from './native-gate-checks.ts';
/// ```
use crate::gate_checks_pair::{
    GateChecksOptions,
    run_gate_checks,
};
/// Import the layers implementation.
///
/// What:
///  `GateLivePairLayers` implements the check layer trait over the actual
///  `run_gate_container` calls;
///  its sibling the input record supplies the real run values.
/// Why:
///  The top-level call constructs these layers and passes them to the pair runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const layers = { testRun, clippyRun };
/// ```
use crate::gate_live_pair_layers::GateLivePairLayers;

/// Re-export the public input contract of the live pair.
pub use crate::gate_live_pair_inputs::GateLivePairInputs;
/// Re-export the production memory meter adapter.
pub use crate::gate_live_pair_memory::GateLivePairMemoryMeter;
/// Re-export the production naming adapter.
pub use crate::gate_live_pair_naming::GateLivePairNaming;

/// Run the live gate checks pair for one real run.
///
/// What:
///  builds the complete container bounds from the checked limits and shared flags,
///  starts both real container layers through `run_gate_checks`,
///  and forwards every collected line to `print`;
///  its sibling `run_gate_checks` is the generic seam with injected layers.
/// Why:
///  One call binds the actual container runner,
///  the run manifest recording callbacks and the printed pass or refusal lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runGateChecks({ testRun, clippyRun }, options);
/// ```
pub async fn run_gate_live_pair(
    inputs: &GateLivePairInputs<'_>,
    disk_weight_options: &mut DiskWeightOptions<'_>,
    options: GateChecksOptions,
    print: &mut dyn FnMut(&str),
) -> Result<(), NativeVerificationError> {
    let bounds: GateContainerBounds = gate_container_bounds(
        inputs.shared,
        &inputs.limits.limits,
        &inputs.limits.clippy_limits,
        disk_weight_options,
    );
    let layers = GateLivePairLayers::new(inputs, bounds);
    let mut collect_print = |line: &str| {
        layers.push_printed_line(line);
    };
    let outcome: Result<(), NativeVerificationError> =
        run_gate_checks(&layers, options, &mut collect_print).await;
    let collected: Vec<String> = layers.take_lines();
    for line in collected {
        print(line.as_str());
    }
    return outcome;
}
