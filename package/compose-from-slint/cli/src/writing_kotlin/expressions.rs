//! Kotlin types,
//! defaults and expression text for the writer.
//!
//! What:
//! turns the compiler's types and low-level expressions into Kotlin text,
//! refusing each shape
//! it has no text for at the binding's source location.
//! Why:
//! expressions are most of the emitted code,
//! and one module keeps types,
//! defaults and expression
//! forms beside each other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer rendering types and expressions
//! ```

// What: `use super::{K, Writer}` imports the writer state and its number-kind enum (`K::Int`,
// `K::Float`, `K::Other` say which Kotlin number an expression yields).
// Why: these methods are `impl Writer` blocks in a sibling module.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Writer, K } from './mod';
// ```
use super::{
    K,
    Writer,
};

// What: `use i_slint_compiler::builtin_functions::BuiltinFunction` names every function Slint's runtime
// provides, such as `ColorWithAlpha` or `GetWindowScaleFactor`.
// Why: each builtin call maps to a Kotlin helper or context read by its enum variant.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { BuiltinFunction } from 'i-slint-compiler/builtin_functions';
// ```
use i_slint_compiler::builtin_functions::BuiltinFunction;

// What: `use i_slint_compiler::expression_types::{EasingCurve, ImageReference, MinMaxOp}` imports the
// value types that low-level expressions carry for curves, pictures and min/max calls.
// Why: each needs its own Kotlin spelling.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { EasingCurve, ImageReference, MinMaxOp } from 'i-slint-compiler/expression_types';
// ```
use i_slint_compiler::expression_types::{
    EasingCurve,
    ImageReference,
    MinMaxOp,
};

// What: `use i_slint_compiler::langtype::{Enumeration, Struct, StructName, Type}` imports Slint's type
// enum and its struct and enumeration records.
// Why: types decide Kotlin type names, defaults and the generated data classes and enum classes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Enumeration, Struct, StructName, Type } from 'i-slint-compiler/langtype';
// ```
use i_slint_compiler::langtype::{
    Enumeration,
    Struct,
    StructName,
    Type,
};

// What: `use i_slint_compiler::llr::*` imports the low-level form's structures and expressions.
// Why: the writer walks the compiler's last form directly.
//
// In TS you'd write (pseudocode):
// ```ts
// import type * as llr from 'i-slint-compiler/llr';
// ```
use i_slint_compiler::llr::*;

// What: `pub(super) type Ctx<'a> = EvaluationContext<'a, ()>` names the compiler's evaluation context
// used to look up a member's type.
// Why: every method takes it; the alias keeps signatures short.
//
// In TS you'd write (pseudocode):
// ```ts
// type Ctx = EvaluationContext<undefined>;
// ```
pub(super) type Ctx<'a> = EvaluationContext<'a, ()>;

impl<'a> Writer<'a> {
    // What: `refuse` records one gap as a refusal line prefixed with the current `.slint` location.
    // Why: every unhandled type, function or expression stops the run and names the file and line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refuse(message: string) { this.refusals.push(`${this.currentLocation}: ${message}`); }
    // ```
    pub(super) fn refuse(
        &mut self,
        message: String,
    ) {
        // Prefix the message with the binding's source location.
        let line = format!("{}: {message}", self.current_location);
        // Collect it; the caller returns all lines joined when any exists.
        self.refusals.push(line);
    }

    // What: `ty` returns the Kotlin type name for one Slint type.
    // Why: properties, callbacks, functions and casts need the matching Kotlin type spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ty(t: Type): string
    // ```
    pub(super) fn ty(
        &mut self,
        t: &Type,
    ) -> String {
        // Pick the Kotlin spelling of each supported Slint type.
        match t {
            // A void value is Kotlin's `Unit`.
            Type::Void => "Unit".to_string(),
            // 32-bit signed integer equals Kotlin's Int width.
            Type::Int32 => "Int".to_string(),
            // Text is an immutable Kotlin String (sibling: StringBuilder).
            Type::String => "String".to_string(),
            // Boolean.
            Type::Bool => "Boolean".to_string(),
            // 32-bit ARGB color from Compose graphics.
            Type::Color => "Color".to_string(),
            // A fill: solid color or gradient.
            Type::Brush => "Brush".to_string(),
            // A picture reference, the support class Img (sibling: Compose ImageBitmap, which Img wraps).
            Type::Image => "Img".to_string(),
            // An easing curve.
            Type::Easing => "Easing".to_string(),
            // Float32, percent and unit products (length, angle, duration) are Kotlin Float; the unit
            // lives in the expression.
            Type::Float32 | Type::Percent => "Float".to_string(),
            // A named struct becomes a Kotlin data class.
            Type::Struct(s) => self.structure(s),
            // An enumeration becomes a Kotlin enum class.
            Type::Enumeration(e) => self.enumeration(e),
            // A list becomes a Kotlin List of its element type.
            Type::Array(inner) => format!("List<{}>", self.ty(inner)),
            // Any other type is refused; the placeholder keeps later refusals readable.
            other => {
                // A unit product is a number in logical pixels.
                if other.as_unit_product().is_some() {
                    return "Float".to_string();
                }
                // Name the unsupported type in the refusal.
                self.refuse(format!("type `{other}` can't be written as Compose yet"));
                "Any?".to_string()
            }
        }
    }

    // What: `enumeration` returns the Kotlin enum class name and records its declaration once.
    // Why: `EnumerationValue` spells constants `E_<Name>.<VALUE>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // enumeration(e: Enumeration): string { register `enum class E_${id(e.name)} { ... }`; return name; }
    // ```
    pub(super) fn enumeration(
        &mut self,
        e: &Enumeration,
    ) -> String {
        // Builtin enums the support views read keep the names `support/Enums.kt` declares.
        let support_name = match e.name.as_str() {
            "AccessibleRole" => Some("AccessibleRole"),
            "TextHorizontalAlignment" => Some("HorizontalAlignment"),
            "TextVerticalAlignment" => Some("VerticalAlignment"),
            "TextWrap" => Some("TextWrap"),
            "TextOverflow" => Some("TextOverflow"),
            "ImageFit" => Some("ImageFit"),
            _ => None,
        };
        if let Some(name) = support_name {
            return name.to_string();
        }
        // Kotlin enum class name; `E_` marks generated enums.
        let name = format!("E_{}", super::id(&e.name));
        // Kotlin constants in PascalCase, one per Slint value.
        let body = e
            .values
            .iter()
            .map(|value| super::pascal(value))
            .collect::<Vec<String>>()
            .join(", ");
        // The declaration, stored once under its name.
        let declaration = format!("enum class {name} {{ {body} }}");
        // Insert keeps an already stored declaration.
        self.enums.entry(name.clone()).or_insert(declaration);
        // The type name used by properties of this enum.
        name
    }

    // What: `structure` returns the Kotlin data class name for a Slint struct and records its fields.
    // Why: named structs become data classes and unnamed compiler shapes map onto support classes
    // (points and padding) or a generated record named by its fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // structure(s: Struct): string
    // ```
    pub(super) fn structure(
        &mut self,
        s: &Struct,
    ) -> String {
        // Decide the Kotlin class name by the struct's name and fields.
        let name = match &s.name {
            // Builtin structs (ColorRgba, Size, ...) have no Kotlin class here.
            StructName::Builtin(builtin) => {
                self.refuse(format!(
                    "builtin struct `{builtin:?}` can't be written as Compose yet"
                ));
                return "Any?".to_string();
            }
            // A user struct is `S_<Name>`.
            StructName::User {
                name,
                ..
            } => format!("S_{}", super::id(name)),
            // An unnamed struct is told apart by its field names.
            StructName::None => {
                // Field names in the map's sorted order.
                let fields: Vec<String> = s.fields.keys().map(|k| k.to_string()).collect();
                // `{x, y}` is a point.
                if fields.len() == 2
                    && fields.iter().any(|f| f == "x")
                    && fields.iter().any(|f| f == "y")
                {
                    return "LogicalPosition".to_string();
                }
                // `{left, top, right, bottom}` is padding.
                if fields.len() == 4
                    && fields.iter().any(|f| f == "left")
                    && fields.iter().any(|f| f == "top")
                    && fields.iter().any(|f| f == "right")
                    && fields.iter().any(|f| f == "bottom")
                {
                    return "Padding".to_string();
                }
                // Any other shape is named by its fields and their Kotlin types.
                let mut shape = String::new();
                for (field, field_type) in &s.fields {
                    // Only alphanumerics of the field type belong in a Kotlin name.
                    let type_name: String = self
                        .ty(field_type)
                        .chars()
                        .filter(|c| c.is_alphanumeric())
                        .collect();
                    shape.push_str(&format!("{}_{}", super::id(field), type_name));
                }
                format!("A_{shape}")
            }
        };
        // Declare the data class once, if not yet recorded.
        if !self.structs.contains_key(&name) {
            // Constructor parameters, one per field with its Kotlin type and default.
            let mut params: Vec<String> = Vec::new();
            for (field, field_type) in &s.fields {
                // Field's Kotlin type.
                let field_ty = self.ty(field_type);
                // Field's default value in Kotlin.
                let default = self.default_value(field_type);
                params.push(format!("val {}: {field_ty} = {default}", super::id(field)));
            }
            // The data class declaration.
            let declaration = format!("data class {name}({})", params.join(", "));
            self.structs.insert(name.clone(), declaration);
        }
        // The type name used by properties of this struct.
        name
    }

    // What: `default_value` returns the Kotlin text of Slint's default for a type.
    // Why: `Prop(...)` starts at Slint's default and missing struct fields take it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // defaultValue(t: Type): string
    // ```
    pub(super) fn default_value(
        &mut self,
        t: &Type,
    ) -> String {
        // Pick the default text for each supported Slint type.
        match t {
            // Void's only value.
            Type::Void => "Unit".to_string(),
            // Integer zero.
            Type::Int32 => "0".to_string(),
            // Empty string.
            Type::String => "\"\"".to_string(),
            // False.
            Type::Bool => "false".to_string(),
            // Transparent color.
            Type::Color => "Color.Transparent".to_string(),
            // No fill.
            Type::Brush => "NO_BRUSH".to_string(),
            // No picture.
            Type::Image => "Img.NONE".to_string(),
            // Linear easing.
            Type::Easing => "LINEAR".to_string(),
            // Full percent.
            Type::Percent => "1f".to_string(),
            // Zero float.
            Type::Float32 => "0f".to_string(),
            // A struct's default builds from its fields' defaults.
            Type::Struct(s) => {
                // Class name of the struct.
                let name = self.structure(s);
                format!("{name}()")
            }
            // An enum's default is its declared default constant.
            Type::Enumeration(e) => {
                // Enum class name.
                let name = self.enumeration(e);
                // Default value's PascalCase constant name.
                let value = e
                    .values
                    .get(e.default_value)
                    .map(|v| super::pascal(v))
                    .unwrap_or_default();
                format!("{name}.{value}")
            }
            // An empty list.
            Type::Array(_) | Type::Model => "emptyList()".to_string(),
            // Other numeric types are floats defaulting to zero; unknown ones are refused.
            other => {
                // Lengths, angles and durations default to zero logical pixels.
                if other.as_unit_product().is_some() {
                    return "0f".to_string();
                }
                // Refuse a type with no default here.
                self.refuse(format!(
                    "a default value for type `{other}` can't be written as Compose yet"
                ));
                "null".to_string()
            }
        }
    }

    // What: `number_kind` says whether a Slint type is a Kotlin Int, Float or neither.
    // Why: Kotlin arithmetic and comparisons differ between `Int` and `Float`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function numberKind(t: Type): K
    // ```
    pub(super) fn number_kind(t: &Type) -> K {
        // Int32 stays Kotlin Int.
        if matches!(t, Type::Int32) {
            return K::Int;
        }
        // Float32, percent and unit products are Kotlin Float.
        if matches!(t, Type::Float32 | Type::Percent) || t.as_unit_product().is_some() {
            return K::Float;
        }
        // Everything else is not a Kotlin number.
        K::Other
    }

    // What: `to` renders an expression converted to the Kotlin type its destination wants.
    // Why: Slint mixes `int` and `float`; Kotlin calls `.toFloat()` or `.toInt()` between them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // to(e: Expression, ctx: Ctx, want: Type): string {
    //   const [text, kind] = this.ex(e, ctx);
    //   if (kind === K.Int && numberKind(want) === K.Float) return `${text}.toFloat()`;
    //   if (kind === K.Float && numberKind(want) === K.Int) return `${text}.toInt()`;
    //   return text;
    // }
    // ```
    pub(super) fn to(
        &mut self,
        e: &Expression,
        ctx: &Ctx,
        want: &Type,
    ) -> String {
        // Render the value and remember its numeric kind.
        let (text, kind) = self.ex(e, ctx);
        // Convert only when the kinds differ between Int and Float.
        match (kind, Self::number_kind(want)) {
            // Int used as Float.
            (K::Int, K::Float) => format!("{text}.toFloat()"),
            // Float used as Int truncates toward zero, as Slint does.
            (K::Float, K::Int) => format!("{text}.toInt()"),
            // Same kind or non-numbers need no conversion.
            _ => text,
        }
    }

    // What: `ex` renders one low-level expression into Kotlin text and its number kind.
    // Why: bindings, callback bodies, functions and conditions are all built from expressions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ex(e: Expression, ctx: Ctx): [string, K]
    // ```
    pub(super) fn ex(
        &mut self,
        e: &Expression,
        ctx: &Ctx,
    ) -> (String, K) {
        // Choose the Kotlin text for each supported expression variant.
        match e {
            // String literal with escapes.
            Expression::StringLiteral(text) => (super::kotlin_string(text), K::Other),
            // Number literal as a Kotlin Float literal (Slint has no int literal).
            Expression::NumberLiteral(number) => (super::float_literal(*number), K::Float),
            // Boolean literal.
            Expression::BoolLiteral(value) => (value.to_string(), K::Other),
            // A property read adds `.value` so Compose state is read in the calling phase; a callback
            // member has no `.value`.
            Expression::PropertyReference(member) => {
                // Kotlin field path for this member.
                let target = self.member(member, ctx);
                // The member's Slint type says a callback apart and gives the numeric kind.
                let property_type = ctx.property_ty(member).clone();
                // Callbacks are values themselves, not Props.
                if matches!(property_type, Type::Callback(_)) {
                    return (target, K::Other);
                }
                // `Prop.value` reads Compose state where the expression runs.
                (format!("{target}.value"), Self::number_kind(&property_type))
            }
            // Function or callback parameter by position, named a0, a1, ... .
            Expression::FunctionParameterReference {
                index,
            } => {
                // The parameter's declared type gives its numeric kind.
                let argument_type = ctx.arg_type(*index).clone();
                (format!("a{index}"), Self::number_kind(&argument_type))
            }
            // A local variable store becomes `val name = value`.
            Expression::StoreLocalVariable {
                name,
                value,
            } => {
                // Value text and its kind.
                let (value_text, kind) = self.ex(value, ctx);
                (format!("val {} = {value_text}", super::id(name)), kind)
            }
            // Reading a local variable uses the same generated name.
            Expression::ReadLocalVariable {
                name,
                ty,
            } => (super::id(name), Self::number_kind(ty)),
            // A struct field read picks the field from a conditional's branches when needed.
            Expression::StructFieldAccess {
                base,
                name,
            } => {
                // The field's declared type.
                let field_type = e.ty(ctx);
                // A conditional of struct literals has no Kotlin field until picked apart.
                if super::field_of(base, name).is_some() {
                    return (
                        self.pick(base, name, ctx, &field_type),
                        Self::number_kind(&field_type),
                    );
                }
                // A data class reads its field with a dot.
                (
                    format!("{}.{}", self.ex(base, ctx).0, super::id(name)),
                    Self::number_kind(&field_type),
                )
            }
            // A list index reads with `getOrElse`, as Slint arrays read out of range as default.
            Expression::ArrayIndex {
                array,
                index,
            } => {
                // The element type gives the default and the numeric kind.
                let item_type = e.ty(ctx);
                // List expression.
                let array_text = self.ex(array, ctx).0;
                // Index converted to Int.
                let index_text = self.to(index, ctx, &Type::Int32);
                // Out-of-range value.
                let default = self.default_value(&item_type);
                (
                    format!("{array_text}.getOrElse({index_text}) {{ {default} }}"),
                    Self::number_kind(&item_type),
                )
            }
            // A cast converts to its target type.
            Expression::Cast {
                from,
                to,
            } => {
                // Converted Kotlin text.
                let text = self.cast(from, to, ctx);
                (text, Self::number_kind(to))
            }
            // A code block runs statements in order and takes its last value's kind.
            Expression::CodeBlock(statements) => {
                // An empty block has the value `Unit`.
                if statements.is_empty() {
                    return ("Unit".to_string(), K::Other);
                }
                // Statement texts.
                let mut parts: Vec<String> = Vec::new();
                // The last statement's kind is the block's kind.
                let mut last_kind = K::Other;
                // Render each statement in order.
                for statement in statements {
                    let (text, kind) = self.ex(statement, ctx);
                    parts.push(text);
                    last_kind = kind;
                }
                (format!("run {{ {} }}", parts.join("; ")), last_kind)
            }
            // A builtin function call maps to a support helper or context read.
            Expression::BuiltinFunctionCall {
                function,
                arguments,
                ..
            } => self.builtin(function, arguments, ctx),
            // A callback call invokes the optional handler on its `Cb` field.
            Expression::CallBackCall {
                callback,
                arguments,
            } => {
                // The callback's signature types its arguments and return value.
                let Type::Callback(signature) = ctx.property_ty(callback) else {
                    self.refuse(
                        "a callback call on a member that is not a callback can't be written"
                            .to_string(),
                    );
                    return ("Unit".to_string(), K::Other);
                };
                // Clone the signature so the borrow of `ctx` ends before recursing.
                let signature = (**signature).clone();
                // Arguments converted to their parameter types.
                let rendered_args = arguments
                    .iter()
                    .zip(&signature.args)
                    .map(|(argument, argument_type)| self.to(argument, ctx, argument_type))
                    .collect::<Vec<String>>()
                    .join(", ");
                // Optional call: no handler means no call, as in Slint.
                let call = format!("{}.f?.invoke({rendered_args})", self.member(callback, ctx));
                // A void callback runs for effect.
                if matches!(signature.return_type, Type::Void) {
                    return (format!("run {{ {call}; Unit }}"), K::Other);
                }
                // A value callback returns its return type's default when unset.
                let fallback = self.default_value(&signature.return_type);
                (
                    format!("({call} ?: {fallback})"),
                    Self::number_kind(&signature.return_type),
                )
            }
            // A user function call converts arguments to its parameter types.
            Expression::FunctionCall {
                function,
                arguments,
            } => {
                // The function's declared parameter types.
                let argument_types = self.function_argument_types(function, ctx);
                // Arguments converted to their parameter types.
                let rendered_args = arguments
                    .iter()
                    .zip(&argument_types)
                    .map(|(argument, argument_type)| self.to(argument, ctx, argument_type))
                    .collect::<Vec<String>>()
                    .join(", ");
                // The function's return type gives the kind.
                let return_type = e.ty(ctx);
                (
                    format!("{}({rendered_args})", self.member(function, ctx)),
                    Self::number_kind(&return_type),
                )
            }
            // A Slint extra function maps to a named support function.
            Expression::ExtraBuiltinFunctionCall {
                function,
                arguments,
                return_ty,
            } => {
                // Mapped helper name, when one exists.
                let helper = super::extra_helper(function);
                match helper {
                    // Known helper: render arguments to their own types and call the helper.
                    Some(helper) => {
                        // Each argument converted to its own Slint type.
                        let rendered_args = arguments
                            .iter()
                            .map(|argument| {
                                // Argument's own Slint type.
                                let argument_type = argument.ty(ctx);
                                self.to(argument, ctx, &argument_type)
                            })
                            .collect::<Vec<String>>()
                            .join(", ");
                        (
                            format!("{helper}({rendered_args})"),
                            Self::number_kind(return_ty),
                        )
                    }
                    // Unknown extra function: refuse by its Slint name.
                    None => {
                        self.refuse(format!(
                            "extra function `{function}` can't be written as Compose yet"
                        ));
                        ("Unit".to_string(), K::Other)
                    }
                }
            }
            // A property assignment writes through `.set` on the `Prop` field.
            Expression::PropertyAssignment {
                property,
                value,
            } => {
                // The property's Kotlin field.
                let target = self.member(property, ctx);
                // The property's Slint type converts the stored value.
                let property_type = ctx.property_ty(property).clone();
                // Stored value converted to the property's type.
                let stored = self.to(value, ctx, &property_type);
                (format!("{target}.set({stored})"), K::Other)
            }
            // A binary operation maps to Kotlin's operators with float conversions.
            Expression::BinaryExpression {
                lhs,
                rhs,
                op,
            } => self.binary(lhs, rhs, *op, ctx),
            // A unary operation wraps its operand in the same operator.
            Expression::UnaryOp {
                sub,
                op,
            } => {
                // Operand text and kind.
                let (text, kind) = self.ex(sub, ctx);
                (format!("({op}{text})"), kind)
            }
            // A conditional becomes Kotlin's `if` expression, with `Unit` branches when void.
            Expression::Condition {
                condition,
                true_expr,
                false_expr,
                ..
            } => {
                // The conditional's common type.
                let result_type = e.ty(ctx);
                // Condition expression.
                let condition_text = self.ex(condition, ctx).0;
                // True branch converted to the result type.
                let true_text = self.to(true_expr, ctx, &result_type);
                // False branch converted to the result type.
                let false_text = self.to(false_expr, ctx, &result_type);
                // A void conditional has statement branches.
                if matches!(result_type, Type::Void) {
                    return (
                        format!(
                            "(if ({condition_text}) {{ {true_text}; Unit }} else {{ {false_text}; Unit }})"
                        ),
                        K::Other,
                    );
                }
                (
                    format!("(if ({condition_text}) {true_text} else {false_text})"),
                    Self::number_kind(&result_type),
                )
            }
            // An array literal becomes `listOf<Element>(...)`.
            Expression::Array {
                element_ty,
                values,
                ..
            } => {
                // Kotlin element type for the explicit type argument.
                let element_type = self.ty(element_ty);
                // Values converted to the element type.
                let rendered = values
                    .iter()
                    .map(|value| self.to(value, ctx, element_ty))
                    .collect::<Vec<String>>()
                    .join(", ");
                (format!("listOf<{element_type}>({rendered})"), K::Other)
            }
            // A struct literal becomes a data class constructor call.
            Expression::Struct {
                ty,
                values,
            } => (self.make_struct(ty, values, ctx), K::Other),
            // A picture reference: a file path becomes `Img("file")`, none becomes `Img.NONE`.
            Expression::ImageReference {
                resource_ref,
                ..
            } => match resource_ref {
                // No picture.
                ImageReference::None => ("Img.NONE".to_string(), K::Other),
                // A picture beside the `.slint` file, named by its last path segment.
                ImageReference::Source(path) => {
                    // Last path segment of the picture's path.
                    let file_name = path
                        .to_string()
                        .rsplit('/')
                        .next()
                        .unwrap_or_default()
                        .to_string();
                    (
                        format!("Img({})", super::kotlin_string(&file_name)),
                        K::Other,
                    )
                }
                // Embedded or data-URI pictures have no Kotlin text yet.
                _ => {
                    self.refuse("an embedded picture can't be written as Compose yet".to_string());
                    ("Img.NONE".to_string(), K::Other)
                }
            },
            // An easing curve: linear and cubic-bezier have Kotlin values, the rest are refused.
            Expression::EasingCurve(curve) => match curve {
                // Linear easing constant.
                EasingCurve::Linear => ("LINEAR".to_string(), K::Other),
                // Cubic-bezier curve through the support helper.
                EasingCurve::CubicBezier(a, b, c, d) => {
                    (format!("cubic({a:?}f, {b:?}f, {c:?}f, {d:?}f)"), K::Other)
                }
                // Any other curve has no Kotlin text yet.
                _ => {
                    self.refuse("this easing curve can't be written as Compose yet".to_string());
                    ("LINEAR".to_string(), K::Other)
                }
            },
            // An enumeration constant is `E_<Name>.<VALUE>`.
            Expression::EnumerationValue(value) => {
                // Enum class name (and its declaration is recorded).
                let enum_name = self.enumeration(&value.enumeration);
                // Constant name in PascalCase.
                let constant = value
                    .enumeration
                    .values
                    .get(value.value)
                    .map(|v| super::pascal(v))
                    .unwrap_or_default();
                (format!("{enum_name}.{constant}"), K::Other)
            }
            // A linear gradient becomes the support `linearGradient` helper call.
            Expression::LinearGradient {
                angle,
                stops,
            } => {
                // Angle in degrees as a Float.
                let angle_text = self.to(angle, ctx, &Type::Float32);
                // Stops as `position to color` pairs.
                let stop_texts = stops
                    .iter()
                    .map(|(color, position)| {
                        // Stop position as a Float.
                        let position_text = self.to(position, ctx, &Type::Float32);
                        // Stop color expression.
                        let color_text = self.ex(color, ctx).0;
                        format!("{position_text} to {color_text}")
                    })
                    .collect::<Vec<String>>()
                    .join(", ");
                (
                    format!("linearGradient({angle_text}, {stop_texts})"),
                    K::Other,
                )
            }
            // `min` and `max` become Kotlin's `minOf` and `maxOf`.
            Expression::MinMax {
                ty,
                op,
                lhs,
                rhs,
            } => {
                // Kotlin function name for the operation.
                let function_name = match op {
                    MinMaxOp::Min => "minOf",
                    MinMaxOp::Max => "maxOf",
                };
                // Left operand converted to the common type.
                let left = self.to(lhs, ctx, ty);
                // Right operand converted to the common type.
                let right = self.to(rhs, ctx, ty);
                (
                    format!("{function_name}({left}, {right})"),
                    Self::number_kind(ty),
                )
            }
            // A debug wrapper has no run-time effect.
            Expression::DebugHook {
                expression,
                ..
            } => self.ex(expression, ctx),
            // Any other expression shape is refused by its variant name.
            other => {
                // Debug text of the variant.
                let formatted = format!("{other:?}");
                // Leading word of the variant name.
                let variant = formatted
                    .split(|c: char| !c.is_alphanumeric())
                    .next()
                    .unwrap_or_default()
                    .to_string();
                self.refuse(format!(
                    "expression `{variant}` can't be written as Compose yet"
                ));
                ("Unit".to_string(), K::Other)
            }
        }
    }

    // What: `cast` converts an expression to another Slint type.
    // Why: Slint inserts casts around numbers, colors, brushes and structs; each pair has one Kotlin
    // spelling and unknown pairs are refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cast(from: Expression, to: Type, ctx: Ctx): string
    // ```
    fn cast(
        &mut self,
        from: &Expression,
        to: &Type,
        ctx: &Ctx,
    ) -> String {
        // The expression's Slint type before conversion.
        let from_type = from.ty(ctx);
        // Convert by the pair of source and target types.
        match (&from_type, to) {
            // A float literal cast to Int becomes an integer literal.
            (Type::Float32, Type::Int32) => {
                if let Expression::NumberLiteral(number) = from {
                    return format!("{}", *number as i64 as i32);
                }
                self.to(from, ctx, to)
            }
            // A number cast to a string prints through `numberText`.
            (from_ty, Type::String) if Self::number_kind(from_ty) != K::Other => {
                format!("numberText({})", self.ex(from, ctx).0)
            }
            // An enum cast to a string prints its constant's name.
            (Type::Enumeration(_), Type::String) => {
                format!("enumText({})", self.ex(from, ctx).0)
            }
            // A color used as a brush becomes a solid brush.
            (Type::Color, Type::Brush) => {
                format!("SolidColor({})", self.ex(from, ctx).0)
            }
            // A solid brush read as a color returns its color.
            (Type::Brush, Type::Color) => format!("{}.color()", self.ex(from, ctx).0),
            // A struct cast rebuilds the target struct from the source's fields.
            (Type::Struct(source_struct), Type::Struct(target)) => {
                // A literal rebuilds directly.
                if let Expression::Struct {
                    values,
                    ..
                } = from
                {
                    return self.make_struct(target, values, ctx);
                }
                // A computed struct copies matching fields through a Kotlin `let`.
                let source_text = self.ex(from, ctx).0;
                // Target data class name.
                let target_name = self.structure(target);
                // Named arguments copying each source field.
                let mut arguments = String::new();
                for field in source_struct.fields.keys() {
                    arguments.push_str(&format!("{0} = o.{0}, ", super::id(field)));
                }
                format!("{source_text}.let {{ o -> {target_name}({arguments}) }}")
            }
            // A numeric color literal becomes a hex ARGB color.
            (Type::Float32, Type::Color) => match from {
                // Literal ARGB number.
                Expression::NumberLiteral(number) => format!("Color(0x{:08X})", *number as u32),
                // Computed number converted at run time.
                _ => format!("Color({}.toLong())", self.ex(from, ctx).0),
            },
            // A cast to Void runs the expression for effect.
            (_, Type::Void) => format!("run {{ {}; Unit }}", self.ex(from, ctx).0),
            // Everything else converts by numeric kind only.
            _ => self.to(from, ctx, to),
        }
    }

    // What: `binary` renders a binary operation.
    // Why: float equality uses `near`, division always yields Float, and mixed arithmetic converts
    // operands to Float.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // binary(lhs, rhs, op, ctx): [string, K]
    // ```
    fn binary(
        &mut self,
        lhs: &Expression,
        rhs: &Expression,
        op: char,
        ctx: &Ctx,
    ) -> (String, K) {
        // Left operand text and kind.
        let (left, left_kind) = self.ex(lhs, ctx);
        // Right operand text and kind.
        let (right, right_kind) = self.ex(rhs, ctx);
        // Append `.toFloat()` when an operand is an integer.
        let as_float = |text: String, kind: K| -> String {
            // Integer operands convert to Float for mixed arithmetic.
            if kind == K::Int {
                format!("{text}.toFloat()")
            } else {
                text
            }
        };
        // Pick the Kotlin spelling of each operator.
        match op {
            // Boolean and.
            '&' => (format!("({left} && {right})"), K::Other),
            // Boolean or.
            '|' => (format!("({left} || {right})"), K::Other),
            // Equality and inequality: floats compare through `near`.
            '=' | '!' => {
                // `!` negates `near` for inequality.
                let negate = if op == '=' { "" } else { "!" };
                // Kotlin's own comparison for exact values.
                let comparison = if op == '=' { "==" } else { "!=" };
                // Both operands are numbers.
                let both_numbers = left_kind != K::Other && right_kind != K::Other;
                // A numeric comparison with a float operand uses tolerance.
                if both_numbers && (left_kind == K::Float || right_kind == K::Float) {
                    (
                        format!(
                            "{negate}near({}, {})",
                            as_float(left, left_kind),
                            as_float(right, right_kind)
                        ),
                        K::Other,
                    )
                } else {
                    (format!("({left} {comparison} {right})"), K::Other)
                }
            }
            // Comparisons: Kotlin spells the two unicode operators in ASCII.
            '<' | '>' | '≤' | '≥' => {
                // ASCII spelling of the comparison.
                let operator = match op {
                    '≤' => "<=",
                    '≥' => ">=",
                    '<' => "<",
                    _ => ">",
                };
                (
                    format!(
                        "({} {operator} {})",
                        as_float(left, left_kind),
                        as_float(right, right_kind)
                    ),
                    K::Other,
                )
            }
            // Division always yields a Float in Slint.
            '/' => (
                format!(
                    "({} / {})",
                    as_float(left, left_kind),
                    as_float(right, right_kind)
                ),
                K::Float,
            ),
            // Other arithmetic keeps integers as Int and converts mixes to Float.
            _ => {
                // Integer arithmetic needs no conversions.
                if left_kind == K::Int && right_kind == K::Int {
                    (format!("({left} {op} {right})"), K::Int)
                } else if left_kind == K::Other && right_kind == K::Other {
                    // Text concatenation keeps the left operand's kind.
                    (format!("({left} {op} {right})"), K::Other)
                } else {
                    // Mixed or float arithmetic converts both operands to Float.
                    (
                        format!(
                            "({} {op} {})",
                            as_float(left, left_kind),
                            as_float(right, right_kind)
                        ),
                        K::Float,
                    )
                }
            }
        }
    }

    // What: `builtin` renders a call to one of Slint's builtin functions.
    // Why: supported builtins map to context reads or support helpers; the rest are refused by name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // builtin(fn: BuiltinFunction, args: Expression[], ctx: Ctx): [string, K]
    // ```
    fn builtin(
        &mut self,
        function: &BuiltinFunction,
        arguments: &[Expression],
        ctx: &Ctx,
    ) -> (String, K) {
        // The builtin's signature types and converts its arguments.
        let signature = function.ty();
        // Convert each argument to its declared parameter type.
        let rendered_args = |writer: &mut Self| -> String {
            arguments
                .iter()
                .zip(&signature.args)
                .map(|(argument, argument_type)| writer.to(argument, ctx, argument_type))
                .collect::<Vec<String>>()
                .join(", ")
        };
        // Pick the Kotlin text for each supported builtin.
        match function {
            // `color.with-alpha(a)`.
            BuiltinFunction::ColorWithAlpha => {
                (format!("colorWithAlpha({})", rendered_args(self)), K::Other)
            }
            // `color.brighter(f)`.
            BuiltinFunction::ColorBrighter => {
                (format!("colorBrighter({})", rendered_args(self)), K::Other)
            }
            // `color.darker(f)`.
            BuiltinFunction::ColorDarker => {
                (format!("colorDarker({})", rendered_args(self)), K::Other)
            }
            // `color.transparentize(a)`.
            BuiltinFunction::ColorTransparentize => (
                format!("colorTransparentize({})", rendered_args(self)),
                K::Other,
            ),
            // The device's reduced-motion answer.
            BuiltinFunction::ReducedMotion => ("ctx.reducedMotion".to_string(), K::Other),
            // The device's text-size multiplier.
            BuiltinFunction::GetWindowScaleFactor => ("ctx.scaleFactor".to_string(), K::Float),
            // The window's default font size.
            BuiltinFunction::GetWindowDefaultFontSize => {
                ("ctx.defaultFontSize".to_string(), K::Float)
            }
            // A window's empty default title.
            BuiltinFunction::DefaultWindowTitle => ("\"\"".to_string(), K::Other),
            // Any other builtin function is refused by name.
            other => {
                // Function's variant name.
                let name = format!("{other:?}");
                self.refuse(format!(
                    "builtin function `{name}` can't be written as Compose yet"
                ));
                ("Unit".to_string(), K::Other)
            }
        }
    }

    // What: `member` returns the Kotlin field path for a property, callback, function or item property.
    // Why: every expression that reads or writes a member goes through this one mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // member(m: MemberReference, ctx: Ctx): string
    // ```
    pub(super) fn member(
        &mut self,
        member: &MemberReference,
        ctx: &Ctx,
    ) -> String {
        // Globals live in the `Globals` holder; relative members live on component instances.
        match member {
            // A member of a global component.
            MemberReference::Global {
                global_index,
                member,
            } => {
                // The global record its member belongs to.
                let global = &self.cu.globals[*global_index];
                // `g.g_<name>.` unless this code is inside that global's own class.
                let prefix = match ctx.current_scope {
                    EvaluationScope::Global(index) if index == *global_index => String::new(),
                    _ => format!("g.{}.", super::global_field(self.cu, *global_index)),
                };
                // Field name of the member inside the global class.
                let local_name = match member {
                    // Global property field.
                    LocalMemberIndex::Property(index) => {
                        format!("p_{}", super::id(&global.properties[*index].name))
                    }
                    // Global callback field.
                    LocalMemberIndex::Callback(index) => {
                        format!("cb_{}", super::id(&global.callbacks[*index].name))
                    }
                    // Global function field.
                    LocalMemberIndex::Function(index) => {
                        format!("f_{}", super::id(&global.functions[*index].name))
                    }
                    // Any other global member cannot be written here.
                    _ => {
                        self.refuse(
                            "this kind of global member can't be written as Compose yet"
                                .to_string(),
                        );
                        "Unit".to_string()
                    }
                };
                format!("{prefix}{local_name}")
            }
            // A member reached through the component chain and nested component instances.
            MemberReference::Relative {
                parent_level,
                local_reference,
            } => {
                // Prefix and owning component after climbing parents and sub-component hops.
                let (mut prefix, sc) =
                    self.resolve_path(*parent_level, &local_reference.sub_component_path, ctx);
                // The component that owns the member.
                let component = &self.cu.sub_components[sc];
                // Field name of the member inside that component.
                let local = match &local_reference.reference {
                    // Component property field.
                    LocalMemberIndex::Property(index) => {
                        format!("p_{}", super::id(&component.properties[*index].name))
                    }
                    // Component callback field.
                    LocalMemberIndex::Callback(index) => {
                        format!("cb_{}", super::id(&component.callbacks[*index].name))
                    }
                    // Component function field.
                    LocalMemberIndex::Function(index) => {
                        format!("f_{}", super::id(&component.functions[*index].name))
                    }
                    // A builtin item's property, callback or the item itself.
                    LocalMemberIndex::Native {
                        item_index,
                        prop_name,
                        kind,
                    } => {
                        // The item instance.
                        let item = &component.items[*item_index];
                        // Its compiler class name (Text, Rectangle, ...).
                        let item_class = item.ty.class_name.as_str();
                        // An empty name means the element itself, which is never a Kotlin value.
                        if prop_name.is_empty() {
                            self.refuse(format!(
                                "using `{item_class}` as a value can't be written as Compose yet"
                            ));
                            return "Unit".to_string();
                        }
                        // Field name: callbacks carry `cb_` so they do not clash with the property of
                        // the same name; properties use camelCase.
                        let field = match kind {
                            NativeMemberKind::Callback => {
                                format!("cb_{}", super::camel(prop_name))
                            }
                            NativeMemberKind::Property => super::camel(prop_name),
                        };
                        // Refuse a property the support item class does not have.
                        if !super::supported_native_property(
                            item_class,
                            prop_name,
                            matches!(kind, NativeMemberKind::Callback),
                        ) {
                            self.refuse(format!(
                                "property `{prop_name}` of `{item_class}` can't be written as Compose yet"
                            ));
                        }
                        format!("i_{}.{field}", super::id(&item.name))
                    }
                    // Timers, repeaters and the like have no Kotlin text yet.
                    _ => {
                        self.refuse(
                            "this kind of member can't be written as Compose yet".to_string(),
                        );
                        "Unit".to_string()
                    }
                };
                // Join the path prefix with the field name.
                prefix.push_str(&local);
                prefix
            }
        }
    }

    // What: `resolve_path` builds the Kotlin prefix that reaches a component instance and returns its
    // index.
    // Why: member access and binding targets both climb parent and child-component hops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resolvePath(parentLevel: number, subPath: number[], ctx: Ctx): [string, SubComponentIdx]
    // ```
    fn resolve_path(
        &mut self,
        parent_level: usize,
        sub_path: &[SubComponentInstanceIdx],
        ctx: &Ctx,
    ) -> (String, SubComponentIdx) {
        // Start at the current sub-component and its parent chain.
        let (mut sc, mut parent) = match ctx.current_scope {
            // Expression inside a sub-component.
            EvaluationScope::SubComponent(index, parent) => (index, parent),
            // A relative member inside a global has no component chain.
            _ => {
                self.refuse(
                    "a reference to a component member from here can't be written as Compose yet"
                        .to_string(),
                );
                return (String::new(), SubComponentIdx::from(0usize));
            }
        };
        // Prefix collecting `parent!!.` and `s_<name>.` hops.
        let mut prefix = String::new();
        // Climb one parent per `parent_level` step.
        for _ in 0..parent_level {
            // Next scope up.
            let Some(step) = parent else {
                self.refuse(
                    "a reference above the window root can't be written as Compose yet".to_string(),
                );
                break;
            };
            // Kotlin reaches the parent component through the `parent` field.
            prefix.push_str("parent!!.");
            // The parent scope names the outer sub-component and its parent.
            sc = step.sub_component;
            parent = step.parent;
        }
        // Walk each child component instance hop.
        for instance in sub_path {
            // The child component instance record.
            let instance_record = &self.cu.sub_components[sc].sub_components[*instance];
            // The parent class holds each child component as `s_<name>`.
            prefix.push_str(&format!("s_{}.", super::id(&instance_record.name)));
            // Continue in the child component.
            sc = instance_record.ty;
        }
        (prefix, sc)
    }

    // What: `function_argument_types` returns a user function's parameter types.
    // Why: a function call converts each argument to its parameter type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // functionArgumentTypes(member: MemberReference, ctx: Ctx): Type[]
    // ```
    fn function_argument_types(
        &mut self,
        member: &MemberReference,
        ctx: &Ctx,
    ) -> Vec<Type> {
        // Find the function in a global or in a component; non-functions have no argument types.
        match member {
            // Global function arguments.
            MemberReference::Global {
                global_index,
                member,
            } => match member {
                LocalMemberIndex::Function(index) => self.cu.globals[*global_index].functions
                    [*index]
                    .args
                    .clone(),
                _ => Vec::new(),
            },
            // Component function arguments reached through its parent path.
            MemberReference::Relative {
                parent_level,
                local_reference,
            } => {
                match &local_reference.reference {
                    LocalMemberIndex::Function(index) => {
                        // Component that owns the function.
                        let (_, sc) = self.resolve_path(
                            *parent_level,
                            &local_reference.sub_component_path,
                            ctx,
                        );
                        self.cu.sub_components[sc].functions[*index].args.clone()
                    }
                    _ => Vec::new(),
                }
            }
        }
    }

    // What: `make_struct` builds a data class constructor call from a struct literal.
    // Why: struct values become Kotlin records with the written fields as named arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // makeStruct(ty: Struct, values: Map<string, Expression>, ctx: Ctx): string
    // ```
    fn make_struct(
        &mut self,
        ty: &Struct,
        values: &std::collections::BTreeMap<smol_str::SmolStr, Expression>,
        ctx: &Ctx,
    ) -> String {
        // Struct's Kotlin class name (records its declaration).
        let name = self.structure(ty);
        // Named constructor arguments.
        let mut arguments: Vec<String> = Vec::new();
        // Each written field becomes `field = value`.
        for (field, value) in values {
            // Declared type of the field.
            let field_type = ty.fields.get(field).cloned().unwrap_or(Type::Void);
            // Value converted to the field's type.
            let value_text = self.to(value, ctx, &field_type);
            arguments.push(format!("{} = {value_text}", super::id(field)));
        }
        format!("{name}({})", arguments.join(", "))
    }

    // What: `pick` reads a field from a struct literal or from both branches of a conditional.
    // Why: a conditional between struct literals has no Kotlin field until each branch gives its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pick(base: Expression, name: string, ctx: Ctx, ty: Type): string
    // ```
    fn pick(
        &mut self,
        base: &Expression,
        name: &str,
        ctx: &Ctx,
        ty: &Type,
    ) -> String {
        // The two shapes `field_of` accepts.
        match base {
            // A struct literal: read the named field directly.
            Expression::Struct {
                values,
                ..
            } => match values.get(name) {
                // Convert the written value to the field's type.
                Some(value) => self.to(value, ctx, ty),
                // Missing field takes its type's default.
                None => self.default_value(ty),
            },
            // A conditional of struct literals: pick from both branches.
            Expression::Condition {
                condition,
                true_expr,
                false_expr,
                ..
            } => {
                // The Kotlin condition.
                let condition_text = self.ex(condition, ctx).0;
                // Field value from the true branch.
                let true_text = self.pick(true_expr, name, ctx, ty);
                // Field value from the false branch.
                let false_text = self.pick(false_expr, name, ctx, ty);
                format!("(if ({condition_text}) {true_text} else {false_text})")
            }
            // `field_of` only accepts the two shapes above.
            _ => {
                self.refuse(
                    "a struct field on this value can't be written as Compose yet".to_string(),
                );
                "Unit".to_string()
            }
        }
    }
}
