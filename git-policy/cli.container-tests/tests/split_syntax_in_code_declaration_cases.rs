//! Captured TypeScript cases for the captured TypeScript declaration cases.

use monochromatic_empty_home as _;

mod split_syntax_in_code_support;

use split_syntax_in_code_support::run_case;

/// Captured case:
/// declaration_of_a_function_and_its_signature.
#[test]
fn declaration_of_a_function_and_its_signature() {
    run_case("declaration_of_a_function_and_its_signature");
}

/// Captured case:
/// declaration_of_a_module_line_ends_at_semicolon.
#[test]
fn declaration_of_a_module_line_ends_at_semicolon() {
    run_case("declaration_of_a_module_line_ends_at_semicolon");
}

/// Captured case:
/// declaration_of_prefers_the_first_declaring_line.
#[test]
fn declaration_of_prefers_the_first_declaring_line() {
    run_case("declaration_of_prefers_the_first_declaring_line");
}

/// Captured case:
/// declaration_of_matches_a_const_fn_through_its_modifiers.
#[test]
fn declaration_of_matches_a_const_fn_through_its_modifiers() {
    run_case("declaration_of_matches_a_const_fn_through_its_modifiers");
}

/// Captured case:
/// declaration_of_reads_a_multiline_signature_to_the_body.
#[test]
fn declaration_of_reads_a_multiline_signature_to_the_body() {
    run_case("declaration_of_reads_a_multiline_signature_to_the_body");
}

/// Captured case:
/// declaration_of_stops_at_a_brace_inside_a_tuple_struct_after_parens.
#[test]
fn declaration_of_stops_at_a_brace_inside_a_tuple_struct_after_parens() {
    run_case("declaration_of_stops_at_a_brace_inside_a_tuple_struct_after_parens");
}

/// Captured case:
/// declaration_of_ignores_a_use_line_and_a_let_statement.
#[test]
fn declaration_of_ignores_a_use_line_and_a_let_statement() {
    run_case("declaration_of_ignores_a_use_line_and_a_let_statement");
}

/// Captured case:
/// declaration_of_ignores_a_line_whose_earlier_word_is_not_a_modifier.
#[test]
fn declaration_of_ignores_a_line_whose_earlier_word_is_not_a_modifier() {
    run_case("declaration_of_ignores_a_line_whose_earlier_word_is_not_a_modifier");
}

/// Captured case:
/// declaration_of_reads_raw_comment_text_as_words.
#[test]
fn declaration_of_reads_raw_comment_text_as_words() {
    run_case("declaration_of_reads_raw_comment_text_as_words");
}

/// Captured case:
/// declaration_of_counts_utf16_code_units_after_unicode_lines.
#[test]
fn declaration_of_counts_utf16_code_units_after_unicode_lines() {
    run_case("declaration_of_counts_utf16_code_units_after_unicode_lines");
}

/// Captured case:
/// declaration_of_counts_utf16_code_units_in_leading_unicode_space.
#[test]
fn declaration_of_counts_utf16_code_units_in_leading_unicode_space() {
    run_case("declaration_of_counts_utf16_code_units_in_leading_unicode_space");
}

/// Captured case:
/// declaration_of_absent_item_is_empty_object.
#[test]
fn declaration_of_absent_item_is_empty_object() {
    run_case("declaration_of_absent_item_is_empty_object");
}

/// Captured case:
/// declaration_of_empty_code_is_empty_object.
#[test]
fn declaration_of_empty_code_is_empty_object() {
    run_case("declaration_of_empty_code_is_empty_object");
}

/// Captured case:
/// declared_items_in_reads_every_item_keyword.
#[test]
fn declared_items_in_reads_every_item_keyword() {
    run_case("declared_items_in_reads_every_item_keyword");
}

/// Captured case:
/// declared_items_in_reads_modifiers_before_the_keyword.
#[test]
fn declared_items_in_reads_modifiers_before_the_keyword() {
    run_case("declared_items_in_reads_modifiers_before_the_keyword");
}

/// Captured case:
/// declared_items_in_skips_non_keywords_and_use_lines.
#[test]
fn declared_items_in_skips_non_keywords_and_use_lines() {
    run_case("declared_items_in_skips_non_keywords_and_use_lines");
}

/// Captured case:
/// declared_items_in_skips_a_keyword_without_a_following_name.
#[test]
fn declared_items_in_skips_a_keyword_without_a_following_name() {
    run_case("declared_items_in_skips_a_keyword_without_a_following_name");
}

/// Captured case:
/// declared_items_in_skips_an_extern_abi_word_before_a_keyword.
#[test]
fn declared_items_in_skips_an_extern_abi_word_before_a_keyword() {
    run_case("declared_items_in_skips_an_extern_abi_word_before_a_keyword");
}

/// Captured case:
/// declared_items_in_keeps_duplicate_and_source_order.
#[test]
fn declared_items_in_keeps_duplicate_and_source_order() {
    run_case("declared_items_in_keeps_duplicate_and_source_order");
}

/// Captured case:
/// declared_items_in_unicode_outside_names_is_ignored.
#[test]
fn declared_items_in_unicode_outside_names_is_ignored() {
    run_case("declared_items_in_unicode_outside_names_is_ignored");
}
