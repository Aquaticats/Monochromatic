//! The inert recorded command host for fixture replay.

/// Import the shared captured command outcome.
use git_policy_cli_container_tests::base_image_command_process::CommandOutcome;
/// Import the shared planted-control setting.
use git_policy_cli_mutation::planted_evidence_ensure::PlantedControlSetting;
/// Import the planted-evidence refusal type.
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
/// Import one control record and the full table.
use git_policy_cli_mutation::planted_evidence_record::PlantedControl;
use git_policy_cli_mutation::planted_guards_controls::planted_controls;
/// Import the command host seam and context trait.
use git_policy_cli_mutation::planted_controls_command_host::{
    PlantedControlsCommandHost,
    PlantedControlsContext,
};
/// Import the serial control table runner.
use git_policy_cli_mutation::planted_guards_run_controls::run_planted_controls;
/// Import sorted maps for container indexes and call records.
use std::collections::BTreeMap;
/// Import stream writing for console lines.
use std::io::Write;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import JSON values for the recorded scenario.
use serde_json::Value;
/// Import the disposable directory builder and guard.
use tempfile::{
    Builder,
    TempDir,
};
/// Import recorded answer readers.
use crate::planted_controls_command_fixture::{
    recorded_status,
    recorded_stream,
};
/// Import the inert guard host.
use crate::planted_controls_command_guard_host::TestGuardHost;

/// A disposable test context whose drop removes its directory.
struct TestContext {
    /// Owning temporary directory.
    directory: TempDir,
}

/// Expose the disposable test context path.
impl PlantedControlsContext for TestContext {
    /// Borrow the temporary directory path.
    fn path(&self) -> &Path {
        return self.directory.path();
    }
}

/// Inert command host recording Podman calls and controlling the test scenario.
pub struct TestHost {
    /// Recorded scenario from the fixture case.
    scenario: Value,
    /// Complete planted control table.
    controls: Vec<PlantedControl>,
    /// Parent folder for disposable contexts.
    context_base: PathBuf,
    /// Next stand-in container index.
    next_container: usize,
    /// Stand-in container identifier to control index.
    containers: BTreeMap<String, usize>,
    /// Every Podman argument array in call order.
    calls: Vec<Vec<String>>,
    /// Path of the context created by the latest context call.
    last_context_path: Option<String>,
}

/// Build and inspect one inert command host.
impl TestHost {
    /// Create a host over a scenario and context parent.
    pub fn new(
        scenario: Value,
        context_base: PathBuf,
    ) -> TestHost {
        return TestHost {
            scenario,
            controls: planted_controls(),
            context_base,
            next_container: 0,
            containers: BTreeMap::new(),
            calls: Vec::new(),
            last_context_path: None,
        };
    }

    /// Borrow every recorded Podman call.
    pub fn calls(&self) -> &[Vec<String>] {
        return self.calls.as_slice();
    }

    /// Borrow the latest context path when one was created.
    pub fn last_context_path(&self) -> Option<&str> {
        return self.last_context_path.as_deref();
    }
}

/// Implement the command host over recorded scenario answers.
impl PlantedControlsCommandHost for TestHost {
    /// Answer the image inspection call from the scenario.
    fn run_podman(
        &mut self,
        args: &[String],
    ) -> Result<CommandOutcome, PlantedEvidenceError> {
        self.calls.push(args.to_vec());
        let answer: &Value = match self.scenario.get("imageInspect") {
            Some(found) => found,
            None => {
                return Err(PlantedEvidenceError::verification(
                    "podman image failed (status 99, signal none). unexpected podman image inspect\n",
                ));
            }
        };
        let status: i32 = recorded_status(answer);
        let stdout: String = recorded_stream(answer, "stdout");
        let stderr: String = recorded_stream(answer, "stderr");
        if status != 0 {
            return Err(PlantedEvidenceError::verification(format!(
                "podman image failed (status {status}, signal none). {stderr}"
            )));
        }
        return Ok(CommandOutcome {
            status: Some(status),
            signal: None,
            stdout,
            stderr,
        });
    }

    /// Create one disposable context under the test context parent.
    fn create_context(
        &mut self,
        prefix: &str,
    ) -> Result<Box<dyn PlantedControlsContext>, PlantedEvidenceError> {
        // What:     `get("context")` reads an optional scenario field, and `and_then(Value::as_str)`
        //           turns it into text only when it is a JSON string. `Some("refused")` is that text being present.
        // Why:      A test asks this host to stand for a shared build folder that cannot be used,
        //           without touching the real one that parallel tests use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (scenario.context === 'refused') throw fromIo(permissionDenied);
        // ```
        if self.scenario.get("context").and_then(Value::as_str) == Some("refused") {
            // Refuse the way the operating system refuses a folder another account owns.
            return Err(PlantedEvidenceError::from_io(&std::io::Error::from(
                std::io::ErrorKind::PermissionDenied,
            )));
        }
        let directory = match Builder::new()
            .prefix(prefix)
            .tempdir_in(self.context_base.as_path())
        {
            Ok(created) => created,
            Err(error) => return Err(PlantedEvidenceError::from_io(&error)),
        };
        self.last_context_path = Some(directory.path().to_string_lossy().into_owned());
        return Ok(Box::new(TestContext {
            directory,
        }));
    }

    /// Run the planted controls through the inert guard host.
    fn run_planted_controls(
        &mut self,
        setting: &PlantedControlSetting,
        stdout: &mut dyn Write,
    ) -> Result<(), PlantedEvidenceError> {
        let TestHost {
            scenario,
            controls,
            next_container,
            containers,
            calls,
            ..
        } = self;
        let mut guard_host: TestGuardHost<'_> = TestGuardHost {
            scenario: &*scenario,
            controls: controls.as_slice(),
            next_container,
            containers,
            calls,
            stdout,
        };
        return run_planted_controls(&mut guard_host, setting);
    }
}
