//! What:
//!  The `shell-path` rule kind:
//!  plans a bash file and a fish file that place the checkout's tool directories on PATH.
//! Why:
//!  An interactive shell sources the two files instead of running `jq` over two JSON files.
//!  The plan reads the launcher declaration and the package bin globs,
//!  refuses directories a shell PATH cannot carry,
//!  and hands the ordered entries to the renderers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function shellPathRule(config: ShellPathConfig): Rule
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `collect_committed_directory_entries`,
/// `read_declaration_entries` from `crate::kind_shell_path_entries`.
use crate::kind_shell_path_entries::{
    collect_committed_directory_entries,
    read_declaration_entries,
};
/// Imports `render_bash`,
/// `render_fish` from `crate::kind_shell_path_shell_files`.
use crate::kind_shell_path_shell_files::{
    render_bash,
    render_fish,
};
/// Imports `Change`,
/// `Rule`,
/// `RulePlan` from `crate::rule`.
use crate::rule::{
    Change,
    Rule,
    RulePlan,
};
/// Imports `View` from `crate::view`.
use crate::view::View;
/// Imports `BTreeSet` from `std::collections`.
use std::collections::BTreeSet;

/// What:
///  Environment variables that mark a shell as an agent's shell.
/// Why:
///  The same words chromapm's agent check and the agent hosts use let the
///  generated lines put the shadows first for agents only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AGENT_MARKERS = ['CLAUDECODE', 'CLAUDE_CODE_ENTRYPOINT', 'MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING', 'PI_CODING_AGENT', 'CODEX_THREAD_ID'];
/// ```
pub(crate) const AGENT_MARKERS: &[&str] = &[
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING",
    "PI_CODING_AGENT",
    "CODEX_THREAD_ID",
];

/// What:
///  A planned `shell-path` rule.
/// Why:
///  Holds the launcher declaration path,
/// the package directory globs,
/// and the two shell output paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ShellPathRule implements Rule { id: string; declaration: string; directories: string[]; bashOutput: string; fishOutput: string }
/// ```
pub struct ShellPathRule {
    /// What:
    ///  The rule id from the config entry,
    ///  which events print beside a finding to name the rule.
    /// Why:
    ///  Several `shell-path` rules can be configured,
    ///  so a reader has to know which one planned or refused a file.
    pub id: String,
    /// Repo-relative path of the launcher declaration whose `pathEntries` are read.
    pub declaration: String,
    /// Directory globs for the package bin directories.
    pub directories: Vec<String>,
    /// Repo-relative output path of the bash file.
    pub bash_output: String,
    /// Repo-relative output path of the fish file.
    pub fish_output: String,
}

/// What:
///   How the `shell-path` kind plugs into the engine:
/// its id,
/// its kind name and its plan.
/// Why:
///   The plan reads the launcher declaration and directory globs through the view,
/// then plans both shell files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ShellPathRule implements Rule { id(); kind(); plan(view) }
/// ```
impl Rule for ShellPathRule {
    /// The rule id.
    fn id(&self) -> &str {
        return &self.id;
    }

    /// The kind tag.
    fn kind(&self) -> &str {
        return "shell-path";
    }

    /// Writes both shell files whole.
    fn whole_file(&self) -> bool {
        return true;
    }

    /// What:
    ///  Collect the ordered relative paths and render both shell files.
    /// Why:
    ///  A folder whose name PATH cannot carry fails the run naming it,
    /// and every other folder is quoted for its shell.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plan(view: View): RulePlan
    /// ```
    fn plan(
        &self,
        view: &mut View,
    ) -> Result<RulePlan, Diagnostic> {
        let declaration_entries = read_declaration_entries(view, &self.declaration)?;
        let mut prepended_dirs: Vec<String> = Vec::new();
        let mut appended_dirs: Vec<String> = Vec::new();
        let mut selected: BTreeSet<String> = BTreeSet::new();
        for entry in declaration_entries.before_inherited {
            if selected.insert(entry.clone()) {
                prepended_dirs.push(entry);
            }
        }
        for entry in declaration_entries.after_inherited {
            if selected.insert(entry.clone()) {
                appended_dirs.push(entry);
            }
        }
        let package_dirs = collect_committed_directory_entries(view, &self.directories)?;
        for directory in package_dirs {
            if selected.insert(directory.clone()) {
                appended_dirs.push(directory);
            }
        }
        let root = view.root().to_path_buf();
        // `.iter().chain(...)` walks both lists in one loop without copying either.
        for relative in prepended_dirs.iter().chain(&appended_dirs) {
            let diagnostic_path = root.join(relative);
            let Some(text) = diagnostic_path.to_str() else {
                let message = format!(
                    "the directory {} is not valid UTF-8 and cannot be written into shell code",
                    diagnostic_path.display()
                );
                return Err(Diagnostic::new("path-not-utf8", &message).with_path(relative));
            };
            if relative.contains(':') {
                let message = format!(
                    "the directory {text} holds ':', which splits PATH in bash; rename the directory or stop listing it"
                );
                return Err(
                    Diagnostic::new("path-entry-unrepresentable", &message).with_path(relative)
                );
            }
            if relative.contains('\n') || relative.contains('\r') {
                let message = format!(
                    "the directory {text} holds a line break, which fish_add_path cannot carry in a PATH entry; rename the directory or stop listing it"
                );
                return Err(
                    Diagnostic::new("path-entry-unrepresentable", &message).with_path(relative)
                );
            }
        }
        let bash = render_bash(
            AGENT_MARKERS,
            &prepended_dirs,
            &appended_dirs,
            &self.bash_output,
        );
        let fish = render_fish(
            AGENT_MARKERS,
            &prepended_dirs,
            &appended_dirs,
            &self.fish_output,
        );
        let changes = vec![
            Change::Write {
                path: self.bash_output.clone(),
                content: bash.into_bytes(),
                mode: None,
            },
            Change::Write {
                path: self.fish_output.clone(),
                content: fish.into_bytes(),
                mode: None,
            },
        ];
        // Owned copies of both configured shell file paths for the plan's declared outputs.
        let outputs = vec![self.bash_output.clone(), self.fish_output.clone()];
        return Ok(RulePlan {
            changes,
            outputs,
            warnings: Vec::new(),
            errors: Vec::new(),
        });
    }
}
