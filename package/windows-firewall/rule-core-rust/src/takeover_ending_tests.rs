//! Controls for the ending line that tells the console how a take-over command ended.

/// What:
///     `crate::takeover_ending` holds `TakeoverEnding` and the functions that write and read one ending JSON line,
///     `format_takeover_ending_line` and `parse_takeover_ending_line`.
/// Why:
///     The controls round-trip every ending name through its own JSON line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverEnding, formatTakeoverEndingLine, parseTakeoverEndingLine } from './takeover_ending.ts';
/// ```
use crate::takeover_ending::{
    TakeoverEnding,
    TakeoverEndingDetails,
    format_takeover_ending_line,
    format_takeover_ending_line_with_state,
    parse_takeover_ending_details,
    parse_takeover_ending_line,
};

/// Every ending has its own JSON name and reads back as the same ending.
#[test]
fn every_ending_round_trips_through_its_own_line() {
    let endings: [TakeoverEnding; 6] = [
        TakeoverEnding::Done,
        TakeoverEnding::Declined,
        TakeoverEnding::RolledBack,
        TakeoverEnding::PlanChanged,
        TakeoverEnding::Failed,
        TakeoverEnding::RollbackFailed,
    ];
    for ending in endings {
        let line: String = format_takeover_ending_line(ending);
        assert_eq!(parse_takeover_ending_line(line.as_str()), Some(ending));
    }
    assert_eq!(
        format_takeover_ending_line(TakeoverEnding::Done),
        r#"{"what":"ending","ending":"done","count":1,"of":1}"#
    );
    assert_eq!(
        format_takeover_ending_line(TakeoverEnding::PlanChanged),
        r#"{"what":"ending","ending":"plan_changed","count":0,"of":1}"#
    );
    assert_eq!(
        format_takeover_ending_line(TakeoverEnding::RollbackFailed),
        r#"{"what":"ending","ending":"rollback_failed","count":0,"of":1}"#
    );
}

/// A progress line,
/// a broken line or an unknown ending name is not an ending.
#[test]
fn other_lines_and_unknown_endings_are_not_endings() {
    assert_eq!(
        parse_takeover_ending_line(r#"{"what":"added","count":1,"of":2}"#),
        None
    );
    assert_eq!(
        parse_takeover_ending_line(r#"{"what":"ending","ending":"mystery"}"#),
        None
    );
    assert_eq!(parse_takeover_ending_line("not json"), None);
    assert_eq!(parse_takeover_ending_line(""), None);
    assert_eq!(
        parse_takeover_ending_line(r#"{"what":"ending","ending":"done","extra":1}"#),
        None
    );
}

/// A rollback ending carries whether the old service ran before the take-over.
#[test]
fn rollback_ending_carries_the_old_service_before_state() {
    for running in [true, false] {
        let line: String =
            format_takeover_ending_line_with_state(TakeoverEnding::RolledBack, Some(running));
        assert_eq!(
            parse_takeover_ending_details(line.as_str()),
            Some(TakeoverEndingDetails {
                ending: TakeoverEnding::RolledBack,
                old_service_was_running: Some(running),
                reason: None,

                going_back_reason: None,

                putting_back: None,
            })
        );
    }
    let without: String = format_takeover_ending_line(TakeoverEnding::RolledBack);
    assert_eq!(
        parse_takeover_ending_details(without.as_str()),
        Some(TakeoverEndingDetails {
            ending: TakeoverEnding::RolledBack,
            old_service_was_running: None,
            reason: None,

            going_back_reason: None,

            putting_back: None,
        })
    );
    assert!(
        format_takeover_ending_line_with_state(TakeoverEnding::RolledBack, Some(false))
            .contains(r#""old_service_was_running":false"#)
    );
}

/// A failed ending carries its structured reason through JSON and reads it back.
#[test]
fn failed_ending_carries_its_structured_reason() {
    let reason: crate::TakeoverFailureReason = crate::TakeoverFailureReason::ServiceStart {
        service: "wfwc".to_string(),
        message: "StartServiceW failed: denied".to_string(),
    };
    let line: String = crate::format_takeover_ending_line_with_details(
        TakeoverEnding::Failed,
        None,
        Some(reason.clone()),
    );
    assert_eq!(
        parse_takeover_ending_details(line.as_str()),
        Some(TakeoverEndingDetails {
            ending: TakeoverEnding::Failed,
            old_service_was_running: None,
            reason: Some(reason),

            going_back_reason: None,

            putting_back: None,
        })
    );
}

/// A failed ending carries both distinct failure reasons through JSON.
#[test]
fn failed_ending_carries_a_put_back_reason() {
    let first: crate::TakeoverFailureReason = crate::TakeoverFailureReason::Other {
        message: "first failed".to_string(),
    };
    let back: crate::TakeoverFailureReason = crate::TakeoverFailureReason::Other {
        message: "putting back failed".to_string(),
    };
    let line: String = crate::format_takeover_ending_line_with_reasons(
        TakeoverEnding::RollbackFailed,
        None,
        Some(first.clone()),
        Some(back.clone()),
    );
    assert_eq!(
        parse_takeover_ending_details(line.as_str()),
        Some(TakeoverEndingDetails {
            ending: TakeoverEnding::RollbackFailed,
            old_service_was_running: None,
            reason: Some(first),
            going_back_reason: Some(back),
            putting_back: None,
        })
    );
}

/// An ending line says whether the service program started in the put-back direction.
#[test]
fn ending_line_carries_the_started_direction() {
    let line: String = crate::format_takeover_ending_line_with_direction(
        TakeoverEnding::RolledBack,
        Some(true),
        None,
        None,
        Some(false),
    );
    assert_eq!(
        parse_takeover_ending_details(line.as_str()),
        Some(TakeoverEndingDetails {
            ending: TakeoverEnding::RolledBack,
            old_service_was_running: Some(true),
            reason: None,
            going_back_reason: None,
            putting_back: Some(false),
        })
    );
    let back: String = crate::format_takeover_ending_line_with_direction(
        TakeoverEnding::RolledBack,
        Some(true),
        None,
        None,
        Some(true),
    );
    assert_eq!(
        parse_takeover_ending_details(back.as_str())
            .and_then(|details| return details.putting_back),
        Some(true)
    );
}
