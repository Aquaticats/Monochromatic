//! What:
//!     Opens the window and connects it to the state.
//! Why:
//!     Slint calls functions the program hands to it;
//!     this file hands them over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const openWindow = (moments: Receiver<Moment>): App => ...;
//! ```

/// The window's own code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, Readings, Settings as WindowSettings } from './generated/app.ts';
/// ```
use crate::generated::{
    App,
    Readings,
    Settings as WindowSettings,
};
/// Letters the program's own font lacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherLetters } from './letters_of_other_scripts.ts';
/// ```
use crate::letters_of_other_scripts::OtherLetters;
/// The settings file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SettingsFile } from './settings_file.ts';
/// ```
use crate::settings_file::SettingsFile;
/// The readings of one second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Moment } from './what_was_read.ts';
/// ```
use crate::what_was_read::Moment;
/// The answers for each second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerForDrawing, answerForThePointer } from './window_answers.ts';
/// ```
use crate::window_answers::{
    answer_for_drawing,
    answer_for_the_pointer,
};
/// What a person does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listen } from './window_arranging.ts';
/// ```
use crate::window_arranging::listen;
/// Telling the window what became of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showPage } from './window_page.ts';
/// ```
use crate::window_page::show_page;
/// The size of the window and where it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowPlace } from './window_place.ts';
/// ```
use crate::window_place::WindowPlace;
/// The settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keepSettings, listenToSettings, showSettings } from './window_settings.ts';
/// ```
use crate::window_settings::{
    keep_settings,
    listen_to_settings,
    show_settings,
};
/// The state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Shared, State } from './window_state.ts';
/// ```
use crate::window_state::{
    Shared,
    State,
};
/// What:
///     `CloseRequestResponse` is the answer to a person who closes the window,
///     `ComponentHandle` the trait with the methods of every window,
///     `ModelRc` a list the window follows,
///     and `PlatformError` says why no window can be opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ArrayModel } from 'slint';
/// ```
use slint::{
    CloseRequestResponse,
    ComponentHandle,
    ModelRc,
    PlatformError,
};
/// What:
///     `RefCell` checks while the program runs that nobody reads what another one is changing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are always changeable.
/// ```
use std::cell::RefCell;
/// What:
///     `Rc` lets several owners share one value on one thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are always shared.
/// ```
use std::rc::Rc;
/// What:
///     The receiving end of a channel between threads.
/// Why:
///     The thread that reads hands its readings over through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Receiver<T> = MessagePort;
/// ```
use std::sync::mpsc::Receiver;

/// What:
///     Lets the window ask for everything it draws once more.
///     `wrapping_add` starts over after two billion seconds instead of stopping the program.
fn draw_anew(window: &App) {
    let readings: Readings = window.global::<Readings>();
    readings.set_second(readings.get_second().wrapping_add(1));
}

/// What:
///     Makes the window and connects it.
///     It takes the readings out of `moments` each time `take-readings` is called.
///     The answer is the window and what it works with,
///     which can save the settings before the program ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openWindow = ({ moments, file }: Args): [App, State] => ...; // throws when no window can be opened
/// ```
pub fn open_window(
    moments: Receiver<Moment>,
    file: SettingsFile,
) -> Result<(App, Shared), PlatformError> {
    let began: std::time::Instant = std::time::Instant::now();
    let app: App = App::new()?;
    tracing::debug!(took = ?began.elapsed(), "the tree of the window");
    let shared: Shared = Rc::new(RefCell::new(State::with_file(file)));
    let mut letters: OtherLetters = OtherLetters::default();
    letters.make_readable(&shared.borrow().file.shown_path());
    // `ModelRc::from` hands the window the list itself, so it sees every row that changes.
    app.set_graphs(ModelRc::from(Rc::clone(&shared.borrow().rows)));
    let readings: Readings = app.global::<Readings>();
    answer_for_drawing(&readings, &shared);
    answer_for_the_pointer(&readings, &shared);
    listen(&app, &shared);
    listen_to_settings(&app, &shared);
    show_settings(&app, &shared);
    let state_to_freeze: Shared = Rc::clone(&shared);
    let window_to_freeze = app.as_weak();
    readings.on_freeze(move |is_frozen| {
        let Some(window) = window_to_freeze.upgrade() else {
            return;
        };
        state_to_freeze.borrow_mut().monitor.freeze(is_frozen);
        window.global::<Readings>().set_is_frozen(is_frozen);
        // A disk that came in the meantime gets its graph now.
        show_page(&window, &state_to_freeze);
        draw_anew(&window);
    });
    let place: Rc<RefCell<WindowPlace>> = Rc::new(RefCell::new(WindowPlace::of_this_person()));
    place.borrow().apply(app.window());
    let place_at_the_end: Rc<RefCell<WindowPlace>> = Rc::clone(&place);
    let window_at_the_end = app.as_weak();
    app.window().on_close_requested(move || {
        if let Some(window) = window_at_the_end.upgrade() {
            place_at_the_end.borrow_mut().look(window.window());
        }
        return CloseRequestResponse::HideWindow;
    });
    let last: Shared = Rc::clone(&shared);
    // A weak handle does not keep the window alive, so closing it really ends it.
    let weak = app.as_weak();
    // How often the graphs had changed when they were drawn last.
    let mut drawn: u32 = 0;
    readings.on_take_readings(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let before: u32 = shared.borrow().monitor.page().version();
        // `try_recv` answers at once, with an error when nothing is waiting.
        while let Ok(moment) = moments.try_recv() {
            // The fonts have to be there before a name is shown.
            for line in &moment.new_lines {
                for text in [&line.name, &line.about, &line.first_graph.title] {
                    letters.make_readable(text);
                }
            }
            if let Some(reason) = &moment.missing {
                window.global::<WindowSettings>().set_missing(reason.into());
            }
            shared.borrow_mut().monitor.take(moment);
        }
        let after: u32 = shared.borrow().monitor.page().version();
        if before != after {
            show_page(&window, &shared);
        }
        keep_settings(&window, &shared);
        place.borrow_mut().look(window.window());
        let (is_frozen, redraws): (bool, u32) = {
            let state = shared.borrow();
            (state.monitor.is_frozen(), state.monitor.redraws())
        };
        // A frozen view has nothing new to draw unless a person changed it.
        if !is_frozen || redraws != drawn {
            drawn = redraws;
            draw_anew(&window);
        }
    });
    return Ok((app, last));
}
