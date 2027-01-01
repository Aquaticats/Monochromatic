//! Speed test of the row-templates crate.
//!
//! What:
//! it times filling a screen of track rows through the parsed-template cache against parsing the template for every row.
//! Why:
//! the parsed-template cache exists so a screen of rows parses its template once;
//! losing that would make every row pay for the parse again.

/// Import the template evaluator,
/// field list and default template.
use crate::template_eval::{
    evaluate_parsed_template,
    evaluate_template,
};
use crate::template_model::{
    DEFAULT_TRACK_TEMPLATE,
    TemplateResult,
    TrackFields,
    track_template_fields,
};
/// Import the parser for the control that parses every row.
use crate::template_parse::parse_template;
/// Import the turns comparison helper and its bounds.
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
/// Import the judged verdict and its bounds figure.
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
    Verdict,
};
/// Import the wall clock and black-box helper for the timed turns.
use std::hint::black_box;
use std::time::{
    Duration,
    Instant,
};

/// Number of rows filled in one turn.
/// Why:
/// a full long list is more work than one screen,
/// long enough that a clock reading is steady on a shared computer.
const ROWS_PER_TURN: usize = 200;

/// Number of turns each arm takes after warm-up.
/// Why:
/// enough turns for the comparison to drop one disturbed turn and judge the rest.
const COUNTED_ROUNDS: usize = 9;

/// Warm-up turns before counting.
/// Why:
/// the first turns fault in the parsed-template cache and allocator.
const WARM_UP_ROUNDS: usize = 1;

/// How many times slower than the control the subject may be.
/// Why:
/// the cached path is faster than parsing every row;
/// a quarter is ample noise room while still catching a lost cache.
const SLOWEST_ALLOWED_RATIO: f64 = 1.25;

/// How much the two control arms may differ.
/// Why:
/// the control runs the same program twice;
/// up to double is a usable run on a shared computer.
const MOST_CONTROL_SPREAD: f64 = 2.0;

/// The two programs timed in turns.
struct RowFillPrograms {
    /// Template text filled for every row.
    template: String,
    /// Fields of the rows in one screen.
    tracks: Vec<TrackFields>,
    /// Field list the template may read.
    fields: Vec<crate::template_model::TemplateField>,
}

/// Build a row with stable path and measure for the timed fill.
fn row_at(index: usize) -> TrackFields {
    return TrackFields {
        title: format!("Song {index}"),
        file: format!("Song {index}"),
        ext: String::from("flac"),
        folder: String::from("Album"),
        path: format!("Album/Song {index}.flac"),
        len: Some(275.0 + index as f64),
        peak: Some(String::from("\u{2212}1.2 dBTP")),
    };
}

/// Time one side's row fill.
impl TimeASide for RowFillPrograms {
    /// Runs the cached evaluator for the subject and parse-every-row for the control.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What: `started` is the clock reading before the work.
        // Why: the turn's duration is the difference.
        let started: Instant = Instant::now();
        // What: `total` keeps the shown lines observed so the loop cannot be optimized away.
        // Why: each line length contributes to the observed total.
        let mut total: usize = 0;
        if side == Side::Subject {
            for track in &self.tracks {
                let line: String = match evaluate_template(&self.template, track, &self.fields) {
                    TemplateResult::Shown(text) => text,
                    TemplateResult::Refused(_) => String::new(),
                };
                total += line.len();
            }
        } else {
            for track in &self.tracks {
                let parsed = parse_template(&self.template);
                let line: String = match evaluate_parsed_template(&parsed, track, &self.fields) {
                    TemplateResult::Shown(text) => text,
                    TemplateResult::Refused(_) => String::new(),
                };
                total += line.len();
            }
        }
        black_box(total);
        return started.elapsed();
    }
}

/// The cached row fill is no slower than parsing the template for every row.
/// Why:
/// the parsed-template cache is what keeps a screen of rows linear and cheap.
#[test]
fn filling_a_screen_of_rows_is_not_slower_than_parsing_each_row() {
    let mut programs = RowFillPrograms {
        template: DEFAULT_TRACK_TEMPLATE.to_string(),
        tracks: (0..ROWS_PER_TURN).map(row_at).collect(),
        fields: track_template_fields(),
    };
    let judged = compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS * 2,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: SLOWEST_ALLOWED_RATIO,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    );
    println!("{}", judged.line("filling a screen of rows"));
    assert_eq!(
        judged.verdict,
        Verdict::Within,
        "{}",
        judged.line("filling a screen of rows")
    );
}
