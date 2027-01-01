//! What:
//!  Reporting controls for suspicious non-closing fence delimiters.
//! Why:
//!  The rule must catch the labelled delimiter that hides following sections while legitimate nested fences and
//!  ordinary code comments stay quiet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Parse fixtures, assert one finding with its line and no edit for bad inputs, and no finding for nested examples.
//! ```

/// Import the real rule under test.
use super::{
    ID,
    non_closing_fence_delimiter,
};
/// Import the diagnostic and severity types the rule reports.
use crate::diagnostic::{
    Diagnostic,
    Severity,
};
/// Import the native parser interface.
use crate::markdown_source::MarkdownSource;

/// Parse one fixture and run the rule at error severity.
fn check(source: &str) -> Vec<Diagnostic> {
    let context: MarkdownSource =
        MarkdownSource::new(String::from("fence.md"), String::from(source), false)
            .expect("fixture parses");
    return non_closing_fence_delimiter(&context, Severity::Error);
}

/// A labelled shorter delimiter inside a closed larger fence is reported at its own line and never rewritten.
#[test]
fn reports_a_labelled_delimiter_inside_a_longer_fence() {
    let source: &str = "````text\n```text\n## Hidden heading\n```text\n````\n";
    let findings: Vec<Diagnostic> = check(source);
    assert_eq!(findings.len(), 1, "{source}");
    assert_eq!(findings[0].code, ID);
    assert_eq!(findings[0].severity, Severity::Error);
    assert_eq!(findings[0].labels[0].span.line, 4);
    assert!(findings[0].fix.is_none());
}

/// A labelled line at the end of a three-backtick block cannot close it and is reported where it stands.
#[test]
fn reports_a_labelled_line_that_cannot_close_the_fence() {
    let source: &str = "```text\n```text\n";
    let findings: Vec<Diagnostic> = check(source);
    assert_eq!(findings.len(), 1, "{source}");
    assert_eq!(findings[0].labels[0].span.line, 2);
}

/// A labelled closer whose run matches the outer block is reported before it swallows the prose after it.
#[test]
fn reports_a_labelled_closer_with_the_outer_run_length() {
    let source: &str = "````text\nbody\n````text\n\n## Heading\n";
    let findings: Vec<Diagnostic> = check(source);
    assert_eq!(findings.len(), 1, "{source}");
    assert_eq!(findings[0].labels[0].span.line, 3);
}

/// A nested labelled fence with its own bare closer is a legitimate example and stays quiet.
#[test]
fn accepts_legitimate_nested_fences() {
    for source in [
        "````markdown\n```js\nconst x = 1;\n```\n````\n",
        "````text\n```\nplain nested example\n```\n````\n",
        "````text\n   ```js\n   const x = 1;\n   ```\n````\n",
        "````text\n    ```text\n    not a fence\n````\n",
        "````text\n~~~rs\nfn main() {}\n~~~\n````\n",
        "````diff\n--- a\n+++ b\n ```js\n+code\n````\n",
    ] {
        assert!(check(source).is_empty(), "{source}");
    }
}

/// Ordinary closed fences and a comment beginning with a hash are not suspicious.
#[test]
fn accepts_closed_fences_and_hash_comments() {
    for source in [
        "## Heading\n\n```text\n# a shell comment\n```\n",
        "````text\nno fence delimiter\n````\n",
        "~~~\n# another comment\n~~~\n",
    ] {
        assert!(check(source).is_empty(), "{source}");
    }
}
