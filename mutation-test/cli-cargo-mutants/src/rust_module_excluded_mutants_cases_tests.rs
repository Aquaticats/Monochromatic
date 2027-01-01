//! Captured excluded-mutant cases compared against the TypeScript reference fixtures.

//region excluded mutant cases

#[test]
fn assert_excluded_mutants_case_01_is_exactly_the_two_kinds_accepted_on_2026_10_05() {
    crate::rust_module_test_cases::assert_excluded_mutants_case(
        "is exactly the two kinds accepted on 2026-10-05, spelled as the five scripts spelled them",
    );
}

#[test]
fn assert_excluded_mutants_case_02_gives_one_pair_per_repository_wide_kind_when_a_product() {
    crate::rust_module_test_cases::assert_excluded_mutants_case(
        "gives one pair per repository-wide kind when a product adds none",
    );
}

#[test]
fn assert_excluded_mutants_case_03_puts_the_product_patterns_after_the_repository_wide_kinds_and() {
    crate::rust_module_test_cases::assert_excluded_mutants_case(
        "puts the product patterns after the repository-wide kinds and drops none of them",
    );
}

#[test]
fn assert_excluded_mutants_case_04_keeps_an_empty_product_pattern_as_its_own_exclusion_pair() {
    crate::rust_module_test_cases::assert_excluded_mutants_case(
        "keeps an empty product pattern as its own exclusion pair",
    );
}

#[test]
fn assert_excluded_mutants_case_05_keeps_duplicate_product_patterns_in_order() {
    crate::rust_module_test_cases::assert_excluded_mutants_case(
        "keeps duplicate product patterns in order",
    );
}

//endregion
