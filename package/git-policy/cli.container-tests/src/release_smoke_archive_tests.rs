//! Sidecar tests for the captured release archive extraction cases.
//! Each case stages a real tar archive and compares the extracted executable or refusal.

use super::release_smoke_test_fixture_tests::{
    FixtureEntry,
    FixtureEntryKind,
    ScratchFolder,
    make_release_archive,
};
use super::*;
use serde_json::Value;
use std::path::PathBuf;

/// Reads the committed archive reference fixture.
fn fixture() -> Value {
    let path: PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/release-smoke-arguments/archive.json");
    // `read` returns the fixture bytes or panics with the path.
    let bytes: Vec<u8> = std::fs::read(path.as_path()).expect("archive fixture is readable");
    // `from_slice` parses the fixture JSON.
    return serde_json::from_slice(&bytes).expect("archive fixture is valid JSON");
}

/// Converts the fixture's entry list into typed staging instructions.
fn entries_from_json(value: &Value) -> Vec<FixtureEntry> {
    // `as_array` checks the fixture's list shape.
    let items: &Vec<Value> = value.as_array().expect("entries is a list");
    // `Vec::new` collects the staged entries.
    let mut entries: Vec<FixtureEntry> = Vec::new();
    for item in items {
        // `as_str` requires a kind word.
        let kind: &str = item["kind"].as_str().expect("entry kind is a string");
        // `match` maps the kind word to its typed variant.
        let typed_kind: FixtureEntryKind = match kind {
            "executable" => FixtureEntryKind::Executable,
            "text" => FixtureEntryKind::Text,
            "symlink" => FixtureEntryKind::Symlink,
            "directory" => FixtureEntryKind::Directory,
            other => panic!("unknown archive entry kind {other}"),
        };
        // `push` adds one typed entry with its optional text and target.
        entries.push(FixtureEntry {
            kind: typed_kind,
            relative_path: item["relativePath"]
                .as_str()
                .expect("relativePath is a string")
                .to_owned(),
            text: item["text"].as_str().unwrap_or("").to_owned(),
            target: item["target"].as_str().unwrap_or("").to_owned(),
        });
    }
    // `entries` holds every fixture entry.
    return entries;
}

/// Replaces the fixture root and the random mkdtemp suffix with the documented markers.
fn normalize_captured(
    text: &str,
    fixture_root: &Path,
    replace_random: bool,
) -> String {
    // `to_string_lossy` spells the fixture root as it appears in messages.
    let root_text: String = fixture_root.to_string_lossy().into_owned();
    // `replace` substitutes the stable marker for this control's fixture root.
    let mut normalized: String = text.replace(root_text.as_str(), "<work-root>");
    if !replace_random {
        // `normalized` is the root-normalized text when no random suffix is expected.
        return normalized;
    }
    // `String::new` builds the output with each random suffix replaced.
    let mut scanned: String = String::new();
    let marker: &str = "native-release-smoke-";
    // `loop` walks every occurrence of the extraction folder prefix.
    loop {
        // `find` locates the next prefix in the remaining text.
        let found: Option<usize> = normalized.find(marker);
        let Some(position) = found else {
            // `push_str` appends the tail once no prefix remains.
            scanned.push_str(normalized.as_str());
            break;
        };
        // `push_str` copies the text before the prefix unchanged.
        scanned.push_str(&normalized[..position]);
        // `push_str` writes the prefix itself back.
        scanned.push_str(marker);
        // `remaining` is the text after the prefix.
        let remaining: &str = &normalized[position + marker.len()..];
        // `as_bytes` reads the next six bytes to test the random suffix shape.
        let bytes: &[u8] = remaining.as_bytes();
        let has_suffix: bool = bytes.len() >= 6
            && bytes[..6]
                .iter()
                .all(|byte| return byte.is_ascii_alphanumeric());
        if has_suffix {
            // `push_str` replaces the six-character suffix with the marker.
            scanned.push_str("<random>");
            // `normalized` continues after those six bytes.
            normalized = remaining[6..].to_owned();
        } else {
            // `to_owned` keeps the text without removing a non-random suffix.
            normalized = remaining.to_owned();
        }
    }
    // `scanned` is the normalized diagnostic or path.
    return scanned;
}

/// Every captured accepted and rejected archive case is reproduced by Rust extraction.
#[test]
fn captured_archive_cases_match() {
    // `fixture` loads the captured real-tar cases.
    let recorded: Value = fixture();
    // `as_array` returns the case list.
    let cases: &Vec<Value> = recorded["cases"].as_array().expect("cases are a list");
    // `ScratchFolder::new` gives the whole capture its disposable root folder.
    let root = ScratchFolder::new("archive-cases");
    for test_case in cases {
        // `as_str` names the case in assertion messages.
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        // `input` holds the archive name, entries or raw text.
        let input: &Value = &test_case["input"];
        // `as_str` reads the archive's own file name.
        let archive_name: &str = input["archiveName"]
            .as_str()
            .expect("archiveName is a string");
        // `join` places this case's fixture under the root the capture normalizes.
        let folder_path: PathBuf = root.path.join(format!("archive-{name}"));
        std::fs::create_dir_all(folder_path.as_path()).expect("case fixture folder");
        // `match` stages either raw non-archive bytes or a real gzip tar archive.
        let archive_path: PathBuf = match input["rawText"].as_str() {
            Some(raw) => {
                // `join` names the non-archive file with the release archive's name.
                let path: PathBuf = folder_path.join(archive_name);
                // `write` writes the inert non-archive bytes.
                std::fs::write(path.as_path(), raw.as_bytes()).expect("raw archive fixture");
                path
            }
            None => {
                // `entries_from_json` converts the captured entry list.
                let entries: Vec<FixtureEntry> = entries_from_json(&input["entries"]);
                // `make_release_archive` stages and packs through real GNU tar.
                make_release_archive(&folder_path, archive_name, entries.as_slice())
            }
        };
        // `extract_release_archive` is the behavior under test.
        let result = extract_release_archive(&archive_path, &folder_path);
        // `expected` holds either the relative executable path or the refusal.
        let expected: &Value = &test_case["expected"];
        // `as_bool` selects the accepted branch.
        let accepted: bool = expected["accepted"]
            .as_bool()
            .expect("accepted is a boolean");
        if accepted {
            // `expect` states this captured archive must unpack.
            let extracted =
                result.unwrap_or_else(|error| panic!("{name}: archive refused: {error}"));
            // `strip_prefix` turns the executable path into the relative path the fixture records.
            let relative: &Path = extracted
                .executable_path
                .strip_prefix(folder_path.as_path())
                .expect("executable lies under the fixture folder");
            // `to_string_lossy` spells the relative path for normalization.
            let relative_text: String = relative.to_string_lossy().into_owned();
            // `normalize_captured` replaces the random extraction folder suffix.
            let actual: String =
                normalize_captured(relative_text.as_str(), folder_path.as_path(), true);
            assert_eq!(
                actual,
                expected["executableRelativePath"]
                    .as_str()
                    .expect("executableRelativePath is a string"),
                "{name}"
            );
            assert!(extracted.executable_path.is_file(), "{name}");
            // `components` finds the extraction folder's first path piece.
            let first_component = relative
                .components()
                .next()
                .expect("relative executable path has a first component");
            // `join` locates that extraction folder before drop removes it.
            let extraction_folder: PathBuf = folder_path.join(first_component.as_os_str());
            // `drop` runs the extracted archive's cleanup.
            drop(extracted);
            assert!(
                !extraction_folder.exists(),
                "{name}: the extracted folder is removed on drop"
            );
            continue;
        }
        // `expect_err` states this captured archive must be refused.
        let error = result.expect_err("a captured rejected archive is refused");
        // `refused` borrows the refusal error the fixture compares.
        let refused: &ReleaseSmokeError = error.refused().unwrap_or_else(|| {
            panic!("{name}: expected a refused archive, got host error {error}")
        });
        assert_eq!(
            refused.typescript_name(),
            expected["errorName"]
                .as_str()
                .expect("errorName is a string"),
            "{name}"
        );
        // `message` is the user-facing refusal sentence.
        let message: &str = refused.message();
        // `normalize_captured` replaces the fixture root and the random suffix.
        let actual: String = normalize_captured(message, root.path.as_path(), true);
        assert_eq!(
            actual,
            expected["message"].as_str().expect("message is a string"),
            "{name}"
        );
    }
}

/// Extraction removes its scratch folder when the archive is refused.
#[test]
fn a_refused_archive_leaves_no_extraction_folder() {
    // `ScratchFolder::new` gives this control a disposable parent.
    let folder = ScratchFolder::new("archive-cleanup");
    // `archive_name` matches the release archive naming shape.
    let archive_name: &str =
        "monochromatic-git-policy-cli-0.6.1-alpha.55-x86_64-unknown-linux-gnu.tar.gz";
    // `entries` holds a README alone, which is an archive without its executable.
    let entries: Vec<FixtureEntry> = vec![FixtureEntry {
        kind: FixtureEntryKind::Text,
        relative_path: String::from("README.md"),
        text: String::from("# readme\n"),
        target: String::new(),
    }];
    // `archive_path` is the real gzip archive this control stages.
    let archive_path: PathBuf =
        make_release_archive(folder.path.as_path(), archive_name, entries.as_slice());
    // `extract_release_archive` must refuse the README-only archive.
    let refused = extract_release_archive(archive_path.as_path(), folder.path.as_path());
    assert!(refused.is_err());
    // `read_dir` lists what remains under the fixture parent.
    let mut remaining_names: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(folder.path.as_path()).expect("fixture folder is readable") {
        // `expect` unwraps the directory entry for this check.
        let readable_entry = entry.expect("fixture entry is readable");
        // `to_string_lossy` prints the entry name for the assertion.
        remaining_names.push(readable_entry.file_name().to_string_lossy().into_owned());
    }
    // `sort` makes the assertion independent of directory order.
    remaining_names.sort();
    assert_eq!(
        remaining_names,
        vec![
            String::from(archive_name.strip_suffix(".tar.gz").expect("stem")),
            String::from(archive_name)
        ]
    );
}
