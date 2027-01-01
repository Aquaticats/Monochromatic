//! Renders resolved Slint expressions as Kotlin expression text.
//!
//! What:
//! this top file matches an expression and calls the cast,
//! call and easing writers in sibling files,
//! `casting.rs` spells type casts and the float model check,
//! `call_helpers.rs` recognizes Flickable targets and markdown features,
//! `easing.rs` spells easing curves,
//! and `calls.rs` writes callbacks,
//! functions and builtin calls.
//! Why:
//! bindings,
//! conditions,
//! arithmetic and callbacks are most of the generated code.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `casting.rs`
//! - `call_helpers.rs`
//! - `easing.rs`
//! - `calls.rs`
//! - `mod.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './casting';
//! export * from './call_helpers';
//! export * from './easing';
//! export * from './calls';
//! ```

/// What:
/// `mod casting.rs` declares the sibling file that spells Slint casts and classifies float model types.
/// Why:
/// casts insert conversions for colors,
/// brushes,
/// numbers and text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './casting';
/// ```
mod casting;

/// What:
/// `mod call_helpers;` declares the sibling file that recognizes call targets and unsupported markdown.
/// Why:
/// the call writer refuses Flickable scroll-to and markdown outside the written subset by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './call_helpers';
/// ```
mod call_helpers;

/// What:
/// `mod easing;` declares the sibling file that spells one easing curve.
/// Why:
/// named curves map to runtime constants and a cubic bezier keeps its four controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './easing';
/// ```
mod easing;

/// What:
/// `mod calls;` declares the sibling file that writes callbacks,
/// functions and builtin calls.
/// Why:
/// callbacks become handler invocations and builtins become support helper calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './calls';
/// ```
mod calls;

/// What:
/// `use super::writer_state::Writer;` imports the writer state whose refusal and location fields the expression writer uses.
/// Why:
/// an unsupported expression records its refusal at the current `.slint` location.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from './mod';
/// ```
use super::writer_state::Writer;

/// What:
/// `use super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// property references,
/// repeaters and element references resolve through their component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from './element';
/// ```
use super::element::ComponentCtx;

/// What:
/// `use super::bodies::local_variable_name;` turns a Slint local name into a Kotlin local name.
/// Why:
/// a `ReadLocalVariable` expression spells the same local name statements declare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { localVariableName } from './bodies/mod';
/// ```
use super::bodies::local_variable_name;

/// What:
/// `use super::literals::{...};` imports literal and operator spelling helpers.
/// Why:
/// expression rendering shares one escaping and operator rule with the rest of the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { binaryOperator, floatLiteral, kotlinEscape, kotlinString, unaryOperator, variantName } from './literals';
/// ```
use super::literals::{
    binary_operator,
    float_literal,
    kotlin_string,
    unary_operator,
    variant_name,
};

/// What:
/// `use super::names;` imports Kotlin name helpers.
/// Why:
/// struct fields and enum constants are spelled as Kotlin identifiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from './names';
/// ```
use super::names;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// the expression writer matches every supported expression variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use i_slint_compiler::expression_types::{ImageReference, MinMaxOp, MouseCursorInner};` imports min/max,
/// cursor and picture source variants.
/// Why:
/// `min`/`max` becomes `minOf`/`maxOf`,
/// a mouse cursor names a support constant,
/// and a picture source names the Kotlin `Img` constructor with its natural size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ImageReference, MinMaxOp, MouseCursorInner } from 'i-slint-compiler/expression_types';
/// ```
use i_slint_compiler::expression_types::{
    ImageReference,
    MinMaxOp,
    MouseCursorInner,
};

/// What:
/// `use crate::image_source_size::natural_size;` imports the picture file header reader.
/// Why:
/// a generated `Img` carries the width and height Slint reads from its source before drawing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { naturalSize } from '../image_source_size';
/// ```
use crate::image_source_size::natural_size;

/// What:
/// `pub(crate) use self::casting::is_float_model_type;` exposes the float model check to the tree writer.
/// Why:
/// repeaters and ListViews ask the same expression type question as casts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { isFloatModelType } from './casting';
/// ```
pub(crate) use self::casting::is_float_model_type;

/// What:
/// `impl Writer` here matches one expression and renders it as a Kotlin expression string.
/// Why:
/// bindings,
/// conditions and statements all ask this one method for expression text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method on Writer rendering Slint expressions as Kotlin
/// ```
impl Writer {
    /// What:
    /// `ex(expression, ctx)` renders one resolved expression as a Kotlin expression string.
    /// Why:
    /// bindings and conditions need an expression value;
    /// statements are rendered by `statements`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ex(expression: Expression, ctx: ComponentCtx): string
    /// ```
    pub(crate) fn ex(
        &mut self,
        expression: &Expression,
        ctx: &ComponentCtx,
    ) -> String {
        // Match each expression variant the writer can spell.
        match expression {
            // A string literal becomes a Kotlin string literal with escapes.
            Expression::StringLiteral(text) => return kotlin_string(text),
            // An Int number literal becomes a Kotlin Int literal; any other number becomes a Float literal.
            Expression::NumberLiteral(value, _unit) => {
                if matches!(expression.ty(), i_slint_compiler::langtype::Type::Int32) {
                    return format!("{}", *value as i64);
                }
                return float_literal(*value);
            }
            // A boolean literal becomes a Kotlin boolean.
            Expression::BoolLiteral(value) => {
                if *value {
                    return "true".to_string();
                }
                return "false".to_string();
            }
            // A parameter reference names the function's or handler lambda's Kotlin parameter.
            Expression::FunctionParameterReference {
                index,
                ..
            } => {
                let parameter = self.current_parameters.get(*index).cloned();
                if let Some(parameter_name) = parameter {
                    return parameter_name;
                }
                return format!("a{index}");
            }
            // A local variable reads its Kotlin val under the written name.
            Expression::ReadLocalVariable {
                name,
                ..
            } => return local_variable_name(name),
            // A property reference reads the property's `Prop` value.
            Expression::PropertyReference(reference) => {
                return self.property_value(reference, ctx);
            }
            // A repeated row's item reads its row state's item Prop.
            Expression::RepeaterModelReference {
                element,
            } => {
                let Some(owner) = element.upgrade() else {
                    self.refuse(
                        "a repeated row's item outside its row can't be written as Compose yet"
                            .to_string(),
                    );
                    return "Unit".to_string();
                };
                let Some(scope_index) = ctx.scope_for_repeater_element(&owner) else {
                    self.refuse(
                        "a repeated row's item outside its row can't be written as Compose yet"
                            .to_string(),
                    );
                    return "Unit".to_string();
                };
                let Some(chain) = ctx.resolve_scope_chain(self.current_scope, scope_index) else {
                    self.refuse(
                        "a repeated row's item outside its row can't be written as Compose yet"
                            .to_string(),
                    );
                    return "Unit".to_string();
                };
                let field = ctx.scopes[scope_index].model_field.clone();
                return self.scope_value_path(&chain, &field);
            }
            // A repeated row's index reads its row state's index Prop.
            Expression::RepeaterIndexReference {
                element,
            } => {
                let Some(owner) = element.upgrade() else {
                    self.refuse(
                        "a repeated row's index outside its row can't be written as Compose yet"
                            .to_string(),
                    );
                    return "Unit".to_string();
                };
                let Some(scope_index) = ctx.scope_for_repeater_element(&owner) else {
                    self.refuse(
                        "a repeated row's index outside its row can't be written as Compose yet"
                            .to_string(),
                    );
                    return "Unit".to_string();
                };
                let Some(chain) = ctx.resolve_scope_chain(self.current_scope, scope_index) else {
                    self.refuse(
                        "a repeated row's index outside its row can't be written as Compose yet"
                            .to_string(),
                    );
                    return "Unit".to_string();
                };
                let field = ctx.scopes[scope_index].index_field.clone();
                return self.scope_value_path(&chain, &field);
            }
            // A struct field reads the Kotlin data class property beside its struct value.
            Expression::StructFieldAccess {
                base,
                name,
            } => {
                let inner = self.ex(base, ctx);
                return format!("({inner}).{}", names::camel(name));
            }
            // An array index reads the Kotlin list at the index as an Int.
            Expression::ArrayIndex {
                array,
                index,
            } => {
                let list = self.ex(array, ctx);
                let position = self.ex(index, ctx);
                // An Int index needs no conversion; Kotlin lists already take an Int.
                if matches!(index.ty(), i_slint_compiler::langtype::Type::Int32) {
                    return format!("({list})[({position})]");
                }
                return format!("({list})[({position}).toInt()]");
            }
            // An array literal becomes a Kotlin list.
            Expression::Array {
                values,
                ..
            } => {
                let mut rendered: Vec<String> = Vec::new();
                for value in values {
                    rendered.push(self.ex(value, ctx));
                }
                return format!("listOf({})", rendered.join(", "));
            }
            // A struct literal becomes a Kotlin data class constructed with named arguments.
            Expression::Struct {
                ty,
                values,
            } => {
                let class_name = self.structure(ty);
                let mut rendered: Vec<String> = Vec::new();
                for (field, value) in values {
                    let text = self.ex(value, ctx);
                    rendered.push(format!("{} = {text}", names::camel(field)));
                }
                return format!("{class_name}({})", rendered.join(", "));
            }
            // An enum value names the Kotlin enum constant.
            Expression::EnumerationValue(value) => {
                let class_name = self.enumeration(&value.enumeration);
                let constant = value
                    .enumeration
                    .values
                    .get(value.value)
                    .map_or_else(|| return String::new(), |name| return names::pascal(name));
                return format!("{class_name}.{constant}");
            }
            // An easing curve names one of the runtime's curve factories.
            Expression::EasingCurve(curve) => return self.easing_text(curve),
            // A mouse cursor names the support MouseCursor constant.
            Expression::MouseCursor(cursor) => {
                match cursor {
                    // A built-in cursor holds its enumeration value.
                    MouseCursorInner::BuiltIn(inner) => {
                        if let Expression::EnumerationValue(value) = inner.as_ref() {
                            let constant = value.enumeration.values.get(value.value).map_or_else(
                                || return String::new(),
                                |name| return names::pascal(name),
                            );
                            return format!("MouseCursor.{constant}");
                        }
                    }
                    // A custom picture cursor is not written yet.
                    MouseCursorInner::CustomMouseCursor {
                        ..
                    } => {}
                }
                self.refuse("a custom mouse cursor can't be written as Compose yet".to_string());
                return "MouseCursor.Default".to_string();
            }
            // A cast converts to the target Kotlin type.
            Expression::Cast {
                from,
                to,
            } => return self.cast_expression(from, to, ctx),
            // A binary operation wraps its two operands in parentheses.
            Expression::BinaryExpression {
                lhs,
                rhs,
                op,
                ..
            } => {
                let left = self.ex(lhs, ctx);
                let right = self.ex(rhs, ctx);
                let kotlin_op = binary_operator(*op);
                return format!("({left} {kotlin_op} {right})");
            }
            // A unary operation wraps its operand.
            Expression::UnaryOp {
                sub,
                op,
            } => {
                let inner = self.ex(sub, ctx);
                return format!("({} {inner})", unary_operator(*op));
            }
            // A condition becomes a Kotlin `if` expression.
            Expression::Condition {
                condition,
                true_expr,
                false_expr,
                ..
            } => {
                let test = self.ex(condition, ctx);
                let on_true = self.ex(true_expr, ctx);
                let on_false = self.ex(false_expr, ctx);
                return format!("(if ({test}) {on_true} else {on_false})");
            }
            // A `min`/`max` call becomes Kotlin's `minOf`/`maxOf`.
            Expression::MinMax {
                lhs,
                rhs,
                op,
                ..
            } => {
                let left = self.ex(lhs, ctx);
                let right = self.ex(rhs, ctx);
                let function = match op {
                    MinMaxOp::Min => "minOf",
                    MinMaxOp::Max => "maxOf",
                };
                return format!("{function}({left}, {right})");
            }
            // A callback or builtin call becomes a Kotlin invocation or helper call.
            Expression::FunctionCall {
                function,
                arguments,
                ..
            } => return self.call_expression(function, arguments, ctx),
            // An image reference names the picture and its source size for the host's loader.
            Expression::ImageReference {
                resource_ref,
                ..
            } => {
                // An absent picture needs no loader entry or size.
                if matches!(resource_ref, ImageReference::None) {
                    return "Img.NONE".to_string();
                }
                // A picture whose source header cannot be read has no known size.
                let Some((width, height)) = natural_size(resource_ref) else {
                    self.refuse(
                        "`Image` source can't be written as Compose yet because its size can't be known without drawing it"
                            .to_string(),
                    );
                    return "Img.NONE".to_string();
                };
                // The path text names the picture in the host's loader.
                let name = match resource_ref {
                    // A source file or built-in style path keeps its path text.
                    ImageReference::Source {
                        path,
                        ..
                    } => path.to_string(),
                    // An embedded picture has no external path to name.
                    _ => String::new(),
                };
                return format!(
                    "Img({}, {}f, {}f)",
                    kotlin_string(&name),
                    float_literal(width as f64),
                    float_literal(height as f64)
                );
            }
            // An element handed on as a value names its Kotlin state object.
            Expression::ElementReference(element) => {
                let Some(owner) = element.upgrade() else {
                    self.refuse(
                        "an element reference outside this component can't be written as Compose yet"
                            .to_string(),
                    );
                    return "Unit".to_string();
                };
                let Some(path) = self.element_state_path(&owner, ctx) else {
                    self.refuse(
                        "an element reference outside this component can't be written as Compose yet"
                            .to_string(),
                    );
                    return "Unit".to_string();
                };
                return path;
            }
            // A code block used as a value runs its statements and yields the last expression.
            Expression::CodeBlock(statements) => return self.block_value(statements, ctx),
            // Any other expression is refused by its variant name.
            other => {
                let variant = variant_name(other);
                self.refuse(format!(
                    "expression `{variant}` can't be written as Compose yet"
                ));
                return "Unit".to_string();
            }
        }
    }
}
