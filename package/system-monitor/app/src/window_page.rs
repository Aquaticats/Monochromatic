//! What:
//!     Tells the window what became of the page:
//!     the graphs,
//!     the selection,
//!     what is being dragged,
//!     and what the menu can do.
//! Why:
//!     The page knows nothing of the window,
//!     and the window only draws what it is told.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const showPage = ({ app, shared }: Args): void => ...;
//! ```

/// The number of steps a page is divided into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WHOLE_PAGE } from './arrangement.ts';
/// ```
use crate::arrangement::WHOLE_PAGE;
/// What the pointer is in the middle of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Doing } from './doing.ts';
/// ```
use crate::doing::Doing;
/// What:
///     The part of the window for arranging.
///     Two of its types have the same name as types of the page,
///     so they are called something else here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, Arranging, type Choices as WindowChoices, Doing as WindowDoing, type HiddenGraph, type Place } from './generated/app.ts';
/// ```
use crate::generated::{
    App,
    Arranging,
    Choices as WindowChoices,
    Doing as WindowDoing,
    HiddenGraph,
    Place,
};
/// The graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Page } from './page.ts';
/// ```
use crate::page::Page;
/// A rectangle of the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Area, type Placed } from './placing.ts';
/// ```
use crate::placing::{
    Area,
    Placed,
};
/// Names as they stand in the settings file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { namesForTheFile } from './settings_text.ts';
/// ```
use crate::settings_text::names_for_the_file;
/// Seconds as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spanText } from './time_span.ts';
/// ```
use crate::time_span::span_text;
/// What can be done with the selected graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Choices } from './what_the_menu_does.ts';
/// ```
use crate::what_the_menu_does::Choices;
/// The state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Shared } from './window_state.ts';
/// ```
use crate::window_state::Shared;
/// What:
///     `ComponentHandle` is the trait with the methods of every window,
///     `ModelRc` a list the window follows,
///     and `VecModel` such a list with its rows in a `Vec`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ArrayModel } from 'slint';
/// ```
use slint::{
    ComponentHandle,
    ModelRc,
    VecModel,
};

/// A rectangle of the page as the window takes it.
fn place_of(area: Area) -> Place {
    return Place {
        x: area.x,
        y: area.y,
        width: area.width,
        height: area.height,
    };
}

/// What:
///     The choices as the window takes them.
///     It has no `None`,
///     so each missing value has a number of its own.
fn choices_of(page: &Page) -> WindowChoices {
    let choices: Choices = page.choices();
    return WindowChoices {
        // A page never has two billion graphs, so the numbers always fit.
        count: choices.count as i32,
        spare: choices.spare as i32,
        why_not_merge: choices.why_not_merge.unwrap_or_default().into(),
        pieces: choices.pieces as i32,
        why_not_stack: choices.why_not_stack.unwrap_or_default().into(),
        is_stacked: choices.is_stacked,
        why_no_total: choices.why_no_total.unwrap_or_default().into(),
        is_total: choices.is_total,
        width: i32::from(choices.width),
        height: i32::from(choices.height),
        span: match choices.span {
            Some(seconds) => seconds as i32,
            None if choices.has_common_span => 0,
            None => -1,
        },
        span_text: choices.span.map_or_else(String::new, span_text).into(),
        names: names_for_the_file(&page.names_of_selected()).into(),
        can_undo: page.can_undo(),
        can_redo: page.can_redo(),
        can_reset: !page.is_as_at_first(),
    };
}

/// What:
///     What letting go of the button would do,
///     in words.
fn drag_text(page: &Page) -> String {
    let count: usize = page.selected().len();
    return match page.doing() {
        Doing::Moving {
            ..
        } if count > 1 => format!("Move {count} graphs"),
        Doing::Resizing {
            size,
            ..
        } => {
            let text: String = format!("{}/{WHOLE_PAGE} × {}/{WHOLE_PAGE}", size.0, size.1);
            if count > 1 {
                format!("{text}, {count} graphs")
            } else {
                text
            }
        }
        _ => String::new(),
    };
}

/// What:
///     How many twelfths of the page all rows together are high.
fn height_of(places: &[Placed]) -> i32 {
    return match places.last() {
        // Twelfths of a page are far below two billion.
        Some(last) => (last.top + last.height).cast_signed(),
        None => 0,
    };
}

/// What:
///     Tells the window everything about the page that may have changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const showPage = ({ app, shared }: Args): void => ...;
/// ```
pub fn show_page(
    app: &App,
    shared: &Shared,
) {
    shared.borrow_mut().show_graphs();
    let state = shared.borrow();
    let page: &Page = state.monitor.page();
    let arranging: Arranging = app.global::<Arranging>();
    // `wrapping_add` starts over after two billion changes instead of stopping the program.
    arranging.set_version(arranging.get_version().wrapping_add(1));
    arranging.set_rows_height(height_of(page.places()));
    arranging.set_is_selecting(page.is_selecting());
    arranging.set_current(page.current().unwrap_or(-1));
    let mut current: Area = Area::default();
    let mut is_current_selected: bool = false;
    if let Some(id) = page.current() {
        current = page.area_of(id).unwrap_or_default();
        is_current_selected = page.is_selected(id);
    }
    arranging.set_current_place(place_of(current));
    // The menu opens at the current graph, or at a selected one when the current one is not among them.
    let mut menu: Area = current;
    if !is_current_selected && let Some(id) = page.selected().first() {
        menu = page.area_of(*id).unwrap_or(current);
    }
    arranging.set_menu_place(place_of(menu));
    arranging.set_doing(match page.doing() {
        Doing::Nothing
        | Doing::Pressed {
            ..
        } => WindowDoing::Nothing,
        Doing::Boxing {
            ..
        } => WindowDoing::Boxing,
        Doing::Moving {
            ..
        } => WindowDoing::Moving,
        Doing::Resizing {
            ..
        } => WindowDoing::Resizing,
    });
    arranging.set_drawn_box(place_of(page.drawn_box().unwrap_or_default()));
    let mut landing_mark: Area = Area::default();
    if let Some(landing) = page.landing() {
        landing_mark = landing.mark;
    }
    arranging.set_landing_mark(place_of(landing_mark));
    arranging.set_new_outline(place_of(page.new_outline().unwrap_or_default()));
    arranging.set_drag_text(drag_text(page).into());
    arranging.set_message(page.message().unwrap_or_default().into());
    // `cast_signed` reads the same bits as a number with a sign, because the window knows no other kind.
    arranging.set_message_number(page.message_number().cast_signed());
    arranging.set_can_take_message_back(page.can_take_the_message_back());
    arranging.set_choices(choices_of(page));
    arranging.set_common_span(state.monitor.common_span_text().into());
    let mut hidden: Vec<HiddenGraph> = Vec::new();
    for id in page.hidden() {
        if let Some(shown) = state.monitor.shown(id) {
            hidden.push(HiddenGraph {
                id,
                title: (&shown.title).into(),
            });
        }
    }
    arranging.set_hidden(ModelRc::new(VecModel::from(hidden)));
}
