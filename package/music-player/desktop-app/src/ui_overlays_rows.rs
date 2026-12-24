//! The overlay's row list:
//! one model the window keeps for its lifetime,
//! and the rewrite that changes only the rows whose message changed.
//!
//! What:
//! `feedback_items` turns the queue's visible messages into the rows the window draws,
//! `publish_feedback_rows` writes those rows into the overlay's one model,
//! and `reconcile_rows` does the writing.
//! Why:
//! Slint's repeater drops and rebuilds every row of a list whose model instance changed:
//! `Repeater::model` in `i-slint-core` 1.19.1 `src/model/repeater.rs` compares models by identity,
//! and a card built again starts with no hover and no focus,
//! so the pill would stop reporting a pointer or a focus that is still on it.
//! Rewriting a row reaches the card already on screen instead.

/// Imports the shared ownership type that a Slint list model is held in.
use std::rc::Rc;
/// Imports the span of time a timer waits.
use std::time::Duration;

/// Imports the trait that reads a list model,
/// and the model type that the overlay's list property holds.
use slint::{
    ComponentHandle,
    Model,
    SharedString,
    VecModel,
};
/// Imports the key that moves the keyboard on,
/// and the event that presses it.
use slint::platform::{
    Key,
    WindowEvent,
};

/// Imports the feedback queue whose visible messages become rows.
use music_player::feedback::FeedbackQueue;

/// Imports the pure rows that the visible messages become.
use crate::ui_overlays_model::feedback_rows;
/// Imports the window and the generated row type it draws.
use crate::{
    AppWindow,
    FeedbackItem,
    Focus,
};

thread_local! {
    /// What:
    /// the one list model the overlay's `items` property holds on this thread.
    /// Why:
    /// the model has to outlive a projection,
    /// so the window keeps the cards it already drew,
    /// so a card under the pointer keeps its hover and a card holding focus keeps it.
    static FEEDBACK_MODEL: Rc<VecModel<FeedbackItem>> = Rc::new(VecModel::from(Vec::new()));
}

/// What:
/// `feedback_items` converts the visible feedback messages into the rows the overlay draws.
/// Why:
/// the window's row type carries Slint strings,
/// and one call keeps that conversion away from the projection itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const feedbackItems = (queue: FeedbackQueue): FeedbackItem[] =>
///   feedbackRows(queue).map((row) => ({ id: row.id, text: row.text, kind: row.kind, actionLabel: row.actionLabel }));
/// ```
pub(crate) fn feedback_items(queue: &FeedbackQueue) -> Vec<FeedbackItem> {
    let rows = feedback_rows(queue);
    let mut items: Vec<FeedbackItem> = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(FeedbackItem {
            id: row.id.as_str().into(),
            text: row.text.as_str().into(),
            kind: row.kind,
            action_label: row.action_label.as_str().into(),
            dismissible: row.dismissible,
        });
    }
    return items;
}

/// What:
/// `overlay_model` returns this thread's one overlay list model.
/// Why:
/// the model outlives a projection,
/// and this is how the writing code reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const overlayModel = (): VecModel<FeedbackItem> => FEEDBACK_MODEL;
/// ```
fn overlay_model() -> Rc<VecModel<FeedbackItem>> {
    return FEEDBACK_MODEL.with(Clone::clone);
}

/// What:
/// `reconcile_rows` makes `model` hold exactly `rows`,
/// matching them by their message's id:
/// a row whose message stays keeps its card,
/// a row whose message went is removed where it stands,
/// a new message that takes the place of one that went is written into its card,
/// and any other new row is inserted.
/// It returns the row that the card of message `held` draws afterwards,
/// or `None` when that card is gone.
/// Why:
/// a rewritten row reaches the card already on screen,
/// while replacing the model instance drops every card and builds a new one without its hover or its focus,
/// and matching by place would move the keyboard from one message to another when an earlier one goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reconcileRows = (model: VecModel<Row>, rows: Row[], held: string): Row | undefined => { ... };
/// ```
fn reconcile_rows(
    model: &VecModel<FeedbackItem>,
    rows: Vec<FeedbackItem>,
    held: &str,
) -> Option<FeedbackItem> {
    let mut coming: Vec<SharedString> = Vec::with_capacity(rows.len());
    for row in &rows {
        coming.push(row.id.clone());
    }
    let mut shown: Vec<SharedString> = Vec::with_capacity(model.row_count());
    for row in model.iter() {
        shown.push(row.id);
    }
    let mut kept: Option<FeedbackItem> = None;
    let mut count: usize = 0;
    for row in rows {
        // The messages that went and stand before this one, which is further on.
        while let Some(there) = model.row_data(count)
            && there.id != row.id
            && !coming.contains(&there.id)
            && shown.contains(&row.id)
        {
            model.remove(count);
        }
        match model.row_data(count) {
            None => model.push(row.clone()),
            Some(there) if there.id != row.id && coming.contains(&there.id) => {
                model.insert(count, row.clone());
            }
            Some(there) => {
                // The same message, or a new one in the card of a message that went: the card stays.
                if there.id == held {
                    kept = Some(row.clone());
                }
                if there != row {
                    model.set_row_data(count, row.clone());
                }
            }
        }
        if row.id == held {
            kept = Some(row);
        }
        count += 1;
    }
    while model.row_count() > count {
        model.remove(model.row_count() - 1);
    }
    return kept;
}

/// What:
/// `give_keyboard_back` puts the keyboard where it was before a message had it,
/// or on the page's first stop when that element is gone or was never one.
/// Why:
/// an element that is destroyed while it holds the keyboard leaves the window with no focused element,
/// and then no key reaches the key scope,
/// so Escape and every shortcut are dead until a click.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const giveKeyboardBack = (window: AppWindow): void => { ... };
/// ```
fn give_keyboard_back(window: &AppWindow) {
    let focus = window.global::<Focus>();
    // Read before the key scope takes the keyboard, which forgets it.
    let before: i32 = focus.get_before_message();
    focus.set_message_id(SharedString::new());
    window.invoke_focus_keys();
    focus.set_return_to(before);
    focus.set_return_tick(focus.get_return_tick().wrapping_add(1));
    tracing::debug!(before, "the message that held the keyboard is gone");
    // The element asked takes the keyboard from a change handler, one turn of the event loop from here.
    let weak = window.as_weak();
    slint::Timer::single_shot(Duration::ZERO, move || {
        slint::Timer::single_shot(Duration::ZERO, move || {
            if let Some(later) = weak.upgrade()
                && later.global::<Focus>().get_label().is_empty()
            {
                // Tab from the key scope reaches the first stop of the page on top.
                let text: SharedString = Key::Tab.into();
                later.window().dispatch_event(WindowEvent::KeyPressed {
                    text: text.clone(),
                });
                later.window().dispatch_event(WindowEvent::KeyReleased {
                    text,
                });
            }
        });
    });
}

/// What:
/// `publish_feedback_rows` writes `items` into the window's one overlay model.
/// Why:
/// the list property has to hold the same model from one projection to the next,
/// and this is the only place that writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const publishFeedbackRows = (window: AppWindow, items: FeedbackItem[]): void => {
///   const model = overlayModel();
///   reconcileRows(model, items);
///   window.feedbackItems = model;
/// };
/// ```
pub(crate) fn publish_feedback_rows(
    window: &AppWindow,
    items: Vec<FeedbackItem>,
) {
    let model = overlay_model();
    let focus = window.global::<Focus>();
    let held: SharedString = focus.get_message_id();
    let card: Option<FeedbackItem> = reconcile_rows(model.as_ref(), items, held.as_str());
    window.set_feedback_items(Rc::clone(&model).into());
    if held.is_empty() {
        return;
    }
    match card {
        // The card still draws the control that holds the keyboard.
        Some(row)
            if if focus.get_message_on_action() {
                !row.action_label.is_empty()
            } else {
                row.dismissible
            } =>
        {
            focus.set_message_id(row.id);
        }
        _ => give_keyboard_back(window),
    }
}
