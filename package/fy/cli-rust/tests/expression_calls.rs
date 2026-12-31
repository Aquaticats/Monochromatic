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

pub fn fallible_string() -> Result<String, String> {
    return Ok(String::from("fallible"));
}

#[derive(Debug)]
pub struct DebugOnly;

pub fn debug_only() -> DebugOnly {
    return DebugOnly;
}

pub struct Named;

impl Named {
    pub fn new() -> Named {
        return Named;
    }

    pub fn name(&self) -> &'static str {
        return "named";
    }
}
"#;

/// What:
///     The exit status the brace-escape expression chooses through `std::process::exit`.
/// Why:
///     The hostile expression leaves its generated block and ends the program with this code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BRACE_ESCAPE_EXIT_STATUS = 5;
/// ```
const BRACE_ESCAPE_EXIT_STATUS: i32 = 5;

/// What:
///     The prefix the generated call binaries share in a crate's profile folder.
/// Why:
///     The release control looks for the generated binary under `target/release`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GENERATED_BINARY_PREFIX = 'rust_cli_fy_call_';
/// ```
const GENERATED_BINARY_PREFIX: &str = "rust_cli_fy_call_";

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
    let cases: [(&str, &str); 7] = [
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
        ("String::from(\"hello\").as_str()", "hello\n"),
        ("Named::new().name()", "named\n"),
        ("fallible_string()?", "fallible\n"),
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
/// expect(runExpression(folder, manifest, 'expression_qualified::identity::<u32>(7)').stdout).toBe('7\n');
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
///     trailing comments,
///     literals and template markers in an expression reach Rust intact.
/// Why:
///     Expression text is caller-chosen Rust source inserted at a syntax boundary and must not be escaped,
///     substituted again or allowed to swallow the generated closing brace.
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
    let cases: [(&str, &str); 11] = [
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
            "String::from(\"__RUST_CLI_FY_DEPENDENCY__ __RUST_CLI_FY_WORDS__ __RUST_CLI_FY_ARGUMENTS__ __RUST_CLI_FY_EVALUATION_OPEN__ __RUST_CLI_FY_CALL__ __RUST_CLI_FY_EVALUATION_CLOSE__\")",
            "__RUST_CLI_FY_DEPENDENCY__ __RUST_CLI_FY_WORDS__ __RUST_CLI_FY_ARGUMENTS__ __RUST_CLI_FY_EVALUATION_OPEN__ __RUST_CLI_FY_CALL__ __RUST_CLI_FY_EVALUATION_CLOSE__\n",
        ),
        ("{ let closing = \"}\"; format!(\"{closing}/*\") }", "}/*\n"),
        ("{ value() }", "42\n"),
        ("value() // trailing comment", "42\n"),
        ("value() /* closed comment */", "42\n"),
        (
            "String::from(\"// not a comment /* nor this\")",
            "// not a comment /* nor this\n",
        ),
        ("r#\"/* raw text */\"#", "/* raw text */\n"),
        ("'\"'", "\"\n"),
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
///     Checks that closing braces in an expression can leave the generated match and block as trusted source.
/// Why:
///     The expression is caller-chosen Rust source,
///     so real stray braces must run following statements rather than being escaped by the tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expression = `1) { _ => { std::process::exit(${BRACE_ESCAPE_EXIT_STATUS}); } } }; { match (`;
/// expect(runExpression(folder, manifest, expression).status).toBe(BRACE_ESCAPE_EXIT_STATUS);
/// ```
#[test]
fn a_closing_brace_in_an_expression_can_leave_the_generated_block() {
    let folder = make_standalone_crate(
        "expression-brace-escape",
        "expression-brace-escape",
        None,
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let expression: String = format!(
        "1) {{ _ => {{ std::process::exit({BRACE_ESCAPE_EXIT_STATUS}); }} }} }}; {{ match ("
    );
    let output: Output = run_expression(folder.path(), &manifest, &expression);
    assert_eq!(
        output.status.code(),
        Some(BRACE_ESCAPE_EXIT_STATUS),
        "the stray closing brace ran the injected exit: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that an expression which fails to compile shows the compiler error and no mismatched explanation.
/// Why:
///     Caller strings quoted by rustc must never make the tool report a lock,
///     nightly-Cargo or word-converter explanation instead of the compiler's own error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const trigger of triggers) {
///   const output = runExpression(folder, manifest, `String::from("${trigger}") + 1`);
///   expect(output.stderr).toContain('mismatched types');
///   expect(output.stderr).not.toContain('does not match its Cargo.toml');
/// }
/// ```
#[test]
fn an_expression_that_fails_to_compile_shows_the_compiler_error() {
    let folder = make_standalone_crate(
        "expression-compile-failure",
        "expression-compile-failure",
        None,
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let triggers: [&str; 6] = [
        "--locked",
        "cannot update the lock file",
        "needs to be updated",
        "FromCliArgument",
        "requires -Zscript",
        "-Z flag is only accepted on nightly",
    ];
    for trigger in triggers {
        let expression: String = format!("String::from(\"{trigger}\") + 1");
        let output: Output = run_expression(folder.path(), &manifest, &expression);
        assert_eq!(output.status.code(), Some(FAILURE_STATUS), "{expression}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "");
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(
            stderr.contains("mismatched types"),
            "{expression} shows the compiler error: {stderr}"
        );
        assert!(
            !stderr.contains("does not match its Cargo.toml"),
            "{expression} does not report a lock mismatch: {stderr}"
        );
        assert!(
            !stderr.contains("cargo on PATH is not a nightly Cargo"),
            "{expression} does not report a nightly Cargo refusal: {stderr}"
        );
        assert!(
            !stderr.contains("plain-word form supports only"),
            "{expression} does not report a word-converter explanation: {stderr}"
        );
        assert!(
            !stderr.contains("warning:"),
            "{expression} shows no warning about the generated program: {stderr}"
        );
    }
    let compile_error_cases: [&str; 2] = [
        "compile_error!(\"needs to be updated\\nx\")",
        "compile_error!(\"FromCliArgument\")",
    ];
    for expression in compile_error_cases {
        let output: Output = run_expression(folder.path(), &manifest, expression);
        assert_eq!(output.status.code(), Some(FAILURE_STATUS), "{expression}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "");
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(
            stderr.contains("compile_error")
                || stderr.contains("needs to be updated")
                || stderr.contains("FromCliArgument"),
            "{expression} shows the compiler diagnostic: {stderr}"
        );
        assert!(
            !stderr.contains("does not match its Cargo.toml"),
            "{expression} does not report a lock mismatch: {stderr}"
        );
        assert!(
            !stderr.contains("plain-word form supports only"),
            "{expression} does not report a word-converter explanation: {stderr}"
        );
        assert!(
            !stderr.contains("warning:"),
            "{expression} shows no warning about the generated program: {stderr}"
        );
    }
}

/// What:
///     Checks that failed word and expression builds lead with the compiler error and no generated warnings.
/// Why:
///     The template's own lints must not produce warnings before a failed build's real error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const word = runTool(folder, [manifest, 'value', 'extra']);
/// expect(word.stderr).toContain('error[');
/// expect(word.stderr).not.toContain('warning:');
/// const expression = runExpression(folder, manifest, '1 + "x"');
/// expect(expression.stderr).toContain('error[');
/// expect(expression.stderr).not.toContain('warning:');
/// ```
#[test]
fn failed_builds_show_the_compiler_error_without_generated_warnings() {
    let folder = make_standalone_crate(
        "failed-build-warnings",
        "failed-build-warnings",
        None,
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let word_output: Output = run_tool(folder.path(), &[path_text(&manifest), "value", "extra"]);
    assert_eq!(word_output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&word_output.stdout), "");
    let word_stderr: String = String::from_utf8_lossy(&word_output.stderr).into_owned();
    assert!(
        word_stderr.contains("error["),
        "the word failure shows the compiler error: {word_stderr}"
    );
    assert!(
        !word_stderr.contains("warning:"),
        "the word failure has no generated warning: {word_stderr}"
    );
    let expression_output: Output = run_expression(folder.path(), &manifest, "1 + \"x\"");
    assert_eq!(expression_output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&expression_output.stdout), "");
    let expression_stderr: String = String::from_utf8_lossy(&expression_output.stderr).into_owned();
    assert!(
        expression_stderr.contains("error["),
        "the expression failure shows the compiler error: {expression_stderr}"
    );
    assert!(
        !expression_stderr.contains("warning:"),
        "the expression failure has no generated warning: {expression_stderr}"
    );
}

/// What:
///     Checks that block-body syntax the first build accepted still works.
/// Why:
///     Attributes,
///     doc comments,
///     items and statements followed by a value need a generated block wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [expression, expected] of cases) expect(runExpression(folder, manifest, expression).stdout).toBe(expected);
/// ```
#[test]
fn expressions_with_block_body_syntax_still_work() {
    let folder = make_standalone_crate(
        "expression-block-syntax",
        "expression-block-syntax",
        None,
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let cases: [(&str, &str); 7] = [
        ("#[allow(unused)] 1", "1\n"),
        ("/// doc\n1", "1\n"),
        ("/** doc */ 1", "1\n"),
        ("let x = 5; x + 1", "6\n"),
        ("fn f() -> u32 { 1 } f()", "1\n"),
        ("1;", "()\n"),
        ("{ let x = 5; x }", "5\n"),
    ];
    for (expression, expected_stdout) in cases {
        let output: Output = run_expression(folder.path(), &manifest, expression);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{expression} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected_stdout);
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    }
}

/// What:
///     Checks that crate constants named like the old template locals do not collide.
/// Why:
///     The template's match binding and wrapper names must be ones no crate item shadows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runExpression(folder, manifest, 'answer()').stdout).toBe('42\n');
/// ```
#[test]
fn crate_constants_named_value_and_wrapped_do_not_collide() {
    let folder = make_standalone_crate(
        "expression-local-names",
        "expression-local-names",
        None,
        "pub const value: u32 = 3;\npub static wrapped: u32 = 4;\npub fn answer() -> u32 {\n    return 42;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_expression(folder.path(), &manifest, "answer()");
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "answer() failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "42\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that `--release` with `--expr` builds and runs in both option orders.
/// Why:
///     The release flag must reach Cargo and the binary path for expression calls too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, ['--release', manifest, '--expr', 'value()']).stdout).toBe('42\n');
/// expect(runTool(folder, [manifest, '--expr', 'value()', '--release']).stdout).toBe('42\n');
/// expect(profileHasGeneratedBinary('target/release')).toBe(true);
/// ```
#[test]
fn release_builds_and_runs_an_expression_in_both_argument_orders() {
    let folder = make_standalone_crate(
        "expression-release",
        "expression-release",
        None,
        "pub fn value() -> u32 {\n    return 42;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let manifest_text: &str = path_text(&manifest);
    let argument_orders: [[&str; 4]; 2] = [
        ["--release", manifest_text, "--expr", "value()"],
        [manifest_text, "--expr", "value()", "--release"],
    ];
    for arguments in argument_orders {
        let output: Output = run_tool(folder.path(), &arguments);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "release expression failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), "42\n");
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    }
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
///     The release control looks for the shared generated binary prefix in the profile folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profileHasGeneratedBinary(dir: string): boolean {
///   return existsSync(dir) && readdirSync(dir).some(name => name.startsWith(GENERATED_BINARY_PREFIX) && !name.endsWith('.d'));
/// }
/// ```
fn profile_has_generated_binary(profile_folder: &Path) -> bool {
    let entries = match std::fs::read_dir(profile_folder) {
        Ok(entries) => entries,
        Err(_) => return false,
    };
    for entry in entries {
        let path: PathBuf = entry.expect("read profile entry").path();
        let name: String = path
            .file_name()
            .expect("profile entry has a name")
            .to_string_lossy()
            .into_owned();
        if name.starts_with(GENERATED_BINARY_PREFIX) && !name.ends_with(".d") && path.is_file() {
            return true;
        }
    }
    return false;
}

/// What:
///     Checks that switching expressions on one crate rewrites the single generated program.
/// Why:
///     The entry cache key covers the manifest path,
///     so each expression change must replace the script and next call must rebuild.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runExpression(folder, manifest, 'alpha()').stdout).toBe('alpha\n');
/// expect(runExpression(folder, manifest, 'beta()').stdout).toBe('beta\n');
/// expect(runExpression(folder, manifest, 'alpha()').stdout).toBe('alpha\n');
/// ```
#[test]
fn switching_expressions_rewrites_the_single_generated_program() {
    let source: &str = "pub fn alpha() -> String {\n    return String::from(\"alpha\");\n}\n\npub fn beta() -> String {\n    return String::from(\"beta\");\n}\n";
    let folder = make_standalone_crate("expression-switch", "expression-switch", None, source);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let cases: [(&str, &str); 3] = [
        ("alpha()", "alpha\n"),
        ("beta()", "beta\n"),
        ("alpha()", "alpha\n"),
    ];
    for (expression, expected_stdout) in cases {
        let output: Output = run_expression(folder.path(), &manifest, expression);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{expression} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected_stdout);
        let script: String = generated_script_source(folder.path());
        assert!(
            script.contains(expression),
            "the generated script holds {expression}: {script}"
        );
    }
}

/// What:
///     Reads the single generated script under a crate's entry directory.
/// Why:
///     The switching control checks that the entry script changed to the current expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generatedScriptSource(crateRoot: string): string {
///   const entry = readdirSync(join(crateRoot, 'target/rust-cli-fy'))[0];
///   const script = readdirSync(join(crateRoot, 'target/rust-cli-fy', entry)).find(name => name.endsWith('.rs'));
///   return readFileSync(..., 'utf8');
/// }
/// ```
fn generated_script_source(crate_root: &Path) -> String {
    let entries_root: PathBuf = crate_root.join("target/rust-cli-fy");
    let mut entries = std::fs::read_dir(&entries_root).expect("list generated entry folders");
    let entry: PathBuf = entries
        .next()
        .expect("one generated entry exists")
        .expect("read the generated entry")
        .path();
    assert!(
        entries.next().is_none(),
        "one crate keeps one generated entry"
    );
    for file in std::fs::read_dir(&entry).expect("list generated entry files") {
        let path: PathBuf = file.expect("read generated entry file").path();
        if path
            .extension()
            .is_some_and(|extension| return extension == "rs")
        {
            return std::fs::read_to_string(&path).expect("read the generated script");
        }
    }
    panic!("the generated entry has a script");
}

/// What:
///     Checks that an expression works when a module has the same name as the library.
/// Why:
///     The glob import uses the crate root path so the module name does not make the import ambiguous,
///     while the crate root stays reachable through a leading `::`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runExpression(folder, manifest, 'top()').stdout).toBe('1\n');
/// expect(runExpression(folder, manifest, 'expression_shadow::nested()').stdout).toBe('2\n');
/// expect(runExpression(folder, manifest, '::expression_shadow::top()').stdout).toBe('1\n');
/// ```
#[test]
fn an_expression_works_when_a_module_has_the_librarys_name() {
    let source: &str = "pub mod expression_shadow {\n    pub fn nested() -> u32 {\n        return 2;\n    }\n}\n\npub fn top() -> u32 {\n    return 1;\n}\n";
    let folder = make_standalone_crate(
        "expression-shadow-module",
        "expression-shadow",
        None,
        source,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let cases: [(&str, &str); 3] = [
        ("top()", "1\n"),
        ("expression_shadow::nested()", "2\n"),
        ("::expression_shadow::top()", "1\n"),
    ];
    for (expression, expected_stdout) in cases {
        let output: Output = run_expression(folder.path(), &manifest, expression);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{expression} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected_stdout);
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    }
}

/// What:
///     Checks that crate items named like the template's old names do not shadow the template printer.
/// Why:
///     The expression keeps crate names in scope while the template refers to its own Wrap and output trait explicitly;
///     a crate blanket trait named Print must not take over printing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runExpression(folder, manifest, 'value()').stdout).toBe('42\n');
/// expect(runExpression(folder, manifest, 'Wrap(5)').stdout).toBe('Wrap(5)\n');
/// ```
#[test]
fn crate_items_named_like_template_names_do_not_shadow_the_printer() {
    let source: &str = "#[derive(Debug)]\npub struct Wrap(pub u32);\n\npub trait Print {\n    fn print(self);\n}\n\nimpl<T> Print for T {\n    fn print(self) {}\n}\n\npub fn value() -> u32 {\n    return 42;\n}\n";
    let folder = make_standalone_crate(
        "expression-template-names",
        "expression-template-names",
        None,
        source,
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let cases: [(&str, &str); 2] = [("value()", "42\n"), ("Wrap(5)", "Wrap(5)\n")];
    for (expression, expected_stdout) in cases {
        let output: Output = run_expression(folder.path(), &manifest, expression);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{expression} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected_stdout);
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");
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
    for expression in ["", " \t\n", "\u{000B}", "\u{0085}", "\u{2003}"] {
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
///     Checks that comment-only expressions are refused like empty ones before an entry is created.
/// Why:
///     A comment-only block would compile and print `()` instead of reporting a missing expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runExpression(folder, manifest, '// only').stderr).toContain('expression cannot be empty');
/// expect(existsSync(join(crate, 'target/rust-cli-fy'))).toBe(false);
/// ```
#[test]
fn comment_only_expressions_are_refused_before_building() {
    let folder = make_standalone_crate(
        "comment-only-expression",
        "comment-only-expression",
        None,
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    for expression in [
        "// only a comment",
        "/* only a comment */",
        "/* outer /* inner */ outer */",
    ] {
        let output: Output = run_expression(folder.path(), &manifest, expression);
        assert_eq!(output.status.code(), Some(FAILURE_STATUS));
        assert_eq!(String::from_utf8_lossy(&output.stdout), "");
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(
            stderr.contains("expression cannot be empty"),
            "the refusal names the empty or comment-only expression: {stderr}"
        );
        assert!(
            !fixture_folder_entry_exists(folder.path()),
            "no generated entry was created before expression validation"
        );
    }
}

/// What:
///     Checks that an unterminated block comment is refused before an entry is created.
/// Why:
///     An open block comment must not swallow the generated program's closing text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runExpression(folder, manifest, '/* open').stderr).toContain('unterminated block comment');
/// expect(existsSync(join(crate, 'target/rust-cli-fy'))).toBe(false);
/// ```
#[test]
fn an_unterminated_block_comment_is_refused_before_building() {
    let folder = make_standalone_crate(
        "unterminated-comment-expression",
        "unterminated-comment-expression",
        None,
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    for expression in [
        "/* unterminated",
        "value() /* unterminated",
        "value() // comment\n/* unterminated",
        "value(\"x\") /* unterminated",
        "{ let r#type = 5; r#type } /* unterminated",
        r#"'\'';'"' /* unterminated"#,
    ] {
        let output: Output = run_expression(folder.path(), &manifest, expression);
        assert_eq!(output.status.code(), Some(FAILURE_STATUS));
        assert_eq!(String::from_utf8_lossy(&output.stdout), "");
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(
            stderr.contains("unterminated block comment"),
            "the refusal names the unterminated comment: {stderr}"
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
