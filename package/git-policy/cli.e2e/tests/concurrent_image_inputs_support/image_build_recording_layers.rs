//! What:
//!  Inert layers that drive the production concurrent image action without Podman.
//! Why:
//!  The controls need the real `build_image` snapshot copy and Containerfile text,
//!  while every external command and vendoring call stays recorded.
//!  The optional callback inspects the native build context while it still stands,
//!  because `build_image` owns and removes that temporary directory when it ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const layers = { runCommand: scripted, createNativeContext, vendorLockedDependencies };
//! ```

/// Import interior mutability for recorded commands and context findings.
///
/// What:
///     `RefCell` lets methods that take `&self` update recorded vectors;
///     its sibling `Mutex` would add locking the single test thread does not need.
/// Why:
///     The production layer trait passes shared references to action code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // arrays mutated by the layer object
/// ```
use std::cell::RefCell;

/// Import borrowed and owned path types.
///
/// What:
///     `Path` borrows the inspected context path and `PathBuf` owns scratch paths;
///     their sibling `String` would lose path joining.
/// Why:
///     Build contexts and scratch parents are filesystem paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the verification refusal type used by the layer trait.
///
/// What:
///     `NativeVerificationError` carries the sentence for a refused command or context creation;
///     its sibling `String` would lose the expected error class.
/// Why:
///     `TestBaseLayers` returns this typed refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new NativeVerificationError(message);
/// ```
use git_policy_cli_container_tests::gate_checks_error::NativeVerificationError;

/// Import the build context and test base layer records and trait.
///
/// What:
///     `BuildContext` owns the disposable directory,
///     `TestBaseCommandOutcome` holds scripted status and streams,
///     `TestBaseCommandRequest` holds one recorded command,
///     and `TestBaseLayers` is the injected trait;
///     their siblings the production layer would run Podman.
/// Why:
///     The recording layer implements the same seam production uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BuildContext, TestBaseLayers } from './native-test-base-layers.ts';
/// ```
use git_policy_cli_container_tests::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
};

/// Import the concurrent image runner's extended layer trait.
///
/// What:
///     `ConcurrentImageLayers` adds dependency vendoring to `TestBaseLayers`;
///     its sibling `TestBaseLayers` alone would not satisfy the action's generic bound.
/// Why:
///     The image action calls vendoring after the source copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TestBaseLayers & { vendorLockedDependencies(context): void }
/// ```
use git_policy_cli_container_tests::concurrent_image_layers::ConcurrentImageLayers;

/// Import the vendor call's error type.
///
/// What:
///     `SourceSnapshotError` is the vendor method's declared error;
///     its sibling `NativeVerificationError` belongs to command execution instead.
/// Why:
///     The recording layer answers success with the vendor method's own return type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeVerificationError from cargo vendor
/// ```
use git_policy_cli_container_tests::source_snapshot_error::SourceSnapshotError;

/// One inert layer that scripts commands and inspects the native image context.
///
/// What:
///  records every command request,
///  answers the image action's pull and inspect commands,
///  and calls the optional context inspector during the podman build;
///  its sibling production layers would start real programs.
/// Why:
///  The tests exercise production snapshot copying and Containerfile rendering
///  on disposable data without a real image,
///  Podman or network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordingImageLayers {
///   commands = [];
///   findings = [];
///   constructor(scratchBase, inspectContext) { ... }
/// }
/// ```
pub struct RecordingImageLayers {
    /// Parent folder under which disposable build contexts are created.
    scratch_base: PathBuf,
    /// Every command the production action asked this layer to run.
    commands: RefCell<Vec<TestBaseCommandRequest>>,
    /// Optional inspector for the native image context before it is removed.
    inspect_context: Option<Box<dyn Fn(&Path) -> Vec<String>>>,
    /// Findings the context inspector returned during the native image build.
    context_findings: RefCell<Vec<String>>,
}

/// Methods that construct and read one recording layer.
impl RecordingImageLayers {
    /// Build a recording layer under a scratch parent with an optional context inspector.
    ///
    /// What:
    ///  stores the scratch parent and inspector;
    ///  its sibling requiring an inspector would make the run action tests spell an empty closure.
    /// Why:
    ///  The image action uses the inspector and the run action records only its arguments.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RecordingImageLayers(scratchBase, inspectContext);
    /// ```
    pub fn new(
        scratch_base: PathBuf,
        inspect_context: Option<Box<dyn Fn(&Path) -> Vec<String>>>,
    ) -> Self {
        return Self {
            scratch_base,
            commands: RefCell::new(Vec::new()),
            inspect_context,
            context_findings: RefCell::new(Vec::new()),
        };
    }

    /// Return every command request recorded in call order.
    ///
    /// What:
    ///  clones the recorded request list;
    ///  its sibling returning a borrow would tie assertions to this layer's temporary borrow.
    /// Why:
    ///  Tests assert exact run arguments and check no unexpected command ran.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return [...this.commands];
    /// ```
    pub fn commands(&self) -> Vec<TestBaseCommandRequest> {
        return self.commands.borrow().clone();
    }

    /// Return the findings the context inspector recorded.
    ///
    /// What:
    ///  clones the stored finding list;
    ///  its sibling returning a borrow would outlive the action call's mutable output.
    /// Why:
    ///  The image control asserts the complete finding list is empty.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return [...this.contextFindings];
    /// ```
    pub fn context_findings(&self) -> Vec<String> {
        return self.context_findings.borrow().clone();
    }
}

/// Build a successful command outcome with optional captured stdout.
///
/// What:
///  returns status zero,
///  no signal,
///  the given stdout and empty stderr;
///  its sibling a small struct literal would repeat the four fields at every answer.
/// Why:
///  Scripted resolver and inspect commands return status zero with short text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function success(stdout = '') { return { status: 0, signal: null, stdout, stderr: '' }; }
/// ```
fn success_outcome(stdout: &str) -> TestBaseCommandOutcome {
    return TestBaseCommandOutcome {
        status: Some(0),
        signal: None,
        stdout: String::from(stdout),
        stderr: String::new(),
    };
}

/// Answer scripted image commands and write an empty context for run-only tests.
impl TestBaseLayers for RecordingImageLayers {
    /// Record one request and answer only the image action's expected commands.
    ///
    /// What:
    ///  returns success for run-only layers;
    ///  for image layers answers resolver,
    ///  pull and inspect,
    ///  and inspects the native build context
    ///  when podman build starts;
    ///  its sibling running a real program would reach Podman or Node.
    /// Why:
    ///  The production action's decisions depend only on these scripted answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runCommand(request) { this.commands.push(request); ... }
    /// ```
    fn run_command(
        &self,
        request: &TestBaseCommandRequest,
    ) -> Result<TestBaseCommandOutcome, NativeVerificationError> {
        self.commands.borrow_mut().push(request.clone());
        // What: `inspector` is the native-context inspector when this layer runs an image action.
        // Why:  A run-only layer needs no scripted image commands and accepts its one podman run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inspector = this.inspectContext;
        // ```
        let inspector: &Box<dyn Fn(&Path) -> Vec<String>> = match self.inspect_context.as_ref() {
            Some(found) => found,
            None => return Ok(success_outcome("")),
        };
        // What: `program` is the command word the action asked to start.
        // Why:  Image actions ask Node for the resolver and Podman for pull, inspect and build.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const program = request.program;
        // ```
        let program: &str = request.program.as_str();
        if program == "node" {
            // What: a call whose script path ends with the shared wrapper writer bin answers its two name lines.
            // Why:  the derived base build asks that owner program to write the pacman wrapper into its context.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (request.args[0].endsWith('pacman-mirror-retry-wrapper.ts')) return successOutcome('pacman\n/usr/local/bin/pacman\n');
            // ```
            if request
                .args
                .first()
                .is_some_and(|argument| return argument.ends_with("pacman-mirror-retry-wrapper.ts"))
            {
                return Ok(success_outcome("pacman\n/usr/local/bin/pacman\n"));
            }
            return Ok(success_outcome("docker.io/cachyos/cachyos-v4:latest\n"));
        }
        if program == "podman" {
            // What: `first` is the Podman subcommand word.
            // Why:  Offline pull, image inspect and native image build are the three scripted shapes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const first = request.args[0];
            // ```
            let first: Option<&str> = request.args.first().map(String::as_str);
            // What: `subcommand` is matched against those three accepted shapes.
            // Why:  Any unexpected command fails loudly instead of pretending to run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // switch (first) { ... }
            // ```
            if first == Some("pull") {
                return Ok(success_outcome(""));
            }
            if first == Some("image") {
                return Ok(success_outcome(
                    "sha256:1111111111111111111111111111111111111111111111111111111111111111\n",
                ));
            }
            if first == Some("build") {
                // What: `context_text` is the context directory as the build argument names it.
                // Why:  The production action passes the disposable context as the last build argument.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const contextText = request.args.at(-1);
                // ```
                let context_text: Option<&String> = request.args.last();
                // What: `context_directory` is the native context path or a refusal naming the missing argument.
                // Why:  Inspecting an absent path would silently pass no findings.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!contextText) throw new NativeVerificationError(...);
                // ```
                let context_directory: &Path = match context_text {
                    Some(text) => Path::new(text.as_str()),
                    None => {
                        return Err(NativeVerificationError::new(
                            "podman build had no context directory to inspect",
                        ));
                    }
                };
                // What: `findings` are the inspector's findings for this live context.
                // Why:  The context directory is removed as soon as build_image returns.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const findings = inspector(contextDirectory);
                // ```
                let findings: Vec<String> = inspector(context_directory);
                *self.context_findings.borrow_mut() = findings;
                return Ok(success_outcome(""));
            }
            return Err(NativeVerificationError::new(format!(
                "unscripted podman command with arguments: {request:?}"
            )));
        }
        return Err(NativeVerificationError::new(format!(
            "unscripted program {} with arguments: {request:?}",
            request.program
        )));
    }

    /// Create one disposable empty build context under this layer's scratch parent.
    ///
    /// What:
    ///  ensures the scratch parent exists and creates a uniquely named temporary directory;
    ///  its sibling a fixed context name would collide between tests.
    /// Why:
    ///  The production image action owns the returned context and removes it on return.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// createNativeContext(prefix) { mkdirSync(base, { recursive: true }); return mkdtempSync(join(base, prefix)); }
    /// ```
    fn create_build_context(
        &self,
        prefix: &str,
    ) -> Result<BuildContext, NativeVerificationError> {
        if let Err(error) = std::fs::create_dir_all(self.scratch_base.as_path()) {
            return Err(NativeVerificationError::new(format!(
                "cannot create scratch base {}: {error}",
                self.scratch_base.display()
            )));
        }
        // What: `directory` is the new disposable context directory.
        // Why:  `tempfile::TempDir` removes the context when `BuildContext` drops.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const directory = mkdtempSync(join(scratchBase, prefix));
        // ```
        let directory: tempfile::TempDir = match tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(self.scratch_base.as_path())
        {
            Ok(found) => found,
            Err(error) => {
                return Err(NativeVerificationError::new(format!(
                    "cannot create build context under {}: {error}",
                    self.scratch_base.display()
                )));
            }
        };
        return Ok(BuildContext::new(directory));
    }
}

/// Record vendor calls and answer success because no registry is fetched.
impl ConcurrentImageLayers for RecordingImageLayers {
    /// Record the vendor call by returning success without touching the context.
    ///
    /// What:
    ///  accepts the context and extra manifest and writes nothing;
    ///  its sibling production vendor call would run Cargo against the network or host cache.
    /// Why:
    ///  This control checks source inputs the snapshot copies,
    ///  not registry vendoring.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// vendorDependencies(context) {}
    /// ```
    fn vendor_dependencies(
        &self,
        _context: &Path,
        _working_directory: &Path,
        _extra_manifest: Option<&str>,
    ) -> Result<(), SourceSnapshotError> {
        return Ok(());
    }
}
