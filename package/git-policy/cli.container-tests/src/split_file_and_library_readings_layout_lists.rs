//! What:
//!  The two layout allow lists one standing lifted package owes,
//!  and the list readings,
//!  counts and clauses rounds three and nine share.
//! Why:
//!  A list a package owes and no file stands at is a finding of both lines,
//!  and both lines name the same packages in the plan's lift order.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-file-readings.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // packageListsOf, listsThatStand, listsThatAreMissing, entriesOfTheLists,
//! // missingListsSaid, fileLoopsOf, fileRuleListOf, folderRuleListOf
//! ```

/// Import the standing lifted package reader and record.
use crate::split_lifted_crate_names_standing_packages::{
    StandingLiftedPackage,
    standing_lifted_packages_of,
};
/// Import the file probe and text reader.
use crate::split_placement_inputs::{
    exists,
    read_text,
};
/// Import the file-loop entry constant.
use crate::split_placement_inputs::FILE_USES_ENTRY;
/// Import the line and tree-name readers.
use crate::split_syntax_in_code_lines::{
    entry_lines,
    name_in_tree,
};
/// Import the round refusal type.
use crate::split_file_and_library_readings_error::SplitFileAndLibraryReadingsError;
/// Import serialization for captured records.
use serde::Serialize;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One lifted package's list of one layout rule as a round reads it.
/// Why:
///  A list that does not stand is the round's finding,
///  never a thrown error,
///  so its entries are absent rather than empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageListReading = {
///   readonly library: string;
///   readonly list: string;
///   readonly entries?: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PackageListReading {
    /// The library whose list it is.
    pub library: String,
    /// The list's path as a reader opens it from the repository root.
    pub list: String,
    /// The list's entries,
    /// absent when no file stands at its path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entries: Option<Vec<String>>,
}

/// What:
///  What one rule's lists answer.
/// Why:
///  A line that cannot learn which packages to read has not read them,
///  so the plan's refusal travels beside the lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageListsReading = {
///   readonly lists: readonly PackageListReading[];
///   readonly problem?: string;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PackageListsReading {
    /// One list per standing package in the plan's lift order.
    pub lists: Vec<PackageListReading>,
    /// Why no lifted package is known,
    /// absent when the plan's list was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

/// What:
///  Read the list one layout rule owes for each lifted package whose manifest
///  stands.
/// Why:
///  Both layout rounds read the same standing packages and only the list path
///  each is owed differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function packageListsOf({ root, listOf }): Promise<PackageListsReading>
/// ```
pub fn package_lists_of<ListOf>(
    root: &Path,
    list_of: ListOf,
) -> Result<PackageListsReading, SplitFileAndLibraryReadingsError>
where
    ListOf: Fn(&StandingLiftedPackage) -> PathBuf,
{
    // The standing packages in lift order and the plan's refusal when unread.
    let reading = standing_lifted_packages_of(root)?;
    // One reading per standing package.
    let mut lists: Vec<PackageListReading> = Vec::new();
    for package in &reading.packages {
        // The absolute path of the list this rule owes for the package.
        let path: PathBuf = list_of(package);
        // The same path as the line names it.
        let list: String = name_in_tree(root, path.as_path());
        if !exists(path.as_path()) {
            lists.push(PackageListReading {
                library: package.library.clone(),
                list,
                entries: None,
            });
            continue;
        }
        // The list's entries.
        let text: String = read_text(path.as_path())?;
        lists.push(PackageListReading {
            library: package.library.clone(),
            list,
            entries: Some(entry_lines(text.as_str())),
        });
    }
    return Ok(PackageListsReading {
        lists,
        problem: reading.problem,
    });
}

/// What:
///  The lists a rule owes that stand and were read.
/// Why:
///  Only a standing list's entries count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listsThatStand({ lists }) { return lists.filter((one) => one.entries !== undefined); }
/// ```
pub fn lists_that_stand(lists: &[PackageListReading]) -> Vec<&PackageListReading> {
    // The lists whose entries were read.
    let mut found: Vec<&PackageListReading> = Vec::new();
    for one in lists {
        if one.entries.is_some() {
            found.push(one);
        }
    }
    return found;
}

/// What:
///  The standing packages that owe a list of the rule and have none.
/// Why:
///  Each one is a clause of the round's printed reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listsThatAreMissing({ lists }) { return lists.filter((one) => one.entries === undefined); }
/// ```
pub fn lists_that_are_missing(lists: &[PackageListReading]) -> Vec<&PackageListReading> {
    // The lists no file stands at.
    let mut found: Vec<&PackageListReading> = Vec::new();
    for one in lists {
        if one.entries.is_none() {
            found.push(one);
        }
    }
    return found;
}

/// What:
///  Every entry the read lists hold together.
/// Why:
///  The line prints the total entries of the package lists it read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entriesOfTheLists({ lists }): readonly string[] { return lists.flatMap((one) => one.entries ?? []); }
/// ```
pub fn entries_of_the_lists(lists: &[&PackageListReading]) -> Vec<String> {
    // The entries collected in list order.
    let mut entries: Vec<String> = Vec::new();
    for one in lists {
        if let Some(held) = &one.entries {
            entries.extend(held.iter().cloned());
        }
    }
    return entries;
}

/// What:
///  The clause naming each package that owes a list and has none,
///  with the path it was owed at.
/// Why:
///  A standing package without its list keeps the round not done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingListsSaid({ missing, rule }): string {
///   return missing.map((one) => `no ${rule} stands for ${one.library} at ${one.list}`).join('; ');
/// }
/// ```
pub fn missing_lists_said(
    missing: &[&PackageListReading],
    rule: &str,
) -> String {
    // One clause per package whose list is absent.
    let mut clauses: Vec<String> = Vec::new();
    for one in missing {
        clauses.push(format!(
            "no {rule} stands for {} at {}",
            one.library, one.list
        ));
    }
    return clauses.join("; ");
}

/// What:
///  The entries of one file-loop allow list that record a file loop.
/// Why:
///  These are the only entries round three counts;
///  `index-item` entries are left unread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileLoopsOf({ entries }): readonly string[] {
///   return entries.filter((entry) => entry.startsWith(`${FILE_USES_ENTRY} `));
/// }
/// ```
pub fn file_loops_of(entries: &[String]) -> Vec<String> {
    // The prefix that names a file-loop entry.
    let prefix: String = format!("{FILE_USES_ENTRY} ");
    // The entries that begin with that prefix.
    let mut loops: Vec<String> = Vec::new();
    for entry in entries {
        if entry.starts_with(prefix.as_str()) {
            loops.push(entry.clone());
        }
    }
    return loops;
}

/// What:
///  The file-loop allow list of one standing package.
/// Why:
///  Round three asks each package for this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileRuleListOf(one): string { return one.fileRuleAllowList; }
/// ```
pub fn file_rule_list_of(one: &StandingLiftedPackage) -> PathBuf {
    return one.file_rule_allow_list.clone();
}

/// What:
///  The folder-rule allow list of one standing package.
/// Why:
///  Round nine asks each package for this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderRuleListOf(one): string { return one.folderRuleAllowList; }
/// ```
pub fn folder_rule_list_of(one: &StandingLiftedPackage) -> PathBuf {
    return one.folder_rule_allow_list.clone();
}
