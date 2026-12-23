//! What:
//!     Creates,
//!     shows,
//!     positions and hides the choice list window and turns its hardware row clicks into state changes.
//! Why:
//!     The two lists are separate never-active windows so they work while the main
//!     window cannot take the keyboard or become active.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function syncList(shared: Shared): void;
//! function hideList(shared: Shared): void;
//! ```

/// Import a duration for the deferred placement retry.
/// What:
///     `std::time::Duration` is a span of time;
/// `from_millis(10)` makes a short wait for the newly shown window to exist.
/// Why:
///     Slint creates a newly shown window on the next event-loop turn,
/// so its Win32 style and position are applied on a short timer afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Duration } from 'node:timers';
/// ```
use std::time::Duration;

/// Import `Rc` for sharing the application state with the list callback.
/// What:
///     `std::rc::Rc` is a single-threaded reference-counted pointer.
/// Why:
///     The Slint click callback must own a handle to the same shared state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a ref-counted shared object
/// ```
use std::rc::Rc;

/// Import Slint's component and model helpers.
/// What:
///     `ComponentHandle` shows and hides a component,
/// `ModelRc` wraps a model for a Slint property,
/// `SharedString` is Slint's reference-counted string,
///     `Timer` schedules the deferred placement,
/// and `VecModel` turns a Rust vector into a Slint list model.
/// Why:
///     The list window's items property takes a model of strings,
/// and its style is applied after Slint creates the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentHandle, ModelRc, SharedString, Timer, VecModel } from 'slint';
/// ```
use slint::{
    ComponentHandle,
    ModelRc,
    SharedString,
    Timer,
    VecModel,
};

/// Import the duration choices for the time list.
/// What:
///     `crate::answer::DurationOption` holds the eight ordered lifetimes and their labels.
/// Why:
///     The time list rows are built from its fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DurationOption } from './answer';
/// ```
use crate::answer::DurationOption;

/// Import the click-source check.
/// What:
///     `crate::input_source` gives the current click source.
/// Why:
///     A non-hardware click on a list row must not change the selection while a hardware touch tap does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { current_click_source } from './input_source';
/// ```
use crate::input_source::current_click_source;

/// Import the shared logical geometry.
/// What:
///     `crate::layout` holds the choice button positions,
/// the list row height and the position arithmetic.
/// Why:
///     The list window anchors to the choice button that opened it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ListAnchor, CHOICE_HEIGHT, CHOICE_ROW_Y, LIST_GAP, SCOPE_CHOICE_WIDTH, SCOPE_CHOICE_X, SCREEN_MARGIN, TIME_CHOICE_WIDTH, TIME_CHOICE_X, list_height_logical, list_position } from './layout';
/// ```
use crate::layout::{
    CHOICE_HEIGHT,
    CHOICE_ROW_Y,
    LIST_GAP,
    ListAnchor,
    SCOPE_CHOICE_WIDTH,
    SCOPE_CHOICE_X,
    SCREEN_MARGIN,
    TIME_CHOICE_WIDTH,
    TIME_CHOICE_X,
    list_height_logical,
    list_position,
};

/// Import the prompt state names used while building a list.
/// What:
///     `crate::prompt_state` holds `ListKind`,
/// `ScopeChoice` and the scope label helper.
/// Why:
///     The row labels,
/// selected row and pick action all come from these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ListKind, ScopeChoice, scope_choice_label } from './prompt_state';
/// ```
use crate::prompt_state::{
    ListKind,
    scope_choice_label,
};

/// Import the generated list window type.
/// What:
///     `crate::app::ChoiceList` is the compiled Slint list window component.
/// Why:
///     This module creates,
/// shows and hides that component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChoiceList } from './app';
/// ```
use crate::app::ChoiceList;

/// Import the property publishers for after a list pick.
/// What:
///     `crate::app::props::publish_prompt` updates the choice button labels,
///     and `publish_readiness` updates the action buttons' pointer rests.
/// Why:
///     Picking a row changes the shown choices and hiding the list can leave the pointer over an action button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { publish_prompt, publish_readiness } from './app_props';
/// ```
use crate::app::props::{
    publish_prompt,
    publish_readiness,
};

/// Import the shared application record.
/// What:
///     `crate::app::shared::Shared` holds the windows,
/// prompt state and answer slot.
/// Why:
///     This module reads the state and stores the created list window there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shared } from './shared';
/// ```
use crate::app::shared::Shared;

/// Import the choice-list failure sentences from rule core.
/// What:
///     `wfwc_rule_core::pop_up_text` holds the choice-list failure sentences
///     and the `stderr_line` helper that wraps each one for standard error.
/// Why:
///     `sync_list` and `pick_row` print these sentences when creating,
///     showing,
///     styling or hiding the list fails,
///     so the list's errors read in the same voice as the rest of the pop-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popUpText from 'wfwc-rule-core/pop-up-text';
/// ```
use wfwc_rule_core::pop_up_text;

/// Import the Win32 placement helpers for helper windows.
/// What:
///     `crate::window_placement` gives the work area,
/// the list placement call and the hide order reset.
/// Why:
///     The list window needs the same never-activate style and topmost placement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hide_topmost, place_list_window, work_area } from './window_placement';
/// ```
use crate::window_placement::{
    hide_topmost,
    place_list_window,
    work_area,
};

/// What:
///     `fn sync_list(shared: &Rc<Shared>)` shows the open list at its button or hides the list when no choice is open.
/// Why:
///     Every choice button click and list row click updates the list window through this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function syncList(shared: Shared): void
/// ```
pub(crate) fn sync_list(shared: &Rc<Shared>) {
    // What: Read which list the state wants open.
    // Why: The state machine owns the open-versus-closed rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = shared.prompt.openList();
    // ```
    let kind = {
        // What: Borrow the state for the one value read.
        // Why: The borrow ends before the window work below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = shared.prompt.borrow();
        // ```
        let state = shared.prompt.borrow();
        // What: Copy the optional list kind out of the state.
        // Why: ListKind is Copy and small.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return state.openList();
        // ```
        state.open_list()
    };
    // What: Hide the list when the state closed it.
    // Why: Clicking the same choice again or picking a row closes the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (kind === undefined) { hideList(shared); return; }
    // ```
    let Some(open_kind) = kind else {
        // What: Hide the list window and return.
        // Why: No list is open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hideList(shared);
        // ```
        hide_list(shared);
        // What: Finish without showing a list.
        // Why: The caller's state is already consistent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    };
    // What: Show the open list at the anchor of its choice button.
    // Why: Its rows must be visible and on screen under the never-active condition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // show_list(shared, openKind);
    // ```
    if !show_list(shared, open_kind) {
        // What: Report a list-show failure on standard error.
        // Why: A window that cannot show leaves the question answerable by buttons.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error('wfwc-popup: cannot show the choice list');
        // ```
        let line = pop_up_text::stderr_line(pop_up_text::choice_list_show_failed());
        eprintln!("{line}");
    }
}

/// What:
///     `fn hide_list(shared: &Rc<Shared>)` hides the list window when it exists.
/// Why:
///     After a pick,
///     a toggle or closing the main window the list must disappear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hideList(shared: Shared): void
/// ```
pub(crate) fn hide_list(shared: &Shared) {
    // What: Clone the stored list handle, if one was ever created.
    // Why: Hiding must release the `RefCell` borrow before calling Slint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list = shared.list.value;
    // ```
    let existing = shared.list.borrow().clone();
    // What: Hide the list only when it exists.
    // Why: A question answered without opening a list has no list window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (list) { ... }
    // ```
    if let Some(list) = existing {
        // What: Clear the window's topmost slot before hiding it.
        // Why: A hidden helper must not hold topmost priority.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hide_topmost(shared.listTitle);
        // ```
        hide_topmost(&shared.list_title);
        // What: Ask Slint to hide the list window.
        // Why: The row list leaves the screen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // list.hide();
        // ```
        if let Err(error) = list.hide() {
            // What: Report the hide failure on standard error.
            // Why: The pop-up still works; the log records the unexpected state.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(error);
            // ```
            let detail = error.to_string();
            let line = pop_up_text::stderr_line(&pop_up_text::choice_list_hide_error(&detail));
            eprintln!("{line}");
        }
    }
}

/// What:
///     `fn ensure_list(shared: &Rc<Shared>) -> Option<ChoiceList>` returns the list window,
///     creating and wiring it on first use.
/// Why:
///     Creating the second window only when a choice opens keeps start-up lean,
///     and its row callback is attached exactly once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureList(shared: Shared): ChoiceList | undefined
/// ```
fn ensure_list(shared: &Rc<Shared>) -> Option<Rc<ChoiceList>> {
    // What: Clone the stored list handle to see if it already exists.
    // Why: The borrow must end before storing a new one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const existing = shared.list.value;
    // ```
    let existing = shared.list.borrow().clone();
    // What: Return the existing list window when there is one.
    // Why: Reuse avoids creating a second never-active window per click.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (existing) return existing;
    // ```
    if let Some(found) = existing {
        // What: Hand back the already-wired list component.
        // Why: Its callback and title are already set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return found;
        // ```
        return Some(found);
    }
    // What: Create the list window component for the first time.
    // Why: Slint needs a component instance before it can show rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = ChoiceList.new();
    // ```
    let created = match ChoiceList::new() {
        // What: Keep the newly created component.
        // Why: It is configured and stored next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(value) => value
        // ```
        Ok(value) => value,
        // What: Report a creation failure and return none.
        // Why: The main window still works without the list window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(error) => { console.error(error); return undefined; }
        // ```
        Err(error) => {
            // What: Print why the list window could not be created.
            // Why: The service log records the platform problem.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(error);
            // ```
            let detail = error.to_string();
            let line = pop_up_text::stderr_line(&pop_up_text::choice_list_create_error(&detail));
            eprintln!("{line}");
            // What: Return no list window.
            // Why: The caller skips showing it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
    };
    // What: Set the unique title Win32 placement searches for.
    // Why: Both windows need distinct titles with the same process number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // created.windowTitle = shared.listTitle;
    // ```
    created.set_window_title(shared.list_title.clone().into());
    // What: Give the list the current Windows dark or light mode.
    // Why: A list opened after a theme change must start in the current colors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // created.set_dark(shared.dark.value);
    // ```
    created.set_dark(shared.dark.get());
    // What: Share the application record with the row click callback.
    // Why: The callback needs the same state machine and answer slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sharedForClick = shared;
    // ```
    let click_shared = Rc::clone(shared);
    // What: Attach the row click handler.
    // Why: A hardware click on a row selects that row; other clicks are ignored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // created.onItemClicked(index => handleItemClicked(sharedForClick, index));
    // ```
    created.on_item_clicked(move |index| {
        // What: Handle the row click with the captured shared record.
        // Why: The index is the row number Slint reported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handleItemClicked(clickShared, index);
        // ```
        handle_item_clicked(&click_shared, index);
    });
    // What: Wrap the component in a reference-counted handle.
    // Why: Slint's generated component is not Clone, and several paths need it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const createdHandle = created;
    // ```
    let created_handle = Rc::new(created);
    // What: Store the created component in the shared record.
    // Why: Later show, hide and switch calls reuse this instance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shared.list.value = createdHandle;
    // ```
    *shared.list.borrow_mut() = Some(Rc::clone(&created_handle));
    // What: Return the configured list component.
    // Why: The caller shows and positions it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return createdHandle;
    // ```
    return Some(created_handle);
}

/// What:
///     `fn show_list(shared: &Rc<Shared>, kind: ListKind) -> bool` fills,
///     shows and positions the choice list window for one of the two choices.
/// Why:
///     Both lists use one window with different item strings,
///     widths and anchors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showList(shared: Shared, kind: ListKind): boolean
/// ```
fn show_list(
    shared: &Rc<Shared>,
    kind: ListKind,
) -> bool {
    // What: Get or create the list window component.
    // Why: The rows live in this component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list = ensureList(shared);
    // ```
    let found = ensure_list(shared);
    // What: Return false when no list component could be made.
    // Why: The caller reports the failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!found) return false;
    // ```
    let list = match found {
        // What: Use the live list component.
        // Why: Its properties and show call follow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(value) => value
        // ```
        Some(value) => value,
        // What: Return false when creation failed.
        // Why: There is no window to show.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return false
        // ```
        None => return false,
    };
    // What: Upgrade the main window to read its scale factor.
    // Why: Logical button positions scale to physical pixels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const main = shared.popup.upgrade(); if (!main) return false;
    // ```
    let main = match shared.popup.upgrade() {
        // What: Use the live main window handle.
        // Why: Its window reports the active scale factor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(handle) => handle
        // ```
        Some(handle) => handle,
        // What: Return false when the main window is gone.
        // Why: There is no anchor to place the list against.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return false
        // ```
        None => return false,
    };
    // What: Read the active scale factor as a float.
    // Why: Every logical coordinate multiplies by it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scale = main.window().scale_factor;
    // ```
    let scale = main.window().scale_factor();
    // What: Copy the placed main window rectangle.
    // Why: The list anchor is relative to the main window's physical corner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mainRect = shared.mainRect.value;
    // ```
    let placed_rect = *shared.main_rect.borrow();
    // What: Return false when the main window was not placed.
    // Why: Without its rectangle the list cannot anchor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!mainRect) return false;
    // ```
    let main_rect = match placed_rect {
        // What: Use the recorded physical rectangle.
        // Why: The anchor calculation starts from its top-left corner.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(value) => value
        // ```
        Some(value) => value,
        // What: Return false when no rectangle exists.
        // Why: The main window placement failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return false
        // ```
        None => return false,
    };
    // What: Read the work area the list window is clamped inside.
    // Why: The list stays inside the area above the taskbar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const work = workArea(); if (!work) return false;
    // ```
    let work = match work_area() {
        // What: Use the work area rectangle.
        // Why: Placement clamps against its edges.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(value) => value
        // ```
        Some(value) => value,
        // What: Return false when the work area cannot be read.
        // Why: Placement cannot clamp without it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return false
        // ```
        None => return false,
    };
    // What: Collect the row strings and selected row for this list kind.
    // Why: The same list window paints either the scope choices or the times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { items, selected } = buildRows(shared, kind);
    // ```
    let row_data = {
        // What: Borrow the prompt state for the row data.
        // Why: The borrow ends before setting Slint properties.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = shared.prompt.borrow();
        // ```
        let state = shared.prompt.borrow();
        // What: Choose the scope rows or the time rows.
        // Why: Each choice list shows its own fixed labels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (kind) { ... }
        // ```
        match kind {
            // What: Build the scope list from the question's available scopes.
            // Why: Every outgoing question sees all three scope choices.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'scope': ...
            // ```
            ListKind::Scope => {
                // What: Read the allowed scope choices in list order.
                // Why: The rows match the available order.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const choices = state.availableScopes();
                // ```
                let choices = state.available_scopes();
                // What: Map each scope choice to its fixed label string.
                // Why: Slint list models carry strings.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const items = choices.map(c => SharedString.from(scopeChoiceLabel(c)));
                // ```
                let items: Vec<SharedString> = choices
                    .iter()
                    .map(|choice| {
                        return SharedString::from(scope_choice_label(
                            *choice,
                            &state.question().connection,
                        ));
                    })
                    .collect();
                // What: Find the row index of the selected scope.
                // Why: The list highlights the current choice.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const selected = choices.indexOf(state.scopeChoice());
                // ```
                let selected = choices
                    .iter()
                    .position(|choice| return *choice == state.scope_choice())
                    .unwrap_or(0);
                // What: Hand back the scope rows and selected index.
                // Why: The caller sets the Slint model and highlight.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { items, selected };
                // ```
                (items, selected)
            }
            // What: Build the time list from the fixed duration order.
            // Why: All eight lifetimes always appear in the owner's order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'time': ...
            // ```
            ListKind::Time => {
                // What: Map every duration option to its display label.
                // Why: The rows read the owner's exact words.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const items = DurationOption.ALL.map(d => SharedString.from(d.label()));
                // ```
                let items: Vec<SharedString> = DurationOption::ALL
                    .iter()
                    .map(|option| return SharedString::from(option.label()))
                    .collect();
                // What: Find the row index of the selected duration.
                // Why: The list highlights the current lifetime.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const selected = DurationOption.ALL.indexOf(state.duration());
                // ```
                let selected = DurationOption::ALL
                    .iter()
                    .position(|option| return *option == state.duration())
                    .unwrap_or(0);
                // What: Hand back the time rows and selected index.
                // Why: The caller sets the Slint model and highlight.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { items, selected };
                // ```
                (items, selected)
            }
        }
    };
    // What: Convert the selected row number into Slint's 32-bit integer.
    // Why: The component's selected-index property is an `int`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selectedIndex = rowData.selected;
    // ```
    let selected_index = i32::try_from(row_data.1).unwrap_or_default();
    // What: Choose the logical list width matching its choice button.
    // Why: The rows line up with the button that opened them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listWidth = kind === 'scope' ? 206 : 194;
    // ```
    let list_width = match kind {
        // What: Use the scope choice's width for the scope list.
        // Why: Its rows align with that button.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ListKind::Scope => SCOPE_CHOICE_WIDTH as f32
        // ```
        ListKind::Scope => SCOPE_CHOICE_WIDTH as f32,
        // What: Use the time choice's width for the time list.
        // Why: Its rows align with that button.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ListKind::Time => TIME_CHOICE_WIDTH as f32
        // ```
        ListKind::Time => TIME_CHOICE_WIDTH as f32,
    };
    // What: Convert the screen margin and gap to physical pixels.
    // Why: The layout arithmetic works in physical pixels at any scaling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marginPx = Math.round(12 * scale);
    // ```
    let margin_px = (SCREEN_MARGIN as f32 * scale).round() as i32;
    // What: Compute the physical gap between button and list.
    // Why: The list reads as attached at every scaling level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gapPx = Math.round(4 * scale);
    // ```
    let gap_px = (LIST_GAP as f32 * scale).round() as i32;
    // What: Compute the logical height allowed by the work area.
    // Why: At high scaling eight rows are taller than the screen, so the list caps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const available = work.height() - 2 * marginPx;
    // const maxLogical = Math.max(0, Math.floor(available / scale));
    // ```
    let available_phys = work.height() - 2 * margin_px;
    // What: Convert the available physical height to logical pixels.
    // Why: The list's Slint height property is in logical pixels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let maxLogical = Math.floor(available / scale);
    // ```
    let mut max_logical = (available_phys as f32 / scale).floor() as i32;
    // What: Keep the maximum height nonnegative.
    // Why: A tiny work area must not produce a negative list height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (maxLogical < 0) maxLogical = 0;
    // ```
    if max_logical < 0 {
        // What: Clamp the maximum logical height to zero.
        // Why: The list height helper then applies its one-row floor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // maxLogical = 0;
        // ```
        max_logical = 0;
    }
    // What: Compute the capped logical list height from the row count.
    // Why: All rows show at ordinary scaling and scrolling takes over when capped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listHeight = listHeightLogical(rowData.items.length, maxLogical);
    // ```
    let list_height = list_height_logical(row_data.0.len(), max_logical);
    // What: Give the list window its rows, highlight, width and height.
    // Why: Slint lays out the rows from these properties before showing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // list.items = ModelRc.new(VecModel.from(rowData.items));
    // ```
    let model = ModelRc::new(VecModel::from(row_data.0));
    // What: Set the list window's properties before showing it.
    // Why: The first painted frame must already have the right size and rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // list.items = model; list.selectedIndex = selectedIndex; list.listWidth = listWidth; list.listHeight = listHeight;
    // ```
    list.set_items(model);
    list.set_selected_index(selected_index);
    list.set_list_width(list_width);
    list.set_list_height(list_height as f32);
    // What: Find this list's choice button's logical left edge.
    // Why: The list aligns to the button that opened it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const choiceX = kind === 'scope' ? SCOPE_CHOICE_X : TIME_CHOICE_X;
    // ```
    let choice_x = match kind {
        // What: Use the scope button's left edge for the scope list.
        // Why: The two lists anchor to different buttons.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ListKind::Scope => SCOPE_CHOICE_X
        // ```
        ListKind::Scope => SCOPE_CHOICE_X,
        // What: Use the time button's left edge for the time list.
        // Why: Its rows align under the time choice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ListKind::Time => TIME_CHOICE_X
        // ```
        ListKind::Time => TIME_CHOICE_X,
    };
    // What: Convert the button's anchor into physical screen pixels.
    // Why: The pure list placement works on physical screen rectangles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anchor = { left: mainRect.left + Math.round(choiceX * scale), top: mainRect.top + Math.round(CHOICE_ROW_Y * scale), bottom: ... };
    // ```
    let anchor_left = main_rect.left + (choice_x as f32 * scale).round() as i32;
    // What: Convert the choice row's top edge to physical pixels.
    // Why: The list prefers to open above this edge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anchorTop = mainRect.top + Math.round(CHOICE_ROW_Y * scale);
    // ```
    let anchor_top = main_rect.top + ((CHOICE_ROW_Y as f32) * scale).round() as i32;
    // What: Convert the choice button's bottom edge to physical pixels.
    // Why: The below fallback starts under this edge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anchorBottom = anchorTop + Math.round(CHOICE_HEIGHT * scale);
    // ```
    let anchor_bottom = anchor_top + ((CHOICE_HEIGHT as f32) * scale).round() as i32;
    // What: Build the anchor record for the pure placement helper.
    // Why: The helper chooses above, below or clamped position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anchor = { left: anchorLeft, top: anchorTop, bottom: anchorBottom };
    // ```
    let anchor = ListAnchor {
        left: anchor_left,
        top: anchor_top,
        bottom: anchor_bottom,
    };
    // What: Compute the physical size of the list window for the clamp.
    // Why: The pure helper needs the on-screen size it will occupy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listWidthPx = Math.round(listWidth * scale);
    // ```
    let list_width_px = (list_width * scale).round() as i32;
    // What: Convert the logical list height to physical pixels.
    // Why: Placement compares it with physical work-area edges.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listHeightPx = Math.round(listHeight * scale);
    // ```
    let list_height_px = (list_height as f32 * scale).round() as i32;
    // What: Choose the top-left physical position of the list window.
    // Why: The list opens above its button where possible and stays on screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const position = listPosition(anchor, listWidthPx, listHeightPx, work, gapPx, marginPx);
    // ```
    let position = list_position(
        anchor,
        list_width_px,
        list_height_px,
        work,
        gap_px,
        margin_px,
    );
    // What: Give the window its target corner before Slint creates it.
    // Why: Winit applies the stored position when creating the window, so the
    //      first painted frame is already at the button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // list.window().setPosition(position.x, position.y);
    // ```
    list.window()
        .set_position(slint::PhysicalPosition::new(position.0, position.1));
    // What: Show the list window.
    // Why: The rows must be visible for the person to pick one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // list.show();
    // ```
    if let Err(error) = list.show() {
        // What: Report the show failure on standard error.
        // Why: The question remains answerable by the main buttons.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(error); return false;
        // ```
        let detail = error.to_string();
        let line = pop_up_text::stderr_line(&pop_up_text::choice_list_show_error(&detail));
        eprintln!("{line}");
        // What: Report that the list did not show.
        // Why: The caller logs the failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What: Schedule the no-activate style and exact placement after creation.
    // Why: The Win32 handle exists only after Slint's next event-loop turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scheduleListPlacement(shared, kind, position.x, position.y, 0);
    // ```
    schedule_list_placement(Rc::clone(shared), kind, position.0, position.1, 0);
    // What: Report that the list is shown and its placement was requested.
    // Why: The caller treats a shown list as success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}

/// What:
///     `const PLACEMENT_RETRY_MS: u64` is the short wait before retrying Win32
///     style and placement for a newly shown window.
/// Why:
///     Slint creates windows on the next event-loop turn;
///     ten milliseconds is enough for one turn without a visible delay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACEMENT_RETRY_MS = 10;
/// ```
const PLACEMENT_RETRY_MS: u64 = 10;

/// What:
///     `const PLACEMENT_RETRY_LIMIT: u32` bounds how many times a failed window lookup is retried before reporting it.
/// Why:
///     A missing window must not leave a timer retrying forever;
///     one second of retries is plenty for a window Slint was just asked to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACEMENT_RETRY_LIMIT = 100;
/// ```
const PLACEMENT_RETRY_LIMIT: u32 = 100;

/// What:
///     `fn schedule_list_placement(shared, kind, x, y, attempt)` waits one short
///     turn and applies the list window's Win32 style and exact position.
/// Why:
///     A list window created on the event-loop turn after show() has no handle
///     until then,
///     so the style and topmost placement must wait for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scheduleListPlacement(shared: Shared, kind: ListKind, x: number, y: number, attempt: number): void
/// ```
fn schedule_list_placement(
    shared: Rc<Shared>,
    kind: ListKind,
    x: i32,
    y: i32,
    attempt: u32,
) {
    // What: Wait one short event-loop turn before looking for the window.
    // Why: Slint creates the window in its next about-to-wait pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Timer.singleShot(10, () => { ... });
    // ```
    Timer::single_shot(Duration::from_millis(PLACEMENT_RETRY_MS), move || {
        // What: Check that this list is still the open one.
        // Why: A pick or close while waiting must not reposition a hidden list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stillOpen = shared.prompt.openList() === kind;
        // ```
        let still_open = {
            // What: Borrow the prompt state for the list-kind read.
            // Why: The borrow ends before the Win32 call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const state = shared.prompt.borrow();
            // ```
            let state = shared.prompt.borrow();
            // What: Compare the open list kind with the one to place.
            // Why: A switched or closed list needs no placement.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return state.openList() === kind;
            // ```
            state.open_list() == Some(kind)
        };
        // What: Stop when the list is no longer the open one.
        // Why: Hiding or switching already changed what is shown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!stillOpen) return;
        // ```
        if !still_open {
            // What: Leave the window alone.
            // Why: Its state is no longer this list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What: Apply the no-activate style, topmost order and corner to the list.
        // Why: The list must work without ever becoming active.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const placed = placeListWindow(shared.listTitle, x, y);
        // ```
        let placed = place_list_window(&shared.list_title, x, y);
        // What: Check whether the window existed and Win32 accepted the call.
        // Why: A not-yet-created window needs another short wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (placed) return;
        // ```
        if placed.is_some() {
            // What: Stop once the list is styled and placed.
            // Why: No further retry is needed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What: Retry while attempts remain.
        // Why: Slint may create the window one event-loop turn later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (attempt < PLACEMENT_RETRY_LIMIT) scheduleListPlacement(shared, kind, x, y, attempt + 1);
        // ```
        if attempt < PLACEMENT_RETRY_LIMIT {
            // What: Schedule the next short attempt.
            // Why: The window handle may exist by then.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // scheduleListPlacement(shared, kind, x, y, attempt + 1);
            // ```
            schedule_list_placement(shared, kind, x, y, attempt + 1);
            // What: Stop this attempt after scheduling the next.
            // Why: Each timer callback runs once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What: Report the final placement failure on standard error.
        // Why: The list stays shown at its initial corner but without the style.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error('wfwc-popup: cannot style the choice list');
        // ```
        let line = pop_up_text::stderr_line(pop_up_text::choice_list_style_failed());
        eprintln!("{line}");
    });
}

/// What:
///     `fn handle_item_clicked(shared: &Rc<Shared>, index: i32)` applies a hardware
///     click on a list row to the selected scope or duration.
/// Why:
///     The list row click is where the person chooses a scope or time,
///     and only a HARDWARE click may change it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleItemClicked(shared: Shared, index: number): void
/// ```
fn handle_item_clicked(
    shared: &Rc<Shared>,
    index: i32,
) {
    // What: Ask Windows where this click came from before doing any work.
    // Why: GetCurrentInputMessageSource must be read at the start of the message
    //      callback for the result to describe this click.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = currentClickSource();
    // ```
    let source = current_click_source();
    // What: Ignore every non-hardware click on a list row.
    // Why: The owner allows only HARDWARE clicks to count for the choices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (source !== 'hardware') return;
    // ```
    if !crate::click_guard::list_choice_accepts(source) {
        // What: Leave the selection unchanged for a synthetic click.
        // Why: Injected input must not alter the answer's scope or time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What: Convert the Slint row number into an unsigned index.
    // Why: A negative index cannot select a row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = toUsizeOrUndefined(index);
    // ```
    let row = match usize::try_from(index) {
        // What: Use the converted row number.
        // Why: It indexes the available list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(value) => value
        // ```
        Ok(value) => value,
        // What: Ignore a negative row number.
        // Why: Slint never reports one, but the state must not receive it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(_) => return
        // ```
        Err(_) => return,
    };
    // What: Read which list is open before changing the state.
    // Why: The same window serves both choices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = shared.prompt.openList();
    // ```
    let kind = {
        // What: Borrow the state for the list kind read.
        // Why: The borrow ends before the mutable pick below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = shared.prompt.borrow();
        // ```
        let state = shared.prompt.borrow();
        // What: Copy the open list kind or none.
        // Why: It selects which pick method runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return state.openList();
        // ```
        state.open_list()
    };
    // What: Apply the picked row to the matching list choice.
    // Why: Scope picks set coverage and time picks set lifetime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kind) { ... }
    // ```
    match kind {
        // What: Pick a scope row when the scope list was open.
        // Why: A hardware click on that list selects coverage.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some('scope') => { state.pickScope(row); }
        // ```
        Some(ListKind::Scope) => {
            // What: Mutably borrow the prompt state for this pick.
            // Why: Picking updates the selected scope and closes the list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const state = shared.prompt.borrowMut();
            // ```
            let mut state = shared.prompt.borrow_mut();
            // What: Select the scope row and close the list.
            // Why: The answer's scope becomes the picked choice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // state.pickScope(row);
            // ```
            state.pick_scope(row);
        }
        // What: Pick a duration row when the time list was open.
        // Why: A hardware click on that list selects the lifetime.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some('time') => { state.pickDuration(row); }
        // ```
        Some(ListKind::Time) => {
            // What: Mutably borrow the prompt state for the lifetime pick.
            // Why: Picking updates the selected duration and closes the list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const state = shared.prompt.borrowMut();
            // ```
            let mut state = shared.prompt.borrow_mut();
            // What: Select the duration row and close the list.
            // Why: The answer's lifetime becomes the picked choice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // state.pickDuration(row);
            // ```
            state.pick_duration(row);
        }
        // What: Ignore a row click when no list is open.
        // Why: A stale click must not change anything.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default => return
        // ```
        _ => return,
    }
    // What: Hide the list window after the pick.
    // Why: Choosing a row finishes the list interaction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hideList(shared);
    // ```
    hide_list(shared);
    // What: Update the choice button labels on the main window.
    // Why: The picked words must show on the two choice buttons.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishPrompt(shared);
    // ```
    publish_prompt(shared);
    // What: Refresh both action looks after the list closed.
    // Why: A pointer left over a button by the hidden list must wait for a new move.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishReadiness(shared);
    // ```
    publish_readiness(shared);
}
