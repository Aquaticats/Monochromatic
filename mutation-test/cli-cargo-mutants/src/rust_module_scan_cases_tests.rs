//! Captured reference name and root re-export cases compared against the TypeScript reference fixtures.

//region referenced names cases

#[test]
fn assert_referenced_names_case_01_names_the_segment_after_crate_super_and_the_library_root() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "names the segment after crate, super and the library root, and after repeated super",
    );
}

#[test]
fn assert_referenced_names_case_02_names_the_first_segment_of_every_item_of_a_use() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "names the first segment of every item of a use group, and not what is nested inside an item",
    );
}

#[test]
fn assert_referenced_names_case_03_names_all_identifiers_of_a_use_group_of_super_items() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "names all identifiers of a use group of super items and items",
    );
}

#[test]
fn assert_referenced_names_case_04_ignores_paths_that_start_elsewhere_globs_of_other_crates_and() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "ignores paths that start elsewhere, globs of other crates and the words in comments and strings",
    );
}

#[test]
fn assert_referenced_names_case_05_treats_a_glob_of_the_crate_root_as_naming_every() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "treats a glob of the crate root as naming every identifier of the file",
    );
}

#[test]
fn assert_referenced_names_case_06_treats_a_glob_of_the_library_root_as_naming_every() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "treats a glob of the library root as naming every identifier of the file",
    );
}

#[test]
fn assert_referenced_names_case_07_treats_super_glob_as_the_crate_root_only_where_super() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "treats super glob as the crate root only where super is the root",
    );
}

#[test]
fn assert_referenced_names_case_08_does_not_treat_super_glob_as_the_crate_root_in() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "does not treat super glob as the crate root in a nested module",
    );
}

#[test]
fn assert_referenced_names_case_09_treats_repeated_super_glob_as_the_crate_root_at_matching() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "treats repeated super glob as the crate root at matching depth",
    );
}

#[test]
fn assert_referenced_names_case_10_treats_include_as_reaching_every_module_because_the_included_file()
 {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "treats include as reaching every module because the included file is not read",
    );
}

#[test]
fn assert_referenced_names_case_11_does_not_treat_include_str_as_include() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "does not treat include_str as include",
    );
}

#[test]
fn assert_referenced_names_case_12_finds_a_path_inside_a_function_body_and_a_macro() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "finds a path inside a function body and a macro call",
    );
}

#[test]
fn assert_referenced_names_case_13_keeps_super_steps_past_the_root_from_hiding_the_next() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "keeps super steps past the root from hiding the next named segment",
    );
}

#[test]
fn assert_referenced_names_case_14_reads_a_string_token_whose_text_is_a_path_separator() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "reads a string token whose text is a path separator after a root",
    );
}

#[test]
fn assert_referenced_names_case_15_does_not_treat_include_with_a_string_exclamation_as_a() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "does not treat include with a string exclamation as a macro",
    );
}

#[test]
fn assert_referenced_names_case_16_finds_a_root_path_at_end_of_file_without_a() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "finds a root path at end of file without a following name",
    );
}

#[test]
fn assert_referenced_names_case_17_names_a_path_after_self_when_self_is_a_root() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "names a path after self when self is a root",
    );
}

#[test]
fn assert_referenced_names_case_18_ignores_a_root_word_inside_a_nested_group_item() {
    crate::rust_module_test_cases::assert_referenced_names_case(
        "ignores a root word inside a nested group item",
    );
}

//endregion

//region root re-export cases

#[test]
fn assert_root_reexports_case_01_lists_what_a_root_module_re_exports_with_use_by() {
    crate::rust_module_test_cases::assert_root_reexports_case(
        "lists what a root module re-exports with use, by the module each name may come from",
    );
}

#[test]
fn assert_root_reexports_case_02_removes_a_leading_crate_or_self_and_keeps_every_item() {
    crate::rust_module_test_cases::assert_root_reexports_case(
        "removes a leading crate or self and keeps every item name",
    );
}

#[test]
fn assert_root_reexports_case_03_lists_a_glob_re_export_under_the_every_module_name() {
    crate::rust_module_test_cases::assert_root_reexports_case(
        "lists a glob re-export under the every-module name",
    );
}

#[test]
fn assert_root_reexports_case_04_skips_self_and_as_in_a_brace_list_while_keeping() {
    crate::rust_module_test_cases::assert_root_reexports_case(
        "skips self and as in a brace list while keeping names after as",
    );
}

#[test]
fn assert_root_reexports_case_05_expands_nested_use_groups_flatly() {
    crate::rust_module_test_cases::assert_root_reexports_case("expands nested use groups flatly");
}

#[test]
fn assert_root_reexports_case_06_reads_a_use_statement_with_no_semicolon_to_the_end() {
    crate::rust_module_test_cases::assert_root_reexports_case(
        "reads a use statement with no semicolon to the end of the file",
    );
}

#[test]
fn assert_root_reexports_case_07_keeps_duplicate_module_sources_in_order() {
    crate::rust_module_test_cases::assert_root_reexports_case(
        "keeps duplicate module sources in order",
    );
}

#[test]
fn assert_root_reexports_case_08_skips_leading_path_separators_before_the_first_identifier() {
    crate::rust_module_test_cases::assert_root_reexports_case(
        "skips leading path separators before the first identifier",
    );
}

#[test]
fn assert_root_reexports_case_09_lists_nothing_for_a_use_with_no_items() {
    crate::rust_module_test_cases::assert_root_reexports_case(
        "lists nothing for a use with no items",
    );
}

#[test]
fn assert_root_reexports_case_10_lists_nothing_for_an_empty_use_statement() {
    crate::rust_module_test_cases::assert_root_reexports_case(
        "lists nothing for an empty use statement",
    );
}

#[test]
fn assert_root_reexports_case_11_keeps_each_glob_source_in_order() {
    crate::rust_module_test_cases::assert_root_reexports_case("keeps each glob source in order");
}

#[test]
fn assert_root_reexports_case_12_ignores_use_words_in_comments_and_strings() {
    crate::rust_module_test_cases::assert_root_reexports_case(
        "ignores use words in comments and strings",
    );
}

#[test]
fn assert_root_reexports_case_13_reads_a_use_inside_an_inline_module_as_a_root() {
    crate::rust_module_test_cases::assert_root_reexports_case(
        "reads a use inside an inline module as a root re-export",
    );
}

//endregion
