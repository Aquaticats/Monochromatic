//! Helpers shared by every body writer:
//! Kotlin local names and early-return detection.
//!
//! What:
//! `local_variable_name` strips Slint's compiler prefix from a local variable name,
//! and `expression_contains_return` walks an expression tree for a return statement.
//! Why:
//! statements and callback lambdas share one local name spelling and one labeled-return rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function localVariableName(raw: string): string
//! function expressionContainsReturn(expression: Expression): boolean
//! ```

/// What:
/// `use super::super::names;` imports Kotlin property-name helpers.
/// Why:
/// a Slint local name becomes the same camelCase Kotlin identifier as a property name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// return detection walks every node of a written expression tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `local_variable_name(raw)` turns Slint's internal `local_x-y` name into a Kotlin local name.
/// Why:
/// the resolver prefixes lets with `local_`,
/// which is not part of the written name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function localVariableName(raw: string): string { return camel(raw.replace(/^local_/, '')); }
/// ```
pub(crate) fn local_variable_name(raw: &str) -> String {
    // Strip the compiler's prefix and camel-case the written name.
    let without_prefix = raw.strip_prefix("local_").unwrap_or(raw);
    return names::property_field(without_prefix);
}

/// What:
/// `expression_contains_return(expression)` says whether a body has a return statement anywhere.
/// Why:
/// a handler or value block with a return needs a labeled Kotlin lambda or run block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expressionContainsReturn(expression: Expression): boolean { let found = false; expression.visitRecursive(n => { if (n.type === 'ReturnStatement') found = true; }); return found; }
/// ```
pub(crate) fn expression_contains_return(expression: &Expression) -> bool {
    // Visit every node of the expression tree.
    let mut found = false;
    expression.visit_recursive(&mut |node| {
        if matches!(node, Expression::ReturnStatement(_)) {
            found = true;
        }
    });
    return found;
}
