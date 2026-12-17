//! The unit tests of the private Cargo view's verb list.

use crate::private_build_home::verb_is_private;

#[test]
fn build_test_lint_and_metadata_verbs_are_private() {
    for verb in ["build", "check", "test", "clippy", "doc", "metadata", "nextest"] {
        assert!(verb_is_private(verb), "{verb}");
    }
}

#[test]
fn fetching_and_registry_writing_verbs_stay_on_the_shared_cargo_home() {
    for verb in ["fetch", "update", "add", "remove", "vendor", "package", "publish", "info"] {
        assert!(!verb_is_private(verb), "{verb}");
    }
}
