//! What:
//!     Passes on what a person does in the window.
//! Why:
//!     The page decides what a click means and knows nothing of the window.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const listen = ({ app, shared }: Args): void => ...;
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
/// The part of the window for arranging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, Arranging } from './generated/app.ts';
/// ```
use crate::generated::{
    App,
    Arranging,
};
/// The graphs and the keys held down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Held, type Page } from './page.ts';
/// ```
use crate::page::{
    Held,
    Page,
};
/// Places on the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type PageSize, type Spot } from './placing.ts';
/// ```
use crate::placing::{
    PageSize,
    Spot,
};
/// The keys the page listens to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Key } from './what_a_key_does.ts';
/// ```
use crate::what_a_key_does::Key;
/// The buttons of the pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Button } from './what_the_pointer_does.ts';
/// ```
use crate::what_the_pointer_does::Button;
/// Telling the window what became of it.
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
/// import { type Shared } from './window_state.ts';
/// ```
use crate::window_state::Shared;
/// What:
///     `ComponentHandle` is the trait with the methods of every window,
///     and `Key` Slint's names for keys that write no letter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Key as SlintKey } from 'slint';
/// ```
use slint::{
    ComponentHandle,
    platform::Key as SlintKey,
};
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
///     The key behind the text that a key press writes,
///     or `None` when the page does not listen to it.
///     Keys that write nothing have a letter of their own in Slint.
fn key_of(text: &str) -> Option<Key> {
    let letter: char = text.chars().next()?;
    // `char::from` gives the letter that stands for a key.
    let named: [(SlintKey, Key); 11] = [
        (SlintKey::LeftArrow, Key::Left),
        (SlintKey::RightArrow, Key::Right),
        (SlintKey::UpArrow, Key::Up),
        (SlintKey::DownArrow, Key::Down),
        (SlintKey::Home, Key::Home),
        (SlintKey::End, Key::End),
        (SlintKey::PageUp, Key::PageUp),
        (SlintKey::PageDown, Key::PageDown),
        (SlintKey::Return, Key::Enter),
        (SlintKey::Escape, Key::Escape),
        (SlintKey::Delete, Key::Delete),
    ];
    for (name, key) in named {
        if char::from(name) == letter {
            return Some(key);
        }
    }
    return match letter.to_ascii_lowercase() {
        ' ' => Some(Key::Space),
        'a' => Some(Key::A),
        'd' => Some(Key::D),
        'm' => Some(Key::M),
        'y' => Some(Key::Y),
        'z' => Some(Key::Z),
        _ => None,
    };
}

/// Shows the page after a change.
fn show_the_change(
    app: &slint::Weak<App>,
    shared: &Shared,
) {
    shared.borrow_mut().monitor.follow_the_page();
    // The window can be closing while its last events arrive.
    if let Some(window) = app.upgrade() {
        show_page(&window, shared);
    }
}

/// What:
///     Writes a function for one thing the window can ask for.
///     A `macro` writes code:
///     `connect!(app, shared, on_merge, |page| page.merge_selected())` becomes the lines below with those parts put in.
/// Why:
///     Each function needs its own handle on the window and on the state,
///     and fifteen copies of the same lines would hide what differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const connect = (name: string, how: (page: Page, ...args: number[]) => void): void => {
///   arranging[name] = (...args) => { const answer = how(page, ...args); showTheChange(); return answer; };
/// };
/// ```
macro_rules! connect {
    ($app:expr, $shared:expr, $on:ident, |$page:ident $(, $argument:ident)*| $how:expr) => {
        let app = $app.as_weak();
        let shared: Shared = Rc::clone($shared);
        $app.global::<Arranging>().$on(move |$($argument),*| {
            let answer = {
                let mut state = shared.borrow_mut();
                let $page: &mut Page = state.monitor.page_mut();
                $how
            };
            show_the_change(&app, &shared);
            return answer;
        });
    };
}

/// A key press for the page,
/// which answers whether it did something with it.
fn press_key(
    page: &mut Page,
    text: &str,
    held: Held,
) -> bool {
    return match key_of(text) {
        Some(key) => page.press_key(key, held),
        None => false,
    };
}

/// Listens to the pointer and the keyboard.
fn listen_to_hands(
    app: &App,
    shared: &Shared,
) {
    connect!(app, shared, on_page_size, |page, width, height, gap| page
        .set_size(PageSize {
            width,
            height,
            gap,
        }));
    connect!(
        app,
        shared,
        on_press,
        |page, is_right, x, y, shift, control| {
            page.press(
                if is_right {
                    Button::Right
                } else {
                    Button::Left
                },
                Spot {
                    x,
                    y,
                },
                Held {
                    shift,
                    control,
                    alt: false,
                },
            )
        }
    );
    connect!(app, shared, on_release, |page, x, y| page.release(Spot {
        x,
        y,
    }));
    connect!(app, shared, on_give_up, |page| {
        page.give_up();
    });
    connect!(
        app,
        shared,
        on_press_key,
        |page, text, shift, control, alt| {
            press_key(
                page,
                &text,
                Held {
                    shift,
                    control,
                    alt,
                },
            )
        }
    );
    // The pointer moves all the time, and only a drag changes anything.
    let weak = app.as_weak();
    let state: Shared = Rc::clone(shared);
    app.global::<Arranging>()
        .on_drag(move |x, y, shift, control| {
            if matches!(state.borrow().monitor.page().doing(), Doing::Nothing) {
                return;
            }
            state.borrow_mut().monitor.page_mut().drag(
                Spot {
                    x,
                    y,
                },
                Held {
                    shift,
                    control,
                    alt: false,
                },
            );
            show_the_change(&weak, &state);
        });
}

/// A time span from the menu,
/// where 0 stands for the span of all other graphs.
fn own_span(seconds: i32) -> Option<u32> {
    return match u32::try_from(seconds) {
        Ok(span) if span > 0 => Some(span),
        _ => None,
    };
}

/// A number of twelfths from the menu.
/// `clamp` keeps it between a twelfth and the whole page.
fn twelfths(number: i32) -> u8 {
    return number.clamp(1, i32::from(WHOLE_PAGE)) as u8;
}

/// Listens to the menu and the bar of selecting.
fn listen_to_commands(
    app: &App,
    shared: &Shared,
) {
    connect!(app, shared, on_merge, |page| page.merge_selected());
    connect!(app, shared, on_un_merge, |page| page.take_selected_apart());
    connect!(app, shared, on_stack, |page, is_stacked| page
        .stack_selected(is_stacked));
    connect!(app, shared, on_show_total, |page, is_total| page
        .show_total_of_selected(is_total));
    connect!(app, shared, on_resize_width, |page, width| page
        .resize_selected(Some(twelfths(width)), None));
    connect!(app, shared, on_resize_height, |page, height| page
        .resize_selected(None, Some(twelfths(height))));
    connect!(app, shared, on_set_span, |page, seconds| page
        .set_span_of_selected(own_span(seconds)));
    connect!(app, shared, on_duplicate, |page| page.duplicate_selected());
    connect!(app, shared, on_put_away, |page| page.put_selected_away());
    connect!(app, shared, on_tell_about_copied_names, |page| page
        .tell_about_copied_names());
    connect!(app, shared, on_bring_back, |page, graph| {
        let ids: Vec<i32> = if graph < 0 {
            page.hidden()
        } else {
            vec![graph]
        };
        page.bring_back(&ids)
    });
    connect!(app, shared, on_start_over, |page| page.start_over());
    connect!(app, shared, on_take_message_back, |page| page
        .take_the_message_back());
    connect!(app, shared, on_forget_message, |page| page
        .forget_the_message());
    connect!(app, shared, on_undo, |page| page.undo());
    connect!(app, shared, on_redo, |page| page.redo());
    connect!(app, shared, on_select_all, |page| page.select_all());
    connect!(app, shared, on_select_the_others, |page| page
        .select_the_others());
    connect!(app, shared, on_switch_selecting, |page| page
        .switch_selecting());
}

/// What:
///     Connects everything a person can do in the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listen = ({ app, shared }: Args): void => ...;
/// ```
pub fn listen(
    app: &App,
    shared: &Shared,
) {
    app.global::<Arranging>()
        .set_whole_page(i32::from(WHOLE_PAGE));
    let state: Shared = Rc::clone(shared);
    app.global::<Arranging>()
        .on_is_selected(move |graph, _version| {
            return state.borrow().monitor.page().is_selected(graph);
        });
    listen_to_hands(app, shared);
    listen_to_commands(app, shared);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "window_arranging_tests.rs"]
mod tests;
