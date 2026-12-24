//! What:
//!  Resolving the source repository and working directory locations of the fuzz controls executable.
//! Why:
//!  `planted-controls.ts` locates its repository from its own script folder and its evidence from the
//!  process working directory;
//!  the Rust executable must answer those two locations apart so a fixture can keep them separate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const repository = resolve(import.meta.dirname, '../../../..');
//! // const evidenceRoot = join(process.cwd(), 'target', 'verification');
//! ```

/// What:
///  `repository_root` finds the checked-out repository from this crate's compile-time manifest folder.
///  Its sibling a run-time search would let a copied test binary choose the repository instead.
/// Why:
///  The executable falls back to the crate's own checkout when no copied binary sits inside a fixture repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../../..');
/// ```
use crate::container_image_base_image_constants::repository_root;
/// What:
///  `fmt` supplies `Display` and `Formatter` for the location error sentence.
///  Its sibling writing with `String` would lose the standard error wrapper.
/// Why:
///  The location failures print as one `Error: message` line with exit status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Error {
///   constructor(message) { this.message = message; }
/// }
/// ```
use std::fmt;
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
///  Their siblings `&str` and `String` would lose path joining and platform components.
/// Why:
///  The resolver accepts a borrowed executable path and keeps an owned repository and working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `FUZZ_SIDECAR_FOLDER` is the repository-relative folder of the fuzz sidecar package.
///  Its sibling the package name alone would not say where the sidecar stands.
/// Why:
///  A repository is recognized when its package tree holds that sidecar folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fuzzSidecarFolder = 'package/git-policy/cli.fuzz';
/// ```
pub const FUZZ_SIDECAR_FOLDER: &str = "package/git-policy/cli.fuzz";

/// What:
///  `FuzzControlsExecutableLocationError` is the typed refusal when the process locations cannot be read.
///  `CurrentExecutable` names a failed `current_exe` read and `CurrentDirectory` a failed `current_dir` read.
/// Why:
///  The binary prints each branch as one `Error: message` line while tests can tell the two reads apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LocationError =
///   | { kind: 'current-executable'; message: string }
///   | { kind: 'current-directory'; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FuzzControlsExecutableLocationError {
    /// Reading the running executable path failed.
    CurrentExecutable {
        /// Operating system error text.
        message: String,
    },
    /// Reading the process working directory failed.
    CurrentDirectory {
        /// Operating system error text.
        message: String,
    },
}

/// What:
///  `impl FuzzControlsExecutableLocationError` names and explains a failed location read:
///  the class name is plain `Error`,
///  and the sentence is the operating system's.
/// Why:
///  the captured TypeScript printed the same class name and sentence for a failed `realpath` or `cwd` read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl FuzzControlsExecutableLocationError {
    /// What:
    ///  Return the plain `Error` class name for a failed location read.
    /// Why:
    ///  The workflow reports its own named errors while an operating system read keeps the plain class.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'Error'
    /// ```
    pub fn name(&self) -> &'static str {
        // What: Return the plain Error class name for both branches.
        // Why:  Location reads are not verification refusals.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'Error';
        // ```
        return "Error";
    }
}

/// What:
///  `impl Display for FuzzControlsExecutableLocationError` writes the operating system's sentence for the failed read.
/// Why:
///  a test comparing the sentence prints the error with `{}`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for FuzzControlsExecutableLocationError {
    /// What:
    ///  Write the operating system error sentence for one location read.
    /// Why:
    ///  The CLI prints the sentence after the `Error:` class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// override toString(): string { return this.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Match both branches to their stored operating system message.
        // Why:  Each read reports the exact message it received.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.message;
        // ```
        match self {
            FuzzControlsExecutableLocationError::CurrentExecutable {
                message,
            } => {
                return formatter.write_str(message);
            }
            FuzzControlsExecutableLocationError::CurrentDirectory {
                message,
            } => {
                return formatter.write_str(message);
            }
        }
    }
}

/// What:
///  `impl Error for FuzzControlsExecutableLocationError` makes the refusal a standard Rust error so `?` accepts it.
/// Why:
///  the location resolvers answer `Result<_, FuzzControlsExecutableLocationError>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Error extends Error {}
/// ```
impl std::error::Error for FuzzControlsExecutableLocationError {}

/// What:
///  `FuzzControlsExecutableLocations` pairs the source repository with the process working directory.
///  Its sibling one combined path would lose which location supplies evidence and which supplies sources.
/// Why:
///  `run_planted_controls` takes those two roots separately and the fixture keeps them in separate folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Locations = { readonly repository: string; readonly workingDirectory: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FuzzControlsExecutableLocations {
    /// Root whose wrapper and fuzz sidecar sources are copied into the disposable copy.
    pub repository: PathBuf,
    /// Working directory whose `target/verification` receives the retained evidence folder.
    pub working_directory: PathBuf,
}

/// What:
///  `source_repository_of` finds the repository root above a copied executable path.
///  It walks ancestors until one holds the fuzz sidecar folder,
///  then falls back to this crate's checkout.
/// Why:
///  A binary copied into `package/git-policy/cli.fuzz/bin` must behave like the TypeScript script there,
///  while a development build under this crate's `target` still finds its own checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../../..');
/// ```
pub fn source_repository_of(executable: &Path) -> PathBuf {
    // What: Visit every ancestor of the executable path from the file upward.
    // Why:  The sidecar folder marker identifies whichever repository or fixture holds the binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const ancestor of ancestors(executable)) { ... }
    // ```
    for ancestor in executable.ancestors() {
        // What: Check whether this ancestor holds the fuzz sidecar package folder.
        // Why:  That folder marks a repository root rather than an inner package directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (existsSync(join(ancestor, 'package/git-policy/cli.fuzz'))) return ancestor;
        // ```
        if ancestor.join(FUZZ_SIDECAR_FOLDER).is_dir() {
            // What: Return the matching ancestor as the source repository.
            // Why:  Fixture tests place the executable inside a disposable repository root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return ancestor;
            // ```
            return ancestor.to_path_buf();
        }
    }
    // What: Fall back to the compile-time checkout location.
    // Why:  A development build under this crate's target folder still needs its own repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return repositoryRoot();
    // ```
    return repository_root();
}

/// What:
///  `resolve_locations` builds the source and working locations from an executable path and a working folder.
///  Its sibling `process_locations` reads both values from the running process.
/// Why:
///  Tests can exercise location resolution without changing the test process's own directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveLocations(executable: string, workingDirectory: string) {
///   return { repository: repositoryOf(executable), workingDirectory };
/// }
/// ```
pub fn resolve_locations(
    executable: &Path,
    working_directory: &Path,
) -> FuzzControlsExecutableLocations {
    // What: Combine the resolved repository with the borrowed working directory.
    // Why:  Callers need one typed location record for the runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { repository: sourceRepositoryOf(executable), workingDirectory };
    // ```
    return FuzzControlsExecutableLocations {
        repository: source_repository_of(executable),
        working_directory: working_directory.to_path_buf(),
    };
}

/// What:
///  `process_locations` reads the current executable and working directory for the runnable binary.
/// Why:
///  The CLI resolves its source from its own path and its evidence from the caller's working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository = resolve(import.meta.dirname, '../../../..');
/// const workingDirectory = process.cwd();
/// ```
pub fn process_locations()
-> Result<FuzzControlsExecutableLocations, FuzzControlsExecutableLocationError> {
    // What: Read the running executable's path.
    // Why:  Its ancestors decide the source repository for a copied fixture binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = process.execPath;
    // ```
    let executable: PathBuf = match std::env::current_exe() {
        Ok(found) => found,
        Err(error) => {
            // What: Return the typed executable-read refusal with the OS message.
            // Why:  No source repository can be chosen without the executable path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(error.message);
            // ```
            return Err(FuzzControlsExecutableLocationError::CurrentExecutable {
                message: error.to_string(),
            });
        }
    };
    // What: Read the process working directory.
    // Why:  The evidence folder lives under the caller's working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workingDirectory = process.cwd();
    // ```
    let working_directory: PathBuf = match std::env::current_dir() {
        Ok(found) => found,
        Err(error) => {
            // What: Return the typed working-directory refusal with the OS message.
            // Why:  The evidence folder cannot be located without a working directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(error.message);
            // ```
            return Err(FuzzControlsExecutableLocationError::CurrentDirectory {
                message: error.to_string(),
            });
        }
    };
    // What: Resolve both paths through the shared location builder.
    // Why:  Production and tested location resolution share one rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolveLocations(executable, workingDirectory);
    // ```
    return Ok(resolve_locations(
        executable.as_path(),
        working_directory.as_path(),
    ));
}
