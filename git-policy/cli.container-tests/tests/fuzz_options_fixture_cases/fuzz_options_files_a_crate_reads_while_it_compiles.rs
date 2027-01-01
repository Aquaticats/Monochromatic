//! What:
//!  A control that finds every file a verification crate embeds from outside its `src` folder.
//! Why:
//!  The fuzz build and the planted controls compile those crates in a copy that holds only the table's entries,
//!  so an embedded file the table does not name ends that build.
//!  The nightly run of 2026-12-28 ended so with `red-only-on-a-bare-machine.txt`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const crate of crates) assert.deepEqual(embeddedOutsideSource(crate).filter(notInTable), []);
//! ```

use git_policy_cli_container_tests::fuzz_verification_inputs::VERIFICATION_CRATE_ENTRIES;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// The macros whose text argument the compiler reads as a file beside the source.
const EMBEDDING_MACROS: &[&str] = &["include_str!(\"", "include_bytes!(\""];

/// What:
///  `outside_the_source` resolves an embedded path against its source file and answers it when it leaves `src`.
/// Why:
///  The table names entries relative to the crate folder,
///  so the comparison needs the same form.
fn outside_the_source(
    source_file: &Path,
    embedded: &str,
) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    for part in source_file.parent()?.components() {
        parts.push(part.as_os_str().to_string_lossy().into_owned());
    }
    for step in embedded.split('/') {
        if step == ".." {
            parts.pop()?;
        } else {
            parts.push(step.to_owned());
        }
    }
    if parts.first().is_some_and(|first| return first == "src") {
        return None;
    }
    return Some(parts.join("/"));
}

/// What:
///  `modules_a_dependent_build_compiles` lists the module files one source file declares outside its tests.
/// Why:
///  A crate's test modules are compiled only for its own tests,
///  which the fuzz copy never runs,
///  so what they embed is not missed there.
fn modules_a_dependent_build_compiles(
    source_file: &Path,
    text: &str,
) -> Vec<PathBuf> {
    let folder: &Path = source_file.parent().expect("a source file has a folder");
    let stem: String = source_file
        .file_stem()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut found: Vec<PathBuf> = Vec::new();
    let mut named: Option<String> = None;
    let mut tests_only: bool = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with("#[cfg(test)") || line.starts_with("#[cfg(all(test") {
            tests_only = true;
            continue;
        }
        if let Some(after) = line.strip_prefix("#[path = \"") {
            named = after.split('"').next().map(str::to_owned);
            continue;
        }
        if line.is_empty() || line.starts_with("//") || line.starts_with("#[") {
            continue;
        }
        let declared: Option<&str> = line
            .strip_suffix(';')
            .and_then(|start| return start.split_once("mod "))
            .filter(|(before, _name)| return before.is_empty() || before.starts_with("pub"))
            .map(|(_before, name)| return name);
        if let Some(name) = declared.filter(|_name| return !tests_only) {
            let candidates: Vec<PathBuf> = match named.as_deref() {
                Some(path) => vec![folder.join(path)],
                None => vec![
                    folder.join(format!("{name}.rs")),
                    folder.join(name).join("mod.rs"),
                    folder.join(stem.as_str()).join(format!("{name}.rs")),
                    folder.join(stem.as_str()).join(name).join("mod.rs"),
                ],
            };
            let file: PathBuf = candidates
                .into_iter()
                .find(|candidate| return candidate.is_file())
                .unwrap_or_else(|| {
                    panic!("the file of module {name} in {}", source_file.display())
                });
            found.push(file);
        }
        named = None;
        tests_only = false;
    }
    return found;
}

/// What:
///  `embedded_outside_the_source` follows a library from its root and lists what its sources embed from elsewhere.
/// Why:
///  The compiler takes this way too,
///  so a file nobody compiles is not asked for.
fn embedded_outside_the_source(crate_folder: &Path) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut files: Vec<PathBuf> = vec![crate_folder.join("src/lib.rs")];
    while let Some(path) = files.pop() {
        let text: String = fs::read_to_string(path.as_path()).expect("a source file is read");
        let relative: &Path = path
            .strip_prefix(crate_folder)
            .expect("the file stands in its crate");
        for start in EMBEDDING_MACROS {
            for after in text.split(start).skip(1) {
                let embedded: &str = after.split('"').next().unwrap_or_default();
                found.extend(outside_the_source(relative, embedded));
            }
        }
        files.extend(modules_a_dependent_build_compiles(
            path.as_path(),
            text.as_str(),
        ));
    }
    found.sort();
    found.dedup();
    return found;
}

#[test]
fn an_embedded_path_is_named_from_the_crate_folder() {
    let source: &Path = Path::new("src/folder/file.rs");
    assert_eq!(
        outside_the_source(source, "../../list.txt"),
        Some(String::from("list.txt"))
    );
    assert_eq!(
        outside_the_source(source, "../../data/list.txt"),
        Some(String::from("data/list.txt"))
    );
    assert_eq!(outside_the_source(source, "../list.txt"), None);
    assert_eq!(outside_the_source(source, "list.txt"), None);
}

#[test]
fn the_table_names_every_file_a_verification_crate_embeds() {
    let package_root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut missing: Vec<String> = Vec::new();
    let mut seen: usize = 0;
    for crate_entry in VERIFICATION_CRATE_ENTRIES {
        let folder: PathBuf = package_root.join(crate_entry.crate_folder);
        for embedded in embedded_outside_the_source(folder.as_path()) {
            seen += 1;
            let named: bool = crate_entry.names.iter().any(|name| {
                return embedded == *name || embedded.starts_with(format!("{name}/").as_str());
            });
            if !named {
                missing.push(format!("{}: {embedded}", crate_entry.crate_folder));
            }
        }
    }
    assert!(
        seen > 0,
        "the walk finds the catalog cli.e2e embeds, so it reads the sources"
    );
    assert!(
        missing.is_empty(),
        "VERIFICATION_CRATE_ENTRIES misses files these crates embed: {missing:?}"
    );
}
