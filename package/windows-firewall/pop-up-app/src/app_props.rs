//! What:
//!     Copies the question's display text,
//!     labels and countdown into the Slint window properties.
//! Why:
//!     The markup only paints properties;
//!     this module owns the cleaning and wording choices that feed them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function publishInitial(shared: Shared): void;
//! function publishPrompt(shared: Shared): void;
//! function publishBlock(shared: Shared): void;
//! function publishTheme(shared: Shared): void;
//! ```

/// Import the clean text helpers.
/// What:
///     `crate::display_text` holds `clean_display_text`,
/// `display_path`,
/// `message_sentence` and `signer_sentence`.
/// Why:
///     Stranger names and paths are cleaned and long paths shortened here before they reach Slint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clean_display_text, display_path, message_sentence, signer_sentence } from './display_text';
/// ```
use crate::display_text::{
    clean_display_text,
    display_path,
    message_sentence,
    signer_sentence,
};

/// Import `Instant` for the readiness check moment.
/// What:
///     `std::time::Instant` is the current time used to measure window age and pointer rest.
/// Why:
///     Each readiness update asks both buttons at the same instant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Instant } from 'node:timers';
/// ```
use std::time::Instant;

/// Import the action button names.
/// What:
///     `crate::click_guard::ActionButton` names Allow and Block,
///     the two buttons whose labels and readiness this publisher updates.
/// Why:
///     The readiness publisher asks the shared record about each button separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ActionButton } from './click_guard';
/// ```
use crate::click_guard::ActionButton;

/// Import the shared window record.
/// What:
///     `crate::app::shared::Shared` holds the weak window handle and the prompt state.
/// Why:
///     Publishers upgrade the weak handle and read the state through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shared } from './shared';
/// ```
use crate::app::shared::Shared;

/// Import the Allow button label from rule core.
/// What:
///     `wfwc_rule_core::pop_up_text` holds the Allow button label.
/// Why:
///     The first painted frame shows the label from the one text place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popUpText from 'wfwc-rule-core/pop-up-text';
/// ```
use wfwc_rule_core::pop_up_text;

/// What:
///     `fn publish_initial(shared: &Shared)` sets every display property once
///     before the window is shown.
/// Why:
///     The first painted frame must already carry the cleaned heading,
///     sentence,
///     path,
///     signature line and labels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishInitial(shared: Shared): void
/// ```
pub(crate) fn publish_initial(shared: &Shared) {
    // What: Borrow the prompt state and collect every string into a tuple.
    // Why: The borrow ends before the Slint setters run, so no callback can
    //      borrow the same state during property updates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const texts = { name: ..., message: ..., path: ..., signer: ..., scope: ..., time: ..., block: ... };
    // ```
    let texts = {
        // What: Hold the state borrow for this block only.
        // Why: Each string is computed while the state is stable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = shared.prompt;
        // ```
        let state = shared.prompt.borrow();
        // What: Read the parsed question from the state.
        // Why: The heading, path, signer and connection live on the question.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const question = state.question();
        // ```
        let question = state.question();
        // What: Build the tuple of display strings in property order.
        // Why: Moving the tuple out ends the borrow before the setters run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [clean(name), message(connection), displayPath(path), signer(signer), scopeLabel, timeLabel, blockLabel];
        // ```
        (
            clean_display_text(&question.name),
            message_sentence(&question.connection),
            display_path(&question.path),
            signer_sentence(question.signer.as_deref()),
            state.scope_label(),
            state.duration_label().to_string(),
            state.block_label(),
        )
    };
    // What: Upgrade the weak window handle and return when the window is gone.
    // Why: A late callback after closing must not touch a destroyed component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ui = shared.popup.upgrade();
    // if (!ui) return;
    // ```
    let ui = match shared.popup.upgrade() {
        // What: Use the strong handle for the property updates.
        // Why: Setters need the live component.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(handle) => handle
        // ```
        Some(handle) => handle,
        // What: Return without touching a destroyed window.
        // Why: The event loop may already be stopping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return
        // ```
        None => return,
    };
    // What: Convert the cleaned program name into Slint's shared string and set it.
    // Why: The heading text property expects Slint's own string type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.programName = texts[0];
    // ```
    ui.set_program_name(texts.0.into());
    // What: Set the fixed sentence under the heading.
    // Why: The sentence names the connection address, port and protocol.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.messageLine = texts[1];
    // ```
    ui.set_message_line(texts.1.into());
    // What: Set the cleaned full path.
    // Why: The whole path is shown and wrapped in the fixed path area.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.pathLine = texts[2];
    // ```
    ui.set_path_line(texts.2.into());
    // What: Set the signed or unsigned signer line.
    // Why: The owner fixed both wordings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.signerLine = texts[3];
    // ```
    ui.set_signer_line(texts.3.into());
    // What: Set the current scope choice label.
    // Why: The scope choice button starts at "this program".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.scopeLabel = texts[4];
    // ```
    ui.set_scope_label(texts.4.into());
    // What: Set the current time choice label.
    // Why: The time choice button starts at "until the PC restarts".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.timeLabel = texts[5];
    // ```
    ui.set_time_label(texts.5.into());
    // What: Set the Block button's label with the countdown number.
    // Why: The owner requires "Block (30)" initially.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.blockLabel = texts[6];
    // ```
    ui.set_block_label(texts.6.into());
    // What: Set the Allow button's fixed label.
    // Why: The markup reads its words from rule core instead of a literal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.allowLabel = popUpText.allowLabel();
    // ```
    let allow_label = pop_up_text::allow_label();
    ui.set_allow_label(allow_label.into());
}

/// What:
///     `fn publish_prompt(shared: &Shared)` updates the choice labels and the Block label after a scope or time pick.
/// Why:
///     Picking a list row changes the button words and the eventual answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishPrompt(shared: Shared): void
/// ```
pub(crate) fn publish_prompt(shared: &Shared) {
    // What: Collect the three changing labels while borrowing the state.
    // Why: The setters run after the state borrow is released.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const labels = [state.scopeLabel(), state.durationLabel(), state.blockLabel()];
    // ```
    let labels = {
        // What: Borrow the prompt state for this block only.
        // Why: The labels are copied out before property updates.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = shared.prompt.borrow();
        // ```
        let state = shared.prompt.borrow();
        // What: Build the tuple of the changing labels.
        // Why: Each value becomes one Slint property.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [state.scopeLabel(), state.durationLabel(), state.blockLabel()];
        // ```
        (
            state.scope_label(),
            state.duration_label().to_string(),
            state.block_label(),
        )
    };
    // What: Upgrade the main window handle, returning when it is gone.
    // Why: Property updates need the live component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ui = shared.popup.upgrade(); if (!ui) return;
    // ```
    let ui = match shared.popup.upgrade() {
        // What: Use the live handle for the window property setters.
        // Why: The setters are called through it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(handle) => handle
        // ```
        Some(handle) => handle,
        // What: Return when the main window handle is gone before any property update.
        // Why: A closed window needs no property update.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return
        // ```
        None => return,
    };
    // What: Update the three labels on the window.
    // Why: The choice buttons and Block button show the current pick.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.scopeLabel = labels[0]; ui.timeLabel = labels[1]; ui.blockLabel = labels[2];
    // ```
    ui.set_scope_label(labels.0.into());
    ui.set_time_label(labels.1.into());
    ui.set_block_label(labels.2.into());
}

/// What:
///     `fn publish_block(shared: &Shared)` updates only the Block button's label.
/// Why:
///     The one-second countdown tick should touch just the number that changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishBlock(shared: Shared): void
/// ```
pub(crate) fn publish_block(shared: &Shared) {
    // What: Copy the current Block label while borrowing the state.
    // Why: The text includes the remaining seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const label = shared.prompt.blockLabel();
    // ```
    let label = {
        // What: Borrow the state for the label read.
        // Why: The borrow ends before the setter call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = shared.prompt.borrow();
        // ```
        let state = shared.prompt.borrow();
        // What: Return the formatted Block label.
        // Why: It becomes the Block button's property text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return state.blockLabel();
        // ```
        state.block_label()
    };
    // What: Upgrade the window handle, returning when it is gone.
    // Why: The countdown may tick once while closing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ui = shared.popup.upgrade(); if (!ui) return;
    // ```
    let ui = match shared.popup.upgrade() {
        // What: Use the live handle for the Block label setter.
        // Why: The Block label setter needs it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(handle) => handle
        // ```
        Some(handle) => handle,
        // What: Return when the main window handle is gone before the Block label update.
        // Why: A closed window has no label to update.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return
        // ```
        None => return,
    };
    // What: Set the Block button's new label.
    // Why: The shown number decrements every second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.blockLabel = label;
    // ```
    ui.set_block_label(label.into());
}

/// What:
///     `fn publish_theme(shared: &Shared)` copies the stored dark-mode value to
///     the main window and any created list window.
/// Why:
///     The pop-up follows Windows' light or dark setting both at start-up and
///     when the setting changes while the window is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishTheme(shared: Shared): void
/// ```
pub(crate) fn publish_theme(shared: &Shared) {
    // What: Read the current dark-mode value from the shared record.
    // Why: The timer stores the latest Windows setting before calling this.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dark = shared.dark.value;
    // ```
    let dark = shared.dark.get();
    // What: Upgrade the main window handle and set its dark property when live.
    // Why: The main window is the first window whose colors must follow Windows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ui = shared.popup.upgrade(); if (ui) ui.dark = dark;
    // ```
    if let Some(ui) = shared.popup.upgrade() {
        // What: Set the markup's dark flag on the main window.
        // Why: The window picks its light or dark colors from this flag.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ui.set_dark(dark);
        // ```
        ui.set_dark(dark);
    }
    // What: Clone the optional list window handle out of its borrow.
    // Why: The borrow must end before calling into Slint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list = shared.list.value;
    // ```
    let existing = shared.list.borrow().clone();
    // What: Set the dark flag on the list window when it has been created.
    // Why: The choice list uses the same light or dark colors as the main window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (list) list.set_dark(dark);
    // ```
    if let Some(list) = existing {
        // What: Apply the dark flag to the list component.
        // Why: The list window uses the same light or dark colors as the main one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // list.set_dark(dark);
        // ```
        list.set_dark(dark);
    }
}

/// What:
///     `fn publish_readiness(shared: &Shared)` updates whether Allow and Block look ready.
/// Why:
///     The person needs a quiet sign that an action click will not count yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishReadiness(shared: Shared): void
/// ```
pub(crate) fn publish_readiness(shared: &Shared) {
    // What: Read the same instant for both buttons.
    // Why: Their rest and window ages are compared at one moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = Instant.now();
    // ```
    let now = Instant::now();
    // What: Match both stored pointer rests with the real pointer and topmost window.
    // Why: Window open,
    //      a list over a button or a program moving the pointer can change presence without a Slint callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shared.reconcilePointersWithWindow(now);
    // ```
    shared.reconcile_pointers_with_window(now);
    // What: Ask the shared guard about Allow and Block.
    // Why: Each button has its own pointer rest and readiness.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowReady = shared.buttonLooksReady('allow', now);
    // const blockReady = shared.buttonLooksReady('block', now);
    // ```
    let allow_ready = shared.button_looks_ready(ActionButton::Allow, now);
    let block_ready = shared.button_looks_ready(ActionButton::Block, now);
    // What: Upgrade the weak main window handle and return when it is gone.
    // Why: A destroyed window has no buttons to update.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ui = shared.popup.upgrade(); if (!ui) return;
    // ```
    let ui = match shared.popup.upgrade() {
        // What: Use the live handle for the readiness setters.
        // Why: The readiness setters need it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(handle) => handle
        // ```
        Some(handle) => handle,
        // What: Return when the main window handle is gone before repainting readiness.
        // Why: There is nothing left to repaint.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return
        // ```
        None => return,
    };
    // What: Set both readiness properties.
    // Why: The markup dims each button until its click may count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.set_allow_ready(allowReady); ui.set_block_ready(blockReady);
    // ```
    ui.set_allow_ready(allow_ready);
    ui.set_block_ready(block_ready);
}
