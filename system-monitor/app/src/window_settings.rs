//! What:
//!     Connects the settings in the window with the state and the file.
//! Why:
//!     A setting can come from the window or from the file,
//!     and both have to say the same afterwards.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const listenToSettings = ({ app, shared }: Args): void => ...;
//! export const keepSettings = ({ app, shared }: Args): void => ...;
//! ```

/// What:
///     The part of the window for the settings.
///     It has the same name as the settings themselves,
///     so it is called something else here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, Settings as WindowSettings } from './generated/app.ts';
/// ```
use crate::generated::{
    App,
    Settings as WindowSettings,
};
/// Spans as a person writes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseSpan } from './time_span.ts';
/// ```
use crate::time_span::parse_span;
/// Shows the page after it changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showPage } from './window_page.ts';
/// ```
use crate::window_page::show_page;
/// The state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Shared, type State } from './window_state.ts';
/// ```
use crate::window_state::{
    Shared,
    State,
};
/// What:
///     `ComponentHandle` is the trait with the methods of every window,
///     and `SharedString` Slint's text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of `App`, and `string`.
/// ```
use slint::{
    ComponentHandle,
    SharedString,
};
/// What:
///     `Rc` lets several owners share one value on one thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are always shared.
/// ```
use std::rc::Rc;

/// What:
///     Tells the window what the settings are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const showSettings = ({ app, shared }: Args): void => ...;
/// ```
pub fn show_settings(
    app: &App,
    shared: &Shared,
) {
    let state = shared.borrow();
    let shown: WindowSettings = app.global::<WindowSettings>();
    shown.set_span(state.monitor.common_span_text().into());
    shown.set_is_space_in_percent(state.monitor.is_space_in_percent());
    // A page never has two billion graphs, so the number always fits.
    shown.set_own_spans(state.monitor.page().own_spans() as i32);
    // A long path may be broken after each `/`: the letter behind it has no width and only marks such a place.
    shown.set_path(state.file.shown_path().replace('/', "/\u{200b}").into());
    shown.set_problem(state.file.problem().unwrap_or_default().into());
}

/// What:
///     Takes over what someone else wrote into the file,
///     and saves what a person changed in the window.
///     Called every second and once more before the program ends.
/// Why:
///     Saving once a second is enough,
///     and a person who holds a key down does not write the file thirty times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keepSettings = ({ app, shared }: Args): void => ...;
/// ```
pub fn keep_settings(
    app: &App,
    shared: &Shared,
) {
    let problem_before: Option<String> = shared.borrow().file.problem();
    // A name of its own ends the first loan of the state before the next line asks for another.
    let from_the_file = shared.borrow_mut().file.look();
    if let Some(settings) = from_the_file {
        shared.borrow_mut().monitor.use_settings(settings);
        show_page(app, shared);
        show_settings(app, shared);
    }
    shared.borrow_mut().save();
    if shared.borrow().file.problem() != problem_before {
        show_settings(app, shared);
    }
}

/// What:
///     Shows the page and the settings after a change.
fn show_all(
    app: &slint::Weak<App>,
    shared: &Shared,
) {
    // The window can be closing while its last events arrive.
    if let Some(window) = app.upgrade() {
        show_page(&window, shared);
        show_settings(&window, shared);
    }
}

/// What:
///     Gives all graphs the span a person wrote.
///     The answer is empty,
///     or the sentence that says what is wrong with it.
fn use_span(
    state: &mut State,
    written: &str,
) -> SharedString {
    return match parse_span(written) {
        Ok(seconds) => {
            state.monitor.set_common_span(seconds);
            SharedString::new()
        }
        Err(message) => message.into(),
    };
}

/// The same for the selected graphs alone.
/// An empty field means the span of all other graphs.
fn use_span_for_selected(
    state: &mut State,
    written: &str,
) -> SharedString {
    let mut span: Option<u32> = None;
    if !written.trim().is_empty() {
        span = match parse_span(written) {
            Ok(seconds) => Some(seconds),
            Err(message) => return message.into(),
        };
    }
    state.monitor.page_mut().set_span_of_selected(span);
    state.monitor.follow_the_page();
    return SharedString::new();
}

/// Gives every graph the span of all others again.
fn forget_own_spans(state: &mut State) {
    state.monitor.page_mut().forget_own_spans();
    state.monitor.follow_the_page();
}

/// What:
///     Connects everything a person can do with the settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listenToSettings = ({ app, shared }: Args): void => ...;
/// ```
pub fn listen_to_settings(
    app: &App,
    shared: &Shared,
) {
    let settings: WindowSettings = app.global::<WindowSettings>();
    let (weak, state) = (app.as_weak(), Rc::clone(shared));
    settings.on_use_span(move |written| {
        let answer: SharedString = use_span(&mut state.borrow_mut(), &written);
        show_all(&weak, &state);
        return answer;
    });
    let (weak_for_selected, state_for_selected) = (app.as_weak(), Rc::clone(shared));
    settings.on_use_span_for_selected(move |written| {
        let answer: SharedString =
            use_span_for_selected(&mut state_for_selected.borrow_mut(), &written);
        show_all(&weak_for_selected, &state_for_selected);
        return answer;
    });
    let (weak_for_own, state_for_own) = (app.as_weak(), Rc::clone(shared));
    settings.on_forget_own_spans(move || {
        forget_own_spans(&mut state_for_own.borrow_mut());
        show_all(&weak_for_own, &state_for_own);
    });
    let (weak_for_space, state_for_space) = (app.as_weak(), Rc::clone(shared));
    settings.on_show_space_in_percent(move |is_in_percent| {
        state_for_space
            .borrow_mut()
            .monitor
            .show_space_in_percent(is_in_percent);
        show_all(&weak_for_space, &state_for_space);
    });
}
