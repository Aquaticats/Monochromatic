//! Writes the layout cells and counted children a state class's binding init installs.
//!
//! What:
//! `emit_layout_cells_and_counted_children` writes a component slot's content cells,
//! a layout state's cells callback,
//! and a non-layout element's callbacks for the unplaced children it counts.
//! Why:
//! a layout's cells and the children a layout counts all read the same scope table
//! and must sit beside the bindings that install them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // method on Writer emitting layout cell and child callbacks
//! ```

/// What:
/// `use super::super::element_sizes_and_addresses::element_ptr;` imports the element cell address helper.
/// Why:
/// a layout's slot insertion is matched against the element's own address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementPtr } from '../element_sizes_and_addresses';
/// ```
use super::super::element_sizes_and_addresses::element_ptr;

/// What:
/// `use super::super::element_layout_info_contribution::element_is_layout;` imports the layout check.
/// Why:
/// only a non-layout element writes the callbacks for the children it counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { elementIsLayout } from '../element_layout_info_contribution';
/// ```
use super::super::element_layout_info_contribution::element_is_layout;

/// What:
/// `use super::super::element::{ComponentCtx, ElementField};` imports the scope table and element field record.
/// Why:
/// the callbacks read a component's child fields and nested scopes through the scope table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ComponentCtx, type ElementField } from '../element';
/// ```
use super::super::element::{
    ComponentCtx,
    ElementField,
};

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose layout lambda builders render cells.
/// Why:
/// the emitted callbacks ask the writer for their lambda bodies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../writer_state';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// a component instance and a builtin layout are told apart by their base kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building binding callback lines in a String.
/// Why:
/// the layout callbacks are appended to the state class text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `impl Writer` here emits the layout callbacks one element's bindings install.
/// Why:
/// a layout's cells,
/// a component slot's content cells and a non-layout element's counted children stay together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer emitting layout cell and child callbacks
/// ```
impl Writer {
    /// What:
    /// `emit_layout_cells_and_counted_children(ctx, scope_index, field, out, indent)`
    /// writes the callbacks that tell a layout its cells and tell a non-layout element which children it counts.
    /// Why:
    /// a component slot in a layout,
    /// a layout state and a non-layout element all install their cells in the same binding init.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitLayoutCellsAndCountedChildren(ctx: ComponentCtx, scopeIndex: number, field: ElementField, out: string, indent: string): void
    /// ```
    pub(crate) fn emit_layout_cells_and_counted_children(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
        field: ElementField,
        out: &mut String,
        indent: &str,
    ) {
        // The element record this field owns.
        let element = field.element.clone();
        // The base kind of the element decides whether it is a component instance, a layout or another element.
        let base_type = element.borrow().base_type.clone();
        // The target field prefix: empty for the root or a global, `field.` for a child.
        let prefix = if field.is_root {
            String::new()
        } else {
            format!("{bold}.", bold = field.field)
        };
        // A component instance whose slot is inside a layout tells that layout about its direct cell children.
        if let ElementType::Component(child_component) = &base_type {
            let slot_in_layout = matches!(
                crate::children_slots::accepted_default_slot(child_component),
                Some(slot) if slot.in_layout
            );
            let children = element.borrow().children.clone();
            if slot_in_layout && !children.is_empty() {
                let body =
                    self.layout_cells_lambda_body(ctx, scope_index, &element, &children, None);
                let content_prefix = if field.is_root {
                    String::new()
                } else {
                    format!("{}.", field.field)
                };
                writeln!(
                    out,
                    "{indent}{content_prefix}slintContentCells = {{ {body} }}"
                )
                .expect("writing into a String cannot fail");
            }
        }
        // A layout state holds the cells its pure info functions and its composable solve.
        let is_layout = matches!(
            &base_type,
            ElementType::Builtin(builtin)
                if matches!(
                    builtin.name.as_str(),
                    "HorizontalLayout" | "VerticalLayout" | "FlexboxLayout"
                )
        );
        if is_layout {
            let children = element.borrow().children.clone();
            let slot_insertion = self
                .current_slot
                .as_ref()
                .filter(|slot| return slot.parent_ptr == element_ptr(&element))
                .map(|slot| return slot.insertion_index);
            let body = self.layout_cells_lambda_body(
                ctx,
                scope_index,
                &element,
                &children,
                slot_insertion,
            );
            let target = if field.is_root {
                "cells".to_string()
            } else {
                format!("{}.cells", field.field)
            };
            writeln!(out, "{indent}{target} = {{ {body} }}")
                .expect("writing into a String cannot fail");
        }
        // A non-layout element merges the unplaced children that contribute layout info into its own info.
        if !element_is_layout(&element) {
            for (horizontal, method) in
                [(true, "addLayoutChildrenH"), (false, "addLayoutChildrenV")]
            {
                if let Some(body) =
                    self.layout_children_lambda_body(ctx, scope_index, &element, horizontal)
                {
                    writeln!(out, "{indent}{prefix}{method} {{ {body} }}")
                        .expect("writing into a String cannot fail");
                }
            }
        }
    }
}
