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

/// Imports the trait that reads a list model,
/// and the model type that the overlay's list property holds.
use slint::{
    Model,
    VecModel,
};

/// Imports the feedback queue whose visible messages become rows.
use music_player::feedback::FeedbackQueue;

/// Imports the pure rows that the visible messages become.
use crate::ui_overlays_model::feedback_rows;
/// Imports the window and the generated row type it draws.
use crate::{
    AppWindow,
    FeedbackItem,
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
    items.extend(crate::keystore_notices::overlay_items());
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
/// `reconcile_rows` makes `model` hold exactly `rows`:
/// a row that changed is rewritten where it stands,
/// a new row is appended at the end,
/// and a row past them is dropped from the end.
/// Why:
/// a rewritten row reaches the card already on screen,
/// while replacing the model instance drops every card and builds a new one without its hover or its focus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reconcileRows = <T>(model: VecModel<T>, rows: T[]): void => {
///   rows.forEach((row, index) => {
///     if (index < model.rowCount) { if (model.rowData(index) !== row) model.setRowData(index, row); }
///     else model.push(row);
///   });
///   while (model.rowCount > rows.length) model.remove(model.rowCount - 1);
/// };
/// ```
fn reconcile_rows<T: Clone + PartialEq + 'static>(
    model: &VecModel<T>,
    rows: Vec<T>,
) {
    let count = rows.len();
    for (index, row) in rows.into_iter().enumerate() {
        if index >= model.row_count() {
            model.push(row);
            continue;
        }
        let changed = match model.row_data(index) {
            Some(shown) => shown != row,
            None => false,
        };
        if changed {
            model.set_row_data(index, row);
        }
    }
    while model.row_count() > count {
        model.remove(model.row_count() - 1);
    }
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
    reconcile_rows(model.as_ref(), items);
    window.set_feedback_items(Rc::clone(&model).into());
}
