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
        input: GeneratedInput::Words {
            function_path: "version",
            word_count: 0,
        },
        tokio_runtime: None,
    });
    assert!(source.contains("some-package = { path = \"/tmp/some-crate\" }"));
    assert!(source.contains("    match (\n        some_library::version()\n    ) {"));
    assert!(source.contains("(&&rust_cli_fy_awaiting).rust_cli_fy_await()"));
    assert!(source.contains("RustCliFyThreadWaker"));
    assert!(!source.contains("new_current_thread"));
    assert!(!source.contains("new_multi_thread"));
    assert!(
        source.contains("::std::cell::Cell::new(::core::option::Option::Some(rust_cli_fy_value)")
    );
    assert!(!source.contains("tokio = { version ="));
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
        input: GeneratedInput::Words {
            function_path: "add",
            word_count: 2,
        },
        tokio_runtime: None,
    });
    assert!(source.contains("    let argument_0 = argument(&words[0])?;\n"));
    assert!(source.contains("    let argument_1 = argument(&words[1])?;\n"));
    assert!(source.contains("        math::add(argument_0, argument_1)\n"));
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
        input: GeneratedInput::Words {
            function_path: "value",
            word_count: 0,
        },
        tokio_runtime: None,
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
        input: GeneratedInput::Words {
            function_path: "value",
            word_count: 0,
        },
        tokio_runtime: None,
    });
    assert!(source.contains("path = \"/tmp/__RUST_CLI_FY_ARGUMENTS__/__RUST_CLI_FY_CALL__\""));
    assert!(source.contains("        quoted::value()\n"));
}

/// What:
///     Checks that an expression is placed in a block with the library's public items in scope.
/// Why:
///     The caller can name crate types,
///     functions and traits without qualification,
///     the expression sits on its own lines inside the match parentheses,
///     and no argument declarations or runtime words binding are generated in expression mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(source).toContain('use ::math::*;');
/// expect(source).toContain('match (\n        add(1, 2)\n    ) {');
/// expect(source).not.toContain('let argument_');
/// ```
#[test]
fn an_expression_is_rendered_with_the_crate_in_scope_and_no_arguments() {
    let source: String = render_generated_program(&GeneratedCall {
        package_name: "math",
        library_name: "math",
        crate_directory: "/tmp/math",
        input: GeneratedInput::Expression("add(1, 2)"),
        tokio_runtime: None,
    });
    assert!(source.contains("math = { path = \"/tmp/math\" }"));
    assert!(source.contains("        use ::math::*;"));
    assert!(source.contains("        use crate::RustCliFyOutput;"));
    assert!(source.contains("    match (\n        add(1, 2)\n    ) {"));
    assert!(source.contains("        use crate::RustCliFyAwait;"));
    assert!(!source.contains("let argument_"));
    assert!(!source.contains("let words:"));
}

/// What:
///     Checks that an expression with block-body syntax is wrapped in braces.
/// Why:
///     Attributes,
///     doc comments,
///     items and statements parse in a block,
///     while a simple expression stays direct for borrowed temporaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = renderGeneratedProgram({ input: { kind: 'expression', expression: 'let x = 5; x + 1' }, ... });
/// expect(source).toContain('match (\n        {\nlet x = 5; x + 1\n}\n    ) {');
/// ```
#[test]
fn an_expression_with_block_body_syntax_is_wrapped_in_a_block() {
    let source: String = render_generated_program(&GeneratedCall {
        package_name: "math",
        library_name: "math",
        crate_directory: "/tmp/math",
        input: GeneratedInput::Expression("let x = 5; x + 1"),
        tokio_runtime: None,
    });
    assert!(source.contains("match (\n        {\nlet x = 5; x + 1\n}\n    ) {"));
}

/// What:
///     Checks that hostile expression text and template marker names are inserted literally.
/// Why:
///     The expression is Rust source and must not be escaped,
///     truncated or replaced a second time
///     when it holds quotes,
///     braces,
///     comments or marker text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expression = '{ let text = "quotes \\" */ } __RUST_CLI_FY_EVALUATION_CLOSE__"; text }';
/// expect(source).toContain(expression);
/// expect(source.match(/__RUST_CLI_FY_EVALUATION_CLOSE__/g)).toHaveLength(1);
/// ```
#[test]
fn hostile_expression_text_is_inserted_verbatim_without_marker_replacement() {
    let expression: &str = r#"{ let text = "quotes \" ' */ } __RUST_CLI_FY_DEPENDENCY__ __RUST_CLI_FY_RUNTIME_SUPPORT__ __RUST_CLI_FY_WORDS__ __RUST_CLI_FY_ARGUMENTS__ __RUST_CLI_FY_EVALUATION_OPEN__ __RUST_CLI_FY_CALL__ __RUST_CLI_FY_EVALUATION_CLOSE__"; text }"#;
    let source: String = render_generated_program(&GeneratedCall {
        package_name: "quoted",
        library_name: "quoted",
        crate_directory: "/tmp/quoted",
        input: GeneratedInput::Expression(expression),
        tokio_runtime: None,
    });
    assert!(source.contains(expression));
    assert!(source.contains("quoted = { path = \"/tmp/quoted\" }"));
    assert_eq!(source.matches("__RUST_CLI_FY_CALL__").count(), 1);
    assert_eq!(source.matches("__RUST_CLI_FY_WORDS__").count(), 1);
    assert_eq!(source.matches("__RUST_CLI_FY_ARGUMENTS__").count(), 1);
    assert_eq!(source.matches("__RUST_CLI_FY_DEPENDENCY__").count(), 1);
    assert_eq!(source.matches("__RUST_CLI_FY_RUNTIME_SUPPORT__").count(), 1);
    assert_eq!(source.matches("__RUST_CLI_FY_EVALUATION_OPEN__").count(), 1);
    assert_eq!(
        source.matches("__RUST_CLI_FY_EVALUATION_CLOSE__").count(),
        1
    );
}

/// What:
///     Checks that a resolved Tokio version adds one exact dependency with only the `rt` feature,
///     and that the current-thread executor stays out of a multi-thread build.
/// Why:
///     The generated program must await on the crate's own resolved Tokio when it uses Tokio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = renderGeneratedProgram({ tokioRuntime: { version: '1.54.2', multiThread: false }, ... });
/// expect(source).toContain('tokio = { version = "=1.54.2", default-features = false, features = ["rt"] }');
/// expect(source).toContain('tokio::runtime::Builder::new_current_thread');
/// expect(source).not.toContain('RustCliFyThreadWaker');
/// ```
#[test]
fn a_resolved_tokio_runtime_renders_exact_current_thread_runtime_support() {
    let source: String = render_generated_program(&GeneratedCall {
        package_name: "math",
        library_name: "math",
        crate_directory: "/tmp/math",
        input: GeneratedInput::Words {
            function_path: "value",
            word_count: 0,
        },
        tokio_runtime: Some(GeneratedTokioRuntime {
            version: "1.54.2",
            multi_thread: false,
        }),
    });
    assert!(source.contains(
        "tokio = { version = \"=1.54.2\", default-features = false, features = [\"rt\"] }"
    ));
    assert!(source.contains("::tokio::runtime::Builder::new_current_thread"));
    assert!(!source.contains("new_multi_thread"));
    assert!(!source.contains("RustCliFyThreadWaker"));
    assert!(!source.contains("__RUST_CLI_FY_"));
}

/// What:
///     Checks that a multi-thread Tokio runtime renders the multi-thread builder and leaves out the current-thread builder.
/// Why:
///     The resolved `rt-multi-thread` feature changes which runtime the generated program can build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(source).toContain('Builder::new_multi_thread');
/// expect(source).not.toContain('Builder::new_current_thread');
/// ```
#[test]
fn a_multi_thread_tokio_runtime_renders_multi_thread_runtime_support() {
    let source: String = render_generated_program(&GeneratedCall {
        package_name: "math",
        library_name: "math",
        crate_directory: "/tmp/math",
        input: GeneratedInput::Words {
            function_path: "value",
            word_count: 0,
        },
        tokio_runtime: Some(GeneratedTokioRuntime {
            version: "1.54.2",
            multi_thread: true,
        }),
    });
    assert!(source.contains(
        "tokio = { version = \"=1.54.2\", default-features = false, features = [\"rt\", \"rt-multi-thread\"] }"
    ));
    assert!(source.contains("::tokio::runtime::Builder::new_multi_thread"));
    assert!(!source.contains("new_current_thread"));
    assert!(!source.contains("RustCliFyThreadWaker"));
    assert!(!source.contains("__RUST_CLI_FY_"));
}
