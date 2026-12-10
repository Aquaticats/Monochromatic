//! What:
//!  The registry of shipped checks keeps naming its dependent-version check from its own import,
//!  wherever the registry stands,
//!  and the folder the check stands in never becomes the registry's own folder again.
//! Why:
//!  The registry and the check stood in `policy` together until the layout plan's step 7 split the folder,
//!  which is one half of the folder cycle the step-5 round found and left to this split
//!  (`doc/planning/cli-git-source-layout-rules-on-with-a-shrinking-allow-list.md`,
//!  and the step-7 page beside it).
//!  The other half is `checking_version_bumps_in_a_commit` naming the folder the corrected files moved into.
//!  A landing round rewrites every path of the split,
//!  so a control that typed the old path would stop following the registry the day it moves:
//!  this one reads the registry's own `use crate::` line and resolves it through the module tree.
//!  The pair makes a loop only while both directions of the use stand,
//!  and a line of the source guard's ledger beside this folder tolerates one,
//!  read here rather than copied,
//!  so one move of the ledger cannot leave the two readings apart.
//!  The move of 2026-12-07 leaves no such line:
//!  the two folders use each other one way only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const imports = crateImports(readFileSync(join(registryFolder, 'the_list_of_shipped_checks.rs'), 'utf8'));
//! const [path, names] = imports.find(([, names]) => names.includes('check_dependent_version'))!;
//! expect(readFileSync(fileOfModule(root, path)!, 'utf8')).toContain('pub fn check_dependent_version');
//! expect(ledgerEntries()).toContain(`registry-loop ${checkFolder} ${registryFolder}`);
//! ```

/// The source guard's ledger of the states this tree still holds,
/// read through that module's one reading.
use crate::checking_the_source_tree_against_the_rules::the_policy_folder_stands_no_more_tests::ledger_entries;
/// The file-system calls and the two path types this control reads a folder and a module path with.
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
///  `fn file_of_module(root: &Path, path: &str) -> Option<PathBuf>` is the source file a module path names under
///  `root`,
///  or `None` when no file of that module stands there.
/// Why:
///  A module is a file (`x.rs`) or a folder's index (`x/mod.rs`),
///  and the caller needs the folder each one stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileOfModule(root: string, path: string): string | undefined {
///   const file = join(root, path.replaceAll('::', '/') + '.rs');
///   if (existsSync(file)) return file;
///   const index = join(root, path.replaceAll('::', '/'), 'mod.rs');
///   return existsSync(index) ? index : undefined;
/// }
/// ```
fn file_of_module(
    root: &Path,
    path: &str,
) -> Option<PathBuf> {
    let folders: String = path.replace("::", "/");
    let file: PathBuf = root.join(format!("{folders}.rs"));
    if file.is_file() {
        return Some(file);
    }
    let index: PathBuf = root.join(folders).join("mod.rs");
    if index.is_file() {
        return Some(index);
    }
    return None;
}

/// What:
///  `fn crate_imports(text: &str) -> Vec<(String, Vec<String>)>` is every `use crate::…` line of one file as the
///  module path it names and the names it brings in.
/// Why:
///  The registry's reach is written in its own imports,
///  and a guard that typed `crate::running_every_check_in_order::checking_version_bumps_in_a_commit::policy_dependent_version` would stop following the registry
///  the day that line is written another way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crateImports(text: string): [string, string[]][] {
///   return [...text.matchAll(/use crate::([^;]+);/g)].map((found) => {
///     const body = found[1].replace(/\s+/g, '');
///     const braced = body.split('::{');
///     if (braced.length === 2) return [braced[0], braced[1].replace('}', '').split(',').filter(Boolean)];
///     return [body, [body.split('::').at(-1)!]];
///   });
/// }
/// ```
fn crate_imports(text: &str) -> Vec<(String, Vec<String>)> {
    let mut imports: Vec<(String, Vec<String>)> = Vec::<(String, Vec<String>)>::new();
    let mut rest: &str = text;
    while let Some(start) = rest.find("use crate::") {
        let after: &str = &rest[start + "use crate::".len()..];
        let Some(end) = after.find(';') else {
            break;
        };
        // What: the one import's body with every space and line break taken out, so one shape is read whether the
        //       line wraps or not.
        // Why:  Rust allows a braced list over any number of lines, and the registry wraps two of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const body = after.slice(0, end).replace(/\s+/g, '');
        // ```
        let body: String = after[..end]
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join("");
        // What: the module path and, after `::{`, the names in the braces.
        // Why:  the path is what the caller resolves to a file, and the names are what it asks that file to publish.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const braced = body.split('::{'); const path = braced[0];
        // const names = braced.length === 2 ? braced[1].replace('}', '').split(',') : [path.split('::').at(-1)!];
        // ```
        let braced: Vec<&str> = body.split("::{").collect::<Vec<&str>>();
        let path: String = String::from(braced[0]);
        let names: Vec<String> = if braced.len() == 2 {
            braced[1]
                .trim_end_matches('}')
                .split(',')
                .filter(|name| return !name.is_empty())
                .map(String::from)
                .collect()
        } else {
            let last: &str = path.rsplit("::").next().unwrap_or(path.as_str());
            vec![String::from(last)]
        };
        imports.push((path, names));
        rest = &after[end..];
    }
    return imports;
}

/// What:
///  `fn folders_using_each_other(folder: &Path, root: &Path, other: &Path) -> Vec<String>` is one line for each file
///  of `folder` that writes a `crate::` path reaching `other`.
///  The siblings a reader might expect are `&str` and `String`:
///  the borrowed slice is the file's own text,
///  and the owned `String` is the line this answer keeps.
/// Why:
///  A loop is two directions,
///  and this reads one of them from the files that make it,
///  so the guard names the line a reader has to change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldersUsingEachOther(folder: string, root: string, other: string): string[] {
///   const found: string[] = [];
///   for (const name of readdirSync(folder).filter((n) => n.endsWith('.rs'))) {
///     for (const named of cratePathsIn(readFileSync(join(folder, name), 'utf8'))) {
///       const file = fileOfModule(root, named);
///       if (file && dirname(file) === other) found.push(`${name} names crate::${named}`);
///     }
///   }
///   return found;
/// }
/// ```
fn folders_using_each_other(
    folder: &Path,
    root: &Path,
    other: &Path,
) -> Vec<String> {
    let mut found: Vec<String> = Vec::<String>::new();
    let Ok(listing) = fs::read_dir(folder) else {
        return found;
    };
    for entry in listing {
        // What: one file of the folder, or the error the file system answered with.
        // Why:  one entry the file system refused is no reason to stop the whole reading.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = listing[i];
        // ```
        let Ok(readable) = entry else {
            continue;
        };
        let name: String = readable.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".rs") {
            continue;
        }
        // What: the file's own text, or the reason it could not be read.
        // Why:  one unreadable file is skipped with the reading of the rest intact,
        //       and the anchor below has already shown the tree is the one meant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readFileSync(entry.path(), 'utf8');
        // ```
        let Ok(text) = fs::read_to_string(readable.path()) else {
            continue;
        };
        for named in crate_paths_in(text.as_str()) {
            let Some(target) = file_of_module(root, named.as_str()) else {
                continue;
            };
            let Some(parent) = target.parent() else {
                continue;
            };
            if parent == other {
                found.push(format!("{name} names crate::{named}"));
            }
        }
    }
    return found;
}

/// What:
///  `fn crate_paths_in(text: &str) -> Vec<String>` is every `crate::…` module path one file's code writes,
///  at most two segments of it,
///  and never a path a comment writes.
/// Why:
///  Two segments are what names a module (`running_every_check_in_order::checking_version_bumps_in_a_commit::policy_dependent_version`),
///  and a line whose first characters are `//` is no code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cratePathsIn = (text: string): string[] => text.split('\n')
///   .filter((line) => !line.trimStart().startsWith('//'))
///   .flatMap((line) => [...line.matchAll(/crate::([a-z0-9_]+(?:::[a-z0-9_]+)?)/g)].map((m) => m[1]));
/// ```
fn crate_paths_in(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::<String>::new();
    for line in text.lines() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        let mut rest: &str = line;
        while let Some(start) = rest.find("crate::") {
            let after: &str = &rest[start + "crate::".len()..];
            let mut segments: Vec<&str> = Vec::<&str>::new();
            for segment in after.split("::") {
                let name: &str = segment
                    .split(|character: char| {
                        return !(character.is_ascii_lowercase()
                            || character.is_ascii_digit()
                            || character == '_');
                    })
                    .next()
                    .unwrap_or("");
                if name.is_empty() {
                    break;
                }
                segments.push(name);
                if segments.len() == 2 {
                    break;
                }
            }
            if !segments.is_empty() {
                found.push(segments.join("::"));
            }
            rest = after;
        }
    }
    return found;
}

/// The registry of shipped checks names its dependent-version check from its own import,
/// and a loop between the two folders is a finding no ledger line of today tolerates.
#[test]
fn the_shipped_checks_registry_names_its_check_from_wherever_the_registry_stands() {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let registry: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .parent()
        .expect("this test file stands in the folder of the registry it reads")
        .to_path_buf();
    let text: String = std::fs::read_to_string(registry.join("the_list_of_shipped_checks.rs"))
        .expect("the registry stands beside this control");
    let imports: Vec<(String, Vec<String>)> = crate_imports(text.as_str());
    assert!(
        !imports.is_empty(),
        "the registry writes no `use crate::` line, so this control is not reading the registry"
    );
    let named: Option<&(String, Vec<String>)> = imports.iter().find(|(_path, names)| {
        return names
            .iter()
            .any(|name| return name == "check_dependent_version");
    });
    let Some((path, names)) = named else {
        panic!(
            "the shipped checks' registry names no `check_dependent_version`, so the dependent-version check is registered by nothing and its policy id would answer with a check that is not there"
        );
    };
    assert!(
        names.iter().any(|name| return name == "DependentCheck"),
        "the registry names `check_dependent_version` without the record it takes, so the import and the call it makes have parted"
    );
    let file: PathBuf = file_of_module(root.as_path(), path.as_str()).unwrap_or_else(|| {
        panic!(
            "the registry names `crate::{path}`, and no file of that module stands under {}",
            root.display()
        )
    });
    let published: String =
        std::fs::read_to_string(file.as_path()).expect("the check's own file is readable");
    assert!(
        published.contains("pub fn check_dependent_version"),
        "{} declares no `pub fn check_dependent_version`, so the registry names a module that publishes no such check",
        file.display()
    );
    // What: the folder the check's module stands in, which is the other end of the use the registry makes.
    // Why:  the registry and the check stood in one folder until step 7 split it,
    //       and a check that returns to the registry's own folder closes the cycle with `checking_version_bumps_in_a_commit` again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checkFolder = dirname(file); const registryFolder = dirname(registry.join('policy_checks.rs'));
    // ```
    let check_folder: PathBuf = file
        .parent()
        .expect("a module file stands in a folder")
        .to_path_buf();
    let one_way: Vec<String> =
        folders_using_each_other(check_folder.as_path(), root.as_path(), registry.as_path());
    let other_way: Vec<String> =
        folders_using_each_other(registry.as_path(), root.as_path(), check_folder.as_path());
    if one_way.is_empty() || other_way.is_empty() {
        return;
    }
    // What: the two folders as the ledger spells them, which is a path from the crate folder.
    // Why:  the ledger's own spelling is what the guard beside it reads back to keep the line alive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relative = (folder: string): string => 'src/' + relativeTo(root, folder);
    // ```
    let first: String = format!(
        "src/{}",
        check_folder
            .strip_prefix(root.as_path())
            .unwrap_or(check_folder.as_path())
            .display()
    );
    let second: String = format!(
        "src/{}",
        registry
            .strip_prefix(root.as_path())
            .unwrap_or(registry.as_path())
            .display()
    );
    let entries: Vec<String> = ledger_entries();
    let excused: bool = entries.iter().any(|entry| {
        return *entry == format!("registry-loop {first} {second}")
            || *entry == format!("registry-loop {second} {first}");
    });
    assert!(
        excused,
        "{} and {} use each other, so the registry of shipped checks and the check it names close the folder loop the step-5 round left to this split, and {} holds no line for it: {:?} and {:?}",
        first,
        second,
        "src/source_guard/the_policy_folder_stands_no_more.txt",
        one_way.first(),
        other_way.first()
    );
}

/// A planted registry text naming a check its module does not publish is read as that,
/// so the control above is able to fail on the naming half.
#[test]
fn a_planted_registry_text_is_read_for_the_names_it_brings_in() {
    let planted: &str = "use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::policy_dependent_version::{\n    DependentCheck,\n    check_dependent_version,\n};\n";
    let imports: Vec<(String, Vec<String>)> = crate_imports(planted);
    assert_eq!(imports.len(), 1);
    assert_eq!(
        imports[0].0,
        "running_every_check_in_order::checking_version_bumps_in_a_commit::policy_dependent_version"
    );
    assert!(
        imports[0]
            .1
            .iter()
            .any(|name| return name == "check_dependent_version"),
        "{:?}",
        imports[0].1
    );
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    assert!(
        file_of_module(
            root.as_path(),
            "running_every_check_in_order::checking_version_bumps_in_a_commit::policy_dependent_version_absent"
        )
        .is_none(),
        "a module path no file answers is not resolved to a file"
    );
}
