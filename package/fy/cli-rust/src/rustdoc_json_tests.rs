//! What:
//!     Controls for reading rustdoc JSON and its format version.
//! Why:
//!     A version mismatch must fail naming both versions and both fixes before full parsing or a list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rustdoc-json.test.ts: write small JSON boundary files and check the reader errors
//! ```

/// What:
///     Every item in `rustdoc_json.rs`.
/// Why:
///     The controls call `read_rustdoc_crate` and the command runner directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as rustdocJson from './rustdoc_json.ts';
/// ```
use super::*;
/// What:
///     `fs` writes the boundary JSON text into each disposable file.
/// Why:
///     The reader opens files from disk rather than taking text directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Builder` and `TempDir` create a disposable folder for each boundary JSON file.
/// Why:
///     The reader takes a real file path and its errors name that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     Creates a disposable folder under this package's build target.
/// Why:
///     Boundary JSON files are written in a folder that is deleted at the end of the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureFolder(label: string): TempDir {
///   return mkdtempSync(join(targetDir, `rust-cli-fy-${label}-`));
/// }
/// ```
fn fixture_folder(label: &str) -> TempDir {
    // The package target folder exists during a Cargo test run.
    let target_directory: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&target_directory).expect("create the package target folder");
    // `TempDir` makes a unique folder with this label.
    let prefix: String = format!("rust-cli-fy-{label}-");
    // `tempdir_in` creates the folder and removes it when the returned guard drops.
    return Builder::new()
        .prefix(&prefix)
        .tempdir_in(&target_directory)
        .expect("make the fixture folder");
}

/// What:
///     Writes boundary JSON text to a file in a disposable folder and returns both guards.
/// Why:
///     The reader checks the file bytes and names the file in its errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsonFile(label: string, content: string): { folder: TempDir; path: string }
/// ```
fn json_file(
    label: &str,
    content: &str,
) -> (TempDir, PathBuf) {
    // The folder is returned beside the path so it lives until the assertions finish.
    let folder: TempDir = fixture_folder(label);
    // The fixture file sits directly in the disposable folder.
    let path: PathBuf = folder.path().join("rustdoc.json");
    fs::write(&path, content).expect("write the boundary JSON file");
    // `(folder, path)` returns the folder guard and file path together.
    return (folder, path);
}

/// What:
///     Checks that a different format_version reports both versions and both fixes before full parsing.
/// Why:
///     The minimal made-up boundary input has no crate fields,
///     so reaching the mismatch message proves the version was read before full deserialization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const error = catch(() => readRustdocCrate(pathWithFormat999));
/// expect(error.message).toContain('999');
/// expect(error.message).toContain('FORMAT_VERSION 61');
/// expect(error.message).toContain('rustdoc-types dependency');
/// expect(error.message).toContain('nightly toolchain');
/// ```
#[test]
fn a_format_version_mismatch_names_both_versions_and_both_fixes() {
    // This made-up boundary input stands for no program's output: it only supplies format_version.
    let content: String = String::from("{\"format_version\":999}");
    // `json_file` stores the input and returns its disposable folder and path.
    let (_folder, path) = json_file("format-mismatch", &content);
    // `expect_err` turns the refused read into the error the command will print.
    let error = read_rustdoc_crate(&path).expect_err("a mismatched version is refused");
    // `to_string` formats the stored error message for the substring checks.
    let message: String = error.to_string();
    assert!(
        message.contains("format_version 999"),
        "the message names the JSON version: {message}"
    );
    assert!(
        message.contains(&format!("FORMAT_VERSION {FORMAT_VERSION}")),
        "the message names the crate format version: {message}"
    );
    assert!(
        message.contains("update the rustdoc-types dependency"),
        "the message names the dependency fix: {message}"
    );
    assert!(
        message.contains("select a nightly toolchain whose rustdoc emits format_version"),
        "the message names the toolchain fix: {message}"
    );
}

/// What:
///     Checks that matching versions with invalid crate fields report the serde parse error.
/// Why:
///     A matching format version must not be mistaken for a mismatch when the schema parse fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const error = catch(() => readRustdocCrate(pathWithVersion61AndNoCrate));
/// expect(error.message).toContain('cannot parse rustdoc JSON');
/// ```
#[test]
fn a_matching_version_with_invalid_crate_fields_reports_the_serde_error() {
    // This made-up boundary input supplies only the matching version and omits every crate field.
    let content: String = format!("{{\"format_version\":{FORMAT_VERSION}}}");
    // `json_file` stores the boundary input in a disposable folder.
    let (_folder, path) = json_file("matching-incomplete", &content);
    // `expect_err` returns the parse failure from the full crate deserializer.
    let error = read_rustdoc_crate(&path).expect_err("the incomplete crate document is refused");
    // `to_string` formats the message checked below.
    let message: String = error.to_string();
    assert!(
        message.contains("cannot parse rustdoc JSON"),
        "the message names the full parse failure: {message}"
    );
    assert!(
        message.contains("missing field"),
        "the message keeps serde's field error: {message}"
    );
}

/// What:
///     Checks that malformed JSON and a missing file each return their own open or probe error.
/// Why:
///     An unreadable file and a broken JSON document need distinct plain messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(catch(() => readRustdocCrate(malformed)).message).toContain('format_version');
/// expect(catch(() => readRustdocCrate(missing)).message).toContain('cannot open rustdoc JSON');
/// ```
#[test]
fn malformed_json_and_a_missing_file_are_reported() {
    // This made-up boundary input starts an object and stops, so the probe parser fails.
    let (_folder, malformed_path) = json_file("malformed-json", "{");
    // `expect_err` returns the probe parse failure.
    let malformed_error =
        read_rustdoc_crate(&malformed_path).expect_err("malformed JSON is refused");
    assert!(
        malformed_error
            .to_string()
            .contains("cannot read the format_version of rustdoc JSON")
    );
    // A path in the same disposable folder was never written.
    let missing_path: PathBuf = _folder.path().join("missing.json");
    // `expect_err` returns the file open failure.
    let missing_error =
        read_rustdoc_crate(&missing_path).expect_err("a missing JSON file is refused");
    assert!(
        missing_error
            .to_string()
            .contains("cannot open rustdoc JSON")
    );
}

/// What:
///     Checks that starting a missing command reports the manifest and spawn failure.
/// Why:
///     A Cargo command that cannot start needs a plain error instead of a panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const error = catch(() => runRustdocCommand(spawn('/missing/cargo'), manifest));
/// expect(error.message).toContain('cannot start cargo to build rustdoc JSON');
/// ```
#[test]
fn starting_a_missing_cargo_command_is_reported() {
    // The folder supplies a missing executable path and a manifest path for the message.
    let folder: TempDir = fixture_folder("missing-cargo");
    // `join` names a path that was never created.
    let missing_command: PathBuf = folder.path().join("missing-cargo");
    // The manifest path is only used in the error text.
    let manifest_path: PathBuf = folder.path().join("Cargo.toml");
    // `Command::new` prepares a command whose executable does not exist.
    let mut command: Command = Command::new(&missing_command);
    // `expect_err` returns the spawn failure.
    let error = run_rustdoc_command(&mut command, &manifest_path)
        .expect_err("starting a missing command fails");
    // `to_string` formats the stored error for substring checks.
    let message: String = error.to_string();
    assert!(
        message.contains("cannot start cargo to build rustdoc JSON"),
        "the message names the failed rustdoc start: {message}"
    );
    assert!(
        message.contains("Cargo.toml"),
        "the message names the manifest: {message}"
    );
}
