//! What:
//!  Shared sterile fixtures and recording stand-ins for the client death workload tests.
//! Why:
//!  The fixture controls and workload controls need one deterministic process stand-in,
//!  one disposable short-root repository builder and the committed reference document.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-only helpers for fixtures/workload-client-death/workload-client-death.json
//! ```

/// Import the recording worker process and service launcher stand-ins.
/// What:
///     The submodule holds the fake process and the launcher for queued starts.
/// Why:
///     Workload tests exercise real workload code without a wrapper or external process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkerProcess } from './process-fixture.ts';
/// ```
pub mod workload_client_death_check_support;
/// Import the recording service and queued attempt launcher stand-ins.
/// What:
///     The submodule records service stall and resume calls and starts queued attempts.
/// Why:
///     Workload controls pin the queue and service interactions without a live adapter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = { stall() {}, resume() {} };
/// ```
pub mod workload_client_death_test_launcher;
/// Import the recording process stand-in.
/// What:
///     The submodule answers checked queries and simulated attempt starts.
/// Why:
///     Workload controls run without a wrapper or real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = new FakeProcess(behavior);
/// ```
pub mod workload_client_death_test_process;
/// Import the disposable repository and live test service builder.
/// What:
///     The submodule starts the native service helper and builds a scenario repository record.
/// Why:
///     Queued and gc scenarios call the real service stall and resume operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startScenarioService({ root });
/// ```
pub mod workload_client_death_test_repository;

/// Import the JSON value type for the committed corpus.
/// What:
///     `Value` holds the parsed reference document and its subtrees.
/// Why:
///     The controls read captured cases directly from the durable fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;

/// What:
///  Read the committed client death reference fixture.
/// Why:
///  Controls compare scenario metadata,
///  repository options and victim outcomes with the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/workload-client-death/workload-client-death.json', 'utf8'))
/// ```
pub fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../../fixtures/workload-client-death/workload-client-death.json"
    ))
    .expect("the client death fixture is JSON");
}
