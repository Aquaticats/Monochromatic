//! What:
//!  The controls of `chromapm catalog-specifiers`:
//!  every case of the Git wrapper's catalog-specifier policy tests over the built program,
//!  the input frames the caller sends,
//!  and the promise that it starts no program and writes nothing.
//! Why:
//!  The Git wrapper hands chromapm the manifests of a commit snapshot,
//!  which can differ from the folder's copies,
//!  and reads the findings from standard output as JSON lines.
//!  Porting every policy case here holds the command to the same answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(runCatalogSpecifiers({workspace, manifests})).toEqual(expectedFindings);
//! ```

#![cfg(unix)]

use monochromatic_empty_home as _;

/// Imports the status that asks the caller for every tracked path.
use chromapm::constants::CATALOG_SPECIFIERS_NEEDS_ALL_TRACKED_EXIT_CODE;
/// Imports JSON values for reading the command's lines.
use serde_json::Value;
/// Imports `OsString` for a path that is not UTF-8.
use std::ffi::OsString;
/// Imports the file-system calls for fixture folders.
use std::fs;
/// Imports `Write` to send the framed contents on standard input.
use std::io::Write;
/// Imports Unix byte conversions for paths that are not UTF-8.
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};
/// Imports `PermissionsExt` for the stand-in programs.
use std::os::unix::fs::PermissionsExt;
/// Imports path types for fixtures.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the process builder,
/// output type and standard stream choice.
use std::process::{
    Command,
    Output,
    Stdio,
};

/// The word `package.json`,
/// the only manifest name whose bytes the rule reads.
const MANIFEST_NAME: &str = "package.json";

/// The workspace file whose name the first call adds to the paths it wants.
const WORKSPACE_NAME: &str = "pnpm-workspace.yaml";

/// One manifest path and the bytes the caller says the snapshot holds for it.
struct Manifest {
    /// The path as the caller names it;
    /// its bytes may not be UTF-8.
    path: OsString,
    /// The file's bytes in the snapshot being judged,
    /// or absent for a path the snapshot does not hold.
    content: Option<Vec<u8>>,
}

/// Builds one present manifest from a text path and byte content.
fn manifest(
    path: &str,
    content: &[u8],
) -> Manifest {
    return Manifest {
        path: OsString::from(path),
        content: Some(content.to_vec()),
    };
}

/// Builds one absent manifest entry from a text path.
fn absent_manifest(path: &str) -> Manifest {
    return Manifest {
        path: OsString::from(path),
        content: None,
    };
}

/// Encodes paths as NUL-ended bytes.
fn paths_to_nul(paths: &[Vec<u8>]) -> Vec<u8> {
    let mut stream: Vec<u8> = Vec::new();
    for path in paths {
        stream.extend_from_slice(path.as_slice());
        stream.push(0);
    }
    return stream;
}

/// Encodes one path and its snapshot bytes as one second-call frame.
fn frame(
    path: &[u8],
    content: Option<&[u8]>,
) -> Vec<u8> {
    let mut stream: Vec<u8> = Vec::new();
    let path_length: u64 = u64::try_from(path.len()).expect("path fits a u64");
    stream.extend_from_slice(&path_length.to_be_bytes());
    stream.extend_from_slice(path);
    match content {
        None => stream.push(0),
        Some(bytes) => {
            stream.push(1);
            let content_length: u64 = u64::try_from(bytes.len()).expect("content fits a u64");
            stream.extend_from_slice(&content_length.to_be_bytes());
            stream.extend_from_slice(bytes);
        }
    }
    return stream;
}

/// Runs the built command with the given folder,
/// workspace bytes and manifests through both calls.
fn run_command(
    folder: &Path,
    workspace: Option<&[u8]>,
    manifests: &[Manifest],
) -> Output {
    let mut changed: Vec<Vec<u8>> = Vec::new();
    for manifest_entry in manifests {
        changed.push(manifest_entry.path.as_os_str().as_bytes().to_vec());
    }
    let which: Output = run_which(folder, changed.as_slice(), &[]);
    let wanted: Vec<Vec<u8>> = wanted_paths_of(&which);
    let mut frames: Vec<u8> = Vec::new();
    for path in &wanted {
        if path.as_slice() == WORKSPACE_NAME.as_bytes() {
            frames.extend_from_slice(frame(path.as_slice(), workspace).as_slice());
            continue;
        }
        let chosen: &Manifest = manifests
            .iter()
            .find(|entry| return entry.path.as_os_str().as_bytes() == path.as_slice())
            .expect("a wanted path is a manifest of the fixture");
        frames.extend_from_slice(frame(path.as_slice(), chosen.content.as_deref()).as_slice());
    }
    return run_with_stream(folder, &[], frames.as_slice());
}

/// Runs the first call over the changed paths and flags.
fn run_which(
    folder: &Path,
    changed: &[Vec<u8>],
    flags: &[&str],
) -> Output {
    let mut args: Vec<&str> = vec!["--which"];
    args.extend_from_slice(flags);
    return run_with_stream(folder, args.as_slice(), paths_to_nul(changed).as_slice());
}

/// Parses the NUL-ended paths wanted by one successful first call.
fn wanted_paths_of(output: &Output) -> Vec<Vec<u8>> {
    assert_eq!(
        output.status.code(),
        Some(0),
        "exit {:?}: {}",
        output.status.code(),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        "",
        "no notice belongs on standard error"
    );
    let mut paths: Vec<Vec<u8>> = Vec::new();
    if output.stdout.is_empty() {
        return paths;
    }
    assert_eq!(output.stdout.last(), Some(&0), "wanted paths are NUL-ended");
    for part in output.stdout.split(|byte| return *byte == 0) {
        if !part.is_empty() {
            paths.push(part.to_vec());
        }
    }
    return paths;
}

/// Runs the built command with extra arguments,
/// raw standard input and a controlled environment.
fn run_with_stream(
    folder: &Path,
    extra_args: &[&str],
    input: &[u8],
) -> Output {
    let home: PathBuf = folder.join("home-that-the-command-never-reads");
    return run_with_environment(folder, extra_args, input, home.as_path(), "/usr/bin:/bin");
}

/// Runs the built command with extra arguments,
/// raw standard input,
/// a home and a `PATH`.
fn run_with_environment(
    folder: &Path,
    extra_args: &[&str],
    input: &[u8],
    home: &Path,
    path: &str,
) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_chromapm"))
        .args(["catalog-specifiers", "--folder"])
        .arg(folder)
        .args(extra_args)
        .env_clear()
        .env("HOME", home)
        .env("PATH", path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start chromapm");
    let mut stdin = child.stdin.take().expect("piped standard input");
    stdin.write_all(input).expect("write the framed contents");
    drop(stdin);
    return child.wait_with_output().expect("wait for chromapm");
}

/// Parses standard output as one JSON object per finding line,
/// requiring a successful status and nothing on standard error.
fn success_findings(output: &Output) -> Vec<Value> {
    assert!(
        output.status.success(),
        "exit {:?}: {}",
        output.status.code(),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        "",
        "no notice belongs on standard error"
    );
    let text: String =
        String::from_utf8(output.stdout.clone()).expect("the report is UTF-8 JSON lines");
    let mut findings: Vec<Value> = Vec::new();
    for line in text.lines() {
        findings.push(serde_json::from_str::<Value>(line).expect("each line is JSON"));
    }
    return findings;
}

/// The finding kind and path text of each finding,
/// in order.
fn kinds_and_paths(findings: &[Value]) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for finding in findings {
        let kind: String = finding["kind"]
            .as_str()
            .expect("kind is a string")
            .to_owned();
        let path: String = finding["path"]
            .as_str()
            .expect("path is a string")
            .to_owned();
        pairs.push((kind, path));
    }
    return pairs;
}

/// The exact path bytes of one finding.
fn path_bytes(finding: &Value) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    for value in finding["pathBytes"]
        .as_array()
        .expect("pathBytes is an array")
    {
        let byte: u64 = value.as_u64().expect("a byte is a number");
        bytes.push(u8::try_from(byte).expect("a byte fits u8"));
    }
    return bytes;
}

/// One fixture folder and its empty home.
fn fixture_folder() -> tempfile::TempDir {
    let folder: tempfile::TempDir =
        tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
    fs::create_dir(folder.path().join("home-that-the-command-never-reads")).expect("make home");
    return folder;
}

/// The old policy case over all finding kinds:
/// every kind reaches the command with its kebab-case kind,
/// file,
/// section,
/// dependency and specifier,
/// and a clean manifest reports nothing.
#[test]
fn every_kind_of_finding_reaches_the_command() {
    let folder: tempfile::TempDir = fixture_folder();
    let workspace: &[u8] = b"packages:\n  - 'package/*/*'\ncatalog:\n  'zod': '>=4.6.7'\n";
    let manifests: Vec<Manifest> = vec![
        manifest("disallowed/package.json", br#"{"dependencies": {"zod": "^4.6.7"}}"#),
        manifest(
            "duplicate/package.json",
            br#"{"devDependencies": {"a": "catalog:", "a": "catalog:"}}"#,
        ),
        manifest("invalid/package.json", b"[]"),
        manifest("malformed/package.json", br#"{"dependencies": []}"#),
        manifest("nonstring/package.json", br#"{"optionalDependencies": {"a": 1}}"#),
        manifest(
            "ok/package.json",
            br#"{"dependencies": {"a": "catalog:", "b": "catalog:team"}, "peerDependencies": {"a": "*"}}"#,
        ),
        manifest(
            "package/noentry/cli/package.json",
            br#"{"dependencies": {"missing": "catalog:"}}"#,
        ),
        manifest("unsupported/package.json5", b"{}"),
    ];
    let output: Output = run_command(folder.path(), Some(workspace), manifests.as_slice());
    let findings: Vec<Value> = success_findings(&output);
    assert_eq!(
        kinds_and_paths(findings.as_slice()),
        vec![
            (
                "disallowed-specifier".to_string(),
                "disallowed/package.json".to_string()
            ),
            (
                "duplicate-key".to_string(),
                "duplicate/package.json".to_string()
            ),
            (
                "invalid-manifest".to_string(),
                "invalid/package.json".to_string()
            ),
            (
                "malformed-section".to_string(),
                "malformed/package.json".to_string()
            ),
            (
                "non-string-specifier".to_string(),
                "nonstring/package.json".to_string()
            ),
            (
                "missing-catalog-entry".to_string(),
                "package/noentry/cli/package.json".to_string()
            ),
            (
                "unsupported-manifest-format".to_string(),
                "unsupported/package.json5".to_string()
            ),
        ]
    );
    assert_eq!(path_bytes(&findings[0]), b"disallowed/package.json");
    assert_eq!(findings[0]["section"], "dependencies");
    assert_eq!(findings[0]["name"], "zod");
    assert_eq!(findings[0]["specifier"], "^4.6.7");
    let message: &str = findings[0]["message"]
        .as_str()
        .expect("message is a string");
    assert!(
        message.starts_with("disallowed/package.json: "),
        "{message}"
    );
    assert!(
        message.contains("dependencies `zod` is \"^4.6.7\""),
        "{message}"
    );
    assert!(message.contains("workspace:*"), "{message}");
    assert_eq!(findings[1]["section"], "devDependencies");
    assert_eq!(findings[1]["name"], "a");
    assert_eq!(findings[1]["kind"], "duplicate-key");
    assert_eq!(findings[2]["detail"], "the root value is not an object");
    assert_eq!(findings[3]["section"], "dependencies");
    assert_eq!(findings[4]["name"], "a");
    assert_eq!(findings[5]["catalog"], "default");
    assert_eq!(findings[5]["overridden"], false);
    assert_eq!(findings[6]["kind"], "unsupported-manifest-format");
}

/// The old policy case over non-manifests:
/// files whose names are not manifests are ignored whatever they hold,
/// and a directory component named like a manifest does not hide an ordinary file.
#[test]
fn files_that_are_not_manifests_are_ignored() {
    let folder: tempfile::TempDir = fixture_folder();
    let literal: &[u8] = br#"{"dependencies": {"zod": "^4.6.7"}}"#;
    let mut manifests: Vec<Manifest> = Vec::new();
    for path in [
        "package-lock.json",
        "my-package.yaml",
        "package.json.bak",
        "docs/package.jsonc",
        "docs/mypackage.json",
        "package.yaml/readme.txt",
        "package.json5/readme.txt",
        "docs/pnpm-workspace.yaml",
    ] {
        manifests.push(manifest(path, literal));
    }
    let output: Output = run_command(folder.path(), None, manifests.as_slice());
    assert_eq!(success_findings(&output), Vec::<Value>::new());
}

/// The old policy case over unsupported manifest names:
/// `package.json5`,
/// `package.yaml` and `package.yml` are reported wherever they sit,
/// whatever bytes they hold,
/// without reading those bytes.
#[test]
fn the_three_unsupported_manifest_names_are_reported() {
    let folder: tempfile::TempDir = fixture_folder();
    let mut manifests: Vec<Manifest> = Vec::new();
    let mut expected: Vec<(String, String)> = Vec::new();
    for path in [
        "deep/er/package.json5",
        "deep/er/package.yaml",
        "deep/er/package.yml",
        "package.json5",
        "package.yaml",
        "package.yml",
    ] {
        manifests.push(manifest(path, b"\xff\xfe not text, never read"));
        expected.push(("unsupported-manifest-format".to_string(), path.to_string()));
    }
    let output: Output = run_command(folder.path(), None, manifests.as_slice());
    assert_eq!(
        kinds_and_paths(success_findings(&output).as_slice()),
        expected
    );
}

/// The old policy case over deletions and changed manifests:
/// a deleted manifest reports nothing whether it is left out or sent as an absent frame,
/// while a manifest whose bytes are sent again is checked.
#[test]
fn a_deleted_manifest_is_not_checked() {
    let folder: tempfile::TempDir = fixture_folder();
    let empty: Output = run_command(folder.path(), None, &[]);
    assert_eq!(success_findings(&empty), Vec::<Value>::new());
    let absent: Vec<Manifest> = vec![
        absent_manifest("package.json"),
        absent_manifest("package.yaml"),
    ];
    let deleted: Output = run_command(folder.path(), None, absent.as_slice());
    assert_eq!(success_findings(&deleted), Vec::<Value>::new());
    let manifests: Vec<Manifest> = vec![
        manifest("package.json", br#"{"dependencies": {"zod": "^5"}}"#),
        manifest("package.yaml", b"name: y\n"),
    ];
    let again: Output = run_command(folder.path(), None, manifests.as_slice());
    assert_eq!(
        kinds_and_paths(success_findings(&again).as_slice()),
        vec![
            (
                "disallowed-specifier".to_string(),
                "package.json".to_string()
            ),
            (
                "unsupported-manifest-format".to_string(),
                "package.yaml".to_string()
            ),
        ]
    );
}

/// The old policy case over the snapshot workspace:
/// a manifest is judged with the workspace bytes the caller sends,
/// never with a `pnpm-workspace.yaml` in the folder,
/// in either direction.
#[test]
fn a_manifest_uses_the_callers_workspace_not_the_folders() {
    let folder: tempfile::TempDir = fixture_folder();
    let manifest_path: &str = "package/example/cli/package.json";
    fs::create_dir_all(folder.path().join("package/example/cli")).expect("make manifest folder");
    let manifests: Vec<Manifest> = vec![manifest(
        manifest_path,
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    )];
    fs::write(
        folder.path().join("pnpm-workspace.yaml"),
        b"packages:\n  - 'package/*/*'\ncatalog:\n  'fast-xml-parser': '>=5.7.0'\n",
    )
    .expect("write folder workspace");
    let without_entry: &[u8] = b"packages:\n  - 'package/*/*'\ncatalog:\n";
    let missing: Output = run_command(folder.path(), Some(without_entry), manifests.as_slice());
    let found: Vec<Value> = success_findings(&missing);
    assert_eq!(
        kinds_and_paths(found.as_slice()),
        vec![(
            "missing-catalog-entry".to_string(),
            manifest_path.to_string()
        )]
    );
    assert!(
        found[0]["message"]
            .as_str()
            .expect("message")
            .contains("catalog 'default'")
    );
    fs::write(
        folder.path().join("pnpm-workspace.yaml"),
        b"packages:\n  - 'package/*/*'\ncatalog:\n",
    )
    .expect("write folder workspace without entry");
    let with_entry: &[u8] =
        b"packages:\n  - 'package/*/*'\ncatalog:\n  'fast-xml-parser': '>=5.7.0'\n";
    let passed: Output = run_command(folder.path(), Some(with_entry), manifests.as_slice());
    assert_eq!(success_findings(&passed), Vec::<Value>::new());
}

/// The old policy case over a removed catalog entry:
/// a catalog reference still in a manifest is refused when the caller's workspace lacks its entry.
#[test]
fn removing_an_entry_still_in_use_is_refused() {
    let folder: tempfile::TempDir = fixture_folder();
    let manifests: Vec<Manifest> = vec![manifest(
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    )];
    let workspace: &[u8] = b"packages:\n  - 'package/*/*'\ncatalog:\n";
    let output: Output = run_command(folder.path(), Some(workspace), manifests.as_slice());
    let found: Vec<Value> = success_findings(&output);
    assert_eq!(
        kinds_and_paths(found.as_slice()),
        vec![(
            "missing-catalog-entry".to_string(),
            "package/example/cli/package.json".to_string()
        )]
    );
    assert!(
        found[0]["message"]
            .as_str()
            .expect("message")
            .contains("package/example/cli/package.json")
    );
}

/// The old policy case over an outside manifest and an override:
/// a reference outside the workspace package patterns is not judged for membership,
/// while a member's missing entry is refused and names an override that is not an entry.
#[test]
fn an_outside_manifest_is_not_judged_and_an_override_is_not_an_entry() {
    let folder: tempfile::TempDir = fixture_folder();
    let workspace: &[u8] =
        b"packages:\n  - 'package/*/*'\ncatalog:\noverrides:\n  'fast-xml-parser': '>=5.7.0'\n";
    let outside: Vec<Manifest> = vec![manifest(
        "package-paused/webapp-search/exa-search/package.json",
        br#"{"dependencies": {"tsdown": "catalog:"}, "type": "module"}"#,
    )];
    let paused: Output = run_command(folder.path(), Some(workspace), outside.as_slice());
    assert_eq!(success_findings(&paused), Vec::<Value>::new());
    let inside: Vec<Manifest> = vec![manifest(
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    )];
    let output: Output = run_command(folder.path(), Some(workspace), inside.as_slice());
    let found: Vec<Value> = success_findings(&output);
    assert_eq!(
        kinds_and_paths(found.as_slice()),
        vec![(
            "missing-catalog-entry".to_string(),
            "package/example/cli/package.json".to_string()
        )]
    );
    let message: &str = found[0]["message"].as_str().expect("message");
    assert!(message.contains("overrides"), "{message}");
    assert!(message.contains("not a catalog entry"), "{message}");
}

/// The old policy case over a direct whole check:
/// a catalog reference with no entry in the workspace catalog is refused.
#[test]
fn a_direct_check_refuses_a_missing_catalog_entry() {
    let folder: tempfile::TempDir = fixture_folder();
    let workspace: &[u8] = b"packages:\n  - 'package/*/*'\ncatalog:\n";
    let manifests: Vec<Manifest> = vec![manifest(
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    )];
    let output: Output = run_command(folder.path(), Some(workspace), manifests.as_slice());
    assert_eq!(
        kinds_and_paths(success_findings(&output).as_slice()),
        vec![(
            "missing-catalog-entry".to_string(),
            "package/example/cli/package.json".to_string()
        )]
    );
}

/// The old policy case over a push:
/// a push judges spelling only,
/// so a catalog reference passes with no workspace entry
/// while a literal version is still refused.
#[test]
fn a_push_judges_spelling_only() {
    let folder: tempfile::TempDir = fixture_folder();
    let catalog: Vec<Manifest> = vec![manifest(
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    )];
    let passed: Output = run_command(folder.path(), None, catalog.as_slice());
    assert_eq!(success_findings(&passed), Vec::<Value>::new());
    let literal: Vec<Manifest> = vec![manifest(
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "^5.7.0"}}"#,
    )];
    let refused: Output = run_command(folder.path(), None, literal.as_slice());
    assert_eq!(
        kinds_and_paths(success_findings(&refused).as_slice()),
        vec![(
            "disallowed-specifier".to_string(),
            "package/example/cli/package.json".to_string()
        )]
    );
}

/// The old policy case over `git add` order:
/// spelling only passes while the list still lacks its entry,
/// the same files judged as one whole are refused,
/// and a wrong spelling is refused at both.
#[test]
fn a_git_add_judges_the_spelling_and_leaves_the_entry_to_the_commit() {
    let folder: tempfile::TempDir = fixture_folder();
    let manifests: Vec<Manifest> = vec![manifest(
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    )];
    let at_add: Output = run_command(folder.path(), None, manifests.as_slice());
    assert_eq!(success_findings(&at_add), Vec::<Value>::new());
    let workspace: &[u8] = b"packages:\n  - 'package/*/*'\ncatalog:\n";
    let as_a_whole: Output = run_command(folder.path(), Some(workspace), manifests.as_slice());
    assert_eq!(
        kinds_and_paths(success_findings(&as_a_whole).as_slice()),
        vec![(
            "missing-catalog-entry".to_string(),
            "package/example/cli/package.json".to_string()
        )]
    );
    let wrong: Vec<Manifest> = vec![manifest(
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "^5.7.0"}}"#,
    )];
    let wrong_spelling: Output = run_command(folder.path(), Some(workspace), wrong.as_slice());
    assert_eq!(
        kinds_and_paths(success_findings(&wrong_spelling).as_slice()),
        vec![(
            "disallowed-specifier".to_string(),
            "package/example/cli/package.json".to_string()
        )]
    );
}

/// The old policy case over an unreadable workspace:
/// a workspace file present but not valid fails the command with a named line and no findings.
#[test]
fn an_unreadable_workspace_file_fails_the_command() {
    let folder: tempfile::TempDir = fixture_folder();
    let manifests: Vec<Manifest> = vec![manifest(
        "package/example/cli/package.json",
        br#"{"dependencies": {"fast-xml-parser": "catalog:"}}"#,
    )];
    let output: Output = run_command(folder.path(), Some(b"catalog: []\n"), manifests.as_slice());
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(output.stdout.as_slice()), "");
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("pnpm-workspace.yaml"), "{stderr}");
    assert!(
        stderr.starts_with("chromapm catalog-specifiers: "),
        "{stderr}"
    );
}

/// The old policy case over no candidates:
/// an empty manifest list reports nothing and ends 0,
/// while an input stream that stops inside a frame fails with one named line.
#[test]
fn no_candidates_check_nothing_and_a_truncated_frame_fails() {
    let folder: tempfile::TempDir = fixture_folder();
    let empty: Output = run_command(folder.path(), None, &[]);
    assert_eq!(success_findings(&empty), Vec::<Value>::new());
    let truncated: Output = run_with_stream(folder.path(), &[], &[0, 0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(truncated.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(truncated.stderr.as_slice()).into_owned();
    assert!(stderr.contains("standard input"), "{stderr}");
    let mut bad_presence: Vec<u8> = frame(b"package.json", None);
    let presence_index: usize = bad_presence.len() - 1;
    bad_presence[presence_index] = 2;
    let bad_flag: Output = run_with_stream(folder.path(), &[], bad_presence.as_slice());
    assert_eq!(bad_flag.status.code(), Some(1));
    let unterminated: Output = run_with_stream(folder.path(), &["--which"], b"README.md");
    assert_eq!(unterminated.status.code(), Some(1));
    let unterminated_stderr: String =
        String::from_utf8_lossy(unterminated.stderr.as_slice()).into_owned();
    assert!(
        unterminated_stderr.contains("standard input"),
        "{unterminated_stderr}"
    );
}

/// The old path case over a non-UTF-8 directory:
/// a manifest below a directory whose name is not UTF-8 is checked like any other,
/// and the finding keeps the exact path bytes while its message shows the replacement character.
#[test]
fn a_manifest_below_a_name_that_is_not_utf8_is_still_checked() {
    let folder: tempfile::TempDir = fixture_folder();
    let manifests: Vec<Manifest> = vec![
        Manifest {
            path: OsString::from_vec(b"caf\xe9/package.json".to_vec()),
            content: Some(br#"{"dependencies": {"zod": "^4.6.7"}}"#.to_vec()),
        },
        Manifest {
            path: OsString::from_vec(b"caf\xe9/package.yaml".to_vec()),
            content: Some(b"name: x\n".to_vec()),
        },
        Manifest {
            path: OsString::from_vec(b"caf\xe9/package.json.bak".to_vec()),
            content: Some(b"{}".to_vec()),
        },
    ];
    let which: Output = run_which(folder.path(), &[b"caf\xe9/package.json".to_vec()], &[]);
    assert_eq!(
        which.stdout,
        b"caf\xe9/package.json\0pnpm-workspace.yaml\0".to_vec()
    );
    let output: Output = run_command(folder.path(), None, manifests.as_slice());
    let found: Vec<Value> = success_findings(&output);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0]["kind"], "disallowed-specifier");
    assert_eq!(path_bytes(&found[0]), b"caf\xe9/package.json");
    assert_eq!(found[0]["path"], "caf\u{fffd}/package.json");
    let message: &str = found[0]["message"].as_str().expect("message");
    assert!(
        message.starts_with("caf\u{fffd}/package.json: "),
        "{message}"
    );
    assert_eq!(found[1]["kind"], "unsupported-manifest-format");
    assert_eq!(path_bytes(&found[1]), b"caf\xe9/package.yaml");
    assert_eq!(found[1]["path"], "caf\u{fffd}/package.yaml");
}

/// The old path case over a symbolic link:
/// a blob that holds the link target rather than a JSON object is reported,
/// and a link named like an unsupported manifest is refused by its name.
#[test]
fn a_symbolic_link_named_like_a_manifest_is_reported() {
    let folder: tempfile::TempDir = fixture_folder();
    let manifests: Vec<Manifest> = vec![
        manifest("linked/package.json", b"../real/package.json"),
        manifest("linked/package.yaml", b"../real/package.json"),
    ];
    let output: Output = run_command(folder.path(), None, manifests.as_slice());
    assert_eq!(
        kinds_and_paths(success_findings(&output).as_slice()),
        vec![
            (
                "invalid-manifest".to_string(),
                "linked/package.json".to_string()
            ),
            (
                "unsupported-manifest-format".to_string(),
                "linked/package.yaml".to_string()
            ),
        ]
    );
}

/// The command's promises for the built program:
/// with a `PATH` holding only stand-ins that record a start,
/// it runs no program,
/// writes nothing into the folder,
/// and still answers with findings.
#[test]
fn starts_no_program_and_writes_nothing_with_a_path_of_stand_ins() {
    let folder: tempfile::TempDir = fixture_folder();
    let stand_ins: PathBuf = folder.path().join("stand-ins");
    let calls: PathBuf = folder.path().join("stand-in-calls");
    fs::create_dir(&stand_ins).expect("make stand-ins folder");
    for name in ["sh", "git", "pnpm", "curl", "node", "cargo", "env", "cat"] {
        let program: PathBuf = stand_ins.join(name);
        fs::write(
            &program,
            format!(
                "#!/bin/sh\necho '{}' >> '{}'\nexit 1\n",
                name,
                calls.display()
            ),
        )
        .expect("write stand-in");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
            .expect("make stand-in runnable");
    }
    let work: PathBuf = folder.path().join("work");
    fs::create_dir(&work).expect("make work folder");
    fs::write(
        work.join("package.json"),
        br#"{"dependencies": {"zod": "catalog:"}}"#,
    )
    .expect("write folder manifest");
    let manifests: Vec<Manifest> = vec![
        manifest("package.json", br#"{"dependencies": {"zod": "catalog:"}}"#),
        manifest(
            "other/package.json",
            br#"{"dependencies": {"zod": "^4.6.7"}}"#,
        ),
    ];
    let workspace: &[u8] = b"packages:\n  - 'package/*/*'\ncatalog:\n  'zod': '>=4.6.7'\n";
    let mut changed: Vec<Vec<u8>> = Vec::new();
    for manifest_entry in &manifests {
        changed.push(manifest_entry.path.as_os_str().as_bytes().to_vec());
    }
    let stand_in_path: &str = stand_ins.to_str().expect("stand-ins path text");
    let which: Output = run_with_environment(
        &work,
        &["--which"],
        paths_to_nul(changed.as_slice()).as_slice(),
        folder.path(),
        stand_in_path,
    );
    let wanted: Vec<Vec<u8>> = wanted_paths_of(&which);
    let mut frames: Vec<u8> = Vec::new();
    for path in &wanted {
        if path.as_slice() == WORKSPACE_NAME.as_bytes() {
            frames.extend_from_slice(frame(path.as_slice(), Some(workspace)).as_slice());
            continue;
        }
        let chosen: &Manifest = manifests
            .iter()
            .find(|entry| return entry.path.as_os_str().as_bytes() == path.as_slice())
            .expect("a wanted path is a manifest of the fixture");
        frames.extend_from_slice(frame(path.as_slice(), chosen.content.as_deref()).as_slice());
    }
    let output: Output =
        run_with_environment(&work, &[], frames.as_slice(), folder.path(), stand_in_path);
    let found: Vec<Value> = success_findings(&output);
    assert_eq!(
        kinds_and_paths(found.as_slice()),
        vec![(
            "disallowed-specifier".to_string(),
            "other/package.json".to_string()
        )]
    );
    assert!(!calls.exists(), "a stand-in program was started");
    let mut entries: Vec<String> = Vec::new();
    for entry in fs::read_dir(&work).expect("list work folder") {
        entries.push(
            entry
                .expect("directory entry")
                .file_name()
                .to_string_lossy()
                .into_owned(),
        );
    }
    entries.sort();
    assert_eq!(entries, vec![MANIFEST_NAME.to_string()]);
}

/// The file of one sample exchange under `tests/what_other_programs_read`.
fn sample_file(
    scenario: &str,
    name: &str,
) -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/what_other_programs_read")
        .join(scenario)
        .join(name);
}

/// Reads one sample exchange file.
fn read_sample(
    scenario: &str,
    name: &str,
) -> Vec<u8> {
    let path: PathBuf = sample_file(scenario, name);
    return fs::read(path).expect("read sample exchange file");
}

/// The sample exchanges the tests and the wrapper's tests read:
/// every scenario's changed paths produce exactly its wanted paths,
/// and its frames produce exactly its findings.
#[test]
fn the_sample_exchanges_match_the_recorded_files() {
    let folder: tempfile::TempDir = fixture_folder();
    assert_ne!(CATALOG_SPECIFIERS_NEEDS_ALL_TRACKED_EXIT_CODE, 0);
    assert_ne!(CATALOG_SPECIFIERS_NEEDS_ALL_TRACKED_EXIT_CODE, 1);
    assert_ne!(
        CATALOG_SPECIFIERS_NEEDS_ALL_TRACKED_EXIT_CODE,
        chromapm::constants::USAGE_EXIT_CODE
    );
    for (name, unfinished, needs_all_tracked) in [
        ("nothing-wanted", false, false),
        ("one-manifest-with-a-literal-version", false, false),
        ("workspace-file-changed", false, true),
        ("unfinished-commit", true, false),
        ("a-package-yaml", false, false),
    ] {
        let changed: Vec<u8> = read_sample(name, "changed-paths");
        let wanted: Vec<u8> = read_sample(name, "wanted-paths");
        let which: Output = if needs_all_tracked {
            let first: Output = run_with_stream(folder.path(), &["--which"], changed.as_slice());
            assert_eq!(
                first.status.code(),
                Some(CATALOG_SPECIFIERS_NEEDS_ALL_TRACKED_EXIT_CODE),
                "{name}"
            );
            assert!(first.stdout.is_empty(), "{name}");
            assert!(first.stderr.is_empty(), "{name}");
            let all_tracked: PathBuf = sample_file(name, "all-tracked");
            let all_tracked_text: &str = all_tracked.to_str().expect("sample path text");
            let second: Output = run_with_stream(
                folder.path(),
                &["--which", "--all-tracked", all_tracked_text],
                changed.as_slice(),
            );
            second
        } else {
            let mut flags: Vec<&str> = vec!["--which"];
            if unfinished {
                flags.push("--unfinished");
            }
            run_with_stream(folder.path(), flags.as_slice(), changed.as_slice())
        };
        assert_eq!(which.status.code(), Some(0), "{name}");
        assert_eq!(
            String::from_utf8_lossy(which.stderr.as_slice()),
            "",
            "{name}"
        );
        assert_eq!(which.stdout, wanted, "{name}");
        let frames: Vec<u8> = read_sample(name, "frames");
        let findings: Output = run_with_stream(folder.path(), &[], frames.as_slice());
        assert_eq!(findings.status.code(), Some(0), "{name}");
        assert_eq!(
            String::from_utf8_lossy(findings.stderr.as_slice()),
            "",
            "{name}"
        );
        assert_eq!(findings.stdout, read_sample(name, "findings"), "{name}");
    }
}

/// A missing all-tracked file is a named failure,
/// not the special status again.
#[test]
fn a_missing_all_tracked_file_fails_the_first_call() {
    let folder: tempfile::TempDir = fixture_folder();
    let missing: PathBuf = folder.path().join("no-such-tracked-file");
    let missing_text: &str = missing.to_str().expect("missing path text");
    let output: Output = run_with_stream(
        folder.path(),
        &["--which", "--all-tracked", missing_text],
        b"pnpm-workspace.yaml\0",
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("tracked paths file"), "{stderr}");
}

/// Every case of the shared rule crate's `fixtures/vectors.json` through the command:
/// accepted and refused specifiers in both section kinds,
/// path names,
/// manifest cases and catalog membership cases.
#[test]
fn every_vector_of_the_shared_rule_holds_through_the_command() {
    let folder: tempfile::TempDir = fixture_folder();
    let vectors: Value = serde_json::from_str(include_str!(
        "../../../catalog-specifier/core-rust/fixtures/vectors.json"
    ))
    .expect("vectors are JSON");
    for (group, section) in [
        ("install_specifiers", "dependencies"),
        ("peer_specifiers", "peerDependencies"),
    ] {
        let accepted: Vec<String> = vector_strings(&vectors, group, "accepted");
        for specifier in accepted {
            let body: String = format!(
                "{{\"{section}\":{{\"a\":{}}}}}",
                serde_json::to_string(&specifier).expect("specifier is JSON text")
            );
            let manifests: Vec<Manifest> = vec![manifest("package.json", body.as_bytes())];
            let output: Output = run_command(folder.path(), None, manifests.as_slice());
            assert_eq!(
                success_findings(&output),
                Vec::<Value>::new(),
                "{group} accepted {specifier:?}"
            );
        }
        let rejected: Vec<String> = vector_strings(&vectors, group, "rejected");
        for specifier in rejected {
            let body: String = format!(
                "{{\"{section}\":{{\"a\":{}}}}}",
                serde_json::to_string(&specifier).expect("specifier is JSON text")
            );
            let manifests: Vec<Manifest> = vec![manifest("package.json", body.as_bytes())];
            let output: Output = run_command(folder.path(), None, manifests.as_slice());
            let found: Vec<Value> = success_findings(&output);
            assert_eq!(
                kinds_and_paths(found.as_slice()),
                vec![(
                    "disallowed-specifier".to_string(),
                    "package.json".to_string()
                )],
                "{group} rejected {specifier:?}"
            );
        }
    }
    for path in vector_strings(&vectors, "paths", "unsupported") {
        let manifests: Vec<Manifest> = vec![manifest(&path, b"{}")];
        let output: Output = run_command(folder.path(), None, manifests.as_slice());
        let found: Vec<Value> = success_findings(&output);
        assert_eq!(
            kinds_and_paths(found.as_slice()),
            vec![("unsupported-manifest-format".to_string(), path.clone())],
            "{path}"
        );
    }
    for path in vector_strings(&vectors, "paths", "supported") {
        let manifests: Vec<Manifest> = vec![manifest(&path, b"{}")];
        let output: Output = run_command(folder.path(), None, manifests.as_slice());
        assert_eq!(success_findings(&output), Vec::<Value>::new(), "{path}");
    }
    for case in vectors["manifests"].as_array().expect("manifests array") {
        let name: &str = case["name"].as_str().expect("case name");
        let text: &str = case["text"].as_str().expect("case text");
        let manifests: Vec<Manifest> = vec![manifest("package/x/package.json", text.as_bytes())];
        let output: Output = run_command(folder.path(), None, manifests.as_slice());
        assert_eq!(
            finding_kinds(success_findings(&output).as_slice()),
            string_list(&case["kinds"]),
            "manifest case {name:?}"
        );
    }
    for case in vectors["catalog_cases"]
        .as_array()
        .expect("catalog cases array")
    {
        let name: &str = case["name"].as_str().expect("case name");
        let path: &str = case["path"].as_str().expect("case path");
        let workspace: &str = case["workspace"].as_str().expect("case workspace");
        let text: &str = case["text"].as_str().expect("case text");
        let manifests: Vec<Manifest> = vec![manifest(path, text.as_bytes())];
        let output: Output = run_command(
            folder.path(),
            Some(workspace.as_bytes()),
            manifests.as_slice(),
        );
        assert_eq!(
            finding_kinds(success_findings(&output).as_slice()),
            string_list(&case["kinds"]),
            "catalog case {name:?}"
        );
    }
}

/// The strings of one vector group and side.
fn vector_strings(
    vectors: &Value,
    group: &str,
    side: &str,
) -> Vec<String> {
    return string_list(&vectors[group][side]);
}

/// The strings of one JSON array.
fn string_list(value: &Value) -> Vec<String> {
    let mut strings: Vec<String> = Vec::new();
    for item in value.as_array().expect("a JSON array") {
        strings.push(item.as_str().expect("a JSON string").to_owned());
    }
    return strings;
}

/// The kind of each finding in order.
fn finding_kinds(findings: &[Value]) -> Vec<String> {
    let mut kinds: Vec<String> = Vec::new();
    for finding in findings {
        kinds.push(finding["kind"].as_str().expect("kind is text").to_owned());
    }
    return kinds;
}
