//! What:
//!  Tests for the `shell-path` rule kind:
//!  ordered relative checkout paths put ahead of the inherited PATH,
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
//! describe('shell-path', () => { it('prepends quoted folders', () => { ... }); });
//! ```

use crate::kind_shell_path::AGENT_MARKERS;
use crate::run::RunMode;
use crate::test_support::{
    count_code,
    read_text,
    run_config,
    scratch_dir,
    write_files,
};
use std::fs;
/// What:
///     `PermissionsExt` adds `from_mode` to `Permissions` on Unix.
/// Why:
///      A fixture stand-in program must carry the executable bit so a real shell runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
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

/// What:
///     Write one executable stand-in program under `root`.
/// Why:
///      A real shell finds it with `command -v` and reports its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeExecutable(root: string, relative: string): void { writeFileSync(...); chmodSync(..., 0o755); }
/// ```
fn write_executable(
    root: &Path,
    relative: &str,
) {
    write_files(root, &[(relative, "#!/bin/sh\nexit 0\n")]);
    let permissions = fs::Permissions::from_mode(0o755);
    fs::set_permissions(root.join(relative), permissions)
        .expect("the fixture stand-in is executable");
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

/// Remove every agent marker from a test shell's inherited environment.
fn unset_agent_markers(command: &mut Command) {
    for name in AGENT_MARKERS {
        command.env_remove(name);
    }
}

/// Source the generated bash file twice in a clean bash and return PATH.
fn bash_path(root: &Path) -> String {
    let script = root.join(BASH_OUTPUT);
    let mut command = Command::new("bash");
    command
        .args([
            "--noprofile",
            "--norc",
            "-c",
            r#"export PATH=/usr/bin:/bin; . "$1"; . "$1"; printf '%s' "$PATH""#,
            "bash",
        ])
        .arg(&script)
        .env("HOME", root);
    unset_agent_markers(&mut command);
    let output = command.output().expect("bash starts");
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
    let mut command = Command::new("fish");
    command
        .args([
            "--no-config",
            "-c",
            "set -gx PATH /usr/bin /bin; source $argv[1]; source $argv[1]; printf '%s' (string join : $PATH)",
            "--",
        ])
        .arg(&script)
        .env("HOME", root)
        .env("XDG_CONFIG_HOME", root.join(".config"))
        .env("XDG_DATA_HOME", root.join(".local/share"));
    unset_agent_markers(&mut command);
    let output = command.output().unwrap_or_else(|error| {
        panic!("fish is required by the shell-path tests, but starting fish failed: {error}")
    });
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

/// The shortest path of one started shell,
/// with marker optionally set.
fn started_shell_output(
    shell: &str,
    home: &Path,
    system_path: &str,
    marker: Option<&str>,
) -> String {
    let mut command = Command::new(shell);
    let query = "command -v cargo; command -v pnpm; command -v rg; command -v only-shadow; printf 'PATH=%s\n' \"$PATH\"";
    if shell == "bash" {
        let rcfile = home.join(".bashrc");
        command.args([
            "--noprofile",
            "--rcfile",
            rcfile.to_str().expect("fixture rcfile is UTF-8"),
            "-i",
            "-c",
            query,
        ]);
    } else if shell == "fish" {
        let config = home.join(".config/fish/config.fish");
        let fish_query = format!("source \"{}\"; {query}", config.display());
        command.args(["--no-config", "-i", "--command", &fish_query]);
    } else {
        panic!("unsupported test shell {shell}");
    }
    command
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("PATH", system_path)
        .env("TERM", "dumb");
    unset_agent_markers(&mut command);
    if let Some(name) = marker {
        command.env(name, "1");
    }
    let output = command.output().unwrap_or_else(|error| {
        panic!("{shell} is required by the shell-path tests, but starting it failed: {error}")
    });
    assert!(
        output.status.success(),
        "{shell} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8(output.stdout).expect("shell output is UTF-8");
}

/// What:
///  An agent's shell in a checkout that holds none of the folders named to stand first.
/// Why:
///  An empty entry in PATH names the folder the shell stands in,
///  so a program lying in a project folder would run instead of the real one.
///  A fresh checkout has no shadow folders yet,
///  so this is the first thing an agent meets there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('PATH gets no empty entry when no folder to prepend exists', () => { ... });
/// ```
#[test]
fn shell_path_gives_an_agent_no_empty_entry_when_no_folder_to_prepend_exists() {
    let dir = scratch_dir();
    write_package(dir.path(), "package/a/pkg");
    write_files(
        dir.path(),
        &[(
            DECLARATION,
            r#"{"pathEntries":[".cache/search-shadow-bin",".cache/cargo-shadow-bin"],"shellPathPrepend":[".cache/search-shadow-bin",".cache/cargo-shadow-bin"],"variables":{}}"#,
        )],
    );
    let (code, events) = run_config(dir.path(), config_text(), RunMode::Write);
    assert_eq!(code, 0, "{events:?}");
    let home = dir.path().join("home");
    let bashrc = format!(". \"{}\"\n", absolute(dir.path(), BASH_OUTPUT));
    let fish_config = format!("source \"{}\"\n", absolute(dir.path(), FISH_OUTPUT));
    write_files(
        dir.path(),
        &[
            ("home/.bashrc", &bashrc),
            ("home/.config/fish/config.fish", &fish_config),
        ],
    );
    for shell in ["bash", "fish"] {
        for marker in [Some("CLAUDECODE"), None] {
            let said = started_shell_output(shell, &home, "/usr/bin:/bin", marker);
            let (_lines, path) = said.rsplit_once("PATH=").expect("PATH line");
            assert_eq!(path.trim_end(), "/usr/bin:/bin", "{shell} with {marker:?}");
        }
    }
}

#[test]
fn shell_path_puts_declaration_entries_before_inherited_path_in_a_started_shell() {
    let dir = scratch_dir();
    write_executable(dir.path(), "system-bin/cargo");
    write_executable(dir.path(), "system-bin/pnpm");
    write_executable(dir.path(), "system-bin/rg");
    write_executable(dir.path(), ".cache/search-shadow-bin/rg");
    write_executable(dir.path(), ".cache/pnpm-shadow-bin/pnpm");
    write_executable(dir.path(), ".cache/cargo-shadow-bin/cargo");
    write_executable(dir.path(), ".cache/after-bin/rg");
    write_package(dir.path(), "package/a/pkg");
    write_files(
        dir.path(),
        &[(
            DECLARATION,
            r#"{"pathEntries":[".cache/search-shadow-bin",".cache/pnpm-shadow-bin",".cache/cargo-shadow-bin",".cache/after-bin"],"shellPathPrepend":[".cache/search-shadow-bin",".cache/pnpm-shadow-bin",".cache/cargo-shadow-bin"],"variables":{}}"#,
        )],
    );
    let (code, events) = run_config(dir.path(), config_text(), RunMode::Write);
    assert_eq!(code, 0, "{events:?}");
    let bash_script = absolute(dir.path(), BASH_OUTPUT);
    let fish_script = absolute(dir.path(), FISH_OUTPUT);
    let home = dir.path().join("home");
    let bash_profile = format!(". \"{}\"\n", home.join(".bashrc").display());
    let bashrc = format!(". \"{bash_script}\"\n. \"{bash_script}\"\n");
    let fish_config = format!("source \"{fish_script}\"\nsource \"{fish_script}\"\n");
    write_files(
        dir.path(),
        &[
            ("home/.bash_profile", &bash_profile),
            ("home/.bashrc", &bashrc),
            ("home/.config/fish/config.fish", &fish_config),
        ],
    );
    write_executable(dir.path(), ".cache/search-shadow-bin/only-shadow");
    let shadow_dirs = [
        absolute(dir.path(), ".cache/search-shadow-bin"),
        absolute(dir.path(), ".cache/pnpm-shadow-bin"),
        absolute(dir.path(), ".cache/cargo-shadow-bin"),
    ];
    let system_path = format!("{}:/usr/bin:/bin", absolute(dir.path(), "system-bin"));
    let system_path_with_shadows = format!("{}:{}", system_path, shadow_dirs.join(":"));
    let expected = format!(
        "{}\n{}\n{}\n{}\n",
        absolute(dir.path(), ".cache/cargo-shadow-bin/cargo"),
        absolute(dir.path(), ".cache/pnpm-shadow-bin/pnpm"),
        absolute(dir.path(), ".cache/search-shadow-bin/rg"),
        absolute(dir.path(), ".cache/search-shadow-bin/only-shadow"),
    );
    let expected_system = format!(
        "{}\n{}\n{}\n{}\n",
        absolute(dir.path(), "system-bin/cargo"),
        absolute(dir.path(), "system-bin/pnpm"),
        absolute(dir.path(), "system-bin/rg"),
        absolute(dir.path(), ".cache/search-shadow-bin/only-shadow"),
    );
    for shell in ["bash", "fish"] {
        let with_marker = started_shell_output(shell, &home, &system_path, Some("CLAUDECODE"));
        let (with_lines, with_path) = with_marker.rsplit_once("PATH=").expect("PATH line");
        assert_eq!(with_lines, expected, "{shell} with marker");
        let with_entries: Vec<&str> = with_path.trim_end().split(':').collect();
        assert_eq!(&with_entries[..3], shadow_dirs, "{shell} with marker front");
        for shadow in &shadow_dirs {
            assert_eq!(
                with_entries
                    .iter()
                    .filter(|entry| return *entry == shadow)
                    .count(),
                1,
                "{shell} with marker once: {shadow}"
            );
        }
        let without_marker = started_shell_output(shell, &home, &system_path, None);
        let (without_lines, without_path) = without_marker.rsplit_once("PATH=").expect("PATH line");
        assert_eq!(without_lines, expected_system, "{shell} without marker");
        let without_entries: Vec<&str> = without_path.trim_end().split(':').collect();
        assert_eq!(
            without_entries[0],
            absolute(dir.path(), "system-bin"),
            "{shell} without marker system first"
        );
        for shadow in &shadow_dirs {
            assert_eq!(
                without_entries
                    .iter()
                    .filter(|entry| return *entry == shadow)
                    .count(),
                1,
                "{shell} without marker once: {shadow}"
            );
        }
        let already_at_end =
            started_shell_output(shell, &home, &system_path_with_shadows, Some("CLAUDECODE"));
        let (already_lines, already_path) = already_at_end.rsplit_once("PATH=").expect("PATH line");
        assert_eq!(already_lines, expected, "{shell} already at end");
        let already_entries: Vec<&str> = already_path.trim_end().split(':').collect();
        assert_eq!(
            &already_entries[..3],
            shadow_dirs,
            "{shell} already at end front"
        );
        for shadow in &shadow_dirs {
            assert_eq!(
                already_entries
                    .iter()
                    .filter(|entry| return *entry == shadow)
                    .count(),
                1,
                "{shell} already at end once: {shadow}"
            );
        }
    }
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
    let bad_prepends = [
        r#"{"pathEntries":[],"shellPathPrepend":"x","variables":{}}"#,
        r#"{"pathEntries":[],"shellPathPrepend":[1],"variables":{}}"#,
        r#"{"pathEntries":[],"shellPathPrepend":["../outside"],"variables":{}}"#,
        r#"{"pathEntries":[".cache/bin"],"shellPathPrepend":[".cache/other"],"variables":{}}"#,
    ];
    for bad_declaration in bad_prepends {
        write_files(dir.path(), &[(DECLARATION, bad_declaration)]);
        let (code, events) = run_config(dir.path(), config_text(), RunMode::Write);
        assert_eq!(code, 1, "{bad_declaration}: {events:?}");
        assert_eq!(
            count_code(&events, "declaration-invalid"),
            1,
            "{bad_declaration}: {events:?}"
        );
    }
}
