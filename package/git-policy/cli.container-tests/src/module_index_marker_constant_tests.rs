//! What:
//!  Contract test that the marker lines and words match the linter's own constant source.
//! Why:
//!  The split writes the linter's marker,
//!  and the captured TypeScript test reads the linter source to prove they agree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // it({ name: "writes the marker the linter's own constant holds", ... });
//! ```

/// Import the repository root helper to locate the linter constant source.
use crate::container_image_base_image_constants::repository_root;
/// Import the marker lines and words.
use crate::module_index_parts::{
    MARKER_LINES,
    MARKER_WORDS,
};

#[test]
fn writes_the_marker_the_linters_own_constant_holds() {
    let path = repository_root().join("package/linter/monochromatic-lint/src/layout_top_doc.rs");
    let source: String = std::fs::read_to_string(path).expect("linter top doc source is readable");
    let declaration: &str = "pub const LIST_MARKER: &str = \"";
    let start: usize = source
        .find(declaration)
        .expect("linter declares LIST_MARKER");
    let rest: &str = &source[start + declaration.len()..];
    let end: usize = rest.find('"').expect("LIST_MARKER has a closing quote");
    let expected: &str = &rest[..end];
    assert!(!expected.is_empty());
    assert_eq!(MARKER_WORDS, expected);
    let written: String = MARKER_LINES
        .iter()
        .map(|line| return line[3..].trim())
        .collect::<Vec<&str>>()
        .join(" ");
    assert_eq!(written, expected);
}
