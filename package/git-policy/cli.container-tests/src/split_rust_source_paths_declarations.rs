//! What:
//!  The files one Rust source text declares in other files,
//!  from its `#[path]` attributes and an index file's `mod` lines.
//! Why:
//!  A `#[path]` line makes the named file a module of the declaring file,
//!  and an index file's `mod` line declares a file of its own folder.
//!  The line scanners are shared with the existing placement reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-subjects-of-sidecars.ts
//! ```

/// Import the source walk record and index file names.
use crate::split_rust_source_paths_sources::{
    CrateSources,
    INDEX_FILE_NAMES,
    base_name_of,
};
/// Import the shared line and word scanners.
use crate::source_placement_text_lines::{
    lines_of,
    words_of,
};
/// Import ordered maps for files and their declarations.
use std::collections::BTreeMap;

/// What:
///  The attribute text a subject names its sidecar with.
/// Why:
///  The attribute scanner looks for this prefix on each line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_ATTRIBUTE = '#[path';
/// ```
const PATH_ATTRIBUTE: &str = "#[path";

/// What:
///  One module a file declares in another file,
///  its file name and optional module name.
/// Why:
///  A `mod` line below the attribute can spell a different module word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeclaredModule = { name: string; module?: string };
/// ```
struct DeclaredModule {
    /// The file name the `#[path]` line names.
    name: String,
    /// The module word the `mod` line below it spells,
    /// when there is one.
    module: Option<String>,
}

/// What:
///  One file a tree declares in another file.
/// Why:
///  A reading that asks whether a file stands keeps even a declaration whose file is absent,
///  and a sidecar subject reading distinguishes a path declaration from an index file's `mod` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeclaredFile = { name: string; module?: string; ofIndexFile: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeclaredFile {
    /// What:
    ///  The declared file's name,
    ///  ending in `.rs`.
    /// Why:
    ///  A declaration is looked up by this name in the declaring file's folder.
    pub name: String,
    /// What:
    ///  The module name its `mod` line spells,
    ///  absent when none does.
    /// Why:
    ///  A `super::` path in the declared file names this module word.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
    /// What:
    ///  Whether an index file's `mod` line declared the file.
    /// Why:
    ///  An index `mod` line records only sidecars,
    ///  while a `#[path]` line records every file.
    pub of_index_file: bool,
}

/// What:
///  The last path segment each `#[path = "..."]` attribute on one line names.
/// Why:
///  A `#[path]` is written relative to the module's own folder,
///  and the declared file is found in that folder by its last segment.
///  A comment line is skipped because the plan and docs quote the attribute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathNamesIn({ line, names });
/// ```
fn path_names_in(line: &str) -> Vec<String> {
    // What: the names found so far, in written order.
    let mut names: Vec<String> = Vec::new();
    if line.trim_start().starts_with("//") {
        return names;
    }
    // What: where the search for another attribute begins.
    let mut search_from: usize = 0;
    loop {
        // What: where the next attribute prefix begins, when one does.
        let at: usize = match line[search_from..].find(PATH_ATTRIBUTE) {
            Some(offset) => search_from + offset,
            None => break,
        };
        // What: the rest of the line after the attribute name.
        let after: &str = &line[at + PATH_ATTRIBUTE.len()..];
        search_from = at + PATH_ATTRIBUTE.len();
        // What: where the value's equals sign stands after the attribute.
        let equals: Option<usize> = after.find('=');
        let equals_at: usize = match equals {
            Some(found) => found,
            None => continue,
        };
        // What: the value text with leading spaces removed.
        let written: &str = after[equals_at + 1..].trim_start();
        if !written.starts_with('"') {
            continue;
        }
        // What: where the value's closing quote stands after its opening one.
        let Some(offset) = written[1..].find('"') else {
            continue;
        };
        let close_at: usize = offset + 1;
        // What: the path the attribute names.
        let named: &str = &written[1..close_at];
        // What: its last segment, because the path is relative to the folder.
        let last: String = match named.rfind('/') {
            Some(index) => named[index + 1..].to_string(),
            None => named.to_string(),
        };
        names.push(last);
    }
    return names;
}

/// What:
///  The module name one line declares when the line is a `mod` declaration.
/// Why:
///  A `#[path]` line and the item below it are one declaration,
///  and only a `mod` item gives the module its own word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moduleNameIn({ line });
/// ```
fn module_name_in(line: &str) -> Option<String> {
    if !line.ends_with(';') {
        return None;
    }
    // What: the Rust name words the line spells.
    let words: Vec<String> = words_of(line);
    if words.len() < 2 || words[words.len() - 2] != "mod" {
        return None;
    }
    return words.last().cloned();
}

/// What:
///  The modules one text declares through its `#[path]` lines.
/// Why:
///  Each attribute names a file,
///  and the first non-attribute item below it either names its module or leaves the file's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declaredModulesInText({ text });
/// ```
fn declared_modules_in_text(text: &str) -> Vec<DeclaredModule> {
    // What: the declarations found so far, in text order.
    let mut declared: Vec<DeclaredModule> = Vec::new();
    // What: the file name the last `#[path]` line named, empty between pairs.
    let mut pending: String = String::new();
    for line in lines_of(text) {
        // What: the names this line's `#[path]` attributes declare.
        let names: Vec<String> = path_names_in(line.as_str());
        if !names.is_empty() {
            pending = names.last().cloned().unwrap_or_default();
            continue;
        }
        if pending.is_empty() {
            continue;
        }
        // What: the line without its indentation.
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("//") || trimmed.starts_with("#[") {
            continue;
        }
        // What: the module word this line gives the pending file, if any.
        let module: Option<String> = module_name_in(trimmed);
        declared.push(DeclaredModule {
            name: pending.clone(),
            module,
        });
        pending.clear();
    }
    return declared;
}

/// What:
///  The module names an index file's `mod` lines declare beside it.
/// Why:
///  Only an index file's `mod` line names a file of its own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// modulesDeclaredIn({ text });
/// ```
fn modules_declared_in(text: &str) -> Vec<String> {
    // What: the names found so far.
    let mut names: Vec<String> = Vec::new();
    for line in lines_of(text) {
        // What: the line without its indentation.
        let trimmed: &str = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        if let Some(name) = module_name_in(trimmed) {
            names.push(name);
        }
    }
    return names;
}

/// What:
///  Every file a tree's sources declare in another file,
///  by declaring file.
/// Why:
///  The names are read whether or not the declared file stands,
///  so a reading can ask for a file a lift lost.
///  The map is ordered by declaring file path,
///  while each file's list stays in the order the file reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declaredFilesOf({ sources });
/// ```
pub fn declared_files_of(sources: &CrateSources) -> BTreeMap<String, Vec<DeclaredFile>> {
    // What: each declaring file's declared files, in text order.
    let mut declarations: BTreeMap<String, Vec<DeclaredFile>> = BTreeMap::new();
    for file in &sources.sources {
        // What: this file's whole text, empty when the walk holds none.
        let text: &str = sources
            .texts
            .get(file)
            .map(String::as_str)
            .unwrap_or("");
        // What: the files this one declares through `#[path]` lines.
        let mut held: Vec<DeclaredFile> = Vec::new();
        for declared in declared_modules_in_text(text) {
            held.push(DeclaredFile {
                name: declared.name,
                module: declared.module,
                of_index_file: false,
            });
        }
        // What: the file's own name, tested against the index file names.
        let own_name: &str = base_name_of(file.as_str());
        if INDEX_FILE_NAMES.contains(&own_name) {
            for name in modules_declared_in(text) {
                held.push(DeclaredFile {
                    name: format!("{name}.rs"),
                    module: Some(name),
                    of_index_file: true,
                });
            }
        }
        if !held.is_empty() {
            let _ = declarations.insert(file.clone(), held);
        }
    }
    return declarations;
}
