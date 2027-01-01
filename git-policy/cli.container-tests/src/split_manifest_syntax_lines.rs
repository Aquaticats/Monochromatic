//! What:
//!  The dependency entries of a manifest's own dependency tables.
//! Why:
//!  One reader must answer a crate's key,
//!  its package and its table for every line a library lift or the program manifest reading asks about.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-manifest-dependency-lines.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { dependencyLinesIn, type DependencyEntry } from './the-crate-split-rounds-left-manifest-dependency-lines.ts';
//! ```

/// Import the shared line splitter.
/// What:
///  `lines_of` splits text on `\n` the same way the TypeScript wrapper did.
/// Why:
///  Both manifest passes must read the same line records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { linesOf } from './the-crate-split-rounds-left-lines.ts';
/// ```
use crate::source_placement_text_lines::lines_of;
/// Import the walked-entry reader and package answer.
/// What:
///  `entries_walked` walks both the shared table and the package's own dependency tables.
/// Why:
///  The shared table supplies packages for `workspace = true` and emits no entry itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entriesWalked, packageOf } from './the-crate-split-rounds-left-manifest-dependency-lines-the-dependency-entries.ts';
/// ```
use crate::split_manifest_syntax_entries::{
    entries_walked,
    package_of,
};
/// Import the manifest field and quote helpers.
/// What:
///  `ManifestField`,
/// `unquoted` and the collected-entry field checks read entry fields.
/// Why:
///  The package rename and workspace flag come from the same inline-table field reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ManifestField, unquoted } from './the-crate-split-rounds-left-manifest-names.ts';
/// ```
use crate::split_manifest_syntax_names::{
    ManifestField,
    unquoted,
};
/// Import serde traits for the captured dependency entry records.
/// What:
///  `Serialize` and `Deserialize` map entry fields and omit a false `spansLines` flag.
/// Why:
///  Captured TypeScript entries omit `spansLines` when it is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DependencyEntry = { line: string; table: string; crate: string; package: string; spansLines?: true };
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import ordered collections for the shared map and first-entry positions.
/// What:
///  `BTreeMap` and `BTreeSet` keep lookup order and membership without hashing.
/// Why:
///  Entry output order is kept in a separate vector,
/// while these maps answer lookups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shared = new Map<string, string>();
/// const sharedSpanning = new Set<string>();
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// One dependency entry of a manifest:
/// its line,
/// table,
/// key,
/// package and span flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DependencyEntry = { readonly line: string; readonly table: string; readonly crate: string; readonly package: string; readonly spansLines?: true };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyEntry {
    /// The first line that wrote this crate in this table,
    /// trimmed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// line: string;
    /// ```
    pub line: String,
    /// The dependency table path the entry stands in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// table: string;
    /// ```
    pub table: String,
    /// The key the entry is written under.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// crate: string;
    /// ```
    #[serde(rename = "crate")]
    pub crate_name: String,
    /// The package the entry depends on,
    /// after inline,
    /// dotted and workspace lookup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// package: string;
    /// ```
    pub package: String,
    /// Whether the entry or its shared entry opens an inline table across lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spansLines?: true;
    /// ```
    #[serde(default, skip_serializing_if = "flag_is_false")]
    pub spans_lines: bool,
}

/// What:
/// Whether a serialized span flag is false.
/// Why:
/// The TypeScript record omits the property when it is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// flag === false;
/// ```
fn flag_is_false(flag: &bool) -> bool {
    return !*flag;
}

/// One entry collected across every line that writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CollectedEntry = { line: string; table: string; crate: string; package?: string; workspace: boolean; spansLines: boolean };
/// ```
/// What:
/// `#[derive(Clone)]` gives a copy of an already collected entry.
/// Why:
/// A later line folds into the held entry while keeping its earlier fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = found.get(key) ?? { ... };
/// ```
#[derive(Clone)]
struct CollectedEntry {
    /// The first line that wrote this entry.
    line: String,
    /// The table this entry stands in.
    table: String,
    /// The crate key of this entry.
    crate_name: String,
    /// The first package renaming found,
    /// when any line wrote one.
    package: Option<String>,
    /// Whether any line hands this entry to the shared table.
    workspace: bool,
    /// Whether any line opens an inline table across lines.
    spans_lines: bool,
}

/// What:
/// Fold the fields of one more line into a held entry.
/// Why:
/// A crate written by several lines keeps the first package rename and gains a workspace flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withFields({ held, fields }) { ... return { ...held, package, workspace }; }
/// ```
fn with_fields(
    mut held: CollectedEntry,
    fields: &[ManifestField],
) -> CollectedEntry {
    if held.package.is_none() {
        for field in fields {
            if field.field == "package" {
                held.package = Some(unquoted(&field.text));
                break;
            }
        }
    }
    for field in fields {
        if field.field == "workspace" && unquoted(&field.text) == "true" {
            held.workspace = true;
        }
    }
    return held;
}

/// Every dependency entry the manifest's own dependency tables name,
/// in first-written order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dependencyLinesIn({ text }: { text: string }): readonly DependencyEntry[]
/// ```
pub fn dependency_lines_in(text: &str) -> Vec<DependencyEntry> {
    // The manifest's lines, which both walks read.
    let lines: Vec<String> = lines_of(text);
    // The package each shared-table key names.
    let mut shared: BTreeMap<String, String> = BTreeMap::new();
    // The shared-table keys whose entry opens an inline table across lines.
    let mut shared_spanning: BTreeSet<String> = BTreeSet::new();
    entries_walked(&lines, true, |entry| {
        if entry.spans_lines {
            let _ = shared_spanning.insert(entry.crate_name.clone());
        }
        if !shared.contains_key(&entry.crate_name) {
            let package: String = package_of(&entry);
            let _ = shared.insert(entry.crate_name.clone(), package);
        }
    });
    // The entries found in file order.
    let mut found: Vec<CollectedEntry> = Vec::new();
    // Where each table-and-crate entry stands in `found`.
    let mut positions: BTreeMap<String, usize> = BTreeMap::new();
    entries_walked(&lines, false, |entry| {
        // What: The map key separates table and crate the way the TypeScript reader did.
        // Why: Two tables may name the same crate and stay two entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = `${entry.table}\u0000${entry.crate}`;
        // ```
        let key: String = format!("{}\u{0000}{}", entry.table, entry.crate_name);
        let held: CollectedEntry = match positions.get(&key) {
            Some(index) => found[*index].clone(),
            None => CollectedEntry {
                line: entry.line.clone(),
                table: entry.table.clone(),
                crate_name: entry.crate_name.clone(),
                package: None,
                workspace: false,
                spans_lines: false,
            },
        };
        let spanning: CollectedEntry = CollectedEntry {
            spans_lines: held.spans_lines || entry.spans_lines,
            ..held
        };
        let updated: CollectedEntry = with_fields(spanning, &entry.fields);
        match positions.get(&key) {
            Some(index) => found[*index] = updated,
            None => {
                let index: usize = found.len();
                found.push(updated);
                let _ = positions.insert(key, index);
            }
        }
    });
    // What: Turn every held entry into the answered record.
    // Why: The package falls back to the shared entry for `workspace = true`,
    //       and a spanning shared entry marks its user as spanning too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...found.values()].map(...);
    // ```
    let mut entries: Vec<DependencyEntry> = Vec::new();
    for one in found {
        let CollectedEntry {
            line,
            table,
            crate_name,
            package,
            workspace,
            spans_lines,
        } = one;
        let answered_package: String = match package {
            Some(value) => value,
            None => {
                if workspace {
                    match shared.get(&crate_name) {
                        Some(value) => value.clone(),
                        None => crate_name.clone(),
                    }
                } else {
                    crate_name.clone()
                }
            }
        };
        let spans: bool = spans_lines || (workspace && shared_spanning.contains(&crate_name));
        entries.push(DependencyEntry {
            line,
            table,
            crate_name,
            package: answered_package,
            spans_lines: spans,
        });
    }
    return entries;
}
