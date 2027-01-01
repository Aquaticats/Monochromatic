//! What:
//!  Replay every captured split dependency uses case against the Rust port.
//! Why:
//!  The committed TypeScript corpus is the durable oracle for the manifest path helper,
//!  tree-relative name helper,
//!  manifest uses reading and lifted crates reading.
//!  See `fixtures/split-dependency-uses/README.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const one of cases) assert.deepEqual(outcomeOf(one.request), one.expected);
//! ```

use monochromatic_empty_home as _;

mod split_dependency_uses_support;

use split_dependency_uses_support::run_case;

// Every captured library manifest path case.
const HELPER_MANIFEST_CASES: [&str; 6] = [
    "helper-library-manifest-of-dot-segments-root",
    "helper-library-manifest-of-library-with-segments",
    "helper-library-manifest-of-relative-root",
    "helper-library-manifest-of-repository-root",
    "helper-library-manifest-of-root-slash",
    "helper-library-manifest-of-trailing-slash-root",
];

// Every captured tree-relative name case.
const HELPER_NAMED_CASES: [&str; 7] = [
    "helper-named-in-tree-dot-segments",
    "helper-named-in-tree-parent-path",
    "helper-named-in-tree-repository-file",
    "helper-named-in-tree-root-trailing-slash",
    "helper-named-in-tree-same-path",
    "helper-named-in-tree-sibling-prefix-root",
    "helper-named-in-tree-unicode",
];

// Every captured library manifest uses case.
const MANIFEST_USE_CASES: [&str; 22] = [
    "manifest-use-above",
    "manifest-use-absent-package",
    "manifest-use-bare-use",
    "manifest-use-below",
    "manifest-use-dev-only",
    "manifest-use-empty-root",
    "manifest-use-extern-alias",
    "manifest-use-folded-own-unknown",
    "manifest-use-fuzz-package",
    "manifest-use-manifest-is-directory",
    "manifest-use-multiple-tables-and-libraries",
    "manifest-use-other-closes-on-line",
    "manifest-use-own-name",
    "manifest-use-package-not-declaring-package",
    "manifest-use-renamed-file",
    "manifest-use-renamed",
    "manifest-use-shared-spans-lines",
    "manifest-use-skipped-missing-library",
    "manifest-use-spans-lines",
    "manifest-use-unreadable-manifest-rejected",
    "manifest-use-use-alias",
    "manifest-use-workspace",
];

// Every captured lifted crates case.
const LIFTED_CRATES_CASES: [&str; 16] = [
    "lifted-crates-absent-library",
    "lifted-crates-no-decision-file",
    "lifted-crates-one-library",
    "lifted-crates-two-libraries",
    "lifted-crates-typescript-repair-lifted-file",
    "lifted-crates-typescript-repair-no-library-file",
    "lifted-crates-typescript-repair-no-program-one-level-up",
    "lifted-crates-typescript-repair-no-program-under-level",
    "lifted-crates-typescript-repair-one-level-up",
    "lifted-crates-typescript-repair-under-level",
    "lifted-crates-typescript-version-bump-lifted-file",
    "lifted-crates-typescript-version-bump-no-library-file",
    "lifted-crates-typescript-version-bump-no-program-one-level-up",
    "lifted-crates-typescript-version-bump-no-program-under-level",
    "lifted-crates-typescript-version-bump-one-level-up",
    "lifted-crates-typescript-version-bump-under-level",
];

/// Every captured library manifest path answer matches TypeScript.
#[test]
fn split_dependency_uses_library_manifest_path_cases_match_capture() {
    for case_name in HELPER_MANIFEST_CASES {
        run_case(case_name);
    }
}

/// Every captured tree-relative name answer matches TypeScript.
#[test]
fn split_dependency_uses_named_in_tree_cases_match_capture() {
    for case_name in HELPER_NAMED_CASES {
        run_case(case_name);
    }
}

/// Every captured manifest uses answer matches TypeScript.
#[test]
fn split_dependency_uses_manifest_use_cases_match_capture() {
    for case_name in MANIFEST_USE_CASES {
        run_case(case_name);
    }
}

/// Every captured lifted crates answer matches TypeScript.
#[test]
fn split_dependency_uses_lifted_crates_cases_match_capture() {
    for case_name in LIFTED_CRATES_CASES {
        run_case(case_name);
    }
}
