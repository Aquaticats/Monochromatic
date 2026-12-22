//! Controls for reading a program path out of an App Paths value.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// A quoted path loses its quotes and outer spaces.
#[test]
fn quoted_value_loses_quotes() {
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
    assert_eq!(app_path_program("   "), "");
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
