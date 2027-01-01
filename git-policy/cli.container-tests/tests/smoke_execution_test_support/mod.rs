//! What:
//!  Shared disposable fixture helpers for the release smoke execution integration tests.
//! Why:
//!  Every test needs a scratch folder under the package target,
//!  a committed fixture JSON document and a symlink to the native recorded answers helper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const root = await mkdtemp(join(scratchParent, 'git-policy-release-smoke-'));
//! ```

/// What:
///  Imports the shared fixture response record to write response files.
///  The sibling raw JSON map would repeat every camelCase field name.
/// Why:
///  The native helper and tests share one typed response schema.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedResponse = { ... };
/// ```
use git_policy_cli_container_tests::smoke_execution_fixture_response::RecordedResponse;
/// What:
///  Imports serde's JSON value for reading committed fixtures.
///  The sibling typed struct per fixture would duplicate the test harness;
///  `Value` serves the case list and nested expectations.
/// Why:
///  Tests compare nested JSON-shaped records without one struct per operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;
/// What:
///  Imports filesystem operations for fixture folders and response files.
///  The sibling `PathBuf` only names paths;
///  `fs` creates and writes them.
/// Why:
///  Tests materialize response files,
///  symlinks and archives in disposable folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  Imports `Path` and `PathBuf` for fixture and scratch paths.
///  The sibling `&str` cannot represent native paths cleanly;
///  `PathBuf` owns paths returned by helpers.
/// Why:
///  Every helper takes or returns native paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `fixture_root` returns the committed release smoke execution fixture folder.
///  `PathBuf` owns the joined path;
///  the sibling static `&str` cannot include the build-time manifest directory.
/// Why:
///  All three integration files read fixtures from one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(import.meta.dirname, 'fixtures/release-smoke-execution')
/// ```
pub fn fixture_root() -> PathBuf {
    // `join` builds the fixture folder from the package manifest directory.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("release-smoke-execution");
}

/// What:
///  `read_fixture` loads and parses one named fixture JSON file.
///  `&str` borrows the file name because it is only joined into the fixture path.
/// Why:
///  Each integration test reads one committed corpus file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(join(fixtureRoot, name), 'utf8'))
/// ```
pub fn read_fixture(name: &str) -> Value {
    // `join` locates the named file inside the fixture folder.
    let path: PathBuf = fixture_root().join(name);
    // `read_to_string` loads the fixture text or panics naming the path.
    let text: String =
        fs::read_to_string(path.as_path()).expect("release smoke execution fixture is readable");
    // Only the program's name in the usage line is translated.
    // The recorded text stays as the TypeScript printed it.
    let named: String = text.replace("usage: native-release-smoke.ts ", "usage: release_smoke ");
    // `from_str` parses the fixture JSON.
    return serde_json::from_str(named.as_str())
        .expect("release smoke execution fixture is valid JSON");
}

/// What:
///  `scratch_root` makes one disposable folder under the package target.
///  `prefix: &str` names the folder in error messages;
///  the returned `TempDir` owns cleanup.
/// Why:
///  Scratch never uses the system temporary directory and tests leave no folder behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = await mkdtemp(join(scratchParent, prefix));
/// ```
pub fn scratch_root(prefix: &str) -> tempfile::TempDir {
    // `join` builds the fixture base under the package target.
    let base: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("release-smoke-execution-fixtures");
    // `create_dir_all` makes the base once for all cases.
    fs::create_dir_all(base.as_path()).expect("fixture scratch base is created");
    // `tempdir_in` makes one unique folder under that base.
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("fixture scratch folder is created");
}

/// What:
///  `helper_program` returns the native recorded answers helper executable.
///  `PathBuf` owns the build-time path;
///  the sibling `&str` cannot hold the joined target location.
/// Why:
///  Fixture tests symlink or copy this helper into disposable programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.execPath
/// ```
pub fn helper_program() -> PathBuf {
    // `env!` embeds Cargo's path to this package's helper binary.
    return PathBuf::from(env!("CARGO_BIN_EXE_smoke_execution_recorded_answers"));
}

/// What:
///  `write_response` writes one typed response JSON beside a fixture program.
///  `&Path` borrows the destination and `&RecordedResponse` borrows the behavior because writing only reads both.
/// Why:
///  The native helper loads its behavior from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, JSON.stringify(response, null, 2) + '\n');
/// ```
pub fn write_response(
    path: &Path,
    response: &RecordedResponse,
) {
    if let Some(parent) = path.parent() {
        // `create_dir_all` makes the response file's folder.
        fs::create_dir_all(parent).expect("response parent folder is created");
    }
    // `to_string_pretty` formats the typed response as indented JSON.
    let mut text: String =
        serde_json::to_string_pretty(response).expect("response serializes as JSON");
    // `push` ends the file with a newline.
    text.push('\n');
    // `write` stores the response file bytes.
    fs::write(path, text.as_bytes()).expect("response file is written");
}

/// What:
///  `symlink_helper` points one fixture program name at the native helper.
///  `folder: &Path` borrows the program folder and `name: &str` the started name;
///  the returned `PathBuf` owns the link path.
/// Why:
///  The helper reads its response beside the invoked symlink and answers under
///  that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await symlink(helper, join(folder, name));
/// ```
pub fn symlink_helper(
    folder: &Path,
    name: &str,
) -> PathBuf {
    // `create_dir_all` makes the fixture program folder.
    fs::create_dir_all(folder).expect("fixture program folder is created");
    // `join` names the link path that the helper is invoked through.
    let program_path: PathBuf = folder.join(name);
    // `symlink` creates the link from the program path to the native helper.
    std::os::unix::fs::symlink(helper_program(), program_path.as_path())
        .expect("fixture program links to the native helper");
    // `program_path` is the path tests start.
    return program_path;
}

/// What:
///  `string_list` converts a JSON string array into owned strings.
///  `&Value` borrows the fixture value;
///  the sibling direct `as_array` chain repeats the shape checks.
/// Why:
///  Arguments,
///  filters and notices are fixture string arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as string[]
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    // `as_array` checks the array shape.
    let items: &Vec<Value> = value.as_array().expect("fixture string list is an array");
    // `Vec::new` collects the owned strings.
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        // `as_str` requires each item to be text.
        strings.push(
            item.as_str()
                .expect("fixture list item is a string")
                .to_owned(),
        );
    }
    // `strings` holds the decoded list in order.
    return strings;
}
