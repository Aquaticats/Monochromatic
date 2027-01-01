//! Classifies float model types and spells Slint casts as Kotlin conversions.
//!
//! What:
//! `is_float_model_type` says whether a model or number type renders as Kotlin Float,
//! and `cast_expression` turns casts to color,
//! brush,
//! int,
//! float,
//! string,
//! model and named structs into Kotlin forms.
//! Why:
//! Slint inserts casts for these targets and each has one Kotlin spelling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function isFloatModelType(t: Type): boolean
//! // method on Writer spelling casts
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose expression renderer renders cast operands.
/// Why:
/// each cast conversion wraps or reuses its inner expression text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// cast operand expressions resolve through the component being written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from '../element';
/// ```
use super::super::element::ComponentCtx;

/// What:
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// struct casts name Kotlin data class fields in camelCase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// cast matching inspects number literals and inner struct expressions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `is_float_model_type(t)` says whether a Slint type is already a Kotlin Float.
/// Why:
/// Float,
/// lengths,
/// durations,
/// angles and percentages all map to Float,
/// so no conversion method is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFloatModelType(t: Type): boolean { return t === Float32 || t.as_unit_product() !== undefined; }
/// ```
pub(crate) fn is_float_model_type(t: &i_slint_compiler::langtype::Type) -> bool {
    // Float32 and unit products other than Int32 become Kotlin Float.
    return matches!(t, i_slint_compiler::langtype::Type::Float32)
        || (t.as_unit_product().is_some()
            && !matches!(t, i_slint_compiler::langtype::Type::Int32));
}

/// What:
/// `impl Writer` here spells Slint casts as Kotlin conversions for each target type.
/// Why:
/// Slint inserts casts for colors,
/// brushes,
/// numbers,
/// text,
/// models and structs,
/// each with one Kotlin form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method on Writer spelling casts
/// ```
impl Writer {
    /// What:
    /// `cast_expression(from, to, ctx)` spells a Slint cast as Kotlin.
    /// Why:
    /// Slint inserts casts for colors,
    /// brushes,
    /// numbers and text,
    /// and each target has one Kotlin form.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// castExpression(from: Expression, to: Type, ctx: ComponentCtx): string
    /// ```
    pub(in crate::writing_kotlin) fn cast_expression(
        &mut self,
        from: &Expression,
        to: &i_slint_compiler::langtype::Type,
        ctx: &ComponentCtx,
    ) -> String {
        // Match the target type of the cast.
        match to {
            // A cast to color turns an ARGB number or an inner color cast into a Compose Color.
            i_slint_compiler::langtype::Type::Color => {
                if let Expression::NumberLiteral(value, _unit) = from {
                    let argb = *value as u32;
                    return format!("Color(0x{argb:08X})");
                }
                if let Expression::Cast {
                    to: inner_to,
                    ..
                } = from
                    && matches!(inner_to, i_slint_compiler::langtype::Type::Color)
                {
                    return self.ex(from, ctx);
                }
                let inner = self.ex(from, ctx);
                return inner;
            }
            // A cast to brush wraps a color in a solid brush.
            i_slint_compiler::langtype::Type::Brush => {
                let inner = self.ex(from, ctx);
                return format!("SolidColor({inner})");
            }
            // A cast to int converts a Float value to Int, or keeps an Int as it is.
            i_slint_compiler::langtype::Type::Int32 => {
                if matches!(from.ty(), i_slint_compiler::langtype::Type::Int32) {
                    return self.ex(from, ctx);
                }
                let inner = self.ex(from, ctx);
                return format!("({inner}).toInt()");
            }
            // A cast to float converts to Float, or keeps a Float as it is.
            i_slint_compiler::langtype::Type::Float32 => {
                if is_float_model_type(&from.ty()) {
                    return self.ex(from, ctx);
                }
                let inner = self.ex(from, ctx);
                return format!("({inner}).toFloat()");
            }
            // A cast to string prints the value as Slint prints it.
            i_slint_compiler::langtype::Type::String => {
                let inner = self.ex(from, ctx);
                return format!("textOf({inner})");
            }
            // A cast to a model keeps the list expression or turns a count into a list of indices.
            i_slint_compiler::langtype::Type::Model => {
                let inner = self.ex(from, ctx);
                if matches!(
                    from.ty(),
                    i_slint_compiler::langtype::Type::Float32
                        | i_slint_compiler::langtype::Type::Int32
                ) {
                    // A Float count needs no Float conversion before the ceiling and Int cast.
                    let count = if is_float_model_type(&from.ty()) {
                        inner
                    } else {
                        format!("({inner}).toFloat()")
                    };
                    return format!("List(maxOf(0f, {count}).toInt()) {{ it }}");
                }
                return inner;
            }
            // A cast to a named struct builds that data class from the written field values.
            i_slint_compiler::langtype::Type::Struct(target) => {
                if let Expression::Struct {
                    values,
                    ..
                } = from
                {
                    let class_name = self.structure(target);
                    let mut rendered: Vec<String> = Vec::new();
                    for (field, value) in values {
                        let text = self.ex(value, ctx);
                        rendered.push(format!("{} = {text}", names::camel(field)));
                    }
                    return format!("{class_name}({})", rendered.join(", "));
                }
                return self.ex(from, ctx);
            }
            // Other casts keep the inner expression.
            _ => return self.ex(from, ctx),
        }
    }
}
