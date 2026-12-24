//! What:
//!  The constants,
//!  shapes and field readers of one lifted package's layout block.
//! Why:
//!  The configuration reading and the block checks share the same names,
//!  glob spellings and allow-list spellings.
//!  Captured from `the-layout-block-a-lifted-package-owes.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { blockOf, ruleOf, packagesOf, crateGlobOf, allowListOf, listStands } from './the-layout-block-a-lifted-package-owes.ts';
//! ```

/// Import serialization for fixture comparisons.
use serde::Serialize;
/// Import maps for rule objects.
use serde_json::Map;
/// Import JSON values for rule settings.
use serde_json::Value;
/// Import filesystem metadata for allow-list standing.
use std::path::Path;

/// What every block of this shape is called.
pub const LAYOUT_BLOCK_PREFIX: &str = "layout-";
/// The folder a lifted library's crate stands in.
pub const CORE_RUST_FOLDER: &str = "core-rust";
/// The ending every Rust source's name carries.
pub const RUST_SOURCE_ENDING: &str = ".rs";
/// The folder rule's diagnostic code.
pub const FOLDER_RULE: &str = "rust/folder-uses-links";
/// The file rule's diagnostic code.
pub const FILE_RULE: &str = "rust/file-order-in-folder";
/// The severity at which a block of this shape turns a rule on.
pub const ERROR_SEVERITY: &str = "error";
/// The folder beside a crate that holds its two allow lists.
pub const ALLOW_LIST_FOLDER: &str = "layout-allow-list";
/// The folder rule's allow-list file name.
pub const FOLDER_RULE_LIST_FILE: &str = "folder-rule.txt";
/// The file rule's allow-list file name.
pub const FILE_RULE_LIST_FILE: &str = "file-rule.txt";

/// One thing a block says that the two layout rules refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LayoutBlockFault = { readonly block: string; readonly message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayoutBlockFault {
    /// The block's name,
    /// or the configuration file's name.
    pub block: String,
    /// What stands where the shape asks for something else.
    pub message: String,
}

/// One block of the configuration as far as this reading asks about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LayoutBlock = { readonly name: string; readonly files: readonly string[]; readonly rules: Readonly<Record<string, unknown>> };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutBlock {
    /// The block's name,
    /// empty when it writes none.
    pub name: String,
    /// The globs its files name,
    /// in order.
    pub files: Vec<String>,
    /// The rules it turns on by code.
    pub rules: Map<String, Value>,
}

/// Whether one allow list stands as a regular file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListStanding = { readonly stands: boolean; readonly failure: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListStanding {
    /// Whether a regular file answers at the list's path.
    pub stands: bool,
    /// Why the question could not be answered,
    /// empty when it could.
    pub failure: String,
}

/// One rule of a block as the block writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LayoutRule = { readonly severity: string; readonly allow: string };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LayoutRule {
    /// The severity the rule is turned on at.
    pub severity: String,
    /// The allow list the rule names.
    pub allow: String,
}

/// One field's text,
/// or empty when the field holds something else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOf({ value }): string { return typeof value === 'string' ? value : ''; }
/// ```
fn text_of(value: Option<&Value>) -> String {
    return match value.and_then(Value::as_str) {
        Some(text) => text.to_string(),
        None => String::new(),
    };
}

/// Read one entry of the configuration's array as a block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// blockOf({ value })
/// ```
pub fn block_of(value: &Value) -> LayoutBlock {
    if !value.is_object() {
        return LayoutBlock::default();
    }
    // The string globs the files array holds.
    let mut files: Vec<String> = Vec::new();
    if let Some(Value::Array(items)) = value.get("files") {
        for item in items {
            if let Some(text) = item.as_str() {
                files.push(text.to_string());
            }
        }
    }
    // The rules object, or an empty map when the block writes another value.
    let mut rules: Map<String, Value> = Map::new();
    if let Some(Value::Object(written)) = value.get("rules") {
        rules = written.clone();
    }
    return LayoutBlock {
        name: text_of(value.get("name")),
        files,
        rules,
    };
}

/// Read one rule of a block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ruleOf({ rules, code })
/// ```
pub fn rule_of(
    rules: &Map<String, Value>,
    code: &str,
) -> LayoutRule {
    let settings = match rules.get(code) {
        Some(found) if found.is_object() => found,
        _ => return LayoutRule::default(),
    };
    return LayoutRule {
        severity: text_of(settings.get("severity")),
        allow: text_of(settings.get("allow")),
    };
}

/// The package job names one block's files name under `package/<job>/core-rust`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// packagesOf({ files })
/// ```
pub fn packages_of(files: &[String]) -> Vec<String> {
    // Every package named once, in the order the files name them.
    let mut found: Vec<String> = Vec::new();
    for file in files {
        let parts: Vec<&str> = file.split('/').collect();
        if parts.first().copied() != Some("package")
            || parts.get(2).copied() != Some(CORE_RUST_FOLDER)
        {
            continue;
        }
        let job: &str = parts.get(1).copied().unwrap_or("");
        if !job.is_empty() && !found.iter().any(|one| return one == job) {
            found.push(job.to_string());
        }
    }
    return found;
}

/// The one glob a block of this shape writes for one package's crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// crateGlobOf({ job })
/// ```
pub fn crate_glob_of(job: &str) -> String {
    return format!("package/{job}/{CORE_RUST_FOLDER}/**/*{RUST_SOURCE_ENDING}");
}

/// The allow list of one rule of one package beside its crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// allowListOf({ job, file })
/// ```
pub fn allow_list_of(
    job: &str,
    file: &str,
) -> String {
    return format!("package/{job}/{CORE_RUST_FOLDER}/{ALLOW_LIST_FOLDER}/{file}");
}

/// Whether one allow list stands as the regular file the linter reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await listStands({ path })
/// ```
pub fn list_stands(path: &Path) -> ListStanding {
    return match std::fs::metadata(path) {
        Ok(found) => ListStanding {
            stands: found.is_file(),
            failure: String::new(),
        },
        Err(error) => ListStanding {
            stands: false,
            failure: error.to_string(),
        },
    };
}
