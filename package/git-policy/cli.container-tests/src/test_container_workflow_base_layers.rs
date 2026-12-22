//! What:
//!  The production execution layer the workflow's base image helper calls,
//!  with one explicit child environment for every base image command.
//! Why:
//!  The shared LiveBase inherits the process environment for pull and inspect,
//!  while the workflow tests hand a local environment whose `PATH` holds only
//!  inert stand-ins;
//!  this layer passes that environment to every base command
//!  and delegates build-context creation to the shared LiveBase.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const layers = { runCommand: (request) => runCommand({ ...request, env }), createNativeContext };
//! ```

/// Import the ordered environment map for explicit child environments.
use std::collections::BTreeMap;
/// Import the wait duration for a bounded base command.
use std::time::Duration;

/// Import the existing bounded command runner and its records.
use crate::base_image_command_process::{
    CommandOutcome,
    CommandRequest,
    run_command,
};
/// Import the verification refusal the test base layer returns.
use crate::gate_checks_error::NativeVerificationError;
/// Import the test base layer trait,
/// input and answer records.
use crate::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
};
/// Import the shared live context maker.
use crate::gate_live_base::LiveBase;

/// The temporary-directory variable `podman build` sets for its child.
const TMPDIR_VARIABLE: &str = "TMPDIR";

/// What:
///  The base image command layer bound to one workflow environment and scratch
///  base.
/// Why:
///  Pull,
///  inspect and build commands must resolve their programs in the
///  workflow's own `PATH`,
///  and build contexts belong under the package scratch
///  directory the TypeScript uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type WorkflowBaseLayers = { environment: Record<string, string>; live: LiveBase };
/// ```
pub struct TestContainerWorkflowBaseLayers {
    /// The complete environment every base command receives.
    environment: BTreeMap<String, String>,
    /// The live layer that creates disposable build contexts.
    live: LiveBase,
}

/// Build one base layer for a caller's environment and context base.
impl TestContainerWorkflowBaseLayers {
    /// Construct the layer from the workflow environment and scratch base.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new WorkflowBaseLayers(environment, contextBase)
    /// ```
    pub fn new(
        environment: BTreeMap<String, String>,
        context_base: std::path::PathBuf,
    ) -> Self {
        return Self {
            environment,
            live: LiveBase::with_context_base(context_base),
        };
    }

    /// Compose the complete environment for one base command request.
    ///
    /// What:
    ///  starts from the workflow's environment and copies only the `TMPDIR`
    ///  override the derived build request carries.
    /// Why:
    ///  A host process environment must never leak its `PATH` into a test run.
    fn child_environment(
        &self,
        request: &TestBaseCommandRequest,
    ) -> BTreeMap<String, String> {
        let mut environment: BTreeMap<String, String> = self.environment.clone();
        if let Some(overrides) = request.environment.as_ref()
            && let Some(tmpdir) = overrides.get(TMPDIR_VARIABLE)
        {
            environment.insert(TMPDIR_VARIABLE.to_string(), tmpdir.clone());
        }
        return environment;
    }
}

/// Run base image commands and make contexts through this layer.
impl TestBaseLayers for TestContainerWorkflowBaseLayers {
    /// Run one base command with an explicit environment and optional deadline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async runCommand(request) { return await runCommand({ ...request, env: environment }); }
    /// ```
    fn run_command(
        &self,
        request: &TestBaseCommandRequest,
    ) -> Result<TestBaseCommandOutcome, NativeVerificationError> {
        let environment: BTreeMap<String, String> = self.child_environment(request);
        let deadline: Option<Duration> = request
            .deadline_milliseconds
            .map(|milliseconds| return Duration::from_millis(milliseconds));
        let command_request = CommandRequest {
            program: request.program.as_str(),
            args: request.args.as_slice(),
            capture: request.capture,
            allow_failure: true,
            environment: Some(&environment),
            deadline,
        };
        let outcome: CommandOutcome = match run_command(&command_request) {
            Ok(found) => found,
            Err(error) => {
                return Err(NativeVerificationError::new(error.message()));
            }
        };
        return Ok(TestBaseCommandOutcome {
            status: outcome.status,
            signal: outcome.signal,
            stdout: outcome.stdout,
            stderr: outcome.stderr,
        });
    }

    /// Create one disposable build context through the shared LiveBase.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async createBuildContext(prefix) { return await createNativeContext({ prefix, base }); }
    /// ```
    fn create_build_context(
        &self,
        prefix: &str,
    ) -> Result<BuildContext, NativeVerificationError> {
        return TestBaseLayers::create_build_context(&self.live, prefix);
    }
}
