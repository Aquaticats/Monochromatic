//! Captured spelling,
//! touching and beginning cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod split_rust_path_tokens_corpus_support;

use git_policy_cli_container_tests::split_rust_path_tokens_paths_in_text::{
    PathBeginning,
    PathBeginningFound,
    beginnings_in,
};
use split_rust_path_tokens_corpus_support::run_case;

/// Captured case beginning-text-crate.
#[test]
fn beginning_text_crate() {
    run_case("beginning-text-crate");
}

/// Captured case beginning-text-self.
#[test]
fn beginning_text_self() {
    run_case("beginning-text-self");
}

/// Captured case beginning-text-super.
#[test]
fn beginning_text_super() {
    run_case("beginning-text-super");
}

/// Captured case path-text-crate.
#[test]
fn path_text_crate() {
    run_case("path-text-crate");
}

/// Captured case path-text-empty-segments.
#[test]
fn path_text_empty_segments() {
    run_case("path-text-empty-segments");
}

/// Captured case path-text-self-brace.
#[test]
fn path_text_self_brace() {
    run_case("path-text-self-brace");
}

/// Captured case path-text-super-two.
#[test]
fn path_text_super_two() {
    run_case("path-text-super-two");
}

/// Captured case written-crate.
#[test]
fn written_beginning_crate() {
    run_case("written-crate");
}

/// Captured case written-self.
#[test]
fn written_beginning_self() {
    run_case("written-self");
}

/// Captured case written-super-one.
#[test]
fn written_beginning_super_one() {
    run_case("written-super-one");
}

/// Captured case written-super-two.
#[test]
fn written_beginning_super_two() {
    run_case("written-super-two");
}

/// Captured case written-super-zero.
#[test]
fn written_beginning_super_zero() {
    run_case("written-super-zero");
}

/// Captured case touches-after-colon.
#[test]
fn name_touches_after_colon() {
    run_case("touches-after-colon");
}

/// Captured case touches-after-digit.
#[test]
fn name_touches_after_digit() {
    run_case("touches-after-digit");
}

/// Captured case touches-after-emoji-name.
#[test]
fn name_touches_after_emoji_name() {
    run_case("touches-after-emoji-name");
}

/// Captured case touches-after-emoji-start.
#[test]
fn name_touches_after_emoji_start() {
    run_case("touches-after-emoji-start");
}

/// Captured case touches-after-name-character.
#[test]
fn name_touches_after_name_character() {
    run_case("touches-after-name-character");
}

/// Captured case touches-after-space.
#[test]
fn name_touches_after_space() {
    run_case("touches-after-space");
}

/// Captured case touches-after-underscore.
#[test]
fn name_touches_after_underscore() {
    run_case("touches-after-underscore");
}

/// Captured case touches-after-unicode.
#[test]
fn name_touches_after_unicode() {
    run_case("touches-after-unicode");
}

/// Captured case touches-start.
#[test]
fn name_touches_at_start() {
    run_case("touches-start");
}

/// Beginnings read from one unicode text report UTF-16 unit places in order.
#[test]
fn beginnings_in_reports_utf16_places() {
    let found: Vec<PathBeginningFound> = beginnings_in("\u{00e9} crate::a; super::b;");
    assert_eq!(
        found,
        vec![
            PathBeginningFound {
                at: 2,
                beginning: PathBeginning::Crate,
            },
            PathBeginningFound {
                at: 12,
                beginning: PathBeginning::Super,
            },
        ]
    );
}
