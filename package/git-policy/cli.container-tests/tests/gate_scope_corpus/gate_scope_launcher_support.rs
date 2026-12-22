//! Native in-process stand-in for the injected unit-launch operation.

use git_policy_cli_container_tests::gate_scope_run::GateCommandOutcome;
use git_policy_cli_container_tests::gate_scope_unit_launcher::UnitLauncher;
use git_policy_cli_container_tests::gate_verdict_error::NativeGateError;

/// One recorded stand-in launcher with optional refusal and extra standard error.
pub struct FakeUnitLauncher {
    /// The argument array of every start call.
    pub starts: Vec<Vec<String>>,
    /// Whether every start is refused.
    pub fail: bool,
    /// Extra standard error line a queued start prints.
    pub extra_stderr: Option<String>,
}

impl FakeUnitLauncher {
    /// A stand-in that queues every start.
    pub fn accepting() -> Self {
        return Self {
            starts: Vec::new(),
            fail: false,
            extra_stderr: None,
        };
    }

    /// A stand-in that refuses every start.
    pub fn refusing() -> Self {
        return Self {
            starts: Vec::new(),
            fail: true,
            extra_stderr: None,
        };
    }
}

impl UnitLauncher for FakeUnitLauncher {
    fn launch(
        &mut self,
        arguments: &[String],
        _deadline_milliseconds: u64,
    ) -> Result<GateCommandOutcome, NativeGateError> {
        self.starts.push(arguments.to_vec());
        if self.fail {
            return Err(NativeGateError::new(
                "systemd-run --user failed with status 1 and said: Failed to start transient service unit: the stand-in was asked to refuse this start",
            ));
        }
        let mut unit: String = String::from("unknown");
        for argument in arguments {
            if let Some(found) = argument.strip_prefix("--unit=") {
                unit = found.to_string();
            }
        }
        let mut stdout: String = format!("Running as unit: {unit}.service\n");
        stdout.push('\n');
        let stderr: String = self
            .extra_stderr
            .clone()
            .unwrap_or_default();
        return Ok(GateCommandOutcome {
            status: 0,
            stdout,
            stderr,
            timed_out: false,
            problem: None,
        });
    }
}
