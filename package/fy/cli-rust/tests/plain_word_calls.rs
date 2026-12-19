//! What:
//!     Real-call controls for the plain-word form of `rust-cli-fy`.
//! Why:
//!     The compiler's word types,
//!     Display-or-Debug output,
//!     Result errors,
//!     and the release profile only show at the binary boundary with real crates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // plain-word-calls.test.ts: spawn the built rust-cli-fy against real fixture crates
//! ```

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
///     The fs-id library the real call reaches through its manifest path.
/// Why:
///     The expected Debug output is computed from the same library instead of copied by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveFsId } from '@monochromatic-dev/fs-id-core';
/// ```
use monochromatic_fs_id::resolve_fs_id;
/// What:
///     `fs` rewrites a fixture's library source between two real calls.
/// Why:
///     The second call must rebuild from the edited path dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed filesystem path.
/// Why:
///     The fs-id call tests pass `/` and missing paths to the library and the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::Path;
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
///     The shared fixture builders and tool runner.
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
    make_standalone_crate,
    repo_root,
    run_tool,
};

/// What:
///     Checks that the fs-id call works by manifest path,
///     crate folder and repository package name.
/// Why:
///     The example calls from the repository root must reach `monochromatic_fs_id::resolve_fs_id`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expected = `${inspect(resolveFsId('/'))}\n`;
/// expect(runTool(repo, ['package/fs-id/core-rust/Cargo.toml', 'resolve_fs_id', '/']).stdout).toBe(expected);
/// expect(runTool(repo, ['package/fs-id/core-rust', 'resolve_fs_id', '/']).stdout).toBe(expected);
/// expect(runTool(repo, ['monochromatic-fs-id', 'resolve_fs_id', '/']).stdout).toBe(expected);
/// ```
#[test]
fn calls_fs_id_by_manifest_path_crate_folder_and_repository_name() {
    let root = Path::new("/");
    let resolution = resolve_fs_id(root).expect("the root path has a filesystem identity");
    let expected_stdout: String = format!("{resolution:?}\n");
    let repository: std::path::PathBuf = repo_root();
    for crate_argument in [
        "package/fs-id/core-rust/Cargo.toml",
        "package/fs-id/core-rust",
        "monochromatic-fs-id",
    ] {
        let output: Output = run_tool(&repository, &[crate_argument, "resolve_fs_id", "/"]);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "rust-cli-fy failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8(output.stdout).expect("the result line is UTF-8"),
            expected_stdout
        );
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    }
}

/// What:
///     Checks that an FsIdError returned as Err prints its Display text on stderr and exits 1.
/// Why:
///     A returned Err must fail the shell status and name the failure without stdout output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status).toBe(1);
/// expect(output.stdout).toBe('');
/// expect(output.stderr).toBe(`${String(error)}\n`);
/// ```
#[test]
fn an_fs_id_error_prints_on_stderr_and_exits_nonzero() {
    let folder = support::fixture_folder("fs-id-missing");
    let missing = folder.path().join("missing-path");
    let error = resolve_fs_id(&missing).expect_err("the missing path is an error");
    let expected_stderr: String = format!("{error}\n");
    let missing_text = missing.to_str().expect("the fixture path is UTF-8");
    let manifest = repo_root().join("package/fs-id/core-rust/Cargo.toml");
    let output: Output = run_tool(
        &repo_root(),
        &[
            manifest.to_str().expect("the manifest path is UTF-8"),
            "resolve_fs_id",
            missing_text,
        ],
    );
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(
        String::from_utf8(output.stderr).expect("the error line is UTF-8"),
        expected_stderr
    );
}

/// What:
///     Checks that a function returning String with a `&str` parameter reads its word and prints Display text.
/// Why:
///     String implements both Display and Debug,
///     so this catches choosing Debug's quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'greet', 'world']).stdout).toBe('hello world\n');
/// ```
#[test]
fn calls_a_string_function_and_prints_string_with_display() {
    let folder = make_standalone_crate(
        "string-function",
        "string-function",
        None,
        "pub fn greet(name: &str) -> String {\n    return format!(\"hello {name}\");\n}\n",
    );
    let manifest = folder.path().join("Cargo.toml");
    let output: Output = run_tool(
        folder.path(),
        &[
            manifest.to_str().expect("the manifest path is UTF-8"),
            "greet",
            "world",
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "hello world\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that two numeric words are parsed from the function's i64 parameter types.
/// Why:
///     The compiler infers each argument's type from the signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'add', '40', '2']).stdout).toBe('42\n');
/// ```
#[test]
fn calls_a_number_function_with_compiler_typed_words() {
    let folder = make_standalone_crate(
        "number-function",
        "number-function",
        None,
        "pub fn add(left: i64, right: i64) -> i64 {\n    return left + right;\n}\n",
    );
    let manifest = folder.path().join("Cargo.toml");
    let output: Output = run_tool(
        folder.path(),
        &[
            manifest.to_str().expect("the manifest path is UTF-8"),
            "add",
            "40",
            "2",
        ],
    );
    assert_eq!(output.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "42\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a word that does not parse as the parameter type prints an error and exits 1.
/// Why:
///     A bad word must produce a clear failure instead of panicking or running with zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status).toBe(1);
/// expect(output.stderr).toContain('cannot parse "forty" as i64');
/// ```
#[test]
fn a_word_that_does_not_parse_reports_an_error() {
    let folder = make_standalone_crate(
        "bad-number-word",
        "bad-number-word",
        None,
        "pub fn add(left: i64, right: i64) -> i64 {\n    return left + right;\n}\n",
    );
    let manifest = folder.path().join("Cargo.toml");
    let output: Output = run_tool(
        folder.path(),
        &[
            manifest.to_str().expect("the manifest path is UTF-8"),
            "add",
            "forty",
            "2",
        ],
    );
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("cannot parse \"forty\" as i64"),
        "the parse error names the word and type: {stderr}"
    );
}

/// What:
///     Checks that a returned Result Err prints on stderr and exits nonzero.
/// Why:
///     `cmd && next` must not continue after a failed call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status).toBe(1);
/// expect(output.stdout).toBe('');
/// expect(output.stderr).toBe('refused\n');
/// ```
#[test]
fn a_result_error_prints_on_stderr_and_exits_nonzero() {
    let folder = make_standalone_crate(
        "result-error",
        "result-error",
        None,
        "pub fn refuse() -> Result<String, String> {\n    return Err(String::from(\"refused\"));\n}\n",
    );
    let manifest = folder.path().join("Cargo.toml");
    let output: Output = run_tool(
        folder.path(),
        &[
            manifest.to_str().expect("the manifest path is UTF-8"),
            "refuse",
        ],
    );
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "refused\n");
}

/// What:
///     Checks that a Result Ok value prints its payload with Display.
/// Why:
///     The Ok arm must unwrap to the payload instead of printing `Ok(...)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'accept']).stdout).toBe('accepted\n');
/// ```
#[test]
fn a_result_ok_prints_its_value_with_display() {
    let folder = make_standalone_crate(
        "result-ok",
        "result-ok",
        None,
        "pub fn accept() -> Result<String, String> {\n    return Ok(String::from(\"accepted\"));\n}\n",
    );
    let manifest = folder.path().join("Cargo.toml");
    let output: Output = run_tool(
        folder.path(),
        &[
            manifest.to_str().expect("the manifest path is UTF-8"),
            "accept",
        ],
    );
    assert_eq!(output.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "accepted\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a type with Display but no Debug prints with Display.
/// Why:
///     This type cannot compile through the Debug fallback,
///     so it proves Display is chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'make']).stdout).toBe('displayed\n');
/// ```
#[test]
fn a_type_with_display_prints_with_display() {
    let source: &str = "use std::fmt;\n\npub struct Greeting;\n\nimpl fmt::Display for Greeting {\n    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {\n        return formatter.write_str(\"displayed\");\n    }\n}\n\npub fn make() -> Greeting {\n    return Greeting;\n}\n";
    let folder = make_standalone_crate("display-only", "display-only", None, source);
    let manifest = folder.path().join("Cargo.toml");
    let output: Output = run_tool(
        folder.path(),
        &[
            manifest.to_str().expect("the manifest path is UTF-8"),
            "make",
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "displayed\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a type without Display prints with Debug.
/// Why:
///     Types that only derive Debug must still be printable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'make']).stdout).toBe('DebugOnly\n');
/// ```
#[test]
fn a_type_without_display_prints_with_debug() {
    let source: &str = "#[derive(Debug)]\npub struct DebugOnly;\n\npub fn make() -> DebugOnly {\n    return DebugOnly;\n}\n";
    let folder = make_standalone_crate("debug-only", "debug-only", None, source);
    let manifest = folder.path().join("Cargo.toml");
    let output: Output = run_tool(
        folder.path(),
        &[
            manifest.to_str().expect("the manifest path is UTF-8"),
            "make",
        ],
    );
    assert_eq!(output.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "DebugOnly\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that the library target name from metadata is used when it differs from the package name.
/// Why:
///     Package names cannot be Rust paths,
///     and many repository crates rename their library target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, 'answer']).stdout).toBe('7\n');
/// ```
#[test]
fn a_library_target_name_that_differs_from_the_package_name_is_used() {
    let folder = make_standalone_crate(
        "renamed-library",
        "renamed-package",
        Some("custom_library"),
        "pub fn answer() -> u32 {\n    return 7;\n}\n",
    );
    let manifest = folder.path().join("Cargo.toml");
    let output: Output = run_tool(
        folder.path(),
        &[
            manifest.to_str().expect("the manifest path is UTF-8"),
            "answer",
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "7\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that editing the called library's source changes the next repeated call's output.
/// Why:
///     The tool must invoke Cargo's freshness check on every call instead of trusting its own cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(first.stdout).toBe('first\n');
/// writeFileSync(lib, sourceWith('second'));
/// expect(second.stdout).toBe('second\n');
/// ```
#[test]
fn a_source_edit_takes_effect_on_the_next_call() {
    let folder = make_standalone_crate(
        "source-edit",
        "source-edit",
        None,
        "pub fn value() -> String {\n    return String::from(\"first\");\n}\n",
    );
    let manifest = folder.path().join("Cargo.toml");
    let manifest_text = manifest.to_str().expect("the manifest path is UTF-8");
    let first: Output = run_tool(folder.path(), &[manifest_text, "value"]);
    assert_eq!(first.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&first.stdout), "first\n");
    fs::write(
        folder.path().join("src/lib.rs"),
        "pub fn value() -> String {\n    return String::from(\"second\");\n}\n",
    )
    .expect("edit the fixture library source");
    let second: Output = run_tool(folder.path(), &[manifest_text, "value"]);
    assert_eq!(second.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&second.stdout), "second\n");
}

/// What:
///     Checks that `--release` runs a release build rather than reusing a debug build.
/// Why:
///     The flag must reach Cargo's profile choice and binary path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, ['--release', manifest, 'value']).stdout).toBe('9\n');
/// expect(profileHasGeneratedBinary('target/release')).toBe(true);
/// expect(profileHasGeneratedBinary('target/debug')).toBe(false);
/// ```
#[test]
fn release_builds_and_runs_the_release_profile() {
    let folder = make_standalone_crate(
        "release-profile",
        "release-profile",
        None,
        "pub fn value() -> u32 {\n    return 9;\n}\n",
    );
    let manifest = folder.path().join("Cargo.toml");
    let output: Output = run_tool(
        folder.path(),
        &[
            "--release",
            manifest.to_str().expect("the manifest path is UTF-8"),
            "value",
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "9\n");
    assert!(
        profile_has_generated_binary(&folder.path().join("target/release")),
        "the release binary was built under the crate target"
    );
    assert!(
        !profile_has_generated_binary(&folder.path().join("target/debug")),
        "the debug profile was not used"
    );
}

/// What:
///     Reports whether a profile folder holds a generated call binary.
/// Why:
///     The unique script stem includes the entry hash,
///     so the release control looks for the prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profileHasGeneratedBinary(dir: string): boolean {
///   return existsSync(dir) && readdirSync(dir).some(name => name.startsWith('rust_cli_fy_call_') && !name.endsWith('.d'));
/// }
/// ```
fn profile_has_generated_binary(profile_folder: &Path) -> bool {
    let entries = match fs::read_dir(profile_folder) {
        Ok(entries) => entries,
        Err(_) => return false,
    };
    for entry in entries {
        let path = entry.expect("read profile entry").path();
        let name: String = path
            .file_name()
            .expect("profile entry has a name")
            .to_string_lossy()
            .into_owned();
        if name.starts_with("rust_cli_fy_call_") && !name.ends_with(".d") && path.is_file() {
            return true;
        }
    }
    return false;
}
