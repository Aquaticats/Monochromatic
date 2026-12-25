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

/// What:
///  The same items left are said once although each round spent other milliseconds,
///  and said again when other items are left.
/// Why:
///  The line names what the round spent,
///  so a comparison of whole lines never found two that were equal and the journal got one at every look.
#[test]
fn the_same_items_left_are_said_once_whatever_the_round_spent() {
    let git_dir: &Path = Path::new("/a-git-directory-only-this-test-names");
    let both: Vec<String> = ["maintenance-one".to_owned(), "maintenance-two".to_owned()].to_vec();
    let first: String = housekeeping_left_line(both.as_slice(), git_dir, 501, 500);
    let later: String = housekeeping_left_line(both.as_slice(), git_dir, 502, 500);
    assert_ne!(first, later, "the lines differ in what the round spent");
    let items: String = both.join(" ");
    assert!(
        say_the_left_line_once((git_dir, "handed back"), items.as_str(), first.as_str()),
        "the first look says it"
    );
    assert!(
        !say_the_left_line_once((git_dir, "handed back"), items.as_str(), later.as_str()),
        "the same items are not said again"
    );
    assert!(
        say_the_left_line_once((git_dir, "handed back"), "maintenance-two", later.as_str()),
        "other items are said"
    );
    assert!(
        say_the_left_line_once((git_dir, "still pending"), items.as_str(), first.as_str()),
        "items left in another place are said for themselves"
    );
    assert!(
        !say_the_left_line_once((git_dir, "handed back"), "maintenance-two", later.as_str()),
        "and the first place is not forgotten over it"
    );
}
