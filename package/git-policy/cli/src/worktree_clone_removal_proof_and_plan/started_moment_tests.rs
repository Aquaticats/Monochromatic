//! What:
//!  The controls of the `started` field:
//!  the meaning of the offset it writes,
//!  at the moment this command reads and at instants a control states,
//!  and each shape the grammar refuses.
//! Why:
//!  A reader that read a moment out of an unchecked string would decide something by a value nothing
//!  guarantees,
//!  and the plan's own rule is that no reader decides anything by the moment at all
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "Field by field").
//!  The field's record says the offset is the machine's own,
//!  so a control that read only the text's shape stayed green while the field wrote `+00:00` on every host
//!  (the alpha.56 read's L6).
//!  The bodies that read a clock or a zone run in a child of their own whose `TZ` states the zone,
//!  because the environment belongs to a process and a threaded run shares one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theStampOf(anInstantIn('EST5EDT'))).toBe('2026-03-08T01:59:59-05:00');
//! expect(nowWithOffset()).toMatch(/-0[45]:00$/);
//! ```

use super::{
    STAMP_WITH_OFFSET_BYTES,
    is_seconds_with_offset,
    now_with_offset,
    the_stamp_of,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
use std::ffi::OsStr;

/// The zone east of UTC with no daylight-saving change this machine keeps,
/// as a POSIX rule the clock reads without a zone database:
/// Japan Standard Time,
/// nine hours ahead,
/// no rule.
const A_ZONE_NINE_HOURS_AHEAD: &str = "JST-9";

/// The zone west of UTC with a daylight-saving change,
/// as the POSIX rule the clock reads without a zone database:
/// five hours behind,
/// one hour of summer time,
/// from the second Sunday of March at 02:00 to the first Sunday of November at 02:00.
const A_ZONE_FIVE_HOURS_BEHIND_WITH_SUMMER_TIME: &str = "EST5EDT,M3.2.0,M11.1.0";

/// The two offsets that zone holds,
/// stated as the field writes them.
const THE_OFFSETS_OF_THE_WESTERN_ZONE: &[&str] = &["-05:00", "-04:00"];

/// The one offset the eastern zone holds,
/// stated as the field writes it.
const THE_OFFSETS_OF_THE_EASTERN_ZONE: &[&str] = &["+09:00"];

/// The second before the western zone's summer time begins,
/// which is 01:59:59 there on 2026-03-08,
/// and the second it begins,
/// which is 03:00:00 there.
const THE_SECOND_BEFORE_SUMMER_TIME: &str = "2026-03-08T06:59:59Z";
const THE_SECOND_SUMMER_TIME_BEGINS: &str = "2026-03-08T07:00:00Z";

/// What:
///  The stamp the field writes in the zone a child's `TZ` names,
///  for this moment and for each instant the caller states.
/// Why:
///  One body serves both zones,
///  and the zone's offsets and its instants are the caller's,
///  so an arm that changes one fact of a zone cannot read another zone's copy of it.
///  The body runs in a child of its own,
///  because `TZ` belongs to a process and a threaded run shares one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runUnder('JST-9', () => { expect(theStampOf(instant)).toBe('...'); });
/// ```
fn the_stamp_under(
    zone: &str,
    name: &str,
    the_offsets_the_zone_holds: &[&str],
    instants_and_their_stamps: &[(&str, &str)],
) {
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        name,
        &[("TZ", OsStr::new(zone))],
        &[],
        || {
            // What: this moment's stamp, and the offset it must end with.
            // Why:  the field is a person's local hour, so the offset is one the zone holds now.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(theOffsetsTheZoneHolds.some((held) => nowWithOffset().endsWith(held))).toBe(true);
            // ```
            let now: String = now_with_offset();
            assert!(
                the_offsets_the_zone_holds
                    .iter()
                    .any(|held| return now.ends_with(held)),
                "the stamp ends with an offset the zone holds: {now}"
            );
            // What: the stamp of each instant the caller states, on both sides of a change where it states one.
            // Why:  the offset a stamp carries is the zone's offset at that instant, and a zone's other offset is
            //       reachable only at an instant the clock is not standing on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [instant, stamped] of instantsAndTheirStamps) expect(theStampOf(parse(instant))).toBe(stamped);
            // ```
            for (instant, stamped) in instants_and_their_stamps {
                let moment = instant
                    .parse::<jiff::Timestamp>()
                    .expect("an instant this control states")
                    .to_zoned_datetime(jiff::tz::TimeZone::system());
                assert_eq!(
                    the_stamp_of(&moment),
                    *stamped,
                    "the stamp of {instant} is the local hour and the offset that zone had then"
                );
            }
        },
    );
}

/// The stamp of a moment in a zone west of UTC is that zone's offset,
/// on both sides of its daylight-saving change.
///
/// What holds it:
///  the field writes the zone the moment is in,
///  so the second before the change carries `-05:00` and the second it begins carries `-04:00`,
///  with the local hour each one is.
#[test]
fn the_stamp_of_a_moment_in_a_zone_west_of_utc_carries_that_zone_s_offset_across_its_change() {
    the_stamp_under(
        A_ZONE_FIVE_HOURS_BEHIND_WITH_SUMMER_TIME,
        "the_stamp_of_a_moment_in_a_zone_west_of_utc_carries_that_zone_s_offset_across_its_change",
        THE_OFFSETS_OF_THE_WESTERN_ZONE,
        &[
            (THE_SECOND_BEFORE_SUMMER_TIME, "2026-03-08T01:59:59-05:00"),
            (THE_SECOND_SUMMER_TIME_BEGINS, "2026-03-08T03:00:00-04:00"),
        ],
    );
}

/// The stamp of a moment in a zone east of UTC is that zone's own offset,
/// which no daylight-saving change moves.
///
/// What holds it:
///  a stamp that was `+00:00` everywhere,
///  or one whose sign was flipped,
///  fails here.
#[test]
fn the_stamp_of_a_moment_in_a_zone_east_of_utc_carries_that_zone_s_offset() {
    the_stamp_under(
        A_ZONE_NINE_HOURS_AHEAD,
        "the_stamp_of_a_moment_in_a_zone_east_of_utc_carries_that_zone_s_offset",
        THE_OFFSETS_OF_THE_EASTERN_ZONE,
        &[(THE_SECOND_BEFORE_SUMMER_TIME, "2026-03-08T15:59:59+09:00")],
    );
}

/// This command's moment is one the grammar reads,
/// at its own width.
#[test]
fn the_moment_this_process_writes_is_one_the_grammar_reads() {
    let now: String = now_with_offset();
    assert_eq!(
        now.len(),
        STAMP_WITH_OFFSET_BYTES,
        "the stamp is its own fixed width: {now}"
    );
    assert!(
        is_seconds_with_offset(now.as_str()),
        "{now} is an ISO 8601 second with an offset"
    );
}

#[test]
fn a_stamp_without_an_offset_a_fraction_or_another_shape_is_refused() {
    assert!(is_seconds_with_offset("2026-11-22T18:40:12-05:00"));
    assert!(is_seconds_with_offset("2026-11-22T23:40:12+00:00"));
    for refused in [
        "2026-11-22T18:40:12",
        "2026-11-22T18:40:12.123-05:00",
        "2026-11-22T18:40:12Z",
        "2026-11-22 18:40:12-05:00",
        "2026-11-22T18:40:12-0500",
        "2026-13-22T18:40:12-05:00",
        "2026-11-22T18:40-05:00",
        "",
    ] {
        assert!(
            !is_seconds_with_offset(refused),
            "`{refused}` is not this field's shape"
        );
    }
}
