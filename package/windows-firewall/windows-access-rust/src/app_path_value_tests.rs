//! Controls for reading a program path out of an App Paths value.

/// What:
///     `use super::*;` pulls every name of `app_path_value.rs` into this test module,
///     including the function `app_path_program` and any private helper.
/// Why:
///     The controls below pass quoted,
///     bare and unclosed App Paths values to that one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as appPathValue from './app_path_value.ts';
/// ```
use super::*;

/// A quoted path loses its quotes and outer spaces.
#[test]
fn quoted_value_loses_quotes() {
    // What:     `r#"..."#` is a raw string: backslashes are literal text
    //           and `#` lets the string hold its own double quotes.
    // Why:      Windows paths hold backslashes that an ordinary Rust string would escape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(appPathProgram('  "C:\\Program Files\\App\\app.exe"  '), 'C:\\Program Files\\App\\app.exe');
    // ```
    assert_eq!(
        app_path_program(r#"  "C:\Program Files\App\app.exe"  "#),
        r"C:\Program Files\App\app.exe"
    );
}

/// An unquoted path keeps its inner spaces.
#[test]
fn unquoted_value_keeps_spaces() {
    assert_eq!(
        app_path_program(r"C:\Program Files\App\app.exe"),
        r"C:\Program Files\App\app.exe"
    );
}

/// An empty value stays empty and an unclosed quote leaves the text without the quote.
#[test]
fn empty_and_unclosed_values_are_handled() {
    // `app_path_program` returns an owned `String`, compared here against a string literal.
    assert_eq!(app_path_program("   "), "");
    // The raw string `r#""C:\broken"#` holds one quote with no closing quote after the path.
    assert_eq!(app_path_program(r#""C:\broken"#), r"C:\broken");
}

/// Text after the closing quote is ignored,
/// as a quoted command line would have arguments there.
#[test]
fn quoted_value_stops_at_closing_quote() {
    assert_eq!(
        app_path_program(r#""C:\App\app.exe" --flag"#),
        r"C:\App\app.exe"
    );
}
