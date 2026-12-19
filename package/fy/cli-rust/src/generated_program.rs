//! What:
//!     Renders the Cargo script that calls one function of the called crate.
//! Why:
//!     The script is ordinary Rust source;
//!     the compiler infers each word's type from the called function's signature.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function renderGeneratedProgram(call: GeneratedCall): string
//! ```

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
///     with three placeholders filled in by `render_generated_program`.
/// Why:
///     Keeping the adapter and printing code in one file keeps this module short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import template from './generated_program_template.rs.txt?raw';
/// ```
const PROGRAM_TEMPLATE: &str = include_str!("generated_program_template.rs.txt");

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
///   functionPath: string;
///   wordCount: number;
/// };
/// ```
pub(crate) struct GeneratedCall<'a> {
    /// Cargo package name used as the dependency key in the script manifest.
    pub(crate) package_name: &'a str,
    /// Library target name used as the Rust path prefix.
    pub(crate) library_name: &'a str,
    /// Absolute crate folder written into the path dependency.
    pub(crate) crate_directory: &'a str,
    /// Validated function path inside the library.
    pub(crate) function_path: &'a str,
    /// Number of argument words the generated program declares.
    pub(crate) word_count: usize,
}

/// What:
///     `render_generated_program` fills the template with the dependency,
///     arguments and call.
/// Why:
///     Cargo sees a complete single-file package whose call matches the caller's words.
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
    let dependency: String = format!(
        "{} = {{ path = \"{}\" }}",
        call.package_name,
        escape_toml_string(call.crate_directory)
    );
    // `String::new()` is an empty growable string for the generated argument declarations.
    let mut argument_lines: String = String::new();
    // `Vec::new()` is an empty growable list of argument variable names.
    let mut argument_names: Vec<String> = Vec::new();
    for index in 0..call.word_count {
        // `format!` builds the variable name and declaration for this positional word.
        let name: String = format!("argument_{index}");
        argument_lines.push_str(&format!("    let {name} = argument(&words[{index}])?;\n"));
        argument_names.push(name);
    }
    // A function with no parameters takes no argument names.
    let call_expression: String = if argument_names.is_empty() {
        format!("{}::{}()", call.library_name, call.function_path)
    } else {
        format!(
            "{}::{}({})",
            call.library_name,
            call.function_path,
            argument_names.join(", ")
        )
    };
    // Fill each placeholder in one pass over the template so a path containing a marker
    // cannot be substituted a second time.
    let mut output: String = String::new();
    let mut remaining: &str = PROGRAM_TEMPLATE;
    let replacements: [(&str, &str); 3] = [
        ("__RUST_CLI_FY_DEPENDENCY__", dependency.as_str()),
        ("__RUST_CLI_FY_ARGUMENTS__", argument_lines.as_str()),
        ("__RUST_CLI_FY_CALL__", call_expression.as_str()),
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
