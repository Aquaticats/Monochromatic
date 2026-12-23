//! What:
//!     Wires the Slint callbacks and the one-second timer to the pop-up state machine,
//!     and records the single answer.
//! Why:
//!     Every finish path must store one answer,
//!     stop the event loop and hide the list,
//!     while every click must first read Windows' input source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function attach(shared: Shared): void;
//! function handleTick(shared: Shared): void;
//! ```

/// Import `Rc` for sharing the application record with callbacks.
/// What:
///     `std::rc::Rc` is a reference-counted pointer used on the UI thread.
/// Why:
///     Each Slint closure captures its own clone of the same shared record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // ref-counted shared state
/// ```
use std::rc::Rc;

/// Import Slint's close-request answer type and component-handle trait.
/// What:
///     `slint::ComponentHandle` exposes the window and callback setters,
/// and `CloseRequestResponse::HideWindow` lets the requested close finish.
/// Why:
///     The close request becomes the countdown's end answer before the window hides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentHandle, CloseRequestResponse } from 'slint';
/// ```
use slint::{
    CloseRequestResponse,
    ComponentHandle,
};

/// Import `Instant` for readiness checks at click time.
/// What:
///     `std::time::Instant` is the moment a click arrives.
/// Why:
///     The guard compares the window age and pointer rest at this moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Instant } from 'node:timers';
/// ```
use std::time::Instant;

/// Import the action button names and pointer guard.
/// What:
///     `crate::click_guard` holds `ActionButton` and `ClickVerdict`.
/// Why:
///     Both action buttons share the prompt state but keep separate readiness and verdicts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ActionButton, ClickVerdict } from './click_guard';
/// ```
use crate::click_guard::{
    ActionButton,
    ClickVerdict,
};

/// Import the click-source check and source value.
/// What:
///     `crate::input_source` reports the current message's device and origin,
///     and `ClickSource` carries them into the verdict.
/// Why:
///     Every button and choice callback reads it first and applies the device and origin rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClickSource, current_click_source } from './input_source';
/// ```
use crate::input_source::{
    ClickSource,
    current_click_source,
};

/// Import the answer type stored by the finishing paths.
/// What:
///     `crate::answer::Answer` is the one value printed on standard output.
/// Why:
///     The answer slot holds this type until the event loop ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Answer } from './answer';
/// ```
use crate::answer::Answer;

/// Import the shared application record.
/// What:
///     `crate::app::shared::Shared` holds the weak window,
/// state and answer slot.
/// Why:
///     Callbacks update the same state the property publisher reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shared } from './shared';
/// ```
use crate::app::shared::Shared;

/// Import the list helpers used by choice callbacks and finishing.
/// What:
///     `crate::app::list` gives `hide_list` and `sync_list`.
/// Why:
///     Choice clicks show a list and every finish hides it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hide_list, sync_list } from './app_list';
/// ```
use crate::app::list::{
    hide_list,
    sync_list,
};

/// Import the property publishers.
/// What:
///     `crate::app::props` gives `publish_block`,
/// `publish_prompt`,
/// `publish_readiness` and `publish_theme`.
/// Why:
///     Countdown ticks update the Block label and theme,
///     pointer events update readiness and choices update the buttons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { publish_block, publish_prompt, publish_readiness, publish_theme } from './app_props';
/// ```
use crate::app::props::{
    publish_block,
    publish_prompt,
    publish_readiness,
    publish_theme,
};

/// Import the Windows dark-mode reader.
/// What:
///     `crate::system_theme::system_dark_mode` reads Windows' app-theme setting.
/// Why:
///     The one-second timer checks it so an open pop-up follows a theme change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { system_dark_mode } from './system_theme';
/// ```
use crate::system_theme::system_dark_mode;

/// Import the event-loop stop sentence from rule core.
/// What:
///     `wfwc_rule_core::pop_up_text` holds the event-loop failure sentence
///     and the `stderr_line` helper that wraps it for standard error.
/// Why:
///     `finish_shared` builds the one line it prints when `quit_event_loop` fails
///     from this shared sentence instead of writing the words here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popUpText from 'wfwc-rule-core/pop-up-text';
/// ```
use wfwc_rule_core::pop_up_text;

/// What:
///     `fn attach(shared: &Rc<Shared>)` attaches the click and close callbacks to the main pop-up window.
/// Why:
///     The callbacks must exist before the window is shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function attach(shared: Shared): void
/// ```
pub(crate) fn attach(shared: &Rc<Shared>) {
    // What: Upgrade the weak main window handle.
    // Why: Callback setters need the live component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ui = shared.popup.upgrade(); if (!ui) return;
    // ```
    let ui = match shared.popup.upgrade() {
        // What: Use the live main window handle.
        // Why: Callbacks are attached to it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(handle) => handle
        // ```
        Some(handle) => handle,
        // What: Return when the main window handle is gone before attaching callbacks.
        // Why: There is nothing to attach callbacks to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return
        // ```
        None => return,
    };
    // What: Share the record with the Allow callback.
    // Why: Its click must build the Allow answer from the current choices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowShared = shared;
    // ```
    let allow_shared = Rc::clone(shared);
    // What: Register the Allow button callback.
    // Why: Slint invokes it when the Allow button is clicked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.onAllowClicked(() => handleAllow(allowShared));
    // ```
    ui.on_allow_clicked(move || {
        // What: Handle the Allow click with the captured record.
        // Why: Allow's callback owns only this `Rc` clone, so the record stays
        // usable after the window holds the closure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handleAllow(allowShared);
        // ```
        handle_allow(&allow_shared);
    });
    // What: Share the record with the Block callback.
    // Why: Its click must build the Block answer from the current choices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blockShared = shared;
    // ```
    let block_shared = Rc::clone(shared);
    // What: Register the Block button callback.
    // Why: Slint invokes it when the Block button is clicked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.onBlockClicked(() => handleBlock(blockShared));
    // ```
    ui.on_block_clicked(move || {
        // What: Handle the Block click with the captured record.
        // Why: Block's callback owns only this `Rc` clone and must not move
        // the record out of `attach`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handleBlock(blockShared);
        // ```
        handle_block(&block_shared);
    });
    // What: Share the record with the scope choice callback.
    // Why: Opening the scope list stops the countdown and shows that list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scopeShared = shared;
    // ```
    let scope_shared = Rc::clone(shared);
    // What: Register the scope choice button callback.
    // Why: Slint invokes it when that choice button is clicked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.onScopeClicked(() => handleScopeChoice(scopeShared));
    // ```
    ui.on_scope_clicked(move || {
        // What: Handle the scope choice click with the captured record.
        // Why: The scope choice callback owns only this `Rc` clone, one of
        // the several callbacks that share the same record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handleScopeChoice(scopeShared);
        // ```
        handle_scope_choice(&scope_shared);
    });
    // What: Share the record with the time choice callback.
    // Why: Opening the time list stops the countdown and shows that list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const timeShared = shared;
    // ```
    let time_shared = Rc::clone(shared);
    // What: Register the time choice button callback.
    // Why: Slint invokes it when that choice button is clicked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.onTimeClicked(() => handleTimeChoice(timeShared));
    // ```
    ui.on_time_clicked(move || {
        // What: Handle the time choice click with the captured record.
        // Why: The time choice callback owns only this `Rc` clone so the
        // record outlives the closure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handleTimeChoice(timeShared);
        // ```
        handle_time_choice(&time_shared);
    });
    // What: Share the record with Allow's pointer callback.
    // Why: Allow's pointer rest and arrival decide its readiness.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowPointerShared = shared;
    // ```
    let allow_pointer_shared = Rc::clone(shared);
    // What: Register the Allow pointer activity callback.
    // Why: Slint reports pointer moves and hover changes on the button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.onAllowPointer((inside, moving) => handlePointer(allowPointerShared, 'allow', inside, moving));
    // ```
    ui.on_allow_pointer(move |inside, moving| {
        // What: Update Allow's pointer rest from this activity.
        // Why: Readiness uses the stored arrival and rest time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handlePointer(allowPointerShared, 'allow', inside, moving);
        // ```
        handle_pointer(&allow_pointer_shared, ActionButton::Allow, inside, moving);
    });
    // What: Share the record with Block's pointer callback.
    // Why: Block's pointer rest and arrival decide its readiness.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blockPointerShared = shared;
    // ```
    let block_pointer_shared = Rc::clone(shared);
    // What: Register the Block pointer activity callback.
    // Why: Slint reports pointer moves and hover changes on the button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.onBlockPointer((inside, moving) => handlePointer(blockPointerShared, 'block', inside, moving));
    // ```
    ui.on_block_pointer(move |inside, moving| {
        // What: Update Block's pointer rest from this activity.
        // Why: Readiness uses the stored arrival and rest time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handlePointer(blockPointerShared, 'block', inside, moving);
        // ```
        handle_pointer(&block_pointer_shared, ActionButton::Block, inside, moving);
    });
    // What: Share the record with Allow's pointer-down callback.
    // Why: Touch and pen decide from the down-time and down-source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowDownShared = shared;
    // ```
    let allow_down_shared = Rc::clone(shared);
    // What: Register the Allow pointer-down callback.
    // Why: Slint passes whether the press came as a touch event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.onAllowPointerDown((fromTouch) => handlePointerDown(allowDownShared, 'allow', fromTouch));
    // ```
    ui.on_allow_pointer_down(move |from_touch| {
        // What: Record Allow's press with its device and origin.
        // Why: The click verdict reads the down-time at release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handlePointerDown(allowDownShared, 'allow', fromTouch);
        // ```
        handle_pointer_down(&allow_down_shared, ActionButton::Allow, from_touch);
    });
    // What: Share the record with Allow's pointer-up callback.
    // Why: A release ends the recorded press.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowUpShared = shared;
    // ```
    let allow_up_shared = Rc::clone(shared);
    // What: Register the Allow pointer-up callback.
    // Why: Slint reports the release after clicked has read the press.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.onAllowPointerUp(() => handlePointerEnd(allowUpShared, 'allow'));
    // ```
    ui.on_allow_pointer_up(move || {
        // What: Clear Allow's recorded press.
        // Why: Allow's pointer-up ends the press the earlier down recorded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handlePointerEnd(allowUpShared, 'allow');
        // ```
        handle_pointer_end(&allow_up_shared, ActionButton::Allow);
    });
    // What: Share the record with Allow's pointer-cancel callback.
    // Why: A cancelled contact must not leave a press behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowCancelShared = shared;
    // ```
    let allow_cancel_shared = Rc::clone(shared);
    // What: Register the Allow pointer-cancel callback.
    // Why: Slint reports a cancelled touch or mouse grab.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.onAllowPointerCancel(() => handlePointerEnd(allowCancelShared, 'allow'));
    // ```
    ui.on_allow_pointer_cancel(move || {
        // What: Clear Allow's recorded press.
        // Why: Allow's cancelled contact ended without a click.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handlePointerEnd(allowCancelShared, 'allow');
        // ```
        handle_pointer_end(&allow_cancel_shared, ActionButton::Allow);
    });
    // What: Share the record with Block's pointer-down callback.
    // Why: Touch and pen decide from the down-time and down-source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blockDownShared = shared;
    // ```
    let block_down_shared = Rc::clone(shared);
    // What: Register the Block pointer-down callback.
    // Why: Slint passes whether the press came as a touch event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.onBlockPointerDown((fromTouch) => handlePointerDown(blockDownShared, 'block', fromTouch));
    // ```
    ui.on_block_pointer_down(move |from_touch| {
        // What: Record Block's press with its device and origin.
        // Why: The click verdict reads the down-time at release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handlePointerDown(blockDownShared, 'block', fromTouch);
        // ```
        handle_pointer_down(&block_down_shared, ActionButton::Block, from_touch);
    });
    // What: Share the record with Block's pointer-up callback.
    // Why: A release ends the recorded press.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blockUpShared = shared;
    // ```
    let block_up_shared = Rc::clone(shared);
    // What: Register the Block pointer-up callback.
    // Why: Slint reports the release after clicked has read the press.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.onBlockPointerUp(() => handlePointerEnd(blockUpShared, 'block'));
    // ```
    ui.on_block_pointer_up(move || {
        // What: Clear Block's recorded press.
        // Why: Block's pointer-up ends the press the earlier down recorded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handlePointerEnd(blockUpShared, 'block');
        // ```
        handle_pointer_end(&block_up_shared, ActionButton::Block);
    });
    // What: Share the record with Block's pointer-cancel callback.
    // Why: A cancelled contact must not leave a press behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blockCancelShared = shared;
    // ```
    let block_cancel_shared = Rc::clone(shared);
    // What: Register the Block pointer-cancel callback.
    // Why: Slint reports a cancelled touch or mouse grab.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.onBlockPointerCancel(() => handlePointerEnd(blockCancelShared, 'block'));
    // ```
    ui.on_block_pointer_cancel(move || {
        // What: Clear Block's recorded press.
        // Why: Block's cancelled contact ended without a click.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handlePointerEnd(blockCancelShared, 'block');
        // ```
        handle_pointer_end(&block_cancel_shared, ActionButton::Block);
    });
    // What: Share the record with the window close request handler.
    // Why: Closing the window becomes the countdown's Block answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const closeShared = shared;
    // ```
    let close_shared = Rc::clone(shared);
    // What: Register the close request callback on the main window.
    // Why: Windows sends the close request and expects a hide or keep answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui.window().onCloseRequested(() => { handleClose(closeShared); return 'hide'; });
    // ```
    ui.window().on_close_requested(move || {
        // What: Record closing's Block answer and hide the list.
        // Why: The owner requires closing to count as the countdown's end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handleClose(closeShared);
        // ```
        handle_close(&close_shared);
        // What: Allow the window to hide after the answer is recorded.
        // Why: The event loop is stopping, and Windows may finish its close.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'hide';
        // ```
        return CloseRequestResponse::HideWindow;
    });
}

/// What:
///     `fn handle_pointer(shared, button, inside, moving)` records pointer activity on one action button.
/// Why:
///     Only hardware movement resting on the button may make its click count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handlePointer(shared: Shared, button: ActionButton, inside: boolean, moving: boolean): void
/// ```
fn handle_pointer(
    shared: &Shared,
    button: ActionButton,
    inside: bool,
    moving: bool,
) {
    // What: Read Windows' classification of the message causing this pointer activity.
    // Why: Only hardware movement may satisfy the pointer arrival rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = currentClickSource();
    // ```
    let source = current_click_source();
    // What: Check whether the real cursor position actually changed.
    // Why: Slint sends a synthetic move after a click release at the same position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moved = moving && shared.pointerActivityChangedPosition();
    // ```
    let position_changed = shared.pointer_activity_changed_position();
    let moved = moving && position_changed;
    // What: Update the chosen button's pointer rest and arrival.
    // Why: Moving resets the rest and leaving clears it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shared.recordPointer(button, inside, moved, source);
    // ```
    shared.record_pointer(button, inside, moved, source);
    // What: Repaint the quiet readiness appearance.
    // Why: The person sees when an action click may count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishReadiness(shared);
    // ```
    publish_readiness(shared);
}

/// What:
///     `fn handle_pointer_down(shared, button, from_touch_event)` records one button's press.
/// Why:
///     Touch and pen verdicts need the moment and origin of the contact down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handlePointerDown(shared: Shared, button: ActionButton, fromTouch: boolean): void
/// ```
fn handle_pointer_down(
    shared: &Shared,
    button: ActionButton,
    from_touch_event: bool,
) {
    // What: Read Windows' source for the press message.
    // Why: The press origin and device decide direct contact and permission.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = currentClickSource();
    // ```
    let source = current_click_source();
    // What: Store the press entry for this button.
    // Why: The click callback later reads its down-time and origin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shared.recordPress(button, source, fromTouch);
    // ```
    shared.record_press(button, source, from_touch_event);
    // What: Repaint the quiet readiness look.
    // Why: Touch and pen do not create a hover rest, so the look stays settled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishReadiness(shared);
    // ```
    publish_readiness(shared);
}

/// What:
///     `fn handle_pointer_end(shared, button)` clears one button's recorded press.
/// Why:
///     A release or cancel ends the contact and leaves no stale down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handlePointerEnd(shared: Shared, button: ActionButton): void
/// ```
fn handle_pointer_end(
    shared: &Shared,
    button: ActionButton,
) {
    // What: Clear the stored press.
    // Why: The next click must record its own down-time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shared.clearPress(button);
    // ```
    shared.clear_press(button);
    // What: Repaint the quiet readiness look.
    // Why: The look follows the current pointer and window state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishReadiness(shared);
    // ```
    publish_readiness(shared);
}

/// What:
///     `fn handle_allow(shared: &Shared)` turns a ready Allow click into an answer.
/// Why:
///     A HARDWARE click is a person's answer;
///     any other click is marked as needing Windows' permission window,
///     and a click before the button is ready is ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleAllow(shared: Shared): void
/// ```
fn handle_allow(shared: &Shared) {
    // What: Ask Windows where this Allow click came from before any other work.
    // Why: The source belongs to the message currently being dispatched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = currentClickSource();
    // ```
    let source = current_click_source();
    // What: Ask the guard whether Allow takes this click and for whom.
    // Why: Touch and pen need only the settle while mouse and touchpad need the pointer rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = shared.buttonVerdict('allow', Instant.now(), source);
    // ```
    let verdict = shared.button_verdict(ActionButton::Allow, Instant::now(), source);
    // What: Read the author origin from the verdict or ignore the click.
    // Why: An ignored click leaves the window open and an answer carries the right author.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hardware = matchVerdict(verdict); if (hardware === undefined) return;
    // ```
    let hardware = match verdict {
        // What: Ignore the click while Allow is not ready.
        // Why: The window stays open for a real, deliberate click.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ClickVerdict.Ignore => return
        // ```
        ClickVerdict::Ignore => return,
        // What: Use the verdict's hardware origin for the author.
        // Why: For Allow, a hardware click becomes a person and another origin needs permission.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ClickVerdict.Answer { hardware } => hardware
        // ```
        ClickVerdict::Answer {
            hardware,
        } => hardware,
    };
    // What: Pair the click's device with the verdict's author origin.
    // Why: PromptState turns the hardware flag into person or needs-permission.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answerSource = { device: source.device, hardware };
    // ```
    let answer_source = ClickSource {
        device: source.device,
        hardware,
    };
    // What: Build the answer from the current scope and duration.
    // Why: The click applies what the buttons show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = shared.prompt.allow(answerSource);
    // ```
    let answer = {
        // What: Borrow the prompt state for the answer build.
        // Why: The borrow ends before the answer slot is updated.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = shared.prompt.borrow();
        // ```
        let state = shared.prompt.borrow();
        // What: Build the Allow answer with the click's author mark.
        // Why: A non-hardware click becomes a needs-permission answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return state.allow(answerSource);
        // ```
        state.allow(answer_source)
    };
    // What: Record Allow's answer and stop the event loop.
    // Why: The question is finished by the Allow click.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // finish(shared, answer);
    // ```
    finish(shared, answer);
}

/// What:
///     `fn handle_block(shared: &Shared)` turns a Block click into an answer.
/// Why:
///     Block follows the same hardware-only person rule as Allow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleBlock(shared: Shared): void
/// ```
fn handle_block(shared: &Shared) {
    // What: Ask Windows where this Block click came from before any other work.
    // Why: Only a HARDWARE click may count as the person's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = currentClickSource();
    // ```
    let source = current_click_source();
    // What: Ask the guard whether Block takes this click and for whom.
    // Why: Touch and pen need only the settle while mouse and touchpad need the pointer rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = shared.buttonVerdict('block', Instant.now(), source);
    // ```
    let verdict = shared.button_verdict(ActionButton::Block, Instant::now(), source);
    // What: Read the author origin from the verdict or ignore the click.
    // Why: An ignored click leaves the window open and an answer carries the right author.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hardware = matchVerdict(verdict); if (hardware === undefined) return;
    // ```
    let hardware = match verdict {
        // What: Ignore the click while Block is not ready.
        // Why: The window stays open for a real, deliberate click.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ClickVerdict.Ignore => return
        // ```
        ClickVerdict::Ignore => return,
        // What: Use the verdict's hardware origin for the author.
        // Why: For Block, a hardware click becomes a person and another origin needs permission.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ClickVerdict.Answer { hardware } => hardware
        // ```
        ClickVerdict::Answer {
            hardware,
        } => hardware,
    };
    // What: Pair the click's device with the verdict's author origin.
    // Why: PromptState turns the hardware flag into person or needs-permission.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answerSource = { device: source.device, hardware };
    // ```
    let answer_source = ClickSource {
        device: source.device,
        hardware,
    };
    // What: Build the Block answer from the current scope and duration.
    // Why: The click applies what the buttons show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = shared.prompt.block(answerSource);
    // ```
    let answer = {
        // What: Borrow the prompt state for the answer build.
        // Why: The borrow ends before the answer slot is updated.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = shared.prompt.borrow();
        // ```
        let state = shared.prompt.borrow();
        // What: Build the Block answer with the click's author mark.
        // Why: A non-hardware click becomes a needs-permission answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return state.block(answerSource);
        // ```
        state.block(answer_source)
    };
    // What: Record Block's answer and stop the event loop.
    // Why: The question is finished by the Block click.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // finish(shared, answer);
    // ```
    finish(shared, answer);
}

/// What:
///     `fn handle_scope_choice(shared: &Rc<Shared>)` opens or closes the scope list
///     when a HARDWARE click lands on that choice button.
/// Why:
///     Opening a choice stops the countdown,
///     and synthetic clicks must not open it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleScopeChoice(shared: Shared): void
/// ```
fn handle_scope_choice(shared: &Rc<Shared>) {
    // What: Ask Windows where this scope choice click came from before any other work.
    // Why: The choice buttons also accept only HARDWARE clicks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = currentClickSource();
    // ```
    let source = current_click_source();
    // What: Ignore a non-hardware click on the choice button.
    // Why: An injected click must not change what the answer covers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (source !== 'hardware') return;
    // ```
    if !crate::click_guard::list_choice_accepts(source) {
        // What: Leave the choices closed for any other source.
        // Why: The owner permits only HARDWARE clicks for the choices.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What: Toggle the scope list and stop the countdown for good.
    // Why: Opening either choice is the owner's rule for cancelling the timer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shared.prompt.openScopeList();
    // ```
    {
        // What: Borrow the prompt state mutably for the toggle.
        // Why: Opening changes the open-list marker and the countdown flag.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = shared.prompt.borrowMut();
        // ```
        let mut state = shared.prompt.borrow_mut();
        // What: Toggle the scope list open or closed.
        // Why: Clicking the same choice again closes its list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // state.openScopeList();
        // ```
        state.open_scope_list();
    }
    // What: Show or hide the list window to match the state.
    // Why: The list appears under its choice button when open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // syncList(shared);
    // ```
    sync_list(shared);
    // What: Republish the prompt labels and pointer readiness.
    // Why: A stopped countdown changes the Block label and opening or closing a list changes pointer presence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishPrompt(shared); publishReadiness(shared);
    // ```
    publish_prompt(shared);
    // What: Refresh both action looks after the list changed visibility.
    // Why: A list over or just closed over a button must reconcile its pointer rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishReadiness(shared);
    // ```
    publish_readiness(shared);
}

/// What:
///     `fn handle_time_choice(shared: &Rc<Shared>)` opens or closes the time list
///     when a HARDWARE click lands on that choice button.
/// Why:
///     The time choice behaves like the scope choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleTimeChoice(shared: Shared): void
/// ```
fn handle_time_choice(shared: &Rc<Shared>) {
    // What: Ask Windows where this time choice click came from before any other work.
    // Why: The time choice also accepts only HARDWARE clicks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = currentClickSource();
    // ```
    let source = current_click_source();
    // What: Ignore a non-hardware click on the time choice button.
    // Why: An injected click must not change the answer's lifetime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (source !== 'hardware') return;
    // ```
    if !crate::click_guard::list_choice_accepts(source) {
        // What: Leave the time list closed for any other source.
        // Why: The owner permits only HARDWARE clicks for the choices.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What: Toggle the time list and stop the countdown for good.
    // Why: Opening either choice cancels the countdown permanently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shared.prompt.openTimeList();
    // ```
    {
        // What: Borrow the prompt state mutably for the toggle.
        // Why: Opening changes the open-list marker and the countdown flag.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = shared.prompt.borrowMut();
        // ```
        let mut state = shared.prompt.borrow_mut();
        // What: Toggle the time list open or closed.
        // Why: Clicking the same choice again closes its list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // state.openTimeList();
        // ```
        state.open_time_list();
    }
    // What: Show or hide the list window to match the state.
    // Why: The time rows appear under the time choice button when open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // syncList(shared);
    // ```
    sync_list(shared);
    // What: Republish the prompt labels and pointer readiness.
    // Why: The frozen countdown number stays visible and a closing list changes pointer presence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishPrompt(shared); publishReadiness(shared);
    // ```
    publish_prompt(shared);
    // What: Refresh both action looks after the list changed visibility.
    // Why: A list over or just closed over a button must reconcile its pointer rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishReadiness(shared);
    // ```
    publish_readiness(shared);
}

/// What:
///     `fn handle_close(shared: &Shared)` turns closing the window into the countdown's Block answer.
/// Why:
///     The owner requires closing to count as the countdown's end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleClose(shared: Shared): void
/// ```
fn handle_close(shared: &Shared) {
    // What: Build the Block answer with the shown duration and scope.
    // Why: Closing is the countdown's end, not a person's button choice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = shared.prompt.close();
    // ```
    let answer = {
        // What: Borrow the state for the close answer build.
        // Why: The borrow ends before the answer slot is written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = shared.prompt.borrow();
        // ```
        let state = shared.prompt.borrow();
        // What: Build the countdown's Block answer.
        // Why: It carries the currently shown time and scope.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return state.close();
        // ```
        state.close()
    };
    // What: Record closing's answer and stop the event loop.
    // Why: The window may finish closing after this.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // finish(shared, answer);
    // ```
    finish_shared(shared, answer);
}

/// What:
///     `fn handle_tick(shared: &Rc<Shared>)` advances the countdown by one second.
/// Why:
///     The one-second timer calls this;
///     reaching zero answers Block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleTick(shared: Shared): void
/// ```
pub(crate) fn handle_tick(shared: &Rc<Shared>) {
    // What: Advance the countdown and capture any answer it produced.
    // Why: The tick both updates the number and may finish the question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = shared.prompt.tick();
    // ```
    let answer = {
        // What: Borrow the state mutably for the tick.
        // Why: Ticking decrements the remaining seconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = shared.prompt.borrowMut();
        // ```
        let mut state = shared.prompt.borrow_mut();
        // What: Take one second and return any finished answer.
        // Why: Zero produces the countdown's Block answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return state.tick();
        // ```
        state.tick()
    };
    // What: Update the Block button's visible number.
    // Why: The countdown is shown in the button label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishBlock(shared);
    // ```
    publish_block(shared);
    // What: Re-read the Windows app-theme setting.
    // Why: The person can switch Windows between light and dark while the pop-up
    //      is on screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dark = systemDarkMode();
    // ```
    let dark = system_dark_mode();
    // What: Repaint both windows when the setting changed.
    // Why: The windows must follow Windows' light or dark mode within one tick.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (dark !== shared.dark.value) { shared.dark.value = dark; publishTheme(shared); }
    // ```
    if dark != shared.dark.get() {
        // What: Store the new setting on the shared record.
        // Why: The next tick and new list windows read the same value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // shared.dark.value = dark;
        // ```
        shared.dark.set(dark);
        // What: Apply the new setting to the main and list windows.
        // Why: Both windows pick their dark or light colors from this flag.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // publishTheme(shared);
        // ```
        publish_theme(shared);
    }
    // What: Finish the question when the countdown answered.
    // Why: At zero the window stops with a Block answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer) finish(shared, answer);
    // ```
    if let Some(finished) = answer {
        // What: Record the countdown's answer and stop the event loop.
        // Why: The question is resolved by the countdown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // finish(shared, finished);
        // ```
        finish(shared, finished);
    }
}

/// What:
///     `fn finish_shared(shared: &Shared, answer: Answer)` stores the one answer if none is stored yet,
///     hides the list and stops the event loop.
/// Why:
///     Two paths (the timer and a late click) could race;
///     the first answer wins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finish(shared: Shared, answer: Answer): void
/// ```
fn finish_shared(
    shared: &Shared,
    answer: Answer,
) {
    // What: Check whether an answer is already stored.
    // Why: A second finish must not overwrite the first answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (shared.answer.value !== null) return;
    // ```
    {
        // What: Borrow the answer slot mutably for the check and store.
        // Why: The slot is a single cell shared by all callbacks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = shared.answer.borrowMut();
        // ```
        let mut slot = shared.answer.borrow_mut();
        // What: Return early when an answer already exists.
        // Why: One question gives back exactly one answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (slot.isSome()) return;
        // ```
        if slot.is_some() {
            // What: Leave the existing answer untouched.
            // Why: The first finishing path wins.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What: Store this finish path's answer.
        // Why: The event loop's end reads it for standard output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // slot.value = answer;
        // ```
        *slot = Some(answer);
    }
    // What: Hide the choice list window before stopping.
    // Why: No helper window should remain visible while the process exits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hideList(shared);
    // ```
    hide_list(shared);
    // What: Stop the Slint event loop.
    // Why: The answer is known and standard output writes next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // slint.quitEventLoop();
    // ```
    if let Err(error) = slint::quit_event_loop() {
        // What: Report a failure to stop the event loop.
        // Why: The process still exits after the loop returns its error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(error);
        // ```
        let detail = error.to_string();
        let line = pop_up_text::stderr_line(&pop_up_text::event_loop_stop_error(&detail));
        eprintln!("{line}");
    }
}

/// What:
///     `fn finish(shared: &Shared, answer: Answer)` is the shared finisher used by
///     click callbacks that do not need the `Rc` wrapper.
/// Why:
///     Allow,
///     Block and close all take `&Shared`,
///     while the timer callback shares the same finisher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finish(shared: Shared, answer: Answer): void { finishShared(shared, answer); }
/// ```
fn finish(
    shared: &Shared,
    answer: Answer,
) {
    // What: Delegate to the shared finisher.
    // Why: One function owns the first-answer-wins and quit rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // finishShared(shared, answer);
    // ```
    finish_shared(shared, answer);
}
