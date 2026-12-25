//! What:
//!  Tests for the `shell-path` rule kind:
//!  ordered relative checkout paths,
//!  shell quoting for hostile folder names,
//!  refusal of names PATH cannot carry,
//!  identical generated files across checkouts,
//!  drift and convergence.
//! Why:
//!  The generated bash and fish files are loaded by real shells,
//!  so the tests source them with bash and fish and compare the resulting PATH.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('shell-path', () => { it('appends quoted folders', () => { ... }); });
//! ```

use crate::run::RunMode;
use crate::test_support::{
    count_code,
    read_text,
    run_config,
    scratch_dir,
    write_files,
};
use std::fs;
use std::path::Path;
use std::process::Command;

/// Repo-relative path of the launcher declaration the rule reads.
const DECLARATION: &str = "package/environment/launcher/repository-declaration.json";
/// Repo-relative path of the generated bash file.
const BASH_OUTPUT: &str = ".cache/path.bash";
/// Repo-relative path of the generated fish file.
const FISH_OUTPUT: &str = ".cache/path.fish";

/// Check mode with no expected directory.
fn check() -> RunMode {
    return RunMode::Check {
        expected_dir: None,
    };
}

/// The `shell-path` rule config every test drives.
fn config_text() -> &'static str {
    return r#"{"rules": [{"kind": "shell-path", "id": "shell-path",
        "declaration": "package/environment/launcher/repository-declaration.json",
        "directories": ["package/*/*/node_modules/.bin"],
        "bashOutput": ".cache/path.bash",
        "fishOutput": ".cache/path.fish"}]}"#;
}

/// Write the launcher declaration with the given `pathEntries`.
fn write_declaration(
    root: &Path,
    entries: &[&str],
) {
    let entries_json = serde_json::to_string(entries).expect("path entries serialize");
    let text = format!("{{\"pathEntries\":{entries_json},\"variables\":{{}}}}");
    write_files(root, &[(DECLARATION, &text)]);
}

/// Write a committed package manifest for one package folder.
fn write_package(
    root: &Path,
    package_dir: &str,
) {
    let manifest = format!("{package_dir}/package.json");
    write_files(root, &[(&manifest, "{}\n")]);
}

/// The absolute path of a repo-relative path under `root` as text.
fn absolute(
    root: &Path,
    relative: &str,
) -> String {
    return root
        .join(relative)
        .to_str()
        .expect("the fixture path is UTF-8")
        .to_string();
}

/// Source the generated bash file twice in a clean bash and return PATH.
fn bash_path(root: &Path) -> String {
    let script = root.join(BASH_OUTPUT);
    let output = Command::new("bash")
        .args([
            "--noprofile",
            "--norc",
            "-c",
            r#"export PATH=/usr/bin:/bin; . "$1"; . "$1"; printf '%s' "$PATH""#,
            "bash",
        ])
        .arg(&script)
        .env("HOME", root)
        .output()
        .expect("bash starts");
    assert!(
        output.status.success(),
        "bash failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8(output.stdout).expect("bash PATH is UTF-8");
}

/// Source the generated fish file twice in a clean fish and return PATH.
fn fish_path(root: &Path) -> String {
    let script = root.join(FISH_OUTPUT);
    let output = Command::new("fish")
        .args([
            "--no-config",
            "-c",
            "set -gx PATH /usr/bin /bin; source $argv[1]; source $argv[1]; printf '%s' (string join : $PATH)",
            "--",
        ])
        .arg(&script)
        .env("HOME", root)
        .env("XDG_CONFIG_HOME", root.join(".config"))
        .env("XDG_DATA_HOME", root.join(".local/share"))
        .output()
        .expect("fish starts");
    assert!(
        output.status.success(),
        "fish failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8(output.stdout).expect("fish PATH is UTF-8");
}

#[test]
fn shell_path_quotes_hostile_folder_names_for_bash_and_fish() {
    let names = [
        "with space",
        "single'quote",
        "double\"quote",
        "dollar$sign",
        "back\\slash",
        "star*name",
    ];
    for name in names {
        let dir = scratch_dir();
        let package_dir = format!("package/a/{name}");
        let relative = format!("{package_dir}/node_modules/.bin");
        let tool = format!("{relative}/tool");
        write_files(dir.path(), &[(&tool, "x")]);
        write_package(dir.path(), &package_dir);
        write_declaration(dir.path(), &[]);
        let (code, events) = run_config(dir.path(), config_text(), RunMode::Write);
        assert_eq!(code, 0, "folder {name:?}: {events:?}");
        let expected = format!("/usr/bin:/bin:{}", absolute(dir.path(), &relative));
        assert_eq!(
            bash_path(dir.path()),
            expected,
            "generated bash for {name:?}"
        );
        assert_eq!(
            fish_path(dir.path()),
            expected,
            "generated fish for {name:?}"
        );
        let bash_text = read_text(dir.path(), BASH_OUTPUT);
        let fish_text = read_text(dir.path(), FISH_OUTPUT);
        let root_text = dir.path().to_str().expect("the fixture root is UTF-8");
        assert!(
            !bash_text.contains(root_text),
            "bash for {name:?} holds the checkout root: {bash_text:?}"
        );
        assert!(
            !fish_text.contains(root_text),
            "fish for {name:?} holds the checkout root: {fish_text:?}"
        );
        for forbidden in ["jq", "sed", "grep", "awk"] {
            assert!(
                !bash_text.contains(forbidden),
                "bash for {name:?} mentions {forbidden}: {bash_text:?}"
            );
            assert!(
                !fish_text.contains(forbidden),
                "fish for {name:?} mentions {forbidden}: {fish_text:?}"
            );
        }
        assert!(
            !bash_text.contains("=~"),
            "bash for {name:?} holds a regular expression: {bash_text:?}"
        );
        assert!(
            !fish_text.contains("string match"),
            "fish for {name:?} holds string match: {fish_text:?}"
        );
    }
}

#[test]
fn shell_path_refuses_names_path_cannot_carry_and_names_them() {
    let names = ["colon:name", "line\nbreak"];
    for name in names {
        let dir = scratch_dir();
        let package_dir = format!("package/a/{name}");
        let relative = format!("{package_dir}/node_modules/.bin");
        write_package(dir.path(), &package_dir);
        write_declaration(dir.path(), &[]);
        let (code, events) = run_config(dir.path(), config_text(), RunMode::Write);
        assert_eq!(code, 1, "{name:?}: {events:?}");
        assert_eq!(
            count_code(&events, "path-entry-unrepresentable"),
            1,
            "{name:?}: {events:?}"
        );
        let finding = events
            .iter()
            .find(|event| return event.code == "path-entry-unrepresentable")
            .expect("the refusal names its code");
        let expected_path = absolute(dir.path(), &relative);
        assert!(
            finding.message.contains(&expected_path),
            "message {:?} names {:?}",
            finding.message,
            expected_path
        );
        assert!(!dir.path().join(BASH_OUTPUT).exists());
        assert!(!dir.path().join(FISH_OUTPUT).exists());
    }
}

#[test]
fn shell_path_keeps_declaration_order_then_sorted_package_dirs() {
    let dir = scratch_dir();
    write_files(
        dir.path(),
        &[
            (".cache/second/tool", "x"),
            (".cache/first/tool", "x"),
            ("package/b/pkg/node_modules/.bin/tool", "x"),
            ("package/a/pkg/node_modules/.bin/tool", "x"),
        ],
    );
    fs::create_dir_all(dir.path().join(".cache/empty")).expect("the empty directory is creatable");
    write_package(dir.path(), "package/a/pkg");
    write_package(dir.path(), "package/b/pkg");
    write_package(dir.path(), "package/c/pkg");
    write_declaration(
        dir.path(),
        &[
            ".cache/second",
            ".cache/missing",
            ".cache/empty",
            ".cache/first",
        ],
    );
    let (code, events) = run_config(dir.path(), config_text(), RunMode::Write);
    assert_eq!(code, 0, "{events:?}");
    let bash_text = read_text(dir.path(), BASH_OUTPUT);
    let fish_text = read_text(dir.path(), FISH_OUTPUT);
    let root_text = dir.path().to_str().expect("the fixture root is UTF-8");
    assert!(!bash_text.contains(root_text), "{bash_text}");
    assert!(!fish_text.contains(root_text), "{fish_text}");
    assert!(bash_text.contains(".cache/missing"), "{bash_text}");
    assert!(fish_text.contains(".cache/missing"), "{fish_text}");
    assert!(
        bash_text.contains("package/c/pkg/node_modules/.bin"),
        "{bash_text}"
    );
    assert!(
        fish_text.contains("package/c/pkg/node_modules/.bin"),
        "{fish_text}"
    );
    let expected_paths = [
        ".cache/second",
        ".cache/empty",
        ".cache/first",
        "package/a/pkg/node_modules/.bin",
        "package/b/pkg/node_modules/.bin",
    ];
    let expected_absolute: Vec<String> = expected_paths
        .iter()
        .map(|relative| return absolute(dir.path(), relative))
        .collect();
    let expected = format!("/usr/bin:/bin:{}", expected_absolute.join(":"));
    assert_eq!(bash_path(dir.path()), expected);
    assert_eq!(fish_path(dir.path()), expected);
    let (clean_code, clean_events) = run_config(dir.path(), config_text(), check());
    assert_eq!(clean_code, 0, "{clean_events:?}");
    write_declaration(dir.path(), &[".cache/first", ".cache/second"]);
    let (drift_code, drift_events) = run_config(dir.path(), config_text(), check());
    assert_eq!(drift_code, 1, "{drift_events:?}");
    assert!(
        count_code(&drift_events, "drift-content") >= 1,
        "{drift_events:?}"
    );
    let (rewrite_code, rewrite_events) = run_config(dir.path(), config_text(), RunMode::Write);
    assert_eq!(rewrite_code, 0, "{rewrite_events:?}");
    let reordered = [
        ".cache/first",
        ".cache/second",
        "package/a/pkg/node_modules/.bin",
        "package/b/pkg/node_modules/.bin",
    ];
    let reordered_absolute: Vec<String> = reordered
        .iter()
        .map(|relative| return absolute(dir.path(), relative))
        .collect();
    let expected_reordered = format!("/usr/bin:/bin:{}", reordered_absolute.join(":"));
    assert_eq!(bash_path(dir.path()), expected_reordered);
    assert_eq!(fish_path(dir.path()), expected_reordered);
}

#[test]
fn shell_path_generates_the_same_files_and_skips_missing_folders_in_every_checkout() {
    let parent = scratch_dir();
    let left = parent.path().join("checkout-left");
    let right = parent.path().join("checkout with space");
    write_files(
        &left,
        &[
            (".cache/bin/tool", "x"),
            ("package/a/pkg/node_modules/.bin/tool", "x"),
        ],
    );
    write_package(&left, "package/a/pkg");
    write_declaration(&left, &[".cache/bin", ".cache/missing"]);
    write_package(&right, "package/a/pkg");
    write_declaration(&right, &[".cache/bin", ".cache/missing"]);
    let (left_code, left_events) = run_config(&left, config_text(), RunMode::Write);
    assert_eq!(left_code, 0, "{left_events:?}");
    let (right_code, right_events) = run_config(&right, config_text(), RunMode::Write);
    assert_eq!(right_code, 0, "{right_events:?}");
    assert_eq!(
        read_text(&left, BASH_OUTPUT),
        read_text(&right, BASH_OUTPUT)
    );
    assert_eq!(
        read_text(&left, FISH_OUTPUT),
        read_text(&right, FISH_OUTPUT)
    );
    let left_expected = format!(
        "/usr/bin:/bin:{}:{}",
        absolute(&left, ".cache/bin"),
        absolute(&left, "package/a/pkg/node_modules/.bin"),
    );
    assert_eq!(bash_path(&left), left_expected);
    assert_eq!(fish_path(&left), left_expected);
    assert_eq!(bash_path(&right), "/usr/bin:/bin");
    assert_eq!(fish_path(&right), "/usr/bin:/bin");
}

#[test]
fn shell_path_writes_usable_files_when_no_directory_exists() {
    let dir = scratch_dir();
    write_declaration(dir.path(), &[]);
    let (code, events) = run_config(dir.path(), config_text(), RunMode::Write);
    assert_eq!(code, 0, "{events:?}");
    assert_eq!(bash_path(dir.path()), "/usr/bin:/bin");
    assert_eq!(fish_path(dir.path()), "/usr/bin:/bin");
    let bash_text = read_text(dir.path(), BASH_OUTPUT);
    assert!(bash_text.contains("export PATH"));
    assert!(bash_text.contains("BASH_SOURCE[0]"));
    let fish_text = read_text(dir.path(), FISH_OUTPUT);
    assert!(fish_text.contains("status dirname"));
}

#[test]
fn shell_path_reports_missing_and_malformed_declarations() {
    let dir = scratch_dir();
    let (missing_code, missing_events) = run_config(dir.path(), config_text(), RunMode::Write);
    assert_eq!(missing_code, 1, "{missing_events:?}");
    assert_eq!(
        count_code(&missing_events, "input-missing"),
        1,
        "{missing_events:?}"
    );
    let bad = r#"{"pathEntries": ["../outside"], "variables": {}}"#;
    write_files(dir.path(), &[(DECLARATION, bad)]);
    let (unsafe_code, unsafe_events) = run_config(dir.path(), config_text(), RunMode::Write);
    assert_eq!(unsafe_code, 1, "{unsafe_events:?}");
    assert_eq!(
        count_code(&unsafe_events, "declaration-invalid"),
        1,
        "{unsafe_events:?}"
    );
    let malformed = "not json";
    write_files(dir.path(), &[(DECLARATION, malformed)]);
    let (syntax_code, syntax_events) = run_config(dir.path(), config_text(), RunMode::Write);
    assert_eq!(syntax_code, 1, "{syntax_events:?}");
    assert_eq!(
        count_code(&syntax_events, "declaration-invalid"),
        1,
        "{syntax_events:?}"
    );
}
