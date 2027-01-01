//! What:
//!     State shared by the pop-up window,
//!     its choice list window and their callbacks.
//! Why:
//!     Slint callbacks must capture shared handles so clicking Allow,
//!     Block,
//!     a choice button,
//!     a list row or letting the timer tick all update the same question state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Shared = { popup: Weak<PopUp>; prompt: PromptState; answer: Answer | null; list: ChoiceList | null; ... };
//! ```

/// Import `RefCell` for single-threaded interior mutability.
/// What:
///     `std::cell::RefCell` allows borrowing a value mutably through a shared reference,
/// with the borrow checked at run time.
/// Why:
///     Slint callbacks cannot hold a mutable borrow across calls,
/// so the shared prompt,
/// answer and list live behind `RefCell`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A mutable box shared by several closures.
/// ```
use std::cell::RefCell;

/// Import `Rc` to hold the one list window component that several modules use.
/// What:
///     `std::rc::Rc` is a reference-counted pointer;
/// Slint's generated component handle is not `Clone`,
/// so the shared record stores it inside an `Rc`.
/// Why:
///     Hide,
/// show and row-click paths all need the same list component instance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a ref-counted ChoiceList instance
/// ```
use std::rc::Rc;

/// Import the answer type stored once the question resolves.
/// What:
///     `crate::answer::Answer` is the full plain answer value.
/// Why:
///     Every finishing path stores into the same optional answer slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Answer } from './answer';
/// ```
use crate::answer::Answer;

/// Import `Cell` for the one copied flag in the shared record.
/// What:
///     `std::cell::Cell<bool>` is a single-threaded box that lets code replace
///     a copied boolean through a shared reference.
/// Why:
///     The timer and the list window both read or replace the current dark-mode
///     flag without taking a mutable borrow of the whole shared record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a mutable boolean field on the shared record
/// ```
use std::cell::Cell;

/// Import `Instant` for the click readiness times.
/// What:
///     `Instant` marks when the window appeared and when the pointer arrived.
/// Why:
///     The action buttons need the window age and the pointer rest at click time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Instant } from 'node:timers';
/// ```
use std::time::Instant;

/// Import the click guard values used by the per-button pointer tracking.
/// What:
///     `crate::click_guard` holds `ActionButton`,
/// `Arrival`,
/// `HoverState` and `button_ready`.
/// Why:
///     Each button stores how the pointer arrived and asks the guard when a click comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ActionButton, Arrival, HoverState, button_ready } from './click_guard';
/// ```
use crate::click_guard::{
    ActionButton,
    ClickVerdict,
    PressState,
    button_looks_ready,
    click_verdict,
};

/// Import the pure pointer-rest rules.
/// What:
///     `crate::pointer_rest` holds `PointerEntry`,
/// `pointer_rest_after_press`,
/// `reconcile_pointer` and `record_pointer_activity`.
/// Why:
///     The shared record stores entries and delegates every change to one tested rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PointerEntry, pointerRestAfterPress, reconcilePointer, recordPointerActivity } from './pointer_rest';
/// ```
use crate::pointer_rest::{
    PointerEntry,
    pointer_position_changed,
    pointer_rest_after_press,
    reconcile_pointer,
    record_pointer_activity,
};

/// Import the Windows pointer presence check.
/// What:
///     `crate::window_placement::pointer_over_action_buttons` says whether the real pointer is on Allow or Block.
/// Why:
///     Window open,
///     list close and timer ticks align the stored rests with where the pointer really is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pointerOverActionButtons } from './window_placement';
/// ```
use crate::window_placement::{
    pointer_over_action_buttons,
    pointer_position,
};

/// Import the click source classification.
/// What:
///     `crate::input_source::ClickSource` says whether the pointer movement was HARDWARE.
/// Why:
///     Only hardware movement may satisfy the pointer arrival rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClickSource } from './input_source';
/// ```
use crate::input_source::ClickSource;

/// Import Slint's component-handle trait for creating a weak reference.
/// What:
///     `slint::ComponentHandle` provides `as_weak`,
/// which turns a strong component handle into a non-owning one.
/// Why:
///     The shared record reaches the pop-up without keeping it alive forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // component.asWeak()
/// ```
use slint::ComponentHandle;

/// Import Slint's weak component handle type.
/// What:
///     `slint::Weak<T>` holds a reference to a component that does not keep it alive.
/// Why:
///     A strong handle captured by a callback would form a reference cycle and leak the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // WeakRef<Component>
/// ```
use slint::Weak;

/// Import the generated Slint component handles.
/// What:
///     `crate::app::ChoiceList` and `crate::app::PopUp` are the Rust types for the compiled markup windows.
/// Why:
///     The shared state holds weak access to the main window and stores the optional list window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChoiceList, PopUp } from './app';
/// ```
use crate::app::{
    ChoiceList,
    PopUp,
};

/// Import the physical rectangle type.
/// What:
///     `crate::layout::PixelRect` stores the placed main window's screen edges.
/// Why:
///     List windows anchor to the choice buttons inside the placed main window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PixelRect } from './layout';
/// ```
use crate::layout::PixelRect;

/// Import the pure state machine.
/// What:
///     `crate::prompt_state::PromptState` holds the selected scope,
///     time,
///     countdown and open list.
/// Why:
///     `Shared` stores one `PromptState` in a `RefCell`,
///     which callbacks change and the property publisher reads on every paint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PromptState } from './prompt_state';
/// ```
use crate::prompt_state::PromptState;

/// What:
///     `struct Shared` holds every value the callbacks and property publishers touch during one question.
/// Why:
///     Passing one shared handle into every callback keeps the answer slot and both window handles consistent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shared = { popup: Weak<PopUp>; prompt: PromptState; answer: Answer | null; list: ChoiceList | null; popupTitle: string; listTitle: string; mainRect: PixelRect | null };
/// ```
pub(crate) struct Shared {
    /// What:
    ///     `popup: Weak<PopUp>` reaches the main window to update its properties.
    /// Why:
    ///     Callbacks hold weak handles to avoid keeping the window alive forever.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // popup: Weak<PopUp>
    /// ```
    pub(crate) popup: Weak<PopUp>,
    /// The pure state machine for this question.
    pub(crate) prompt: RefCell<PromptState>,
    /// The one answer once some path resolved the question.
    pub(crate) answer: RefCell<Option<Answer>>,
    /// The choice list window once it has been opened for the first time;
    /// stored in an `Rc` because Slint components are not `Clone`.
    pub(crate) list: RefCell<Option<Rc<ChoiceList>>>,
    /// The unique main window title that Win32 placement searches for.
    pub(crate) popup_title: String,
    /// The unique list window title that Win32 placement searches for.
    pub(crate) list_title: String,
    /// The placed physical rectangle of the main window,
    /// once placed.
    pub(crate) main_rect: RefCell<Option<PixelRect>>,
    /// The Windows dark-mode value currently painted on the windows.
    pub(crate) dark: Cell<bool>,
    /// What:
    ///     `shown_at: Cell<Option<Instant>>` marks when the placed window became visible.
    /// Why:
    ///     Action clicks are refused until one second after this moment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // shownAt: Instant | null
    /// ```
    pub(crate) shown_at: Cell<Option<Instant>>,
    /// What:
    ///     `allow_hover: Cell<Option<PointerEntry>>` is the pointer rest observed on Allow.
    /// Why:
    ///     Allow's readiness and the connection to how the pointer arrived live here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // allowHover: PointerEntry | null
    /// ```
    pub(crate) allow_hover: Cell<Option<PointerEntry>>,
    /// What:
    ///     `block_hover: Cell<Option<PointerEntry>>` is the pointer rest observed on Block.
    /// Why:
    ///     Block tracks its own pointer rest separately from Allow.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // blockHover: PointerEntry | null
    /// ```
    pub(crate) block_hover: Cell<Option<PointerEntry>>,
    /// What:
    ///     `allow_press: Cell<Option<PressEntry>>` records Allow's last pointer-down.
    /// Why:
    ///     Touch and pen decide from the moment the contact came down.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // allowPress: PressEntry | null
    /// ```
    pub(crate) allow_press: Cell<Option<PressEntry>>,
    /// What:
    ///     `block_press: Cell<Option<PressEntry>>` records Block's last pointer-down.
    /// Why:
    ///     Touch and pen decide from the moment the contact came down.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // blockPress: PressEntry | null
    /// ```
    pub(crate) block_press: Cell<Option<PressEntry>>,
    /// What:
    ///     `last_pointer_position: Cell<Option<(i32, i32)>>` is the last physical cursor position seen.
    /// Why:
    ///     A synthetic move after a click release must not count as the person moving onto a button.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // lastPointerPosition: { x: number; y: number } | null
    /// ```
    pub(crate) last_pointer_position: Cell<Option<(i32, i32)>>,
    /// What:
    ///     `startup_failure: RefCell<Option<String>>` stores a failure to show the window.
    /// Why:
    ///     A window that was never seen must return an error instead of a countdown answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // startupFailure: string | null
    /// ```
    pub(crate) startup_failure: RefCell<Option<String>>,
}

/// What:
///     `struct PressEntry` stores one recorded pointer-down on an action button.
/// Why:
///     The click guard compares the down-time against the settle and reads the contact origin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PressEntry = { source: ClickSource; from_touch_event: boolean; down_at: Instant };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PressEntry {
    /// What:
    ///     `source: ClickSource` is the device and origin reported at down.
    /// Why:
    ///     It tells touch from mouse and hardware from injected.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // source: ClickSource
    /// ```
    pub(crate) source: ClickSource,
    /// What:
    ///     `from_touch_event: bool` says whether Slint reported a non-zero touch finger id.
    /// Why:
    ///     Winit sends touch and pen through Touch events.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // from_touch_event: boolean
    /// ```
    pub(crate) from_touch_event: bool,
    /// What:
    ///     `down_at: Instant` is when the button press arrived.
    /// Why:
    ///     The window age at down decides the settle rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // down_at: Instant
    /// ```
    pub(crate) down_at: Instant,
}

/// What:
///     `impl Shared` gives the shared record its constructor.
/// Why:
///     The app creates one shared value before attaching callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Shared { function new(popup, titles, prompt): Shared; }
/// ```
impl Shared {
    /// What:
    ///     `fn new` builds the shared record with an empty answer,
    ///     no list window
    ///     and no recorded rectangle yet.
    /// Why:
    ///     Every callback starts from this single consistent initial state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function new(popup: PopUp, popupTitle: string, listTitle: string, prompt: PromptState): Shared
    /// ```
    pub(crate) fn new(
        popup: &PopUp,
        popup_title: String,
        list_title: String,
        prompt: PromptState,
        dark: bool,
    ) -> Shared {
        // What: Create a weak handle to the main pop-up window.
        // Why: Callback closures must not own the component strongly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const weakPopup = new WeakRef(popup);
        // ```
        let weak_popup = popup.as_weak();
        // What: Wrap the prompt state in a run-time borrow box.
        // Why: Several Slint callbacks borrow the same state across calls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const promptCell = { value: prompt };
        // ```
        let prompt_cell = RefCell::new(prompt);
        // What: Start with no answer recorded.
        // Why: The first finishing callback fills this slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answerCell = { value: null };
        // ```
        let answer_cell = RefCell::new(None);
        // What: Start with no list window created.
        // Why: The list window is created only when a choice opens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listCell = { value: null };
        // ```
        let list_cell = RefCell::new(None);
        // What: Start with no placed rectangle recorded.
        // Why: The app stores the rectangle after placing the main window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rectCell = { value: null };
        // ```
        let rect_cell = RefCell::new(None);
        // What: Store the initial Windows dark-mode value in a cell.
        // Why: The timer compares the registry setting with this value to update
        //      the windows only when the person changes the Windows theme.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const darkCell = { value: dark };
        // ```
        let dark_cell = Cell::new(dark);
        // What: Start with no recorded show time and no pointer rests.
        // Why: The window marks shown only after placement succeeds and pointer events arrive later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shownAt = null; const allowHover = null; const blockHover = null;
        // ```
        let shown_at = Cell::new(None);
        let allow_hover = Cell::new(None);
        let block_hover = Cell::new(None);
        let allow_press = Cell::new(None);
        let block_press = Cell::new(None);
        // What: Seed the cursor position before the window exists.
        // Why: A synthetic move at the same position as the resting pointer must not count as movement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lastPointerPosition = { value: pointerPosition() };
        // ```
        let last_pointer_position = Cell::new(pointer_position());
        let startup_failure = RefCell::new(None);
        // What: Return the completed shared record.
        // Why: Callers capture this one value in every callback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { popup: weakPopup, prompt: promptCell, answer: answerCell, list: listCell, popupTitle, listTitle, mainRect: rectCell };
        // ```
        return Shared {
            popup: weak_popup,
            prompt: prompt_cell,
            answer: answer_cell,
            list: list_cell,
            popup_title,
            list_title,
            main_rect: rect_cell,
            dark: dark_cell,
            shown_at,
            allow_hover,
            block_hover,
            allow_press,
            block_press,
            last_pointer_position,
            startup_failure,
        };
    }

    /// What:
    ///     `fn mark_shown(&self)` records when the placed window became visible.
    /// Why:
    ///     The one-second settle starts from the moment the person can see the window.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function markShown(): void
    /// ```
    pub(crate) fn mark_shown(&self) {
        // What: Store the current time as the show moment.
        // Why: Readiness later measures the window age from here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.shownAt = Instant.now();
        // ```
        self.shown_at.set(Some(Instant::now()));
        // What: Remember the cursor position when the window became visible.
        // Why: Any pointer already here at open must not prove a movement onto a button.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.lastPointerPosition = pointerPosition();
        // ```
        self.last_pointer_position.set(pointer_position());
    }

    /// What:
    ///     `fn pointer_activity_changed_position(&self) -> bool` reads the cursor and reports a real position change.
    /// Why:
    ///     Synthetic moves after a click release keep the cursor position and must not start a hardware rest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function pointerActivityChangedPosition(): boolean
    /// ```
    pub(crate) fn pointer_activity_changed_position(&self) -> bool {
        // What: Read the current physical cursor position or report unchanged.
        // Why: A failed query cannot prove movement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const current = pointerPosition(); if (!current) return false;
        // ```
        let current = match pointer_position() {
            // What: Use the measured position.
            // Why: It compares with the last recorded one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            Some(value) => value,
            // What: Treat an unreadable cursor as unchanged.
            // Why: No movement is proven without a position.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // None => return false
            // ```
            None => return false,
        };
        // What: Compare with the last recorded cursor position.
        // Why: Only a changed coordinate pair is a real move.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changed = pointerPositionChanged(this.lastPointerPosition, current);
        // ```
        let changed = pointer_position_changed(self.last_pointer_position.get(), current);
        // What: Store the current position for the next comparison.
        // Why: Each move is measured from where the pointer was just now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.lastPointerPosition = current;
        // ```
        self.last_pointer_position.set(Some(current));
        // What: Report whether the pointer really moved.
        // Why: The pointer rest rule ignores unchanged synthetic moves.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return changed;
        // ```
        return changed;
    }

    /// What:
    ///     `fn record_pointer(&self, button, inside, moving, source)` updates one button's pointer rest.
    /// Why:
    ///     Slint's hover change,
    ///     pointer move and leave all pass through one pure rule that clears and records correctly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function recordPointer(button: ActionButton, inside: boolean, moving: boolean, source: ClickSource): void
    /// ```
    pub(crate) fn record_pointer(
        &self,
        button: ActionButton,
        inside: bool,
        moving: bool,
        source: ClickSource,
    ) {
        // What: Choose the hover cell belonging to the button.
        // Why: Allow and Block rest independently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cell = button === 'allow' ? this.allowHover : this.blockHover;
        // ```
        let cell = match button {
            // What: Use the Allow cell.
            // Why: Allow's pointer rest is separate from Block's.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Allow => &self.allow_hover,
            // What: Use the Block cell.
            // Why: Block's pointer rest is separate from Allow's.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Block => &self.block_hover,
        };
        // What: Store the updated entry from the pure pointer rule.
        // Why: The rule clears on leave and records an unproven entry on a source-less hover change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // cell = recordPointerActivity(cell, inside, moving, source, Instant.now());
        // ```
        cell.set(record_pointer_activity(
            cell.get(),
            inside,
            moving,
            source,
            Instant::now(),
        ));
    }

    /// What:
    ///     `fn reconcile_pointers(&self, allow_present, block_present, now)` aligns both buttons with real pointer presence.
    /// Why:
    ///     A list over a button or a program moving the pointer can change presence without a Slint callback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function reconcilePointers(allowPresent: boolean, blockPresent: boolean, now: Instant): void
    /// ```
    pub(crate) fn reconcile_pointers(
        &self,
        allow_present: bool,
        block_present: bool,
        now: Instant,
    ) {
        // What: Reconcile Allow's stored rest with the measured presence.
        // Why: An uncovered pointer starts an unproven entry and a covered one clears.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.allowHover = reconcilePointer(this.allowHover, allowPresent, now);
        // ```
        self.allow_hover.set(reconcile_pointer(
            self.allow_hover.get(),
            allow_present,
            now,
        ));
        // What: Reconcile Block's stored rest with the measured presence.
        // Why: Both action buttons use the same presence rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.blockHover = reconcilePointer(this.blockHover, blockPresent, now);
        // ```
        self.block_hover.set(reconcile_pointer(
            self.block_hover.get(),
            block_present,
            now,
        ));
    }

    /// What:
    ///     `fn reconcile_pointers_with_window(&self, now)` reads Windows' pointer position and reconciles both buttons.
    /// Why:
    ///     Every readiness tick and list change keeps the stored rests matched to the real pointer and topmost window.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function reconcilePointersWithWindow(now: Instant): void
    /// ```
    pub(crate) fn reconcile_pointers_with_window(
        &self,
        now: Instant,
    ) {
        // What: Read the placed main window rectangle or stop before placement.
        // Why: The hit test needs the physical rectangle of the main window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mainRect = this.mainRect;
        // if (!mainRect) return;
        // ```
        let main_rect = match *self.main_rect.borrow() {
            // What: Use the placed rectangle.
            // Why: The pointer hit test compares against its physical bounds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            Some(value) => value,
            // What: Stop when the main window has not been placed yet.
            // Why: No button rectangle exists before placement.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // None => return
            // ```
            None => return,
        };
        // What: Remember the current cursor position on every readiness tick.
        // Why: A program moving the pointer is then compared as a position change from where it was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.lastPointerPosition = pointerPosition() ?? this.lastPointerPosition;
        // ```
        if let Some(position) = pointer_position() {
            // What: Store the sampled cursor position.
            // Why: The next pointer event compares against it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.lastPointerPosition = position;
            // ```
            self.last_pointer_position.set(Some(position));
        }
        // What: Ask Windows which action button the real pointer is over.
        // Why: The list window or another program may cover the main window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [allowPresent, blockPresent] = pointerOverActionButtons(this.popupTitle, mainRect);
        // ```
        let (allow_present, block_present) =
            pointer_over_action_buttons(&self.popup_title, main_rect);
        // What: Store the reconciled entries for both buttons.
        // Why: Presence updates must keep the look and click decision matched to the pointer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.reconcilePointers(allowPresent, blockPresent, now);
        // ```
        self.reconcile_pointers(allow_present, block_present, now);
    }

    /// What:
    ///     `fn record_press(&self, button, source, from_touch_event)` stores one button's pointer-down.
    /// Why:
    ///     Touch and pen decide from the down-time and down-source.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function recordPress(button: ActionButton, source: ClickSource, fromTouch: boolean): void
    /// ```
    pub(crate) fn record_press(
        &self,
        button: ActionButton,
        source: ClickSource,
        from_touch_event: bool,
    ) {
        // What: Choose the button's press cell.
        // Why: Allow and Block track presses separately.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cell = button === 'allow' ? this.allowPress : this.blockPress;
        // ```
        let cell = match button {
            // What: Use the Allow press cell.
            // Why: Allow counts its own contacts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Allow => &self.allow_press,
            // What: Use the Block press cell.
            // Why: Block counts its own contacts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Block => &self.block_press,
        };
        // What: Choose the hover cell for the pressed button.
        // Why: A touch or pen press clears a stale mouse rest on that button.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hoverCell = button === 'allow' ? this.allowHover : this.blockHover;
        // ```
        let hover_cell = match button {
            // What: Use Allow's hover cell.
            // Why: A direct press on Allow clears Allow's mouse rest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Allow => &self.allow_hover,
            // What: Use Block's hover cell.
            // Why: A direct press on Block clears Block's mouse rest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Block => &self.block_hover,
        };
        // What: Clear a mouse rest when this press is direct touch or pen contact.
        // Why: A finger or pen must not leave the button dimmed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hoverCell = pointerRestAfterPress(hoverCell, source, fromTouchEvent);
        // ```
        hover_cell.set(pointer_rest_after_press(
            hover_cell.get(),
            source,
            from_touch_event,
        ));
        // What: Store the new press entry.
        // Why: The click callback later checks its down-time and origin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // cell = { source, from_touch_event, down_at: Instant.now() };
        // ```
        cell.set(Some(PressEntry {
            source,
            from_touch_event,
            down_at: Instant::now(),
        }));
    }

    /// What:
    ///     `fn clear_press(&self, button)` removes one button's recorded pointer-down.
    /// Why:
    ///     A release or cancel ends the contact,
    ///     so no stale down remains.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function clearPress(button: ActionButton): void
    /// ```
    pub(crate) fn clear_press(
        &self,
        button: ActionButton,
    ) {
        // What: Clear the button's press cell.
        // Why: A later click must record its own down.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (button === 'allow' ? this.allowPress : this.blockPress) = null;
        // ```
        match button {
            // What: Clear Allow's press.
            // Why: Allow's pointer-up or cancel ended the contact.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Allow => self.allow_press.set(None),
            // What: Clear Block's press.
            // Why: Block's pointer-up or cancel ended the contact.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Block => self.block_press.set(None),
        }
    }

    /// What:
    ///     `fn button_verdict(&self, button, now, source) -> ClickVerdict` asks the pure guard about one action click.
    /// Why:
    ///     The callbacks need one decision covering touch,
    ///     pen,
    ///     touchpad and mouse.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function buttonVerdict(button: ActionButton, now: Instant, source: ClickSource): ClickVerdict
    /// ```
    pub(crate) fn button_verdict(
        &self,
        button: ActionButton,
        now: Instant,
        source: ClickSource,
    ) -> ClickVerdict {
        // What: Read the window-visible moment or ignore when never shown.
        // Why: Every device needs the window on screen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shown = this.shownAt;
        // ```
        let shown = match self.shown_at.get() {
            // What: Use the recorded show time.
            // Why: The age is measured from it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            Some(value) => value,
            // What: Ignore the click when the window was never shown.
            // Why: No action may count before the window is on screen.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // None => return ClickVerdict.Ignore
            // ```
            None => return ClickVerdict::Ignore,
        };
        // What: Measure how long the window has been shown.
        // Why: The settle rule compares this age with one second.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const windowAge = now.durationSince(shown);
        // ```
        let window_age = now.saturating_duration_since(shown);
        // What: Read the button's hover rest entry.
        // Why: Mouse and touchpad need the rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hoverEntry = button === 'allow' ? this.allowHover : this.blockHover;
        // ```
        let hover_entry = match button {
            // What: Read Allow's hover.
            // Why: Allow has its own pointer rest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Allow => self.allow_hover.get(),
            // What: Read Block's hover.
            // Why: Block has its own pointer rest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Block => self.block_hover.get(),
        };
        // What: Build the measured hover state for the guard.
        // Why: The guard takes plain values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hover = hoverEntry ? { rested: now.durationSince(hoverEntry.started), arrival: hoverEntry.arrival } : undefined;
        // ```
        let hover = hover_entry.map(|value| return value.hover_state(now));
        // What: Read the button's recorded pointer-down.
        // Why: Touch and pen decide from the down-time and origin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pressEntry = button === 'allow' ? this.allowPress : this.blockPress;
        // ```
        let press_entry = match button {
            // What: Read Allow's press.
            // Why: Allow counts its own contacts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Allow => self.allow_press.get(),
            // What: Read Block's press.
            // Why: Block counts its own contacts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Block => self.block_press.get(),
        };
        // What: Build the press state with its window age at down.
        // Why: The guard checks that the contact came down after the settle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const press = pressEntry ? { device: pressEntry.source.device, hardware: pressEntry.source.hardware, from_touch_event: pressEntry.from_touch_event, down_window_age: pressEntry.down_at.durationSince(shown) } : undefined;
        // ```
        let press = press_entry.map(|value| {
            return PressState {
                device: value.source.device,
                hardware: value.source.hardware,
                from_touch_event: value.from_touch_event,
                down_window_age: value.down_at.saturating_duration_since(shown),
            };
        });
        // What: Ask the guard for the verdict.
        // Why: One pure function owns the touch, pen, touchpad and mouse rules.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return clickVerdict(windowAge, source, hover, press);
        // ```
        return click_verdict(window_age, source, hover, press);
    }

    /// What:
    ///     `fn button_looks_ready(&self, button: ActionButton, now: Instant) -> bool` says whether to paint full strength.
    /// Why:
    ///     The quiet look dims buttons while settling or while hovered before ready.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function buttonLooksReady(button: ActionButton, now: Instant): boolean
    /// ```
    pub(crate) fn button_looks_ready(
        &self,
        button: ActionButton,
        now: Instant,
    ) -> bool {
        // What: Read the recorded show time or say dim when none exists.
        // Why: An unshown window is not ready for any look.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shown = this.shownAt;
        // ```
        let shown = match self.shown_at.get() {
            // What: Use the recorded show time.
            // Why: The age is measured from it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            Some(value) => value,
            // What: Report a dim look when the window never showed.
            // Why: No click is ready before the window is on screen.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // None => return false
            // ```
            None => return false,
        };
        // What: Measure how long the window has been shown.
        // Why: The settle threshold uses this age.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const windowAge = now.durationSince(shown);
        // ```
        let window_age = now.saturating_duration_since(shown);
        // What: Read the chosen button's hover entry.
        // Why: Each button dims on its own pointer wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = button === 'allow' ? this.allowHover : this.blockHover;
        // ```
        let entry = match button {
            // What: Read Allow's hover entry.
            // Why: Allow has its own pointer rest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Allow => self.allow_hover.get(),
            // What: Read Block's hover entry.
            // Why: Block has its own pointer rest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            ActionButton::Block => self.block_hover.get(),
        };
        // What: Build the pure hover state for the look decision.
        // Why: The look helper shares thresholds with the click guard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hover = entry ? { rested: now.durationSince(entry.started), arrival: entry.arrival } : undefined;
        // ```
        let hover = entry.map(|value| return value.hover_state(now));
        // What: Ask the look helper whether the button is ready to paint full strength.
        // Why: One rule decides both the quiet look and click readiness.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return buttonLooksReady(windowAge, hover);
        // ```
        return button_looks_ready(window_age, hover);
    }

    /// What:
    ///     `fn record_startup_failure(&self, message: &str)` stores the first window-showing failure.
    /// Why:
    ///     The event loop stops and the program then exits with an error instead of a countdown answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function recordStartupFailure(message: string): void
    /// ```
    pub(crate) fn record_startup_failure(
        &self,
        message: &str,
    ) {
        // What: Borrow the failure slot.
        // Why: Only the first failure explains why the window never showed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = this.startupFailure;
        // ```
        let mut slot = self.startup_failure.borrow_mut();
        // What: Store the message only when the slot is empty.
        // Why: The first failure is the root cause.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (slot === null) slot = message;
        // ```
        if slot.is_none() {
            // What: Copy the message into the slot.
            // Why: The caller returns it as the start-up error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // slot.value = message;
            // ```
            *slot = Some(message.to_string());
        }
    }

    /// What:
    ///     `fn startup_failure(&self) -> Option<String>` reads the stored window-showing failure.
    /// Why:
    ///     The app checks it after the event loop ends before returning any recorded answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function startupFailure(): string | undefined
    /// ```
    pub(crate) fn startup_failure(&self) -> Option<String> {
        // What: Clone the optional failure out of the borrow.
        // Why: The borrow ends before the caller builds an error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.startupFailure;
        // ```
        return self.startup_failure.borrow().clone();
    }
}
