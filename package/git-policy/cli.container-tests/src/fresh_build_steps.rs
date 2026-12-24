//! What:
//!  The fresh-build step's options,
//!  target directory guard and build orchestration.
//! Why:
//!  a bare Cargo build can uplift another checkout's program over the task's path,
//!  so the step removes that path,
//!  checks Cargo's directories,
//!  cleans only this crate's units,
//!  builds and refuses when no program stands there afterwards.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { buildFresh, profileOfWords, refuseAForeignTargetDirectory } from './native-build-fresh-steps.ts';
//! ```

/// Import the typed refusal and its captured sentences.
///
/// What:
///     `FreshBuildError` carries the class name and sentence of every branch.
/// Why:
///     every step refusal must match the captured TypeScript outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new NativeBuildFreshError('...');
/// ```
use crate::fresh_build_error::{
    FreshBuildError,
    MissingProgramRefusal,
};

/// Import the captured command runs.
///
/// What:
///     `run_captured_command` reads Cargo's metadata output and
///     `run_streamed_command` runs clean and build with live output;
///     their sibling alternatives bypass the shared supervisor.
/// Why:
///     the metadata answer is parsed while clean and build print to the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await runCommand({ command, args, capture: true/false });
/// ```
use crate::fresh_build_process::{
    run_captured_command,
    run_streamed_command,
};

/// Import the metadata answer readers.
///
/// What:
///     `workspace_of` parses Cargo's answer and `member_of` finds this crate's package name.
/// Why:
///     the steps check the target directory and clean only this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { memberOf, workspaceOf } from './native-build-fresh-workspace.ts';
/// ```
use crate::fresh_build_workspace::{
    CargoWorkspace,
    member_of,
    workspace_of,
};

/// Import `BTreeMap` for a request's optional whole environment.
///
/// What:
///     `BTreeMap` keeps the caller's environment in stable key order;
///     its sibling `HashMap` has no stable order.
/// Why:
///     a control can pass a disposable environment without changing process-wide state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // environment?: NodeJS.ProcessEnv
/// ```
use std::collections::BTreeMap;

/// Import the file system calls for canonical path,
/// removal and program check.
///
/// What:
///     `canonicalize` resolves the package directory as Node's `realpath` does,
///     `remove_file` removes the program at the artifact path and `metadata` checks what stands there after the build.
/// Why:
///     each call corresponds to one TypeScript file system operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await realpath(path); await rm(path, { force: true }); await stat(path);
/// ```
use std::fs;

/// Import `ErrorKind` and `Path`/`PathBuf`.
///
/// What:
///     `ErrorKind::NotFound` lets a missing artifact be ignored like `rm` with `force`,
///     `Path` borrows a path and `PathBuf` owns one.
/// Why:
///     the package directory is canonicalized and then held for every child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const packageDirectory = await realpath(request.packageDirectory);
/// ```
use std::io::ErrorKind;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` borrows the compile-time manifest directory,
///     and `PathBuf` owns the sibling wrapper directory beside it;
///     its sibling `&Path` would borrow a local join.
/// Why:
///     the package directory is canonicalized and then held as a `PathBuf` for every child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const packageDirectory = await realpath(request.packageDirectory);
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import `Duration` for the two step bounds.
///
/// What:
///     `Duration` is the supervisor's time unit;
///     its sibling `u64` would leave milliseconds unnamed at the call.
/// Why:
///     the metadata query and the clean/build pair each have their own ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds: 60_000 or 1_800_000
/// ```
use std::time::Duration;

/// What:
///  `METADATA_DEADLINE_MILLISECONDS` bounds one `cargo metadata` query.
/// Why:
///  a locked resolution of this package took 2.4 seconds,
///  so one minute is a bound that still ends a stopped file system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const metadataDeadlineMilliseconds = 60_000;
/// ```
pub const METADATA_DEADLINE_MILLISECONDS: u64 = 60_000;

/// What:
///  `BUILD_DEADLINE_MILLISECONDS` bounds the clean and the build together.
/// Why:
///  a warm build of this crate took 22 seconds and a cold build 1 minute 51 seconds,
///  so half an hour covers a loaded host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildDeadlineMilliseconds = 1_800_000;
/// ```
pub const BUILD_DEADLINE_MILLISECONDS: u64 = 1_800_000;

/// What:
///  `DEFAULT_BIN_NAME` is the executable this package publishes and builds.
/// Why:
///  every task starts that executable by the path this name completes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultBinName = 'monochromatic-git-policy-cli';
/// ```
pub const DEFAULT_BIN_NAME: &str = "monochromatic-git-policy-cli";

/// What:
///  `Profile` is one of the two Cargo profiles this step builds.
///  `Dev` and `Release` name both cases,
///  and the enum replaces the string union that a typo could widen.
/// Why:
///  the profile selects both the Cargo flag and the target subdirectory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Profile = 'dev' | 'release';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Profile {
    /// The unoptimised profile in `target/debug`.
    Dev,
    /// The optimised profile in `target/release`.
    Release,
}

/// What:
///  `impl Profile` answers the target subdirectory Cargo puts a profile's final artifacts in.
/// Why:
///  the build step joins it under the target directory to name the artifact path it checks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// profile === 'dev' ? 'debug' : 'release';
/// ```
impl Profile {
    /// What:
    ///  `directory` returns the subdirectory Cargo puts this profile's final artifacts in.
    /// Why:
    ///  the step joins it under the target directory to name the artifact path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// profileDirectories[profile]; // 'debug' or 'release'
    /// ```
    pub fn directory(self) -> &'static str {
        // `match` maps each profile to its target subdirectory.
        return match self {
            Profile::Dev => "debug",
            Profile::Release => "release",
        };
    }

    /// What:
    ///  `as_str` returns the profile's own word,
    ///  as the TypeScript union spells it.
    /// Why:
    ///  fixture records store `dev` or `release` for each case.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// profile; // 'dev' or 'release'
    /// ```
    pub fn as_str(self) -> &'static str {
        // `match` maps each profile to its word.
        return match self {
            Profile::Dev => "dev",
            Profile::Release => "release",
        };
    }
}

/// What:
///  `NATIVE_BUILD_REQUEST` is what one build is asked for:
///  the package directory,
///  the Cargo program,
///  the executable name,
///  the profile and an optional whole environment.
///  `PathBuf` owns the directory,
///  `BTreeMap` owns a stated environment,
///  and `None` inherits this process's environment.
/// Why:
///  tests pass a disposable crate and a native stand-in program without changing process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NativeBuildRequest = {
///   packageDirectory: string;
///   cargoProgram: string;
///   binName: string;
///   profile: Profile;
///   environment?: NodeJS.ProcessEnv;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NativeBuildRequest {
    /// The package directory to build in.
    pub package_directory: PathBuf,
    /// The Cargo program to run.
    pub cargo_program: String,
    /// The executable to build.
    pub bin_name: String,
    /// The profile to build.
    pub profile: Profile,
    /// An explicit environment,
    /// or `None` to inherit this process's.
    pub environment: Option<BTreeMap<String, String>>,
}

/// What:
///  `NativeBuildResult` is what a successful build left:
///  the program path,
///  Cargo's target directory,
///  its optional build directory and the member name.
///  `Option<String>` states an absent build directory without an empty-string sentinel.
/// Why:
///  the command prints the artifact path and tests compare the whole record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NativeBuildResult = {
///   artifactPath: string;
///   targetDirectory: string;
///   buildDirectory?: string;
///   member: string;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NativeBuildResult {
    /// The program this build left at the path it names.
    pub artifact_path: String,
    /// Where Cargo puts final artifacts.
    pub target_directory: String,
    /// Where Cargo keeps intermediate state,
    /// when it named one.
    pub build_directory: Option<String>,
    /// The workspace member the clean removed.
    pub member: String,
}

/// What:
///  `profile_of_words` reads the profile from the command line's words.
/// Why:
///  the one accepted word is `--release`;
///  an unknown word is refused before any build starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function profileOfWords({ words }): Profile {
///   let profile = 'dev';
///   for (const word of words) {
///     if (word !== '--release') throw new Error(`this step knows no word ${word}; ...`);
///     profile = 'release';
///   }
///   return profile;
/// }
/// ```
pub fn profile_of_words(words: &[String]) -> Result<Profile, FreshBuildError> {
    // `profile` starts at the unoptimised profile.
    let mut profile: Profile = Profile::Dev;
    // `for` visits every word in command-line order and refuses the first unknown one.
    for word in words {
        if word != "--release" {
            return Err(FreshBuildError::UnknownProfileWord {
                word: word.clone(),
            });
        }
        profile = Profile::Release;
    }
    return Ok(profile);
}

/// What:
///  `refuse_a_foreign_target_directory` refuses a target directory other than `<packageDirectory>/target`.
/// Why:
///  a moved target directory would leave the task's path holding an earlier build's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function refuseAForeignTargetDirectory({ packageDirectory, targetDirectory }): void {
///   const own = join(packageDirectory, 'target');
///   if (targetDirectory === own) return;
///   throw new NativeBuildFreshError(`Cargo puts final artifacts in ...`);
/// }
/// ```
pub fn refuse_a_foreign_target_directory(
    package_directory: &str,
    target_directory: &str,
) -> Result<(), FreshBuildError> {
    // `own` is the directory the package's tasks read, joined as Node's `join` does.
    let own: String = Path::new(package_directory)
        .join("target")
        .to_string_lossy()
        .into_owned();
    if target_directory == own {
        return Ok(());
    }
    return Err(FreshBuildError::ForeignTargetDirectory {
        target_directory: target_directory.to_owned(),
        own_target_directory: own,
    });
}

/// What:
///  `ProgramLook` is one look at the artifact path:
///  whether a regular file stands there and what the reading answered.
/// Why:
///  a successful build with no program at the path still needs the reading's reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Look = { there: boolean; answer: string };
/// ```
struct ProgramLook {
    /// Whether a regular file stands at the path.
    there: bool,
    /// A sentence or operating system answer about the path.
    answer: String,
}

/// What:
///  `look_for_the_program` checks whether a regular file stands at the artifact path.
/// Why:
///  a directory or a missing path is not a program this build left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function lookForTheProgram({ path }): Promise<Look> {
///   try { const seen = await stat(path); return { there: seen.isFile(), answer: ... }; }
///   catch (caught) { return { there: false, answer: caughtValueText(caught) }; }
/// }
/// ```
fn look_for_the_program(path: &str) -> ProgramLook {
    // `seen` is one file system metadata lookup, following symlinks like Node's `stat`.
    match fs::metadata(path) {
        Ok(seen) => {
            if seen.is_file() {
                return ProgramLook {
                    there: true,
                    answer: String::from("it holds a regular file"),
                };
            }
            return ProgramLook {
                there: false,
                answer: String::from("it holds something that is not a regular file"),
            };
        }
        Err(error) => {
            return ProgramLook {
                there: false,
                answer: error.to_string(),
            };
        }
    }
}

/// What:
///  `metadata_arguments` returns the fixed argument list of the metadata query.
/// Why:
///  the locked offline answer is read without building dependencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['metadata', '--locked', '--offline', '--no-deps', '--format-version', '1']
/// ```
fn metadata_arguments() -> Vec<String> {
    return [
        "metadata",
        "--locked",
        "--offline",
        "--no-deps",
        "--format-version",
        "1",
    ]
    .iter()
    .map(|word| return word.to_string())
    .collect();
}

/// What:
///  `build_fresh` runs the fresh-build step for one request.
/// Why:
///  it read Cargo's directories,
///  guards the target path,
///  removes any earlier artifact,
///  cleans this crate's units,
///  builds and checks the artifact exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function buildFresh(request: NativeBuildRequest): Promise<NativeBuildResult> { ... }
/// ```
pub fn build_fresh(request: &NativeBuildRequest) -> Result<NativeBuildResult, FreshBuildError> {
    // `package_directory` resolves symlinks as Node's `realpath` does.
    let package_directory: PathBuf = match fs::canonicalize(&request.package_directory) {
        Ok(resolved) => resolved,
        Err(error) => {
            return Err(FreshBuildError::FileSystem {
                operation: "realpath",
                path: request.package_directory.to_string_lossy().into_owned(),
                detail: error.to_string(),
            });
        }
    };
    // `package_directory_text` is the canonical directory as Cargo spells paths.
    let package_directory_text: String = package_directory.to_string_lossy().into_owned();
    // `described` is the captured metadata command outcome.
    let described = run_captured_command(
        request.cargo_program.as_str(),
        metadata_arguments().as_slice(),
        package_directory.as_path(),
        request.environment.as_ref(),
        Duration::from_millis(METADATA_DEADLINE_MILLISECONDS),
    )?;
    // `workspace` is the parsed answer.
    let workspace: CargoWorkspace = workspace_of(described.stdout.as_str())?;
    // The target directory check runs before the artifact path or member is computed.
    refuse_a_foreign_target_directory(
        package_directory_text.as_str(),
        workspace.target_directory.as_str(),
    )?;
    // `artifact_path` is the program path this profile is expected at.
    let artifact_path: String = Path::new(workspace.target_directory.as_str())
        .join(request.profile.directory())
        .join(request.bin_name.as_str())
        .to_string_lossy()
        .into_owned();
    // `member` is the package name the clean removes.
    let member: String = member_of(&workspace, package_directory_text.as_str())?;
    // Remove an earlier checkout's program before cleaning or building.
    match fs::remove_file(artifact_path.as_str()) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => {
            return Err(FreshBuildError::FileSystem {
                operation: "rm",
                path: artifact_path,
                detail: error.to_string(),
            });
        }
    }
    // `clean_arguments` names the clean, profile flag, offline mode and package.
    let mut clean_arguments: Vec<String> = vec![String::from("clean")];
    if request.profile == Profile::Release {
        clean_arguments.push(String::from("--release"));
    }
    clean_arguments.push(String::from("--offline"));
    clean_arguments.push(String::from("--package"));
    clean_arguments.push(member.clone());
    // The clean prints its progress while it runs.
    run_streamed_command(
        request.cargo_program.as_str(),
        clean_arguments.as_slice(),
        package_directory.as_path(),
        request.environment.as_ref(),
        Duration::from_millis(BUILD_DEADLINE_MILLISECONDS),
    )?;
    // `build_arguments` names the build, profile flag, offline mode and binary.
    let mut build_arguments: Vec<String> = vec![String::from("build")];
    build_arguments.push(String::from("--locked"));
    build_arguments.push(String::from("--offline"));
    if request.profile == Profile::Release {
        build_arguments.push(String::from("--release"));
    }
    build_arguments.push(String::from("--bin"));
    build_arguments.push(request.bin_name.clone());
    // The build prints its progress while it runs.
    run_streamed_command(
        request.cargo_program.as_str(),
        build_arguments.as_slice(),
        package_directory.as_path(),
        request.environment.as_ref(),
        Duration::from_millis(BUILD_DEADLINE_MILLISECONDS),
    )?;
    // `look` checks the program path after the successful build.
    let look: ProgramLook = look_for_the_program(artifact_path.as_str());
    if !look.there {
        return Err(FreshBuildError::MissingProgram(Box::new(
            MissingProgramRefusal {
                artifact_path,
                reading_answer: look.answer,
                target_directory: workspace.target_directory,
                build_directory: workspace.build_directory,
                member,
                package_directory: package_directory_text,
            },
        )));
    }
    // `Ok(NativeBuildResult { .. })` reports the own paths and member.
    return Ok(NativeBuildResult {
        artifact_path,
        target_directory: workspace.target_directory,
        build_directory: workspace.build_directory,
        member,
    });
}
