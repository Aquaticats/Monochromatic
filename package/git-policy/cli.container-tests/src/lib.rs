//! Git wrapper release checks,
//! test images and gate evidence.
//!
//! Uses the same process supervisor as the Git wrapper to run verification commands.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// What:
///  The one error a refused gate command line carries.
/// Why:
///  Every option refusal throws this class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { RentedMachineError } from './native-rented-machine-error.ts';
/// ```
pub mod rented_options_rented_machine_error;

/// What:
///  ECMAScript whitespace,
///  number parsing and number text helpers used by the gate readers.
/// Why:
///  Captured TypeScript output follows JavaScript text and number rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // text.trim(); Number(word); Number.isSafeInteger(value); String(number);
/// ```
pub(crate) mod rented_options_javascript_text;

/// What:
///  The gate end mark shared by the timeline and summary readers.
/// Why:
///  Both readers locate the gate's own end line by this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GATE_END_MARK } from './native-rented-gate-script.ts';
/// ```
pub mod rented_options_shared_constants;

/// What:
///  The five backend kinds the sizing and image functions branch on.
/// Why:
///  Their behavior depends on the kind and on nothing else of a guest backend record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { GuestBackendKind } from './mvm-guest-backend.ts';
/// ```
pub mod rented_options_guest_backend_kind;

/// What:
///  The hundredth-second rounding shared by the timeline and summary.
/// Why:
///  Printed stage lengths follow JavaScript rounding of millisecond spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { secondsRounded } from './native-rented-gate-step.ts';
/// ```
pub mod rented_options_step_seconds;

/// What:
///  The readers for timestamped gate log lines and machine samples.
/// Why:
///  Timeline and summary consumers work on these parsed records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { timedLinesOf, machineSamplesOf } from './native-rented-gate-log-lines.ts';
/// ```
pub mod rented_options_log_lines;

/// What:
///  The gate's image-build,
///  compile,
///  suite and Clippy spans and highest memory reading.
/// Why:
///  The summary prints each stage or says it is not shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateStagesOf, highestMemoryMibOf } from './native-rented-gate-timeline.ts';
/// ```
pub mod rented_options_timeline;

/// What:
///  The machine size,
///  flavor verdict and size line of a rented gate call.
/// Why:
///  Sizing floors and backend flavor refusals are pure configuration decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateMachineVcpusOf, gateMachineSizeWords, ovhFlavorInEffect, gateFlavorVerdict, gateMachineSizeLineOf } from './native-rented-gate-machine-size.ts';
/// ```
pub mod rented_options_machine_size;

/// What:
///  The catalogue image and kernel lines of a rented gate machine.
/// Why:
///  Image choice and printed reason depend only on the backend kind and machine name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateMachineCreateWords, gateMachineImageLineOf, gateMachineKernelLineOf } from './native-rented-gate-machine-image.ts';
/// ```
pub mod rented_options_machine_image;

/// What:
///  The rented gate option parser,
///  prefix validation and machine name verdict.
/// Why:
///  Every refusal is decided before a provider or machine is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { rentedGateOptionsOf, gatePrefixVerdict, gateNameVerdict } from './native-rented-gate-options.ts';
/// ```
pub mod rented_options_command_line;

/// What:
///  The reader for controls a gate log names as not run.
/// Why:
///  The summary reports them without counting any as passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // notRunControlLinesFromLinesOf and notRunControlLinesOf in './native-rented-gate-summary.ts';
/// ```
pub mod rented_options_not_run_controls;

/// What:
///  The gate report lines for stages,
///  wall time,
///  status,
///  controls and log tail.
/// Why:
///  A reader compares these lines across runs and fixtures record their exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateStatusLineOf, stageLinesOf, pidNamespaceControlLinesOf, pidNamespaceControlsRan, notRunControlLinesFromLinesOf, notRunControlLinesOf, gateTailOf } from './native-rented-gate-summary.ts';
/// ```
pub mod rented_options_summary;

/// What:
///  Unit controls for JavaScript text rules,
///  extra option branches and memory filtering.
/// Why:
///  These branches are exercised directly where the recorded corpus has no case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // direct assertions over the pure rented gate helpers
/// ```
#[cfg(test)]
#[path = "rented_options_tests.rs"]
mod rented_options_tests;
