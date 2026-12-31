//! Nextest target that replays the captured gate manifest fixture cases.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gate manifest reference fixture tests
//! ```

use monochromatic_empty_home as _;

#[path = "gate_manifest_fixture_support/mod.rs"]
mod gate_manifest_fixture_support;

#[path = "gate_manifest_fixture_cases/gate_manifest_constants_cases.rs"]
mod gate_manifest_constants_cases;
#[path = "gate_manifest_fixture_cases/gate_manifest_evidence_cases.rs"]
mod gate_manifest_evidence_cases;
#[path = "gate_manifest_fixture_cases/gate_manifest_paths_cases.rs"]
mod gate_manifest_paths_cases;
#[path = "gate_manifest_fixture_cases/gate_manifest_proof_compat_cases.rs"]
mod gate_manifest_proof_compat_cases;
#[path = "gate_manifest_fixture_cases/gate_manifest_run_cases.rs"]
mod gate_manifest_run_cases;
#[path = "gate_manifest_fixture_cases/gate_manifest_writer_cases.rs"]
mod gate_manifest_writer_cases;
#[path = "gate_manifest_fixture_cases/gate_manifest_writes_cases.rs"]
mod gate_manifest_writes_cases;
