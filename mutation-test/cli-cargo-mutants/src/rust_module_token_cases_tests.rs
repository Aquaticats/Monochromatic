//! Captured Rust tokenizer cases compared against the TypeScript reference fixtures.

//region tokenizer cases

#[test]
fn assert_token_case_01_splits_identifiers_the_path_separator_punctuation_and_numbers() {
    crate::rust_module_test_cases::assert_token_case(
        "splits identifiers, the path separator, punctuation and numbers",
    );
}

#[test]
fn assert_token_case_02_number_suffix_stays_in_the_number_token() {
    crate::rust_module_test_cases::assert_token_case("number suffix stays in the number token");
}

#[test]
fn assert_token_case_03_drops_line_comments_block_comments_and_nested_block_comments_and() {
    crate::rust_module_test_cases::assert_token_case(
        "drops line comments, block comments and nested block comments, and the paths inside them",
    );
}

#[test]
fn assert_token_case_04_reads_a_string_literal_as_one_token_so_comment_markers() {
    crate::rust_module_test_cases::assert_token_case(
        "reads a string literal as one token, so comment markers and paths inside it are not code",
    );
}

#[test]
fn assert_token_case_05_reads_raw_strings_with_and_without_hashes_and_byte_strings() {
    crate::rust_module_test_cases::assert_token_case(
        "reads raw strings with and without hashes, and byte strings, as single tokens",
    );
}

#[test]
fn assert_token_case_06_reads_a_raw_identifier_as_its_name() {
    crate::rust_module_test_cases::assert_token_case("reads a raw identifier as its name");
}

#[test]
fn assert_token_case_07_drops_character_literals_byte_characters_and_lifetimes_without_swallowing_the()
 {
    crate::rust_module_test_cases::assert_token_case(
        "drops character literals, byte characters and lifetimes without swallowing the code after them",
    );
}

#[test]
fn assert_token_case_08_ends_at_an_unterminated_string_or_comment_instead_of_looping() {
    crate::rust_module_test_cases::assert_token_case(
        "ends at an unterminated string or comment instead of looping",
    );
}

#[test]
fn assert_token_case_09_ends_at_an_unterminated_block_comment() {
    crate::rust_module_test_cases::assert_token_case("ends at an unterminated block comment");
}

#[test]
fn assert_token_case_10_drops_a_deeper_nested_block_comment_wholly() {
    crate::rust_module_test_cases::assert_token_case("drops a deeper nested block comment wholly");
}

#[test]
fn assert_token_case_11_ends_at_an_unterminated_nested_block_comment() {
    crate::rust_module_test_cases::assert_token_case(
        "ends at an unterminated nested block comment",
    );
}

#[test]
fn assert_token_case_12_keeps_an_escaped_backslash_before_the_closing_quote() {
    crate::rust_module_test_cases::assert_token_case(
        "keeps an escaped backslash before the closing quote",
    );
}

#[test]
fn assert_token_case_13_keeps_hashes_inside_a_raw_string_when_fewer_hashes_do() {
    crate::rust_module_test_cases::assert_token_case(
        "keeps hashes inside a raw string when fewer hashes do not close it",
    );
}

#[test]
fn assert_token_case_14_ends_an_unterminated_raw_string_at_the_end_of_the() {
    crate::rust_module_test_cases::assert_token_case(
        "ends an unterminated raw string at the end of the text",
    );
}

#[test]
fn assert_token_case_15_reads_a_raw_prefix_with_no_name_as_an_empty() {
    crate::rust_module_test_cases::assert_token_case(
        "reads a raw prefix with no name as an empty identifier",
    );
}

#[test]
fn assert_token_case_16_skips_several_hashes_before_a_raw_identifier_name() {
    crate::rust_module_test_cases::assert_token_case(
        "skips several hashes before a raw identifier name",
    );
}

#[test]
fn assert_token_case_17_reads_a_byte_raw_prefix_with_no_name_as_an() {
    crate::rust_module_test_cases::assert_token_case(
        "reads a byte raw prefix with no name as an empty identifier",
    );
}

#[test]
fn assert_token_case_18_reads_c_strings_and_c_raw_strings_as_string_tokens() {
    crate::rust_module_test_cases::assert_token_case(
        "reads C strings and C raw strings as string tokens",
    );
}

#[test]
fn assert_token_case_19_drops_a_byte_character_whose_quote_is_unterminated_at_the() {
    crate::rust_module_test_cases::assert_token_case(
        "drops a byte character whose quote is unterminated at the end",
    );
}

#[test]
fn assert_token_case_20_drops_a_lone_apostrophe_at_the_end() {
    crate::rust_module_test_cases::assert_token_case("drops a lone apostrophe at the end");
}

#[test]
fn assert_token_case_21_drops_two_apostrophes_without_making_a_token() {
    crate::rust_module_test_cases::assert_token_case(
        "drops two apostrophes without making a token",
    );
}

#[test]
fn assert_token_case_22_keeps_non_ascii_identifier_characters_and_emoji_in_one_identifier() {
    crate::rust_module_test_cases::assert_token_case(
        "keeps non-ASCII identifier characters and emoji in one identifier token",
    );
}

#[test]
fn assert_token_case_23_reads_hexadecimal_and_letter_suffixed_numbers_as_one_number_token() {
    crate::rust_module_test_cases::assert_token_case(
        "reads hexadecimal and letter-suffixed numbers as one number token",
    );
}

#[test]
fn assert_token_case_24_keeps_vertical_tab_as_a_punctuation_token() {
    crate::rust_module_test_cases::assert_token_case("keeps vertical tab as a punctuation token");
}

#[test]
fn assert_token_case_25_splits_multiple_colons_into_one_path_separator_and_the_remaining() {
    crate::rust_module_test_cases::assert_token_case(
        "splits multiple colons into one path separator and the remaining colons",
    );
}

#[test]
fn assert_token_case_26_keeps_a_newline_inside_a_string_token() {
    crate::rust_module_test_cases::assert_token_case("keeps a newline inside a string token");
}

#[test]
fn assert_token_case_27_drops_doc_comments_at_end_of_file() {
    crate::rust_module_test_cases::assert_token_case("drops doc comments at end of file");
}

#[test]
fn assert_token_case_28_keeps_a_nested_comment_opener_inside_a_line_comment_as() {
    crate::rust_module_test_cases::assert_token_case(
        "keeps a nested comment opener inside a line comment as comment text",
    );
}

#[test]
fn assert_token_case_29_reads_a_string_followed_directly_by_an_identifier() {
    crate::rust_module_test_cases::assert_token_case(
        "reads a string followed directly by an identifier",
    );
}

#[test]
fn assert_token_case_30_drops_a_raw_string_whose_closing_quotes_are_only_partially() {
    crate::rust_module_test_cases::assert_token_case(
        "drops a raw string whose closing quotes are only partially present",
    );
}

//endregion

#[test]
fn punctuation_check_requires_a_punctuation_token_and_accepts_past_end() {
    let tokens = vec![
        crate::rust_module_tokens::RustToken {
            kind: crate::rust_module_tokens::TokenKind::String,
            text: String::from("["),
        },
        crate::rust_module_tokens::RustToken {
            kind: crate::rust_module_tokens::TokenKind::Punct,
            text: String::from("["),
        },
    ];
    assert!(!crate::rust_module_tokens::is_punct(&tokens, 0, "["));
    assert!(crate::rust_module_tokens::is_punct(&tokens, 1, "["));
    assert!(!crate::rust_module_tokens::is_punct(&tokens, 2, "["));
}
