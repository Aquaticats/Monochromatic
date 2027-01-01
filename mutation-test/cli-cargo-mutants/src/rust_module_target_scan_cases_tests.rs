//! Captured target module scan cases compared against the TypeScript reference fixtures.

//region target module scan cases

#[test]
fn assert_scan_target_modules_case_01_gives_each_file_the_module_path_that_declares_it_including() {
    crate::rust_module_test_cases::assert_scan_target_modules_case(
        "gives each file the module path that declares it, including a test file loaded through a path attribute",
    );
}

#[test]
fn assert_scan_target_modules_case_02_follows_a_nested_declaration_to_the_file_beside_the_owner() {
    crate::rust_module_test_cases::assert_scan_target_modules_case(
        "follows a nested declaration to the file beside the owner when the owner is not a root",
    );
}

#[test]
fn assert_scan_target_modules_case_03_leaves_out_a_declared_module_whose_file_does_not_exist() {
    crate::rust_module_test_cases::assert_scan_target_modules_case(
        "leaves out a declared module whose file does not exist",
    );
}

#[test]
fn assert_scan_target_modules_case_04_follows_default_and_cfg_attr_files_beside_inline_module_directories()
 {
    crate::rust_module_test_cases::assert_scan_target_modules_case(
        "follows default and cfg_attr files beside inline module directories and a path attribute test file",
    );
}

#[test]
fn assert_scan_target_modules_case_05_collects_root_re_exports_and_references_across_the_crate_tree()
 {
    crate::rust_module_test_cases::assert_scan_target_modules_case(
        "collects root re-exports and references across the crate tree",
    );
}

#[test]
fn assert_scan_target_modules_case_06_collects_the_root_re_export_that_a_consumer_reaches() {
    crate::rust_module_test_cases::assert_scan_target_modules_case(
        "collects the root re-export that a consumer reaches",
    );
}

#[test]
fn assert_scan_target_modules_case_07_follows_two_declarations_to_one_shared_file_once_for_each() {
    crate::rust_module_test_cases::assert_scan_target_modules_case(
        "follows two declarations to one shared file once for each module path",
    );
}

#[test]
fn assert_scan_target_modules_case_08_stops_at_a_declaration_cycle_instead_of_looping() {
    crate::rust_module_test_cases::assert_scan_target_modules_case(
        "stops at a declaration cycle instead of looping",
    );
}

#[test]
fn assert_scan_target_modules_case_09_refuses_a_missing_root_source_with_a_named_tooling_error() {
    crate::rust_module_test_cases::assert_scan_target_modules_case(
        "refuses a missing root source with a named tooling error",
    );
}

#[test]
fn assert_scan_target_modules_case_10_scans_one_test_target_root_with_the_library_name_as() {
    crate::rust_module_test_cases::assert_scan_target_modules_case(
        "scans one test target root with the library name as reference root",
    );
}

//endregion
