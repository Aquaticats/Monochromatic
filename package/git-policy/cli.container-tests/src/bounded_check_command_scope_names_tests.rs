//! Sidecar tests for the scope run token and pure naming helpers.

/// Import the module under test.
use super::*;

#[test]
fn run_token_is_a_32_character_lower_hex_word_without_hyphens() {
    let token: String = run_token_of_scopes();
    assert_eq!(token.len(), 32);
    assert!(!token.contains('-'));
    assert!(
        token
            .chars()
            .all(|character| return character.is_ascii_hexdigit() && !character.is_ascii_uppercase())
    );
}

#[test]
fn two_fresh_run_tokens_differ() {
    let first: String = run_token_of_scopes();
    let second: String = run_token_of_scopes();
    assert_ne!(first, second);
}

#[test]
fn scope_name_joins_prefix_label_stamp_and_token() {
    let name: String = check_scope_name(
        "git-policy-cli-test-unit",
        "20261111T133700-0500",
        "a1b2c3d4",
    );
    assert_eq!(
        name,
        "gpc-check-git-policy-cli-test-unit-20261111T133700-0500-a1b2c3d4"
    );
}

#[test]
fn two_tokens_in_one_second_give_different_scope_names() {
    let first: String = check_scope_name(
        "git-policy-cli-test-unit",
        "20261111T133700-0500",
        "a1b2c3d4",
    );
    let second: String = check_scope_name(
        "git-policy-cli-test-unit",
        "20261111T133700-0500",
        "e5f60718",
    );
    assert_ne!(first, second);
}
