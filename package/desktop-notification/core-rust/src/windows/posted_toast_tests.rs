//! A toast that was withdrawn or replaced is never shown again.

/// Imports what is tested.
use super::PostedToast;

#[test]
fn a_retired_toast_is_not_shown_again() {
    // XML that Windows would refuse: a showing that reaches Windows cannot succeed.
    let toast = PostedToast::new("id", "tag".to_string(), "group", true, "<".to_string(), None, |_| {});
    toast.retire();
    assert!(toast.show(true).is_ok());
}
