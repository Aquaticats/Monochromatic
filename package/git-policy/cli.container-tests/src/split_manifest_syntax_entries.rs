//! What:
//!  The walked lines,
//!  line entries and package answers of a manifest dependency table.
//! Why:
//!  `dependencyLinesIn` and `dependencyOn` must agree on what one line writes,
//!  including dotted keys,
//!  quoted keys,
//!  comments and inline tables across lines.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-manifest-dependency-lines-the-dependency-entries.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { crateOfDependencyLine, dependencyOn, entriesWalked, packageOf } from './the-crate-split-rounds-left-manifest-dependency-lines-the-dependency-entries.ts';
//! ```

/// Import serde traits for the captured line records.
/// What:
///  `Serialize` and `Deserialize` derive the captured JSON record shapes.
/// Why:
///  The walked-line and written-line records cross the fixture boundary directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WalkedLine = { table: string; crate: string; line: string; fields: readonly ManifestField[]; spansLines: boolean };
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// Import the manifest name readers and field records.
/// What:
///  These helpers split a line key,
/// strip quotes and read inline table fields.
/// Why:
///  One line is read the same way whether it stands at the table level or inside a crate table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fieldsOfValue, isQuoted, type ManifestField, nameLengthOf, namesOfPath, unquoted } from './the-crate-split-rounds-left-manifest-names.ts';
/// ```
use crate::split_manifest_syntax_names::{
    ManifestField,
    PACKAGE_NAME_PREFIX,
    equals_outside_quotes,
    fields_of_value,
    is_quoted,
    name_length_of,
    names_of_path,
    unquoted,
};
/// Import the table and section readers.
/// What:
///  `dependency_table_of`,
/// `section_of` and `DependencyTable` tell where a line stands.
/// Why:
///  A key in `[package]` is no dependency,
/// and a crate header owns the lines below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type DependencyTable, dependencyTableOf, sectionOf } from './the-crate-split-rounds-left-manifest-tables.ts';
/// ```
use crate::split_manifest_syntax_tables::{
    DependencyTable,
    dependency_table_of,
    section_of,
};

/// One entry line's key,
/// dotted field and value text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenLine = { readonly key: string; readonly field?: string; readonly value: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WrittenLine {
    /// The first key name with quotes removed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// key: string;
    /// ```
    pub key: String,
    /// The second name of a dotted key,
    /// when present.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// field?: string;
    /// ```
    pub field: Option<String>,
    /// The value after `=`,
    /// trimmed but keeping its quotes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// value: string;
    /// ```
    pub value: String,
}

/// One walked line of a dependency table or of a crate's own table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WalkedLine = { readonly table: string; readonly crate: string; readonly line: string; readonly fields: readonly ManifestField[]; readonly spansLines: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkedLine {
    /// The table path the line stands in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// table: string;
    /// ```
    pub table: String,
    /// The crate key the line names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// crate: string;
    /// ```
    #[serde(rename = "crate")]
    pub crate_name: String,
    /// The line text without surrounding blanks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// line: string;
    /// ```
    pub line: String,
    /// The fields this line writes about the crate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fields: readonly ManifestField[];
    /// ```
    pub fields: Vec<ManifestField>,
    /// Whether this entry opens an inline table that does not close on this line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spansLines: boolean;
    /// ```
    pub spans_lines: bool,
}

/// What:
/// The entry line one manifest line writes,
/// if any.
/// Why:
/// Comments,
/// blank lines and malformed keys name no crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryLineOf({ line }: { line: string }): { readonly written?: WrittenLine }
/// ```
pub fn entry_line_of(line: &str) -> Option<WrittenLine> {
    let trimmed: &str = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    // What: `equals_outside_quotes` finds the first `=` outside quoted key text,
    //       and `?` returns `None` from this function when the `Option` is empty.
    // Why: An equals sign inside a quoted key belongs to the name,
    //       while a line with no equals writes no entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ends = keyEnd();
    // ```
    let end_at: usize = equals_outside_quotes(trimmed)?;
    if end_at < 1 {
        return None;
    }
    let key_text: &str = trimmed[..end_at].trim();
    let names: Vec<String> = names_of_path(key_text);
    let first_name: &str = match names.first() {
        Some(value) => value.as_str(),
        None => "",
    };
    let key: String = unquoted(first_name);
    if key.is_empty() {
        return None;
    }
    let bare: bool = !is_quoted(first_name);
    if bare && name_length_of(&key) != key.chars().count() {
        return None;
    }
    let field: Option<String> = if names.len() > 1 {
        let second: &str = match names.get(1) {
            Some(value) => value.as_str(),
            None => "",
        };
        Some(unquoted(second))
    } else {
        None
    };
    let value: String = trimmed[end_at + 1..].trim().to_string();
    return Some(WrittenLine {
        key,
        field,
        value,
    });
}

/// What:
/// The fields one line writes about the crate it names.
/// Why:
/// A crate table line writes its own key as a field,
/// a dotted table line writes its second name,
///       and a table-level line hands its value to the inline-table reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fieldsOfLine({ written, ownTable }: { written: WrittenLine; ownTable: boolean }): readonly ManifestField[]
/// ```
fn fields_of_line(
    written: &WrittenLine,
    own_table: bool,
) -> Vec<ManifestField> {
    if own_table {
        return vec![ManifestField {
            field: written.key.clone(),
            text: written.value.clone(),
        }];
    }
    let field_name: Option<&String> = written.field.as_ref();
    if let Some(field) = field_name {
        return vec![ManifestField {
            field: field.clone(),
            text: written.value.clone(),
        }];
    }
    return fields_of_value(&written.value);
}

/// What:
/// Whether a value opens an inline table it does not close on its line.
/// Why:
/// The fields of such an entry stand on later lines,
/// and the entry's own line cannot answer its package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opensATableItDoesNotClose({ value }: { value: string }): boolean
/// ```
fn opens_a_table_it_does_not_close(value: &str) -> bool {
    if !value.starts_with('{') {
        return false;
    }
    // What: The quote the walk is inside, or nothing outside one.
    // Why: A brace or a `#` inside a quoted text is no table marker or comment start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let quote = '';
    // ```
    let mut quote: Option<char> = None;
    // How many tables the value opened and did not close yet.
    let mut open: i32 = 0;
    for character in value.chars() {
        if let Some(open_quote) = quote {
            if character == open_quote {
                quote = None;
            }
            continue;
        }
        if character == '"' || character == '\'' {
            quote = Some(character);
            continue;
        }
        if character == '#' {
            break;
        }
        if character == '{' {
            open += 1;
        }
        if character == '}' {
            open -= 1;
        }
    }
    return open > 0;
}

/// What:
///  Visit every entry of the manifest's dependency tables or of its shared workspace table,
///  in file order.
/// Why:
///  The shared table is walked only for the packages of entries written `workspace = true`,
///  while the package's own dependency tables produce dependency entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entriesWalked({ lines, shared, visit }: { lines: readonly string[]; shared: boolean; visit: (entry: WalkedLine) => void }): void
/// ```
pub fn entries_walked<F>(
    lines: &[String],
    shared: bool,
    mut visit: F,
) where
    F: FnMut(WalkedLine),
{
    // The table the lines being read belong to.
    let mut opened: DependencyTable = DependencyTable::None;
    for line in lines {
        let section: Option<String> = section_of(line);
        // What: `if let Some(name) = section` handles a section header line.
        // Why: A header opens a new table for every line below it and may itself name a crate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (name !== undefined) { ... continue; }
        // ```
        if let Some(name) = section {
            let opened_table: Option<DependencyTable> = dependency_table_of(&name);
            opened = match opened_table {
                Some(found) => found,
                None => DependencyTable::None,
            };
            // What: `if let DependencyTable::Crate { .. } = &opened` reads a crate header.
            // Why: The header itself visits the crate when the shared flag matches.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (table.kind === 'crate' && table.shared === shared) visit({ ... });
            // ```
            if let DependencyTable::Crate {
                path,
                crate_name,
                shared: table_shared,
            } = &opened
                && *table_shared == shared
            {
                visit(WalkedLine {
                    table: path.clone(),
                    crate_name: crate_name.clone(),
                    line: line.trim().to_string(),
                    fields: Vec::new(),
                    spans_lines: false,
                });
            }
            continue;
        }
        let table: &DependencyTable = &opened;
        // What: `match` extracts the table's shared flag or skips a closed table.
        // Why: A line outside any open dependency table belongs to no entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (table.kind === 'none') continue;
        // if (table.shared !== shared) continue;
        // ```
        let table_shared: bool = match table {
            DependencyTable::None => continue,
            DependencyTable::Table {
                shared: value,
                ..
            } => *value,
            DependencyTable::Crate {
                shared: value,
                ..
            } => *value,
        };
        if table_shared != shared {
            continue;
        }
        let written: WrittenLine = match entry_line_of(line) {
            Some(value) => value,
            None => continue,
        };
        let line_text: String = line.trim().to_string();
        match table {
            DependencyTable::Table {
                path,
                ..
            } => {
                let fields: Vec<ManifestField> = fields_of_line(&written, false);
                let spans_lines: bool =
                    written.field.is_none() && opens_a_table_it_does_not_close(&written.value);
                visit(WalkedLine {
                    table: path.clone(),
                    crate_name: written.key.clone(),
                    line: line_text,
                    fields,
                    spans_lines,
                });
            }
            DependencyTable::Crate {
                path,
                crate_name,
                ..
            } => {
                let fields: Vec<ManifestField> = fields_of_line(&written, true);
                visit(WalkedLine {
                    table: path.clone(),
                    crate_name: crate_name.clone(),
                    line: line_text,
                    fields,
                    spans_lines: false,
                });
            }
            DependencyTable::None => {}
        }
    }
}

/// The package one walked entry names,
/// using its first `package` field when present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageOf({ entry }: { entry: WalkedLine }): string
/// ```
pub fn package_of(entry: &WalkedLine) -> String {
    for field in &entry.fields {
        if field.field == "package" {
            return unquoted(&field.text);
        }
    }
    return entry.crate_name.clone();
}

/// The crate name one manifest line is written under,
/// when the line writes an entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crateOfDependencyLine({ line }: { line: string }): { readonly crate?: string }
/// ```
pub fn crate_of_dependency_line(line: &str) -> Option<String> {
    let written: Option<WrittenLine> = entry_line_of(line);
    return match written {
        Some(entry) => Some(entry.key),
        None => None,
    };
}

/// What:
/// The crate whose own table one section header opens.
/// Why:
/// `dependencyOn` answers a header line by the crate that header owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crateOwnedByHeaderOf({ name }: { name: string }): { readonly crate?: string }
/// ```
fn crate_owned_by_header_of(name: &str) -> Option<String> {
    let table: Option<DependencyTable> = dependency_table_of(name);
    return match table {
        Some(DependencyTable::Crate {
            crate_name,
            ..
        }) => Some(crate_name),
        Some(DependencyTable::Table {
            ..
        }) => None,
        Some(DependencyTable::None) => None,
        None => None,
    };
}

/// The lifted library one manifest line depends on,
/// when it names that library's package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dependencyOn({ line, libraries }: { line: string; libraries: readonly string[] }): { readonly library?: string }
/// ```
pub fn dependency_on(
    line: &str,
    libraries: &[String],
) -> Option<String> {
    let section: Option<String> = section_of(line);
    // What: `match` chooses the header reader or the entry-line reader by whether the line is a header.
    // Why: A header has no `=`, and an entry line has no brackets around its key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crate = name === undefined ? crateOfDependencyLine({ line }).crate : crateOwnedByHeaderOf({ name }).crate;
    // ```
    let crate_name: String = match section {
        Some(name) => crate_owned_by_header_of(&name)?,
        None => crate_of_dependency_line(line)?,
    };
    for library in libraries {
        if format!("{PACKAGE_NAME_PREFIX}{library}") == crate_name {
            return Some(library.clone());
        }
    }
    return None;
}
