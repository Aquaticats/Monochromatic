//! Production effects and the typed integration point of the Git container mutation campaign.
//!
//! What:
//!  Supplies the planted controls table,
//!  harness identity,
//!  control runner,
//!  unit inspection,
//!  gate proof lookup and line output.
//! Why:
//!  Fixture tests replay the workflow with local inert stand-ins while production uses the existing modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runCampaign } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
//! ```

/// Import the planted control setting record.
use crate::planted_evidence_ensure::PlantedControlSetting;
/// Import the planted evidence refusal type.
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the planted control record.
use crate::planted_evidence_record::PlantedControl;
/// Import the complete planted controls table.
use crate::planted_guards_controls::planted_controls;
/// Import the production planted guard host.
use crate::planted_guards_host::NativePlantedGuardHost;
/// Import the serial planted controls runner.
use crate::planted_guards_run_controls::run_planted_controls;
/// Import the compiled planted harness identity.
use crate::planted_proof_identity::running_planted_harness_id;
/// Import the planted controls unit state record and reader.
use crate::planted_units_control_unit::{
    UnitState,
    inspect_unit,
};
/// Import the shared container execution limits and gate proof lookup.
use git_policy_cli_container_tests::gate_proof::{
    ExecutionLimits,
    GateProofError,
    passing_gate_evidence,
};
/// Import standard stream writing for captured console lines.
use std::io::Write;
/// Import borrowed path construction for the gate evidence root.
use std::path::Path;

/// External effects the workflow hooks use.
///
/// What:
///  One typed seam for controls,
///  harness,
///  inspection,
///  control runs,
///  gate proof and line output.
/// Why:
///  Production reaches the existing shared modules while tests supply local inert stand-ins.
pub trait GitContainerCampaignEffects: Send + Sync {
    /// Answer the planted controls table used for keys and recorded passes.
    fn controls(&self) -> Vec<PlantedControl>;
    /// Answer the identity of the runner and judge.
    fn harness(&self) -> String;
    /// Ask what systemd reports about one unit.
    fn inspect_unit(
        &self,
        unit: &str,
    ) -> Result<UnitState, PlantedEvidenceError>;
    /// Run the planted controls for one setting.
    fn run_planted_controls(
        &self,
        setting: &PlantedControlSetting,
    ) -> Result<(), PlantedEvidenceError>;
    /// Look for a gate evidence record proving the image under the campaign limits.
    fn gate_proof(
        &self,
        evidence_root: &str,
        image: &str,
        limits: &ExecutionLimits,
    ) -> Result<Vec<String>, PlantedEvidenceError>;
    /// Emit one console output line.
    fn log_line(
        &self,
        line: &str,
    );
    /// Emit one console error line.
    fn error_line(
        &self,
        line: &str,
    );
}

/// Production effects backed by the existing repository modules.
///
/// What:
///  Unit value whose methods call the real planted controls,
///  inspector and gate proof readers.
/// Why:
///  The executable uses the same workflow composition as the fixture replay.
#[derive(Debug, Clone, Copy, Default)]
pub struct NativeGitContainerCampaignEffects;

/// Borrow the shared gate proof decision with its error converted to the planted refusal shape.
fn gate_proof_with(
    evidence_root: &str,
    image: &str,
    limits: &ExecutionLimits,
) -> Result<Vec<String>, PlantedEvidenceError> {
    let found = passing_gate_evidence(Path::new(evidence_root), image, limits);
    return match found {
        Ok(Some(path)) => Ok(vec![path.to_string_lossy().into_owned()]),
        Ok(None) => Ok(Vec::new()),
        Err(GateProofError::ContainerLimits {
            error,
        }) => Err(PlantedEvidenceError::tooling(error.message())),
        Err(GateProofError::EvidenceRoot {
            error,
        }) => Err(PlantedEvidenceError::from_io(&error)),
    };
}

/// Implement the production effects over the existing shared modules.
impl GitContainerCampaignEffects for NativeGitContainerCampaignEffects {
    /// Return the complete planted control table.
    fn controls(&self) -> Vec<PlantedControl> {
        return planted_controls();
    }

    /// Return the compiled harness identity.
    fn harness(&self) -> String {
        return running_planted_harness_id();
    }

    /// Read the unit state from the shared unit inspector and keep its refusal.
    fn inspect_unit(
        &self,
        unit: &str,
    ) -> Result<UnitState, PlantedEvidenceError> {
        return inspect_unit(unit);
    }

    /// Run the serial planted controls through the shared host over standard output.
    fn run_planted_controls(
        &self,
        setting: &PlantedControlSetting,
    ) -> Result<(), PlantedEvidenceError> {
        let stdout_handle = std::io::stdout();
        let mut stdout = stdout_handle.lock();
        let mut host = NativePlantedGuardHost::new(&mut stdout);
        return run_planted_controls(&mut host, setting);
    }

    /// Ask the shared gate proof reader for a proving gate directory.
    fn gate_proof(
        &self,
        evidence_root: &str,
        image: &str,
        limits: &ExecutionLimits,
    ) -> Result<Vec<String>, PlantedEvidenceError> {
        return gate_proof_with(evidence_root, image, limits);
    }

    /// Write one console line to standard output.
    fn log_line(
        &self,
        line: &str,
    ) {
        let stdout_handle = std::io::stdout();
        let mut stdout = stdout_handle.lock();
        let _written: std::io::Result<()> = writeln!(stdout, "{line}");
    }

    /// Write one console line to standard error.
    fn error_line(
        &self,
        line: &str,
    ) {
        let stderr_handle = std::io::stderr();
        let mut stderr = stderr_handle.lock();
        let _written: std::io::Result<()> = writeln!(stderr, "{line}");
    }
}
