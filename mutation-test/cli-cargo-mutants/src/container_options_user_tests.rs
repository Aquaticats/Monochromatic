//! What:
//!  Unit controls for the Podman keep-id user namespace builder.
//! Why:
//!  Numeric image users map onto the host user while named parts add no option.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(keepIdArguments('1000:1001')).toEqual(['--userns=keep-id:uid=1000,gid=1001']);
//! ```

/// Import the parent keep-id builder.
use super::keep_id_arguments;

/// Numeric user and group become the keep-id option unchanged.
#[test]
fn maps_numeric_image_user_and_group() {
    assert_eq!(
        keep_id_arguments("1000:1001"),
        vec!["--userns=keep-id:uid=1000,gid=1001".to_string()]
    );
}

/// An empty or whitespace-only image user maps the host user onto root.
#[test]
fn maps_empty_image_user_onto_root() {
    assert_eq!(
        keep_id_arguments(""),
        vec!["--userns=keep-id:uid=0,gid=0".to_string()]
    );
    assert_eq!(
        keep_id_arguments("\n"),
        vec!["--userns=keep-id:uid=0,gid=0".to_string()]
    );
}

/// A user without a group receives the root group.
#[test]
fn gives_missing_group_the_root_group() {
    assert_eq!(
        keep_id_arguments("1000"),
        vec!["--userns=keep-id:uid=1000,gid=0".to_string()]
    );
}

/// Named users,
///  named groups,
///  extra parts and negative numbers add no option.
#[test]
fn adds_nothing_for_unsupported_user_text() {
    for image_user in [
        "tester",
        "1000:staff",
        "1000:1000:1000",
        "-1",
        " 1000 : 1001 ",
        ":",
        "1000:",
    ] {
        assert!(
            keep_id_arguments(image_user).is_empty(),
            "{image_user} must produce no keep-id argument"
        );
    }
}

/// A decimal predicate accepts digits and nothing else.
#[test]
fn accepts_only_digit_parts() {
    assert!(super::is_decimal("0"));
    assert!(super::is_decimal("1000"));
    assert!(!super::is_decimal(""));
    assert!(!super::is_decimal("12a"));
    assert!(!super::is_decimal("-1"));
}
