//! What:
//!     Answers what the window asks for each second:
//!     outlines,
//!     values and what lies under the pointer.
//! Why:
//!     The window asks only for graphs that are on the screen,
//!     so a page of a hundred graphs costs as much as the ones a person sees.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const answerForDrawing = ({ readings, shared }: Args): void => ...;
//! ```

/// The part of the window that asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Readings } from './generated/app.ts';
/// ```
use crate::generated::{
    Limit,
    Readings,
};
/// The state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Shared } from './window_state.ts';
/// ```
use crate::window_state::Shared;
/// Slint's own text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedString = string;
/// ```
use slint::SharedString;
/// What:
///     `Rc` lets several owners share one value on one thread.
/// Why:
///     Each function given to the window owns what it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are always shared.
/// ```
use std::rc::Rc;

/// What:
///     A line's position as Rust counts.
///     A negative number becomes one that no line has.
fn position(line: i32) -> usize {
    return usize::try_from(line).unwrap_or(usize::MAX);
}

/// The outlines of a line and of the band below it,
/// both empty when there is nothing to draw.
fn outlines(
    state: &Shared,
    graph: i32,
    line: i32,
    width: f32,
    height: f32,
) -> (SharedString, SharedString) {
    if let Some(drawing) = state.borrow_mut().monitor.drawing(graph, width, height)
        && let Some(drawn) = drawing.lines.get(position(line))
    {
        return (
            SharedString::from(&drawn.line),
            SharedString::from(&drawn.band),
        );
    }
    return (SharedString::default(), SharedString::default());
}

/// Answers what the window asks for each second.
pub fn answer_for_drawing(
    readings: &Readings,
    shared: &Shared,
) {
    // `Rc::clone` makes one more owner of the same state; `move` gives it to the function.
    let state: Shared = Rc::clone(shared);
    readings.on_line_outline(move |graph, line, width, height, _second| {
        return outlines(&state, graph, line, width, height).0;
    });
    let state_of_bands: Shared = Rc::clone(shared);
    readings.on_band_outline(move |graph, line, width, height, _second| {
        return outlines(&state_of_bands, graph, line, width, height).1;
    });
    let state_of_limits: Shared = Rc::clone(shared);
    readings.on_limit_line(move |graph, width, height, _second| {
        let (turned, down): (f32, f32) = state_of_limits
            .borrow_mut()
            .monitor
            .limit_line(graph, width, height);
        return Limit {
            turned,
            down,
        };
    });
    let state_of_samples: Shared = Rc::clone(shared);
    readings.on_sample_outline(move |graph, line, width, down, _version| {
        return state_of_samples
            .borrow()
            .monitor
            .sample_outline(graph, position(line), width, down)
            .into();
    });
    let state_of_scales: Shared = Rc::clone(shared);
    readings.on_scale_text(move |graph, share, width, height, _second| {
        return state_of_scales
            .borrow_mut()
            .monitor
            .scale_text(graph, share, width, height)
            .into();
    });
    let state_of_rooms: Shared = Rc::clone(shared);
    readings.on_room_for_the_scale(move |graph, _second| {
        return state_of_rooms
            .borrow()
            .monitor
            .room_for_the_scale(graph)
            .into();
    });
    let state_of_texts: Shared = Rc::clone(shared);
    readings.on_newest_text(move |graph, line, _second| {
        return state_of_texts
            .borrow()
            .monitor
            .newest_text(graph, position(line))
            .into();
    });
    let state_of_sums: Shared = Rc::clone(shared);
    readings.on_newest_sum_text(move |graph, _second| {
        return state_of_sums.borrow().monitor.newest_sum_text(graph).into();
    });
    let state_of_numbers: Shared = Rc::clone(shared);
    readings.on_newest_number(move |graph, line, _second| {
        return state_of_numbers
            .borrow()
            .monitor
            .newest_number(graph, position(line))
            .into();
    });
    let state_of_units: Shared = Rc::clone(shared);
    readings.on_newest_unit(move |graph, _second| {
        return state_of_units.borrow().monitor.newest_unit(graph).into();
    });
    let state_of_highest: Shared = Rc::clone(shared);
    readings.on_highest_line(move |graph, _second| {
        // A graph never has two billion lines, so the number always fits.
        return state_of_highest.borrow().monitor.highest_line(graph) as i32;
    });
    let state_of_spans: Shared = Rc::clone(shared);
    readings.on_span_text(move |graph, _second| {
        return state_of_spans.borrow().monitor.span_text(graph).into();
    });
}

/// Answers what the window asks about the place under the pointer.
pub fn answer_for_the_pointer(
    readings: &Readings,
    shared: &Shared,
) {
    let state_of_the_past: Shared = Rc::clone(shared);
    readings.on_has_readings_under(move |graph, share, _second| {
        return state_of_the_past
            .borrow()
            .monitor
            .has_readings_under(graph, share);
    });
    let state_of_moments: Shared = Rc::clone(shared);
    readings.on_seconds_under(move |graph, share| {
        return state_of_moments
            .borrow()
            .monitor
            .seconds_under(graph, share);
    });
    let state_of_marks: Shared = Rc::clone(shared);
    readings.on_share_at(move |graph, seconds_ago, _second| {
        return state_of_marks.borrow().monitor.share_at(graph, seconds_ago);
    });
    let state: Shared = Rc::clone(shared);
    readings.on_age_text_under(move |graph, share, _second| {
        return state.borrow().monitor.age_text_under(graph, share).into();
    });
    let state_of_texts: Shared = Rc::clone(shared);
    readings.on_text_under(move |graph, line, share, _second| {
        return state_of_texts
            .borrow()
            .monitor
            .text_under(graph, position(line), share)
            .into();
    });
    let state_of_sums: Shared = Rc::clone(shared);
    readings.on_sum_text_under(move |graph, share, _second| {
        return state_of_sums
            .borrow()
            .monitor
            .sum_text_under(graph, share)
            .into();
    });
    let state_of_places: Shared = Rc::clone(shared);
    readings.on_down_under(move |graph, line, share, width, height, _second| {
        return state_of_places.borrow_mut().monitor.down_under(
            graph,
            position(line),
            share,
            width,
            height,
        );
    });
    let state_of_pointing: Shared = Rc::clone(shared);
    readings.on_line_under(move |graph, share, at, width, height, _second| {
        let line: Option<usize> = state_of_pointing
            .borrow_mut()
            .monitor
            .line_under(graph, share, at, width, height);
        return match line {
            // A graph never has two billion lines, so the number always fits.
            Some(found) => found as i32,
            None => -1,
        };
    });
    let state_of_abouts: Shared = Rc::clone(shared);
    readings.on_about(move |graph, _second| {
        return state_of_abouts.borrow().monitor.about(graph).into();
    });
}
