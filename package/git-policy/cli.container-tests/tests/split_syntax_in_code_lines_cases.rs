//! Captured TypeScript cases for the captured TypeScript line,
//! name,
//! path and folding cases.

use monochromatic_empty_home as _;

mod split_syntax_in_code_support;

use split_syntax_in_code_support::run_case;

/// Captured case:
/// lines_of_splits_on_line_feed_and_keeps_a_trailing_empty_line.
#[test]
fn lines_of_splits_on_line_feed_and_keeps_a_trailing_empty_line() {
    run_case("lines_of_splits_on_line_feed_and_keeps_a_trailing_empty_line");
}

/// Captured case:
/// lines_of_empty_text_has_one_empty_line.
#[test]
fn lines_of_empty_text_has_one_empty_line() {
    run_case("lines_of_empty_text_has_one_empty_line");
}

/// Captured case:
/// lines_of_keeps_carriage_returns_and_unicode.
#[test]
fn lines_of_keeps_carriage_returns_and_unicode() {
    run_case("lines_of_keeps_carriage_returns_and_unicode");
}

/// Captured case:
/// entry_lines_drops_blank_and_comment_lines_and_trims_entries.
#[test]
fn entry_lines_drops_blank_and_comment_lines_and_trims_entries() {
    run_case("entry_lines_drops_blank_and_comment_lines_and_trims_entries");
}

/// Captured case:
/// entry_lines_trims_javascript_whitespace_including_bom_and_nbsp.
#[test]
fn entry_lines_trims_javascript_whitespace_including_bom_and_nbsp() {
    run_case("entry_lines_trims_javascript_whitespace_including_bom_and_nbsp");
}

/// Captured case:
/// is_name_character_accepts_ascii_name_characters.
#[test]
fn is_name_character_accepts_ascii_name_characters() {
    run_case("is_name_character_accepts_ascii_name_characters");
}

/// Captured case:
/// is_name_character_accepts_underscore.
#[test]
fn is_name_character_accepts_underscore() {
    run_case("is_name_character_accepts_underscore");
}

/// Captured case:
/// is_name_character_rejects_punctuation.
#[test]
fn is_name_character_rejects_punctuation() {
    run_case("is_name_character_rejects_punctuation");
}

/// Captured case:
/// is_name_character_is_false_past_the_line_end.
#[test]
fn is_name_character_is_false_past_the_line_end() {
    run_case("is_name_character_is_false_past_the_line_end");
}

/// Captured case:
/// is_name_character_rejects_a_unicode_letter.
#[test]
fn is_name_character_rejects_a_unicode_letter() {
    run_case("is_name_character_rejects_a_unicode_letter");
}

/// Captured case:
/// is_name_character_indexes_utf16_code_units_after_a_bmp_letter.
#[test]
fn is_name_character_indexes_utf16_code_units_after_a_bmp_letter() {
    run_case("is_name_character_indexes_utf16_code_units_after_a_bmp_letter");
}

/// Captured case:
/// is_name_character_indexes_utf16_code_units_after_an_astral_letter.
#[test]
fn is_name_character_indexes_utf16_code_units_after_an_astral_letter() {
    run_case("is_name_character_indexes_utf16_code_units_after_an_astral_letter");
}

/// Captured case:
/// is_name_character_high_surrogate_is_no_name_character.
#[test]
fn is_name_character_high_surrogate_is_no_name_character() {
    run_case("is_name_character_high_surrogate_is_no_name_character");
}

/// Captured case:
/// words_of_splits_names_around_punctuation_and_spaces.
#[test]
fn words_of_splits_names_around_punctuation_and_spaces() {
    run_case("words_of_splits_names_around_punctuation_and_spaces");
}

/// Captured case:
/// words_of_keeps_unicode_outside_names.
#[test]
fn words_of_keeps_unicode_outside_names() {
    run_case("words_of_keeps_unicode_outside_names");
}

/// Captured case:
/// words_of_empty_line_has_no_words.
#[test]
fn words_of_empty_line_has_no_words() {
    run_case("words_of_empty_line_has_no_words");
}

/// Captured case:
/// one_line_folds_runs_of_ascii_whitespace_to_one_space.
#[test]
fn one_line_folds_runs_of_ascii_whitespace_to_one_space() {
    run_case("one_line_folds_runs_of_ascii_whitespace_to_one_space");
}

/// Captured case:
/// one_line_keeps_nbsp_because_it_is_no_folding_whitespace.
#[test]
fn one_line_keeps_nbsp_because_it_is_no_folding_whitespace() {
    run_case("one_line_keeps_nbsp_because_it_is_no_folding_whitespace");
}

/// Captured case:
/// one_line_keeps_unicode_words_whole.
#[test]
fn one_line_keeps_unicode_words_whole() {
    run_case("one_line_keeps_unicode_words_whole");
}

/// Captured case:
/// one_line_empty_text_is_empty.
#[test]
fn one_line_empty_text_is_empty() {
    run_case("one_line_empty_text_is_empty");
}

/// Captured case:
/// last_segment_of_a_file_path.
#[test]
fn last_segment_of_a_file_path() {
    run_case("last_segment_of_a_file_path");
}

/// Captured case:
/// last_segment_of_a_folder_path_with_trailing_slashes.
#[test]
fn last_segment_of_a_folder_path_with_trailing_slashes() {
    run_case("last_segment_of_a_folder_path_with_trailing_slashes");
}

/// Captured case:
/// last_segment_of_root_is_empty.
#[test]
fn last_segment_of_root_is_empty() {
    run_case("last_segment_of_root_is_empty");
}

/// Captured case:
/// last_segment_of_empty_path_is_empty.
#[test]
fn last_segment_of_empty_path_is_empty() {
    run_case("last_segment_of_empty_path_is_empty");
}

/// Captured case:
/// last_segment_of_dot_and_dotdot_segments.
#[test]
fn last_segment_of_dot_and_dotdot_segments() {
    run_case("last_segment_of_dot_and_dotdot_segments");
}

/// Captured case:
/// last_segment_of_single_dot_segment.
#[test]
fn last_segment_of_single_dot_segment() {
    run_case("last_segment_of_single_dot_segment");
}

/// Captured case:
/// last_segment_of_repeated_slashes.
#[test]
fn last_segment_of_repeated_slashes() {
    run_case("last_segment_of_repeated_slashes");
}

/// Captured case:
/// last_segment_of_a_relative_path.
#[test]
fn last_segment_of_a_relative_path() {
    run_case("last_segment_of_a_relative_path");
}

/// Captured case:
/// last_segment_of_a_unicode_name.
#[test]
fn last_segment_of_a_unicode_name() {
    run_case("last_segment_of_a_unicode_name");
}

/// Captured case:
/// name_in_tree_names_a_file_under_the_root.
#[test]
fn name_in_tree_names_a_file_under_the_root() {
    run_case("name_in_tree_names_a_file_under_the_root");
}

/// Captured case:
/// name_in_tree_identical_paths_give_empty_text.
#[test]
fn name_in_tree_identical_paths_give_empty_text() {
    run_case("name_in_tree_identical_paths_give_empty_text");
}

/// Captured case:
/// name_in_tree_a_parent_folder_gives_dot_dot_segments.
#[test]
fn name_in_tree_a_parent_folder_gives_dot_dot_segments() {
    run_case("name_in_tree_a_parent_folder_gives_dot_dot_segments");
}

/// Captured case:
/// name_in_tree_normalizes_dot_and_parent_segments.
#[test]
fn name_in_tree_normalizes_dot_and_parent_segments() {
    run_case("name_in_tree_normalizes_dot_and_parent_segments");
}

/// Captured case:
/// name_in_tree_relative_paths_share_their_common_prefix.
#[test]
fn name_in_tree_relative_paths_share_their_common_prefix() {
    run_case("name_in_tree_relative_paths_share_their_common_prefix");
}

/// Captured case:
/// name_in_tree_keeps_unicode_segments.
#[test]
fn name_in_tree_keeps_unicode_segments() {
    run_case("name_in_tree_keeps_unicode_segments");
}

/// Captured case:
/// first_few_names_joins_up_to_three_names.
#[test]
fn first_few_names_joins_up_to_three_names() {
    run_case("first_few_names_joins_up_to_three_names");
}

/// Captured case:
/// first_few_names_adds_an_ellipsis_after_three.
#[test]
fn first_few_names_adds_an_ellipsis_after_three() {
    run_case("first_few_names_adds_an_ellipsis_after_three");
}

/// Captured case:
/// first_few_names_is_empty_for_no_names.
#[test]
fn first_few_names_is_empty_for_no_names() {
    run_case("first_few_names_is_empty_for_no_names");
}

/// Captured case:
/// first_few_names_keeps_one_name.
#[test]
fn first_few_names_keeps_one_name() {
    run_case("first_few_names_keeps_one_name");
}
