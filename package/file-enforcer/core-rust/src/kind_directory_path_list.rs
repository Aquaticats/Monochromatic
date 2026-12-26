//! What:
//!  The `directory-path-list` rule kind:
//! a JSON array of the existing non-empty directories matching the globs.
//! Why:
//!  `.cache/package-bin-dirs.json` carries the `package/*/*/node_modules/.bin` directories pnpm created,
//!  which the environment launcher reads for `PATH`;
//!  only directories that exist and hold something are listed,
//!  sorted so the file does not depend on listing order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function directoryPathListRule(output: string, directories: string[]): Rule
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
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

/// What:
///  A planned `directory-path-list` rule.
/// Why:
///  Holds the output path and the directory globs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DirectoryPathListRule implements Rule { id: string; output: string; directories: string[] }
/// ```
pub struct DirectoryPathListRule {
    /// Rule id.
    pub id: String,
    /// Output path.
    pub output: String,
    /// Directory globs.
    pub directories: Vec<String>,
}

/// What:
///  Quote a path as a JSON string.
/// Why:
///  Paths with a quote,
///  a backslash or any control character must not break the generated file;
/// a JSON string forbids raw control characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsonString(text: string): string { return JSON.stringify(text); }
/// ```
fn json_string(text: &str) -> String {
    let mut quoted = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            '\u{8}' => quoted.push_str("\\b"),
            '\u{c}' => quoted.push_str("\\f"),
            // Other control characters become a \uXXXX escape, which JSON strings accept.
            other if other.is_control() => {
                quoted.push_str(&format!("\\u{:04X}", u32::from(other)));
            }
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    return quoted;
}

/// What:
///  Collect the non-empty directories matching the globs,
/// sorted and deduplicated.
/// Why:
///  `directory-path-list` and `shell-path` list package bin directories the same way,
/// so one helper keeps their order and emptiness filter equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectNonEmptyDirectories(view: View, directories: string[]): string[]
/// ```
pub(crate) fn collect_non_empty_directories(
    view: &mut View,
    directories: &[String],
) -> Result<Vec<String>, Diagnostic> {
    let mut found: Vec<String> = Vec::new();
    for pattern in directories {
        for directory in expand_glob(view, pattern, EntryKind::Directory)? {
            if !view.list(&directory)?.is_empty() {
                found.push(directory);
            }
        }
    }
    found.sort();
    found.dedup();
    return Ok(found);
}

/// What:
///   How the `directory-path-list` kind plugs into the engine:
/// its id,
/// its kind name and its plan.
/// Why:
///   The plan lists the directories that match the configured globs,
/// keeps the non-empty ones,
///   and writes the JSON array that names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DirectoryPathListRule implements Rule { id(); kind(); plan(view) }
/// ```
impl Rule for DirectoryPathListRule {
    /// The rule id.
    fn id(&self) -> &str {
        return &self.id;
    }

    /// The kind tag.
    fn kind(&self) -> &str {
        return "directory-path-list";
    }

    /// Writes the whole JSON array file.
    fn whole_file(&self) -> bool {
        return true;
    }

    /// What:
    ///  Expand the globs,
    /// keep non-empty directories,
    /// and render the JSON array.
    /// Why:
    ///  Empty `.bin` directories add nothing to PATH and would churn the file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plan(view: View): RulePlan
    /// ```
    fn plan(
        &self,
        view: &mut View,
    ) -> Result<RulePlan, Diagnostic> {
        let found = collect_non_empty_directories(view, &self.directories)?;
        let mut text = String::from("[");
        if !found.is_empty() {
            text.push('\n');
            for (index, directory) in found.iter().enumerate() {
                if index > 0 {
                    text.push_str(",\n");
                }
                text.push_str("  ");
                text.push_str(&json_string(directory));
            }
            text.push('\n');
        }
        text.push_str("]\n");
        let change = Change::Write {
            path: self.output.clone(),
            content: text.into_bytes(),
            mode: None,
        };
        // What:
        //  `vec![self.output.clone()]` builds a one-element `Vec<String>` holding an OWNED copy of
        //  the configured output path. `.clone()` allocates a fresh `String` copied from the rule's
        //  field; `vec![...]` is a macro that expands to `Vec::from([...])` (siblings: arrays
        //  `[T; N]` and slices `&[T]`).
        // Why:
        //  `RulePlan.outputs` owns its paths out past this call, while the rule only lends its field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outputs = [self.output];
        // ```
        let outputs = vec![self.output.clone()];
        return Ok(RulePlan {
            changes: vec![change],
            outputs,
            warnings: Vec::new(),
            errors: Vec::new(),
        });
    }
}
