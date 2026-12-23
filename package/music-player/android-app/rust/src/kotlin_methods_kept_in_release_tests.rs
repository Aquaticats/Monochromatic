//! Checks that the release build keeps every Kotlin method that only Rust calls.
//!
//! What:
//! The tests read this crate's own sources for the names given to `call_method`,
//! and look for each of them in the app's R8 rules.
//! Why:
//! R8 removes a method that no Kotlin code calls.
//! Tests run without R8,
//! so a missing rule showed only on the owner's phone,
//! where no release had ever reached the keystore.

/// Import the folder and file reading functions.
use std::fs;
/// Import the path type for this crate's folder.
use std::path::Path;

/// The names of the methods a Rust source text calls on Kotlin objects,
/// in the order they stand there.
fn called_methods(source: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for call in source.split("call_method(").skip(1) {
        let Some((_, after)) = call.split_once("jni_str!(\"") else {
            continue;
        };
        if let Some((name, _)) = after.split_once('"') {
            names.push(name.to_owned());
        }
    }
    return names;
}

/// Every Kotlin method Rust calls by name stands in the R8 rules.
#[test]
fn the_release_build_keeps_every_kotlin_method_that_rust_calls() {
    let crate_folder: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rules: String = fs::read_to_string(crate_folder.join("../app/proguard-rules.pro")).expect("the R8 rules");
    let mut found: Vec<String> = Vec::new();
    for entry in fs::read_dir(crate_folder.join("src")).expect("the crate's sources") {
        let path = entry.expect("a source file").path();
        let is_test: bool = path.to_string_lossy().ends_with("_tests.rs");
        if is_test || path.extension().is_none_or(|extension| return extension != "rs") {
            continue;
        }
        found.extend(called_methods(&fs::read_to_string(&path).expect("readable source")));
    }
    assert!(found.contains(&"loadQuietly".to_owned()), "the search finds the calls: {found:?}");
    for name in &found {
        assert!(rules.contains(&format!(" {name}(")), "app/proguard-rules.pro keeps no method named {name}");
    }
}
