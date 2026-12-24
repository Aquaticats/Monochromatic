//! What:
//!  Controls of the settling-clone lines:
//!  overdue,
//!  just begun,
//!  none,
//!  a pool that could not be asked,
//!  an unreadable record and the line's place in the report.
//! Why:
//!  Each is one thing a person has to be told,
//!  or must not be.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(checkSettlingClones(facts)[0].line()).toContain('finding: overdue');
//! ```

use super::super::check_outcome::CheckReport;
use super::super::route_checks::route_checks;
use super::super::route_test_facts::healthy_route_facts;
use super::{
    SettlingCloneFacts,
    SettlingClonesFacts,
    check_settling_clones,
    size_in_words,
    the_longest_a_pass_takes,
};
use std::time::Duration;

/// A clone settling for this long after a pass had its time.
const PAST_A_PASS: Duration = Duration::from_secs(1);

/// The room the fixture's origin snapshot holds.
const ORIGIN_BYTES: u64 = 9_400_000_000;

/// The room the fixture's clone holds.
const CLONE_BYTES: u64 = 4_096;

/// One settling clone of the given age.
fn a_clone(settled_for: Duration) -> SettlingCloneFacts {
    return SettlingCloneFacts {
        slot: String::from("one"),
        clone: String::from("tank/clones/one"),
        reason: String::from("proof"),
        settled_for,
        why: String::from("the words the service recorded."),
        what_to_do: None,
        origin_snapshot: String::from("tank/checkout@origin-one"),
        origin_room: Ok(ORIGIN_BYTES),
        clone_room: Ok(CLONE_BYTES),
    };
}

/// The report's lines for the given clones.
fn lines_of(clones: Vec<SettlingCloneFacts>) -> Vec<String> {
    return check_settling_clones(&SettlingClonesFacts {
        clones,
        unread: Vec::new(),
    })
    .iter()
    .map(CheckReport::line)
    .collect();
}

#[test]
fn a_clone_settling_longer_than_a_pass_is_listed_with_why_room_and_what_to_do() {
    let mut old: SettlingCloneFacts = a_clone(the_longest_a_pass_takes() + PAST_A_PASS);
    old.what_to_do = Some(String::from("commit in this repository"));
    let lines: Vec<String> = lines_of(vec![old]);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line: &str = lines[0].as_str();
    assert!(
        line.starts_with("zfs: settling-clones: finding: overdue: "),
        "{line}"
    );
    assert!(
        line.contains("the clone `tank/clones/one` of the slot `one`"),
        "{line}"
    );
    assert!(line.contains("settle reason is `proof`"), "{line}");
    assert!(
        line.contains("Why it is still there: the words the service recorded."),
        "{line}"
    );
    assert!(
        line.contains(format!("holds 8.8 GiB ({ORIGIN_BYTES} bytes)").as_str()),
        "{line}"
    );
    assert!(
        line.contains(format!("snapshots 0.0 MiB ({CLONE_BYTES} bytes)").as_str()),
        "{line}"
    );
    assert!(
        line.contains("so settling it frees about 8.8 GiB."),
        "{line}"
    );
    assert!(
        line.ends_with("What to do: commit in this repository."),
        "{line}"
    );
}

#[test]
fn a_clone_that_has_just_begun_settling_is_not_a_finding() {
    for age in [Duration::ZERO, the_longest_a_pass_takes()] {
        let lines: Vec<String> = lines_of(vec![a_clone(age)]);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(
            lines[0].starts_with("zfs: settling-clones: pass: "),
            "{}",
            lines[0]
        );
    }
}

#[test]
fn no_settling_clone_is_one_pass_line() {
    let lines: Vec<String> = lines_of(Vec::new());
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("zfs: settling-clones: pass: no clone of this repository"),
        "{}",
        lines[0]
    );
}

#[test]
fn a_pool_that_cannot_be_asked_is_said_where_the_room_would_be() {
    let mut old: SettlingCloneFacts = a_clone(the_longest_a_pass_takes() + PAST_A_PASS);
    old.origin_room = Err(String::from("the device did not open"));
    old.clone_room = Err(String::from("the device did not open"));
    let lines: Vec<String> = lines_of(vec![old]);
    let line: &str = lines[0].as_str();
    assert!(
        line.contains("could not be asked of the pool (the device did not open)"),
        "{line}"
    );
    assert!(!line.contains("frees about"), "{line}");
}

#[test]
fn a_record_that_cannot_be_read_is_unknown_rather_than_nothing_settling() {
    let reports: Vec<CheckReport> = check_settling_clones(&SettlingClonesFacts {
        clones: Vec::new(),
        unread: vec![String::from("the binding cannot be parsed")],
    });
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(reports[0].unknown(), "{}", reports[0].line());
    assert!(reports[0].line().contains("the binding cannot be parsed"));
}

#[test]
fn the_route_report_lists_an_overdue_settling_clone() {
    let mut facts = healthy_route_facts();
    facts
        .settling
        .clones
        .push(a_clone(the_longest_a_pass_takes() + PAST_A_PASS));
    let lines: Vec<String> = route_checks(&facts).iter().map(CheckReport::line).collect();
    assert!(
        lines
            .iter()
            .any(|line| return line.starts_with("zfs: settling-clones: finding: overdue: ")),
        "{lines:?}"
    );
}
#[test]
fn a_size_is_said_in_gib_or_mib_with_one_decimal() {
    assert_eq!(size_in_words(9_876_543_210), "9.2 GiB");
    assert_eq!(size_in_words(1_406_976), "1.3 MiB");
    assert_eq!(size_in_words(1_073_741_824), "1.0 GiB");
    assert_eq!(size_in_words(1_073_741_823), "1024.0 MiB");
    assert_eq!(size_in_words(0), "0.0 MiB");
}

#[test]
fn the_printed_limit_and_age_are_the_ones_compared_seconds_included() {
    assert_eq!(the_longest_a_pass_takes(), Duration::from_secs(750));
    let line: String = lines_of(vec![a_clone(the_longest_a_pass_takes() + PAST_A_PASS)]).remove(0);
    assert!(
        line.contains("has been settling for 12 min 31 s, "),
        "{line}"
    );
    assert!(line.contains("takes (12 min 30 s)"), "{line}");
    let young: String = lines_of(vec![a_clone(
        the_longest_a_pass_takes() + Duration::from_millis(500),
    )])
    .remove(0);
    assert!(young.starts_with("zfs: settling-clones: pass: "), "{young}");
    assert!(young.contains("(12 min 30 s)"), "{young}");
}
