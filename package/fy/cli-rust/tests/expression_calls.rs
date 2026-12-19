//! What:
//!     Real-call controls for the Rust expression form of `rust-cli-fy`.
//! Why:
//!     The expression must compile with the crate in scope,
//!     reach Rust constructs that words cannot express,
//!     share the value and Result printing of a word call,
//!     and keep hostile source text intact.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expression-calls.test.ts: spawn the built rust-cli-fy with --expr against fixture crates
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
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Fixture manifest paths are joined and passed to the tool.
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
///     The shared fixture builder and process helper.
/// Why:
///     The controls use one fixture shape and one process helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FAILURE_STATUS, SUCCESS_STATUS, makeStandaloneCrate, runTool } from './support/mod.ts';
/// ```
use support::{
    FAILURE_STATUS,
    SUCCESS_STATUS,
    make_standalone_crate,
    run_tool,
};

/// What:
///     The fixture crate source exposing structs,
///     generics,
///     methods,
///     closures,
///     Result and Debug-only values.
/// Why:
///     One crate lets the expression controls reach every Rust construct the form promises.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE = 'export function describe(...) ...';
/// ```
const EXPRESSION_FIXTURE_SOURCE: &str = r#"pub struct Options {
    pub prefix: String,
    pub suffix: char,
}

pub fn describe(options: Options, value: u32) -> String {
    return format!("{}:{}{}", options.prefix, value, options.suffix);
}

pub fn identity<T>(value: T) -> T {
    return value;
}

pub fn apply(value: u32, transform: impl FnOnce(u32) -> u32) -> u32 {
    return transform(value);
}

pub struct Counter {
    pub value: u32,
}

impl Counter {
    pub fn next(&mut self) -> u32 {
        self.value += 1;
        return self.value;
    }
}

pub fn accept() -> Result<String, String> {
    return Ok(String::from("accepted"));
}

pub fn refuse() -> Result<String, String> {
    return Err(String::from("refused"));
}

#[derive(Debug)]
pub struct DebugOnly;

pub fn debug_only() -> DebugOnly {
    return DebugOnly;
}
"#;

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
///     Runs one expression call against a fixture crate and returns the process output.
/// Why:
///     Every expression case passes the same manifest and `--expr` shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runExpression(folder: string, manifest: string, expression: string): Output {
///   return runTool(folder, [manifest, '--expr', expression]);
/// }
/// ```
fn run_expression(
    cwd: &Path,
    manifest: &Path,
    expression: &str,
) -> Output {
    return run_tool(cwd, &[path_text(manifest), "--expr", expression]);
}

/// What:
///     Checks that expressions reach structs,
///     generics,
///     methods and closures with the crate's items in scope.
/// Why:
///     These are the constructs the plain-word form cannot name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runExpression(folder, manifest, 'describe(Options { ... }, 42)').stdout).toBe('value:42!\n');
/// expect(runExpression(folder, manifest, 'identity::<String>(String::from("generic"))').stdout).toBe('generic\n');
/// ```
#[test]
fn expressions_reach_structs_generics_methods_and_closures() {
    let folder = make_standalone_crate(
        "expression-shapes",
        "expression-shapes",
        None,
        EXPRESSION_FIXTURE_SOURCE,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let cases: [(&str, &str); 4] = [
        (
            "describe(Options { prefix: String::from(\"value\"), suffix: '!' }, 42)",
            "value:42!\n",
        ),
        ("identity::<String>(String::from(\"generic\"))", "generic\n"),
        (
            "{ let mut counter = Counter { value: 40 }; counter.next(); counter.next() }",
            "42\n",
        ),
        ("apply(40, |value| value + 2)", "42\n"),
    ];
    for (expression, expected_stdout) in cases {
        let output: Output = run_expression(folder.path(), &manifest, expression);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{expression} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected_stdout,
            "{expression} stdout"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "",
            "{expression} stderr"
        );
    }
}

/// What:
///     Checks that an expression can also name the crate through its library target name.
/// Why:
///     The crate dependency stays in scope under its library target name as well as through glob imports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runExpression(folder, manifest, 'expression_shapes::identity::<u32>(7)').stdout).toBe('7\n');
/// ```
#[test]
fn an_expression_can_name_the_crate_by_its_library_target_name() {
    let folder = make_standalone_crate(
        "expression-qualified",
        "expression-qualified",
        None,
        EXPRESSION_FIXTURE_SOURCE,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_expression(
        folder.path(),
        &manifest,
        "expression_qualified::identity::<u32>(7)",
    );
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "qualified expression failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "7\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that an expression shares Display-or-Debug printing and Result error handling with a word call.
/// Why:
///     Answers 3 and 4 apply to both input forms without a separate printer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runExpression(folder, manifest, 'accept()').stdout).toBe('accepted\n');
/// expect(runExpression(folder, manifest, 'refuse()').stderr).toBe('refused\n');
/// ```
#[test]
fn expression_values_and_results_use_the_word_call_printers() {
    let folder = make_standalone_crate(
        "expression-printers",
        "expression-printers",
        None,
        EXPRESSION_FIXTURE_SOURCE,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let cases: [(&str, i32, &str, &str); 3] = [
        ("accept()", SUCCESS_STATUS, "accepted\n", ""),
        ("refuse()", FAILURE_STATUS, "", "refused\n"),
        ("debug_only()", SUCCESS_STATUS, "DebugOnly\n", ""),
    ];
    for (expression, expected_status, expected_stdout, expected_stderr) in cases {
        let output: Output = run_expression(folder.path(), &manifest, expression);
        assert_eq!(
            output.status.code(),
            Some(expected_status),
            "{expression} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected_stdout,
            "{expression} stdout"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            expected_stderr,
            "{expression} stderr"
        );
    }
}

/// What:
///     Checks that quotes,
///     braces,
///     comments,
///     closing braces and template markers in an expression reach Rust intact.
/// Why:
///     Expression text is caller-chosen Rust source inserted at a syntax boundary and must not be escaped or substituted again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [expression, expected] of hostileCases) {
///   expect(runExpression(folder, manifest, expression).stdout).toBe(expected);
/// }
/// ```
#[test]
fn hostile_expression_text_is_compiled_as_source() {
    let folder = make_standalone_crate(
        "expression-hostile",
        "expression-hostile",
        None,
        "pub fn value() -> u32 {\n    return 42;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let cases: [(&str, &str); 6] = [
        (
            "String::from(\"quote \\\" apostrophe '\")",
            "quote \" apostrophe '\n",
        ),
        (
            "{ /* comment with */ String::from(\"braces {} and } and */\") }",
            "braces {} and } and */\n",
        ),
        ("{ let value = 40; value + 2 }", "42\n"),
        (
            "String::from(\"__RUST_CLI_FY_DEPENDENCY__ __RUST_CLI_FY_ARGUMENTS__ __RUST_CLI_FY_CALL__\")",
            "__RUST_CLI_FY_DEPENDENCY__ __RUST_CLI_FY_ARGUMENTS__ __RUST_CLI_FY_CALL__\n",
        ),
        ("{ let closing = \"}\"; format!(\"{closing}/*\") }", "}/*\n"),
        ("{ value() }", "42\n"),
    ];
    for (expression, expected_stdout) in cases {
        let output: Output = run_expression(folder.path(), &manifest, expression);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{expression} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected_stdout,
            "{expression} stdout"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "",
            "{expression} stderr"
        );
    }
}

/// What:
///     Checks that an empty or whitespace-only expression is refused before an entry is created.
/// Why:
///     An empty block would compile and print `()`,
///     hiding a missing expression instead of reporting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status).toBe(1);
/// expect(output.stderr).toContain('expression cannot be empty');
/// expect(existsSync(join(crate, 'target/rust-cli-fy'))).toBe(false);
/// ```
#[test]
fn an_empty_expression_is_refused_before_building() {
    let folder = make_standalone_crate(
        "empty-expression",
        "empty-expression",
        None,
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    for expression in ["", " \t\n"] {
        let output: Output = run_expression(folder.path(), &manifest, expression);
        assert_eq!(output.status.code(), Some(FAILURE_STATUS));
        assert_eq!(String::from_utf8_lossy(&output.stdout), "");
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(
            stderr.contains("expression cannot be empty"),
            "the refusal names the empty expression: {stderr}"
        );
        assert!(
            !fixture_folder_entry_exists(folder.path()),
            "no generated entry was created before expression validation"
        );
    }
}

/// What:
///     Reports whether a crate has any generated entry under its target directory.
/// Why:
///     A refused expression must create no entry folder or guard file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryExists(crateRoot: string): boolean { return existsSync(join(crateRoot, 'target/rust-cli-fy')); }
/// ```
fn fixture_folder_entry_exists(crate_root: &Path) -> bool {
    return crate_root.join("target/rust-cli-fy").exists();
}
