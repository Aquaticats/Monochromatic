//! What:
//!     Controls for filling the generated Cargo script template.
//! Why:
//!     The manifest dependency,
//!     argument declarations and library call must match the request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as generatedProgram from './generated_program.ts';
//! ```

/// What:
///     Every item in `generated_program.rs`.
/// Why:
///     The controls call `render_generated_program` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as generatedProgram from './generated_program.ts';
/// ```
use super::*;

/// What:
///     Checks that a no-argument call renders a no-argument call expression and leaves no marker.
/// Why:
///     An unfilled placeholder would break the generated manifest or Rust source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = renderGeneratedProgram({ libraryName: 'lib', functionPath: 'version', wordCount: 0, ... });
/// expect(source).toContain('lib::version()');
/// expect(source).not.toContain('__RUST_CLI_FY_');
/// ```
#[test]
fn a_no_argument_call_fills_every_placeholder() {
    let source: String = render_generated_program(&GeneratedCall {
        package_name: "some-package",
        library_name: "some_library",
        crate_directory: "/tmp/some-crate",
        function_path: "version",
        word_count: 0,
    });
    assert!(source.contains("some-package = { path = \"/tmp/some-crate\" }"));
    assert!(source.contains("let result = some_library::version();"));
    assert!(!source.contains("__RUST_CLI_FY_"));
}

/// What:
///     Checks that each word gets one declaration and one call argument in order.
/// Why:
///     The compiler infers each argument's type from its position in the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = renderGeneratedProgram({ wordCount: 2, ... });
/// expect(source).toContain('let argument_0 = argument(&words[0])?;');
/// expect(source).toContain('let argument_1 = argument(&words[1])?;');
/// expect(source).toContain('lib::add(argument_0, argument_1)');
/// ```
#[test]
fn each_word_declares_an_argument_and_passes_it_in_order() {
    let source: String = render_generated_program(&GeneratedCall {
        package_name: "math",
        library_name: "math",
        crate_directory: "/tmp/math",
        function_path: "add",
        word_count: 2,
    });
    assert!(source.contains("    let argument_0 = argument(&words[0])?;\n"));
    assert!(source.contains("    let argument_1 = argument(&words[1])?;\n"));
    assert!(source.contains("let result = math::add(argument_0, argument_1);"));
}

/// What:
///     Checks that quotes and backslashes in the crate folder are escaped in the manifest.
/// Why:
///     A path with a quote would end the TOML dependency path string early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(source).toContain('path = "/tmp/with\\\\slash\\"quote"');
/// ```
#[test]
fn a_crate_directory_with_quotes_and_backslashes_is_escaped() {
    let source: String = render_generated_program(&GeneratedCall {
        package_name: "quoted",
        library_name: "quoted",
        crate_directory: "/tmp/with\\slash\"quote",
        function_path: "value",
        word_count: 0,
    });
    assert!(source.contains("path = \"/tmp/with\\\\slash\\\"quote\""));
}

/// What:
///     Checks that placeholder text inside the crate folder is inserted literally,
///     not replaced again.
/// Why:
///     A folder named like a template marker must not corrupt the generated manifest or call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = renderGeneratedProgram({ crateDirectory: '/tmp/__RUST_CLI_FY_ARGUMENTS__/__RUST_CLI_FY_CALL__', ... });
/// expect(source).toContain('path = "/tmp/__RUST_CLI_FY_ARGUMENTS__/__RUST_CLI_FY_CALL__"');
/// expect(source).toContain('let result = quoted::value();');
/// ```
#[test]
fn marker_text_in_the_crate_folder_is_not_substituted_again() {
    let source: String = render_generated_program(&GeneratedCall {
        package_name: "quoted",
        library_name: "quoted",
        crate_directory: "/tmp/__RUST_CLI_FY_ARGUMENTS__/__RUST_CLI_FY_CALL__",
        function_path: "value",
        word_count: 0,
    });
    assert!(source.contains("path = \"/tmp/__RUST_CLI_FY_ARGUMENTS__/__RUST_CLI_FY_CALL__\""));
    assert!(source.contains("let result = quoted::value();"));
}
