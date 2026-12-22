//! What:
//!  Every fault one lifted package's layout block draws.
//! Why:
//!  The files glob,
//!  errors severity and both allow lists and their standings
//!  are checked for one package and answered in the TypeScript order.
//!  Captured from `the-layout-block-a-lifted-package-owes.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { faultsOfBlock } from './the-layout-block-a-lifted-package-owes.ts';
//! ```

/// Import the block records and path rules.
use crate::source_groups_layout_block_record::{
    ERROR_SEVERITY,
    FILE_RULE,
    FILE_RULE_LIST_FILE,
    FOLDER_RULE,
    FOLDER_RULE_LIST_FILE,
    LayoutBlockFault,
    LayoutRule,
    allow_list_of,
    crate_glob_of,
    list_stands,
    rule_of,
};
/// Import JSON values for rule settings.
use serde_json::Value;
/// Import maps for rule objects.
use serde_json::Map;
/// Import paths for the repository root.
use std::path::Path;

/// The two rules a block of this shape turns on,
/// each with its allow-list file name.
const RULES_OF_A_BLOCK: &[(&str, &str)] = &[
    (FOLDER_RULE, FOLDER_RULE_LIST_FILE),
    (FILE_RULE, FILE_RULE_LIST_FILE),
];

/// The fault one rule draws when it is not turned on at `"error"`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// severityFaultOf({ job, block, code, rule })
/// ```
fn severity_fault_of(
    job: &str,
    block: &str,
    code: &str,
    rule: &LayoutRule,
) -> Vec<LayoutBlockFault> {
    if rule.severity == ERROR_SEVERITY {
        return Vec::new();
    }
    let written: String = if rule.severity.is_empty() {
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

/// Every fault one rule of one package draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ruleFaultsOf({ job, block, code, file, root, rule })
/// ```
fn rule_faults_of(
    job: &str,
    block: &str,
    code: &str,
    file: &str,
    root: &Path,
    rule: &LayoutRule,
) -> Vec<LayoutBlockFault> {
    // Every fault this rule draws.
    let mut faults: Vec<LayoutBlockFault> = severity_fault_of(job, block, code, rule);
    // The allow list this rule of this package owes.
    let owed: String = allow_list_of(job, file);
    if rule.allow != owed {
        let written: String = if rule.allow.is_empty() {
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
    // What stands at the allow list this rule owes.
    let standing = list_stands(&root.join(&owed));
    if !standing.stands {
        let suffix: String = if standing.failure.is_empty() {
            String::new()
        } else {
            format!(" {}", standing.failure)
        };
        faults.push(LayoutBlockFault {
            block: block.to_string(),
            message: format!(
                "The block \"{block}\" names {code}'s allow list of {job} at {owed}, and no file stands there, so the linter refuses the list and names no file the block covers.{suffix}"
            ),
        });
    }
    return faults;
}

/// Everything one block says that the shape refuses,
/// for the one package it covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await faultsOfBlock({ job, block, files, rules, root })
/// ```
pub fn faults_of_block(
    job: &str,
    block: &str,
    files: &[String],
    rules: &Map<String, Value>,
    root: &Path,
) -> Vec<LayoutBlockFault> {
    // The one glob this block owes for the package's crate.
    let crate_glob: String = crate_glob_of(job);
    // The fault the files list draws, when it is not that one glob.
    let mut faults: Vec<LayoutBlockFault> = Vec::new();
    if files.len() != 1 || files.first().map(String::as_str) != Some(crate_glob.as_str()) {
        let count: usize = files.len();
        let glob_word: &str = if count == 1 {
            "glob"
        } else {
            "globs"
        };
        let listed: String = if files.is_empty() {
            "none".to_string()
        } else {
            files.join(", ")
        };
        faults.push(LayoutBlockFault {
            block: block.to_string(),
            message: format!(
                "The block \"{block}\" does not name the one glob {crate_glob} that covers {job}'s crate: its \"files\" names {count} {glob_word} ({listed}), and a layout block of a lifted package writes that one."
            ),
        });
    }
    // The two rules' own faults, the folder rule's first.
    for (code, file) in RULES_OF_A_BLOCK {
        let rule: LayoutRule = rule_of(rules, code);
        faults.extend(rule_faults_of(job, block, code, file, root, &rule));
    }
    return faults;
}
