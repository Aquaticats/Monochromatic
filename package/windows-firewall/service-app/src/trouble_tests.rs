//! Controls for logging each trouble once at its start and end.

/// Everything in the file under test.
use super::*;

/// Repeated failure logs once;
/// recovery logs one ending once.
#[test]
fn trouble_logs_once_at_start_and_once_at_end() {
    let mut troubles = Troubles::default();
    let first = troubles.observe("recent-refusals", Some("cannot read the log"));
    assert_eq!(first.len(), 1);
    assert!(
        matches!(&first[0], TroubleAction::Began(text) if text.contains("cannot read the log"))
    );
    assert!(
        troubles
            .observe("recent-refusals", Some("cannot read the log"))
            .is_empty()
    );
    let ended = troubles.observe("recent-refusals", None);
    assert_eq!(
        ended,
        vec![TroubleAction::Ended("recent-refusals".to_string())]
    );
    assert!(troubles.observe("recent-refusals", None).is_empty());
    let again = troubles.observe("recent-refusals", Some("cannot read the log"));
    assert_eq!(again.len(), 1);
}

/// Different troubles are logged independently.
#[test]
fn troubles_are_independent() {
    let mut troubles = Troubles::default();
    assert_eq!(troubles.observe("a", Some("one")).len(), 1);
    assert_eq!(troubles.observe("b", Some("two")).len(), 1);
    assert_eq!(troubles.observe("a", None).len(), 1);
    assert_eq!(troubles.observe("b", None).len(), 1);
}
