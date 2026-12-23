//! What:
//!  Captured-case controls for wrapper selection parsing and ELF verification.
//! Why:
//!  The TypeScript capture pins accepted and rejected environment words and verification errors for ELF,
//!  script,
//!  absent and directory files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compare parseWrapperKind and verifyWrapperExecutable with fixtures/concurrent-repository/wrapper_selection.json
//! ```

/// Import fixture readers and text normalization.
/// What:
///     These helpers load the wrapper selection document,
///     read its arrays and normalize the temporary root.
/// Why:
///     Captured expected messages replace the capture root with `<root>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrapperSelectionDocument, normalizeText } from './fixture-documents.ts';
/// ```
use super::concurrent_repository_fixture_documents::{
    fresh_fixture_root,
    normalize_text,
    wrapper_selection_document,
};

/// Import the production wrapper selection API.
/// What:
///     `WrapperKind`,
/// `WrapperKind::as_str`,
/// `parse_wrapper_kind`,
///     `verify_wrapper_executable` and `wrapper_bin` are the behavior under test.
/// Why:
///     Every captured parse and verification row calls these exact public operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseWrapperKind, verifyWrapperExecutable, WRAPPER_BINS } from './wrapper-selection-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_wrapper_selection::{
    WrapperKind,
    parse_wrapper_kind,
    verify_wrapper_executable,
    wrapper_bin,
};

/// Import filesystem helpers for the disposable wrapper executable fixtures.
/// What:
///     `std::fs` makes the elf,
///     script,
///     empty and directory layouts and writes fake `git` files.
/// Why:
///     Verification checks real filesystem entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows the fixture root and `PathBuf` owns the bin directories.
/// Why:
///     Verification takes a borrowed bin directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the JSON value type for captured rows.
/// What:
///     `Value` reads parse rows and verification cases.
/// Why:
///     The fixture document is parsed as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const document = JSON.parse(text);
/// ```
use serde_json::Value;

/// What:
///  Resolve the bin directory one captured verification case names.
/// Why:
///  All four cases share one disposable root with named subdirectories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bin = join(root, caseName);
/// ```
fn wrapper_case_bin(
    root: &Path,
    case_name: &str,
) -> PathBuf {
    return match case_name {
        "elf" => root.join("elf"),
        "script" => root.join("script"),
        "absent" => root.join("empty"),
        "directory" => root.join("directory"),
        other => panic!("unexpected captured wrapper verification case {other}"),
    };
}

/// What:
///  Check every captured wrapper selection parse and verification row.
/// Why:
///  The fixture is the oracle for accepted and rejected wrapper selection behavior,
///  including exact error messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of parse) { ... }
/// for (const row of verify) { ... }
/// ```
#[tokio::test]
async fn wrapper_selection_capture_matches_all_cases() {
    let document: Value = wrapper_selection_document();
    // What: compare the captured native bin directory mapping.
    // Why:  scenario environments put this directory first on PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(WRAPPER_BINS.native).toBe('/opt/native/bin');
    // ```
    assert_eq!(
        document["wrapperBins"]["native"].as_str(),
        Some(wrapper_bin(WrapperKind::Native))
    );
    // What: exercise every captured parse row.
    // Why:  rejected words must keep the exact captured message and never fall back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of document.parse) { ... }
    // ```
    for row in document["parse"]
        .as_array()
        .expect("captured parse rows are an array")
    {
        let text: &str = row["text"].as_str().expect("captured parse text");
        let accepted: bool = row["accepted"].as_bool().expect("accepted flag");
        if accepted {
            let kind: WrapperKind =
                parse_wrapper_kind(text).expect("captured accepted wrapper text parses");
            assert_eq!(
                kind.as_str(),
                row["result"].as_str().expect("captured parse result"),
                "accepted parse row {text:?} matches"
            );
        } else {
            let error: String =
                parse_wrapper_kind(text).expect_err("captured rejected wrapper text fails");
            assert_eq!(
                row["error"]["name"].as_str(),
                Some("WrapperSelectionError"),
                "captured error name documents the TypeScript error type"
            );
            assert_eq!(
                row["error"]["isWrapperSelectionError"].as_bool(),
                Some(true),
                "captured rejected row is a WrapperSelectionError"
            );
            assert_eq!(
                error,
                row["error"]["message"]
                    .as_str()
                    .expect("captured parse error message"),
                "rejected parse row {text:?} matches"
            );
        }
    }
    // What: create the disposable ELF,
    //       script,
    //       absent and directory layouts under one root.
    // Why:  verification reads real files and their failures name the same paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(elf); await mkdir(script); await mkdir(empty); await mkdir(join(directory, 'git'));
    // ```
    let fixture_root = fresh_fixture_root();
    let root: &Path = fixture_root.root.as_path();
    let elf: PathBuf = root.join("elf");
    let script: PathBuf = root.join("script");
    let empty: PathBuf = root.join("empty");
    let directory: PathBuf = root.join("directory").join("git");
    fs::create_dir_all(&elf).expect("the elf fixture directory is made");
    fs::create_dir_all(&script).expect("the script fixture directory is made");
    fs::create_dir_all(&empty).expect("the empty fixture directory is made");
    fs::create_dir_all(&directory).expect("the directory fixture git entry is made");
    fs::write(elf.join("git"), b"\x7FELF\0\0").expect("the fake ELF git is written");
    fs::write(script.join("git"), "#!/usr/bin/env node\n")
        .expect("the fake script git is written");
    // What: exercise every captured verification row.
    // Why:  accepted ELF reports the captured line and rejected layouts keep captured messages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of document.verify) { ... }
    // ```
    for row in document["verify"]
        .as_array()
        .expect("captured verify rows are an array")
    {
        let case_name: &str = row["name"].as_str().expect("captured verify case name");
        let bin: PathBuf = wrapper_case_bin(root, case_name);
        let accepted: bool = row["accepted"].as_bool().expect("accepted flag");
        if accepted {
            let line: String = verify_wrapper_executable(WrapperKind::Native, &bin)
                .await
                .expect("captured ELF wrapper verifies");
            assert_eq!(
                normalize_text(&line, root),
                row["result"].as_str().expect("captured verification line"),
                "accepted verify row {case_name} matches"
            );
        } else {
            let error: String = verify_wrapper_executable(WrapperKind::Native, &bin)
                .await
                .expect_err("captured rejected wrapper layout fails");
            assert_eq!(
                row["error"]["name"].as_str(),
                Some("WrapperSelectionError")
            );
            assert_eq!(
                row["error"]["isWrapperSelectionError"].as_bool(),
                Some(true)
            );
            assert_eq!(
                normalize_text(&error, root),
                row["error"]["message"]
                    .as_str()
                    .expect("captured verification error message"),
                "rejected verify row {case_name} matches"
            );
        }
    }
    // What: assert the captured fixture has parse rows beyond the four named unit cases.
    // Why:  extra escaped and whitespace rows exercise JSON string quoting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(document.parse.length).toBeGreaterThan(0);
    // ```
    let texts: Vec<String> = document["parse"]
        .as_array()
        .expect("parse rows")
        .iter()
        .map(|row| return row["text"].as_str().expect("parse text").to_owned())
        .collect();
    assert!(texts.iter().any(|text| return text.contains('\n')));
    assert!(!texts.is_empty());
}
