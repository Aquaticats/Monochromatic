//! What:
//!  What the sidecar compile check command prints and the exit code it sets.
//! Why:
//!  The command prints one diagnostic per refused sidecar and exits one when any remains.
//!  Captured from `package/git-policy/cli/bin/native-sidecar-compiles.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const problems = await sidecarCompileProblems({ packageDirectory });
//! // for (const problem of problems) console.error(describeCompileProblem({ problem }));
//! // if (problems.length > 0) process.exitCode = 1;
//! ```

/// Import the compile refusal type.
/// What:
///     `SidecarCompileError` carries a failed start,
///     a missed deadline or a traversal error.
/// Why:
///     The report returns it unchanged to the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SidecarCompileError } from './sidecar_command_compile_error.rs';
/// ```
use crate::sidecar_command_compile_error::SidecarCompileError;
/// Import the compile problem record and diagnostic formatter.
/// What:
///     `SidecarCompileProblem` stores one refused sidecar and `describe_compile_problem` renders its block.
/// Why:
///     The report keeps both the typed problems and the exact printed lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describeCompileProblem, type SidecarCompileProblem } from './native-sidecar-compile-check.ts';
/// ```
use crate::sidecar_command_compile_problem::{
    SidecarCompileProblem,
    describe_compile_problem,
};
/// Import the sidecar compile reader.
/// What:
///     `sidecar_compile_problems` returns every sidecar cargo refused.
/// Why:
///     The report starts from that typed problem list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sidecarCompileProblems } from './native-sidecar-compile-check.ts';
/// ```
use crate::sidecar_command_compile_reader::sidecar_compile_problems;
/// Import path types for the checked package directory.
/// What:
///     `Path` is a borrowed filesystem path;
/// its siblings are `PathBuf` and `&str`.
/// Why:
///     The report is produced for the caller's package directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // packageDirectory: string
/// ```
use std::path::Path;

/// What:
///  The problems,
///  printed diagnostics and exit code of one sidecar compile check.
/// Why:
///  The command and its fixture tests compare the typed problems and exact output together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SidecarBuildsReport = {
///   readonly problems: readonly SidecarCompileProblem[];
///   readonly diagnostics: readonly string[];
///   readonly exitCode: number;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SidecarBuildsReport {
    /// What:
    ///  Refused sidecars in sidecar-name order.
    /// Why:
    ///  Callers inspect which sidecars failed and why.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// problems;
    /// ```
    pub problems: Vec<SidecarCompileProblem>,
    /// What:
    ///  One diagnostic block per refused sidecar.
    /// Why:
    ///  The command prints these exact lines to standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// diagnostics;
    /// ```
    pub diagnostics: Vec<String>,
    /// What:
    ///  Zero when every sidecar compiled,
    ///  one otherwise.
    /// Why:
    ///  Pants reads the task result from the exit code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// exitCode;
    /// ```
    pub exit_code: i32,
}

/// What:
///  Run the sidecar compile check for one package directory and build its report.
/// Why:
///  The command and the captured behavior share one path from sidecars to output and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sidecarCompilesReport(packageDirectory: string): Promise<SidecarBuildsReport> { ... }
/// ```
pub fn sidecar_builds_report(
    package_directory: &Path
) -> Result<SidecarBuildsReport, SidecarCompileError> {
    let problems: Vec<SidecarCompileProblem> = sidecar_compile_problems(package_directory)?;
    let mut diagnostics: Vec<String> = Vec::new();
    for problem in &problems {
        diagnostics.push(describe_compile_problem(problem));
    }
    let exit_code: i32 = if problems.is_empty() { 0 } else { 1 };
    return Ok(SidecarBuildsReport {
        problems,
        diagnostics,
        exit_code,
    });
}
