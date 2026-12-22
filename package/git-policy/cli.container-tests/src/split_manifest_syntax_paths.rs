//! What:
//!  The package name a manifest declares and the path and version facts of one dependency entry.
//! Why:
//!  A lifted package's stand-alone check asks whether its manifest names another library with a path
//!  dependency pinned to one exact version,
//!  and the program's forbidden-package check reads its own declared package name.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-path-dependencies-in-a-manifest.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { packageNameOf, pathDependencyOf, type PathDependency } from './the-crate-split-rounds-left-path-dependencies-in-a-manifest.ts';
//! ```

/// Import the shared line splitter.
/// What:
///  `lines_of` splits a manifest on `\n` without changing line text.
/// Why:
///  The package-name loop and entry block readers walk the same lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { linesOf } from './the-crate-split-rounds-left-lines.ts';
/// ```
use crate::source_placement_text_lines::lines_of;
/// Import the dependency entry reader and its record.
/// What:
///  `dependency_lines_in` and `DependencyEntry` find the entry this reader inspects.
/// Why:
///  Crate-owned tables,
/// dotted keys and quoted keys already fold into dependency entries there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type DependencyEntry, dependencyLinesIn } from './the-crate-split-rounds-left-manifest-dependency-lines.ts';
/// ```
use crate::split_manifest_syntax_lines::{
    DependencyEntry,
    dependency_lines_in,
};
/// Import the manifest field and quote helpers.
/// What:
///  `ManifestField`,
/// `fields_of_value` and `unquoted` read inline and dotted fields.
/// Why:
///  This reader uses the same grammar as the dependency line reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fieldsOfValue, type ManifestField, unquoted } from './the-crate-split-rounds-left-manifest-names.ts';
/// ```
use crate::split_manifest_syntax_names::{
    ManifestField,
    fields_of_value,
    unquoted,
};
/// Import the section header reader.
/// What:
///  `section_of` tells whether an entry line is a crate-owned table header.
/// Why:
/// A header owns the lines below it while an inline entry owns only its own block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sectionOf } from './the-crate-split-rounds-left-manifest-tables.ts';
/// ```
use crate::split_manifest_syntax_tables::section_of;
/// Import serde traits for the captured path dependency record.
/// What:
///  `Serialize` and `Deserialize` map the three boolean facts to JSON.
/// Why:
///  Captured TypeScript records use `named`,
/// `path` and `pinned`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathDependency = { readonly named: boolean; readonly path: boolean; readonly pinned: boolean };
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///  Whether a manifest names a crate in a dependency table,
///  whether that entry writes a `path`,
///  and whether its version is pinned with `=`.
/// Why:
///  A lifted package must use a path dependency with an exact version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathDependency = { readonly named: boolean; readonly path: boolean; readonly pinned: boolean };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathDependency {
    /// Whether a dependency table names the crate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// named: boolean;
    /// ```
    pub named: bool,
    /// Whether the entry writes a `path` field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path: boolean;
    /// ```
    pub path: bool,
    /// Whether the entry's version text starts with `=`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pinned: boolean;
    /// ```
    pub pinned: bool,
}

/// The package name a manifest declares in its own `[package]` table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageNameOf({ text }: { text: string }): { readonly name?: string }
/// ```
pub fn package_name_of(text: &str) -> Option<String> {
    // Whether the line being read stands in the manifest's own `[package]` table.
    let mut in_the_package: bool = false;
    for line in lines_of(text) {
        let section: Option<String> = section_of(&line);
        // What: `if let Some(name) = section` handles a section header line.
        // Why: Another header closes `[package]`, so its keys are no package name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (section.name !== undefined) { table.inThePackage = section.name === 'package'; continue; }
        // ```
        if let Some(name) = section {
            in_the_package = name == "package";
            continue;
        }
        if !in_the_package {
            continue;
        }
        let equals: Option<usize> = line.find('=');
        let equals_at: usize = match equals {
            Some(value) => value,
            None => continue,
        };
        let key: &str = line[..equals_at].trim();
        if key != "name" {
            continue;
        }
        return Some(unquoted(&line[equals_at + 1..]));
    }
    return None;
}

/// What:
///  One crate's entry in one manifest's dependency tables,
///  read for whether it is named,
///  writes a path and pins its version.
/// Why:
///  The lift check asks these three facts through the same grammar the dependency-line reader owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathDependencyOf({ text, crate }: { readonly text: string; readonly crate: string }): PathDependency
/// ```
pub fn path_dependency_of(
    text: &str,
    crate_name: &str,
) -> PathDependency {
    let entries: Vec<DependencyEntry> = dependency_lines_in(text);
    // What: `find` locates the first entry whose package or key matches the asked crate.
    // Why: A crate may be renamed by `package`, and the caller names the package it expects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = entries.find((one) => one.package === crate || one.crate === crate);
    // ```
    let matching: Option<&DependencyEntry> = entries
        .iter()
        .find(|one| return one.package == crate_name || one.crate_name == crate_name);
    let entry: &DependencyEntry = match matching {
        Some(value) => value,
        None => {
            return PathDependency {
                named: false,
                path: false,
                pinned: false,
            };
        }
    };
    let lines: Vec<String> = lines_of(text);
    // What: `position` finds the first line equal to the entry's trimmed line.
    // Why: The dependency entry stores trimmed lines, so an indented line can be absent
    //       and then the block begins at the first line of the manifest, as the TypeScript reader did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = lines.indexOf(entry.line);
    // ```
    let at: isize = match lines.iter().position(|line| return line == &entry.line) {
        Some(index) => index as isize,
        None => -1,
    };
    let header: bool = section_of(&entry.line).is_some();
    // The lines of the entry's own block.
    let mut block: Vec<String> = Vec::new();
    // What: The first line of the block, clamped at the start of the file.
    // Why: A missing line index answers -1, which the TypeScript reader clamped to zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const begin = Math.max(at, 0);
    // ```
    let begin: usize = if at < 0 {
        0
    } else {
        // What: `at as usize` converts the non-negative index after the guard.
        // Why: A vector index is unsigned, unlike `isize`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // at;
        // ```
        at as usize
    };
    for index in begin..lines.len() {
        let line: String = match lines.get(index) {
            Some(value) => value.clone(),
            None => String::new(),
        };
        let opened: Option<String> = section_of(&line);
        if (index as isize) > at && header && opened.is_some() {
            break;
        }
        block.push(line);
        if header {
            continue;
        }
        // What: Count braces in the whole block text on every line.
        // Why: An inline table may spread over lines until its braces balance.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const written = block.join('\n');
        // ```
        let written: String = block.join("\n");
        let mut opened_braces: usize = 0;
        let mut closed_braces: usize = 0;
        for character in written.chars() {
            if character == '{' {
                opened_braces += 1;
            }
            if character == '}' {
                closed_braces += 1;
            }
        }
        if opened_braces <= closed_braces {
            break;
        }
    }
    // The fields the entry block writes.
    let mut fields: Vec<ManifestField> = Vec::new();
    for line in &block {
        // What: `find` returns the first equals sign in the line.
        // Why: A line with no equals sign writes no field of the entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const equals = line.indexOf('=');
        // ```
        let equals: Option<usize> = line.find('=');
        let equals_at: usize = match equals {
            Some(value) => value,
            None => continue,
        };
        let key: &str = line[..equals_at].trim();
        let value_text: &str = line[equals_at + 1..].trim();
        if value_text.starts_with('{') {
            let found: Vec<ManifestField> = fields_of_value(value_text);
            fields.extend(found);
            continue;
        }
        if key.is_empty() {
            continue;
        }
        let cleaned: String = unquoted(key);
        let name: String = match cleaned.rsplit('.').next() {
            Some(part) => part.to_string(),
            None => String::new(),
        };
        fields.push(ManifestField {
            field: name,
            text: value_text.to_string(),
        });
    }
    let writes_path: bool = fields.iter().any(|field| return field.field == "path");
    let writes_pinned_version: bool = fields.iter().any(|field| {
        return field.field == "version" && unquoted(&field.text).starts_with('=');
    });
    return PathDependency {
        named: true,
        path: writes_path,
        pinned: writes_pinned_version,
    };
}
