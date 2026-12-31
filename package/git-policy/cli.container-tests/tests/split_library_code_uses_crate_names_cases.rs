//! What:
//!  Captured crate-name path cases.
//! Why:
//!  These cases pin identifier touching,
//!  brace-list expansion,
//!  comment limits and spelling against the TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const name of cases) assert.deepStrictEqual(run(name), expected(name));
//! ```

use monochromatic_empty_home as _;

mod split_library_code_uses_corpus_support;

use split_library_code_uses_corpus_support::run_cases;

#[test]
fn split_library_code_uses_crate_paths_basic_and_groups() {
    run_cases(&[
        "crate-paths-basic-use",
        "crate-paths-brace-list",
        "crate-paths-nested-braces",
        "crate-paths-glob-entry",
        "crate-paths-alias-dropped",
        "crate-paths-attribute-skipped",
        "crate-paths-trailing-comma",
        "crate-paths-empty-entry-before-comma",
        "crate-paths-empty-brace-list",
        "crate-paths-brace-after-separator",
    ]);
}

#[test]
fn split_library_code_uses_crate_paths_boundaries_and_rejections() {
    run_cases(&[
        "crate-paths-not-inside-longer-names",
        "crate-paths-at-start",
        "crate-paths-after-punctuation-and-in-literal",
        "crate-paths-needs-separator",
        "crate-paths-brace-without-separator",
        "crate-paths-empty-crates-list",
        "crate-paths-empty-text",
        "crate-paths-trailing-separator",
        "crate-paths-empty-segments-dropped",
        "crate-paths-after-brace-list-resumes",
        "crate-paths-inside-brace-entry-not-rescanned",
    ]);
}

#[test]
fn split_library_code_uses_crate_paths_comments_literals_and_unicode() {
    run_cases(&[
        "crate-paths-brace-list-in-line-comment",
        "crate-paths-brace-list-in-block-comment",
        "crate-paths-block-comment-nested-and-margin",
        "crate-paths-unclosed-brace-list-in-line-comment",
        "crate-paths-unclosed-brace-list-at-end",
        "crate-paths-unicode-before",
        "crate-paths-string-literal-brace-list",
        "crate-paths-raw-string",
    ]);
}

#[test]
fn split_library_code_uses_crate_paths_order_and_spelling() {
    run_cases(&[
        "crate-paths-multiple-crates-in-text-order",
        "crate-paths-duplicate-spelling-first-crate-wins",
        "crate-paths-duplicate-spelling-other-order",
        "crate-paths-cli-and-multiple-crates",
    ]);
}
