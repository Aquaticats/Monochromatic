//! What:
//!     Renders the Cargo script that calls one function or evaluates one expression of the called crate.
//! Why:
//!     The script is ordinary Rust source;
//!     the compiler infers each word's type from the called function's signature
//!     and type-checks a caller-chosen expression.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function renderGeneratedProgram(call: GeneratedCall): string
//! ```

/// What:
///     `expression_needs_block` reports whether expression syntax needs a surrounding block.
/// Why:
///     Attributes,
///     doc comments,
///     items and statements are block-body syntax,
///     while a borrowed temporary needs the expression directly in the match scrutinee.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expressionNeedsBlock } from './expression_source.ts';
/// ```
use crate::expression_source::expression_needs_block;
/// What:
///     `escape_toml_string` turns a path into the body of a TOML basic string.
/// Why:
///     The crate folder enters the generated manifest's dependency path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { escapeTomlString } from './toml_string.ts';
/// ```
use crate::toml_string::escape_toml_string;

/// What:
///     The fixed Rust source of the generated program,
///     with its placeholders filled in by `render_generated_program`.
/// Why:
///     Keeping the adapter and printing code in one file keeps this module short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import template from './generated_program_template.rs.txt?raw';
/// ```
const PROGRAM_TEMPLATE: &str = include_str!("generated_program_template.rs.txt");
/// What:
///     `STD_RUNTIME_SUPPORT` is the Rust source of the standard-library executor inserted into the generated program.
///     Its sibling `TOKIO_RUNTIME_SUPPORT` builds a Tokio runtime instead.
/// Why:
///     A crate without Tokio needs no new dependency,
///     while a crate with Tokio must await its future on the called crate's locked Tokio runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import stdRuntime from './generated_program_std_runtime.rs.txt?raw';
/// import tokioRuntime from './generated_program_tokio_runtime.rs.txt?raw';
/// ```
const STD_RUNTIME_SUPPORT: &str = include_str!("generated_program_std_runtime.rs.txt");
/// What:
///     `TOKIO_RUNTIME_SUPPORT` is the Rust source that runs a future on a current-thread Tokio runtime.
/// Why:
///     A crate whose resolved Tokio lacks `rt-multi-thread` builds only the current-thread runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tokioRuntime = await import('./generated_program_tokio_runtime.rs.txt?raw');
/// ```
const TOKIO_RUNTIME_SUPPORT: &str = include_str!("generated_program_tokio_runtime.rs.txt");
/// What:
///     `TOKIO_MULTI_THREAD_RUNTIME_SUPPORT` is the Rust source that runs a future on a multi-thread Tokio runtime.
/// Why:
///     A crate whose resolved Tokio enables `rt-multi-thread` may use `block_in_place` and multi-thread tasks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tokioMultiThreadRuntime = await import('./generated_program_tokio_multi_thread_runtime.rs.txt?raw');
/// ```
const TOKIO_MULTI_THREAD_RUNTIME_SUPPORT: &str =
    include_str!("generated_program_tokio_multi_thread_runtime.rs.txt");

/// What:
///     `GeneratedInput` is what the generated program evaluates:
///     a validated function call with positional words,
///     or a caller-chosen Rust expression.
/// Why:
///     The two input forms share the manifest and printer but build different call lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GeneratedInput =
///   | { kind: 'words'; functionPath: string; wordCount: number }
///   | { kind: 'expression'; expression: string };
/// ```
// `Copy` lets the lock-fallback loop reuse the same parsed input for both scripts.
#[derive(Clone, Copy)]
pub(crate) enum GeneratedInput<'a> {
    /// What:
    ///     `Words` carries a validated function path and how many positional words to convert.
    /// Why:
    ///     The compiler infers each argument type from the named function's signature.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'words', functionPath: string, wordCount: number }
    /// ```
    Words {
        /// Validated function path inside the library.
        function_path: &'a str,
        /// Number of argument words the generated program declares.
        word_count: usize,
    },
    /// What:
    ///     `Expression` carries Rust source the caller chose to run.
    /// Why:
    ///     The expression can name structs,
    ///     generics,
    ///     methods and closures in the called crate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'expression', expression: string }
    /// ```
    Expression(
        /// What:
        ///     The Rust source text the caller chose to run.
        /// Why:
        ///     It is inserted as source into the generated expression block.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // string
        /// ```
        &'a str,
    ),
}

/// What:
///     The crate and call the generated program must contain.
/// Why:
///     One struct carries every value that differs between calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GeneratedCall = {
///   packageName: string;
///   libraryName: string;
///   crateDirectory: string;
///   input: GeneratedInput;
///   tokioRuntime: GeneratedTokioRuntime | undefined;
/// };
/// ```
pub(crate) struct GeneratedCall<'a> {
    /// Cargo package name used as the dependency key in the script manifest.
    pub(crate) package_name: &'a str,
    /// Library target name used as the Rust path prefix and expression scope.
    pub(crate) library_name: &'a str,
    /// Absolute crate folder written into the path dependency.
    pub(crate) crate_directory: &'a str,
    /// Function call with words,
    /// or a Rust expression.
    pub(crate) input: GeneratedInput<'a>,
    /// Resolved Tokio runtime when the called crate's host graph contains a registry Tokio 1.x.
    pub(crate) tokio_runtime: Option<GeneratedTokioRuntime<'a>>,
}

/// What:
///     `GeneratedTokioRuntime` holds the exact Tokio version and the runtime flavor the generated program builds.
/// Why:
///     The manifest pins the resolved version and the executor matches the crate's enabled Tokio features.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GeneratedTokioRuntime = { version: string; multiThread: boolean };
/// ```
pub(crate) struct GeneratedTokioRuntime<'a> {
    /// Exact resolved Tokio version written into the generated manifest.
    pub(crate) version: &'a str,
    /// Whether the resolved Tokio features include `rt-multi-thread`.
    pub(crate) multi_thread: bool,
}

/// What:
///     `render_generated_program` fills the template with the dependency,
///     arguments and call or expression.
/// Why:
///     Cargo sees a complete single-file package whose body matches the caller's input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderGeneratedProgram(call: GeneratedCall): string {
///   let output = '';
///   let rest = TEMPLATE;
///   for (const [marker, replacement] of REPLACEMENTS) {
///     const [before, after] = rest.splitOnce(marker);
///     output += before + replacement;
///     rest = after;
///   }
///   return output + rest;
/// }
/// ```
pub(crate) fn render_generated_program(call: &GeneratedCall<'_>) -> String {
    // `escape_toml_string` keeps quotes and backslashes inside the dependency path string.
    let mut dependency: String = format!(
        "{} = {{ path = \"{}\" }}",
        call.package_name,
        escape_toml_string(call.crate_directory)
    );
    // `runtime_support` holds the executor source chosen by the called crate's resolved Tokio runtime.
    let runtime_support: &str = match &call.tokio_runtime {
        // What:     A resolved registry Tokio 1.x adds one exact dependency with the runtime features it needs.
        // Why:      A future using Tokio timers or tasks needs a Tokio runtime from the crate's own locked Tokio;
        //           the caller verifies the lock and falls back to the standard executor when a feature changes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // dependency += `\ntokio = { version = "=${version}", default-features = false, features = ["rt"] }`;
        // const runtimeSupport = multiThread ? tokioMultiThreadRuntime : tokioRuntime;
        // ```
        Some(runtime) => {
            // `features` enables every feature the generated runtime code uses, so the call never fails to build.
            let features: &str = if runtime.multi_thread {
                "[\"rt\", \"rt-multi-thread\"]"
            } else {
                "[\"rt\"]"
            };
            dependency.push_str(&format!(
                "\ntokio = {{ version = \"={}\", default-features = false, features = {} }}",
                runtime.version, features
            ));
            if runtime.multi_thread {
                TOKIO_MULTI_THREAD_RUNTIME_SUPPORT
            } else {
                TOKIO_RUNTIME_SUPPORT
            }
        }
        // What:     No Tokio runtime leaves the manifest with only the called crate
        //           and inserts the standard-library executor.
        // Why:      A crate without a usable registry Tokio 1.x needs no new dependency and no Tokio build cost.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const runtimeSupport = stdRuntime;
        // ```
        None => STD_RUNTIME_SUPPORT,
    };
    // What:     The five strings hold the generated words binding, argument declarations,
    //           expression scope open and close, and the call or expression text.
    // Why:      A word call fills argument declarations and a function call,
    //           while an expression imports the crate's public items and stays on its own lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let wordsLine = '';
    // let argumentLines = '';
    // let evaluationOpen = '';
    // let callExpression = '';
    // let evaluationClose = '';
    // ```
    let (words_line, argument_lines, evaluation_open, call_expression, evaluation_close): (
        String,
        String,
        String,
        String,
        String,
    ) = match call.input {
        // What:     `Words { function_path, word_count }` collects runtime words,
        //           builds one declaration per word and passes the converted names to the named library function.
        // Why:      The compiler infers each argument type from the function signature.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wordsLine = 'let words: Vec<String> = std::env::args().skip(1).collect();';
        // const names = Array.from({ length: wordCount }, (_, i) => {
        //   argumentLines += `    let argument_${i} = argument(&words[${i}])?;\n`;
        //   return `argument_${i}`;
        // });
        // ```
        GeneratedInput::Words {
            function_path,
            word_count,
        } => {
            let words_line: String =
                String::from("let words: Vec<String> = ::std::env::args().skip(1).collect();");
            // `String::new()` is an empty growable string for the generated argument declarations.
            let mut argument_lines: String = String::new();
            // `Vec::new()` is an empty growable list of argument variable names.
            let mut argument_names: Vec<String> = Vec::new();
            for index in 0..word_count {
                // `format!` builds the variable name and declaration for this positional word.
                let name: String = format!("argument_{index}");
                argument_lines.push_str(&format!("    let {name} = argument(&words[{index}])?;\n"));
                argument_names.push(name);
            }
            // A function with no parameters takes no argument names.
            let call_expression: String = if argument_names.is_empty() {
                format!("{}::{}()", call.library_name, function_path)
            } else {
                format!(
                    "{}::{}({})",
                    call.library_name,
                    function_path,
                    argument_names.join(", ")
                )
            };
            (
                words_line,
                argument_lines,
                String::new(),
                call_expression,
                String::new(),
            )
        }
        // What:     `Expression(expression)` opens a block that imports the called crate's public items,
        //           then inserts the caller's Rust source as the match scrutinee.
        // Why:      The crate's types,
        //           functions and traits can be named without qualification,
        //           the explicit printer trait keeps template names unshadowed,
        //           and the newlines around the source keep a trailing `//` comment from swallowing the closing text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const open = `{\n        use ::${libraryName}::*;\n        use crate::RustCliFyOutput;\n        use crate::RustCliFyAwait;`;
        // return ['', '', open, expression, '}'];
        // ```
        GeneratedInput::Expression(expression) => {
            let evaluation_open: String = format!(
                "{{\n        #[allow(unused_imports)]\n        use ::{}::*;\n        #[allow(unused_imports)]\n        use crate::RustCliFyOutput;\n        #[allow(unused_imports)]\n        use crate::RustCliFyAwait;",
                call.library_name
            );
            let call_expression: String = if expression_needs_block(expression) {
                format!("{{\n{expression}\n}}")
            } else {
                String::from(expression)
            };
            (
                String::new(),
                String::new(),
                evaluation_open,
                call_expression,
                String::from("}"),
            )
        }
    };
    // Fill each placeholder in one pass over the template so a path containing a marker
    // cannot be substituted a second time.
    let mut output: String = String::new();
    let mut remaining: &str = PROGRAM_TEMPLATE;
    let replacements: [(&str, &str); 7] = [
        ("__RUST_CLI_FY_DEPENDENCY__", dependency.as_str()),
        ("__RUST_CLI_FY_RUNTIME_SUPPORT__", runtime_support),
        ("__RUST_CLI_FY_WORDS__", words_line.as_str()),
        ("__RUST_CLI_FY_ARGUMENTS__", argument_lines.as_str()),
        ("__RUST_CLI_FY_EVALUATION_OPEN__", evaluation_open.as_str()),
        ("__RUST_CLI_FY_CALL__", call_expression.as_str()),
        (
            "__RUST_CLI_FY_EVALUATION_CLOSE__",
            evaluation_close.as_str(),
        ),
    ];
    for (marker, replacement) in replacements {
        // `split_once` finds the marker in the template only, never inside an inserted value.
        let (before, after) = remaining
            .split_once(marker)
            .expect("the generated program template holds each placeholder once");
        output.push_str(before);
        output.push_str(replacement);
        remaining = after;
    }
    output.push_str(remaining);
    return output;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "generated_program_tests.rs"]
mod tests;
