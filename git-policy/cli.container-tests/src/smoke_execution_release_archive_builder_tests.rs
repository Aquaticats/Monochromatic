//! What:
//!  The captured release archive builder cases:
//!  staged folder name,
//!  executable and text modes,
//!  tar member listing and tar refusal sentences.
//! Why:
//!  The fixture builder replaces `release-archive-for-tests.ts` and must stage archives the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const recorded = JSON.parse(readFileSync('fixtures/release-smoke-execution/release-archive-builder.json', 'utf8'));
//! ```

/// What:
///  Imports the builder under test.
///  `super::*` brings its entry,
///  error and staged record into this test file.
/// Why:
///  Each fixture case invokes `create_release_archive`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createReleaseArchive } from './release-archive-for-tests.ts';
/// ```
use super::*;
/// What:
///  Imports the shared scratch folder helper.
///  The sibling `tempfile::tempdir` is banned by the crate lint and would use the system temporary directory;
///  `ScratchFolder` makes a disposable folder under the package target.
/// Why:
///  Each builder case stages files in a folder removed on drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = await mkdtemp(join(scratchParent, 'git-policy-release-archive-'));
/// ```
use crate::release_smoke_archive::release_smoke_test_fixture_tests::ScratchFolder;
/// What:
///  Imports the shared command runner and its outcome for the archive listing.
///  The sibling `std::process::Command` would have no deadline;
///  the fixture listing uses the same bounded runner.
/// Why:
///  The captured archive listing is compared from a real tar run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runReleaseSmokeCommand } from './native-release-smoke-run.ts';
/// ```
use crate::release_smoke_running_a_command::{
    CommandOutcome,
    run_command,
};
/// What:
///  Imports serde's JSON value for reading the captured builder cases.
/// Why:
///  One fixture file holds success and refusal cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;
/// What:
///  Imports filesystem operations for walking staged files and reading the executable bytes fixture text.
///  `PermissionsExt` is imported below for reading modes;
///  `fs` lists directories and reads files.
/// Why:
///  The comparison checks staged relative paths,
///  modes,
///  sizes and text prefixes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir, readFile, stat } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  Imports Unix permission reading so modes compare as octal strings.
///  The sibling `fs::Permissions` alone does not expose raw mode bits.
/// Why:
///  Executable and text entry modes are part of the captured archive layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (st.mode & 0o777).toString(8)
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  Imports `Path` and `PathBuf` for staged and archive paths.
///  The sibling `&str` cannot represent native paths without lossy conversion.
/// Why:
///  Walking staged files joins native paths and keeps relative names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, relative } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Imports `Duration` for the listing tar deadline.
///  Its sibling `u64` milliseconds would lose the unit;
///  `run_command` takes a typed span.
/// Why:
///  The listing command is bounded like the builder's packing command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMilliseconds = 60_000;
/// ```
use std::time::Duration;

/// What:
///  `fixture` reads and parses the committed archive builder fixture.
/// Why:
///  Every success and refusal case is replayed from one list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recorded = JSON.parse(readFileSync(path, 'utf8'));
/// ```
fn fixture() -> Value {
    // `join` locates the fixture under this crate's manifest directory.
    let path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/release-smoke-execution/release-archive-builder.json");
    // `read` loads the fixture bytes or panics naming the path.
    let bytes: Vec<u8> = fs::read(path.as_path()).expect("archive builder fixture is readable");
    // `from_slice` parses the fixture JSON.
    return serde_json::from_slice(bytes.as_slice())
        .expect("archive builder fixture is valid JSON");
}

/// What:
///  `normalize_root` replaces the disposable root path with the fixture marker.
///  `&Path` borrows the root because only its text is substituted.
/// Why:
///  The tar refusal quotes the absolute archive path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(workRoot).join('<work-root>')
/// ```
fn normalize_root(
    text: &str,
    root: &Path,
) -> String {
    // `to_string_lossy` spells the root as it appears in messages.
    let root_text: String = root.to_string_lossy().into_owned();
    // `replace` substitutes the documented marker.
    return text.replace(root_text.as_str(), "<work-root>");
}

/// What:
///  `entries_from_json` rebuilds the typed archive entries a case stages.
///  `Vec` owns the bytes and text the builder only reads;
///  the sibling borrowed list would borrow one temporary JSON value.
/// Why:
///  Success and refusal cases share the same entry list shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entries.map(entry => entry.kind === 'executable' ? { ... } : entry)
/// ```
fn entries_from_json(value: &Value) -> Vec<ReleaseArchiveEntry> {
    // `as_array` checks the entry list shape.
    let items: &Vec<Value> = value.as_array().expect("entries are an array");
    // `Vec::new` collects the typed entries.
    let mut entries: Vec<ReleaseArchiveEntry> = Vec::new();
    for item in items {
        // `as_str` reads the entry kind word.
        let kind: &str = item["kind"].as_str().expect("entry kind is a string");
        // `as_str` reads the relative path inside the archive folder.
        let relative_path: &str = item["relativePath"]
            .as_str()
            .expect("relativePath is a string");
        match kind {
            "text" => {
                // `as_str` reads the text file content.
                let text: &str = item["text"].as_str().expect("text entry is a string");
                // `Text` stages the captured text.
                entries.push(ReleaseArchiveEntry::Text {
                    relative_path: relative_path.to_owned(),
                    text: text.to_owned(),
                });
            }
            "executable" => {
                // `as_str` reads the captured wrapper bytes as text.
                let bytes_text: &str = item["wrapperBytesText"]
                    .as_str()
                    .expect("executable entry has wrapperBytesText");
                // `Executable` stages the captured bytes with mode 0755.
                entries.push(ReleaseArchiveEntry::Executable {
                    relative_path: relative_path.to_owned(),
                    bytes: bytes_text.as_bytes().to_vec(),
                });
            }
            other => {
                // `panic!` names an unknown entry kind.
                panic!("unknown archive builder entry kind {other}");
            }
        }
    }
    // `entries` holds every staged entry in fixture order.
    return entries;
}

/// What:
///  `walk_staged_files` collects one folder's files in sorted relative path order with mode,
///  size and truncated text.
///  `Vec<Value>` builds the compared JSON-shaped records directly;
///  the sibling custom struct would need Serialize and an equality derive.
/// Why:
///  The fixture records stagedFiles as objects with those fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = []; walk(stagePath, ''); files.sort(...);
/// ```
fn walk_staged_files(root: &Path) -> Vec<Value> {
    // `Vec::new` collects every file record.
    let mut files: Vec<Value> = Vec::new();
    // `Vec::new` holds folders still to visit as relative and full paths.
    let mut pending: Vec<(PathBuf, String)> = vec![(root.to_path_buf(), String::new())];
    while let Some((directory, relative)) = pending.pop() {
        // `read_dir` lists the folder's entries.
        let read = fs::read_dir(directory.as_path()).expect("staged folder is readable");
        // `Vec::new` collects entries so siblings can be sorted by name.
        let mut entries: Vec<fs::DirEntry> = Vec::new();
        for entry in read {
            // `expect` unwraps the directory entry this fixture owns.
            entries.push(entry.expect("staged entry is readable"));
        }
        // `sort_by_key` orders entries by file name for stable output.
        entries.sort_by_key(|entry| return entry.file_name());
        for entry in entries {
            // `file_name` is this entry's name inside its folder.
            let name: String = entry.file_name().to_string_lossy().into_owned();
            // `format!` builds the slash-separated relative path.
            let entry_relative: String = if relative.is_empty() {
                name
            } else {
                format!("{relative}/{name}")
            };
            // `file_type` reads the entry kind without following links.
            let kind = entry.file_type().expect("staged entry type is readable");
            if kind.is_dir() {
                // `push` visits this subfolder next.
                pending.push((entry.path(), entry_relative));
                continue;
            }
            // `metadata` reads size and mode for the file record.
            let metadata = entry.metadata().expect("staged file metadata is readable");
            // `as_bytes` reads the file content for its short text preview.
            let content: Vec<u8> = fs::read(entry.path()).expect("staged file is readable");
            // `String::from_utf8_lossy` decodes the fixture's ASCII bytes.
            let text: String = String::from_utf8_lossy(content.as_slice()).into_owned();
            // `chars().take(200)` mirrors the TypeScript's 200-code-unit slice.
            let preview: String = text.chars().take(200).collect();
            // `Map::new` builds one record with the captured field names.
            let mut record = serde_json::Map::new();
            record.insert(String::from("text"), Value::from(preview));
            record.insert(String::from("size"), Value::from(metadata.len()));
            // `format!` spells the mode bits as an octal string.
            record.insert(
                String::from("mode"),
                Value::from(format!("{:o}", metadata.permissions().mode() & 0o777)),
            );
            record.insert(String::from("path"), Value::from(entry_relative));
            // `push` adds the record to the list.
            files.push(Value::Object(record));
        }
    }
    // `sort_by` orders the records by their relative path text in the
    // case-insensitive order JavaScript's `localeCompare` gave the capture.
    files.sort_by(|left, right| {
        let left_path: &str = left["path"].as_str().unwrap_or("");
        let right_path: &str = right["path"].as_str().unwrap_or("");
        let lower_left: String = left_path.to_lowercase();
        let lower_right: String = right_path.to_lowercase();
        return lower_left
            .cmp(&lower_right)
            .then_with(|| return left_path.cmp(right_path));
    });
    // `files` holds every staged file in sorted path order.
    return files;
}

/// What:
///  `captured_archive_builder_cases_match` replays every captured builder case.
/// Why:
///  Folder naming,
///  staged modes,
///  tar listing and tar refusal sentences are held by the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases) { ... }
/// ```
#[test]
fn captured_archive_builder_cases_match() {
    // `fixture` loads the captured builder cases.
    let recorded: Value = fixture();
    // `cases` lists success and refusal operations.
    let cases: &Vec<Value> = recorded["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        // `as_str` names the case in assertion messages.
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        // `input` holds archiveName and entries.
        let input: &Value = &test_case["input"];
        // `expected` holds either staged output or a refusal.
        let expected: &Value = &test_case["expected"];
        // `as_str` reads the archive's own file name.
        let archive_name: &str = input["archiveName"]
            .as_str()
            .expect("archiveName is a string");
        // `entries_from_json` rebuilds typed staged entries.
        let entries: Vec<ReleaseArchiveEntry> = entries_from_json(&input["entries"]);
        // `ScratchFolder::new` gives this case one disposable root.
        let root_folder = ScratchFolder::new(format!("builder-{name}").as_str());
        // `join` builds the captured `<work-root>/builder/<case>` parent shape.
        let parent: PathBuf = root_folder.path.join("builder").join(name);
        // `create_dir_all` makes the case parent before the builder stages in it.
        fs::create_dir_all(parent.as_path()).expect("builder case parent is created");
        // `create_release_archive` stages and packs the fixture archive.
        let result = create_release_archive(parent.as_path(), archive_name, entries.as_slice());
        // `as_bool` selects the refusal branch.
        let refused: bool = expected["refused"].as_bool().expect("refused is a boolean");
        if refused {
            // `expect_err` states this captured case must refuse.
            let error = result.expect_err("a captured refused archive builder case is refused");
            assert_eq!(
                error.typescript_name(),
                expected["errorName"]
                    .as_str()
                    .expect("errorName is a string"),
                "{name}"
            );
            // `to_string` is the error's Display sentence.
            let actual: String =
                normalize_root(error.to_string().as_str(), root_folder.path.as_path());
            assert_eq!(
                actual,
                expected["message"].as_str().expect("message is a string"),
                "{name}"
            );
            continue;
        }
        // `expect` states this captured case must succeed.
        let staged = result.unwrap_or_else(|error| panic!("{name}: builder refused: {error}"));
        assert_eq!(
            staged.folder_name,
            expected["folderName"]
                .as_str()
                .expect("folderName is a string"),
            "{name}"
        );
        // `relative` computes the archive path relative to the case parent.
        let relative: PathBuf = staged
            .archive_path
            .strip_prefix(parent.as_path())
            .expect("archive lies under its parent")
            .to_path_buf();
        assert_eq!(
            relative.to_string_lossy(),
            expected["archiveRelativePath"]
                .as_str()
                .expect("archiveRelativePath"),
            "{name}"
        );
        assert_eq!(
            Value::from(staged.archive_path.exists()),
            expected["archiveExists"],
            "{name}"
        );
        // `walk_staged_files` reads the staged folder left beside the archive.
        let staged_files: Vec<Value> =
            walk_staged_files(parent.join(staged.folder_name.as_str()).as_path());
        assert_eq!(
            Value::Array(staged_files),
            expected["stagedFiles"],
            "{name}"
        );
        // `vec!` builds the tar listing argument array.
        let listing_args: Vec<String> = vec![
            String::from("--gzip"),
            String::from("--list"),
            String::from("--file"),
            staged.archive_path.to_string_lossy().into_owned(),
        ];
        // `run_command` asks real tar for the archive member names.
        let listing: CommandOutcome =
            run_command("tar", listing_args.as_slice(), Duration::from_secs(10));
        assert_eq!(Value::from(listing.status), expected["tarStatus"], "{name}");
        assert_eq!(
            normalize_root(listing.stderr.as_str(), root_folder.path.as_path()),
            expected["tarStderr"]
                .as_str()
                .expect("tarStderr is a string"),
            "{name}"
        );
        // `Vec::new` collects the non-empty member names.
        let mut members: Vec<String> = Vec::new();
        for line in listing.stdout.split('\n') {
            if line.is_empty() {
                continue;
            }
            // `push` keeps one archive member name.
            members.push(line.to_owned());
        }
        // `sort` compares independent of tar traversal order.
        members.sort();
        let expected_members: Vec<String> = expected["archiveListing"]
            .as_array()
            .expect("archiveListing is a list")
            .iter()
            .map(|entry| {
                return entry
                    .as_str()
                    .expect("archive member is a string")
                    .to_owned();
            })
            .collect();
        assert_eq!(members, expected_members, "{name}");
    }
}
