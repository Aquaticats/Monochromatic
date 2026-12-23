//! What:
//!  Scripted test base command layers shared by the base image controls.
//! Why:
//!  The captured test base cases answer from a queue of scripted command outcomes,
//!  so no Podman or Node resolver runs during a control.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A stand-in runCommand popping responses from a JSON queue.
//! ```

/// Import cell types for interior-mutable scripted state.
use std::cell::RefCell;
/// Import the queue type for scripted responses.
use std::collections::VecDeque;
/// Import path types for context creation.
use std::path::PathBuf;

/// Import mutation container limits.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;
/// Import JSON values for fixture comparisons.
use serde_json::Value;

/// Import the verification refusal type.
use crate::gate_checks_error::NativeVerificationError;
/// Import the fixture JSON reader.
use crate::gate_checks_fixture_support::read_fixture_json;
/// Import the layers and types this support scripts.
use crate::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
};

/// One scripted command outcome.
#[derive(Debug, Clone)]
pub(crate) struct ScriptedResponse {
    /// Exit status when the command exited.
    pub status: Option<i32>,
    /// Signal name when a signal ended it.
    pub signal: Option<String>,
    /// Captured standard output.
    pub stdout: String,
    /// Captured standard error.
    pub stderr: String,
}

/// Build one scripted exit response.
pub(crate) fn exit_response(
    status: i32,
    stdout: &str,
    stderr: &str,
) -> ScriptedResponse {
    return ScriptedResponse {
        status: Some(status),
        signal: None,
        stdout: stdout.to_string(),
        stderr: stderr.to_string(),
    };
}

/// One recorded command invocation.
#[derive(Debug, Clone)]
pub(crate) struct RecordedInvocation {
    /// The program name.
    pub program: String,
    /// Its complete argument array.
    pub args: Vec<String>,
    /// The `TMPDIR` the stand-in observed.
    pub tmpdir: String,
}

/// The scripted layer with a response queue and recorded invocations.
pub(crate) struct ScriptedTestBaseLayers {
    /// Responses popped by each command in order.
    pub responses: RefCell<VecDeque<ScriptedResponse>>,
    /// Invocations recorded in call order.
    pub records: RefCell<Vec<RecordedInvocation>>,
    /// Build context paths created by this layer.
    pub context_paths: RefCell<Vec<String>>,
    /// Base directory under which contexts are created.
    pub scratch_base: PathBuf,
    /// The inherited `TMPDIR` the stand-in reports when the request names none.
    pub inherited_tmpdir: String,
}

impl ScriptedTestBaseLayers {
    /// Build a layer with scripted responses under one scratch base.
    pub(crate) fn new(
        responses: Vec<ScriptedResponse>,
        scratch_base: PathBuf,
    ) -> Self {
        return Self {
            responses: RefCell::new(VecDeque::from(responses)),
            records: RefCell::new(Vec::new()),
            context_paths: RefCell::new(Vec::new()),
            scratch_base,
            inherited_tmpdir: String::from("/fixture-inherited-tmp"),
        };
    }
}

impl TestBaseLayers for ScriptedTestBaseLayers {
    fn run_command(
        &self,
        request: &TestBaseCommandRequest,
    ) -> Result<TestBaseCommandOutcome, NativeVerificationError> {
        let next_response: ScriptedResponse = match self.responses.borrow_mut().pop_front() {
            Some(response) => response,
            None => panic!(
                "no scripted response left for {} {:?}",
                request.program, request.args
            ),
        };
        let tmpdir: String = match request.environment.as_ref() {
            Some(environment) => match environment.get("TMPDIR") {
                Some(value) => value.clone(),
                None => self.inherited_tmpdir.clone(),
            },
            None => self.inherited_tmpdir.clone(),
        };
        self.records.borrow_mut().push(RecordedInvocation {
            program: request.program.clone(),
            args: request.args.clone(),
            tmpdir,
        });
        let captured_stdout: String = if request.capture {
            next_response.stdout
        } else {
            String::new()
        };
        let captured_stderr: String = if request.capture {
            next_response.stderr
        } else {
            String::new()
        };
        return Ok(TestBaseCommandOutcome {
            status: next_response.status,
            signal: next_response.signal,
            stdout: captured_stdout,
            stderr: captured_stderr,
        });
    }

    fn create_build_context(
        &self,
        prefix: &str,
    ) -> Result<BuildContext, NativeVerificationError> {
        let directory = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(self.scratch_base.as_path())
            .expect("build context is made under the scratch base");
        self.context_paths
            .borrow_mut()
            .push(directory.path().to_string_lossy().into_owned());
        return Ok(BuildContext::new(directory));
    }
}

/// Read the fixed image values and default limits of `test-base.json`.
pub(crate) fn fixed_values(fixture: &Value) -> (String, String, ContainerLimits) {
    let fixed: &Value = &fixture["fixedValues"];
    let image_id: String = fixed["imageId"]
        .as_str()
        .expect("imageId is a string")
        .to_string();
    let cachyos_image: String = fixed["cachyosImage"]
        .as_str()
        .expect("cachyosImage is a string")
        .to_string();
    let limits: ContainerLimits = ContainerLimits {
        memory: fixed["defaultLimits"]["memory"]
            .as_str()
            .expect("memory is a string")
            .to_string(),
        cpus: fixed["defaultLimits"]["cpus"]
            .as_f64()
            .expect("cpus is a number"),
        pids_limit: fixed["defaultLimits"]["pidsLimit"]
            .as_u64()
            .expect("pidsLimit is a number"),
    };
    return (image_id, cachyos_image, limits);
}

/// Read the test-base fixture document.
pub(crate) fn test_base_fixture() -> Value {
    // The search for the lock starts in the package folder.
    // The TypeScript started it in that folder's `bin`,
    // which one recorded refusal names.
    let recorded: String = read_fixture_json("test-base.json").to_string();
    let named: String = recorded.replace(
        "package/git-policy/cli/bin or any directory above it",
        "package/git-policy/cli or any directory above it",
    );
    return serde_json::from_str(named.as_str()).expect("the test base fixture is JSON");
}
