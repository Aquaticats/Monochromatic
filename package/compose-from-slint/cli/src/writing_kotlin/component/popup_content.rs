//! Installs a PopupWindow's own bindings and init when its content scope opens.
//!
//! What:
//! `emit_popup_element_bindings` writes place,
//! size and close policy bindings on the open state,
//! and `emit_popup_element_init_callback` runs its init with its children each opening.
//! Why:
//! Slint's popup component is made when shown and its init runs each time it opens.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer emitting popup bindings and init
//! ```

/// What:
/// `use super::support::binding_field_name;` imports the shared callback field mapping.
/// Why:
/// popup callback bindings use the same handler field names as component callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bindingFieldName } from './support';
/// ```
use super::support::binding_field_name;

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose binding and expression writers render popup text.
/// Why:
/// popup bindings and init bodies use the same property binding writer as components.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::{ComponentCtx, callback_signature};` imports the scope table and callback lookup.
/// Why:
/// a popup binding becomes a handler lambda when the written name is a callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { callbackSignature, type ComponentCtx } from '../element';
/// ```
use super::super::element::{
    ComponentCtx,
    callback_signature,
};

/// What:
/// `use crate::checking_what_can_be_written::{location_of_binding, location_of_element};` imports location text helpers.
/// Why:
/// a popup binding or init refusal names its written `.slint` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfBinding, locationOfElement } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::{
    location_of_binding,
    location_of_element,
};

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building popup lines in a String.
/// Why:
/// popup bindings and init are appended to the content state class init.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `impl Writer` here installs a PopupWindow's own bindings and init callback in its content scope.
/// Why:
/// a popup's place,
/// size,
/// close policy and init exist only while its content state is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer emitting popup bindings and init
/// ```
impl Writer {
    /// What:
    /// `emit_popup_element_bindings(element, ctx, out, indent)` writes a PopupWindow's own bindings.
    /// Why:
    /// its place,
    /// size and close policy bind on the open state the parent holds while the content state exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitPopupElementBindings(element, ctx, out, indent): void
    /// ```
    pub(crate) fn emit_popup_element_bindings(
        &mut self,
        element: &i_slint_compiler::object_tree::ElementRc,
        ctx: &ComponentCtx,
        out: &mut String,
        indent: &str,
    ) {
        // The Kotlin prefix resolving to the popup's open state from the content scope.
        let Some((prefix, _is_root)) = self.resolved_element_prefix(element, ctx) else {
            self.current_location = location_of_element(&element.borrow());
            self.refuse(
                "a `PopupWindow` outside this component can't be written as Compose yet"
                    .to_string(),
            );
            return;
        };
        // Clone the source bindings before rendering any expression.
        let bindings: Vec<(String, i_slint_compiler::expression_tree::BindingExpression)> = {
            let borrowed = element.borrow();
            let mut collected = Vec::new();
            for (name, cell) in borrowed.real_bindings() {
                let binding = cell.borrow().clone();
                if binding.from_source {
                    collected.push((name.to_string(), binding));
                }
            }
            collected
        };
        // Remember which properties got a source binding so state-only ones are emitted once.
        let mut emitted_properties: Vec<String> = Vec::new();
        for (name, binding) in bindings {
            // init runs after the children; is-open is a read-only output and its binding is refused by the checker.
            if name == "init" || name == "is-open" {
                continue;
            }
            self.current_location = location_of_binding(&binding, &element.borrow());
            if let Some(signature) = callback_signature(element, &name) {
                let target_field = binding_field_name(&name);
                let target = format!("{prefix}{target_field}");
                let lambda = self.render_handler_lambda(&binding.expression, &signature, ctx);
                writeln!(out, "{indent}{target}.f = {lambda}")
                    .expect("writing into a String cannot fail");
            } else {
                emitted_properties.push(name.clone());
                self.emit_property_binding(
                    out,
                    indent,
                    &prefix,
                    element,
                    &name,
                    Some(&binding),
                    ctx,
                );
            }
        }
        // A popup property changed only by its states still needs a binding from the written default.
        for name in self.state_property_names(element) {
            if emitted_properties.contains(&name) {
                continue;
            }
            let base_binding = element
                .borrow()
                .binding(&name)
                .map(|binding| return binding.clone());
            self.emit_property_binding(
                out,
                indent,
                &prefix,
                element,
                &name,
                base_binding.as_ref(),
                ctx,
            );
        }
    }

    /// What:
    /// `emit_popup_element_init_callback(element, ctx, out, indent)` runs a PopupWindow's own init on open.
    /// Why:
    /// Slint's popup component is made when shown,
    /// so its init runs with its children each opening.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitPopupElementInitCallback(element, ctx, out, indent): void
    /// ```
    pub(crate) fn emit_popup_element_init_callback(
        &mut self,
        element: &i_slint_compiler::object_tree::ElementRc,
        ctx: &ComponentCtx,
        out: &mut String,
        indent: &str,
    ) {
        // Find the written init binding on the popup element.
        let init_expression = {
            let borrowed = element.borrow();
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
            return;
        };
        self.current_location = location_of_element(&element.borrow());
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
