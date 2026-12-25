//! Finding the widget a pane focuses when keyboard navigation lands on it.

/// What:
///  imports the base widget type.
/// Why:
///  the focus target is looked up from the pane container widget.
use gtk4::Widget;
/// What:
///  imports GTK widget-extension traits.
/// Why:
///  the search reads children and CSS classes through prelude methods.
use gtk4::prelude::*;

/// What:
///  imports the focus-target class name.
/// Why:
///  listing and preview panes mark the widget the layout should focus.
use crate::constants::FOCUS_TARGET_CLASS;

/// What:
///  focus the widget marked as pane `widget`'s focus target,
///  returning whether focus moved there.
/// Why:
///  a pane container is not focusable itself,
///  so GTK refuses a direct `grab_focus` on it;
///  a listing focuses its list and a preview its body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function focusWidgetTarget(root: Widget): boolean {
///   const stack = [root];
///   while (stack.length > 0) {
///     const candidate = stack.pop();
///     if (candidate.hasClass('fm-focus-target') && candidate.grabFocus()) return true;
///     stack.push(...candidate.children().reverse());
///   }
///   return false;
/// }
/// ```
pub(crate) fn focus_widget_target(widget: &Widget) -> bool {
    let mut stack: Vec<Widget> = vec![widget.clone()];
    while let Some(candidate) = stack.pop() {
        if candidate.has_css_class(FOCUS_TARGET_CLASS) && candidate.grab_focus() {
            return true;
        }
        let mut children: Vec<Widget> = Vec::new();
        let mut child = candidate.first_child();
        while let Some(current) = child {
            children.push(current.clone());
            child = current.next_sibling();
        }
        for current in children.into_iter().rev() {
            stack.push(current);
        }
    }
    return false;
}
