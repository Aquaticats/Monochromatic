//! Captured test scope and scope filterset cases compared against the TypeScript reference fixtures.

//region test scope cases

#[test]
fn assert_test_scope_case_01_takes_the_module_itself_its_importers_at_every_depth_and() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "takes the module itself, its importers at every depth, and the cycle that imports it, and leaves out the rest",
    );
}

#[test]
fn assert_test_scope_case_02_includes_every_test_target_that_refers_to_a_module_in() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "includes every test target that refers to a module in scope",
    );
}

#[test]
fn assert_test_scope_case_03_leaves_out_every_excluded_test_target() {
    crate::rust_module_test_cases::assert_test_scope_case("leaves out every excluded test target");
}

#[test]
fn assert_test_scope_case_04_accepts_a_test_target_that_refers_to_a_module_beyond() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "accepts a test target that refers to a module beyond a direct import",
    );
}

#[test]
fn assert_test_scope_case_05_unions_the_scopes_of_several_mutated_files() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "unions the scopes of several mutated files",
    );
}

#[test]
fn assert_test_scope_case_06_does_not_take_a_module_that_only_mentions_the_mutated() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "does not take a module that only mentions the mutated one in a comment or a string",
    );
}

#[test]
fn assert_test_scope_case_07_finds_no_scope_for_a_file_that_is_not_a() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "finds no scope for a file that is not a module of the library",
    );
}

#[test]
fn assert_test_scope_case_08_finds_the_file_of_a_module_declared_inside_an_inline() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "finds the file of a module declared inside an inline module, below the inline module directory",
    );
}

#[test]
fn assert_test_scope_case_09_follows_the_path_of_a_cfg_attr_path_attribute_to() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "follows the path of a cfg_attr path attribute to the file that exists",
    );
}

#[test]
fn assert_test_scope_case_10_counts_both_default_and_cfg_attr_files_that_exist_as() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "counts both default and cfg_attr files that exist as the same module",
    );
}

#[test]
fn assert_test_scope_case_11_is_not_thrown_off_by_a_bracket_inside_an_attribute() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "is not thrown off by a bracket inside an attribute string",
    );
}

#[test]
fn assert_test_scope_case_12_puts_a_consumer_in_scope_that_reaches_the_mutated_module() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "puts a consumer in scope that reaches the mutated module through a glob import of the crate root",
    );
}

#[test]
fn assert_test_scope_case_13_puts_a_consumer_in_scope_that_reaches_the_mutated_module() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "puts a consumer in scope that reaches the mutated module through an item the root re-exports",
    );
}

#[test]
fn assert_test_scope_case_14_puts_a_consumer_in_scope_that_reaches_the_mutated_module() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "puts a consumer in scope that reaches the mutated module through an include of a file the scan does not read",
    );
}

#[test]
fn assert_test_scope_case_15_attributes_one_shared_file_to_every_top_level_module_that() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "attributes one shared file to every top-level module that declares it",
    );
}

#[test]
fn assert_test_scope_case_16_follows_a_nested_module_declaration_for_a_mutated_nested_file() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "follows a nested module declaration for a mutated nested file",
    );
}

#[test]
fn assert_test_scope_case_17_stops_at_a_declaration_cycle_while_finding_a_test_scope() {
    crate::rust_module_test_cases::assert_test_scope_case(
        "stops at a declaration cycle while finding a test scope",
    );
}

//endregion

//region reaching modules cases

#[test]
fn assert_reaching_modules_case_01_follows_importers_of_importers_and_stops_at_a_cycle() {
    crate::rust_module_test_cases::assert_reaching_modules_case(
        "follows importers of importers and stops at a cycle",
    );
}

#[test]
fn assert_reaching_modules_case_02_keeps_a_module_with_no_importer_alone() {
    crate::rust_module_test_cases::assert_reaching_modules_case(
        "keeps a module with no importer alone",
    );
}

#[test]
fn assert_reaching_modules_case_03_preserves_start_order_and_appends_importers_in_discovery_order()
{
    crate::rust_module_test_cases::assert_reaching_modules_case(
        "preserves start order and appends importers in discovery order",
    );
}

#[test]
fn assert_reaching_modules_case_04_keeps_one_entry_when_a_module_imports_itself() {
    crate::rust_module_test_cases::assert_reaching_modules_case(
        "keeps one entry when a module imports itself",
    );
}

//endregion

//region scope filterset cases

#[test]
fn assert_scope_filterset_case_01_selects_library_tests_by_an_anchored_module_path_expression_and()
{
    crate::rust_module_test_cases::assert_scope_filterset_case(
        "selects library tests by an anchored module-path expression and test targets by name",
    );
}

#[test]
fn assert_scope_filterset_case_02_selects_only_a_target_when_no_library_module_is_in() {
    crate::rust_module_test_cases::assert_scope_filterset_case(
        "selects only a target when no library module is in scope",
    );
}

#[test]
fn assert_scope_filterset_case_03_returns_the_empty_text_when_neither_module_nor_target_is() {
    crate::rust_module_test_cases::assert_scope_filterset_case(
        "returns the empty text when neither module nor target is selected",
    );
}

#[test]
fn assert_scope_filterset_case_04_refuses_a_module_name_with_a_closing_parenthesis_pipe_and() {
    crate::rust_module_test_cases::assert_scope_filterset_case(
        "refuses a module name with a closing parenthesis, pipe and call syntax",
    );
}

#[test]
fn assert_scope_filterset_case_05_refuses_a_module_name_holding_a_slash() {
    crate::rust_module_test_cases::assert_scope_filterset_case(
        "refuses a module name holding a slash",
    );
}

#[test]
fn assert_scope_filterset_case_06_refuses_a_module_name_holding_a_space() {
    crate::rust_module_test_cases::assert_scope_filterset_case(
        "refuses a module name holding a space",
    );
}

#[test]
fn assert_scope_filterset_case_07_refuses_an_empty_module_name() {
    crate::rust_module_test_cases::assert_scope_filterset_case("refuses an empty module name");
}

#[test]
fn assert_scope_filterset_case_08_refuses_a_module_name_holding_path_separators() {
    crate::rust_module_test_cases::assert_scope_filterset_case(
        "refuses a module name holding path separators",
    );
}

#[test]
fn assert_scope_filterset_case_09_refuses_a_non_ascii_module_name() {
    crate::rust_module_test_cases::assert_scope_filterset_case("refuses a non-ASCII module name");
}

#[test]
fn assert_scope_filterset_case_10_refuses_a_name_holding_a_hyphen() {
    crate::rust_module_test_cases::assert_scope_filterset_case("refuses a name holding a hyphen");
}

#[test]
fn assert_scope_filterset_case_11_refuses_a_name_holding_a_dot() {
    crate::rust_module_test_cases::assert_scope_filterset_case("refuses a name holding a dot");
}

#[test]
fn assert_scope_filterset_case_12_refuses_a_target_name_holding_a_space() {
    crate::rust_module_test_cases::assert_scope_filterset_case(
        "refuses a target name holding a space",
    );
}

#[test]
fn assert_scope_filterset_case_13_accepts_a_name_with_letters_digits_and_underscores_and_ignores() {
    crate::rust_module_test_cases::assert_scope_filterset_case(
        "accepts a name with letters, digits and underscores and ignores mutated module spelling",
    );
}

//endregion
