//! Finds a ListView's delegate child and names a builtin element's callbacks.
//!
//! What:
//! `list_view_delegate` finds the repeated child the compiler marked with ListViewInfo,
//! and `is_callback_name` says whether a written name is a builtin callback of its element class.
//! Why:
//! the checker and writer identify the same ListView row child and accept the same callback bindings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function listViewDelegate(element: Element): ElementRc | undefined
//! function isCallbackName(className: string, name: string): boolean
//! ```

/// What:
/// `use std::rc::Rc;` imports the shared pointer of a compiler component.
/// Why:
/// selected components are handed around as `Rc<Component>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are garbage collected; no reference-count type is needed.
/// ```
use std::rc::Rc;

/// What:
/// `use std::cell::RefCell;` imports the interior-mutability cell compiler element records live in.
/// Why:
/// a list view's repeated child is another `Rc<RefCell<Element>>` in the same tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are mutable references in JS; no RefCell wrapper is needed.
/// ```
use std::cell::RefCell;

/// What:
/// `list_view_delegate(element)` returns the repeated child whose `repeated.is_listview` marks a ListView delegate.
/// Why:
/// the early document marks a ListView's `for` child with ListViewInfo,
/// which identifies the list container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listViewDelegate(element: Element): ElementRc | undefined {
///   return element.children.find(child => child.repeated?.is_listview !== undefined);
/// }
/// ```
pub(crate) fn list_view_delegate(
    element: &i_slint_compiler::object_tree::Element
) -> Option<Rc<RefCell<i_slint_compiler::object_tree::Element>>> {
    // Clone the children list so the caller's element borrow can end before the loop.
    let children = element.children.clone();
    // Return the first child the compiler marked as a ListView delegate.
    for child in children {
        let is_list_view = match &child.borrow().repeated {
            // A repeated child is a list view delegate when its ListViewInfo is present.
            Some(repeated) => repeated.is_listview.is_some(),
            // Any other child is not a delegate.
            None => false,
        };
        if is_list_view {
            return Some(child);
        }
    }
    // No ListView delegate child exists.
    return None;
}

/// What:
/// `is_callback_name(class_name, name)` says whether a name is a builtin callback of that element class.
/// Why:
/// callbacks are stored in the same binding map as properties and must be allowed like properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isCallbackName(className: string, name: string): boolean
/// ```
pub(super) fn is_callback_name(
    class_name: &str,
    name: &str,
) -> bool {
    // A touch area has click, move, pointer and wheel callbacks.
    if class_name == "TouchArea" {
        // The double-clicked callback stays left out and is refused by its own name.
        return matches!(name, "clicked" | "moved" | "pointer-event" | "scroll-event");
    }
    // A focus scope has capture and normal key callbacks and the three focus callbacks.
    if class_name == "FocusScope" {
        // Check every callback the focus support delivers.
        return matches!(
            name,
            "capture-key-pressed"
                | "capture-key-released"
                | "key-pressed"
                | "key-released"
                | "focus-changed-event"
                | "focus-gained"
                | "focus-lost"
        );
    }
    // A Flickable fires flicked when a user action moves its content.
    if class_name == "Flickable" {
        return name == "flicked";
    }
    // A ScrollView forwards the inner Flickable's flicked callback as scrolled.
    if class_name == "ScrollView" {
        return name == "scrolled";
    }
    // A text input has the edit, accept and key callbacks the Compose field writes.
    if class_name == "TextInput" {
        // The cursor-position-changed callback stays refused with the other left-out parts.
        return matches!(name, "edited" | "accepted" | "key-pressed" | "key-released");
    }
    // Other supported builtins have no builtin callbacks.
    return false;
}
