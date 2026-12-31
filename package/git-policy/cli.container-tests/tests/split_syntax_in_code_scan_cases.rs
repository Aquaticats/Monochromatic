//! Captured TypeScript cases for the captured TypeScript line scan and code blanking cases.

use monochromatic_empty_home as _;

mod split_syntax_in_code_support;

use split_syntax_in_code_support::run_case;

/// Captured case:
/// declares_a_type_reads_a_struct.
#[test]
fn declares_a_type_reads_a_struct() {
    run_case("declares_a_type_reads_a_struct");
}

/// Captured case:
/// declares_a_type_reads_an_enum_with_modifiers.
#[test]
fn declares_a_type_reads_an_enum_with_modifiers() {
    run_case("declares_a_type_reads_an_enum_with_modifiers");
}

/// Captured case:
/// declares_a_type_rejects_a_doc_line_mentioning_the_type.
#[test]
fn declares_a_type_rejects_a_doc_line_mentioning_the_type() {
    run_case("declares_a_type_rejects_a_doc_line_mentioning_the_type");
}

/// Captured case:
/// declares_a_type_rejects_a_different_type_name.
#[test]
fn declares_a_type_rejects_a_different_type_name() {
    run_case("declares_a_type_rejects_a_different_type_name");
}

/// Captured case:
/// declares_a_type_rejects_a_word_longer_than_the_keyword.
#[test]
fn declares_a_type_rejects_a_word_longer_than_the_keyword() {
    run_case("declares_a_type_rejects_a_word_longer_than_the_keyword");
}

/// Captured case:
/// declares_a_type_rejects_a_keyword_with_no_name.
#[test]
fn declares_a_type_rejects_a_keyword_with_no_name() {
    run_case("declares_a_type_rejects_a_keyword_with_no_name");
}

/// Captured case:
/// declares_a_type_reads_a_second_declaration_on_one_line.
#[test]
fn declares_a_type_reads_a_second_declaration_on_one_line() {
    run_case("declares_a_type_reads_a_second_declaration_on_one_line");
}

/// Captured case:
/// writes_field_reads_a_named_field_and_type.
#[test]
fn writes_field_reads_a_named_field_and_type() {
    run_case("writes_field_reads_a_named_field_and_type");
}

/// Captured case:
/// writes_field_ignores_spaces_around_the_colon.
#[test]
fn writes_field_ignores_spaces_around_the_colon() {
    run_case("writes_field_ignores_spaces_around_the_colon");
}

/// Captured case:
/// writes_field_rejects_a_different_declared_type.
#[test]
fn writes_field_rejects_a_different_declared_type() {
    run_case("writes_field_rejects_a_different_declared_type");
}

/// Captured case:
/// writes_field_rejects_a_generic_type_as_its_next_word.
#[test]
fn writes_field_rejects_a_generic_type_as_its_next_word() {
    run_case("writes_field_rejects_a_generic_type_as_its_next_word");
}

/// Captured case:
/// writes_field_rejects_a_field_that_is_the_last_word.
#[test]
fn writes_field_rejects_a_field_that_is_the_last_word() {
    run_case("writes_field_rejects_a_field_that_is_the_last_word");
}

/// Captured case:
/// writes_field_reads_the_second_pair_on_one_line.
#[test]
fn writes_field_reads_the_second_pair_on_one_line() {
    run_case("writes_field_reads_the_second_pair_on_one_line");
}

/// Captured case:
/// writes_parameter_reads_a_parameter_followed_by_a_colon.
#[test]
fn writes_parameter_reads_a_parameter_followed_by_a_colon() {
    run_case("writes_parameter_reads_a_parameter_followed_by_a_colon");
}

/// Captured case:
/// writes_parameter_trims_javascript_whitespace_before_the_colon.
#[test]
fn writes_parameter_trims_javascript_whitespace_before_the_colon() {
    run_case("writes_parameter_trims_javascript_whitespace_before_the_colon");
}

/// Captured case:
/// writes_parameter_does_not_trim_u0085_before_the_colon.
#[test]
fn writes_parameter_does_not_trim_u0085_before_the_colon() {
    run_case("writes_parameter_does_not_trim_u0085_before_the_colon");
}

/// Captured case:
/// writes_parameter_reads_a_later_occurrence.
#[test]
fn writes_parameter_reads_a_later_occurrence() {
    run_case("writes_parameter_reads_a_later_occurrence");
}

/// Captured case:
/// writes_parameter_rejects_a_longer_name_only.
#[test]
fn writes_parameter_rejects_a_longer_name_only() {
    run_case("writes_parameter_rejects_a_longer_name_only");
}

/// Captured case:
/// writes_parameter_rejects_a_name_without_a_colon.
#[test]
fn writes_parameter_rejects_a_name_without_a_colon() {
    run_case("writes_parameter_rejects_a_name_without_a_colon");
}

/// Captured case:
/// re_exported_path_of_reads_pub_use.
#[test]
fn re_exported_path_of_reads_pub_use() {
    run_case("re_exported_path_of_reads_pub_use");
}

/// Captured case:
/// re_exported_path_of_reads_pub_crate_use.
#[test]
fn re_exported_path_of_reads_pub_crate_use() {
    run_case("re_exported_path_of_reads_pub_crate_use");
}

/// Captured case:
/// re_exported_path_of_reads_pub_super_use.
#[test]
fn re_exported_path_of_reads_pub_super_use() {
    run_case("re_exported_path_of_reads_pub_super_use");
}

/// Captured case:
/// re_exported_path_of_rejects_private_use.
#[test]
fn re_exported_path_of_rejects_private_use() {
    run_case("re_exported_path_of_rejects_private_use");
}

/// Captured case:
/// re_exported_path_of_rejects_pub_in_path_use.
#[test]
fn re_exported_path_of_rejects_pub_in_path_use() {
    run_case("re_exported_path_of_rejects_pub_in_path_use");
}

/// Captured case:
/// re_exported_path_of_counts_extra_spaces_after_use.
#[test]
fn re_exported_path_of_counts_extra_spaces_after_use() {
    run_case("re_exported_path_of_counts_extra_spaces_after_use");
}

/// Captured case:
/// re_exported_path_of_rejects_a_tab_after_use.
#[test]
fn re_exported_path_of_rejects_a_tab_after_use() {
    run_case("re_exported_path_of_rejects_a_tab_after_use");
}

/// Captured case:
/// re_exported_path_of_counts_unicode_leading_indent_in_utf16_units.
#[test]
fn re_exported_path_of_counts_unicode_leading_indent_in_utf16_units() {
    run_case("re_exported_path_of_counts_unicode_leading_indent_in_utf16_units");
}

/// Captured case:
/// re_exported_path_of_rejects_a_line_with_only_the_keyword.
#[test]
fn re_exported_path_of_rejects_a_line_with_only_the_keyword() {
    run_case("re_exported_path_of_rejects_a_line_with_only_the_keyword");
}

/// Captured case:
/// re_exported_path_of_unicode_path.
#[test]
fn re_exported_path_of_unicode_path() {
    run_case("re_exported_path_of_unicode_path");
}

/// Captured case:
/// re_exports_a_name_true_for_pub_use.
#[test]
fn re_exports_a_name_true_for_pub_use() {
    run_case("re_exports_a_name_true_for_pub_use");
}

/// Captured case:
/// re_exports_a_name_false_for_private_use.
#[test]
fn re_exports_a_name_false_for_private_use() {
    run_case("re_exports_a_name_false_for_private_use");
}

/// Captured case:
/// blanks_a_string_a_raw_string_a_character_literal_and_a_comment_of_either_kind_and_keeps_every_line.
#[test]
fn blanks_a_string_a_raw_string_a_character_literal_and_a_comment_of_either_kind_and_keeps_every_line()
 {
    run_case(
        "blanks_a_string_a_raw_string_a_character_literal_and_a_comment_of_either_kind_and_keeps_every_line",
    );
}

/// Captured case:
/// blanks_a_note_that_holds_an_unbalanced_quote_and_no_line_below_it_which_a_copy_of_the_note_would_eat.
#[test]
fn blanks_a_note_that_holds_an_unbalanced_quote_and_no_line_below_it_which_a_copy_of_the_note_would_eat()
 {
    run_case(
        "blanks_a_note_that_holds_an_unbalanced_quote_and_no_line_below_it_which_a_copy_of_the_note_would_eat",
    );
}

/// Captured case:
/// text_outside_blanks_byte_strings_raw_strings_nested_comments_and_unclosed_pieces.
#[test]
fn text_outside_blanks_byte_strings_raw_strings_nested_comments_and_unclosed_pieces() {
    run_case("text_outside_blanks_byte_strings_raw_strings_nested_comments_and_unclosed_pieces");
}

/// Captured case:
/// text_outside_blanks_each_utf16_code_unit_of_a_piece.
#[test]
fn text_outside_blanks_each_utf16_code_unit_of_a_piece() {
    run_case("text_outside_blanks_each_utf16_code_unit_of_a_piece");
}

/// Captured case:
/// text_outside_preserves_code_unicode_and_linefeeds_inside_pieces.
#[test]
fn text_outside_preserves_code_unicode_and_linefeeds_inside_pieces() {
    run_case("text_outside_preserves_code_unicode_and_linefeeds_inside_pieces");
}

/// Captured case:
/// text_outside_empty_text_is_empty.
#[test]
fn text_outside_empty_text_is_empty() {
    run_case("text_outside_empty_text_is_empty");
}

/// Captured case:
/// round_5_reads_a_list_after_a_comment_marker_a_text_literal_writes_and_the_glob_entry_the_list_writes.
#[test]
fn round_5_reads_a_list_after_a_comment_marker_a_text_literal_writes_and_the_glob_entry_the_list_writes()
 {
    run_case(
        "round_5_reads_a_list_after_a_comment_marker_a_text_literal_writes_and_the_glob_entry_the_list_writes",
    );
}

/// Captured case:
/// round_5_reads_an_entry_after_a_comment_marker_a_text_literal_writes_and_a_line_comment_that_seems_to_cut_it_off.
#[test]
fn round_5_reads_an_entry_after_a_comment_marker_a_text_literal_writes_and_a_line_comment_that_seems_to_cut_it_off()
 {
    run_case(
        "round_5_reads_an_entry_after_a_comment_marker_a_text_literal_writes_and_a_line_comment_that_seems_to_cut_it_off",
    );
}

/// Captured case:
/// round_5_reads_every_entry_of_a_list_whose_line_writes_a_line_comment_marker_inside_a_text_literal.
#[test]
fn round_5_reads_every_entry_of_a_list_whose_line_writes_a_line_comment_marker_inside_a_text_literal()
 {
    run_case(
        "round_5_reads_every_entry_of_a_list_whose_line_writes_a_line_comment_marker_inside_a_text_literal",
    );
}

/// Captured case:
/// round_5_reads_a_list_after_a_block_comment_marker_a_raw_text_literal_with_hashes_writes.
#[test]
fn round_5_reads_a_list_after_a_block_comment_marker_a_raw_text_literal_with_hashes_writes() {
    run_case(
        "round_5_reads_a_list_after_a_block_comment_marker_a_raw_text_literal_with_hashes_writes",
    );
}

/// Captured case:
/// round_5_reads_a_real_use_after_a_lifetime_context_and_a_block_comment_that_holds_a_quote.
#[test]
fn round_5_reads_a_real_use_after_a_lifetime_context_and_a_block_comment_that_holds_a_quote() {
    run_case(
        "round_5_reads_a_real_use_after_a_lifetime_context_and_a_block_comment_that_holds_a_quote",
    );
}

/// Captured case:
/// round_5_reads_a_real_use_after_a_comment_marker_a_text_literal_writes_and_never_closes.
#[test]
fn round_5_reads_a_real_use_after_a_comment_marker_a_text_literal_writes_and_never_closes() {
    run_case(
        "round_5_reads_a_real_use_after_a_comment_marker_a_text_literal_writes_and_never_closes",
    );
}

/// Captured case:
/// round_5_reads_a_list_a_block_comment_opens_as_that_comment_own_and_the_real_use_after_it.
#[test]
fn round_5_reads_a_list_a_block_comment_opens_as_that_comment_own_and_the_real_use_after_it() {
    run_case(
        "round_5_reads_a_list_a_block_comment_opens_as_that_comment_own_and_the_real_use_after_it",
    );
}

/// Captured case:
/// round_5_reads_a_whole_use_list_a_block_comment_writes_over_several_lines_with_a_star_margin.
#[test]
fn round_5_reads_a_whole_use_list_a_block_comment_writes_over_several_lines_with_a_star_margin() {
    run_case(
        "round_5_reads_a_whole_use_list_a_block_comment_writes_over_several_lines_with_a_star_margin",
    );
}

/// Captured case:
/// round_5_reads_a_block_comment_inside_a_list_as_ending_at_its_own_close.
#[test]
fn round_5_reads_a_block_comment_inside_a_list_as_ending_at_its_own_close() {
    run_case("round_5_reads_a_block_comment_inside_a_list_as_ending_at_its_own_close");
}

/// Captured case:
/// guard_round_5_reads_a_glob_entry_in_code_as_the_module_the_entry_names.
#[test]
fn guard_round_5_reads_a_glob_entry_in_code_as_the_module_the_entry_names() {
    run_case("guard_round_5_reads_a_glob_entry_in_code_as_the_module_the_entry_names");
}

/// Captured case:
/// guard_round_5_reads_a_list_a_line_comment_opens_as_that_comment_own_and_the_real_use_after_it.
#[test]
fn guard_round_5_reads_a_list_a_line_comment_opens_as_that_comment_own_and_the_real_use_after_it() {
    run_case(
        "guard_round_5_reads_a_list_a_line_comment_opens_as_that_comment_own_and_the_real_use_after_it",
    );
}

/// Captured case:
/// round_5_reads_a_list_written_in_two_comment_lines_as_that_list_and_the_code_after_as_its_own.
#[test]
fn round_5_reads_a_list_written_in_two_comment_lines_as_that_list_and_the_code_after_as_its_own() {
    run_case(
        "round_5_reads_a_list_written_in_two_comment_lines_as_that_list_and_the_code_after_as_its_own",
    );
}

/// Captured case:
/// round_5_reads_a_list_a_comment_never_closes_as_no_list_and_the_code_after_as_its_own.
#[test]
fn round_5_reads_a_list_a_comment_never_closes_as_no_list_and_the_code_after_as_its_own() {
    run_case(
        "round_5_reads_a_list_a_comment_never_closes_as_no_list_and_the_code_after_as_its_own",
    );
}
