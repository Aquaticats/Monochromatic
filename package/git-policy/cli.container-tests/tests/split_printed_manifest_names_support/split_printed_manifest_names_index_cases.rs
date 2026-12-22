//! What:
//!  Checks the committed fixture index against the files and cases it names.
//! Why:
//!  Every captured input and expected outcome must stay unchanged and tracked by the index.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(sha256(readFile(path))).toBe(index.fixtures[i].sha256);
//! ```

/// Import the fixture root helper.
use super::split_printed_manifest_names_fixture_tree::{
    fixture_root,
    read_fixture_json,
};
/// Import the shared image digest helper.
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
/// Import JSON values for reading the fixture index.
use serde_json::Value;
/// Import filesystem reads for the fixture folder walk.
use std::fs;
/// Import path types for the fixture root and files.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Every file under one folder,
///  as paths relative to the fixture root.
/// Why:
///  The index must name every frozen input and expected file and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesUnder(root: string, folder: string): string[]
/// ```
fn files_under(
    root: &Path,
    folder: &Path,
) -> Vec<String> {
    // The folders still to visit.
    let mut pending: Vec<PathBuf> = vec![folder.to_path_buf()];
    // The files found so far.
    let mut files: Vec<String> = Vec::new();
    while let Some(current) = pending.pop() {
        let entries = fs::read_dir(current.as_path()).expect("fixture folder is readable");
        for listed in entries {
            let entry = listed.expect("fixture entry is readable");
            let path: PathBuf = entry.path();
            let kind = entry.file_type().expect("fixture entry type is readable");
            if kind.is_dir() {
                pending.push(path);
                continue;
            }
            // The file's path relative to the fixture root.
            let relative = path
                .strip_prefix(root)
                .expect("fixture file stands under the fixture root")
                .to_string_lossy()
                .into_owned();
            files.push(relative);
        }
    }
    files.sort();
    return files;
}

/// What:
///  Every frozen fixture file matches its recorded byte count and digest.
/// Why:
///  The captured corpus is the durable oracle only while its bytes stay fixed.
#[test]
fn split_printed_manifest_names_fixture_index_digests_match_the_committed_files() {
    let index: Value = read_fixture_json(fixture_root().join("index.json").as_path());
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    for item in fixtures {
        let path_text: &str = item["path"].as_str().expect("fixture path is text");
        let expected_sha: &str = item["sha256"].as_str().expect("digest is text");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        let content: Vec<u8> =
            fs::read(fixture_root().join(path_text)).expect("fixture file is readable");
        let actual: String = sha256_hex(&content);
        assert_eq!(actual, expected_sha, "digest of {path_text}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
        assert!(
            !path_text.ends_with("README.md") && !path_text.ends_with("REPRODUCE.md"),
            "living Markdown is not hashed: {path_text}"
        );
    }
}

/// What:
///  The index cases,
///  the case directories and the indexed fixture files agree.
/// Why:
///  A new case or file that the index omits would escape the digest check.
#[test]
fn split_printed_manifest_names_fixture_index_cases_match_the_fixture_tree() {
    let root: PathBuf = fixture_root();
    let index: Value = read_fixture_json(root.join("index.json").as_path());
    let indexed_cases: Vec<String> = index["cases"]
        .as_array()
        .expect("case list is present")
        .iter()
        .map(|item| return item.as_str().expect("case name is text").to_string())
        .collect();
    // The case folders that stand in the corpus.
    let mut standing_cases: Vec<String> = Vec::new();
    for listed in fs::read_dir(root.join("cases")).expect("cases folder is readable") {
        let entry = listed.expect("case entry is readable");
        if entry.file_type().expect("case type is readable").is_dir() {
            standing_cases.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    let mut sorted_indexed: Vec<String> = indexed_cases.clone();
    sorted_indexed.sort();
    standing_cases.sort();
    assert_eq!(
        sorted_indexed, standing_cases,
        "case folders match the index"
    );
    let mut listed_files: Vec<String> = Vec::new();
    listed_files.extend(files_under(root.as_path(), root.join("trees").as_path()));
    listed_files.extend(files_under(root.as_path(), root.join("cases").as_path()));
    listed_files.sort();
    let mut indexed_files: Vec<String> = index["fixtures"]
        .as_array()
        .expect("fixture list is present")
        .iter()
        .map(|item| {
            return item["path"]
                .as_str()
                .expect("fixture path is text")
                .to_string();
        })
        .collect();
    indexed_files.sort();
    assert_eq!(indexed_files, listed_files, "files match the index");
}
