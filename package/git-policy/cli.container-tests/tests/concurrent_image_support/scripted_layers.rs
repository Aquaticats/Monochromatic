//! What:
//!  An inert recording layer for direct controls of the concurrent image actions.
//! Why:
//!  Direct tests can assert exact arguments,
//!  local commands and vendor calls without starting a stand-in process,
//!  while the captured corpus replay exercises the production layer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const layers = { runCommand: queue.pop(), createNativeContext, vendorLockedDependencies };
//! ```

/// Import interior mutability for recorded calls.
use std::cell::RefCell;
/// Import the scripted response queue.
use std::collections::VecDeque;
/// Import owned paths for scratch contexts.
use std::path::PathBuf;

/// Import the runner's extended layer trait.
use git_policy_cli_container_tests::concurrent_image_layers::ConcurrentImageLayers;
/// Import the verification refusal type used by the layer trait.
use git_policy_cli_container_tests::gate_checks_error::NativeVerificationError;
/// Import the test base layer records and trait.
use git_policy_cli_container_tests::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
};
/// Import the snapshot error returned by vendor methods.
use git_policy_cli_container_tests::source_snapshot_error::SourceSnapshotError;

/// One inert layer that records commands and vendor calls and answers from a queue.
///
/// What:
///  stores scripted outcomes and recorded requests in interior-mutable vectors;
///  its sibling production layer would run processes and inspect the host.
/// Why:
///  direct controls can assert one action's arguments without real commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScriptedLayers { responses = []; commands = []; vendorContexts = []; }
/// ```
pub struct ScriptedConcurrentImageLayers {
    /// Scripted command outcomes in call order.
    pub responses: RefCell<VecDeque<TestBaseCommandOutcome>>,
    /// Every request the action asked the layer to run.
    pub commands: RefCell<Vec<TestBaseCommandRequest>>,
    /// Context paths passed to the vendor call.
    pub vendor_contexts: RefCell<Vec<PathBuf>>,
    /// Context paths created by the layer.
    pub context_paths: RefCell<Vec<PathBuf>>,
    /// Parent folder under which contexts are created.
    pub scratch_base: PathBuf,
}

impl ScriptedConcurrentImageLayers {
    /// Build one scripted layer under a disposable scratch parent.
    ///
    /// What:
    ///  moves the scripted outcomes into the queue and stores the context parent.
    /// Why:
    ///  each test owns its responses and folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new ScriptedLayers(responses, scratchBase);
    /// ```
    pub fn new(
        responses: Vec<TestBaseCommandOutcome>,
        scratch_base: PathBuf,
    ) -> Self {
        return Self {
            responses: RefCell::new(VecDeque::from(responses)),
            commands: RefCell::new(Vec::new()),
            vendor_contexts: RefCell::new(Vec::new()),
            context_paths: RefCell::new(Vec::new()),
            scratch_base,
        };
    }
}

/// Answer scripted command outcomes and record every request.
impl TestBaseLayers for ScriptedConcurrentImageLayers {
    /// Return the next scripted outcome or panic naming the unscripted request.
    fn run_command(
        &self,
        request: &TestBaseCommandRequest,
    ) -> Result<TestBaseCommandOutcome, NativeVerificationError> {
        self.commands.borrow_mut().push(request.clone());
        let response: TestBaseCommandOutcome = match self.responses.borrow_mut().pop_front() {
            Some(found) => found,
            None => panic!(
                "no scripted response left for {} {:?}",
                request.program, request.args
            ),
        };
        let stdout: String = match request.capture {
            true => response.stdout,
            false => String::new(),
        };
        let stderr: String = match request.capture {
            true => response.stderr,
            false => String::new(),
        };
        return Ok(TestBaseCommandOutcome {
            status: response.status,
            signal: response.signal,
            stdout,
            stderr,
        });
    }

    /// Create one disposable context under the scratch parent.
    fn create_build_context(
        &self,
        prefix: &str,
    ) -> Result<BuildContext, NativeVerificationError> {
        std::fs::create_dir_all(self.scratch_base.as_path()).expect("scripted scratch base exists");
        let directory = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(self.scratch_base.as_path())
            .expect("scripted build context is created");
        self.context_paths
            .borrow_mut()
            .push(directory.path().to_path_buf());
        return Ok(BuildContext::new(directory));
    }
}

/// Record vendor calls and answer success.
impl ConcurrentImageLayers for ScriptedConcurrentImageLayers {
    /// Record the context and answer success.
    fn vendor_dependencies(
        &self,
        context: &std::path::Path,
        _working_directory: &std::path::Path,
        _extra_manifest: Option<&str>,
    ) -> Result<(), SourceSnapshotError> {
        self.vendor_contexts
            .borrow_mut()
            .push(context.to_path_buf());
        return Ok(());
    }
}
