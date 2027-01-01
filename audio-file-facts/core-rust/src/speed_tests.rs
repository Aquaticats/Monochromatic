//! Speed test over an invented FLAC file with a thousand tags,
//! compared in turns with reading alone.

/// Import the public API under test.
use super::*;
/// Import the FLAC builder for the thousand-tag file.
use crate::invented_file_builders::flac_file;
/// Import the comparison and its rounds.
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
/// Import what the subject is held to.
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};
/// Import the compiler hint that keeps an answer alive.
use std::hint::black_box;
/// Import the cursor that holds the invented file.
use std::io::Cursor;
/// Import the time span.
use std::time::Duration;
/// Import the clock.
use std::time::Instant;

/// How many tags the speed fixture holds.
const THOUSAND_TAGS: usize = 1000;
/// Highest ratio of full row building over reading alone that the test accepts.
const MOST_TIMES_OF_READING: f64 = 20.0;
/// How far the two control arms may differ before the run says nothing.
const MOST_CONTROL_SPREAD: f64 = 2.0;
/// Warm-up rounds thrown away.
const WARM_UP_ROUNDS: usize = 1;
/// Least counted rounds.
const ROUNDS_AT_LEAST: usize = 3;
/// Most counted rounds.
const ROUNDS_AT_MOST: usize = 6;

/// Builds one FLAC file carrying a thousand plain Vorbis comments.
fn thousand_tag_file() -> Vec<u8> {
    let mut comments: Vec<String> = Vec::new();
    let mut index = 0;
    while index < THOUSAND_TAGS {
        comments.push(format!("TAG{index:04}=Value {index}"));
        index += 1;
    }
    return flac_file(&comments, false);
}

/// A known-by-the-app value set with a size and views.
fn app_for_speed() -> KnownByTheApp {
    return KnownByTheApp {
        size_bytes: Some(200_000),
        modified: None,
        created: None,
        duration_secs: Some(2.0),
        true_peak: "Not measured yet".to_string(),
        playback_level: "Not measured yet".to_string(),
    };
}

/// The two arms:
/// full facts and rows against reading the facts alone.
struct TagArms {
    /// The invented file bytes.
    file: Vec<u8>,
    /// The app-known values.
    app: KnownByTheApp,
}

/// Timing each arm of the thousand-tag comparison.
impl TimeASide for TagArms {
    /// Times the subject's full row building or the control's facts read.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let started = Instant::now();
        let source = Box::new(Cursor::new(self.file.clone()));
        let facts = read_facts(source, Some("flac")).expect("the thousand-tag file reads");
        if side == Side::Subject {
            let groups = ordered_groups(Some(&facts), &self.app);
            let rows: usize = groups
                .iter()
                .map(|group| {
                    return group.rows.len();
                })
                .sum();
            black_box(rows);
        } else {
            black_box(&facts);
        }
        return started.elapsed();
    }
}

/// The thousand tags all become Other tag rows and add no more than a bounded time over reading.
#[test]
fn a_thousand_tags_read_and_ordered_within_a_bounded_ratio() {
    let file = thousand_tag_file();
    let facts = read_facts(Box::new(Cursor::new(file.clone())), Some("flac")).expect("reads");
    assert_eq!(facts.prepared.other.len(), THOUSAND_TAGS);
    let app = app_for_speed();
    let groups = ordered_groups(Some(&facts), &app);
    let other = groups
        .iter()
        .find(|group| {
            return group.heading == "Other tags";
        })
        .expect("Other tags group");
    assert_eq!(other.rows.len(), THOUSAND_TAGS);
    let mut arms = TagArms {
        file,
        app,
    };
    compare_two_programs(
        &mut arms,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: ROUNDS_AT_LEAST,
            at_most: ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_OF_READING,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    )
    .expect_within("speed: thousand tags with rows against reading alone");
}
