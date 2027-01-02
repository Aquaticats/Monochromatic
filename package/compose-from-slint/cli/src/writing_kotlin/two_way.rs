//! Writes two-way bindings as `Prop.linkTwoWay` calls in a state class init.
//!
//! What:
//! each written `<=>` binding links the bound property to the property on its right-hand side
//! before the scope's ordinary property bindings are installed,
//! as Slint links two-way properties before its own property initializers.
//! Why:
//! the right-hand property's value or binding wins at the start,
//! and writes to either side must update the one shared property.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer emitting two-way links
//! ```

/// What:
/// `use super::element::{ComponentCtx, callback_signature};` imports the scope table and callback lookup.
/// Why:
/// links need each element's field path and must refuse callback aliases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentCtx, callbackSignature } from './element';
/// ```
use super::element::{
    ComponentCtx,
    callback_signature,
};

/// What:
/// `use super::names;` imports Kotlin name helpers.
/// Why:
/// links are written under written property names as Kotlin fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from './names';
/// ```
use super::names;

/// What:
/// `use super::writer_state::Writer;` imports the generation run's state record.
/// Why:
/// two-way link emission is a method on the shared writer state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from './writer_state';
/// ```
use super::writer_state::Writer;

/// What:
/// `use crate::checking_what_can_be_written::location_of_binding;` formats a binding's source line.
/// Why:
/// a writer-stage refusal for an unsupported two-way target names its file and line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfBinding } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::location_of_binding;

/// What:
/// `use i_slint_compiler::expression_tree::{Expression, TwoWayBinding};` imports expressions and link targets.
/// Why:
/// the link writer matches each written `<=>` target and skips its invalid placeholder expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression, TwoWayBinding } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::{
    Expression,
    TwoWayBinding,
};

/// What:
/// `use i_slint_compiler::native_class::PropertyVisibility;` imports which declarations are private.
/// Why:
/// an app-drawn state links only its public properties,
/// whose fields exist in its generated state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PropertyVisibility } from 'i-slint-compiler/native_class';
/// ```
use i_slint_compiler::native_class::PropertyVisibility;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building generated lines in a String.
/// Why:
/// each link is appended to the state class init text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `impl Writer` here holds `emit_two_way_links_for_scope`,
/// which writes `<=>` links into a state init.
/// Why:
/// linking two properties is kept apart from ordinary bindings so the right-hand side wins first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method on Writer emitting two-way links
/// ```
impl Writer {
    /// What:
    /// `emit_two_way_links_for_scope(ctx, scope_index, out, indent)` emits every `<=>` link of one scope.
    /// Why:
    /// links must run before ordinary bindings in the same scope,
    /// matching Slint's init order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitTwoWayLinksForScope(ctx: ComponentCtx, scopeIndex: number, out: string, indent: string): void
    /// ```
    pub(crate) fn emit_two_way_links_for_scope(
        &mut self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
        indent: &str,
        visible_only: bool,
    ) {
        // Walk each element field of this scope in declaration order.
        let fields = ctx.scopes[scope_index].fields.clone();
        for field in fields {
            // Collect the source bindings with a two-way link before writer calls borrow the element again.
            let links: Vec<(String, i_slint_compiler::expression_tree::BindingExpression)> = {
                let borrowed = field.element.borrow();
                let mut collected = Vec::new();
                for (name, cell) in borrowed.real_bindings() {
                    let binding = cell.borrow();
                    if binding.from_source && !binding.two_way_bindings.is_empty() {
                        collected.push((name.to_string(), binding.clone()));
                    }
                }
                collected
            };
            for (name, binding) in links {
                // An app-drawn state has no private fields for a private link to name.
                if visible_only {
                    let declaration = field
                        .element
                        .borrow()
                        .property_declarations
                        .get(name.as_str())
                        .map(|declaration| return declaration.visibility);
                    if declaration == Some(PropertyVisibility::Private) {
                        continue;
                    }
                }
                // The refusal location is the binding's written line.
                self.current_location = location_of_binding(&binding, &field.element.borrow());
                // A callback alias has no property link this piece can write.
                if callback_signature(&field.element, &name).is_some() {
                    self.refuse(format!(
                        "two-way binding between callbacks can't be written as Compose yet"
                    ));
                    continue;
                }
                // The Kotlin path of the bound left-hand property.
                let prefix = if field.is_root {
                    String::new()
                } else {
                    format!("{}.", field.field)
                };
                let target = format!("{prefix}{}", names::property_field(&name));
                // Link to each written right-hand side in order; the right-hand side's value wins.
                for two_way in &binding.two_way_bindings {
                    match two_way {
                        TwoWayBinding::Property {
                            property,
                            field_access,
                        } => {
                            if !field_access.is_empty() {
                                let path = field_access
                                    .iter()
                                    .map(|part| return part.as_str())
                                    .collect::<Vec<&str>>()
                                    .join(".");
                                self.refuse(format!(
                                    "two-way binding through struct field `{path}` can't be written as Compose yet"
                                ));
                                continue;
                            }
                            let other = self.property_path(property, ctx);
                            writeln!(out, "{indent}SlintLinks.installing {{ {target}.linkTwoWay({other}) }}")
                                .expect("writing into a String cannot fail");
                        }
                        TwoWayBinding::ModelData {
                            ..
                        } => {
                            self.refuse(format!(
                                "two-way binding into a repeated row's model data can't be written as Compose yet"
                            ));
                        }
                    }
                }
            }
        }
    }
}

/// What:
/// `is_invalid_two_way_binding(binding)` says whether the binding is only a `<=>` link without an expression.
/// Why:
/// the ordinary binding writer skips that placeholder so no `bind { Unit }` is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isValidTwoWayBinding(binding: BindingExpression): boolean {
///   return binding.twoWayBindings.length === 0 || binding.valueExpression.kind !== 'Invalid';
/// }
/// ```
pub(crate) fn has_ordinary_expression(
    binding: &i_slint_compiler::expression_tree::BindingExpression
) -> bool {
    // A binding with no two-way links always writes its expression.
    if binding.two_way_bindings.is_empty() {
        return true;
    }
    // Slint stores the link's right-hand side in the link list and leaves an Invalid placeholder expression.
    return !matches!(binding.value_expression(), Expression::Invalid);
}
