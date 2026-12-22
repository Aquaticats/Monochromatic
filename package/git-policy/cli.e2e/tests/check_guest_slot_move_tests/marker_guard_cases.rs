//! What:
//!  Ports the TypeScript marker guard that holds the driver's list to the arm's printed lines.
//! Why:
//!  The arm is Rust code of the wrapper's tests and the marker list is separate,
//!  so changed words or a removed print must be caught without a guest run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(markers.filter((marker) => namesNothing({ marker, lines }))).toEqual([]);
//! ```

use git_policy_cli_e2e::check_guest_slot_move_markers::EXPECTED_MARKERS;
use crate::check_guest_slot_move_support::markers::{
    THE_ARMS_ONLY_LINE_OUTSIDE_THE_FAMILIES,
    THE_TWO_REMOVAL_LINES,
    lines_named_by,
    lines_outside_families,
    marker_lines,
    markers_of_list_source,
    names_nothing,
    printed_lines,
};

/// The TypeScript driver whose marker list the guard reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('slot-state-and-move-refusal-guest.ts', 'utf8');
/// ```
const DRIVER_SOURCE: &str = include_str!(
    "../../../cli/e2e/slot-state-and-move-refusal-guest.ts"
);

/// The arm source the guard reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('../src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_slot_state_guest_tests.rs', 'utf8');
/// ```
const ARM_SOURCE: &str = include_str!(
    "../../../cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_slot_state_guest_tests.rs"
);

/// Read the arm's printed literals and marker lines for one test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// markerLines(printedLines(ARM_SOURCE));
/// ```
fn arm_lines() -> Vec<String> {
    return marker_lines(&printed_lines(ARM_SOURCE).expect("arm prints are readable"));
}

/// Every marker names a line the arm prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(unnamed).toEqual([]);
/// ```
#[test]
fn every_marker_names_a_line_the_arm_prints() {
    let lines: Vec<String> = arm_lines();
    let unnamed: Vec<&str> = EXPECTED_MARKERS
        .iter()
        .copied()
        .filter(|marker| return names_nothing(marker, lines.as_slice()))
        .collect();
    assert_eq!(unnamed, Vec::<&str>::new());
}

/// Every line the arm prints is named by a marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(markerLines(printedLines(ARM_SOURCE)).filter(isNamedByNone)).toEqual([]);
/// ```
#[test]
fn every_line_the_arm_prints_is_named_by_a_marker() {
    let lines: Vec<String> = arm_lines();
    let unnamed: Vec<&String> = lines
        .iter()
        .filter(|line| {
            return EXPECTED_MARKERS
                .iter()
                .all(|marker| return names_nothing(marker, &[(*line).clone()]));
        })
        .collect();
    assert_eq!(unnamed, Vec::<&String>::new());
}

/// Every line outside the marker families is the arm's own guest guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(outside.filter((line) => !line.startsWith(GUARD))).toEqual([]);
/// ```
#[test]
fn a_line_of_the_arm_outside_every_marker_family_is_the_arm_guard() {
    let printed: Vec<String> = printed_lines(ARM_SOURCE).expect("arm prints are readable");
    let outside: Vec<String> = printed
        .iter()
        .filter(|line| {
            return !marker_lines(&[(*line).clone()]).contains(*line);
        })
        .cloned()
        .collect();
    let unexpected: Vec<String> = outside
        .iter()
        .filter(|line| return !line.starts_with(THE_ARMS_ONLY_LINE_OUTSIDE_THE_FAMILIES))
        .cloned()
        .collect();
    assert_eq!(unexpected, Vec::<String>::new());
    assert!(!lines_outside_families(printed.as_slice()).is_empty());
}

/// Both answers of the unmounted clone's removal are listed and printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(THE_TWO_REMOVAL_LINES.filter((line) => !markers.includes(line))).toEqual([]);
/// ```
#[test]
fn both_answers_of_the_unmounted_clone_removal_are_named() {
    let missing_list: Vec<&str> = THE_TWO_REMOVAL_LINES
        .iter()
        .copied()
        .filter(|line| return !EXPECTED_MARKERS.contains(line))
        .collect();
    assert_eq!(missing_list, Vec::<&str>::new());
    let lines: Vec<String> = arm_lines();
    let unprinted: Vec<&str> = THE_TWO_REMOVAL_LINES
        .iter()
        .copied()
        .filter(|line| return names_nothing(line, lines.as_slice()))
        .collect();
    assert_eq!(unprinted, Vec::<&str>::new());
}

/// A print the guard cannot read is refused,
/// never guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(printedLines('fn f() { println!("REMOVAL wrapper')).toThrow();
/// ```
#[test]
fn a_print_the_guard_cannot_read_is_refused() {
    assert!(printed_lines("fn f() { println!(\"REMOVAL wrapper").is_err());
    assert!(printed_lines("fn f() { println!(GUEST_VARIABLE); }").is_err());
}

/// The TypeScript driver's own list parses to the Rust module's typed list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(driverMarkers(DRIVER_SOURCE)).toEqual([...EXPECTED_MARKERS]);
/// ```
#[test]
fn the_driver_list_source_matches_the_typed_marker_list() {
    let parsed: Vec<String> = markers_of_list_source(DRIVER_SOURCE)
        .expect("the TypeScript driver declares EXPECTED_MARKERS");
    let typed: Vec<String> = EXPECTED_MARKERS
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
    assert_eq!(parsed, typed);
}

/// A list the guard cannot read is refused,
/// never guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => driverMarkers(DRIVER_SOURCE.replace("  '", '  EXPECTED_MARKER = "'))).toThrow();
/// ```
#[test]
fn a_list_the_guard_cannot_read_is_refused() {
    let mutated: String = DRIVER_SOURCE.replacen("  '", "  EXPECTED_MARKER = \"", 1);
    assert_ne!(mutated, DRIVER_SOURCE);
    assert!(markers_of_list_source(mutated.as_str()).is_err());
}

/// The marker the driver held before the merge names nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(namesNothing({ marker: beforeTheMerge, lines })).toBe(true);
/// ```
#[test]
fn the_marker_the_driver_held_before_the_merge_names_nothing() {
    let before_the_merge =
        "REMOVAL wrapper class=known-unmounted-clone status=removed clone=gone records=gone";
    assert!(!EXPECTED_MARKERS.contains(&before_the_merge));
    assert!(names_nothing(before_the_merge, arm_lines().as_slice()));
}

/// A line taken out of the arm leaves its marker naming nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutTheRefusal = ARM_SOURCE.replace('println!("...force=none...");', '');
/// expect(namesNothing({ marker, lines })).toBe(true);
/// ```
#[test]
fn a_line_taken_out_of_the_arm_leaves_its_marker_naming_nothing() {
    let line = "println!(\"REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands\");";
    let without: String = ARM_SOURCE.replace(line, "");
    assert_ne!(without, ARM_SOURCE);
    let lines: Vec<String> = marker_lines(&printed_lines(without.as_str()).expect("readable"));
    assert!(names_nothing(THE_TWO_REMOVAL_LINES[0], lines.as_slice()));
}

/// A changed word in a line leaves its marker naming nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changed = ARM_SOURCE.replace('records=gone', 'records=kept');
/// expect(namesNothing({ marker, lines })).toBe(true);
/// ```
#[test]
fn a_changed_word_in_a_line_leaves_its_marker_naming_nothing() {
    let changed: String = ARM_SOURCE.replace(
        "\"REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone\"",
        "\"REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=kept\"",
    );
    assert_ne!(changed, ARM_SOURCE);
    let lines: Vec<String> = marker_lines(&printed_lines(changed.as_str()).expect("readable"));
    assert!(names_nothing(THE_TWO_REMOVAL_LINES[1], lines.as_slice()));
    let _named = lines_named_by(THE_TWO_REMOVAL_LINES[1], arm_lines().as_slice());
}
