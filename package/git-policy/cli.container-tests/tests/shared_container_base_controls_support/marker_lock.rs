//! What:
//!  Scripted test-base layers and a disposable mirror for the marker lock case.
//! Why:
//!  The captured `ensureTestBase` case reads every file from a mirror
//!  and runs Podman through an injected layer,
//!  so no real Podman or host state is touched.

/// Import interior mutability for scripted responses and recorded calls.
use std::cell::RefCell;
/// Import the response queue type.
use std::collections::VecDeque;
/// Import filesystem helpers for the disposable mirror.
use std::fs;
/// Import path types for mirror and context folders.
use std::path::PathBuf;

/// Import the verification refusal type used by the layers trait.
use git_policy_cli_container_tests::gate_checks_error::NativeVerificationError;
/// Import the layers trait and its records.
use git_policy_cli_container_tests::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
    TestBaseLocations,
};
/// Import the fixture readers and scratch builder.
use crate::shared_container_base_controls_support::fixture_files::{
    read_fixture_bytes,
    scratch_folder,
};
/// Import the temporary directory owner.
use tempfile::TempDir;

/// One scripted command answer.
#[derive(Debug, Clone)]
pub struct ScriptedResponse {
    /// Exit status when the command exited.
    status: Option<i32>,
    /// Signal name when a signal ended the command.
    signal: Option<String>,
    /// Standard output text.
    stdout: String,
    /// Standard error text.
    stderr: String,
}

/// Build one scripted exit answer.
pub fn exit_response(
    status: i32,
    stdout: &str,
    stderr: &str,
) -> ScriptedResponse {
    return ScriptedResponse {
        status: Some(status),
        signal: None,
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
    };
}

/// One invocation recorded by the scripted layers.
#[derive(Debug, Clone)]
pub struct RecordedInvocation {
    /// Program the request named.
    pub program: String,
    /// Complete argument array.
    pub args: Vec<String>,
    /// Temporary directory the child would see.
    pub tmpdir: String,
}

/// A test base layer answering from a scripted response queue.
pub struct ScriptedTestBaseLayers {
    /// Responses consumed in call order.
    responses: RefCell<VecDeque<ScriptedResponse>>,
    /// Calls recorded in call order.
    pub records: RefCell<Vec<RecordedInvocation>>,
    /// Build context paths created during the run.
    pub context_paths: RefCell<Vec<String>>,
    /// Base directory under which build contexts are made.
    scratch_base: PathBuf,
    /// Temporary directory recorded when a request carries no environment.
    inherited_tmpdir: String,
}

/// Build a scripted layer from responses and a scratch base.
pub fn scripted_layers(
    responses: Vec<ScriptedResponse>,
    scratch_base: PathBuf,
) -> ScriptedTestBaseLayers {
    return ScriptedTestBaseLayers {
        responses: RefCell::new(VecDeque::from(responses)),
        records: RefCell::new(Vec::new()),
        context_paths: RefCell::new(Vec::new()),
        scratch_base,
        inherited_tmpdir: String::from("/fixture-inherited-tmp"),
    };
}

impl ScriptedTestBaseLayers {
    /// Whether every scripted response was consumed.
    pub fn responses_empty(&self) -> bool {
        return self.responses.borrow().is_empty();
    }
}

/// Implement the test base layer seam used by `ensureTestBase`.
impl TestBaseLayers for ScriptedTestBaseLayers {
    /// Answer one command from the scripted queue and record its request.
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

    /// Make one disposable build context under the layer's scratch base.
    fn create_build_context(
        &self,
        prefix: &str,
    ) -> Result<BuildContext, NativeVerificationError> {
        let directory: TempDir = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(self.scratch_base.as_path())
            .expect("build context is made under the mirror scratch base");
        self.context_paths
            .borrow_mut()
            .push(directory.path().to_string_lossy().into_owned());
        return Ok(BuildContext::new(directory));
    }
}

/// A disposable mirror of the repository files `ensureTestBase` reads.
pub struct MarkerMirror {
    /// Directory owner that removes the mirror when dropped.
    pub _scratch: TempDir,
    /// Root path text used for `<root>` normalization.
    pub root: String,
    /// Locations pointing into the mirror.
    pub locations: TestBaseLocations,
}

/// Materialize the marker lock mirror under one scratch folder.
pub fn make_marker_mirror(case_name: &str) -> MarkerMirror {
    let scratch: TempDir = scratch_folder(case_name);
    let mirror: PathBuf = scratch.path().join("mirror");
    let root: String = mirror.to_string_lossy().into_owned();
    let cli_directory: PathBuf = mirror.join("package/git-policy/cli");
    fs::create_dir_all(cli_directory.join("bin")).expect("mirror bin folder is made");
    fs::create_dir_all(cli_directory.join("e2e")).expect("mirror e2e folder is made");
    fs::create_dir_all(cli_directory.join("native-test-base"))
        .expect("mirror native-test-base folder is made");
    fs::create_dir_all(cli_directory.join("node_modules/.monochromatic"))
        .expect("mirror scratch folder is made");
    fs::write(
        cli_directory.join("native-test-base.Containerfile"),
        read_fixture_bytes("inputs/native-test-base.Containerfile"),
    )
    .expect("gate Containerfile mirror copy is written");
    fs::write(
        cli_directory.join("e2e/concurrent-commits.Containerfile"),
        read_fixture_bytes("inputs/concurrent-commits.Containerfile"),
    )
    .expect("end-to-end Containerfile mirror copy is written");
    fs::write(
        mirror.join("browserslist-data.lock.json"),
        read_fixture_bytes("inputs/browserslist-data.lock.json"),
    )
    .expect("browserslist lock mirror copy is written");
    fs::write(
        cli_directory.join("native-test-base/browserslist-data-download.py"),
        read_fixture_bytes("inputs/browserslist-data-download.py"),
    )
    .expect("download program mirror copy is written");
    fs::write(
        mirror.join("chromapm.lock.json"),
        read_fixture_bytes("inputs/chromapm.lock.json"),
    )
    .expect("marker lock mirror copy is written");
    let locations = TestBaseLocations {
        package_directory: cli_directory,
        repository_root: mirror,
    };
    return MarkerMirror {
        _scratch: scratch,
        root,
        locations,
    };
}

/// Replace a context path and the mirror root with the recorded placeholders.
pub fn normalize_text(
    text: &str,
    root: &str,
    context_paths: &[String],
) -> String {
    let mut normalized: String = text.to_owned();
    for context_path in context_paths {
        normalized = normalized
            .split(context_path.as_str())
            .collect::<Vec<&str>>()
            .join("<context>");
    }
    return normalized
        .split(root)
        .collect::<Vec<&str>>()
        .join("<root>");
}
