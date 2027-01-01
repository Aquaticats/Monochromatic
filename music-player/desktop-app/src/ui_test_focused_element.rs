//! What a screen reader is given for the element that has the keyboard.
//!
//! What:
//! one helper that asks the focused item itself for its role and its name.
//! Why:
//! an element search also finds a name beside the focused item,
//! which nobody hears while the keyboard is on the item.

/// Imports the accessibility string property that the focused item reports.
use i_slint_core::accessibility::AccessibleStringProperty;
/// Imports the accessibility role that the focused item reports.
use i_slint_core::items::AccessibleRole;
/// Imports the trait that gives a window's globals and its window.
use slint::ComponentHandle;

/// Imports the window under test.
use crate::AppWindow;

/// What:
/// `focused_accessible` asks the item that itself holds keyboard focus for its accessible role and name.
/// Why:
/// a name left on a pointer area beside the focus stop answers an element search but is not what a screen reader hears;
/// only the focused item's own role and label prove it.
pub(crate) fn focused_accessible(app: &AppWindow) -> (AccessibleRole, Option<String>) {
    let inner = i_slint_core::window::WindowInner::from_pub(app.window());
    let stop_label = app.global::<crate::Focus>().get_label().to_string();
    let focused = inner
        .focus_item
        .borrow()
        .upgrade()
        .unwrap_or_else(|| panic!("no focused item while the focus label is {stop_label:?}"));
    // AccessKit reports the nearest accessible item, or the accessible descendant Slint's delegate focus selects.
    let nearest = i_slint_core::accessibility::nearest_accessible_item(focused);
    let delegated = i_slint_core::accessibility::accessible_focus_delegate_position(&nearest)
        .and_then(|position| {
            return i_slint_core::accessibility::accessible_descendents(&nearest).nth(position);
        });
    let spoken = delegated.unwrap_or(nearest);
    let role = spoken.accessible_role();
    let name = spoken
        .accessible_string_property(AccessibleStringProperty::Label)
        .map(|text| return text.to_string());
    return (role, name);
}
