//! Writes PopupWindow and Tooltip wrapper views with lazy content scopes.
//!
//! What:
//! `render_popup_window` writes a SlintPopupWindow call with window host insets and fold,
//! and `wrap_with_tooltips` wraps an element's view in SlintTooltip with its lazy Tip content.
//! Why:
//! a popup's children exist only while open and a tip's child only while visible.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer rendering popup and tooltip wrappers
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose expression renderer renders popup and tip values.
/// Why:
/// popup sizes and tooltip conditions are Slint expressions rendered in the component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::{ComponentCtx, ElementField, is_tooltip};` imports the scope table,
/// element field type and tooltip check.
/// Why:
/// popup and tooltip wrappers take one element field and find authored tooltip children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isTooltip, type ComponentCtx, type ElementField } from '../element';
/// ```
use super::super::element::{
    ComponentCtx,
    ElementField,
    is_tooltip,
};

/// What:
/// `use super::super::element_sizes_and_addresses::element_ptr;` imports the element address helper.
/// Why:
/// tooltip children are matched to their content scopes by element address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr } from '../mod';
/// ```
use super::super::element_sizes_and_addresses::element_ptr;

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// tooltip wrapping compares authored child elements with their content scope owners.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `impl Writer` here writes popup window and tooltip wrapper view calls with lazy content.
/// Why:
/// popup and tooltip children are remembered only while they are open or visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer rendering popup and tooltip wrappers
/// ```
impl Writer {
    /// What:
    /// `render_popup_window(field, ctx, element_path)` writes one PopupWindow as a SlintPopupWindow call.
    /// Why:
    /// the popup's open state lives in the owning scope,
    /// while its children are made only while it is open.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderPopupWindow(field: ElementField, ctx: ComponentCtx, elementPath: string): string
    /// ```
    pub(crate) fn render_popup_window(
        &mut self,
        field: &ElementField,
        ctx: &ComponentCtx,
        element_path: &str,
    ) -> String {
        // The popup element and its lazy content scope.
        let element = field.element.clone();
        let ptr = element_ptr(&element);
        let Some(content_scope_index) = ctx.popup_content_of.get(&ptr).copied() else {
            self.current_location =
                crate::checking_what_can_be_written::location_of_element(&element.borrow());
            self.refuse(
                "a `PopupWindow` without a content scope can't be written as Compose yet"
                    .to_string(),
            );
            return String::new();
        };
        let content_scope = &ctx.scopes[content_scope_index];
        let content_state_class = content_scope.state_class.clone();
        let content_view_name = content_scope.view_name.clone();
        let content_outer_field = content_scope.outer_field.clone();
        let content_interface_arguments = self.app_interface_arguments("state.");
        let content_var = format!("popupContent{content_scope_index}");
        // The Kotlin path to the popup's open state in the owning scope's composable.
        let Some((mut popup_path, _is_root)) = self.resolved_element_prefix(&element, ctx) else {
            self.current_location =
                crate::checking_what_can_be_written::location_of_element(&element.borrow());
            self.refuse(
                "a `PopupWindow` outside this component can't be written as Compose yet"
                    .to_string(),
            );
            return String::new();
        };
        if popup_path.ends_with('.') {
            popup_path.pop();
        }
        // Whether the source authored width or height; an unauthored axis follows the content size.
        let (has_width, has_height) = {
            let borrowed = element.borrow();
            let mut width_bound = false;
            let mut height_bound = false;
            for (name, cell) in borrowed.real_bindings() {
                if cell.borrow().from_source {
                    if name == "width" {
                        width_bound = true;
                    }
                    if name == "height" {
                        height_bound = true;
                    }
                }
            }
            (width_bound, height_bound)
        };
        let width_expression = if has_width {
            format!("if ({content_var} != null) {popup_path}.width.value else Float.NaN")
        } else {
            "Float.NaN".to_string()
        };
        let height_expression = if has_height {
            format!("if ({content_var} != null) {popup_path}.height.value else Float.NaN")
        } else {
            "Float.NaN".to_string()
        };
        return format!(
            "val {content_var} = remember({popup_path}.isOpen) {{ if ({popup_path}.isOpen) SlintInitCode.afterMaking {{ {content_state_class}({content_outer_field} = state{content_interface_arguments}) }} else null }}\nSlintPopupWindow(\n    state = {popup_path}.open,\n    x = if ({content_var} != null) {popup_path}.x.value else 0f,\n    y = if ({content_var} != null) {popup_path}.y.value else 0f,\n    windowWidth = LocalSlintContext.current.host.windowWidth,\n    windowHeight = LocalSlintContext.current.host.windowHeight,\n    width = {width_expression},\n    height = {height_expression},\n    closePolicy = {popup_path}.closePolicy.value,\n    insetLeft = LocalSlintContext.current.host.insetLeft,\n    insetRight = LocalSlintContext.current.host.insetRight,\n    insetTop = LocalSlintContext.current.host.insetTop,\n    insetBottom = LocalSlintContext.current.host.insetBottom,\n    foldTop = LocalSlintContext.current.host.foldTop,\n    foldBottom = LocalSlintContext.current.host.foldBottom,\n    foldLeft = LocalSlintContext.current.host.foldLeft,\n    foldRight = LocalSlintContext.current.host.foldRight,\n) {{\n    if ({content_var} != null) {{\n        {content_view_name}({content_var}, {element_path})\n    }}\n}}"
        );
    }

    /// What:
    /// `wrap_with_tooltips(element, call, ctx, element_path)` wraps one element's view with its authored Tooltip.
    /// Why:
    /// Slint's Tooltip is a child of the element it describes,
    /// not a layout child;
    /// its Tip is lazy content.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wrapWithTooltips(element: ElementRc, call: string, ctx: ComponentCtx, elementPath: string): string
    /// ```
    pub(crate) fn wrap_with_tooltips(
        &mut self,
        element: &ElementRc,
        call: String,
        ctx: &ComponentCtx,
        element_path: &str,
    ) -> String {
        // Find the authored Tooltip children of this element.
        let tooltips: Vec<ElementRc> = element
            .borrow()
            .children
            .iter()
            .filter(|child| return is_tooltip(child))
            .cloned()
            .collect();
        if tooltips.is_empty() {
            return call;
        }
        if tooltips.len() > 1 {
            self.current_location =
                crate::checking_what_can_be_written::location_of_element(&element.borrow());
            self.refuse(
                "more than one `Tooltip` on one element can't be written as Compose yet"
                    .to_string(),
            );
            return call;
        }
        let tooltip = &tooltips[0];
        let ptr = element_ptr(tooltip);
        let Some(scope_index) = ctx.tooltip_content_of.get(&ptr).copied() else {
            return call;
        };
        let scope = &ctx.scopes[scope_index];
        let state_class = scope.state_class.clone();
        let view_name = scope.view_name.clone();
        let outer_field = scope.outer_field.clone();
        let interface_arguments = self.app_interface_arguments("state.");
        let state_var = format!("tooltipContent{scope_index}");
        // The tooltip's declaration-order segment below its owner's path.
        let tooltip_index = element
            .borrow()
            .children
            .iter()
            .position(|child| return element_ptr(child) == ptr)
            .unwrap_or(0);
        let tooltip_path = format!("{element_path} + listOf({tooltip_index})");
        // A conditional Tooltip carries its condition as the wrapper's enabled flag.
        let condition_model = {
            let borrowed = tooltip.borrow();
            borrowed
                .repeated
                .as_ref()
                .filter(|repeated| return repeated.is_conditional_element)
                .map(|repeated| return repeated.model.clone())
        };
        let enabled_line = match condition_model {
            Some(model) => {
                let condition = self.ex(&model, ctx);
                format!("    enabled = {condition},\n")
            }
            None => String::new(),
        };
        return format!(
            "SlintTooltip(\n    hasHover = LocalSlintContext.current.host.hasHover,\n    windowWidth = LocalSlintContext.current.host.windowWidth,\n    windowHeight = LocalSlintContext.current.host.windowHeight,\n{enabled_line}    tooltip = {{\n        val {state_var} = remember {{ SlintInitCode.afterMaking {{ {state_class}({outer_field} = state{interface_arguments}) }} }}\n        {view_name}({state_var}, {tooltip_path})\n    }},\n) {{\n{call}\n}}"
        );
    }
}
