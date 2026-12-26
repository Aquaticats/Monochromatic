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
    });
    monitor.take(Moment {
        new_lines: Vec::new(),
        readings: vec![free(3_000.0), None, up_to(60.0, 120.0)],
        missing: None,
        skipped: 0,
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
