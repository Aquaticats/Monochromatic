//! Controls of the line that names the housekeeping a round left for a later one.

use super::*;

/// What:
///  A hundred deferred items are named by their count and five names,
///  not by every name.
/// Why:
///  A line that named every item grew with the queue and was said at every look while the slice was spent.
#[test]
fn a_hundred_deferred_items_take_a_count_and_five_names() {
    let names: Vec<String> = (0..100)
        .map(|index| return format!("maintenance-{index:032x}"))
        .collect();
    let line: String = housekeeping_left_line(names.as_slice(), Path::new("/repo/.git"), 500, 500);
    assert!(
        line.starts_with("the round leaves 100 housekeeping items"),
        "{line}"
    );
    assert!(line.ends_with(", and 95 more"), "{line}");
    assert!(
        line.len() < 700,
        "the line is bounded: {} bytes: {line}",
        line.len()
    );
    assert!(
        !line.contains("maintenance-00000000000000000000000000000064"),
        "the hundredth name is left to the count"
    );
}
