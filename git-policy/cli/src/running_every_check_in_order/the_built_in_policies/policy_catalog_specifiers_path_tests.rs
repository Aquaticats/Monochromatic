//! What:
//!  Controls for the hints of every finding code chromapm's catalog-specifier answer can carry.
//! Why:
//!  A kind the rule adds later must fail a control here until the policy has a hint for it,
//!  and chromapm owns the rule cases,
//!  path bytes and file names themselves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(findingHint('mono/catalog-specifiers', kind)).toMatch(/^Hint: /);
//! ```
#![cfg(unix)]

/// Import the hint lookup the engine reads after a finding.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::hints_after_a_finding::finding_hint;

/// Every kind of finding chromapm's answer can carry.
const KINDS: &[&str] = &[
    "unsupported-manifest-format",
    "invalid-manifest",
    "malformed-section",
    "duplicate-key",
    "non-string-specifier",
    "disallowed-specifier",
    "missing-catalog-entry",
];

/// Every kind of finding the rule has carries a hint under this policy's name,
///  and the code is the rule's kebab-case spelling.
#[test]
fn every_kind_of_the_rule_has_a_hint() {
    for kind in KINDS {
        // The catalog rule's hint never speaks of a commit, so no answer about one is handed in.
        let hint: &str = finding_hint("mono/catalog-specifiers", kind, None)
            .unwrap_or_else(|| panic!("{kind} has no hint"));
        assert!(hint.starts_with("Hint: "), "{kind}: {hint}");
    }
    assert_eq!(
        finding_hint("mono/catalog-specifiers", "unknown", None),
        None
    );
}
