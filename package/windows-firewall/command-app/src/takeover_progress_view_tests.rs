//! Controls for turning progress frames into in-place or plain lines.

/// What:
///     `wfwc_rule_core::screen::{ RenderOptions, Screen, SetupStep }` are how a screen renders,
///     the screen value and one setup step.
/// Why:
///     The controls render the progress screens with plain options and pass setup steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RenderOptions, Screen, SetupStep } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    RenderOptions,
    Screen,
    SetupStep,
};
/// What:
///     `wfwc_rule_core::{ TakeoverProgressLine, screen }` are one progress line and the screen
///     module that builds the starting screen.
/// Why:
///     The controls feed progress lines and compare in-place output with the shared starting screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverProgressLine, screen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    TakeoverProgressLine,
    screen,
};

/// What:
///     `crate::takeover_progress_view::{ ShownProgress, TakeoverProgressView }` are one shown
///     progress step and the view that turns progress frames into lines.
/// Why:
///     These controls cover in-place terminal updates and plain non-terminal lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ShownProgress, TakeoverProgressView } from './takeover_progress_view.ts';
/// ```
use crate::takeover_progress_view::{
    ShownProgress,
    TakeoverProgressView,
};

fn line(
    what: &str,
    count: usize,
    of: usize,
) -> TakeoverProgressLine {
    return TakeoverProgressLine {
        what: what.to_string(),
        count,
        of,
    };
}

fn shown_text(shown: ShownProgress) -> (bool, String) {
    return match shown {
        ShownProgress::InPlace(screen) => (true, rendered(&screen)),
        ShownProgress::Plain(screen) => (false, rendered(&screen)),
    };
}

fn rendered(screen: &Screen) -> String {
    return screen.render(RenderOptions::plain(90));
}

#[test]
fn terminal_updates_every_progress_line_in_place() {
    let mut view: TakeoverProgressView = TakeoverProgressView::new(true);
    let (in_place, start) = shown_text(view.start());
    assert!(in_place);
    assert_eq!(start, rendered(&screen::takeover_starting_screen()));
    let first: (bool, String) =
        shown_text(view.line(line("adding", 0, 1906)).expect("first rule line"));
    assert!(first.0);
    assert!(
        first
            .1
            .contains("Step 4 of 8: Moving your rules: 0 of 1906"),
        "{}",
        first.1
    );
    let many: (bool, String) =
        shown_text(view.line(line("added", 1, 1906)).expect("every rule line"));
    assert!(many.0);
    assert!(
        many.1.contains("Step 4 of 8: Moving your rules: 1 of 1906"),
        "{}",
        many.1
    );
    let twelve_hundred: (bool, String) =
        shown_text(view.line(line("added", 1200, 1906)).expect("rule line"));
    assert!(
        twelve_hundred
            .1
            .contains("Step 4 of 8: Moving your rules: 1200 of 1906")
    );
    assert!(view.line(line("unknown_word", 1, 1)).is_none());
    let heartbeat: (bool, String) = shown_text(view.heartbeat().expect("a heartbeat"));
    assert!(heartbeat.0);
    assert!(
        heartbeat
            .1
            .contains("Step 4 of 8: Moving your rules: 1200 of 1906 (still working)"),
        "{}",
        heartbeat.1
    );
}

#[test]
fn plain_mode_prints_milestones_phases_and_steps_only() {
    let mut view: TakeoverProgressView = TakeoverProgressView::new(false);
    let (in_place, start) = shown_text(view.start());
    assert!(!in_place);
    assert!(start.contains("Taking the older version's place"));
    assert!(view.heartbeat().is_none());
    let zero: (bool, String) =
        shown_text(view.line(line("adding", 0, 1906)).expect("zero rule count"));
    assert!(!zero.0);
    assert!(zero.1.contains("Step 4 of 8: Moving your rules: 0 of 1906"));
    assert!(view.line(line("added", 1, 1906)).is_none());
    assert!(view.line(line("added", 400, 1906)).is_none());
    assert!(view.line(line("added", 100, 1906)).is_none());
    let five_hundred: (bool, String) = shown_text(
        view.line(line("added", 500, 1906))
            .expect("five hundredth rule"),
    );
    assert!(
        five_hundred
            .1
            .contains("Step 4 of 8: Moving your rules: 500 of 1906")
    );
    assert!(view.line(line("added", 1000, 1906)).is_some());
    assert!(view.line(line("added", 1200, 1906)).is_none());
    let total: String = shown_text(
        view.line(line("added", 1906, 1906))
            .expect("total rule count"),
    )
    .1;
    assert!(total.contains("Step 4 of 8: Moving your rules: 1906 of 1906"));
    let phase: String = shown_text(view.line(line("prepared", 1, 8)).expect("phase line")).1;
    assert!(phase.contains("Step 1 of 8: Getting ready to take over"));
    let step: (bool, String) = shown_text(view.setup_step(&SetupStep::SwitchOnRecording, 2, 4));
    assert!(!step.0);
    assert!(step.1.contains("Setting up: 2 of 4:"));
    assert_eq!(view.last_line().map(|line| return line.count), Some(1));
}

/// A put-back view names putting the older version back from its first line and heartbeat.
#[test]
fn put_back_view_starts_and_waits_with_its_own_words() {
    let mut view: TakeoverProgressView = TakeoverProgressView::for_put_back(true);
    let (in_place, start) = shown_text(view.start());
    assert!(in_place);
    assert_eq!(
        start,
        rendered(&screen::takeover_put_back_starting_screen())
    );
    let heartbeat: (bool, String) = shown_text(view.heartbeat().expect("a put-back heartbeat"));
    assert!(heartbeat.0);
    assert!(
        heartbeat
            .1
            .contains("Still putting the older version back ..."),
        "{}",
        heartbeat.1
    );
    let old_rules: String = shown_text(view.line(line("added", 0, 153)).expect("old rules")).1;
    assert!(
        old_rules.contains("Step 1 of 1: Putting your old rules back: 0 of 153"),
        "{old_rules}"
    );
    let plain: TakeoverProgressView = TakeoverProgressView::for_put_back(false);
    let (plain_in_place, plain_start) = shown_text(plain.start());
    assert!(!plain_in_place);
    assert!(plain_start.contains("Putting the older version back ..."));
}

/// A setup view says setup is running when quiet,
/// never that it is taking over.
#[test]
fn setup_view_heartbeat_names_setup() {
    let mut view: TakeoverProgressView = TakeoverProgressView::for_setup(true);
    let (in_place, text): (bool, String) = shown_text(view.heartbeat().expect("a setup heartbeat"));
    assert!(in_place);
    assert!(text.contains("Still setting up wfwc ..."), "{text}");
    assert!(!text.contains("older version"), "{text}");
}
