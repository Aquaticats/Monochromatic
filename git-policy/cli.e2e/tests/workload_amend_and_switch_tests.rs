//! What:
//!  Captured-case controls for the amend and branch-switch Rust workloads.
//! Why:
//!  The committed TypeScript corpus pins repository options,
//!  seeded path bytes,
//!  expectations,
//!  rejections,
//!  ledger records and invocations before the TypeScript is removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compare scenario-baseline-amend-fixture.ts and scenario-amend-switch-fixture.ts
//! // with fixtures/workload-amend-and-switch
//! ```

use monochromatic_empty_home as _;

/// Load the shared support modules for fixture replay.
/// What:
///     `workload_amend_and_switch_support` owns fixture reading,
///     normalization,
///     repository setup and stand-ins.
/// Why:
///     One support module keeps the test files under the package line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './workload_amend_and_switch_support/mod.ts';
/// ```
mod workload_amend_and_switch_support;

/// Include repository option and current-service report controls.
/// What:
///     These tests compare captured option sets,
///     unknown names and live report digests and exits.
/// Why:
///     Options and seeded bytes are the live suite's comparison oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './workload-amend-and-switch-options-and-reports-cases.ts';
/// ```
#[path = "workload_amend_and_switch_cases/workload_amend_and_switch_options_and_reports_cases.rs"]
mod options_and_reports_cases;

/// Include captured workload replay controls.
/// What:
///     This test replays every captured success and rejection case through the Rust workload.
/// Why:
///     The TypeScript corpus is the durable oracle for expectations,
///     ledger records and invocations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './workload-amend-and-switch-workload-replay-cases.ts';
/// ```
#[path = "workload_amend_and_switch_cases/workload_amend_and_switch_workload_replay_cases.rs"]
mod workload_replay_cases;

/// Include unknown scenario name rejection for the run entry.
/// What:
///     This test checks that an unknown run name fails before any command.
/// Why:
///     Unknown names must be rejected instead of running another workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './workload-amend-and-switch-unknown-name-cases.ts';
/// ```
#[path = "workload_amend_and_switch_cases/workload_amend_and_switch_unknown_name_cases.rs"]
mod unknown_name_cases;
