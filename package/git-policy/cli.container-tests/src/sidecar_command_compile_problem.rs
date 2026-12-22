//! What:
//!  The sidecar compile problem record,
//!  cargo refusal line selection and the human-readable compile diagnostic.
//! Why:
//!  The compile check reports the first `error` line cargo printed,
//!  falls back to the last non-empty line,
//!  and names the Pants task that shows the whole compile.
//!  Captured from `package/git-policy/cli/bin/native-sidecar-compile-check.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { compileRefusalLine, describeCompileProblem, type SidecarCompileProblem } from './native-sidecar-compile-check.ts';
//! ```

/// Import the shared Pants task command builder.
/// What:
///     `pants_task_command_of` renders `//package/<path>:<task>` from an absolute package directory.
/// Why:
///     The compile diagnostic names the same Pants task as the lock diagnostic,
///     with `lint.types` instead of `lock.members`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pantsTaskCommandOf } from './native-sidecar-lock-check.ts';
/// ```
use crate::sidecar_locks_problems::pants_task_command_of;
/// Import serialization and deserialization for captured fixture records.
/// What:
///     `Serialize` and `Deserialize` derive JSON conversions for a typed record.
/// Why:
///     `compile-cases.json` stores and compares `SidecarCompileProblem` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SidecarCompileProblem = { readonly sidecar: string; readonly directory: string; readonly refusal: string };
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import path types for the sidecar directory.
/// What:
///     `PathBuf` is an owned filesystem path;
/// its siblings are `&Path` and `String`.
/// Why:
///     The problem names the directory whose Pants task compiles the sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directory: string = basename(directory);
/// ```
use std::path::PathBuf;

/// What:
///  One sidecar crate that cargo refused to compile against the published types.
/// Why:
///  The report carries the sidecar's name,
///  its directory and cargo's first refusal line together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SidecarCompileProblem = { readonly sidecar: string; readonly directory: string; readonly refusal: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SidecarCompileProblem {
    /// What:
    ///  The sidecar directory's base name,
    ///  such as `cli.fuzz`.
    /// Why:
    ///  The diagnostic starts with the sidecar that failed to compile.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sidecar: basename(directory);
    /// ```
    pub sidecar: String,
    /// What:
    ///  The absolute sidecar directory,
    ///  which names the Pants task that compiles it.
    /// Why:
    ///  `describe_compile_problem` builds the task address from this path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// directory;
    /// ```
    pub directory: PathBuf,
    /// What:
    ///  Cargo's first error line,
    ///  its fallback line,
    ///  or the status-and-signal sentence when cargo printed no line.
    /// Why:
    ///  The diagnostic quotes cargo's own refusal under the sidecar's name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refusal;
    /// ```
    pub refusal: String,
}

/// What:
///  Remove JavaScript whitespace,
///  including a byte-order mark,
///  from one line.
/// Why:
///  `compileRefusalLine` trims each line before selecting an error line or fallback line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trimmed(line: string): string { return line.trim(); }
/// ```
fn trimmed_line(line: &str) -> &str {
    return line.trim_matches(|character: char| -> bool {
        return character.is_whitespace() || character == '\u{feff}';
    });
}

/// What:
///  Select the line of cargo's output that says what it refused.
/// Why:
///  Cargo prints progress,
///  lock waits and warnings before an error,
///  and the first line that starts with `error` is the line a person needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compileRefusalLine({ output }: { readonly output: string }): string {
///   const lines = output.split('\n').map((line) => line.trim()).filter((line) => line !== '');
///   return lines.find((line) => line.startsWith('error')) ?? lines.at(-1) ?? '';
/// }
/// ```
pub fn compile_refusal_line(output: &str) -> String {
    let mut last_non_empty: Option<&str> = None;
    for line in output.split('\n') {
        let trimmed: &str = trimmed_line(line);
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("error") {
            return trimmed.to_string();
        }
        last_non_empty = Some(trimmed);
    }
    match last_non_empty {
        Some(line) => {
            return line.to_string();
        }
        None => {
            return String::new();
        }
    }
}

/// What:
///  The lines telling a person which sidecar no longer compiles and what compiles it.
/// Why:
///  The command prints one such block per refused sidecar,
///  naming cargo's line and the Pants task that shows the whole compile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeCompileProblem({ problem }: { readonly problem: SidecarCompileProblem }): string {
///   const command = pantsTaskCommandOf({ directory: problem.directory, task: 'lint.types' });
///   return [
///     `${problem.sidecar}: no longer compiles against the types this package publishes`,
///     `  ${problem.refusal}`,
///     `Run \`${command}\` to see the whole compile.`,
///   ].join('\n');
/// }
/// ```
pub fn describe_compile_problem(problem: &SidecarCompileProblem) -> String {
    let directory_text: String = problem.directory.to_string_lossy().into_owned();
    let command: String = pants_task_command_of(directory_text.as_str(), "lint.types");
    let lines: [String; 3] = [
        format!(
            "{}: no longer compiles against the types this package publishes",
            problem.sidecar
        ),
        format!("  {}", problem.refusal),
        format!("Run `{command}` to see the whole compile."),
    ];
    return lines.join("\n");
}
