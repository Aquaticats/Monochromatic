//! What:
//!  Committed fixture comparison for the gate container run Rust port.
//! Why:
//!  The reference corpus is the durable oracle captured from the TypeScript
//!  before the Rust implementation was written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import './gate-child-reference-corpus.unit.test.ts';
//! ```

use monochromatic_empty_home as _;

/// Shared fixture readers and naming and memory hooks.
#[path = "gate_child_reference_cases/gate_child_fixture_support.rs"]
mod gate_child_fixture_support;

/// Process label and container process fixture comparisons.
#[path = "gate_child_reference_cases/gate_child_process_fixtures.rs"]
mod gate_child_process_fixtures;

/// Run containers and role record fixture comparisons.
#[path = "gate_child_reference_cases/gate_child_run_containers_fixtures.rs"]
mod gate_child_run_containers_fixtures;

/// Container ID file wait and announcement fixture comparisons.
#[path = "gate_child_reference_cases/gate_child_id_file_fixtures.rs"]
mod gate_child_id_file_fixtures;

/// Gate command runner fixture comparisons.
#[path = "gate_child_reference_cases/gate_child_command_runner_fixtures.rs"]
mod gate_child_command_runner_fixtures;

/// Gate container run fixture comparisons.
#[path = "gate_child_reference_cases/gate_child_container_run_fixtures.rs"]
mod gate_child_container_run_fixtures;

/// Constants,
/// cleanup deadline,
/// capture-off and process ordering branch controls.
#[path = "gate_child_reference_cases/gate_child_branch_tests.rs"]
mod gate_child_branch_tests;

/// Bounded run stop control over a descendant the leader left behind.
#[path = "gate_child_reference_cases/gate_child_descendant_stop_tests.rs"]
mod gate_child_descendant_stop_tests;
