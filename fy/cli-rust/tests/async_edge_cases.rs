//! What:
//!     Real-call controls for IntoFuture awaiting and expression scope name collisions.
//! Why:
//!     `IntoFuture` values,
//!     non-awaited future shapes and library exports named `Some` or `std` only show at the real compiler boundary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // async-edge-cases.test.ts: spawn the built rust-cli-fy against dispatch and shadow fixtures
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
///     The shared fixture builder and tool runner.
/// Why:
///     The controls use one disposable crate and one process helper.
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
///     A source with custom `IntoFuture` values,
///     a type that is both `Display` and `Future`,
///     and future shapes outside plain awaiting.
/// Why:
///     The compiler decides which values are awaited and which need a user-written wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DISPATCH_SOURCE = `
///   class Builder implements IntoFuture<number> { ... }
///   class Both extends Promise<string> implements Display { ... }
///   export function resultOfFuture(): Result<Promise<number>, string> { ... }
///   export function boxedNotUnpin(): Box<dyn Promise<string>> { ... }
/// `;
/// ```
const DISPATCH_SOURCE: &str = "use std::fmt;\nuse std::future::{Future, IntoFuture};\nuse std::pin::Pin;\nuse std::task::{Context, Poll};\n\npub struct Both(pub u32);\n\nimpl fmt::Display for Both {\n    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {\n        return write!(formatter, \"display-of-both\");\n    }\n}\n\nimpl Future for Both {\n    type Output = String;\n\n    fn poll(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<String> {\n        return Poll::Ready(String::from(\"awaited-output\"));\n    }\n}\n\npub fn both() -> Both {\n    return Both(1);\n}\n\n#[derive(Debug)]\npub struct Builder(pub u32);\n\nimpl IntoFuture for Builder {\n    type Output = u32;\n    type IntoFuture = std::future::Ready<u32>;\n\n    fn into_future(self) -> Self::IntoFuture {\n        return std::future::ready(self.0 + 1);\n    }\n}\n\npub fn builder() -> Builder {\n    return Builder(1);\n}\n\npub struct BuilderNoDebug(pub u32);\n\nimpl IntoFuture for BuilderNoDebug {\n    type Output = u32;\n    type IntoFuture = std::future::Ready<u32>;\n\n    fn into_future(self) -> Self::IntoFuture {\n        return std::future::ready(self.0 + 1);\n    }\n}\n\npub fn builder_no_debug() -> BuilderNoDebug {\n    return BuilderNoDebug(1);\n}\n\npub fn result_of_future() -> Result<impl Future<Output = u32>, String> {\n    return Ok(async { 7 });\n}\n\npub fn boxed_pinned() -> Pin<Box<dyn Future<Output = String>>> {\n    return Box::pin(async { String::from(\"boxed-pinned\") });\n}\n\npub fn boxed_unpin() -> Box<dyn Future<Output = String> + Unpin> {\n    return Box::new(std::future::ready(String::from(\"boxed-unpin\")));\n}\n\npub fn boxed_not_unpin() -> Box<dyn Future<Output = String>> {\n    return Box::new(async { String::from(\"boxed-not-unpin\") });\n}\n\npub async fn nested() -> impl Future<Output = u32> {\n    return async { 3 };\n}\n";

/// What:
///     The library source that exports a function named `Some`.
/// Why:
///     An expression `use ::lib::*` must not shadow the template's own `Some` call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHADOW_SOME_SOURCE = 'export function Some<T>(value: T): T { return value; } export function five() { return 5; }';
/// ```
const SHADOW_SOME_SOURCE: &str = "#![allow(non_snake_case)]\npub fn Some<T>(value: T) -> T {\n    return value;\n}\n\npub fn five() -> u32 {\n    return 5;\n}\n";

/// What:
///     The library source that exports a module named `std`.
/// Why:
///     An expression `use ::lib::*` must not shadow the template's own `std` paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHADOW_STD_SOURCE = 'export module std {} export function five() { return 5; }';
/// ```
const SHADOW_STD_SOURCE: &str =
    "pub mod std {\n    pub fn hi() {}\n}\n\npub fn five() -> u32 {\n    return 5;\n}\n";

/// What:
///     Converts a UTF-8 fixture path to text for a tool argument.
/// Why:
///     Fixture paths live under Cargo's UTF-8 target directory.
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
///     Runs one expression call against a fixture crate.
/// Why:
///     Expression controls share the same manifest and `--expr` argument order.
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
///     Checks that `IntoFuture` values are awaited and that awaiting wins over `Display` on a `Future` type.
/// Why:
///     `IntoFuture` covers every `Future` and adds builders that convert into futures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runWord('builder')).toBe('2\n');
/// expect(runWord('builder_no_debug')).toBe('2\n');
/// expect(runWord('both')).toBe('awaited-output\n');
/// ```
#[test]
fn into_future_values_are_awaited_including_values_that_also_implement_display() {
    let folder = make_standalone_crate("into-future", "into-future", None, DISPATCH_SOURCE);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    for (function, expected_stdout) in [
        ("builder", "2\n"),
        ("builder_no_debug", "2\n"),
        ("both", "awaited-output\n"),
    ] {
        let output: Output = run_tool(folder.path(), &[path_text(&manifest), function]);
        assert_eq!(
            output.status.code(),
            Some(SUCCESS_STATUS),
            "{function} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected_stdout);
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    }
}

/// What:
///     Checks the documented workarounds for future shapes that plain awaiting does not cover.
/// Why:
///     `Result<impl Future, _>` and non-`Unpin` `Box<dyn Future>` are not awaited directly,
///     while pinned boxes and async-block expressions work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runExpression('async { Ok::<_, String>(result_of_future()?.await) }').stdout).toBe('7\n');
/// expect(runExpression('Box::into_pin(boxed_not_unpin())').stdout).toBe('boxed-not-unpin\n');
/// expect(runExpression('boxed_pinned()').stdout).toBe('boxed-pinned\n');
/// expect(runExpression('boxed_unpin()').stdout).toBe('boxed-unpin\n');
/// ```
#[test]
fn future_shapes_outside_plain_awaiting_use_their_documented_workarounds() {
    let folder = make_standalone_crate("future-shapes", "future-shapes", None, DISPATCH_SOURCE);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let direct_result: Output =
        run_tool(folder.path(), &[path_text(&manifest), "result_of_future"]);
    assert_eq!(direct_result.status.code(), Some(FAILURE_STATUS));
    let direct_boxed: Output = run_tool(folder.path(), &[path_text(&manifest), "boxed_not_unpin"]);
    assert_eq!(direct_boxed.status.code(), Some(FAILURE_STATUS));
    let direct_nested: Output = run_tool(folder.path(), &[path_text(&manifest), "nested"]);
    assert_eq!(direct_nested.status.code(), Some(FAILURE_STATUS));
    let cases: [(&str, &str); 5] = [
        (
            "async { Ok::<_, String>(result_of_future()?.await) }",
            "7\n",
        ),
        ("Box::into_pin(boxed_not_unpin())", "boxed-not-unpin\n"),
        ("boxed_pinned()", "boxed-pinned\n"),
        ("boxed_unpin()", "boxed-unpin\n"),
        ("async { nested().await.await }", "3\n"),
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
///     Checks that a library exporting `Some` still evaluates `--expr` and word calls.
/// Why:
///     The template calls `::core::option::Option::Some` so a glob import cannot shadow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runExpression('1 + 2').stdout).toBe('3\n');
/// expect(runTool(folder, [manifest, 'five']).stdout).toBe('5\n');
/// ```
#[test]
fn expression_calls_work_when_the_library_exports_some() {
    let folder = make_standalone_crate("shadow-some", "shadow-some", None, SHADOW_SOME_SOURCE);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let expression: Output = run_expression(folder.path(), &manifest, "1 + 2");
    assert_eq!(
        expression.status.code(),
        Some(SUCCESS_STATUS),
        "expression failed: {}",
        String::from_utf8_lossy(&expression.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&expression.stdout), "3\n");
    let word: Output = run_tool(folder.path(), &[path_text(&manifest), "five"]);
    assert_eq!(word.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&word.stdout), "5\n");
}

/// What:
///     Checks that a library exporting a `std` module still evaluates `--expr` and word calls.
/// Why:
///     The template uses `::std` paths so a glob import cannot shadow them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runExpression('1 + 2').stdout).toBe('3\n');
/// expect(runTool(folder, [manifest, 'five']).stdout).toBe('5\n');
/// ```
#[test]
fn expression_calls_work_when_the_library_exports_a_std_module() {
    let folder = make_standalone_crate("shadow-std", "shadow-std", None, SHADOW_STD_SOURCE);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let expression: Output = run_expression(folder.path(), &manifest, "1 + 2");
    assert_eq!(
        expression.status.code(),
        Some(SUCCESS_STATUS),
        "expression failed: {}",
        String::from_utf8_lossy(&expression.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&expression.stdout), "3\n");
    let word: Output = run_tool(folder.path(), &[path_text(&manifest), "five"]);
    assert_eq!(word.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&word.stdout), "5\n");
}
