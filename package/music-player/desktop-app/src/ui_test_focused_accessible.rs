//! Reads the accessible role and name of the item that holds keyboard focus.
//!
//! What:
//! follows Slint's nearest accessible item and delegate focus to the node AccessKit reports.
//! Why:
//! a name left on a pointer area beside a focus stop answers an element search but is not what a screen reader
//! hears while the keyboard is on the stop;
//! only the focused item's own role and label prove it.

/// Imports the window under test.
use crate::AppWindow;
/// Imports the accessibility string property that the focused item reports.
use i_slint_core::accessibility::AccessibleStringProperty;
/// Imports the accessibility role that the focused item reports.
use i_slint_core::items::AccessibleRole;
/// Imports the component handle trait that reads the window and its global.
use slint::ComponentHandle;

/// What:
/// `focused_accessible` asks the item that itself holds keyboard focus for its accessible role and name.
/// Why:
/// a name left on a pointer area beside the focus stop answers an element search but is not what a screen reader
/// hears while the keyboard is on the stop;
/// only the focused item's own role and label prove it.
pub(crate) fn focused_accessible(app: &AppWindow) -> (AccessibleRole, Option<String>) {
    let window = app.window();
    let inner = i_slint_core::window::WindowInner::from_pub(window);
    let focus_name = app.global::<crate::Focus>().get_label().to_string();
    let Some(focused) = inner.focus_item.borrow().upgrade() else {
        panic!("no focused item while the focus label is {focus_name:?}");
    };
    // AccessKit reports the nearest accessible item, or the accessible descendant Slint's delegate focus selects.
    let mut focus = i_slint_core::accessibility::nearest_accessible_item(focused);
    if let Some(position) = i_slint_core::accessibility::accessible_focus_delegate_position(&focus)
    {
        let delegate = i_slint_core::accessibility::accessible_descendents(&focus).nth(position);
        if let Some(delegated) = delegate {
            focus = delegated;
        }
    }
    let role = focus.accessible_role();
    let accessible_label = focus
        .accessible_string_property(AccessibleStringProperty::Label)
        .map(|text| return text.to_string());
    return (role, accessible_label);
}
