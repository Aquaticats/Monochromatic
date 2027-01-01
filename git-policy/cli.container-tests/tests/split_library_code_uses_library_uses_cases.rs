//! What:
//!  Captured library use predicate and module resolution cases.
//! Why:
//!  These cases pin crate spelling,
//!  order predicates and path-to-module resolution against the TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const name of cases) assert.deepStrictEqual(run(name), expected(name));
//! ```

use monochromatic_empty_home as _;

mod split_library_code_uses_corpus_support;

use split_library_code_uses_corpus_support::run_cases;

#[test]
fn split_library_code_uses_order_cases() {
    run_cases(&["order-empty", "order-lifted-then-program-then-folded"]);
}

#[test]
fn split_library_code_uses_spelling_cases() {
    run_cases(&[
        "spelling-program-crate",
        "spelling-hyphen-library",
        "spelling-single-name",
        "spelling-multiple-hyphens",
        "spelling-empty-crate",
    ]);
}

#[test]
fn split_library_code_uses_package_name_cases() {
    run_cases(&[
        "package-name-program",
        "package-name-library",
        "package-name-other",
        "package-name-prefix-only",
        "package-name-nested-prefix",
    ]);
}

#[test]
fn split_library_code_uses_is_program_cases() {
    run_cases(&[
        "is-program-crate",
        "is-program-folded",
        "is-program-other",
        "is-program-empty-folded",
    ]);
}

#[test]
fn split_library_code_uses_is_above_cases() {
    run_cases(&[
        "is-above-before",
        "is-above-same",
        "is-above-after",
        "is-above-user-missing",
        "is-above-named-missing",
        "is-above-empty-order",
    ]);
}

#[test]
fn split_library_code_uses_module_crate_root_cases() {
    run_cases(&[
        "module-crate-root-chain-empty",
        "module-crate-root-empty-segments",
        "module-crate-root-first-name-in-tree-only-not-placed",
        "module-crate-root-first-name-placed",
        "module-crate-root-later-name-placed",
        "module-crate-root-module-chains-only",
        "module-crate-root-no-name-placed",
    ]);
}

#[test]
fn split_library_code_uses_module_self_cases() {
    run_cases(&[
        "module-self-base-unplaced-first-name-not-tree",
        "module-self-deep-chain-in-tree-only",
        "module-self-empty-own-chain-empty-base-placed",
        "module-self-empty-segments-base-placed",
        "module-self-empty-segments-base-unplaced",
        "module-self-falls-back-to-base",
        "module-self-first-name-tree-held",
        "module-self-longest-run-placed",
        "module-self-longest-run-with-item",
        "module-self-tree-chain-does-not-block-placed-longer-run",
    ]);
}

#[test]
fn split_library_code_uses_module_super_cases() {
    run_cases(&[
        "module-super-more-steps-than-chain",
        "module-super-one-step-base-placed",
        "module-super-repeated-falls-back-base",
        "module-super-two-steps-full-chain",
    ]);
}
