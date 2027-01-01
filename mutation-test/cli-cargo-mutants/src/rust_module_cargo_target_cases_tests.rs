//! Captured Cargo target parsing cases compared against the TypeScript reference fixtures.

//region cargo target cases

#[test]
fn assert_parse_targets_case_01_reads_the_library_name_and_root_and_the_declared_test() {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "reads the library name and root and the declared test targets, with their default paths",
    );
}

#[test]
fn assert_parse_targets_case_02_names_the_library_after_the_package_with_underscores_when_the() {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "names the library after the package, with underscores, when the manifest has no lib table",
    );
}

#[test]
fn assert_parse_targets_case_03_refuses_a_manifest_without_a_package_name() {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "refuses a manifest without a package name",
    );
}

#[test]
fn assert_parse_targets_case_04_refuses_a_package_table_whose_name_uses_single_quotes() {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "refuses a package table whose name uses single quotes",
    );
}

#[test]
fn assert_parse_targets_case_05_refuses_a_package_table_whose_quoted_name_is_unterminated() {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "refuses a package table whose quoted name is unterminated",
    );
}

#[test]
fn assert_parse_targets_case_06_removes_all_brackets_from_section_headers_and_reads_custom_paths() {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "removes all brackets from section headers and reads custom paths and default test paths",
    );
}

#[test]
fn assert_parse_targets_case_07_finds_the_first_package_and_lib_sections_in_file_order() {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "finds the first package and lib sections in file order",
    );
}

#[test]
fn assert_parse_targets_case_08_trims_surrounding_blanks_around_keys_and_values() {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "trims surrounding blanks around keys and values",
    );
}

#[test]
fn assert_parse_targets_case_09_keeps_spaces_inside_quoted_paths() {
    crate::rust_module_test_cases::assert_parse_targets_case("keeps spaces inside quoted paths");
}

#[test]
fn assert_parse_targets_case_10_ignores_lines_without_an_equals_sign_and_other_keys() {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "ignores lines without an equals sign and other keys",
    );
}

#[test]
fn assert_parse_targets_case_11_resolves_an_absolute_lib_path_as_itself_and_a_relative() {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "resolves an absolute lib path as itself and a relative directory base",
    );
}

#[test]
fn assert_parse_targets_case_12_normalizes_dot_segments_and_duplicate_separators_in_the_crate_directory()
 {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "normalizes dot segments and duplicate separators in the crate directory",
    );
}

#[test]
fn assert_parse_targets_case_13_resolves_a_relative_lib_path_against_a_nested_absolute_directory() {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "resolves a relative lib path against a nested absolute directory",
    );
}

#[test]
fn assert_parse_targets_case_14_refuses_a_manifest_whose_package_table_has_no_name_before() {
    crate::rust_module_test_cases::assert_parse_targets_case(
        "refuses a manifest whose package table has no name before a later named package",
    );
}

//endregion
