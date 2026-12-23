//! What:
//!  The dependency tables a `Cargo.toml` header opens and the section name each header writes.
//! Why:
//!  Only the three dependency tables,
//!  their target forms and crate-owned and shared tables name dependencies.
//!  Other sections answer no dependency table at all.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-manifest-tables.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { dependencyTableOf, sectionOf, type DependencyTable } from './the-crate-split-rounds-left-manifest-tables.ts';
//! ```

/// Import serde traits for the captured dependency-table records.
/// What:
///  `Serialize` and `Deserialize` map the internally tagged `kind` record to JSON.
/// Why:
///  Captured TypeScript table records carry `kind`,
/// `path`,
/// `crate` and `shared`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DependencyTable = { kind: 'none' } | { kind: 'table'; path: string; shared: boolean } | { kind: 'crate'; path: string; crate: string; shared: boolean };
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// Import the manifest name readers.
/// What:
///  `names_of_path`,
/// `unquoted` and `SEGMENT_SEPARATOR` split and clean a header path.
/// Why:
///  A header under a target may hold quoted names with dots,
/// so splitting belongs to the name reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { namesOfPath, SEGMENT_SEPARATOR, unquoted } from './the-crate-split-rounds-left-manifest-names.ts';
/// ```
use crate::split_manifest_syntax_names::{
    SEGMENT_SEPARATOR,
    names_of_path,
    unquoted,
};

/// What:
///  The table a manifest line belongs to:
///  no dependency table,
///  one dependency table,
///  one crate's own table under a dependency table,
///  or the manifest's shared workspace table.
/// Why:
///  A dependency line is only read inside the table a header opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DependencyTable =
///   | { readonly kind: 'none' }
///   | { readonly kind: 'table'; readonly path: string; readonly shared: boolean }
///   | { readonly kind: 'crate'; readonly path: string; readonly crate: string; readonly shared: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum DependencyTable {
    /// No dependency table is open.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'none' }
    /// ```
    None,
    /// One dependency table holds entries on its following lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'table'; path: string; shared: boolean }
    /// ```
    Table {
        /// The table path as unquoted dot-separated names.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// path: string;
        /// ```
        path: String,
        /// Whether the table is the manifest's own `[workspace.dependencies]` table.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// shared: boolean;
        /// ```
        shared: bool,
    },
    /// One crate's own table stands under a dependency table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'crate'; path: string; crate: string; shared: boolean }
    /// ```
    Crate {
        /// The dependency table path this crate belongs to.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// path: string;
        /// ```
        path: String,
        /// The crate whose fields stand on the lines after the header.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// crate: string;
        /// ```
        #[serde(rename = "crate")]
        crate_name: String,
        /// Whether the crate table belongs to the shared workspace table.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// shared: boolean;
        /// ```
        shared: bool,
    },
}

/// How many names a target dependency table writes:
/// `target`,
/// the target and the table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMES_IN_A_TARGET_TABLE = 3;
/// ```
const NAMES_IN_A_TARGET_TABLE: usize = 3;

/// How many names the shared workspace dependency table writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMES_IN_A_WORKSPACE_TABLE = 2;
/// ```
const NAMES_IN_A_WORKSPACE_TABLE: usize = 2;

/// The three names that open a dependency table at the top level or under a target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEPENDENCY_TABLE_NAMES = new Set(['dependencies', 'dev-dependencies', 'build-dependencies']);
/// ```
const DEPENDENCY_TABLE_NAMES: [&str; 3] =
    ["dependencies", "dev-dependencies", "build-dependencies"];

/// What:
/// Whether one unquoted path name is a dependency table name.
/// Why:
/// Other table names,
/// such as `metadata` or `dependencies_extra`,
/// open no dependency table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDependencyTableName({ name }: { name: string }): boolean
/// ```
fn is_dependency_table_name(name: &str) -> bool {
    return DEPENDENCY_TABLE_NAMES.contains(&name);
}

/// What:
/// Whether a header's names open the manifest's own shared versions table.
/// Why:
/// Only `[workspace.dependencies]` and its subtables share packages across workspace members.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opensTheSharedTable({ names }: { names: readonly string[] }): boolean
/// ```
fn opens_the_shared_table(names: &[String]) -> bool {
    if names.len() < NAMES_IN_A_WORKSPACE_TABLE {
        return false;
    }
    let first: &str = match names.first() {
        Some(value) => value.as_str(),
        None => return false,
    };
    let second: &str = match names.get(1) {
        Some(value) => value.as_str(),
        None => return false,
    };
    return first == "workspace" && second == "dependencies";
}

/// What:
///  The dependency table one section header opens,
///  or nothing for any other header.
/// Why:
///  A key of another section,
///  such as `[package]` or `[lints.rust]`,
///  is no dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dependencyTableOf({ name }: { name: string }): { readonly table?: DependencyTable }
/// ```
pub fn dependency_table_of(name: &str) -> Option<DependencyTable> {
    // What: Each header name with its quotes removed.
    // Why: A quoted target name may contain dots, and the table path is rebuilt from the split names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = namesOfPath({ name }).map((one) => unquoted({ name: one }));
    // ```
    let names: Vec<String> = names_of_path(name)
        .into_iter()
        .map(|one| return unquoted(&one))
        .collect();
    let shared: bool = opens_the_shared_table(&names);
    let first: &str = match names.first() {
        Some(value) => value.as_str(),
        None => "",
    };
    let long_enough_for_a_target: bool = names.len() >= NAMES_IN_A_TARGET_TABLE;
    let third: &str = match names.get(2) {
        Some(value) => value.as_str(),
        None => "",
    };
    let under_a_target: bool =
        first == "target" && long_enough_for_a_target && is_dependency_table_name(third);
    let of_the_crates_own: bool = is_dependency_table_name(first);
    if !under_a_target && !of_the_crates_own && !shared {
        return None;
    }
    // How many leading names spell the table's own path.
    let table_names: usize = if shared {
        NAMES_IN_A_WORKSPACE_TABLE
    } else if under_a_target {
        NAMES_IN_A_TARGET_TABLE
    } else {
        1
    };
    // What: Join the leading names with the path separator character.
    // Why: A reader searches the manifest for the table path this reading answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = names.slice(0, tableNames).join(SEGMENT_SEPARATOR);
    // ```
    let path: String = names[..table_names].join(&SEGMENT_SEPARATOR.to_string());
    if names.len() == table_names {
        return Some(DependencyTable::Table {
            path,
            shared,
        });
    }
    let crate_name: &str = match names.get(table_names) {
        Some(value) => value.as_str(),
        None => "",
    };
    if crate_name.is_empty() {
        return None;
    }
    return Some(DependencyTable::Crate {
        path,
        crate_name: crate_name.to_string(),
        shared,
    });
}

/// The name between the brackets of one section header,
/// or nothing for any other line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sectionOf({ line }: { line: string }): { readonly name?: string }
/// ```
pub fn section_of(line: &str) -> Option<String> {
    let trimmed: &str = line.trim();
    if !trimmed.starts_with('[') {
        return None;
    }
    // What: `find` returns the byte offset of the first closing bracket after the opening one.
    // Why: `[[bin]]` therefore yields the name `[bin`, which opens no dependency table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const close = trimmed.indexOf(']', 1);
    // ```
    let close: Option<usize> = trimmed[1..].find(']');
    if let Some(relative) = close {
        let name: String = trimmed[1..1 + relative].to_string();
        return Some(name);
    }
    return None;
}
