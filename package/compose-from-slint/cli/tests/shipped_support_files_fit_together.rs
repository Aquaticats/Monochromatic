//! What:
//! tests over the Kotlin support files the generator writes beside every screen.
//! Why:
//! the files are named one by one in `src/support_files.rs`,
//! and a support file that starts to use a neighbor which is not in that list compiles in `compose-support`
//! and fails only in a generated screen,
//! minutes later and on another machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('shipped support files', () => { ... });
//! ```

use compose_from_slint::support_files::SUPPORT_FILES;
use monochromatic_empty_home as _;
use std::collections::BTreeMap;
use std::path::PathBuf;

// What: `TYPE_KEYWORDS` and `MEMBER_KEYWORDS` are the words a Kotlin declaration starts its name after.
// Why: two files may hold functions of one name with other parameters, but never two types of one name.
//
// In TS you'd write (pseudocode):
// ```ts
// const TYPE_KEYWORDS = ['class', 'interface', 'object', 'typealias'];
// ```
const TYPE_KEYWORDS: [&str; 4] = ["class", "interface", "object", "typealias"];
/// Words a top-level function or property starts its name after.
const MEMBER_KEYWORDS: [&str; 3] = ["fun", "val", "var"];

// What: `declared_names(source, keywords)` reads the names a Kotlin file declares at its top level for other files.
// Why: a line without indentation that holds one of the keywords declares such a name; a private one is the file's own.
//
// In TS you'd write (pseudocode):
// ```ts
// function declaredNames(source: string, keywords: string[]): string[] { ... }
// ```
fn declared_names(
    source: &str,
    keywords: &[&str],
) -> Vec<String> {
    // The names in the order of the file.
    let mut names: Vec<String> = Vec::new();
    for line in source.lines() {
        // Indented lines, comments and private declarations give nothing to another file.
        if line.starts_with([' ', '/', '*', '@', '}', ')']) || line.starts_with("private ") {
            continue;
        }
        // The words before the keyword are modifiers such as `internal` or `data`.
        let mut words = line.split_whitespace();
        if !words.any(|word| return keywords.contains(&word)) {
            continue;
        }
        // A generic function writes `<T>` before its name.
        let Some(mut word) = words.next() else {
            continue;
        };
        if word.starts_with('<') {
            word = words.next().unwrap_or_default();
        }
        // The name ends where its parameters, its type or its body begin.
        let end = word.find(['(', '<', ':', '{', '=']).unwrap_or(word.len());
        // An extension function writes the type it extends before the last dot.
        let name = word[..end].rsplit('.').next().unwrap_or_default();
        if !name.is_empty() {
            names.push(name.to_string());
        }
    }
    return names;
}

// What: `uses_name(source, name)` says whether a Kotlin file writes a name as a word of its own outside comments.
// Why: `SlintKey` must not be found inside `SlintKeyEvent`, nor in a sentence about it.
//
// In TS you'd write (pseudocode):
// ```ts
// function usesName(source: string, name: string): boolean { return new RegExp(`\\b${name}\\b`).test(withoutComments(source)); }
// ```
fn uses_name(
    source: &str,
    name: &str,
) -> bool {
    // Letters, digits and the underscore go on a word.
    let in_word = |character: char| return character.is_alphanumeric() || character == '_';
    return source.lines().any(|line| {
        // A comment line names things without using them.
        let code = line.trim_start();
        if code.starts_with("//") || code.starts_with('*') || code.starts_with("/*") {
            return false;
        }
        return code.match_indices(name).any(|(start, found)| {
            // The characters on both sides decide whether the name stands alone.
            let before = code[..start].chars().next_back();
            let after = code[start + found.len()..].chars().next();
            return !before.is_some_and(in_word) && !after.is_some_and(in_word);
        });
    });
}

// What: every name a shipped support file uses from `compose-support` is shipped as well.
// Why: otherwise every generated screen fails to compile on a name nobody gave it.
#[test]
fn a_shipped_support_file_uses_only_what_is_shipped() {
    // The folder whose files are copied into generated screens by name.
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../compose-support/support/src/main/kotlin/screensonce/runtime");
    let keywords: Vec<&str> = TYPE_KEYWORDS.into_iter().chain(MEMBER_KEYWORDS).collect();
    // Names some shipped file declares, so a neighbor's declaration of the same name is not needed.
    let shipped: Vec<String> = SUPPORT_FILES
        .iter()
        .flat_map(|(_file, source)| return declared_names(source, &keywords))
        .collect();
    let mut missing: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("the support folder") {
        let path = entry.expect("a file of the support folder").path();
        let file = path
            .file_name()
            .expect("a file name")
            .to_string_lossy()
            .to_string();
        // A shipped file needs no second look.
        if SUPPORT_FILES
            .iter()
            .any(|(name, _source)| return *name == file)
        {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("a readable support file");
        for name in declared_names(&source, &keywords) {
            if shipped.contains(&name) {
                continue;
            }
            for (user, text) in SUPPORT_FILES {
                if uses_name(text, &name) {
                    missing.push(format!("{user} uses {name} of {file}"));
                }
            }
        }
    }
    assert!(
        missing.is_empty(),
        "add the file to SUPPORT_FILES in src/support_files.rs: {}",
        missing.join("; ")
    );
}

// What: no two shipped support files declare a type of the same name.
// Why: they all land in one Kotlin package, where the second one is an error.
#[test]
fn no_type_is_shipped_twice() {
    // Which files declare each type.
    let mut files_of_type: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (file, source) in SUPPORT_FILES {
        for name in declared_names(source, &TYPE_KEYWORDS) {
            files_of_type.entry(name).or_default().push(file);
        }
    }
    let twice: Vec<String> = files_of_type
        .iter()
        .filter(|(_name, files)| return files.len() > 1)
        .map(|(name, files)| return format!("{name} in {}", files.join(" and ")))
        .collect();
    assert!(twice.is_empty(), "declared twice: {}", twice.join("; "));
}
