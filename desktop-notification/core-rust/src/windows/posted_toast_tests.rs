//! A toast that was withdrawn or replaced is never shown again.

/// What:
///     `PostedToast` is the record of one toast.
/// Why:
///     The record under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PostedToast } from './posted_toast';
/// ```
use super::PostedToast;

/// What:
///     `#[test]` marks a function the test runner calls;
///     the test fails when it panics.
/// Why:
///     A withdrawn toast must stay down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('name', () => {});
/// ```
#[test]
fn a_retired_toast_is_not_shown_again() {
    // XML that Windows would refuse: a showing that reaches Windows cannot succeed.
    let toast = PostedToast::new(
        "id",
        "tag".to_string(),
        "group",
        true,
        "<".to_string(),
        None,
        |_| {},
    );
    toast.retire();
    // What:
    //     `assert_eq!(a, b)` fails the test when the two differ; `assert!(x)` when `x` is false.
    // Why:
    //     A showing that reached Windows would fail on this XML.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(a).toEqual(b);
    // ```
    assert!(toast.show(true).is_ok());
}
