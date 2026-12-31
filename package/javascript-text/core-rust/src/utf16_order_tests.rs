//! What:
//!  Tests for the UTF-16 code-unit order JavaScript compares and sorts strings in.
//! Why:
//!  They pin the order a real Node run gave,
//!  including supplementary characters and U+0085 and U+FEFF.

use crate::utf16_order::{
    by_javascript_order,
    javascript_order,
    sort_javascript_order,
};
use std::cmp::Ordering;

#[test]
fn order_matches_node_sort_and_comparison() {
    // Node.js v26.15.1: ["\uFFFD", "\u{1F600}", "a", "b"].sort()
    // answers ["a", "b", "😀", "�"], and "\uFFFD" < "\u{1F600}" is false.
    assert_eq!(javascript_order("\u{fffd}", "\u{1f600}"), Ordering::Greater);
    assert_eq!(javascript_order("\u{0085}", "\u{feff}"), Ordering::Less);
    assert_eq!(javascript_order("a", "b"), Ordering::Less);
    assert_eq!(javascript_order("same", "same"), Ordering::Equal);
    let mut names: Vec<String> = vec![
        String::from("\u{fffd}"),
        String::from("\u{1f600}"),
        String::from("a"),
        String::from("b"),
    ];
    sort_javascript_order(names.as_mut_slice());
    assert_eq!(names, vec!["a", "b", "\u{1f600}", "\u{fffd}"]);
}

#[test]
fn by_javascript_order_orders_owned_names() {
    let mut names: Vec<String> = vec![
        String::from("b"),
        String::from("a"),
        String::from("\u{fffd}"),
        String::from("\u{1f600}"),
    ];
    names.sort_by(by_javascript_order::<String>);
    assert_eq!(names, vec!["a", "b", "\u{1f600}", "\u{fffd}"]);
}
