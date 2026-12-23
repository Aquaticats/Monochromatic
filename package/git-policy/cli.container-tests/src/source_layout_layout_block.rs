//! What:
//!  One `layout-` block of the repository linter's configuration and every
//!  thing it says that the two layout rules refuse.
//! Why:
//!  A lifted package owes one glob,
//!  both rules at error severity and two allow lists beside its crate,
//!  and a block missing any of them leaves lint red or unenforced.
//!  Captured from `package/git-policy/cli/bin/the-layout-block-a-lifted-package-owes.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import * as lifted from './the-layout-block-a-lifted-package-owes.ts';
//! ```

/// Import serialization for captured block and fault records.
use serde::Serialize;
/// Import JSON values for block fields that carry unknown shapes.
use serde_json::Value;
/// Import ordered maps for rule settings.
use std::collections::BTreeMap;
/// Import path types for list checks.
use std::path::Path;

/// The prefix every layout block's name begins with.
pub const LAYOUT_BLOCK_PREFIX: &str = "layout-";
/// The folder a lifted crate stands in below its package.
pub const CORE_RUST_FOLDER: &str = "core-rust";
/// The ending of every Rust source.
pub const RUST_SOURCE_ENDING: &str = ".rs";
/// The folder rule's diagnostic code.
pub const FOLDER_RULE: &str = "rust/folder-uses-links";
/// The file rule's diagnostic code.
pub const FILE_RULE: &str = "rust/file-order-in-folder";
/// The severity a layout block turns both rules on at.
pub const ERROR_SEVERITY: &str = "error";
/// The folder beside a lifted crate holding its two allow lists.
pub const ALLOW_LIST_FOLDER: &str = "layout-allow-list";
/// The folder rule's allow list file name.
pub const FOLDER_RULE_LIST_FILE: &str = "folder-rule.txt";
/// The file rule's allow list file name.
pub const FILE_RULE_LIST_FILE: &str = "file-rule.txt";

/// The empty text a block's missing text field answers with,
/// so an absent field and one written empty read alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTHING_WRITTEN = '';
/// ```
const NOTHING_WRITTEN: &str = "";

/// What:
///  One thing a block says that the two rules refuse.
/// Why:
///  A reader acts on the block name,
///  and the sentence names the affected package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LayoutBlockFault = { block: string; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayoutBlockFault {
    /// The block's name,
    /// or the configuration file's name when the block itself could not be read.
    pub block: String,
    /// What stands in the block where the shape asks for something else,
    /// written as the sentence a reader acts on.
    pub message: String,
}

/// What:
///  One block as far as this reader questions it.
/// Why:
///  Missing fields answer empty text or an empty list rather than a nullish union.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LayoutBlock = { name: string; files: string[]; rules: Record<string, unknown> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayoutBlock {
    /// The block's `name`,
    /// which carries the package job name and the layout prefix.
    pub name: String,
    /// The globs the block lists as its `files`,
    /// empty when the field holds no list of text.
    pub files: Vec<String>,
    /// The rule settings the block turns on,
    /// kept as raw JSON values because the reader does not shape them.
    pub rules: BTreeMap<String, Value>,
}

/// What:
///  Whether one allow list stands as a regular file,
///  and why no answer came.
/// Why:
///  The linter reads no folder and refuses an unreadable list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListStanding = { stands: boolean; failure: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListStanding {
    /// Whether a regular file answers at the path,
    /// false when nothing stands there or what stands is a folder.
    pub stands: bool,
    /// Why the question could not be answered,
    /// empty when the filesystem answered either way.
    pub failure: String,
}

/// What:
///  One rule of a block as the block writes it.
/// Why:
///  Severity and allow list decide whether the rule holds for the package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LayoutRule = { severity: string; allow: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayoutRule {
    /// The severity the block turns this rule on at,
    /// empty when the rule names none.
    pub severity: String,
    /// The allow list folder the block names for this rule,
    /// empty when the rule names none.
    pub allow: String,
}

/// What:
///  `text_of` reads one text field of a block as a string.
///  Its sibling returning an `Option<&str>` would leave the caller to choose a default at each use.
/// Why:
///  a field a block writes as a number or list answers empty text,
///  so fault sentences always have a word to quote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'string' ? value : '';
/// ```
fn text_of(value: Option<&Value>) -> String {
    return value
        .and_then(Value::as_str)
        .unwrap_or(NOTHING_WRITTEN)
        .to_string();
}

/// What:
///  One configuration array entry read as a layout block.
/// Why:
///  A block that writes nothing is still answered so its faults can name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// blockOf({ value });
/// ```
pub fn block_of(value: &Value) -> LayoutBlock {
    let object = match value.as_object() {
        Some(found) => found,
        None => {
            return LayoutBlock {
                name: NOTHING_WRITTEN.to_string(),
                files: Vec::new(),
                rules: BTreeMap::new(),
            };
        }
    };
    // The string globs the block writes under `files`.
    let mut files: Vec<String> = Vec::new();
    if let Some(entries) = object.get("files").and_then(Value::as_array) {
        for entry in entries {
            if let Some(text) = entry.as_str() {
                files.push(text.to_string());
            }
        }
    }
    // The rule object the block writes, or an empty map.
    let mut rules: BTreeMap<String, Value> = BTreeMap::new();
    if let Some(entries) = object.get("rules").and_then(Value::as_object) {
        for (key, held) in entries {
            let _ = rules.insert(key.clone(), held.clone());
        }
    }
    return LayoutBlock {
        name: text_of(object.get("name")),
        files,
        rules,
    };
}

/// What:
///  One rule of a block's rules object.
/// Why:
///  A missing or wrong-shaped rule answers empty severity and allow list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ruleOf({ rules, code });
/// ```
pub fn rule_of(
    rules: &BTreeMap<String, Value>,
    code: &str,
) -> LayoutRule {
    let settings: &Value = match rules.get(code) {
        Some(found) if found.is_object() => found,
        _ => {
            return LayoutRule {
                severity: NOTHING_WRITTEN.to_string(),
                allow: NOTHING_WRITTEN.to_string(),
            };
        }
    };
    return LayoutRule {
        severity: text_of(settings.get("severity")),
        allow: text_of(settings.get("allow")),
    };
}

/// What:
///  The package folders one block's files name under `package/<job>/core-rust`.
/// Why:
///  A block names exactly one lifted package's crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// packagesOf({ files });
/// ```
pub fn packages_of(files: &[String]) -> Vec<String> {
    // Every package named, once each, in the block's file order.
    let mut found: Vec<String> = Vec::new();
    for file in files {
        let parts: Vec<&str> = file.split('/').collect();
        if parts.first().copied() != Some("package")
            || parts.get(2).copied() != Some(CORE_RUST_FOLDER)
        {
            continue;
        }
        let job: &str = parts.get(1).copied().unwrap_or(NOTHING_WRITTEN);
        if !job.is_empty() && !found.iter().any(|one| return one == job) {
            found.push(job.to_string());
        }
    }
    return found;
}

/// What:
///  The one crate glob a block of this shape writes for one package.
/// Why:
///  The glob is a function of the job name and never typed twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// crateGlobOf({ job });
/// ```
pub fn crate_glob_of(job: &str) -> String {
    return format!("package/{job}/{CORE_RUST_FOLDER}/**/*{RUST_SOURCE_ENDING}");
}

/// What:
///  The allow list of one rule of one package beside its crate.
/// Why:
///  The linter resolves the path written in the configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// allowListOf({ job, file });
/// ```
pub fn allow_list_of(
    job: &str,
    file: &str,
) -> String {
    return format!("package/{job}/{CORE_RUST_FOLDER}/{ALLOW_LIST_FOLDER}/{file}");
}

/// What:
///  Whether one allow list stands as a regular file.
/// Why:
///  The linter refuses a list it cannot read,
///  naming no covered file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listStands({ path });
/// ```
pub fn list_stands(path: &Path) -> ListStanding {
    return match std::fs::metadata(path) {
        Ok(metadata) => ListStanding {
            stands: metadata.is_file(),
            failure: String::new(),
        },
        Err(error) => ListStanding {
            stands: false,
            failure: error.to_string(),
        },
    };
}

/// What:
///  `severity_faults_of` answers one fault when a layout rule is not turned on at error severity.
/// Why:
///  a lifted package's block turns both layout rules on at `error`,
///  and a lower severity leaves its files unchecked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rule.severity === 'error' ? [] : [fault(`The block "${block}" turns ${code} on at ...`)];
/// ```
fn severity_faults_of(
    job: &str,
    block: &str,
    code: &str,
    rule: &LayoutRule,
) -> Vec<LayoutBlockFault> {
    if rule.severity == ERROR_SEVERITY {
        return Vec::new();
    }
    let written: String = if rule.severity == NOTHING_WRITTEN {
        "no severity".to_string()
    } else {
        format!("\"{}\"", rule.severity)
    };
    return vec![LayoutBlockFault {
        block: block.to_string(),
        message: format!(
            "The block \"{block}\" turns {code} on at {written} for {job}, and a layout block of a lifted package turns it on at \"{ERROR_SEVERITY}\", so the rule is not enforced for that package's files."
        ),
    }];
}

/// What:
///  `rule_faults_of` collects every fault one layout rule of one package draws:
///  its severity,
///  its allow list name and whether that list stands as a regular file.
/// Why:
///  one rule's faults are reported together so a reader fixes the block and its files in one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...severityFaultsOf(...), ...allowListFaultsOf(...)];
/// ```
fn rule_faults_of(
    job: &str,
    block: &str,
    code: &str,
    file: &str,
    root: &Path,
    rule: &LayoutRule,
) -> Vec<LayoutBlockFault> {
    // The faults this rule draws, severity first.
    let mut faults: Vec<LayoutBlockFault> = severity_faults_of(job, block, code, rule);
    let owed: String = allow_list_of(job, file);
    if rule.allow != owed {
        let written: String = if rule.allow == NOTHING_WRITTEN {
            "no allow list".to_string()
        } else {
            format!("\"{}\"", rule.allow)
        };
        faults.push(LayoutBlockFault {
            block: block.to_string(),
            message: format!(
                "The block \"{block}\" names {written} for {code}, and the list beside {job}'s crate stands at {owed}."
            ),
        });
    }
    let standing: ListStanding = list_stands(&root.join(owed.as_str()));
    if !standing.stands {
        let tail: String = if standing.failure.is_empty() {
            String::new()
        } else {
            format!(" {}", standing.failure)
        };
        faults.push(LayoutBlockFault {
            block: block.to_string(),
            message: format!(
                "The block \"{block}\" names {code}'s allow list of {job} at {owed}, and no file stands there, so the linter refuses the list and names no file the block covers.{tail}"
            ),
        });
    }
    return faults;
}

/// What:
///  Every fault one block says the shape refuses.
/// Why:
///  The block's files fault comes first,
///  then the folder rule's and file rule's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// faultsOfBlock({ job, block, files, rules, root });
/// ```
pub fn faults_of_block(
    job: &str,
    block: &str,
    files: &[String],
    rules: &BTreeMap<String, Value>,
    root: &Path,
) -> Vec<LayoutBlockFault> {
    let crate_glob: String = crate_glob_of(job);
    // The faults found so far, in the order the shape names them.
    let mut faults: Vec<LayoutBlockFault> = Vec::new();
    if !(files.len() == 1 && files[0] == crate_glob) {
        let glob_word: &str = if files.len() == 1 { "glob" } else { "globs" };
        let written_files: String = if files.is_empty() {
            "none".to_string()
        } else {
            files.join(", ")
        };
        faults.push(LayoutBlockFault {
            block: block.to_string(),
            message: format!(
                "The block \"{block}\" does not name the one glob {crate_glob} that covers {job}'s crate: its \"files\" names {} {glob_word} ({written_files}), and a layout block of a lifted package writes that one.",
                files.len(),
            ),
        });
    }
    let rules_held: [(&str, &str); 2] = [
        (FOLDER_RULE, FOLDER_RULE_LIST_FILE),
        (FILE_RULE, FILE_RULE_LIST_FILE),
    ];
    for (code, file) in rules_held {
        let rule: LayoutRule = rule_of(rules, code);
        faults.extend(rule_faults_of(job, block, code, file, root, &rule));
    }
    return faults;
}
