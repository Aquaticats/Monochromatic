//! Kotlin property references,
//! assignments and preferred-size lookups.
//!
//! What:
//! turns one property reference into the Kotlin `Prop.value` read,
//! the field path for assignment or a call
//! to the element's pure `infoH`/`infoV` function.
//! Why:
//! property reads are the most frequent expression and always go through the `Prop` value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer resolving property references
//! ```

// What: `use super::{Writer, element_ptr, names};` imports the writer state, address helper and naming helpers.
// Why: resolving a reference compares element addresses and spells Kotlin field names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Writer, elementPtr, names } from './mod';
// ```
use super::{
    Writer,
    element::ComponentCtx,
    element_ptr,
    literals::binary_operator,
    names,
};
// What: `use std::rc::Rc;` imports the shared pointer compiler components live in.
// Why: a repeated or conditional root is told from the component root by pointer equality.
//
// In TS you'd write (pseudocode):
// ```ts
// // Objects are garbage collected; no reference-count type is needed.
// ```
use i_slint_compiler::expression_tree::Expression;
use std::rc::Rc;

impl Writer {
    // What: `statements(expression, ctx)` renders a callback or block expression as Kotlin statements.
    // Why: a callback body runs statements that assign properties or call callbacks, not produce one value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // statements(expression: Expression, ctx: ComponentCtx): string
    // ```
    pub(super) fn statements(
        &mut self,
        expression: &Expression,
        ctx: &ComponentCtx,
    ) -> String {
        // A list view's scroll calls move the live list instead of a stored property.
        if let Expression::FunctionCall {
            function,
            arguments,
            ..
        } = expression
        {
            if let Some(text) = self.list_view_call(function, arguments, ctx) {
                return text;
            }
        }
        // A code block runs its statements in order.
        if let Expression::CodeBlock(statements) = expression {
            let mut rendered: Vec<String> = Vec::new();
            for statement in statements {
                let text = self.statements(statement, ctx);
                if !text.is_empty() {
                    rendered.push(text);
                }
            }
            return rendered.join("; ");
        }
        // A property assignment writes through the property's setter, clearing any binding as Slint does.
        if let Expression::SelfAssignment {
            lhs,
            rhs,
            op,
            ..
        } = expression
        {
            if let Expression::PropertyReference(reference) = lhs.as_ref() {
                let path = self.property_path(reference, ctx);
                let value = self.ex(rhs, ctx);
                if *op == '=' {
                    return format!("{path}.set({value})");
                }
                let current = format!("{path}.value");
                let kotlin_op = binary_operator(*op);
                return format!("{path}.set({current} {kotlin_op} {value})");
            }
            self.refuse(
                "an assignment to a non-property can't be written as Compose yet".to_string(),
            );
            return "Unit".to_string();
        }
        // A conditional runs one branch as statements.
        if let Expression::Condition {
            condition,
            true_expr,
            false_expr,
            ..
        } = expression
        {
            let test = self.ex(condition, ctx);
            let on_true = self.statements(true_expr, ctx);
            let on_false = self.statements(false_expr, ctx);
            return format!("if ({test}) {{ {on_true} }} else {{ {on_false} }}");
        }
        // A return statement carries its optional value.
        if let Expression::ReturnStatement(value) = expression {
            if let Some(returned) = value {
                let text = self.ex(returned, ctx);
                return format!("return {text}");
            }
            return "return".to_string();
        }
        // Any other expression is a statement by its value.
        let text = self.ex(expression, ctx);
        return format!("{text}; Unit");
    }

    // What: `property_value(reference, ctx)` reads a property's `Prop` value, or calls an info function.
    // Why: `preferred-width` and `preferred-height` are pure info functions, not stored properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // propertyValue(reference: NamedReference, ctx: ComponentCtx): string
    // ```
    pub(super) fn property_value(
        &mut self,
        reference: &i_slint_compiler::namedreference::NamedReference,
        ctx: &ComponentCtx,
    ) -> String {
        // The written property name.
        let name = reference.declared_name().to_string();
        // Preferred size reads go through the element's info functions.
        if name == "preferred-width" || name == "preferred-height" {
            let element = reference.element();
            let Some(prefix) = self.element_prefix(&element, ctx) else {
                return "0f".to_string();
            };
            if name == "preferred-width" {
                return format!("{prefix}infoH().preferred");
            }
            // Height-for-width: ask for vertical info at the element's width binding, or zero.
            let width_expression = {
                let borrowed = element.borrow();
                let mut found: Option<Expression> = None;
                for (binding_name, cell) in borrowed.real_bindings() {
                    if binding_name == "width" {
                        let binding = cell.borrow();
                        if binding.from_source {
                            found = Some(binding.expression.clone());
                        }
                    }
                }
                found
            };
            let width_text = match width_expression {
                Some(expression) => self.ex(&expression, ctx),
                None => "0f".to_string(),
            };
            return format!("{prefix}infoV({width_text}).preferred");
        }
        // A global property reads from its Kotlin object.
        let element = reference.element();
        if let Some(object_name) = self.global_objects.get(&element_ptr(&element)) {
            return format!("{object_name}.{}.value", names::property_field(&name));
        }
        // A component element property reads from its state field, possibly through enclosing scopes.
        let Some((prefix, is_root)) = self.resolved_element_prefix(&element, ctx) else {
            self.refuse(format!(
                "property `{name}` on an element outside this component can't be written as Compose yet"
            ));
            return "0f".to_string();
        };
        // A read of a component root's own width or height uses the size Compose assigned to this call.
        if is_root {
            if name == "width" || name == "height" {
                // A repeated or conditional scope root keeps its written size binding, which is the size it was drawn at.
                let component_root = element
                    .borrow()
                    .enclosing_component
                    .upgrade()
                    .is_some_and(|component| return Rc::ptr_eq(&component.root_element, &element));
                let written_size = !component_root && {
                    let borrowed = element.borrow();
                    borrowed.real_bindings().any(|(binding_name, cell)| {
                        return binding_name.as_str() == name && cell.borrow().from_source;
                    })
                };
                if written_size {
                    return format!("{prefix}{}.value", names::property_field(&name));
                }
                if name == "width" {
                    return format!("{prefix}assignedWidth");
                }
                return format!("{prefix}assignedHeight");
            }
        }
        return format!("{prefix}{}.value", names::property_field(&name));
    }

    // What: `scope_value_path(outer_chain, field)` reads one row model or index Prop from an enclosing scope.
    // Why: a nested `if` reads the item and index of the `for` scope that encloses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scopeValuePath(outerChain: string[], field: string): string
    // ```
    pub(super) fn scope_value_path(
        &self,
        outer_chain: &[String],
        field: &str,
    ) -> String {
        // The composable names its own state `state`; the state class names it directly.
        let mut path = String::new();
        if self.in_composable {
            path.push_str("state.");
        }
        // Each skipped scope is read through its `outer` property.
        for hop in outer_chain {
            path.push_str(hop);
            path.push('.');
        }
        // Finish with the row's model or index Prop read.
        path.push_str(field);
        path.push_str(".value");
        return path;
    }

    // What: `list_view_call(function, arguments, ctx)` renders a ListView function call when the callee is one.
    // Why: `results.ensure-row-visible(row, behavior)` moves the live list instead of refusing a user function call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // listViewCall(function: Callable, arguments: Expression[], ctx: ComponentCtx): string | undefined {
    //   if (function.kind === 'Function' && function.name === 'ensure-row-visible') { return `${path}(${args[0]}, ${args[1]}); Unit`; }
    //   return undefined;
    // }
    // ```
    fn list_view_call(
        &mut self,
        function: &i_slint_compiler::expression_tree::Callable,
        arguments: &[Expression],
        ctx: &ComponentCtx,
    ) -> Option<String> {
        // An element function call names the element through its NamedReference.
        let i_slint_compiler::expression_tree::Callable::Function(reference) = function else {
            return None;
        };
        // Only ensure-row-visible is written for a ListView element.
        if reference.declared_name().as_str() != "ensure-row-visible" {
            return None;
        }
        // The element that declares the function is the list that moves.
        let element = reference.element();
        if crate::checking_what_can_be_written::list_view_delegate(&element.borrow()).is_none() {
            return None;
        }
        // Two arguments are the row and the scroll behavior.
        if arguments.len() != 2 {
            return None;
        }
        // The Kotlin path is the element's field followed by the camelCase function name.
        let path = self.property_path(reference, ctx);
        let row = self.ex(&arguments[0], ctx);
        let behavior = self.ex(&arguments[1], ctx);
        return Some(format!("{path}({row}, {behavior}); Unit"));
    }

    // What: `property_path(reference, ctx)` names the Kotlin property field without `.value`.
    // Why: assignments call `.set(...)` on the field, and callback calls read `.f`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // propertyPath(reference: NamedReference, ctx: ComponentCtx): string
    // ```
    pub(super) fn property_path(
        &mut self,
        reference: &i_slint_compiler::namedreference::NamedReference,
        ctx: &ComponentCtx,
    ) -> String {
        // The written property name.
        let name = reference.declared_name().to_string();
        // The element that declares the property.
        let element = reference.element();
        // A global property lives on its Kotlin object.
        if let Some(object_name) = self.global_objects.get(&element_ptr(&element)) {
            return format!("{object_name}.{}", names::property_field(&name));
        }
        // A component element property lives on its state field.
        let Some(prefix) = self.element_prefix(&element, ctx) else {
            self.refuse(format!(
                "property `{name}` on an element outside this component can't be written as Compose yet"
            ));
            return "0f".to_string();
        };
        return format!("{prefix}{}", names::property_field(&name));
    }

    // What: `element_prefix(element, ctx)` returns the Kotlin path prefix to an element's state object.
    // Why: root properties are fields of the scope class itself and child properties sit on the child's field,
    // while an enclosing scope is reached through its `outer` property.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // elementPrefix(element: ElementRc, ctx: ComponentCtx): string | undefined
    // ```
    fn element_prefix(
        &self,
        element: &i_slint_compiler::object_tree::ElementRc,
        ctx: &ComponentCtx,
    ) -> Option<String> {
        // A global element's prefix is its object name.
        if let Some(object_name) = self.global_objects.get(&element_ptr(element)) {
            return Some(format!("{object_name}."));
        }
        return Some(self.resolved_element_prefix(element, ctx)?.0);
    }

    // What: `resolved_element_prefix(element, ctx)` builds the access path and says whether it is a scope root.
    // Why: a scope root's width and height read the size Compose assigned rather than a Prop binding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resolvedElementPrefix(element: ElementRc, ctx: ComponentCtx): [string, boolean] | undefined
    // ```
    fn resolved_element_prefix(
        &self,
        element: &i_slint_compiler::object_tree::ElementRc,
        ctx: &ComponentCtx,
    ) -> Option<(String, bool)> {
        // Find the element from the scope whose code is being written, walking up enclosing scopes.
        let resolved = ctx.resolve_element(self.current_scope, element_ptr(element))?;
        // The composable names its own state `state`; the state class names it directly.
        let mut prefix = String::new();
        if self.in_composable {
            prefix.push_str("state.");
        }
        // Each enclosing scope is read through its `outer` property.
        for hop in &resolved.outer_chain {
            prefix.push_str(hop);
            prefix.push('.');
        }
        // A child field sits on the state object; a scope root's properties sit on the state class itself.
        if !resolved.is_root {
            prefix.push_str(&resolved.field);
            prefix.push('.');
        }
        return Some((prefix, resolved.is_root));
    }
}
