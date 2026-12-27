//! What:
//!     The controls of `monitor.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Monitor', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './monitor.ts';
/// ```
use super::*;
/// Lines and readings for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { change, free, line, space, upTo } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    change,
    free,
    line,
    space,
    up_to,
};
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// The first graph gets this name.
const CLOCKS: i32 = 0;

/// The second graph gets this one.
const SPACE: i32 = 1;

/// A state after two seconds with two clocks and one pool.
fn after_two_seconds() -> Monitor {
    let mut monitor: Monitor = Monitor::default();
    monitor.take(Moment {
        new_lines: vec![
            line("clock", "Core", Unit::Megahertz, 1),
            line("clock", "Memory", Unit::Megahertz, 1),
            space("tank"),
        ],
        readings: vec![free(1_500.0), free(400.0), up_to(30.0, 120.0)],
        missing: None,
        skipped: 0,
        is_the_last_once_more: false,
    });
    monitor.take(Moment {
        new_lines: Vec::new(),
        readings: vec![free(3_000.0), None, up_to(60.0, 120.0)],
        missing: None,
        skipped: 0,
        is_the_last_once_more: false,
    });
    return monitor;
}

/// A drawing is made once a second for each size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a drawing is kept until its size or its readings change', () => ...);
/// ```
#[test]
fn a_drawing_is_kept_until_its_size_or_its_readings_change() {
    let mut monitor: Monitor = after_two_seconds();
    let first: Drawing = monitor
        .drawing(CLOCKS, 100.0, 50.0)
        .expect("a graph")
        .clone();
    assert_eq!(monitor.drawing(CLOCKS, 100.0, 50.0), Some(&first));
    assert_ne!(monitor.drawing(CLOCKS, 200.0, 50.0), Some(&first));
    assert!(monitor.drawing(9, 100.0, 50.0).is_none());
    monitor.take(Moment {
        new_lines: Vec::new(),
        readings: vec![free(9_500.0), free(1.0), up_to(60.0, 120.0)],
        missing: None,
        skipped: 0,
        is_the_last_once_more: false,
    });
    assert_eq!(
        monitor
            .drawing(CLOCKS, 100.0, 50.0)
            .map(|drawing| return drawing.top),
        Some(10_000.0)
    );
}

/// The end of a scale follows the readings,
/// and one that is missing changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pool that grows changes the scale', () => ...);
/// ```
#[test]
fn a_pool_that_grows_changes_the_scale() {
    let mut monitor: Monitor = after_two_seconds();
    monitor.take(Moment {
        new_lines: Vec::new(),
        readings: vec![None, None, up_to(60.0, 240.0)],
        missing: None,
        skipped: 0,
        is_the_last_once_more: false,
    });
    assert_eq!(monitor.newest_text(SPACE, 0), "25%");
    monitor.take(Moment::default());
    assert_eq!(monitor.newest_text(SPACE, 0), "–");
    assert_eq!(monitor.scale_text(SPACE, 1.0, 100.0, 50.0), "100%");
}

/// A night the computer slept is a gap as long as the night.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('time without readings moves the past away', () => ...);
/// ```
#[test]
fn time_without_readings_moves_the_past_away() {
    let mut monitor: Monitor = after_two_seconds();
    monitor.take(Moment {
        new_lines: Vec::new(),
        readings: vec![free(100.0), None, None],
        missing: None,
        skipped: 9,
        is_the_last_once_more: false,
    });
    let ten_seconds_ago: f32 = 1.0 - 10.0 / 300.0;
    assert_eq!(monitor.text_under(CLOCKS, 0, ten_seconds_ago), "3.00 GHz");
}

/// What a person changes on the page is shown at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a change of the page is shown at once', () => ...);
/// ```
#[test]
fn a_change_of_the_page_is_shown_at_once() {
    let mut monitor: Monitor = after_two_seconds();
    monitor.drawing(SPACE, 100.0, 50.0);
    change(monitor.page_mut(), |arrangement| {
        arrangement.graphs[1].span = Some(7_200);
        arrangement.graphs[0].lines.truncate(1);
    });
    monitor.follow_the_page();
    assert_eq!(monitor.span(SPACE), 7_200);
    assert_eq!(monitor.span(CLOCKS), monitor.common_span());
    assert_eq!(
        monitor
            .shown(CLOCKS)
            .map(|shown| return shown.title.clone()),
        Some("Title of clock: Core".to_string())
    );
    // Two hours of readings are kept from now on.
    for _ in 0..7_300 {
        monitor.take(Moment {
            new_lines: Vec::new(),
            readings: vec![free(1.0), None, up_to(12.0, 120.0)],
            missing: None,
            skipped: 0,
            is_the_last_once_more: false,
        });
    }
    assert_eq!(monitor.text_under(SPACE, 0, 0.0), "10%");
    assert!(monitor.has_readings_under(SPACE, 0.0));
}

/// The settings can be handed to another run of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('settings come back as they were', () => ...);
/// ```
#[test]
fn settings_come_back_as_they_were() {
    let mut monitor: Monitor = after_two_seconds();
    assert_eq!(monitor.settings(), Settings::default());
    assert_eq!(monitor.steps(), 0);
    monitor.set_common_span(60);
    monitor.set_common_span(60);
    monitor.show_space_in_percent(false);
    monitor.show_space_in_percent(false);
    monitor.page_mut().start_over();
    monitor.follow_the_page();
    assert_eq!(monitor.steps(), 2);
    change(monitor.page_mut(), |arrangement| {
        arrangement.graphs[1].width = 7;
    });
    monitor.follow_the_page();
    assert_eq!(monitor.steps(), 3);
    let settings: Settings = monitor.settings();
    assert_eq!((settings.span, settings.is_space_in_percent), (60, false));

    let mut next: Monitor = after_two_seconds();
    next.use_settings(settings.clone());
    assert_eq!(next.settings(), settings);
    assert_eq!(next.steps(), 0);
    assert_eq!(next.span(SPACE), 60);
    assert!(!next.is_space_in_percent());
}

/// A frozen view stands still while reading goes on behind it,
/// and a live one shows what was read in the meantime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a frozen view stands still and misses nothing', () => ...);
/// ```
#[test]
fn a_frozen_view_stands_still_and_misses_nothing() {
    let mut monitor: Monitor = after_two_seconds();
    let before: Drawing = monitor
        .drawing(CLOCKS, 100.0, 50.0)
        .expect("a graph")
        .clone();
    monitor.freeze(true);
    // Freezing twice must not throw away what was read in between.
    monitor.freeze(true);
    let redraws: u32 = monitor.redraws();
    for second in 0..3 {
        let mut new_lines: Vec<Line> = Vec::new();
        if second == 0 {
            new_lines.push(line("late", "Sensor", Unit::Celsius, 9));
        }
        monitor.take(Moment {
            new_lines,
            readings: vec![free(9_500.0), free(1.0), up_to(90.0, 120.0), free(40.0)],
            missing: None,
            skipped: 0,
            is_the_last_once_more: false,
        });
    }
    assert!(monitor.is_frozen());
    assert_eq!(monitor.drawing(CLOCKS, 100.0, 50.0), Some(&before));
    assert_eq!(monitor.newest_text(CLOCKS, 0), "3.00 GHz");
    assert_eq!(monitor.newest_text(SPACE, 0), "50%");
    assert_eq!(monitor.page().places().len(), 2);
    assert_eq!(monitor.redraws(), redraws);
    // A person can go on arranging it.
    change(monitor.page_mut(), |arrangement| {
        arrangement.graphs[0].span = Some(7_200);
    });
    monitor.follow_the_page();
    assert_ne!(monitor.redraws(), redraws);
    monitor.freeze(false);
    assert!(!monitor.is_frozen());
    assert_eq!(monitor.newest_text(CLOCKS, 0), "9.50 GHz");
    assert_eq!(monitor.newest_text(SPACE, 0), "75%");
    assert_eq!(monitor.page().places().len(), 3);
    // Three seconds ago is what was the newest reading when the view was frozen.
    assert_eq!(
        monitor.text_under(CLOCKS, 0, monitor.share_at(CLOCKS, 3)),
        "3.00 GHz"
    );
}

/// One moment is at another place in a graph that shows another length of time,
/// and nowhere in one that does not reach it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('graphs mark the same moment and not the same place', () => ...);
/// ```
#[test]
fn graphs_mark_the_same_moment_and_not_the_same_place() {
    let mut monitor: Monitor = after_two_seconds();
    for _ in 0..400 {
        monitor.take(Moment {
            new_lines: Vec::new(),
            readings: vec![free(100.0), free(100.0), up_to(60.0, 120.0)],
            missing: None,
            skipped: 0,
            is_the_last_once_more: false,
        });
    }
    change(monitor.page_mut(), |arrangement| {
        arrangement.graphs[1].span = Some(3_600);
    });
    monitor.follow_the_page();
    // The middle of five minutes is two and a half minutes ago.
    let ago: i32 = monitor.seconds_under(CLOCKS, 0.5);
    assert_eq!(ago, 150);
    assert_eq!(monitor.share_at(CLOCKS, ago), 0.5);
    assert_eq!(monitor.share_at(SPACE, ago), 1.0 - 150.0 / 3_600.0);
    // The middle of an hour is further back than five minutes and than the program has run.
    let long_ago: i32 = monitor.seconds_under(SPACE, 0.5);
    assert_eq!(monitor.share_at(CLOCKS, long_ago), -1.0);
    assert_eq!(monitor.share_at(SPACE, long_ago), -1.0);
}

/// The line stands where the limit is,
/// also when a reading above it makes the scale longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the limit line stays at the limit', () => ...);
/// ```
#[test]
fn the_limit_line_stays_at_the_limit() {
    let mut monitor: Monitor = Monitor::default();
    let read = |state: &mut Monitor, value: f64| {
        state.take(Moment {
            new_lines: Vec::new(),
            readings: vec![up_to(value, 95.0)],
            missing: None,
            skipped: 0,
            is_the_last_once_more: false,
        });
    };
    monitor.take(Moment {
        new_lines: vec![line("chip", "Tctl", Unit::Celsius, 1)],
        readings: vec![up_to(60.0, 95.0)],
        missing: None,
        skipped: 0,
        is_the_last_once_more: false,
    });
    assert_eq!(monitor.limit_line(0, 100.0, 101.0), (0.0, 0.0));
    read(&mut monitor, 95.0);
    assert_eq!(monitor.limit_line(0, 100.0, 101.0), (1.0, 0.0));
    // The scale ends at 100 now, and the limit is five hundredths below its top.
    read(&mut monitor, 97.0);
    let (turned, down): (f32, f32) = monitor.limit_line(0, 100.0, 101.0);
    assert!((down - 5.0).abs() < 1e-3, "{down}");
    assert_eq!(turned, 1.0);
    // A graph that is not there has nothing to show.
    assert_eq!(monitor.limit_line(9, 100.0, 101.0), (0.0, 0.0));
}
