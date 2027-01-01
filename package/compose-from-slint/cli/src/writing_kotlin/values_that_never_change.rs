//! Which written values never change,
//! and which fields can store one.
//!
//! What:
//! `expression_is_constant` says whether an expression reads nothing that can change,
//! and `mapped_scroll_field_is_not_prop` names the scroll fields that have no place to store a value.
//! Why:
//! Slint keeps a constant stored,
//! so the generated Kotlin stores it too instead of working it out at every read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checks on a written value and its target
//! ```

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// a Flickable and a ScrollView are told apart from every other element by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// a value is constant when its whole expression tree is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// the field check reads the element's base kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `mapped_scroll_field_is_not_prop(element, name)` says whether a Flickable,
/// ScrollView or ListView field is not a plain Prop.
/// Why:
/// those fields are live scroll projections or FlickableProperty values with `bind` alone,
/// so a constant keeps its binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mappedScrollFieldIsNotProp(element: ElementRc, name: string): boolean { ... }
/// ```
pub(crate) fn mapped_scroll_field_is_not_prop(
    element: &ElementRc,
    name: &str,
) -> bool {
    let base = element.borrow().base_type.clone();
    return match &base {
        // A Flickable's pan switches and live offsets are not plain props.
        ElementType::Builtin(builtin) if builtin.name == "Flickable" => matches!(
            name,
            "interactive"
                | "mouse-drag-pan-enabled"
                | "content-x"
                | "content-y"
                | "content-width"
                | "content-height"
                | "viewport-x"
                | "viewport-y"
                | "viewport-width"
                | "viewport-height"
        ),
        // A ScrollView adds enabled, bar policies and its visible size over the same live fields.
        ElementType::Component(component) if component.id == "ScrollView" => matches!(
            name,
            "enabled"
                | "vertical-scrollbar-policy"
                | "horizontal-scrollbar-policy"
                | "visible-width"
                | "visible-height"
                | "interactive"
                | "mouse-drag-pan-enabled"
                | "content-x"
                | "content-y"
                | "content-width"
                | "content-height"
                | "viewport-x"
                | "viewport-y"
                | "viewport-width"
                | "viewport-height"
        ),
        // A ListView's offsets and visible size are live list projections.
        _ if crate::checking_what_can_be_written::list_view_delegate(&element.borrow())
            .is_some() =>
        {
            matches!(
                name,
                "content-x"
                    | "content-y"
                    | "content-width"
                    | "content-height"
                    | "viewport-x"
                    | "viewport-y"
                    | "viewport-width"
                    | "viewport-height"
                    | "visible-width"
                    | "visible-height"
            )
        }
        // Every other element's fields are plain props.
        _ => false,
    };
}

/// What:
/// `property_is_assigned_in_component(element, name)` says whether any written expression in the component assigns
/// this element's property.
/// Why:
/// a private or output property written by a callback after the screen reads it needs a Compose state cell,
/// while a
/// bound output property reads its inputs and needs none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function propertyIsAssignedInComponent(element: ElementRc, name: string): boolean { ... }
/// ```
pub(crate) fn property_is_assigned_in_component(
    element: &i_slint_compiler::object_tree::Element,
    name: &str,
) -> bool {
    // The component whose expressions may write the property.
    let Some(component) = element.enclosing_component.upgrade() else {
        return false;
    };
    // Whether an assignment to the target property was found.
    let mut found = false;
    // Visit every expression in the component and look for an assignment to the property.
    let mut check_expression = |expression: &Expression| {
        if found {
            return;
        }
        expression.visit_recursive(&mut |node| {
            if let Expression::SelfAssignment {
                lhs,
                ..
            } = node
            {
                if let Expression::PropertyReference(reference) = lhs.as_ref() {
                    let referenced = reference.element();
                    let referenced_borrow = referenced.borrow();
                    if std::ptr::eq(&*referenced_borrow, element)
                        && reference.declared_name() == name
                    {
                        found = true;
                    }
                }
            }
        });
    };
    i_slint_compiler::object_tree::recurse_elem(
        &component.root_element,
        &(),
        &mut |element_cell, _| {
            let borrowed = element_cell.borrow();
            for (_binding_name, cell) in borrowed.real_bindings() {
                let binding = cell.borrow();
                if binding.from_source {
                    check_expression(&binding.expression);
                }
            }
            for callbacks in borrowed.change_callbacks.values() {
                for expression in callbacks.borrow().iter() {
                    check_expression(expression);
                }
            }
            for state in &borrowed.states {
                for (_reference, expression, _node) in &state.property_changes {
                    check_expression(expression);
                }
            }
        },
    );
    return found;
}

/// What:
/// `expression_is_constant(expression)` says whether an expression depends on no property,
/// local or call.
/// Why:
/// Slint keeps such a value stored,
/// so the generated Kotlin installs it with `init` instead of recomputing a binding on every read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expressionIsConstant(expression: Expression): boolean { ... }
/// ```
pub(crate) fn expression_is_constant(expression: &Expression) -> bool {
    return match expression {
        // Literals and enum constants stand alone.
        Expression::StringLiteral(_)
        | Expression::NumberLiteral(_, _)
        | Expression::BoolLiteral(_)
        | Expression::EnumerationValue(_) => true,
        // Unary and cast wrappers keep a constant when their inner expression is constant.
        Expression::UnaryOp {
            sub,
            ..
        }
        | Expression::Cast {
            from: sub,
            ..
        } => expression_is_constant(sub),
        // Binary, condition and min/max expressions keep a constant when every operand is constant.
        Expression::BinaryExpression {
            lhs,
            rhs,
            ..
        }
        | Expression::MinMax {
            lhs,
            rhs,
            ..
        } => expression_is_constant(lhs) && expression_is_constant(rhs),
        Expression::Condition {
            condition,
            true_expr,
            false_expr,
            ..
        } => {
            expression_is_constant(condition)
                && expression_is_constant(true_expr)
                && expression_is_constant(false_expr)
        }
        // Array and struct literals hold constants when each member does.
        Expression::Array {
            values,
            ..
        } => values.iter().all(expression_is_constant),
        Expression::Struct {
            values,
            ..
        } => values.values().all(expression_is_constant),
        // Anything that reads state or calls a function is not constant.
        _ => false,
    };
}
