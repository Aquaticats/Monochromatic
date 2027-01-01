//! Captured Rust module declaration cases compared against the TypeScript reference fixtures.

//region declaration cases

#[test]
fn assert_declaration_case_01_lists_plain_public_and_restricted_visibility_declarations_in_source_order()
 {
    crate::rust_module_test_cases::assert_declaration_case(
        "lists plain, public and restricted-visibility declarations in source order",
    );
}

#[test]
fn assert_declaration_case_02_attaches_a_path_attribute_to_the_declaration_that_follows_it() {
    crate::rust_module_test_cases::assert_declaration_case(
        "attaches a path attribute to the declaration that follows it, not to the one after",
    );
}

#[test]
fn assert_declaration_case_03_forgets_a_path_attribute_that_belongs_to_an_item_other() {
    crate::rust_module_test_cases::assert_declaration_case(
        "forgets a path attribute that belongs to an item other than a module declaration",
    );
}

#[test]
fn assert_declaration_case_04_skips_inner_attributes_and_does_not_list_inline_modules_but() {
    crate::rust_module_test_cases::assert_declaration_case(
        "skips inner attributes and does not list inline modules, but lists the declarations inside them with their enclosing modules",
    );
}

#[test]
fn assert_declaration_case_05_keeps_the_enclosing_inline_modules_of_a_declaration_however_deep() {
    crate::rust_module_test_cases::assert_declaration_case(
        "keeps the enclosing inline modules of a declaration, however deep, and forgets them at the closing brace",
    );
}

#[test]
fn assert_declaration_case_06_does_not_count_brackets_or_braces_inside_string_literals_as() {
    crate::rust_module_test_cases::assert_declaration_case(
        "does not count brackets or braces inside string literals as structure",
    );
}

#[test]
fn assert_declaration_case_07_lists_the_paths_of_cfg_attr_path_attributes_as_conditional() {
    crate::rust_module_test_cases::assert_declaration_case(
        "lists the paths of cfg_attr path attributes as conditional paths, beside the default file",
    );
}

#[test]
fn assert_declaration_case_08_ignores_the_word_mod_in_comments_and_strings() {
    crate::rust_module_test_cases::assert_declaration_case(
        "ignores the word mod in comments and strings",
    );
}

#[test]
fn assert_declaration_case_09_keeps_the_last_direct_path_attribute_before_a_declaration() {
    crate::rust_module_test_cases::assert_declaration_case(
        "keeps the last direct path attribute before a declaration",
    );
}

#[test]
fn assert_declaration_case_10_clears_a_pending_path_when_an_inline_module_starts() {
    crate::rust_module_test_cases::assert_declaration_case(
        "clears a pending path when an inline module starts",
    );
}

#[test]
fn assert_declaration_case_11_skips_declarations_after_an_unterminated_attribute_bracket() {
    crate::rust_module_test_cases::assert_declaration_case(
        "skips declarations after an unterminated attribute bracket",
    );
}

#[test]
fn assert_declaration_case_12_keeps_an_inner_path_attribute_pending_for_the_next_declaration() {
    crate::rust_module_test_cases::assert_declaration_case(
        "keeps an inner path attribute pending for the next declaration",
    );
}

#[test]
fn assert_declaration_case_13_collects_every_path_value_in_one_cfg_attr_attribute() {
    crate::rust_module_test_cases::assert_declaration_case(
        "collects every path value in one cfg_attr attribute",
    );
}

#[test]
fn assert_declaration_case_14_does_not_read_path_text_out_of_a_cfg_attr() {
    crate::rust_module_test_cases::assert_declaration_case(
        "does not read path text out of a cfg_attr string value",
    );
}

#[test]
fn assert_declaration_case_15_keeps_nested_inline_module_names_and_clears_the_pending_path() {
    crate::rust_module_test_cases::assert_declaration_case(
        "keeps nested inline module names and clears the pending path at the closing brace",
    );
}

#[test]
fn assert_declaration_case_16_reads_a_raw_identifier_spelled_mod_as_the_mod_keyword() {
    crate::rust_module_test_cases::assert_declaration_case(
        "reads a raw identifier spelled mod as the mod keyword",
    );
}

#[test]
fn assert_declaration_case_17_skips_a_malformed_mod_declaration_without_an_identifier_or_terminator()
 {
    crate::rust_module_test_cases::assert_declaration_case(
        "skips a malformed mod declaration without an identifier or terminator",
    );
}

#[test]
fn assert_declaration_case_18_ignores_a_stray_closing_brace_without_dropping_later_top_level() {
    crate::rust_module_test_cases::assert_declaration_case(
        "ignores a stray closing brace without dropping later top-level declarations",
    );
}

#[test]
fn assert_declaration_case_19_lists_a_declaration_after_an_attribute_whose_path_value_is() {
    crate::rust_module_test_cases::assert_declaration_case(
        "lists a declaration after an attribute whose path value is not a string",
    );
}

#[test]
fn assert_declaration_case_20_does_not_list_an_inline_module_with_no_file_declaration() {
    crate::rust_module_test_cases::assert_declaration_case(
        "does not list an inline module with no file declaration of its own",
    );
}

//endregion
