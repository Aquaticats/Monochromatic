//! What:
//!  Integration controls for the client death and lock-gc scenarios.
//! Why:
//!  One test binary holds the shared fixture,
//!  process,
//!  service and disposable-root helpers beside every control that uses them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests for scenario-sigkill-fixture and scenario-lock-gc-fixture
//! ```

use monochromatic_empty_home as _;

/// Import the metadata and repository option controls.
/// What:
///     The module compares captured metadata and seeded options with the Rust port.
/// Why:
///     The committed TypeScript corpus remains the durable oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // metadata and option controls
/// ```
#[path = "workload_client_death_checks/workload_client_death_fixture_checks.rs"]
mod workload_client_death_fixture_checks;
/// Import the future Send control.
/// What:
///     The module checks the public workload future implements `Send`.
/// Why:
///     The coordinator boxes the future in its lifecycle runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Send contract check
/// ```
#[path = "workload_client_death_checks/workload_client_death_future_checks.rs"]
mod workload_client_death_future_checks;
/// Import the lock and gc workload controls.
/// What:
///     The module runs both interference scenarios and compares exits with the live reports.
/// Why:
///     The foreign holder and gc prune need end-to-end workload controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // lock and gc workload controls
/// ```
#[path = "workload_client_death_checks/workload_client_death_lock_gc_checks.rs"]
mod workload_client_death_lock_gc_checks;
/// Import the rejection controls.
/// What:
///     The module checks unknown names and every failed injected boundary.
/// Why:
///     The workload must propagate errors without stub success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // rejection controls
/// ```
#[path = "workload_client_death_checks/workload_client_death_rejection_checks.rs"]
mod workload_client_death_rejection_checks;
/// Import the SIGKILL workload controls.
/// What:
///     The module runs all five kill points and compares exits with the live reports.
/// Why:
///     The kill points need end-to-end workload controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // sigkill workload controls
/// ```
#[path = "workload_client_death_checks/workload_client_death_sigkill_checks.rs"]
mod workload_client_death_sigkill_checks;
/// Import the shared sterile fixtures and recording stand-ins.
/// What:
///     The support module reads the committed corpus and builds fake worker,
///     service and launcher values.
/// Why:
///     Fixture controls and workload controls share one compiled support module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from './workload-client-death-support.ts';
/// ```
#[path = "workload_client_death_test_support/mod.rs"]
mod workload_client_death_test_support;
/// Import the victim outcome controls.
/// What:
///     The module compares captured landed counts and rejection text with the Rust port.
/// Why:
///     The fixture pins expectation names,
///     holds flags and detail sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // victim outcome controls
/// ```
#[path = "workload_client_death_checks/workload_client_death_victim_checks.rs"]
mod workload_client_death_victim_checks;
