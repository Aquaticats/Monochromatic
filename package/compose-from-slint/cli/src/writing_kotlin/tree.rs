//! Renders one component's written element tree as Compose calls.
//!
//! What:
//! it writes each written child in declaration order,
//! wraps a placed element in `SlintPlace`,
//! wraps a layout cell in `Cell`,
//! and calls the support view for each builtin or the generated composable for each user component.
//! Why:
//! declaration order is the reading and focus order,
//! and a written name stays visible in the generated call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer emitting the component's composable body
//! ```

// What: `use super::element::{ComponentCtx, ElementField, item_state_class};` imports the field table types.
// Why: the tree walk needs the Kotlin field and state class of each written element.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ComponentCtx, ElementField } from './element';
// ```
use super::element::{
    ComponentCtx,
    ElementField,
};

// What: `use super::{Writer, names};` imports the writer state and naming helpers.
// Why: composable and component names come from the written component id.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Writer, names } from './mod';
// ```
use super::{
    Writer,
    names,
};

// What: `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
// Why: the call depends on whether an element is a builtin item or a user component.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ElementType } from 'i-slint-compiler/element_type';
// ```
use i_slint_compiler::element_type::ElementType;

// What: `use i_slint_compiler::object_tree::ElementRc;` imports the shared element cell type.
// Why: children are walked by their compiler element records.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ElementRc } from 'i-slint-compiler/object_tree';
// ```
use i_slint_compiler::object_tree::ElementRc;

impl Writer {
    // What: `render_children(parent, ctx)` renders every written child of an element in declaration order.
    // Why: the root composable and every container element draw their children through this one walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renderChildren(parent: ElementRc, ctx: ComponentCtx): string
    // ```
    pub(super) fn render_children(
        &mut self,
        parent: &ElementRc,
        ctx: &ComponentCtx,
    ) -> String {
        // Collect children first so the element borrow ends before rendering.
        let children = parent.borrow().children.clone();
        // Render each child and join with newlines.
        let mut lines: Vec<String> = Vec::new();
        // The parent's Kotlin field, used to center an implicit-size child in the parent.
        let parent_field = ctx.lookup(parent).cloned();
        for child in children {
            let Some(field) = ctx.lookup(&child).cloned() else {
                continue;
            };
            let mut text = self.render_item(&field, ctx, false);
            // Slint centers a Text or Image with implicit size and no written place in its parent.
            if !text.is_empty()
                && is_implicit_size_element(&child)
                && !has_place_bindings(&child)
                && let Some(parent_field) = parent_field.as_ref()
            {
                let parent_width = if parent_field.is_root {
                    "state.assignedWidth".to_string()
                } else {
                    format!("state.{}.width.value", parent_field.field)
                };
                let parent_height = if parent_field.is_root {
                    "state.assignedHeight".to_string()
                } else {
                    format!("state.{}.height.value", parent_field.field)
                };
                let child_width = format!("state.{}.infoH().preferred", field.field);
                let child_height = format!("state.{}.infoV({child_width}).preferred", field.field);
                text = format!(
                    "SlintPlace(\n    (({parent_width} - {child_width}) / 2f),\n    (({parent_height} - {child_height}) / 2f),\n    {child_width},\n    {child_height}\n) {{\n{text}\n}}"
                );
            }
            if !text.is_empty() {
                lines.push(text);
            }
        }
        return lines.join("\n");
    }

    // What: `render_item(field, ctx, inside_layout)` renders one element's view call and its children.
    // Why: every element becomes one support view or generated composable call, possibly placed or celled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renderItem(field: ElementField, ctx: ComponentCtx, insideLayout: boolean): string
    // ```
    pub(super) fn render_item(
        &mut self,
        field: &ElementField,
        ctx: &ComponentCtx,
        inside_layout: bool,
    ) -> String {
        // The Kotlin receiver of this element's state.
        let receiver = format!("state.{}", field.field);
        // The base type determines the call form.
        let base_type = field.element.borrow().base_type.clone();
        // Build the element's own call, with children where the kind holds them.
        let call = match &base_type {
            // A user component instance calls its own generated composable.
            ElementType::Component(component) => {
                let compose_name = names::compose_name(&component.id);
                format!("{compose_name}({receiver})")
            }
            // A builtin element calls its support view.
            ElementType::Builtin(builtin) => {
                match builtin.name.as_str() {
                    // A text draws its characters and keeps the written state.
                    "Text" | "SimpleText" | "ComplexText" => format!("Text({receiver})"),
                    // A rectangle draws its fill and holds its children.
                    "Rectangle" | "BasicBorderRectangle" | "BorderRectangle" => {
                        let children = self.render_children(&field.element, ctx);
                        format!("Rectangle({receiver}) {{\n{children}\n}}")
                    }
                    // A touch area draws nothing and answers taps.
                    "TouchArea" => format!("TouchArea({receiver})"),
                    // A picture draws its image.
                    "Image" | "ImageItem" => format!("Image({receiver})"),
                    // An empty placeholder holds its children.
                    "Empty" => {
                        let children = self.render_children(&field.element, ctx);
                        format!("Empty({receiver}) {{\n{children}\n}}")
                    }
                    // A horizontal layout places its children in cells.
                    "HorizontalLayout" => {
                        let cells = self.render_layout_children(&field.element, ctx);
                        format!("SlintHorizontalLayout({receiver}) {{\n{cells}\n}}")
                    }
                    // A vertical layout places its children in cells.
                    "VerticalLayout" => {
                        let cells = self.render_layout_children(&field.element, ctx);
                        format!("SlintVerticalLayout({receiver}) {{\n{cells}\n}}")
                    }
                    // Any other builtin was refused by the checker.
                    _ => {
                        self.refuse(format!(
                            "`{}` can't be written as Compose yet",
                            builtin.name
                        ));
                        String::new()
                    }
                }
            }
            // Globals and errors have no view.
            _ => String::new(),
        };
        if call.is_empty() {
            return call;
        }
        // Inside a layout the parent's Cell already holds the element.
        if inside_layout {
            return call;
        }
        // A layout places itself; other placed elements get SlintPlace around them.
        let self_placing = matches!(
            base_type,
            ElementType::Builtin(ref builtin) if builtin.name == "HorizontalLayout" || builtin.name == "VerticalLayout"
        );
        if !self_placing && has_place_bindings(&field.element) {
            return format!(
                "SlintPlace({receiver}.x.value, {receiver}.y.value, {receiver}.width.value, {receiver}.height.value) {{\n{call}\n}}"
            );
        }
        return call;
    }

    // What: `render_layout_children(parent, ctx)` wraps each layout child in a `Cell`, applying its `visible` binding.
    // Why: a hidden cell keeps its place and spacing while drawing, touching and speaking nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renderLayoutChildren(parent: ElementRc, ctx: ComponentCtx): string
    // ```
    fn render_layout_children(
        &mut self,
        parent: &ElementRc,
        ctx: &ComponentCtx,
    ) -> String {
        // Collect children before rendering.
        let children = parent.borrow().children.clone();
        let mut cells: Vec<String> = Vec::new();
        for child in children {
            let Some(field) = ctx.lookup(&child).cloned() else {
                continue;
            };
            // The child's view call inside the cell.
            let inner = self.render_item(&field, ctx, true);
            // The cell carries its state's layout info, written visibility and layout order.
            let cell = format!(
                "Cell(source = state.{}, visible = state.{}.visible.value, layoutOrder = state.{}.layoutOrder.value) {{\n{inner}\n}}",
                field.field, field.field, field.field
            );
            cells.push(cell);
        }
        return cells.join("\n");
    }
}

// What: `has_place_bindings(element)` says whether an element writes x, y, width or height.
// Why: only an element with a written place is wrapped in SlintPlace; an unplaced text still draws.
//
// In TS you'd write (pseudocode):
// ```ts
// function hasPlaceBindings(element: ElementRc): boolean { return ['x','y','width','height'].some(n => sourceBinding(element, n)); }
// ```
fn has_place_bindings(element: &ElementRc) -> bool {
    // Inspect each binding name for a source-written place property.
    let borrowed = element.borrow();
    for (name, cell) in borrowed.real_bindings() {
        if matches!(name.as_str(), "x" | "y" | "width" | "height") && cell.borrow().from_source {
            return true;
        }
    }
    return false;
}

// What: `is_implicit_size_element(element)` says whether an element sizes itself from its content.
// Why: Slint centers an unplaced text or picture with implicit size in its parent.
//
// In TS you'd write (pseudocode):
// ```ts
// function isImplicitSizeElement(element: ElementRc): boolean { return ['Text', 'SimpleText', 'ComplexText', 'Image', 'ImageItem'].includes(element.baseType); }
// ```
fn is_implicit_size_element(element: &ElementRc) -> bool {
    // Inspect the element's base kind for an implicit-size builtin.
    let borrowed = element.borrow();
    return matches!(
        &borrowed.base_type,
        ElementType::Builtin(builtin)
            if matches!(
                builtin.name.as_str(),
                "Text" | "SimpleText" | "ComplexText" | "Image" | "ImageItem"
            )
    );
}
