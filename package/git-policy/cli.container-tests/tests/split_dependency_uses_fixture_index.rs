//! What:
//!  Checks the committed split dependency uses fixture index against its files
//!  and live TypeScript sources.
//! Why:
//!  The index is the durable oracle list,
//!  and its digests must match every committed case and base fixture file and
//!  every captured TypeScript source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.equal(sha256(readFile(path)), indexed.sha256);
//! ```

use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// The root holding the committed split dependency uses fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/split-dependency-uses");
}

/// Read and parse the committed fixture index.
fn index_value() -> Value {
    // The index file's text.
    let index_text: String =
        fs::read_to_string(fixture_root().join("index.json")).expect("fixture index is readable");
    return serde_json::from_str(index_text.as_str()).expect("fixture index is valid JSON");
}

// Collect every data file under one folder as a sorted slash relative path.
fn collect_data_files(
    root: &Path,
    folder: &Path,
    found: &mut Vec<String>,
) {
    let entries = fs::read_dir(folder).expect("fixture folder is readable");
    for entry_result in entries {
        // What: One fixture entry under the walked folder.
        // Why:  Directories recurse while regular files are recorded.
        let entry = entry_result.expect("fixture entry is readable");
        // What: The entry's filesystem path.
        // Why:  Subfolders are walked from this path.
        let path: PathBuf = entry.path();
        // What: The entry's file type.
        // Why:  It decides whether to recurse or record.
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            collect_data_files(root, path.as_path(), found);
        } else if file_type.is_file() {
            // What: The file's path relative to the fixture root.
            // Why:  Index paths are root-relative slash names.
            let relative = path
                .strip_prefix(root)
                .expect("walked file is below the fixture root");
            // What: The relative path as slash-separated text.
            // Why:  It matches the index's fixture path spelling.
            let text: String = relative
                .components()
                .map(|part| return part.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<String>>()
                .join("/");
            found.push(text);
        }
    }
}

/// The index names every committed case file once.
#[test]
fn split_dependency_uses_fixture_index_names_every_case_file() {
    // The parsed index document.
    let index: Value = index_value();
    // The case names the index lists.
    let cases: &Vec<Value> = index["cases"].as_array().expect("case list is present");
    // The listed case names in order.
    let mut listed: Vec<String> = Vec::new();
    for case in cases {
        // What: One case name the index lists.
        // Why:  Its case file must stand on disk.
        let name: &str = case.as_str().expect("case name is a string");
        listed.push(name.to_string());
        assert!(
            fixture_root()
                .join("cases")
                .join(format!("{name}.json"))
                .is_file(),
            "case {name} has its case file"
        );
    }
    // The case files found on disk.
    let mut found: Vec<String> = Vec::new();
    let entries = fs::read_dir(fixture_root().join("cases")).expect("case folder is readable");
    for entry_result in entries {
        // What: One case folder entry.
        // Why:  Its file name without `.json` is the case name.
        let entry = entry_result.expect("case entry is readable");
        // What: The case name on disk.
        // Why:  It is compared with the sorted index list.
        let name: String = entry
            .file_name()
            .to_string_lossy()
            .trim_end_matches(".json")
            .to_string();
        found.push(name);
    }
    listed.sort();
    found.sort();
    assert_eq!(listed, found, "index names every case file once");
}

/// The index digests match every committed case and base fixture file.
#[test]
fn split_dependency_uses_fixture_index_digests_match_committed_files() {
    // The parsed index document.
    let index: Value = index_value();
    // The file records the index carries.
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    assert!(!fixtures.is_empty(), "fixture list holds files");
    // The fixture paths the index names.
    let mut listed: Vec<String> = Vec::new();
    for item in fixtures {
        // What: The fixture path under the fixture root.
        // Why:  Its committed bytes are checked against the digest.
        let path_text: &str = item["path"].as_str().expect("fixture path is a string");
        listed.push(path_text.to_string());
        // What: The digest and size the index recorded.
        // Why:  Both must match the committed file.
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        // What: The recorded byte count.
        // Why:  It is checked beside the digest.
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        // What: The committed fixture bytes.
        // Why:  The digest and size are computed from them.
        let content: Vec<u8> =
            fs::read(fixture_root().join(path_text)).expect("fixture file is readable");
        // What: The committed file's digest.
        // Why:  It must match the index digest.
        let actual_sha: String = sha256_hex(&content);
        assert_eq!(actual_sha, expected_sha, "digest of {path_text}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
    }
    // Every data file below the fixture root except living docs and the index.
    let mut found: Vec<String> = Vec::new();
    collect_data_files(
        fixture_root().as_path(),
        fixture_root().as_path(),
        &mut found,
    );
    found.retain(|relative| {
        return relative != "README.md"
            && relative != "REPRODUCE.md"
            && relative != "index.json";
    });
    found.sort();
    listed.sort();
    assert_eq!(listed, found, "index names every committed data file once");
}

/// The index digests match every captured live TypeScript source.
#[test]
fn split_dependency_uses_fixture_index_digests_match_captured_sources() {
    // The parsed index document.
    let index: Value = index_value();
    // The repository root three folders above the package.
    let repository: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    // The captured source records.
    let sources: &Vec<Value> = index["sources"].as_array().expect("source list is present");
    assert!(!sources.is_empty(), "source list holds files");
    for item in sources {
        // What: The captured source path from the repository root.
        // Why:  The live file at this path is checked against its digest.
        let path_text: &str = item["path"].as_str().expect("source path is a string");
        // What: The digest and size the index recorded.
        // Why:  Both must match the captured source bytes.
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        // What: The recorded byte count.
        // Why:  It is checked beside the digest.
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        // What: The live source bytes at the captured revision.
        // Why:  The port reads these TypeScript implementations only as references.
        let content: Vec<u8> =
            fs::read(repository.join(path_text)).expect("captured source file is readable");
        // What: The live source's digest.
        // Why:  It must match the captured digest.
        let actual_sha: String = sha256_hex(&content);
        assert_eq!(actual_sha, expected_sha, "digest of {path_text}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
    }
}
