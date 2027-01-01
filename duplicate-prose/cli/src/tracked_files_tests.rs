//! What:
//!     Unit controls for recognizing Markdown paths.
//! Why:
//!     Only `.md` and `.mdx` files are read,
//!     and paired files must pass the same check.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tracked_files.test.ts
//! ```

/// Import the Markdown path check from the parent module.
/// What:
///     `super::*` brings `is_markdown_path` into the test module.
/// Why:
///     These cases cover extension case and paths whose folders contain dots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMarkdownPath } from './tracked_files.ts';
/// ```
use super::*;

/// What:
///     Checks that `.md` and `.mdx` names count whatever the extension case.
/// Why:
///     A tracked Markdown file may use an uppercase extension and still be Markdown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('Markdown extensions are recognized in either case', () => { ... });
/// ```
#[test]
fn markdown_extensions_are_recognized_in_either_case() {
    assert!(is_markdown_path("README.md"));
    assert!(is_markdown_path("docs/page.mdx"));
    assert!(is_markdown_path("README.MD"));
    assert!(is_markdown_path("docs/page.MDX"));
}

/// What:
///     Checks that non-Markdown extensions and missing extensions are refused.
/// Why:
///     A dot in a parent folder or a similar extension such as `.markdown` is not one of the accepted endings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('non-Markdown paths are refused', () => { ... });
/// ```
#[test]
fn non_markdown_paths_are_refused() {
    assert!(!is_markdown_path("package.json"));
    assert!(!is_markdown_path("src/main.rs"));
    assert!(!is_markdown_path("docs/page.markdown"));
    assert!(!is_markdown_path("folder.with.dots/README"));
    assert!(!is_markdown_path("AGENTS.md.bak"));
}
