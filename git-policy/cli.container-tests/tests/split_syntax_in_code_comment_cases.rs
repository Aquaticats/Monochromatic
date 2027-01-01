//! Captured TypeScript cases for the captured TypeScript comment and literal piece cases.

use monochromatic_empty_home as _;

mod split_syntax_in_code_support;

use split_syntax_in_code_support::run_case;

/// Captured case:
/// block_comment_end_of_plain_comment.
#[test]
fn block_comment_end_of_plain_comment() {
    run_case("block_comment_end_of_plain_comment");
}

/// Captured case:
/// block_comment_end_of_nested_comment.
#[test]
fn block_comment_end_of_nested_comment() {
    run_case("block_comment_end_of_nested_comment");
}

/// Captured case:
/// block_comment_end_of_unclosed_comment_is_text_length.
#[test]
fn block_comment_end_of_unclosed_comment_is_text_length() {
    run_case("block_comment_end_of_unclosed_comment_is_text_length");
}

/// Captured case:
/// block_comment_end_of_marks_the_closing_characters.
#[test]
fn block_comment_end_of_marks_the_closing_characters() {
    run_case("block_comment_end_of_marks_the_closing_characters");
}

/// Captured case:
/// block_comment_end_of_open_past_text_end.
#[test]
fn block_comment_end_of_open_past_text_end() {
    run_case("block_comment_end_of_open_past_text_end");
}

/// Captured case:
/// non_code_pieces_in_empty_text.
#[test]
fn non_code_pieces_in_empty_text() {
    run_case("non_code_pieces_in_empty_text");
}

/// Captured case:
/// non_code_pieces_in_code_only.
#[test]
fn non_code_pieces_in_code_only() {
    run_case("non_code_pieces_in_code_only");
}

/// Captured case:
/// non_code_pieces_in_line_comment_to_line_end.
#[test]
fn non_code_pieces_in_line_comment_to_line_end() {
    run_case("non_code_pieces_in_line_comment_to_line_end");
}

/// Captured case:
/// non_code_pieces_in_line_comment_at_end_without_newline.
#[test]
fn non_code_pieces_in_line_comment_at_end_without_newline() {
    run_case("non_code_pieces_in_line_comment_at_end_without_newline");
}

/// Captured case:
/// non_code_pieces_in_block_comment_keeps_nesting.
#[test]
fn non_code_pieces_in_block_comment_keeps_nesting() {
    run_case("non_code_pieces_in_block_comment_keeps_nesting");
}

/// Captured case:
/// non_code_pieces_in_unclosed_block_comment_ends_at_text_end.
#[test]
fn non_code_pieces_in_unclosed_block_comment_ends_at_text_end() {
    run_case("non_code_pieces_in_unclosed_block_comment_ends_at_text_end");
}

/// Captured case:
/// non_code_pieces_in_string_literal.
#[test]
fn non_code_pieces_in_string_literal() {
    run_case("non_code_pieces_in_string_literal");
}

/// Captured case:
/// non_code_pieces_in_unclosed_string_literal.
#[test]
fn non_code_pieces_in_unclosed_string_literal() {
    run_case("non_code_pieces_in_unclosed_string_literal");
}

/// Captured case:
/// non_code_pieces_in_character_literal_and_lifetime.
#[test]
fn non_code_pieces_in_character_literal_and_lifetime() {
    run_case("non_code_pieces_in_character_literal_and_lifetime");
}

/// Captured case:
/// non_code_pieces_in_escaped_character_literal.
#[test]
fn non_code_pieces_in_escaped_character_literal() {
    run_case("non_code_pieces_in_escaped_character_literal");
}

/// Captured case:
/// non_code_pieces_in_raw_string_with_hashes.
#[test]
fn non_code_pieces_in_raw_string_with_hashes() {
    run_case("non_code_pieces_in_raw_string_with_hashes");
}

/// Captured case:
/// non_code_pieces_in_raw_string_unclosed_ends_at_text_end.
#[test]
fn non_code_pieces_in_raw_string_unclosed_ends_at_text_end() {
    run_case("non_code_pieces_in_raw_string_unclosed_ends_at_text_end");
}

/// Captured case:
/// non_code_pieces_in_byte_string_and_byte_character.
#[test]
fn non_code_pieces_in_byte_string_and_byte_character() {
    run_case("non_code_pieces_in_byte_string_and_byte_character");
}

/// Captured case:
/// non_code_pieces_in_byte_raw_string.
#[test]
fn non_code_pieces_in_byte_raw_string() {
    run_case("non_code_pieces_in_byte_raw_string");
}

/// Captured case:
/// non_code_pieces_in_slash_inside_literal_opens_no_comment.
#[test]
fn non_code_pieces_in_slash_inside_literal_opens_no_comment() {
    run_case("non_code_pieces_in_slash_inside_literal_opens_no_comment");
}

/// Captured case:
/// non_code_pieces_in_quote_inside_block_comment_opens_no_literal.
#[test]
fn non_code_pieces_in_quote_inside_block_comment_opens_no_literal() {
    run_case("non_code_pieces_in_quote_inside_block_comment_opens_no_literal");
}

/// Captured case:
/// non_code_pieces_in_quote_inside_line_comment_opens_no_literal.
#[test]
fn non_code_pieces_in_quote_inside_line_comment_opens_no_literal() {
    run_case("non_code_pieces_in_quote_inside_line_comment_opens_no_literal");
}

/// Captured case:
/// non_code_pieces_in_unicode_before_and_inside_pieces.
#[test]
fn non_code_pieces_in_unicode_before_and_inside_pieces() {
    run_case("non_code_pieces_in_unicode_before_and_inside_pieces");
}

/// Captured case:
/// non_code_pieces_in_astral_character_literal_is_a_lifetime_quote.
#[test]
fn non_code_pieces_in_astral_character_literal_is_a_lifetime_quote() {
    run_case("non_code_pieces_in_astral_character_literal_is_a_lifetime_quote");
}

/// Captured case:
/// non_code_pieces_in_unicode_accented_character_literal.
#[test]
fn non_code_pieces_in_unicode_accented_character_literal() {
    run_case("non_code_pieces_in_unicode_accented_character_literal");
}

/// Captured case:
/// comment_held_at_code_has_no_comment.
#[test]
fn comment_held_at_code_has_no_comment() {
    run_case("comment_held_at_code_has_no_comment");
}

/// Captured case:
/// comment_held_at_inside_block_comment.
#[test]
fn comment_held_at_inside_block_comment() {
    run_case("comment_held_at_inside_block_comment");
}

/// Captured case:
/// comment_held_at_inside_nested_block_comment.
#[test]
fn comment_held_at_inside_nested_block_comment() {
    run_case("comment_held_at_inside_nested_block_comment");
}

/// Captured case:
/// comment_held_at_after_block_comment_close_is_code.
#[test]
fn comment_held_at_after_block_comment_close_is_code() {
    run_case("comment_held_at_after_block_comment_close_is_code");
}

/// Captured case:
/// comment_held_at_inside_line_comment.
#[test]
fn comment_held_at_inside_line_comment() {
    run_case("comment_held_at_inside_line_comment");
}

/// Captured case:
/// comment_held_at_line_comment_to_text_end.
#[test]
fn comment_held_at_line_comment_to_text_end() {
    run_case("comment_held_at_line_comment_to_text_end");
}

/// Captured case:
/// comment_held_at_line_comment_run_extends_over_continuation_lines.
#[test]
fn comment_held_at_line_comment_run_extends_over_continuation_lines() {
    run_case("comment_held_at_line_comment_run_extends_over_continuation_lines");
}

/// Captured case:
/// comment_held_at_line_comment_run_extends_over_indented_comment_line.
#[test]
fn comment_held_at_line_comment_run_extends_over_indented_comment_line() {
    run_case("comment_held_at_line_comment_run_extends_over_indented_comment_line");
}

/// Captured case:
/// comment_held_at_line_comment_run_stops_when_gap_holds_code.
#[test]
fn comment_held_at_line_comment_run_stops_when_gap_holds_code() {
    run_case("comment_held_at_line_comment_run_stops_when_gap_holds_code");
}

/// Captured case:
/// comment_held_at_line_comment_run_stops_at_a_blank_line.
#[test]
fn comment_held_at_line_comment_run_stops_at_a_blank_line() {
    run_case("comment_held_at_line_comment_run_stops_at_a_blank_line");
}

/// Captured case:
/// comment_held_at_line_comment_run_stops_at_block_comment.
#[test]
fn comment_held_at_line_comment_run_stops_at_block_comment() {
    run_case("comment_held_at_line_comment_run_stops_at_block_comment");
}

/// Captured case:
/// comment_held_at_inside_literal_with_line_marker_is_no_comment.
#[test]
fn comment_held_at_inside_literal_with_line_marker_is_no_comment() {
    run_case("comment_held_at_inside_literal_with_line_marker_is_no_comment");
}

/// Captured case:
/// comment_held_at_inside_literal_with_block_marker_is_no_comment.
#[test]
fn comment_held_at_inside_literal_with_block_marker_is_no_comment() {
    run_case("comment_held_at_inside_literal_with_block_marker_is_no_comment");
}

/// Captured case:
/// comment_held_at_positions_count_utf16_code_units.
#[test]
fn comment_held_at_positions_count_utf16_code_units() {
    run_case("comment_held_at_positions_count_utf16_code_units");
}

/// Captured case:
/// is_the_comments_margin_accepts_a_leading_star.
#[test]
fn is_the_comments_margin_accepts_a_leading_star() {
    run_case("is_the_comments_margin_accepts_a_leading_star");
}

/// Captured case:
/// is_the_comments_margin_accepts_a_star_at_text_start.
#[test]
fn is_the_comments_margin_accepts_a_star_at_text_start() {
    run_case("is_the_comments_margin_accepts_a_star_at_text_start");
}

/// Captured case:
/// is_the_comments_margin_rejects_a_star_after_a_name.
#[test]
fn is_the_comments_margin_rejects_a_star_after_a_name() {
    run_case("is_the_comments_margin_rejects_a_star_after_a_name");
}

/// Captured case:
/// is_the_comments_margin_rejects_another_star_before_it.
#[test]
fn is_the_comments_margin_rejects_another_star_before_it() {
    run_case("is_the_comments_margin_rejects_another_star_before_it");
}

/// Captured case:
/// is_the_comments_margin_rejects_a_non_star_character.
#[test]
fn is_the_comments_margin_rejects_a_non_star_character() {
    run_case("is_the_comments_margin_rejects_a_non_star_character");
}

/// Captured case:
/// is_the_comments_margin_is_false_past_text_end.
#[test]
fn is_the_comments_margin_is_false_past_text_end() {
    run_case("is_the_comments_margin_is_false_past_text_end");
}

/// Captured case:
/// is_the_comments_margin_uses_javascript_whitespace.
#[test]
fn is_the_comments_margin_uses_javascript_whitespace() {
    run_case("is_the_comments_margin_uses_javascript_whitespace");
}

/// Captured case:
/// is_the_comments_margin_keeps_u0085_untrimmed.
#[test]
fn is_the_comments_margin_keeps_u0085_untrimmed() {
    run_case("is_the_comments_margin_keeps_u0085_untrimmed");
}
