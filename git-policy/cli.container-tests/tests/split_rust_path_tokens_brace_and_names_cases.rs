//! Captured brace-list and name-run cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod split_rust_path_tokens_corpus_support;

use split_rust_path_tokens_corpus_support::run_case;

/// Captured case brace-after-unicode.
#[test]
fn brace_list_after_unicode() {
    run_case("brace-after-unicode");
}

/// Captured case brace-alias-dropped.
#[test]
fn brace_list_alias_dropped() {
    run_case("brace-alias-dropped");
}

/// Captured case brace-alpha-bravo.
#[test]
fn brace_list_alpha_bravo() {
    run_case("brace-alpha-bravo");
}

/// Captured case brace-attributes.
#[test]
fn brace_list_attributes() {
    run_case("brace-attributes");
}

/// Captured case brace-before-opening-brace.
#[test]
fn brace_list_before_opening_brace() {
    run_case("brace-before-opening-brace");
}

/// Captured case brace-block-comment.
#[test]
fn brace_list_block_comment() {
    run_case("brace-block-comment");
}

/// Captured case brace-block-comment-margin.
#[test]
fn brace_list_block_comment_margin() {
    run_case("brace-block-comment-margin");
}

/// Captured case brace-empty.
#[test]
fn brace_list_empty() {
    run_case("brace-empty");
}

/// Captured case brace-glob-first.
#[test]
fn brace_list_glob_first() {
    run_case("brace-glob-first");
}

/// Captured case brace-inside-text.
#[test]
fn brace_list_inside_text() {
    run_case("brace-inside-text");
}

/// Captured case brace-line-comment.
#[test]
fn brace_list_line_comment() {
    run_case("brace-line-comment");
}

/// Captured case brace-line-comment-unclosed.
#[test]
fn brace_list_line_comment_unclosed() {
    run_case("brace-line-comment-unclosed");
}

/// Captured case brace-literal-marker-inside-entry.
#[test]
fn brace_list_literal_marker_inside_entry() {
    run_case("brace-literal-marker-inside-entry");
}

/// Captured case brace-nested-lists.
#[test]
fn brace_list_nested_lists() {
    run_case("brace-nested-lists");
}

/// Captured case brace-past-end.
#[test]
fn brace_list_past_end() {
    run_case("brace-past-end");
}

/// Captured case brace-unclosed-at-end.
#[test]
fn brace_list_unclosed_at_end() {
    run_case("brace-unclosed-at-end");
}

/// Captured case names-after-unicode.
#[test]
fn names_from_after_unicode() {
    run_case("names-after-unicode");
}

/// Captured case names-empty-segments.
#[test]
fn names_from_empty_segments() {
    run_case("names-empty-segments");
}

/// Captured case names-empty-text.
#[test]
fn names_from_empty_text() {
    run_case("names-empty-text");
}

/// Captured case names-from-middle.
#[test]
fn names_from_middle() {
    run_case("names-from-middle");
}

/// Captured case names-non-name-start.
#[test]
fn names_from_non_name_start() {
    run_case("names-non-name-start");
}

/// Captured case names-past-end.
#[test]
fn names_from_past_end() {
    run_case("names-past-end");
}

/// Captured case names-run-basic.
#[test]
fn names_from_run_basic() {
    run_case("names-run-basic");
}

/// Captured case names-then-punct.
#[test]
fn names_from_then_punctuation() {
    run_case("names-then-punct");
}
