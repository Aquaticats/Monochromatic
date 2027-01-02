//! Builds one element's Kotlin view call from its base type and written children.
//!
//! What:
//! `render_view_call` dispatches a ListView,
//! user component,
//! builtin element or Path to its support or generated view and wraps tooltips.
//! Why:
//! a scope view draws its root element itself while its parent wraps the scope in a Cell or place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // method on Writer rendering one element's view call
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose child and list writers render nested views.
/// Why:
/// a container view call renders its children through the same tree writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::{ComponentCtx, ElementField};` imports the scope table and element field type.
/// Why:
/// a view call takes one element field and resolves child fields and slots through the context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx, ElementField } from '../element';
/// ```
use super::super::element::{
    ComponentCtx,
    ElementField,
    text_input_wrapper_for,
};

/// What:
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// a user component's composable name comes from its written component id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use super::super::component::{drawing_only_component, DrawingOnly};` imports the drawing-only component check.
/// Why:
/// a component that draws only rectangles is wrapped in a guard that composes it only while it shows something.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { drawingOnlyComponent, DrawingOnly } from '../component';
/// ```
use super::super::component::{
    DrawingOnly,
    drawing_only_component,
};

/// What:
/// `use super::super::element_sizes_and_addresses::element_ptr;` imports the element address helper.
/// Why:
/// a ListView's delegate child is found by matching its element address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr } from '../mod';
/// ```
use super::super::element_sizes_and_addresses::element_ptr;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// the view call depends on whether an element is a builtin item or a user component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `impl Writer` here builds one element's Kotlin view call without its place wrapper.
/// Why:
/// each builtin,
/// component,
/// Path or ListView element calls its support or generated view with its children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method on Writer rendering one element's view call
/// ```
impl Writer {
    /// What:
    /// `render_view_call(field, ctx, element_path)` renders one element's view call without its place wrapper.
    /// Why:
    /// a scope view draws its root element itself,
    /// while its parent wraps the whole scope in Cell or SlintPlace,
    /// and its declaration-order path passes to focus scopes and child components.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderViewCall(field: ElementField, ctx: ComponentCtx, elementPath: string): string
    /// ```
    pub(crate) fn render_view_call(
        &mut self,
        field: &ElementField,
        ctx: &ComponentCtx,
        element_path: &str,
    ) -> String {
        // The Kotlin receiver of this element's state, with `state.` inside a composable.
        let receiver = if field.field.is_empty() {
            "state".to_string()
        } else {
            format!("state.{}", field.field)
        };
        // The base type determines the call form.
        let base_type = field.element.borrow().base_type.clone();
        // A ListView element owns a `for` row delegate and is drawn by the list support.
        if let Some(delegate) =
            crate::checking_what_can_be_written::list_view_delegate(&field.element.borrow())
        {
            // The delegate child's index among the list element's children orders its rows in the focus path.
            let delegate_index = field
                .element
                .borrow()
                .children
                .iter()
                .position(|child| return element_ptr(child) == element_ptr(&delegate))
                .unwrap_or(0);
            return self.render_list_view(&receiver, &delegate, ctx, element_path, delegate_index);
        }
        // Build the element's own call, with children where the kind holds them.
        let call = match &base_type {
            // A user component instance calls its own generated composable, with its supplied children as content.
            ElementType::Component(component) => {
                // Slint's std-widget ScrollView is mapped to the support scroll view with its bars.
                if component.id == "ScrollView" {
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!(
                        "SlintScrollViewElement({receiver}, Modifier.slintOpacity({receiver})) {{\n{children}\n}}"
                    )
                } else if component.id == "AboutSlint" {
                    // Slint's AboutSlint draws an embedded logo on the desktop; Compose uses an empty placeholder for now.
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!("Empty({receiver}) {{\n{children}\n}}")
                } else {
                    let compose_name = names::compose_name(&component.id);
                    let children = field.element.borrow().children.clone();
                    let view = if children.is_empty() {
                        format!(
                            "SlintFocusOrderScope({element_path}) {{\n    {compose_name}({receiver})\n}}"
                        )
                    } else {
                        let accepted = crate::children_slots::accepted_default_slot(component);
                        match accepted {
                            Some(slot) => {
                                let body = if slot.in_layout {
                                    self.render_layout_children(&field.element, ctx, element_path)
                                } else {
                                    self.render_children(&field.element, ctx, element_path)
                                };
                                format!(
                                    "SlintFocusOrderScope({element_path}) {{\n    {compose_name}({receiver}) {{\n{body}\n}}\n}}"
                                )
                            }
                            None => {
                                self.current_location =
                                    crate::checking_what_can_be_written::location_of_element(
                                        &field.element.borrow(),
                                    );
                                self.refuse(format!(
                                    "children of `{}` can't be written as Compose yet",
                                    component.id
                                ));
                                format!(
                                    "SlintFocusOrderScope({element_path}) {{\n    {compose_name}({receiver})\n}}"
                                )
                            }
                        }
                    };
                    // A drawing-only component hands no supplied children on and is composed only while it shows;
                    // an app-drawn component paints its own body, so its empty Slint root must stay composed.
                    if !self.is_app_drawn(component)
                        && children.is_empty()
                        && let Some(drawing) = drawing_only_component(component)
                    {
                        let draws_itself_only = matches!(drawing, DrawingOnly::RootAlone);
                        format!(
                            "SlintShownComponent({receiver}, drawsItselfOnly = {draws_itself_only}) {{\n{view}\n}}"
                        )
                    } else {
                        view
                    }
                }
            }
            // A builtin element calls its support view.
            ElementType::Builtin(builtin) => match builtin.name.as_str() {
                // A text draws its characters and keeps the written state.
                "Text" | "SimpleText" | "ComplexText" => format!("Text({receiver})"),
                // A styled text draws its AnnotatedString under its defaults.
                "StyledText" => format!("StyledText({receiver})"),
                // A rectangle draws its fill and holds its children.
                "Rectangle" | "BasicBorderRectangle" | "BorderRectangle" => {
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!("Rectangle({receiver}) {{\n{children}\n}}")
                }
                // A touch area draws nothing and answers pointer, wheel, hover and press events.
                "TouchArea" => {
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!("SlintTouchAreaElement({receiver}) {{\n{children}\n}}")
                }
                // A focus scope receives keys, walks Tab order and reports focus changes.
                "FocusScope" => {
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!(
                        "SlintFocusScopeElement(state = {receiver}, orderPath = {element_path}) {{\n{children}\n}}"
                    )
                }
                // A picture draws its image.
                "Image" | "ImageItem" => format!("Image({receiver})"),
                // A text input draws the Compose text field support around its state and carries its focus order.
                "TextInput" => {
                    // A hidden input hands the wrapper's semantics to its own editable node, as Slint's AccessKit tree does.
                    let wrapper = text_input_wrapper_for(&field.element)
                        .and_then(|wrapper| return self.element_state_path(&wrapper, ctx));
                    if let Some(wrapper_path) = wrapper {
                        format!(
                            "SlintFocusOrderScope({element_path}) {{\n    TextInput({receiver}, accessibleWrapper = {wrapper_path})\n}}"
                        )
                    } else {
                        format!(
                            "SlintFocusOrderScope({element_path}) {{\n    TextInput({receiver})\n}}"
                        )
                    }
                }
                // An empty placeholder holds its children.
                "Empty" => {
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!("Empty({receiver}) {{\n{children}\n}}")
                }
                // A horizontal layout places its children in cells.
                "HorizontalLayout" => {
                    let cells = self.render_layout_children(&field.element, ctx, element_path);
                    let layout_call = format!("SlintHorizontalLayout({receiver}) {{\n{cells}\n}}");
                    self.wrap_layout_semantics(&field.element, &receiver, layout_call)
                }
                // A vertical layout places its children in cells.
                "VerticalLayout" => {
                    let cells = self.render_layout_children(&field.element, ctx, element_path);
                    let layout_call = format!("SlintVerticalLayout({receiver}) {{\n{cells}\n}}");
                    self.wrap_layout_semantics(&field.element, &receiver, layout_call)
                }
                // A Path draws its commands or child geometry inside its own state.
                "Path" => format!("Path({receiver})"),
                // A timer draws nothing and runs through its frame-clock effect.
                "Timer" => format!("TimerEffect({receiver})"),
                // A flexbox layout places its children in cells.
                "FlexboxLayout" => {
                    let cells = self.render_layout_children(&field.element, ctx, element_path);
                    format!("SlintFlexboxLayout({receiver}) {{\n{cells}\n}}")
                }
                // A Flickable holds scrolling content drawn by the scroll support.
                "Flickable" => {
                    let children = self.render_children(&field.element, ctx, element_path);
                    format!(
                        "SlintFlickableElement({receiver}, Modifier.slintOpacity({receiver})) {{\n{children}\n}}"
                    )
                }
                // A popup draws through SlintPopupWindow with its content made only while open.
                "PopupWindow" => self.render_popup_window(field, ctx, element_path),
                // Any other builtin was refused by the checker; a listing run needs no second noise line here.
                _ => String::new(),
            },
            // Globals and errors have no view.
            _ => String::new(),
        };
        if call.is_empty() {
            return call;
        }
        // An element with an authored Tooltip is wrapped in the tooltip support with its lazy Tip content.
        return self.wrap_with_tooltips(&field.element, call, ctx, element_path);
    }
}
