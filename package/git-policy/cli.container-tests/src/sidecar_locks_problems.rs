//! What:
//!  Sidecar lock problem discovery,
//!  Pants task naming and human-readable diagnostic lines.
//! Why:
//!  The TypeScript entry compares each sidecar with the subject,
//!  prints one diagnostic per disagreement and exits nonzero when any sidecar is stale or refused.
//!  Captured from `package/git-policy/cli/bin/native-sidecar-lock-check.ts`
//!  and `package/git-policy/cli/bin/native-sidecar-locks.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { sidecarLockProblems, describeProblem, pantsTaskCommandOf } from './native-sidecar-lock-check.ts';
//! ```

/// Import Cargo resolution reading with an explicit environment.
use crate::sidecar_locks_cargo::read_resolution_with_program_and_environment;
/// Import package and stale-dependency comparison.
use crate::sidecar_locks_packages::stale_dependencies;
/// Import path resolution,
/// basename text and sibling discovery.
use crate::sidecar_locks_traversal::{
    basename_text,
    resolve_path,
    sidecar_directories,
};
/// Import the shared problem and refusal records.
use crate::sidecar_locks_types::{
    SidecarLockError,
    SidecarLockProblem,
};
/// Import ordered maps for an explicit child environment.
use std::collections::BTreeMap;
/// Import path types for package and sidecar directories.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Every disagreement one subject package has with the sidecars beside it.
/// Why:
///  A sidecar whose lock Cargo refused reports the refusal,
///  and one Cargo read reports the packages its lock misses at the subject's versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sidecarLockProblems({ packageDirectory }): Promise<SidecarLockProblem[]> { ... }
/// ```
pub fn sidecar_lock_problems(
    package_directory: &Path
) -> Result<Vec<SidecarLockProblem>, SidecarLockError> {
    return sidecar_lock_problems_with_program_and_environment(
        package_directory,
        Path::new("cargo"),
        None,
    );
}

/// Every disagreement one subject package has with its sidecars through named Cargo.
///
/// What:
///  reads the subject and each sidecar through the given Cargo program and explicit environment,
///  and reports refusals and stale dependencies in sidecar order.
/// Why:
///  the workflow supplies its local closed PATH so its Cargo stand-in answers
///  the preparation check without the calling process's environment.
///
pub fn sidecar_lock_problems_with_program_and_environment(
    package_directory: &Path,
    cargo_program: &Path,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<Vec<SidecarLockProblem>, SidecarLockError> {
    let subject_directory: PathBuf = resolve_path(package_directory)?;
    let sidecars: Vec<PathBuf> = sidecar_directories(subject_directory.as_path())?;
    if sidecars.is_empty() {
        return Ok(Vec::new());
    }
    let subject = read_resolution_with_program_and_environment(
        subject_directory.as_path(),
        true,
        cargo_program,
        environment,
    )?;
    if !subject.refusal.is_empty() {
        return Err(SidecarLockError::SubjectRefused {
            refusal: subject.refusal,
        });
    }
    let mut problems: Vec<SidecarLockProblem> = Vec::new();
    for directory in sidecars {
        let sidecar = read_resolution_with_program_and_environment(
            directory.as_path(),
            false,
            cargo_program,
            environment,
        )?;
        let refusal: String = sidecar.refusal;
        let stale = if refusal.is_empty() {
            stale_dependencies(subject.packages.as_slice(), sidecar.packages.as_slice())
        } else {
            Vec::new()
        };
        let sidecar_name: String = match directory.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => String::new(),
        };
        let problem: SidecarLockProblem = SidecarLockProblem {
            sidecar: sidecar_name,
            directory,
            refusal,
            stale,
        };
        if !problem.refusal.is_empty() || !problem.stale.is_empty() {
            problems.push(problem);
        }
    }
    return Ok(problems);
}

/// What:
///  The Pants command that runs one task of a package directory.
/// Why:
///  Diagnostics tell a person which task records the sidecar's versions again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pantsTaskCommandOf({ directory, task }): string { ... }
/// ```
pub fn pants_task_command_of(
    directory: &str,
    task: &str,
) -> String {
    let marker: &str = "/package/";
    let relative: String = match directory.rfind(marker) {
        Some(index) => directory[index + marker.len()..].to_string(),
        None => basename_text(directory),
    };
    return format!("pants --no-pantsd export-codegen //package/{relative}:{task}");
}

/// Whether Cargo's refusal says a locked package is not on this computer.
/// Why:
///  A cold cargo cache refuses with the same nonzero status as a stale lock,
///  and its remedy is a download rather than recording versions again.
fn refusal_names_missing_download(refusal: &str) -> bool {
    return refusal.contains("no matching package named `")
        || refusal.contains("failed to download `");
}

/// The command that downloads one sidecar's locked packages.
/// Why:
///  The diagnostic names the sidecar's own manifest from the repository root,
///  so a person copies the command without naming their checkout path.
///
pub fn cargo_fetch_command_of(directory: &str) -> String {
    let marker: &str = "/package/";
    let manifest: String = match directory.rfind(marker) {
        Some(index) => format!("{}/Cargo.toml", &directory[index + 1..]),
        None => format!("{directory}/Cargo.toml"),
    };
    return format!("cargo fetch --locked --manifest-path {manifest}");
}

/// What:
///  The diagnostic lines for one sidecar's disagreement.
/// Why:
///  Each line names the subject version,
///  the sidecar's versions or Cargo's refusal,
///  and the task that refreshes the sidecar lock or the command that downloads its packages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeProblem({ problem, packageDirectory }): string { ... }
/// ```
pub fn describe_problem(
    problem: &SidecarLockProblem,
    package_directory: &Path,
) -> Result<String, SidecarLockError> {
    let resolved: PathBuf = resolve_path(package_directory)?;
    let subject: String = match resolved.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => String::new(),
    };
    let missing_download: bool = !problem.refusal.is_empty()
        && refusal_names_missing_download(problem.refusal.as_str());
    let header: String = if missing_download {
        format!(
            "{}: its locked packages are not all on this computer",
            problem.sidecar
        )
    } else {
        format!(
            "{}: its Cargo.lock no longer agrees with {}/Cargo.lock",
            problem.sidecar, subject
        )
    };
    let mut lines: Vec<String> = vec![header];
    for dependency in &problem.stale {
        let found: String = match &dependency.found {
            Some(versions) => format!("where it locks {}", versions.join(", ")),
            None => "which it does not lock".to_string(),
        };
        lines.push(format!(
            "  {}: {} locks {}, {}",
            dependency.name, subject, dependency.expected, found
        ));
    }
    if !problem.refusal.is_empty() {
        lines.push(format!("  cargo refused the lock: {}", problem.refusal));
    }
    let directory_text: String = problem.directory.to_string_lossy().into_owned();
    if missing_download {
        let command: String = cargo_fetch_command_of(directory_text.as_str());
        lines.push(format!(
            "Run `{command}` to download its locked packages."
        ));
    } else {
        let command: String = pants_task_command_of(directory_text.as_str(), "lock.members");
        lines.push(format!(
            "Run `{command}` to record these versions, then commit its Cargo.lock."
        ));
    }
    return Ok(lines.join("\n"));
}

/// What:
///  What the sidecar lock check entry prints and the exit code it sets.
/// Why:
///  `native-sidecar-locks.ts` prints one diagnostic per problem and exits one when any remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const problems = await sidecarLockProblems({ packageDirectory });
/// for (const problem of problems) console.error(describeProblem({ problem, packageDirectory }));
/// if (problems.length > 0) process.exitCode = 1;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SidecarLocksReport {
    /// Problems discovered by the check,
    /// in sidecar order.
    pub problems: Vec<SidecarLockProblem>,
    /// Diagnostic lines printed for each problem.
    pub diagnostics: Vec<String>,
    /// Zero when no problem was found,
    /// one otherwise.
    pub exit_code: i32,
}

/// Run the sidecar lock check for one package directory and build its report.
pub fn sidecar_locks_report(
    package_directory: &Path
) -> Result<SidecarLocksReport, SidecarLockError> {
    let problems: Vec<SidecarLockProblem> = sidecar_lock_problems(package_directory)?;
    let mut diagnostics: Vec<String> = Vec::new();
    for problem in &problems {
        diagnostics.push(describe_problem(problem, package_directory)?);
    }
    let exit_code: i32 = if problems.is_empty() { 0 } else { 1 };
    return Ok(SidecarLocksReport {
        problems,
        diagnostics,
        exit_code,
    });
}

/// Sidecar tests for the captured real Cargo integration cases.
#[cfg(test)]
#[path = "sidecar_locks_integration_tests.rs"]
mod integration_tests;
/// Sidecar tests for the captured diagnostic text cases.
#[cfg(test)]
#[path = "sidecar_locks_problems_tests.rs"]
mod tests;
