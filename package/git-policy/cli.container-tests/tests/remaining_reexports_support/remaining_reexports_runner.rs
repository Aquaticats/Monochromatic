//! What:
//!  Running the real round six function over each captured tree or text.
//! Why:
//!  The earlier replay checked the captured round six reading against a
//!  test-side formula and never called the ported round six function;
//!  this runner builds the same tree or text and compares the whole reading.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(roundSix({ root, sources })).toEqual(capturedReading);
//! ```

/// Import the captured fixture records.
use crate::support::fixture::{
    CapturedCase,
    CapturedReading,
    TreeFile,
    case_named,
};
/// Import the real round six function.
use git_policy_cli_container_tests::split_library_source_rounds::round_six;
/// Import the shared reading context,
/// crate source record and source walk.
use git_policy_cli_container_tests::split_placement_inputs::{
    CrateSources,
    ReadingContext,
    RoundReading,
    read_crate_sources,
};
/// Import the ordered map type for source texts keyed by path.
use std::collections::BTreeMap;
/// Import filesystem operations for disposable fixture trees.
use std::fs;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

// The repository root the TypeScript one-text reading is given.
const ONE_TEXT_ROOT: &str = "/probe";
// The single file path the TypeScript one-text reading is given.
const ONE_TEXT_FILE: &str = "/probe/package/git-policy/cli/src/native/probe/a_file.rs";

// The package build folder where disposable trees are made.
fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("assert-split-reexports-cases");
    fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is created");
    return parent;
}

// Write one captured file under one disposable tree root.
fn write_tree_file(
    root: &Path,
    file: &TreeFile,
) {
    let full: PathBuf = root.join(file.path.as_str());
    let parent: PathBuf = full
        .parent()
        .expect("fixture file path has a parent folder")
        .to_path_buf();
    fs::create_dir_all(parent.as_path()).expect("fixture folder is created");
    fs::write(full.as_path(), file.text.as_bytes()).expect("fixture file is written");
}

// Check one captured tree reading through the real round six function.
fn check_tree_reading(
    files: &[TreeFile],
    expected: &RoundReading,
    label: &str,
) {
    let temporary: tempfile::TempDir = tempfile::Builder::new()
        .prefix("assert-split-reexports-")
        .tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
    let root: &Path = temporary.path();
    for file in files {
        write_tree_file(root, file);
    }
    let context: ReadingContext = ReadingContext::new(root.to_path_buf());
    let sources: CrateSources =
        read_crate_sources(&context).expect("captured fixture tree is readable");
    assert_eq!(
        sources.sources.len(),
        files.len(),
        "same number of source files reaches round six for {label}"
    );
    for file in files {
        let expected_path: PathBuf = root.join(file.path.as_str());
        assert!(
            sources.sources.contains(&expected_path),
            "captured source path reaches round six for {label}: {}",
            expected_path.display()
        );
        assert_eq!(
            sources.texts.get(&expected_path).map(String::as_str),
            Some(file.text.as_str()),
            "same captured text reaches round six for {label}: {}",
            expected_path.display()
        );
    }
    let actual: RoundReading =
        round_six(&context, &sources).expect("captured tree round six reading succeeds");
    assert_eq!(&actual, expected, "round six reading for {label}");
    drop(temporary);
}

// Check one captured text reading through the real round six function.
fn check_text_reading(
    text: &str,
    expected: &RoundReading,
    label: &str,
) {
    let file: PathBuf = PathBuf::from(ONE_TEXT_FILE);
    let mut texts: BTreeMap<PathBuf, String> = BTreeMap::new();
    let _ = texts.insert(file.clone(), text.to_string());
    let sources: CrateSources = CrateSources {
        files: vec![file.clone()],
        sources: vec![file],
        texts,
    };
    let context: ReadingContext = ReadingContext::new(PathBuf::from(ONE_TEXT_ROOT));
    let actual: RoundReading =
        round_six(&context, &sources).expect("captured text round six reading succeeds");
    assert_eq!(&actual, expected, "round six reading for {label}");
}

/// What:
///  Run one captured case through the real round six function.
/// Why:
///  Each named TypeScript case keeps its own Rust test and compares the full
///  reading including number,
///  round,
///  done,
///  read count,
///  noun,
///  reason and absent tool failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = await roundSix({ root, sources });
/// expect(reading).toEqual(expected);
/// ```
pub fn check_case(name: &str) {
    let captured: CapturedCase = case_named(name);
    for (index, captured_reading) in captured.readings.iter().enumerate() {
        let label: String = format!("{name} reading {index}");
        match captured_reading {
            CapturedReading::Tree {
                files,
                reading: expected,
            } => {
                check_tree_reading(files.as_slice(), expected, label.as_str());
            }
            CapturedReading::Text {
                text,
                reading: expected,
            } => {
                check_text_reading(text.as_str(), expected, label.as_str());
            }
        }
    }
}
