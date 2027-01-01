//! Wraps each layout child in a Cell that carries its state,
//! visibility and constraints.
//!
//! What:
//! `render_layout_children` walks a layout's children in declaration order,
//! inserts content cells at a slot,
//! renders nested scopes,
//! and wraps each child in a `Cell` with its constraints,
//! while leaving timers as plain effects.
//! Why:
//! a hidden cell keeps its place while an absent conditional cell contributes neither place nor spacing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // method on Writer rendering layout children as Cells
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose item and scope renderers build child views.
/// Why:
/// each layout cell renders its child through the tree writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// a layout finds its child fields and nested scopes through the component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from '../element';
/// ```
use super::super::element::ComponentCtx;

/// What:
/// `use super::super::{cell_constraint_arguments, element_ptr};` imports cell and address helpers.
/// Why:
/// each cell reads the child state's constraints and matching scopes uses element addresses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cellConstraintArguments, elementPtr } from '../mod';
/// ```
use super::super::element_sizes_and_addresses::{
    cell_constraint_arguments,
    element_ptr,
};

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// a timer child is emitted as its effect without taking a layout cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// a layout's parent element is passed as a shared element cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `impl Writer` here wraps each layout child in a Cell and inserts content at a slot.
/// Why:
/// a layout's cells carry visibility,
/// order and constraints beside the child's view call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method on Writer rendering layout children as Cells
/// ```
impl Writer {
    /// What:
    /// `render_layout_children(parent, ctx, focus_path)` wraps each layout child in a `Cell`,
    /// applying its `visible` binding.
    /// Why:
    /// a hidden cell keeps its place and spacing while drawing,
    /// touching and speaking nothing,
    /// an absent `if` cell contributes neither a place nor spacing,
    /// and each child keeps its declaration-order path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderLayoutChildren(parent: ElementRc, ctx: ComponentCtx, focusPath: string): string
    /// ```
    pub(crate) fn render_layout_children(
        &mut self,
        parent: &ElementRc,
        ctx: &ComponentCtx,
        focus_path: &str,
    ) -> String {
        // Collect children before rendering.
        let children = parent.borrow().children.clone();
        let mut cells: Vec<String> = Vec::new();
        // The slot position in this layout, when this layout is the component's @children parent.
        let slot_index = self
            .current_slot
            .as_ref()
            .filter(|slot| return slot.parent_ptr == element_ptr(parent))
            .map(|slot| return slot.insertion_index);
        for (child_index, child_element) in children.iter().enumerate() {
            // Supplied children become cells at the slot's written place among the layout's own cells.
            if slot_index == Some(child_index) {
                cells.push("content()".to_string());
            }
            let child = child_element.clone();
            // This child's declaration-order segment below the layout's path.
            let child_path = format!("{focus_path} + listOf({child_index})");
            // A nested scope renders its own conditional branch or loop, already wrapped in a Cell.
            let child_ptr = element_ptr(&child);
            let nested =
                ctx.scopes[self.current_scope]
                    .nested
                    .iter()
                    .copied()
                    .find(|scope_index| {
                        return element_ptr(&ctx.scopes[*scope_index].owner_element) == child_ptr;
                    });
            if let Some(scope_index) = nested {
                let text = self.render_nested_scope(scope_index, ctx, true, &child_path, None);
                if !text.is_empty() {
                    cells.push(text);
                }
                continue;
            }
            let field = ctx.scopes[self.current_scope]
                .by_ptr
                .get(&child_ptr)
                .and_then(|index| return ctx.scopes[self.current_scope].fields.get(*index))
                .cloned();
            let Some(found_field) = field else {
                continue;
            };
            // A timer is not a layout cell; its effect sits in the layout's content without taking space.
            let child_base = child.borrow().base_type.clone();
            if matches!(child_base, ElementType::Builtin(ref builtin) if builtin.name == "Timer") {
                let effect = self.render_view_call(&found_field, ctx, &child_path);
                if !effect.is_empty() {
                    cells.push(effect);
                }
                continue;
            }
            // The child's view call inside the cell.
            let inner = self.render_item(&found_field, ctx, true, &child_path);
            // The cell carries its state's layout info, written visibility, order and constraints.
            let receiver = format!("state.{}", found_field.field);
            let constraints =
                cell_constraint_arguments(&receiver, &found_field.element, Some(parent));
            // A child whose x or y is read records the place the layout gives its cell; others write nothing.
            let place_argument = if self.place_read(&found_field.element) {
                format!(", onPlaced = {{ x, y -> {receiver}.placeFromLayout(x, y) }}")
            } else {
                String::new()
            };
            let cell = format!(
                "Cell(source = {receiver}, visible = {receiver}.visible.value, layoutOrder = {receiver}.layoutOrder.value, {constraints}{place_argument}) {{\n{inner}\n}}"
            );
            cells.push(cell);
        }
        // A slot at the end of the layout's children comes after them all.
        if slot_index == Some(children.len()) {
            cells.push("content()".to_string());
        }
        return cells.join("\n");
    }
}
