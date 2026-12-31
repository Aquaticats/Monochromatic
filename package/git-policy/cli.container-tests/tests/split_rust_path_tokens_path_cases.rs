//! Captured path-in-text cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod split_rust_path_tokens_corpus_support;

use split_rust_path_tokens_corpus_support::run_case;

/// Captured case block-comment-list-closes-inside-comment.
#[test]
fn paths_in_block_comment_list_closes_inside_comment() {
    run_case("block-comment-list-closes-inside-comment");
}

/// Captured case block-comment-margin-not-glob.
#[test]
fn paths_in_block_comment_margin_not_glob() {
    run_case("block-comment-margin-not-glob");
}

/// Captured case block-comment-nested-comment-end.
#[test]
fn paths_in_block_comment_nested_comment_end() {
    run_case("block-comment-nested-comment-end");
}

/// Captured case block-comment-unclosed-list-ends-at-comment-end.
#[test]
fn paths_in_block_comment_unclosed_list_ends_at_comment_end() {
    run_case("block-comment-unclosed-list-ends-at-comment-end");
}

/// Captured case brace-list-empty-names-before-glob.
#[test]
fn paths_in_brace_list_empty_names_before_glob() {
    run_case("brace-list-empty-names-before-glob");
}

/// Captured case brace-list-with-trailing-comma.
#[test]
fn paths_in_brace_list_with_trailing_comma() {
    run_case("brace-list-with-trailing-comma");
}

/// Captured case brace-without-separator-is-no-list.
#[test]
fn paths_in_brace_without_separator_is_no_list() {
    run_case("brace-without-separator-is-no-list");
}

/// Captured case byte-string-and-char-literal-markers.
#[test]
fn paths_in_byte_string_and_char_literal_markers() {
    run_case("byte-string-and-char-literal-markers");
}

/// Captured case colon-only-segments.
#[test]
fn paths_in_colon_only_segments() {
    run_case("colon-only-segments");
}

/// Captured case create-empty-text.
#[test]
fn paths_in_empty_text() {
    run_case("create-empty-text");
}

/// Captured case empty-brace-list-after-crate.
#[test]
fn paths_in_empty_brace_list_after_crate() {
    run_case("empty-brace-list-after-crate");
}

/// Captured case grouped-relative-prefix-and-nested-list.
#[test]
fn paths_in_grouped_relative_prefix_and_nested_list() {
    run_case("grouped-relative-prefix-and-nested-list");
}

/// Captured case lifetime-vs-char-literal.
#[test]
fn paths_in_lifetime_vs_char_literal() {
    run_case("lifetime-vs-char-literal");
}

/// Captured case line-comment-real-use-inside-comment-counted.
#[test]
fn paths_in_line_comment_real_use_inside_comment_counted() {
    run_case("line-comment-real-use-inside-comment-counted");
}

/// Captured case list-entries-aliases-and-globs.
#[test]
fn paths_in_list_entries_aliases_and_globs() {
    run_case("list-entries-aliases-and-globs");
}

/// Captured case list-entry-attributes-skipped.
#[test]
fn paths_in_list_entry_attributes_skipped() {
    run_case("list-entry-attributes-skipped");
}

/// Captured case list-inside-line-comment-read-inside-comment.
#[test]
fn paths_in_list_inside_line_comment_read_inside_comment() {
    run_case("list-inside-line-comment-read-inside-comment");
}

/// Captured case literal-path-text-counted.
#[test]
fn paths_in_literal_path_text_counted() {
    run_case("literal-path-text-counted");
}

/// Captured case many-paths-and-order.
#[test]
fn paths_in_many_paths_and_order() {
    run_case("many-paths-and-order");
}

/// Captured case nested-comment-with-path-inside-and-outside.
#[test]
fn paths_in_nested_comment_with_path_inside_and_outside() {
    run_case("nested-comment-with-path-inside-and-outside");
}

/// Captured case path-at-text-start-and-after-punctuation.
#[test]
fn paths_in_path_at_text_start_and_after_punctuation() {
    run_case("path-at-text-start-and-after-punctuation");
}

/// Captured case path-beginnings-bare-and-grouped-relative.
#[test]
fn paths_in_path_beginnings_bare_and_grouped_relative() {
    run_case("path-beginnings-bare-and-grouped-relative");
}

/// Captured case path-beginnings-crate-self-super.
#[test]
fn paths_in_path_beginnings_crate_self_super() {
    run_case("path-beginnings-crate-self-super");
}

/// Captured case path-beginnings-not-inside-longer-names.
#[test]
fn paths_in_path_beginnings_not_inside_longer_names() {
    run_case("path-beginnings-not-inside-longer-names");
}

/// Captured case paths-in-brace-list-skip-inside-entry.
#[test]
fn paths_in_paths_in_brace_list_skip_inside_entry() {
    run_case("paths-in-brace-list-skip-inside-entry");
}

/// Captured case path-with-trailing-separator.
#[test]
fn paths_in_path_with_trailing_separator() {
    run_case("path-with-trailing-separator");
}

/// Captured case raw-string-with-hashes-marker-and-quote.
#[test]
fn paths_in_raw_string_with_hashes_marker_and_quote() {
    run_case("raw-string-with-hashes-marker-and-quote");
}

/// TypeScript case:
/// round 5 reads a list after a comment marker a text literal writes,
/// and the glob entry the list writes.
#[test]
fn round_5_reads_a_list_after_a_comment_marker_a_text_literal_writes_and_the_glob_entry_the_list_writes()
 {
    run_case("round-five-list-after-text-literal-comment-marker-and-glob");
}

/// TypeScript case:
/// round 5 reads an entry after a comment marker a text literal writes,
/// and a line comment that seems to cut it off.
#[test]
fn round_5_reads_an_entry_after_a_comment_marker_a_text_literal_writes_and_a_line_comment_that_seems_to_cut_it_off()
 {
    run_case("round-five-entry-after-text-literal-comment-marker-and-line-comment");
}

/// TypeScript case:
/// round 5 reads every entry of a list whose line writes a `//` inside a text literal.
#[test]
fn round_5_reads_every_entry_of_a_list_whose_line_writes_a_line_comment_inside_a_text_literal() {
    run_case("round-five-list-line-writes-line-comment-marker-inside-text-literal");
}

/// TypeScript case:
/// round 5 reads a list after a `/*` a raw text literal with hashes writes,
/// and the glob entry the list writes.
#[test]
fn round_5_reads_a_list_after_a_comment_marker_a_raw_text_literal_with_hashes_writes_and_the_glob_entry_the_list_writes()
 {
    run_case("round-five-list-after-raw-text-literal-with-hashes");
}

/// TypeScript guard:
/// round 5 reads a real use after a lifetime context and a block comment that holds a quote.
#[test]
fn guard_round_5_reads_a_real_use_after_a_lifetime_context_and_a_block_comment_that_holds_a_quote()
{
    run_case("round-five-real-use-after-lifetime-and-block-comment-with-quote");
}

/// TypeScript guard:
/// round 5 reads a real use after a comment marker a text literal writes and never closes.
#[test]
fn guard_round_5_reads_a_real_use_after_a_comment_marker_a_text_literal_writes_and_never_closes() {
    run_case("round-five-real-use-after-unclosed-comment-marker-in-text-literal");
}

/// Captured case unclosed-brace-list-at-text-end.
#[test]
fn paths_in_unclosed_brace_list_at_text_end() {
    run_case("unclosed-brace-list-at-text-end");
}

/// Captured case unicode-text-outside-paths.
#[test]
fn paths_in_unicode_text_outside_paths() {
    run_case("unicode-text-outside-paths");
}
