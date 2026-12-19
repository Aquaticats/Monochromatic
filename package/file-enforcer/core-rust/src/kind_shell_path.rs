//! What:
//!  The `shell-path` rule kind:
//! writes a bash file and a fish file that append the checkout's tool directories to PATH.
//! Why:
//!  An interactive shell sources the two files instead of running `jq` over two JSON files.
//!  The fixed entries come from the launcher's repository declaration,
//! the package bin directories come from the configured globs,
//! every entry is absolute under the checkout root,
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
/// Imports `BTreeSet` from `std::collections`.
use std::collections::BTreeSet;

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
///  Whether a literal repo-relative path is an existing non-empty directory.
/// Why:
///  Declaration entries are literal paths,
/// never globs,
/// and a folder name may hold `*` or other glob characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directoryExistsAndIsNonEmpty(view: View, relative: string): boolean
/// ```
fn directory_exists_and_is_non_empty(
    view: &mut View,
    relative: &str,
) -> Result<bool, Diagnostic> {
    let mut prefix = String::new();
    for segment in relative.split('/') {
        let entries = view.list(&prefix)?;
        let found = entries
            .iter()
            .any(|(name, kind)| return name == segment && *kind == EntryKind::Directory);
        if !found {
            return Ok(false);
        }
        if prefix.is_empty() {
            prefix.push_str(segment);
        } else {
            prefix.push('/');
            prefix.push_str(segment);
        }
    }
    let contents = view.list(&prefix)?;
    return Ok(!contents.is_empty());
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
            let message = format!("the launcher declaration {declaration} is not valid JSON: {error}");
            return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
        }
    };
    let Some(object) = value.as_object() else {
        let message =
            format!("the launcher declaration {declaration} must be a JSON object with pathEntries");
        return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
    };
    let Some(raw_entries) = object.get("pathEntries") else {
        let message = format!("the launcher declaration {declaration} has no pathEntries array");
        return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
    };
    let Some(entries_array) = raw_entries.as_array() else {
        let message =
            format!("the launcher declaration {declaration} field pathEntries must be an array of strings");
        return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
    };
    let mut entries: Vec<String> = Vec::new();
    for raw in entries_array {
        let Some(entry) = raw.as_str() else {
            let message =
                format!("the launcher declaration {declaration} field pathEntries must hold only strings");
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
///  Render the bash file that appends each path once and exports PATH.
/// Why:
///  A bash case guard skips a folder already on PATH without a regular expression,
/// and exporting PATH makes the append visible to the shell's children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderBash(entries: string[]): string
/// ```
fn render_bash(entries: &[String]) -> String {
    let mut text = String::from("# Generated by file-enforcer; do not edit.\n");
    for path in entries {
        let quoted = quote_bash(path);
        text.push_str("case \":$PATH:\" in\n");
        text.push_str(&format!("  *\":\"{quoted}\":\"*) ;;\n"));
        text.push_str(&format!("  *) PATH=\"$PATH:\"{quoted} ;;\n"));
        text.push_str("esac\n");
    }
    text.push_str("export PATH\n");
    return text;
}

/// What:
///  Render the fish file that appends each path once.
/// Why:
///  `fish_add_path --path --append` appends to PATH directly and skips folders already present,
/// without a regular expression or another program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderFish(entries: string[]): string
/// ```
fn render_fish(entries: &[String]) -> String {
    let mut text = String::from("# Generated by file-enforcer; do not edit.\n");
    for path in entries {
        text.push_str(&format!(
            "fish_add_path --path --append {}\n",
            quote_fish(path)
        ));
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
    ///  Collect the ordered absolute paths and render both shell files.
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
            if selected.contains(&entry) {
                continue;
            }
            if directory_exists_and_is_non_empty(view, &entry)? {
                selected.insert(entry.clone());
                relative_dirs.push(entry);
            }
        }
        let package_dirs = collect_non_empty_directories(view, &self.directories)?;
        for directory in package_dirs {
            if selected.insert(directory.clone()) {
                relative_dirs.push(directory);
            }
        }
        let root = view.root().to_path_buf();
        let mut absolute_paths: Vec<String> = Vec::new();
        for relative in relative_dirs {
            let absolute = root.join(&relative);
            let Some(text) = absolute.to_str() else {
                let message = format!(
                    "the directory {} is not valid UTF-8 and cannot be written into shell code",
                    absolute.display()
                );
                return Err(Diagnostic::new("path-not-utf8", &message).with_path(&relative));
            };
            if text.contains(':') {
                let message = format!(
                    "the directory {text} holds ':', which splits PATH in bash; rename the directory or stop listing it"
                );
                return Err(
                    Diagnostic::new("path-entry-unrepresentable", &message).with_path(&relative)
                );
            }
            if text.contains('\n') || text.contains('\r') {
                let message = format!(
                    "the directory {text} holds a line break, which fish_add_path cannot carry in a PATH entry; rename the directory or stop listing it"
                );
                return Err(
                    Diagnostic::new("path-entry-unrepresentable", &message).with_path(&relative)
                );
            }
            absolute_paths.push(text.to_string());
        }
        let bash = render_bash(&absolute_paths);
        let fish = render_fish(&absolute_paths);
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
