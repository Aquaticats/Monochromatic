//! Emits init callbacks,
//! changed callbacks and their composition-time property observes.
//!
//! What:
//! `emit_init_callbacks_for_scope` writes each element's init body in child-before-parent order,
//! `emit_change_callbacks_for_scope` registers changed callbacks on the state's props,
//! and `emit_changed_observes` reads each observed property during composition.
//! Why:
//! Slint runs init callbacks children first and changed callbacks after bindings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer emitting init and changed callbacks
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose body renderer builds callback text.
/// Why:
/// init and changed callback bodies are rendered with the writer's current parameters and location.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::{ComponentCtx, is_popup_window};` imports the scope table and popup check.
/// Why:
/// a popup's init and changed callbacks run in its content scope when it opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isPopupWindow, type ComponentCtx } from '../element';
/// ```
use super::super::element::{
    ComponentCtx,
    is_popup_window,
};

/// What:
/// `use super::super::names;` imports Kotlin property-name helpers.
/// Why:
/// changed callback targets spell written property names as Kotlin fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use super::support::expression_contains_return;` says whether a body has a return statement.
/// Why:
/// a changed callback with a return needs a labeled lambda.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expressionContainsReturn } from './support';
/// ```
use super::support::expression_contains_return;

/// What:
/// `use crate::checking_what_can_be_written::location_of_element;` formats an element's written line.
/// Why:
/// an init or changed callback refusal names the element's line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfElement } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::location_of_element;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// init and changed callback bodies are rendered from their stored expressions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building callback lines in a String.
/// Why:
/// init bodies,
/// changed callbacks and observes are appended to the state class or composable text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `impl Writer` here emits init callbacks,
/// changed callbacks and their composition-time observes for one scope.
/// Why:
/// callback registration and init order must match Slint's after-binding order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer emitting init and changed callback registration
/// ```
impl Writer {
    /// What:
    /// `emit_init_callbacks_for_scope(ctx, scope_index, out, indent)` writes every init body of one scope.
    /// Why:
    /// Slint runs a component's own init after the init of the elements it contains.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitInitCallbacksForScope(ctx: ComponentCtx, scopeIndex: number, out: string, indent: string): void
    /// ```
    pub(crate) fn emit_init_callbacks_for_scope(
        &mut self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
        indent: &str,
    ) {
        // Order fields by depth descending, then declaration order, so children run before their parents.
        let mut ordered: Vec<(usize, usize)> = ctx.scopes[scope_index]
            .fields
            .iter()
            .enumerate()
            .map(|(index, field)| return (index, field.depth))
            .collect();
        ordered.sort_by(|(left_index, left_depth), (right_index, right_depth)| {
            return right_depth
                .cmp(left_depth)
                .then(left_index.cmp(right_index));
        });
        for (field_index, _depth) in ordered {
            let Some(field) = ctx.scopes[scope_index].fields.get(field_index).cloned() else {
                continue;
            };
            // A PopupWindow's init runs in its content scope when it opens, not in the enclosing scope.
            if is_popup_window(&field.element) {
                continue;
            }
            // Find the written init binding on this element.
            let init_expression = {
                let borrowed = field.element.borrow();
                borrowed.real_bindings().find_map(|(name, cell)| {
                    if name != "init" {
                        return None;
                    }
                    let binding = cell.borrow();
                    if !binding.from_source {
                        return None;
                    }
                    return Some(binding.expression.clone());
                })
            };
            let Some(expression) = init_expression else {
                continue;
            };
            // The refusal location is the element's written line.
            self.current_location = location_of_element(&field.element.borrow());
            // Init bodies wait in the state class until the part around them has handed it its values.
            let old_in_composable = self.in_composable;
            self.in_composable = false;
            let body_text = self.render_init_body(&expression, ctx);
            self.in_composable = old_in_composable;
            if !body_text.is_empty() {
                writeln!(out, "{indent}SlintInitCode.later {{ {body_text} }}")
                    .expect("writing into a String cannot fail");
            }
        }
    }

    /// What:
    /// `emit_change_callbacks_for_scope(ctx, scope_index, out, indent)` registers every changed callback.
    /// Why:
    /// a changed callback runs later when the property differs from its last run value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitChangeCallbacksForScope(ctx, scopeIndex, out, indent): void
    /// ```
    pub(crate) fn emit_change_callbacks_for_scope(
        &mut self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
        indent: &str,
    ) {
        // Walk each element field in declaration order.
        let fields = ctx.scopes[scope_index].fields.clone();
        for field in fields {
            // A PopupWindow's changed callbacks belong to its content scope; a changed callback on it is refused there.
            if is_popup_window(&field.element) {
                continue;
            }
            // Collect each changed callback expression before writer calls borrow the element again.
            let callbacks: Vec<(String, Expression)> = {
                let borrowed = field.element.borrow();
                let mut collected = Vec::new();
                for (property_name, expressions) in &borrowed.change_callbacks {
                    for expression in expressions.borrow().iter() {
                        collected.push((property_name.to_string(), expression.clone()));
                    }
                }
                collected
            };
            for (property_name, expression) in callbacks {
                // The refusal location is the element's written line.
                self.current_location = location_of_element(&field.element.borrow());
                // The state path of this element's property.
                let prefix = if field.is_root {
                    String::new()
                } else {
                    format!("{}.", field.field)
                };
                let target = format!(
                    "{prefix}{}.onChanged",
                    names::property_field(&property_name)
                );
                // A changed handler with an early return needs a labeled lambda.
                let has_return = expression_contains_return(&expression);
                let return_label = if has_return {
                    Some("changed".to_string())
                } else {
                    None
                };
                let body_text =
                    self.render_changed_lambda(&expression, ctx, return_label.as_deref());
                if let Some(label_text) = return_label {
                    writeln!(out, "{indent}{target} {label_text}@{{ {body_text} }}")
                        .expect("writing into a String cannot fail");
                } else {
                    writeln!(out, "{indent}{target} {{ {body_text} }}")
                        .expect("writing into a String cannot fail");
                }
            }
        }
    }

    /// What:
    /// `emit_changed_observes(ctx, scope_index, out, indent)` reads changed properties in composition.
    /// Why:
    /// reading the bound property makes Compose re-evaluate it and report a changed value to the queue.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitChangedObserves(ctx, scopeIndex, out, indent): void
    /// ```
    pub(crate) fn emit_changed_observes(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
        indent: &str,
    ) {
        // Walk each element field and read each property that has a changed callback.
        for field in &ctx.scopes[scope_index].fields {
            // A PopupWindow's properties are read in its content scope, not the enclosing one.
            if is_popup_window(&field.element) {
                continue;
            }
            let property_names: Vec<String> = field
                .element
                .borrow()
                .change_callbacks
                .keys()
                .map(|name| return name.to_string())
                .collect();
            for property_name in property_names {
                // A changed `absolute-position` handler is queued by the layout's own `absolutePosition.set`;
                // observing it in composition would recompose the element whenever it merely scrolls.
                if property_name == "absolute-position" {
                    continue;
                }
                let prefix = if field.is_root {
                    String::new()
                } else {
                    format!("{}.", field.field)
                };
                let path = format!("state.{prefix}{}", names::property_field(&property_name));
                writeln!(out, "{indent}{path}.observe()")
                    .expect("writing into a String cannot fail");
            }
        }
    }
}
