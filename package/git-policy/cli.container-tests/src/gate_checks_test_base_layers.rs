//! What:
//!  The injected execution layer,
//!  build context and path layout of the test base image helpers.
//! Why:
//!  Building a base image reads repository files,
//!  creates an empty build context and starts Podman or the image resolver,
//!  so the pure decisions stay testable with inert layers and disposable paths.
//!  The actual command runners are bound by the caller.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { createNativeContext } from './native-container-scratch.ts';
//! // import { runCommand } from './native-verification-process.ts';
//! ```

/// Import ordered environment maps for child environments.
use std::collections::BTreeMap;
/// Import `fmt` for error rendering.
use std::fmt;
/// Import `io` for filesystem error classification.
use std::io;
/// Import path types for the repository layout.
use std::path::{
    Path,
    PathBuf,
};

/// Import the shared repository root helper.
use crate::container_image_base_image_constants::repository_root;
/// Import the command step naming helper.
use crate::gate_checks_command::step_name_of;
/// Import the verification refusal type.
use crate::gate_checks_error::NativeVerificationError;

/// A disposable empty build context folder for one image build.
///
/// What:
///  `BuildContext` owns a `TempDir`,
///  which removes the folder when the value is dropped,
///  and lends its path to the build argument array;
///  its sibling a bare `PathBuf` would leave the folder behind.
/// Why:
///  the TypeScript uses `await using` so the context is removed whether the build succeeded or failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using context = await createNativeContext({ prefix: 'monochromatic-git-policy-cli-base-' });
/// ```
#[derive(Debug)]
pub struct BuildContext {
    /// The temporary directory whose lifetime is this build context.
    directory: tempfile::TempDir,
}

/// Methods that build and read one build context.
impl BuildContext {
    /// Build a context from one already-created temporary directory.
    pub fn new(directory: tempfile::TempDir) -> Self {
        return Self {
            directory,
        };
    }

    /// Lend the folder path handed to `podman build`.
    pub fn path(&self) -> &Path {
        return self.directory.path();
    }
}

/// What one test base command was asked to run.
///
/// What:
///  `TestBaseCommandRequest` owns the program,
///  its argument array,
///  whether output is captured and optional environment and deadline;
///  `String` owns a program name that callers often build from values,
///  where a borrowed `&str` would tie the request to a caller's temporary.
/// Why:
///  the same record serves resolver,
///  pull,
///  inspect,
///  build and control run invocations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestBaseCommandRequest = {
///   program: string; args: readonly string[]; capture: boolean;
///   environment?: NodeJS.ProcessEnv; deadlineMilliseconds?: number;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestBaseCommandRequest {
    /// The program to start.
    pub program: String,
    /// Its complete argument array,
    /// each kept whole.
    pub args: Vec<String>,
    /// Whether standard output and error are captured.
    pub capture: bool,
    /// The environment the command runs with,
    /// or the inherited one when absent.
    pub environment: Option<BTreeMap<String, String>>,
    /// How long the command may run,
    /// or none when the caller gave no bound.
    pub deadline_milliseconds: Option<u64>,
}

/// What one test base command answered.
///
/// What:
///  `TestBaseCommandOutcome` holds optional exit status and signal name plus both streams;
///  its sibling a status number would hide a signal-ended run.
/// Why:
///  refusals quote status and signal with `none` for an absent field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; signal?: NodeJS.Signals; stdout: string; stderr: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestBaseCommandOutcome {
    /// Exit status when the program exited by itself.
    pub status: Option<i32>,
    /// Signal name when a signal ended the program.
    pub signal: Option<String>,
    /// Captured standard output,
    /// empty when it was not captured.
    pub stdout: String,
    /// Captured standard error,
    /// empty when it was not captured.
    pub stderr: String,
}

/// The execution layer the test base helpers call.
///
/// What:
///  `TestBaseLayers` answers commands and creates build contexts;
///  its sibling free functions would start real Podman and write inside the checkout during tests.
/// Why:
///  command execution and the temporary context are the two external effects of the base image code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestBaseLayers = {
///   runCommand: (request: TestBaseCommandRequest) => Promise<TestBaseCommandOutcome>;
///   createNativeContext: (prefix: string) => Promise<{ path: string }>;
/// };
/// ```
pub trait TestBaseLayers {
    /// Run one command and answer its outcome.
    fn run_command(
        &self,
        request: &TestBaseCommandRequest,
    ) -> Result<TestBaseCommandOutcome, NativeVerificationError>;

    /// Create one disposable empty build context.
    fn create_build_context(
        &self,
        prefix: &str,
    ) -> Result<BuildContext, NativeVerificationError>;
}

/// What a test base operation may fail with.
///
/// What:
///  `TestBaseError` keeps a verification refusal apart from a filesystem error;
///  its sibling one `NativeVerificationError` would lose the raw error name a missing file carries.
/// Why:
///  read failures surface as the operating system error,
///  while pull and build failures are verification refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeVerificationError or a raw ErrnoException.
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestBaseError {
    /// A verification refusal raised by the base image helpers.
    Verification(
        /// The refusal with its class name and sentence.
        NativeVerificationError,
    ),
    /// A filesystem error that is not a verification refusal.
    Io {
        /// The operating system's message.
        message: String,
        /// The error code the captured TypeScript records,
        /// such as `ENOENT`.
        code: Option<String>,
    },
}

/// Methods that name and read one test base error.
impl TestBaseError {
    /// Answer the TypeScript-style error name.
    pub fn name(&self) -> &'static str {
        return match self {
            Self::Verification(_) => "NativeVerificationError",
            Self::Io {
                ..
            } => "Error",
        };
    }

    /// Answer the error message text.
    pub fn message(&self) -> String {
        return match self {
            Self::Verification(error) => String::from(error.message()),
            Self::Io {
                message,
                ..
            } => message.clone(),
        };
    }

    /// Answer the recorded error code when this is a classified filesystem error.
    pub fn code(&self) -> Option<&str> {
        return match self {
            Self::Verification(_) => None,
            Self::Io {
                code,
                ..
            } => code.as_deref(),
        };
    }
}

/// Render the test base error as its sentence.
impl fmt::Display for TestBaseError {
    /// Write the error's sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// Mark the error as a standard error value.
impl std::error::Error for TestBaseError {}

/// Convert a verification refusal into the test base error.
impl From<NativeVerificationError> for TestBaseError {
    /// Wrap the refusal unchanged.
    fn from(error: NativeVerificationError) -> Self {
        return Self::Verification(error);
    }
}

/// Convert a filesystem error into the test base error,
/// naming `ENOENT` for a missing path.
impl From<io::Error> for TestBaseError {
    /// Wrap an operating system error with its recorded code when known.
    fn from(error: io::Error) -> Self {
        let code: Option<String> = match error.kind() {
            io::ErrorKind::NotFound => Some(String::from("ENOENT")),
            io::ErrorKind::PermissionDenied => Some(String::from("EACCES")),
            _ => error
                .raw_os_error()
                .map(|raw_code| return format!("os error {raw_code}")),
        };
        return Self::Io {
            message: error.to_string(),
            code,
        };
    }
}

/// The filesystem layout the test base helpers read and derive.
///
/// What:
///  `TestBaseLocations` names the package directory under `package/git-policy/cli`
///  and the repository root;
///  its sibling hardcoded repository constants would stop tests pointing at a disposable mirror.
/// Why:
///  the Containerfiles,
///  lock files and resolver path are all derived from these two roots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import.meta.dirname and resolve(import.meta.dirname, ...).
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestBaseLocations {
    /// Absolute path of `package/git-policy/cli`.
    pub package_directory: PathBuf,
    /// Absolute path of the repository root.
    pub repository_root: PathBuf,
}

/// Methods that derive every path one base image operation reads.
impl TestBaseLocations {
    /// Build locations from the repository this crate sits in.
    pub fn in_this_repository() -> Self {
        let root: PathBuf = repository_root();
        return Self {
            package_directory: root.join("package/git-policy/cli"),
            repository_root: root,
        };
    }

    /// The `package` directory that holds every workspace package.
    fn package_parent(&self) -> PathBuf {
        let mut current: &Path = self.package_directory.as_path();
        for _step in 0..2 {
            if let Some(parent) = current.parent() {
                current = parent;
            }
        }
        return current.to_path_buf();
    }

    /// Absolute path of the gate base Containerfile.
    pub fn gate_containerfile_path(&self) -> PathBuf {
        return self
            .package_directory
            .join("native-test-base.Containerfile");
    }

    /// Absolute path of the end-to-end base Containerfile.
    pub fn end_to_end_containerfile_path(&self) -> PathBuf {
        return self
            .package_directory
            .join("e2e/concurrent-commits.Containerfile");
    }

    /// Absolute path of the repository browserslist data lock.
    pub fn browserslist_data_lock_path(&self) -> PathBuf {
        return self.repository_root.join("browserslist-data.lock.json");
    }

    /// Absolute path of the browserslist data download program.
    pub fn browserslist_data_download_path(&self) -> PathBuf {
        return self
            .package_directory
            .join("native-test-base/browserslist-data-download.py");
    }

    /// Absolute path of the CachyOS image resolver program.
    pub fn resolver_path(&self) -> PathBuf {
        return self
            .package_parent()
            .join("test-harness/core-matrix/src/bin/cachyos-image.ts");
    }

    /// Directory the lock search starts in.
    pub fn lock_search_start(&self) -> PathBuf {
        return self.package_directory.clone();
    }

    /// Directory under which one build context is made.
    pub fn build_context_base(&self) -> PathBuf {
        return self.package_directory.join("node_modules/.monochromatic");
    }

    /// Absolute path of the shared pacman mirror-retry wrapper writer one base build runs.
    ///
    /// What:
    ///     borrows the repository-relative owner program path below this layout's repository root;
    ///     its sibling a path below `package_directory` would miss the mirror's shared package tree.
    /// Why:
    ///     each derived base build asks the same owner bin to write its wrapper file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// join(repositoryRoot, 'package/test-harness/core-matrix/src/bin/pacman-mirror-retry-wrapper.ts');
    /// ```
    pub fn pacman_mirror_retry_wrapper_path(&self) -> PathBuf {
        // What: returns the owner program path below this layout's repository root.
        // Why:  fixture mirrors and the real checkout both name their own copied bin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return wrapperProgramPath(this.repositoryRoot);
        // ```
        return crate::pacman_mirror_retry_wrapper_mount::wrapper_program_path(
            self.repository_root.as_path(),
        );
    }
}

/// Run one request through a test base layer and apply the TypeScript `runCommand` refusal rule.
///
/// What:
///  returns a nonzero exit as a `NativeVerificationError` unless `allow_failure` is true,
///  naming the step,
///  status,
///  signal and captured stderr.
/// Why:
///  every caller quotes the same sentence when Podman or the resolver fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runCommand({ command, args, capture, allowFailure, env }) {
///   const outcome = await startCommand(...);
///   if (!allowFailure && outcome.status !== 0)
///     throw new NativeVerificationError(`${step} failed (status ${outcome.status ?? 'none'}, signal ${outcome.signal ?? 'none'}). ${outcome.stderr}`);
///   return outcome;
/// }
/// ```
pub fn run_command_checked<L: TestBaseLayers + ?Sized>(
    layers: &L,
    request: &TestBaseCommandRequest,
    allow_failure: bool,
) -> Result<TestBaseCommandOutcome, TestBaseError> {
    let outcome: TestBaseCommandOutcome = layers.run_command(request)?;
    if !allow_failure && outcome.status != Some(0) {
        let step: String = step_name_of(request.program.as_str(), request.args.as_slice());
        let status_text: String = match outcome.status {
            Some(code) => code.to_string(),
            None => String::from("none"),
        };
        let signal_text: String = match outcome.signal.as_deref() {
            Some(word) => String::from(word),
            None => String::from("none"),
        };
        return Err(TestBaseError::Verification(NativeVerificationError::new(
            format!(
                "{step} failed (status {status_text}, signal {signal_text}). {}",
                outcome.stderr
            ),
        )));
    }
    return Ok(outcome);
}

/// Sidecar controls for the layers and location derivation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // covered by the test base fixture cases.
/// ```
#[cfg(test)]
#[path = "gate_checks_test_base_layers_tests.rs"]
mod tests;
