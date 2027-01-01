//! What:
//!  Replays the committed fake command records,
//!  printed outcomes and generated unit files of both service-manager proofs against the Rust port.
//! Why:
//!  The captured TypeScript run is the durable behavioral oracle;
//!  the Rust proof must preserve command words,
//!  rejection paths,
//!  verdicts and generated unit text without starting any real container or service manager.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await replayServiceRuns(); await replayInstallRuns(); await replayMachineCommands();
//! ```

use monochromatic_empty_home as _;

#[path = "service_manager_proof_records_support/mod.rs"]
mod support;

#[path = "service_manager_proof_records_support/records_helpers.rs"]
mod records_helpers;

#[path = "service_manager_proof_records_support/fake_script_answers.rs"]
mod fake_script_answers;

#[path = "service_manager_proof_records_support/fake_command_runner.rs"]
mod fake_command_runner;

#[path = "service_manager_proof_records_support/replay.rs"]
mod replay;

#[path = "service_manager_proof_records_support/machine_replay.rs"]
mod machine_replay;

use crate::machine_replay::{
    generated_unit_files_match_fixture,
    replay_machine_commands,
};
use crate::replay::{
    replay_install_runs,
    replay_service_runs,
};

#[test]
fn replays_every_captured_reload_proof_run() {
    replay_service_runs();
}

#[test]
fn replays_every_captured_install_proof_run() {
    replay_install_runs();
}

#[test]
fn replays_captured_machine_retry_and_stop_commands() {
    replay_machine_commands();
}

#[test]
fn materializes_generated_unit_files_in_disposable_folders() {
    generated_unit_files_match_fixture();
}
