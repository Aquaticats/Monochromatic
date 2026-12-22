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
/// time,
///     countdown and open list.
/// Why:
///     Callbacks change it and the property publisher reads it.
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
        };
    }
}
