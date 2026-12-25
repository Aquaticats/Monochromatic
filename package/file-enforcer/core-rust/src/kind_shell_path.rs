//! What:
//!  The `shell-path` rule kind:
//! writes a bash file and a fish file that append the checkout's tool directories to PATH.
//! Why:
//!  An interactive shell sources the two files instead of running `jq` over two JSON files.
//!  The fixed entries come from the launcher's repository declaration,
//! the package bin directories come from the committed package manifests matching the configured globs,
//! every entry is relative to the checkout root each file finds when sourced,
//! and the generated code holds no regular expression and calls no other program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function shellPathRule(config: ShellPathConfig): Rule
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `collect_non_empty_directories` from `crate::kind_directory_path_list`.
use crate::kind_directory_path_list::collect_non_empty_directories;
/// Imports `parent_directory` from `crate::path_text`.
use crate::path_text::parent_directory;
/// Imports `EntryKind` from `crate::real_fs`.
use crate::real_fs::EntryKind;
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
/// Imports `expand_glob` from `crate::view_glob`.
use crate::view_glob::expand_glob;
/// Imports `BTreeSet` from `std::collections`.
use std::collections::BTreeSet;

/// The directory suffix whose globs name package bin folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NODE_MODULES_BIN = 'node_modules/.bin';
/// ```
const NODE_MODULES_BIN: &str = "node_modules/.bin";

/// The leading-slash suffix a configured package bin glob ends with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NODE_MODULES_BIN_SUFFIX = '/node_modules/.bin';
/// ```
const NODE_MODULES_BIN_SUFFIX: &str = "/node_modules/.bin";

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
    /// Rule id.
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
///  Whether a declared path entry is a safe checkout-relative directory path.
/// Why:
///  The declaration is data outside this crate,
/// so an absolute path or a `..` segment is refused before it is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSafeRelativePath(entry: string): boolean
/// ```
fn is_safe_relative_path(entry: &str) -> bool {
    if entry.is_empty() || entry.starts_with('/') {
        return false;
    }
    for segment in entry.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return false;
        }
    }
    return true;
}

/// What:
///  Collect the package bin folders from committed package manifests matching the globs.
/// Why:
///  A package folder whose `node_modules/.bin` is absent on this checkout must still be listed,
/// so two checkouts of one commit generate the same file;
/// a glob ending in `node_modules/.bin` names package bin folders and is derived from the `package.json` of each matching package folder.
///  Any other directory glob keeps listing existing non-empty directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectCommittedPackageBinDirectories(view: View, directories: string[]): string[]
/// ```
fn collect_committed_directory_entries(
    view: &mut View,
    directories: &[String],
) -> Result<Vec<String>, Diagnostic> {
    let mut found: Vec<String> = Vec::new();
    for pattern in directories {
        let package_prefix = if pattern == NODE_MODULES_BIN {
            Some("")
        } else {
            pattern.strip_suffix(NODE_MODULES_BIN_SUFFIX)
        };
        if let Some(prefix) = package_prefix {
            let manifest_glob = if prefix.is_empty() {
                String::from("package.json")
            } else {
                format!("{prefix}/package.json")
            };
            for manifest in expand_glob(view, &manifest_glob, EntryKind::File)? {
                let package_dir = parent_directory(&manifest);
                if package_dir.is_empty() {
                    found.push(NODE_MODULES_BIN.to_string());
                } else {
                    found.push(format!("{package_dir}/{NODE_MODULES_BIN}"));
                }
            }
            continue;
        }
        for directory in collect_non_empty_directories(view, std::slice::from_ref(pattern))? {
            found.push(directory);
        }
    }
    found.sort();
    found.dedup();
    return Ok(found);
}

/// What:
///  How many parent segments a repo-relative file path has.
/// Why:
///  A generated shell file climbs that many `..` steps from its own directory to the checkout root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parentDepth(path: string): number
/// ```
fn parent_depth(path: &str) -> usize {
    let parent = parent_directory(path);
    if parent.is_empty() {
        return 0;
    }
    return parent.split('/').count();
}

/// What:
///  Read the `pathEntries` array from the launcher declaration through the view.
/// Why:
///  The launcher's declaration is the one owner of the fixed path entries;
/// the view records the read so watch follows the declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readDeclarationEntries(view: View, declaration: string): string[]
/// ```
fn read_declaration_entries(
    view: &mut View,
    declaration: &str,
) -> Result<Vec<String>, Diagnostic> {
    let Some(text) = view.read_text(declaration)? else {
        let message = format!("the launcher declaration {declaration} does not exist");
        return Err(Diagnostic::new("input-missing", &message).with_path(declaration));
    };
    let value: serde_json::Value = match serde_json::from_str(&text) {
        Ok(parsed) => parsed,
        Err(error) => {
            let message =
                format!("the launcher declaration {declaration} is not valid JSON: {error}");
            return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
        }
    };
    let Some(object) = value.as_object() else {
        let message = format!(
            "the launcher declaration {declaration} must be a JSON object with pathEntries"
        );
        return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
    };
    let Some(raw_entries) = object.get("pathEntries") else {
        let message = format!("the launcher declaration {declaration} has no pathEntries array");
        return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
    };
    let Some(entries_array) = raw_entries.as_array() else {
        let message = format!(
            "the launcher declaration {declaration} field pathEntries must be an array of strings"
        );
        return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
    };
    let mut entries: Vec<String> = Vec::new();
    for raw in entries_array {
        let Some(entry) = raw.as_str() else {
            let message = format!(
                "the launcher declaration {declaration} field pathEntries must hold only strings"
            );
            return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
        };
        if !is_safe_relative_path(entry) {
            let message = format!(
                "the launcher declaration {declaration} pathEntries holds {entry:?}, which is not a checkout-relative path without empty, . or .. segments"
            );
            return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
        }
        entries.push(entry.to_string());
    }
    return Ok(entries);
}

/// What:
///  Quote text as one bash single-quoted literal.
/// Why:
///  Every generated path is quoted at the point it is written,
/// so spaces,
///  quotes,
///  `$`,
///  backslashes,
///  newlines and stars stay literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quoteBash(text: string): string
/// ```
fn quote_bash(text: &str) -> String {
    let mut quoted = String::from("'");
    for character in text.chars() {
        if character == '\'' {
            quoted.push_str("'\\''");
        } else {
            quoted.push(character);
        }
    }
    quoted.push('\'');
    return quoted;
}

/// What:
///  Quote text as one fish single-quoted literal.
/// Why:
///  Fish single quotes hold every character except `\` and `'`,
/// which are escaped with their own backslash escapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quoteFish(text: string): string
/// ```
fn quote_fish(text: &str) -> String {
    let mut quoted = String::from("'");
    for character in text.chars() {
        match character {
            '\\' => quoted.push_str("\\\\"),
            '\'' => quoted.push_str("\\'"),
            other => quoted.push(other),
        }
    }
    quoted.push('\'');
    return quoted;
}

/// What:
///  Render the bash file that finds the checkout root,
/// appends each existing folder once,
///  and exports PATH.
/// Why:
///  The file holds only repo-relative paths,
/// so every checkout of one commit generates the same text;
/// a `[ -d ]` test skips a folder this checkout does not have,
/// and a bash case guard skips a folder already on PATH without a regular expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderBash(entries: string[], outputPath: string): string
/// ```
fn render_bash(
    entries: &[String],
    output_path: &str,
) -> String {
    let ascend = "/..".repeat(parent_depth(output_path));
    let mut text = String::from("# Generated by file-enforcer; do not edit.\n");
    text.push_str("case \"${BASH_SOURCE[0]}\" in\n");
    text.push_str("  */*) _file_enforcer_dir=\"${BASH_SOURCE[0]%/*}\" ;;\n");
    text.push_str("  *) _file_enforcer_dir=. ;;\n");
    text.push_str("esac\n");
    text.push_str(&format!(
        "_file_enforcer_root=\"$(cd -- \"$_file_enforcer_dir{ascend}\" && pwd)\"\n"
    ));
    for path in entries {
        let quoted = quote_bash(&format!("/{path}"));
        text.push_str(&format!(
            "_file_enforcer_path=\"$_file_enforcer_root\"{quoted}\n"
        ));
        text.push_str("if [ -d \"$_file_enforcer_path\" ]; then\n");
        text.push_str("  case \":$PATH:\" in\n");
        text.push_str("    *\":$_file_enforcer_path:\"*) ;;\n");
        text.push_str("    *) PATH=\"$PATH:$_file_enforcer_path\" ;;\n");
        text.push_str("  esac\n");
        text.push_str("fi\n");
    }
    text.push_str("unset _file_enforcer_dir _file_enforcer_root _file_enforcer_path\n");
    text.push_str("export PATH\n");
    return text;
}

/// What:
///  Render the fish file that finds the checkout root and appends each relative folder.
/// Why:
///  The file holds only repo-relative paths,
/// so every checkout of one commit generates the same text;
/// `fish_add_path --path --append` skips a folder this checkout does not have,
/// appends a missing folder once,
///  and uses no regular expression or other program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderFish(entries: string[], outputPath: string): string
/// ```
fn render_fish(
    entries: &[String],
    output_path: &str,
) -> String {
    let ascend = "/..".repeat(parent_depth(output_path));
    let mut text = String::from("# Generated by file-enforcer; do not edit.\n");
    text.push_str("set -l _file_enforcer_dir (status dirname)\n");
    text.push_str(&format!(
        "set -l _file_enforcer_root (path resolve \"$_file_enforcer_dir{ascend}\")\n"
    ));
    for path in entries {
        let quoted = quote_fish(&format!("/{path}"));
        text.push_str(&format!(
            "set -l _file_enforcer_path \"$_file_enforcer_root\"{quoted}\n"
        ));
        text.push_str("fish_add_path --path --append \"$_file_enforcer_path\"\n");
    }
    return text;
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
        let mut relative_dirs: Vec<String> = Vec::new();
        let mut selected: BTreeSet<String> = BTreeSet::new();
        for entry in declaration_entries {
            if selected.insert(entry.clone()) {
                relative_dirs.push(entry);
            }
        }
        let package_dirs = collect_committed_directory_entries(view, &self.directories)?;
        for directory in package_dirs {
            if selected.insert(directory.clone()) {
                relative_dirs.push(directory);
            }
        }
        let root = view.root().to_path_buf();
        for relative in &relative_dirs {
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
        let bash = render_bash(&relative_dirs, &self.bash_output);
        let fish = render_fish(&relative_dirs, &self.fish_output);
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
        return Ok(RulePlan {
            changes,
            warnings: Vec::new(),
            errors: Vec::new(),
        });
    }
}
