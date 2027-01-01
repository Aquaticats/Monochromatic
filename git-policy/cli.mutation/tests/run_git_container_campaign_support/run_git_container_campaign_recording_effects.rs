//! Local inert effects for isolated Git container campaign workflow cases.
//!
//! What:
//!  Records console lines,
//!  unit inspection,
//!  control calls and run modes while delegating gate proof to the production reader.
//! Why:
//!  The fixture replay never invokes Podman,
//!  systemd or a planted control run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // local inert stand-ins for runPlantedControls and inspectUnit
//! ```

/// Import the shared container limits and unit state.
use git_policy_cli_container_tests::gate_proof::ExecutionLimits;
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
/// Import the planted control setting and record.
use git_policy_cli_mutation::planted_evidence_ensure::PlantedControlSetting;
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
use git_policy_cli_mutation::planted_evidence_record::PlantedControl;
/// Import the production effects and its trait.
use git_policy_cli_mutation::run_git_container_campaign_effects::{
    GitContainerCampaignEffects,
    NativeGitContainerCampaignEffects,
};
/// Import the JSON value type for parsing the run mode.
use serde_json::Value;
/// Import sorted maps,
/// mutexes and shared references.
use std::collections::BTreeMap;
use std::sync::{
    Arc,
    Mutex,
};

/// How the local control-run stand-in answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunMode {
    /// Fail when the runner is called.
    Unused,
    /// Succeed without touching any container.
    Success,
    /// Fail with the captured stand-in message.
    Fail,
}

/// Read the run mode of one fixture case.
pub fn run_mode_of(input: &Value) -> RunMode {
    return match input["runMode"].as_str() {
        Some("unused") | None => RunMode::Unused,
        Some("success") => RunMode::Success,
        Some("fail") => RunMode::Fail,
        Some(_other) => RunMode::Unused,
    };
}

/// Mutable records one isolated workflow case observes.
pub struct RecordingState {
    /// Console lines emitted through effects.
    pub lines: Mutex<Vec<String>>,
    /// Console error lines emitted through effects.
    pub errors: Mutex<Vec<String>>,
    /// Unit states answered by the local inspector.
    pub inspect: Mutex<BTreeMap<String, UnitState>>,
    /// Unit names inspected in call order.
    pub inspect_calls: Mutex<Vec<String>>,
    /// Planted control settings the local runner received.
    pub run_calls: Mutex<Vec<PlantedControlSetting>>,
}

/// Methods that construct and update one recording state.
impl RecordingState {
    /// Start a state with the fixture's unit answers.
    pub fn new(inspect: BTreeMap<String, UnitState>) -> RecordingState {
        return RecordingState {
            lines: Mutex::new(Vec::new()),
            errors: Mutex::new(Vec::new()),
            inspect: Mutex::new(inspect),
            inspect_calls: Mutex::new(Vec::new()),
            run_calls: Mutex::new(Vec::new()),
        };
    }

    /// Replace the unit answers used after the before-build step.
    pub fn set_inspect(
        &self,
        inspect: BTreeMap<String, UnitState>,
    ) {
        *self.inspect.lock().expect("inspect state lock") = inspect;
    }

    /// Copy the lines emitted so far.
    pub fn lines_snapshot(&self) -> Vec<String> {
        return self.lines.lock().expect("lines lock").clone();
    }

    /// Copy the error lines emitted so far.
    pub fn errors_snapshot(&self) -> Vec<String> {
        return self.errors.lock().expect("errors lock").clone();
    }

    /// Copy the unit names inspected so far.
    pub fn inspect_calls_snapshot(&self) -> Vec<String> {
        return self
            .inspect_calls
            .lock()
            .expect("inspect call lock")
            .clone();
    }

    /// Copy the planted control settings run so far.
    pub fn run_calls_snapshot(&self) -> Vec<PlantedControlSetting> {
        return self.run_calls.lock().expect("run call lock").clone();
    }
}

/// Local inert effects over a shared recording state.
pub struct RecordingEffects {
    /// Shared records the test reads after each step.
    pub state: Arc<RecordingState>,
    /// Small fixture controls table.
    pub controls: Vec<PlantedControl>,
    /// Fixture harness identity.
    pub harness: String,
    /// How the local control runner answers.
    pub run_mode: RunMode,
}

/// Implement the workflow effects with local inert stand-ins.
impl GitContainerCampaignEffects for RecordingEffects {
    /// Answer the fixture controls table.
    fn controls(&self) -> Vec<PlantedControl> {
        return self.controls.clone();
    }

    /// Answer the fixture harness identity.
    fn harness(&self) -> String {
        return self.harness.clone();
    }

    /// Answer a configured unit state and record the inspection.
    fn inspect_unit(
        &self,
        unit: &str,
    ) -> Result<UnitState, PlantedEvidenceError> {
        self.state
            .inspect_calls
            .lock()
            .expect("inspect call lock")
            .push(String::from(unit));
        let inspect = self.state.inspect.lock().expect("inspect state lock");
        return Ok(match inspect.get(unit) {
            Some(found) => found.clone(),
            None => UnitState {
                state: String::new(),
                invocation: String::new(),
            },
        });
    }

    /// Record one control run and answer by the configured mode.
    fn run_planted_controls(
        &self,
        setting: &PlantedControlSetting,
    ) -> Result<(), PlantedEvidenceError> {
        self.state
            .run_calls
            .lock()
            .expect("run call lock")
            .push(setting.clone());
        return match self.run_mode {
            RunMode::Unused => Err(PlantedEvidenceError::run(
                "runPlantedControls stand-in was called unexpectedly",
            )),
            RunMode::Success => Ok(()),
            RunMode::Fail => Err(PlantedEvidenceError::run("stand-in planted run failed")),
        };
    }

    /// Delegate the gate proof decision to the production reader.
    fn gate_proof(
        &self,
        evidence_root: &str,
        image: &str,
        limits: &ExecutionLimits,
    ) -> Result<Vec<String>, PlantedEvidenceError> {
        return NativeGitContainerCampaignEffects.gate_proof(evidence_root, image, limits);
    }

    /// Record one console line.
    fn log_line(
        &self,
        line: &str,
    ) {
        self.state
            .lines
            .lock()
            .expect("lines lock")
            .push(String::from(line));
    }

    /// Record one console error line.
    fn error_line(
        &self,
        line: &str,
    ) {
        self.state
            .errors
            .lock()
            .expect("errors lock")
            .push(String::from(line));
    }
}
