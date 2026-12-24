//! Shared replay harness for the captured source-move visibility cases.

mod source_move_visibility_corpus_dispatch;

use self::source_move_visibility_corpus_dispatch::outcome_of;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// The root holding the committed source-move visibility fixtures.
pub(super) fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-move-visibility");
}

/// The disposable fixture parent under the package build directory.
fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return parent;
}

/// Remove one existing path before a fixture entry replaces it.
fn remove_existing(path: &Path) {
    let metadata = match fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(_) => return,
    };
    if metadata.is_dir() {
        fs::remove_dir_all(path).expect("existing fixture directory is removed");
    } else {
        fs::remove_file(path).expect("existing fixture entry is removed");
    }
}

/// Copy one fixture directory tree into a disposable fixture directory.
pub(super) fn materialize_tree(
    from: &Path,
    to: &Path,
) {
    let entries = fs::read_dir(from).expect("fixture directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let path: PathBuf = entry.path();
        let name_text: String = entry.file_name().to_string_lossy().into_owned();
        let target_name: String = match name_text.strip_suffix(".fixture") {
            Some(stripped) => stripped.to_string(),
            None => name_text,
        };
        let target: PathBuf = to.join(target_name);
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            fs::create_dir_all(&target).expect("fixture subdirectory is created");
            materialize_tree(&path, &target);
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("fixture parent directory is created");
        }
        remove_existing(&target);
        if file_type.is_symlink() {
            let link_target: PathBuf =
                fs::read_link(&path).expect("fixture symlink target is readable");
            std::os::unix::fs::symlink(link_target, &target).expect("fixture symlink is created");
            continue;
        }
        let bytes: Vec<u8> = fs::read(&path).expect("fixture file is readable");
        fs::write(&target, bytes).expect("fixture file is written");
    }
}

/// Run one capture case from the committed corpus.
pub(super) fn run_case(case_name: &str) {
    let case_root: PathBuf = fixture_root().join("cases").join(case_name);
    let case_text: String =
        fs::read_to_string(case_root.join("case.json")).expect("case file is readable");
    let case: Value = serde_json::from_str(&case_text).expect("case file is valid JSON");
    let request: &Value = &case["request"];
    let base: &str = request["base"].as_str().expect("base is a string");
    let operation: &str = request["operation"]
        .as_str()
        .expect("operation is a string");
    let temp =
        tempfile::tempdir_in(scratch_parent()).expect("disposable fixture directory is created");
    materialize_tree(&fixture_root().join("bases").join(base), temp.path());
    let overlay: PathBuf = case_root.join("files");
    if overlay.is_dir() {
        materialize_tree(&overlay, temp.path());
    }
    let actual: Value = outcome_of(operation, request, temp.path());
    let expected: &Value = &case["expected"];
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}

/// Lifting the source level must preserve the incoming reader link when only one file moves.
/// The reference run lost it because its reader key started with a second slash.
#[test]
fn a_partial_move_after_lifting_the_source_level_keeps_the_reader_link() {
    let name: &str = "link-moves-leaving-files";
    let recorded: String =
        fs::read_to_string(fixture_root().join("cases").join(name).join("case.json"))
            .expect("partial move record");
    let original: Value = serde_json::from_str(&recorded).expect("move fixture");
    let level: &str = original["request"]["sourceRoot"]
        .as_str()
        .expect("named source level");
    assert!(!level.is_empty());
    let rebased_paths: String = recorded.replace(&format!("{level}/"), "");
    let rebased: String = rebased_paths.replace(&format!("{level}::"), "");
    let mut case: Value = serde_json::from_str(&rebased).expect("lifted partial move");
    case["request"]["sourceRoot"] = Value::String(String::new());
    let request: &Value = &case["request"];
    let base: &str = request["base"].as_str().expect("link fixture");
    let temp = tempfile::tempdir_in(scratch_parent()).expect("disposable source tree");
    let src: PathBuf = temp.path().join("src");
    fs::create_dir(&src).expect("new source folder");
    materialize_tree(
        &fixture_root()
            .join("bases")
            .join(base)
            .join("src")
            .join(level),
        &src,
    );
    let actual: Value = outcome_of("linkMoves", request, temp.path());
    assert_eq!(actual, case["expected"], "same links under the lifted root");
}
