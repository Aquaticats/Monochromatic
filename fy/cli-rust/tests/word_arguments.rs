//! What:
//!     Real-call controls for word types,
//!     hyphen-led words and unusual crate paths.
//! Why:
//!     The README lists every word type and promises dash-led words are taken as words;
//!     Cargo config values and path quoting must survive unusual folder names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // word-arguments.test.ts: spawn the built rust-cli-fy against fixture crates and paths
//! ```

use monochromatic_empty_home as _;

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     Every control needs a disposable crate and a real process invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// What:
///     `fs` writes hand-built fixture crates in unusual folders.
/// Why:
///     Path-boundary controls create crate folders with quotes,
///     braces and markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Fixture paths are joined and passed to the tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Output` holds a process's streams and status.
/// Why:
///     Every control asserts on stdout,
///     stderr and the exact exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { status: number | null; stdout: string; stderr: string }
/// ```
use std::process::Output;
/// What:
///     The shared fixture builders and process helper.
/// Why:
///     The controls use one fixture shape and one process helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './support/mod.ts';
/// ```
use support::{
    FAILURE_STATUS,
    SUCCESS_STATUS,
    fixture_folder,
    generate_lockfile,
    make_standalone_crate,
    make_standalone_crate_at,
    run_tool,
    run_tool_with_environment,
};

/// What:
///     Runs the tool with one UTF-8 fixture path converted to text.
/// Why:
///     Test fixture paths live under Cargo's UTF-8 target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(path: string): string { return path; }
/// ```
fn path_text(path: &Path) -> &str {
    // `to_str` succeeds for UTF-8 paths, which all Cargo target fixture paths are.
    return path.to_str().expect("the fixture path is UTF-8");
}

/// What:
///     Checks that every documented word type is converted from its word.
/// Why:
///     The README lists all supported types,
///     and the adapter must parse each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = runTool(folder, [manifest, 'all', ...words]);
/// expect(output.stdout).toBe(expectedLine);
/// ```
#[test]
fn all_documented_word_types_are_converted() {
    let source: &str = r#"pub fn all(
    borrowed: &str,
    path: &std::path::Path,
    owned: String,
    path_buf: std::path::PathBuf,
    yes: bool,
    letter: char,
    a: i8,
    b: i16,
    c: i32,
    d: i64,
    e: i128,
    f: isize,
    g: u8,
    h: u16,
    i: u32,
    j: u64,
    k: u128,
    l: usize,
    m: f32,
    n: f64,
) -> String {
    return format!(
        "{borrowed}|{}|{owned}|{}|{yes}|{letter}|{a}|{b}|{c}|{d}|{e}|{f}|{g}|{h}|{i}|{j}|{k}|{l}|{m}|{n}",
        path.display(),
        path_buf.display()
    );
}
"#;
    let folder = make_standalone_crate("all-word-types", "all-word-types", None, source);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let words: [&str; 20] = [
        "hello", "/a/path", "owned", "/b/path", "true", "x", "-8", "-16", "-32", "-64", "-128",
        "-1", "8", "16", "32", "64", "128", "1", "1.5", "2.25",
    ];
    let mut arguments: Vec<&str> = vec![path_text(&manifest), "all"];
    arguments.extend(words);
    let output: Output = run_tool(folder.path(), &arguments);
    let expected: String = String::from(
        "hello|/a/path|owned|/b/path|true|x|-8|-16|-32|-64|-128|-1|8|16|32|64|128|1|1.5|2.25\n",
    );
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a word beginning with `-` reaches a string parameter as typed.
/// Why:
///     Hyphen-led values must not need a `--` separator or be parsed as flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'echo', '-not-a-flag']).stdout).toBe('-not-a-flag\n');
/// ```
#[test]
fn hyphen_led_words_reach_string_parameters() {
    let folder = make_standalone_crate(
        "hyphen-string",
        "hyphen-string",
        None,
        "pub fn echo(word: &str) -> String {\n    return word.to_owned();\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "echo", "--odd-word"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "--odd-word\n");
}

/// What:
///     Checks that a crate folder containing `{` or `}` is refused with the character and reason.
/// Why:
///     Cargo expands braces in its config values and gives no lockfile-path flag to bypass that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('`{`');
/// expect(output.stderr).toContain('Cargo');
/// ```
#[test]
fn a_crate_folder_with_a_brace_is_refused_with_reason() {
    let root = fixture_folder("brace-paths");
    for folder_name in ["brace{crate", "brace}crate"] {
        let crate_folder: PathBuf = root.path().join(folder_name);
        let manifest: PathBuf = make_standalone_crate_at(
            &crate_folder,
            "brace-crate",
            None,
            "pub fn value() -> u32 {\n    return 1;\n}\n",
        );
        let output: Output = run_tool(root.path(), &[path_text(&manifest), "value"]);
        assert_eq!(output.status.code(), Some(FAILURE_STATUS));
        assert_eq!(String::from_utf8_lossy(&output.stdout), "");
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        let expected_brace: char = folder_name
            .chars()
            .find(|c| return *c == '{' || *c == '}')
            .expect("folder name has a brace");
        assert!(
            stderr.contains(&format!("`{expected_brace}`")),
            "the refusal names the brace: {stderr}"
        );
        assert!(
            stderr.contains("Cargo"),
            "the refusal names Cargo: {stderr}"
        );
        assert!(
            stderr.contains("move or rename"),
            "the refusal gives a fix: {stderr}"
        );
    }
}

/// What:
///     Checks that quote and backslash characters in a crate folder work end to end.
/// Why:
///     Cargo's --config lockfile-path value needs TOML string escaping on a real call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(parent, [manifest, 'value']).stdout).toBe('5\n');
/// ```
#[test]
fn a_crate_folder_with_a_quote_and_backslash_works() {
    let root = fixture_folder("quote-backslash");
    let crate_folder: PathBuf = root.path().join("quote\"and\\slash");
    let manifest: PathBuf = make_standalone_crate_at(
        &crate_folder,
        "quote-backslash",
        None,
        "pub fn value() -> u32 {\n    return 5;\n}\n",
    );
    let output: Output = run_tool(root.path(), &[path_text(&manifest), "value"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "5\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that template marker text in a crate folder is inserted literally.
/// Why:
///     Chained replacement markers must not corrupt the generated manifest or call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(parent, [manifest, 'value']).stdout).toBe('6\n');
/// ```
#[test]
fn a_crate_folder_named_like_a_template_marker_works() {
    let root = fixture_folder("marker-folder");
    let crate_folder: PathBuf = root
        .path()
        .join("__RUST_CLI_FY_ARGUMENTS__")
        .join("__RUST_CLI_FY_CALL__");
    let manifest: PathBuf = make_standalone_crate_at(
        &crate_folder,
        "marker-folder",
        None,
        "pub fn value() -> u32 {\n    return 6;\n}\n",
    );
    let output: Output = run_tool(root.path(), &[path_text(&manifest), "value"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "6\n");
}

/// What:
///     Checks that a generic parameter gives plain guidance and the compiler diagnostic.
/// Why:
///     An unsupported parameter type must name supported types and a wrapper fix,
///     and explain the generated converter name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('plain-word form supports only function parameters');
/// expect(output.stderr).toContain('wrapper function');
/// ```
#[test]
fn an_unsupported_parameter_explains_supported_types() {
    let folder = make_standalone_crate(
        "generic-parameter",
        "generic-parameter",
        None,
        "pub fn any_path(item: impl AsRef<std::path::Path>) -> String {\n    return item.as_ref().display().to_string();\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool_with_environment(
        folder.path(),
        &[path_text(&manifest), "any_path", "/"],
        &[("CARGO_TERM_COLOR", "always")],
    );
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("plain-word form supports only function parameters"),
        "{stderr}"
    );
    assert!(stderr.contains("wrapper function"), "{stderr}");
    assert!(
        stderr.contains("FromCliArgument"),
        "the compiler term is explained: {stderr}"
    );
}

/// What:
///     Checks that a library declared with crate-type rlib is found and called.
/// Why:
///     Cargo metadata reports `rlib` for that target kind and the lookup accepts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'value']).stdout).toBe('5\n');
/// ```
#[test]
fn an_rlib_library_target_is_called() {
    let folder = fixture_folder("rlib-target");
    fs::write(
        folder.path().join("Cargo.toml"),
        "[package]\nname = \"rlib-target\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[lib]\ncrate-type = [\"rlib\"]\n",
    )
    .expect("write the fixture manifest");
    fs::create_dir_all(folder.path().join("src")).expect("create the fixture src folder");
    fs::write(
        folder.path().join("src/lib.rs"),
        "pub fn value() -> u32 {\n    return 5;\n}\n",
    )
    .expect("write the fixture library source");
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    generate_lockfile(&manifest);
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "value"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "5\n");
}
