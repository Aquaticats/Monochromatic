//! What:
//!  Running the built split remaining-rounds binary for one captured CLI case.
//! Why:
//!  The executable's refusals and fixture paths must match the captured
//!  TypeScript command output without Node or a host linter.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const outcome = await runCommand({ command: process.execPath, args: ['--repository', root] });
//! ```

use serde_json::Value;
use std::path::PathBuf;

use super::fixture_tree::{
    materialize_case,
    read_fixture_json,
    scratch_parent,
};
use super::normalization::{
    compare_text,
    normalize_string,
};

/// What:
///  Run the built command binary for one captured CLI case.
/// Why:
///  Each refusal and fixture path is compared byte for byte with the captured TypeScript outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await runCommand({ command: process.execPath, args: ['--repository', root] });
/// ```
pub fn check_cli_case(case_name: &str) {
    let document: Value = read_fixture_json("cli-cases.json");
    let cases = document["cases"].as_array().expect("cli cases are a list");
    let case: &Value = cases
        .iter()
        .find(|one| return one["name"].as_str() == Some(case_name))
        .expect("cli case is present");
    let mut fixture: Option<(tempfile::TempDir, PathBuf)> = None;
    let mut root_text: Option<String> = None;
    if let Some(case_tree) = case.get("case").and_then(Value::as_str) {
        let (temporary, root, _tree_case) = materialize_case(case_tree);
        root_text = Some(root.to_string_lossy().into_owned());
        fixture = Some((temporary, root));
    }
    let scratch: Option<tempfile::TempDir> = match fixture {
        Some(_) => None,
        None => Some(
            tempfile::Builder::new()
                .prefix("split-remaining-command-cli-")
                .tempdir_in(scratch_parent())
                .expect("disposable cli directory is created"),
        ),
    };
    let base_dir: PathBuf = match &fixture {
        Some((temporary, _root)) => temporary.path().to_path_buf(),
        None => scratch
            .as_ref()
            .expect("scratch directory stands")
            .path()
            .to_path_buf(),
    };
    let empty_bin: PathBuf = base_dir.join("empty-bin");
    let home: PathBuf = base_dir.join("home");
    let runtime: PathBuf = base_dir.join("xdg");
    let tmp: PathBuf = base_dir.join("tmp");
    for folder in [&empty_bin, &home, &runtime, &tmp] {
        std::fs::create_dir_all(folder.as_path()).expect("cli scratch folder is created");
    }
    let root_path: Option<&std::path::Path> = fixture
        .as_ref()
        .map(|(_temporary, root)| return root.as_path());
    let argv: Vec<String> = match &root_text {
        Some(text) => case["argv"]
            .as_array()
            .expect("argv is a list")
            .iter()
            .map(|item| {
                return item
                    .as_str()
                    .expect("argv item is text")
                    .replace("<root>", text.as_str());
            })
            .collect(),
        None => case["argv"]
            .as_array()
            .expect("argv is a list")
            .iter()
            .map(|item| return item.as_str().expect("argv item is text").to_string())
            .collect(),
    };
    let cwd: PathBuf = match case["cwd"].as_str().expect("cwd kind is text") {
        "parent" => root_path
            .expect("parent cwd has a fixture root")
            .parent()
            .expect("fixture root has a parent")
            .to_path_buf(),
        "repo" => match root_path {
            Some(path) => path.to_path_buf(),
            None => base_dir.clone(),
        },
        other => panic!("unknown cwd kind {other}"),
    };
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_read_remaining_rounds"))
        .args(argv.as_slice())
        .current_dir(cwd.as_path())
        .env_clear()
        .env("PATH", empty_bin.as_os_str())
        .env("HOME", home.as_os_str())
        .env("XDG_RUNTIME_DIR", runtime.as_os_str())
        .env("TMPDIR", tmp.as_os_str())
        .output()
        .expect("read_remaining_rounds binary runs");
    let expected: &Value = &case["expected"];
    assert_eq!(
        output.status.code(),
        expected["status"].as_i64().map(|value| return value as i32),
        "cli case {case_name} status"
    );
    let stdout: String = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    let stderr: String = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    let normalized_stdout: String = match &root_text {
        Some(text) => normalize_string(stdout.as_str(), text.as_str()),
        None => stdout,
    };
    let normalized_stderr: String = match &root_text {
        Some(text) => normalize_string(stderr.as_str(), text.as_str()),
        None => stderr,
    };
    compare_text(
        normalized_stdout.as_str(),
        expected["stdout"]
            .as_str()
            .expect("expected stdout is text"),
        &format!("cli case {case_name} stdout"),
    );
    compare_text(
        normalized_stderr.as_str(),
        expected["stderr"]
            .as_str()
            .expect("expected stderr is text"),
        &format!("cli case {case_name} stderr"),
    );
    drop(fixture);
    drop(scratch);
}
