//! Kotlin text for the early document's resolved expressions.
//!
//! What:
//! turns property references,
//! arithmetic,
//! conditions,
//! casts,
//! enumerations,
//! callbacks and calls
//! into Kotlin expressions or statements,
//! refusing each shape it has no text for at the binding's source location.
//! Why:
//! expressions are most of the emitted code,
//! and reading a property always goes through its `Prop` value so Compose tracks the read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer rendering types and expressions
//! ```

/// What:
/// `use super::element::ComponentCtx;` imports the field table of the component being written.
/// Why:
/// a property reference names an element by address and resolves to that element's Kotlin field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from './element';
/// ```
use super::element::ComponentCtx;

/// What:
/// `use super::{Writer, element_ptr, names};` imports the writer state,
/// address helper and naming helpers.
/// Why:
/// expression rendering registers enums,
/// records refusals and spells Kotlin identifiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer, elementPtr, names } from './mod';
/// ```
use super::{
    Writer,
    bodies::local_variable_name,
    literals::{
        binary_operator,
        float_literal,
        kotlin_escape,
        kotlin_string,
        unary_operator,
        variant_name,
    },
    names,
};

/// What:
/// `use i_slint_compiler::expression_tree::{Callable, Expression};` imports expression variants and call kinds.
/// Why:
/// every variant is matched to its Kotlin text or refused by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Callable, Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::{
    Callable,
    Expression,
};

/// What:
/// `use i_slint_compiler::expression_types::{MinMaxOp, MouseCursorInner};` imports min/max and cursor value kinds.
/// Why:
/// `max`/`min` map to Kotlin's `maxOf`/`minOf` and a pointer cursor maps to the support enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MinMaxOp, MouseCursorInner } from 'i-slint-compiler/expression_types';
/// ```
use i_slint_compiler::expression_types::{
    MinMaxOp,
    MouseCursorInner,
};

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
pub(super) fn is_float_model_type(t: &i_slint_compiler::langtype::Type) -> bool {
    // Float32 and unit products other than Int32 become Kotlin Float.
    return matches!(t, i_slint_compiler::langtype::Type::Float32)
        || (t.as_unit_product().is_some()
            && !matches!(t, i_slint_compiler::langtype::Type::Int32));
}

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
    pub(super) fn ex(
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
            // An image reference names the picture in the host's loader.
            Expression::ImageReference {
                resource_ref,
                ..
            } => {
                let name = format!("{resource_ref:?}");
                return format!("Img(\"{}\")", kotlin_escape(&name));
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
    fn cast_expression(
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

    /// What:
    /// `function_path(reference, ctx)` names the Kotlin method of a Slint function declaration.
    /// Why:
    /// a function may live on the component's own state class,
    /// a child component instance or a global object.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// functionPath(reference: NamedReference, ctx: ComponentCtx): string
    /// ```
    fn function_path(
        &mut self,
        reference: &i_slint_compiler::namedreference::NamedReference,
        ctx: &ComponentCtx,
    ) -> String {
        // The written function name becomes a Kotlin method name.
        let name = reference.declared_name().to_string();
        // The element declaring the function decides its receiver.
        let element = reference.element();
        // A global function lives on its singleton object.
        if let Some(object_name) = self.global_object_for(&element) {
            return format!("{object_name}.{}", names::property_field(&name));
        }
        // A component element's function lives on its state object.
        let Some(prefix) = self.element_prefix(&element, ctx) else {
            self.refuse(format!(
                "function `{name}` on an element outside this component can't be written as Compose yet"
            ));
            return "Unit".to_string();
        };
        return format!("{prefix}{}", names::property_field(&name));
    }

    /// What:
    /// `call_expression(function, arguments, ctx)` renders a callback,
    /// user function or builtin call.
    /// Why:
    /// callbacks become handler invocations and builtins become support helper calls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// callExpression(function: Callable, arguments: Expression[], ctx: ComponentCtx): string
    /// ```
    fn call_expression(
        &mut self,
        function: &Callable,
        arguments: &[Expression],
        ctx: &ComponentCtx,
    ) -> String {
        // Member builtins of the text field take the element as their first argument and become calls on its state.
        if let Callable::Builtin(builtin) = function {
            // The compiler's builtin name chooses the field method.
            let name = format!("{builtin:?}");
            // The field methods that name their target element first.
            let field_method = match name.as_str() {
                // Select the bytes between anchor and focus.
                "SetSelectionOffsets" => Some("setSelectionOffsets"),
                // Select all text.
                "TextInputSelectAll" => Some("selectAll"),
                // Clear the selection.
                "TextInputClearSelection" => Some("clearSelection"),
                // Copy the selection to the clipboard.
                "TextInputCopy" => Some("copy"),
                // Copy and remove the selection.
                "TextInputCut" => Some("cut"),
                // Insert the clipboard at the caret.
                "TextInputPaste" => Some("paste"),
                // Ask the text field for keyboard focus; other elements wait for the keyboard focus piece.
                "SetFocusItem" if field_focus_target_is_text_input(arguments) => Some("focus"),
                // Remove keyboard focus from the text field; other elements wait for the keyboard focus piece.
                "ClearFocusItem" if field_focus_target_is_text_input(arguments) => {
                    Some("clearFocus")
                }
                // Any other builtin keeps its ordinary helper call.
                _ => None,
            };
            // A field method renders as a call on the state object named by the first argument.
            if let Some(method) = field_method {
                // The first argument is the text input element the call belongs to.
                let Some((target_expression, rest)) = arguments.split_first() else {
                    self.refuse(format!(
                        "builtin function `{name}` without a field element can't be written as Compose yet"
                    ));
                    return "Unit".to_string();
                };
                // The field's Kotlin state path.
                let target = self.ex(target_expression, ctx);
                // Render each remaining argument as a Kotlin expression.
                let mut rendered: Vec<String> = Vec::new();
                for argument in rest {
                    rendered.push(self.ex(argument, ctx));
                }
                // Join the method call on the field state.
                return format!("{target}.{method}({})", rendered.join(", "));
            }
            // A selection query reads the text field's selection property.
            if name == "HasSelection" {
                // The first argument is the text input element the query belongs to.
                let Some(target_expression) = arguments.first() else {
                    self.refuse(
                        "builtin function `HasSelection` without a field element can't be written as Compose yet"
                            .to_string(),
                    );
                    return "false".to_string();
                };
                // The field's Kotlin state path followed by its selection property.
                let target = self.ex(target_expression, ctx);
                return format!("{target}.hasSelection.value");
            }
            // Timer methods take the timer element itself rather than a value argument.
            if matches!(name.as_str(), "StartTimer" | "StopTimer" | "RestartTimer") {
                if let [Expression::ElementReference(timer_weak)] = arguments
                    && let Some(timer) = timer_weak.upgrade()
                    && let Some((prefix, _is_root)) = self.resolved_element_prefix(&timer, ctx)
                {
                    let method = match name.as_str() {
                        "StartTimer" => "start",
                        "StopTimer" => "stop",
                        "RestartTimer" => "restart",
                        _ => "start",
                    };
                    return format!("{prefix}{method}()");
                }
                self.refuse(format!("a timer method `{name}` needs its timer element"));
                return "Unit".to_string();
            }
            // `animation-tick()` reads the shared frame clock and keeps frames coming.
            if name == "AnimationTick" {
                return "SlintMotionRuntime.animationTickMs()".to_string();
            }
            // Focus and clear-focus on a focus scope or a component with forward-focus call the element state's
            // own focus methods; a text input took the field method above.
            if matches!(name.as_str(), "SetFocusItem" | "ClearFocusItem") {
                let Some(target_expression) = arguments.first() else {
                    self.refuse(format!(
                        "builtin function `{name}` without an element can't be written as Compose yet"
                    ));
                    return "Unit".to_string();
                };
                // The element's generated state object carries focus() and clearFocus().
                let target = self.ex(target_expression, ctx);
                let method = if name == "SetFocusItem" {
                    "focus"
                } else {
                    "clearFocus"
                };
                return format!("{target}.{method}()");
            }
        }
        // Render every argument as a Kotlin expression.
        let mut rendered: Vec<String> = Vec::new();
        for argument in arguments {
            rendered.push(self.ex(argument, ctx));
        }
        let args = rendered.join(", ");
        // Match what kind of function is being called.
        match function {
            // A callback calls its installed handler, or returns the result type's default when no handler is set.
            Callable::Callback(reference) => {
                let path = self.property_path(reference, ctx);
                let callback_return = match reference.ty() {
                    i_slint_compiler::langtype::Type::Callback(signature) => {
                        signature.return_type.clone()
                    }
                    _ => i_slint_compiler::langtype::Type::Void,
                };
                if callback_return == i_slint_compiler::langtype::Type::Void {
                    return format!("{path}.f?.invoke({args})");
                }
                let default = self.default_value(&callback_return);
                return format!("({path}.f?.invoke({args}) ?: {default})");
            }
            // A user function calls its generated Kotlin method on the declaring element or global;
            // a Flickable's scroll-to is refused by its own name.
            Callable::Function(reference) => {
                if reference.declared_name().as_str() == "scroll-to"
                    && is_flickable_call_target(&reference.element())
                {
                    self.refuse(
                        "function `scroll-to` of `Flickable` can't be written as Compose yet"
                            .to_string(),
                    );
                    return "Unit".to_string();
                }
                let path = self.function_path(reference, ctx);
                return format!("{path}({args})");
            }
            // A builtin maps to its support helper.
            Callable::Builtin(builtin) => {
                let name = format!("{builtin:?}");
                // PopupWindow.show() and close() call the popup state's own methods.
                if name == "ShowPopupWindow" || name == "ClosePopupWindow" {
                    if arguments.len() != 1 {
                        self.refuse(format!("`{name}` needs one popup argument"));
                        return "Unit".to_string();
                    }
                    let target = self.ex(&arguments[0], ctx);
                    let method = if name == "ShowPopupWindow" {
                        "show"
                    } else {
                        "close"
                    };
                    return format!("{target}.{method}()");
                }
                // An array's length is the size of the Kotlin list holding its rows.
                if name == "ArrayLength" {
                    // The one argument is the model expression, rendered as a Kotlin list.
                    if let Some(array) = rendered.first() {
                        return format!("({array}).size");
                    }
                    // A call without an array has no list to count.
                    self.refuse("builtin function `ArrayLength` without an array can't be written as Compose yet".to_string());
                    return "0".to_string();
                }
                // Markdown text is parsed into a Compose AnnotatedString once its subset is checked.
                if name == "ParseMarkdown" {
                    // The markdown format is the first argument and must be a literal string.
                    let written_format = match arguments.first() {
                        Some(Expression::StringLiteral(text)) => Some(text.to_string()),
                        _ => None,
                    };
                    let Some(format_text) = written_format else {
                        self.refuse(
                            "builtin function `ParseMarkdown` without a literal markdown string can't be written as Compose yet"
                                .to_string(),
                        );
                        return "Unit".to_string();
                    };
                    // Refuse every markdown feature outside the written subset by name.
                    if let Some(feature) = unsupported_markdown_feature(&format_text) {
                        self.refuse(format!(
                            "markdown `{feature}` can't be written as Compose yet"
                        ));
                        return "Unit".to_string();
                    }
                    // The format and its arguments become one Compose AnnotatedString.
                    return format!("parseMarkdown({args})");
                }
                // Pick the Kotlin support function or constant for this builtin.
                let helper = match name.as_str() {
                    "ColorWithAlpha" => Some("colorWithAlpha"),
                    "ColorBrighter" => Some("colorBrighter"),
                    "ColorDarker" => Some("colorDarker"),
                    "ColorTransparentize" => Some("colorTransparentize"),
                    "ColorMix" => Some("colorMix"),
                    "Abs" => Some("absValue"),
                    "Ceil" => Some("ceilValue"),
                    "Floor" => Some("floorValue"),
                    "Round" => Some("roundValue"),
                    "Mod" => Some("modValue"),
                    "Sqrt" => Some("sqrtValue"),
                    "Sin" => Some("sinValue"),
                    "Cos" => Some("cosValue"),
                    "Pow" => Some("powValue"),
                    "StringCharacterCount" => Some("stringCharacterCount"),
                    "StringIsEmpty" => Some("stringIsEmpty"),
                    "StringReplaceAll" => Some("stringReplaceAll"),
                    "StringToFloat" => Some("stringToFloat"),
                    "StringIsFloat" => Some("stringIsFloat"),
                    "StringToStyledText" => Some("stringToStyledText"),
                    "ColorRgbaStruct" => Some("colorChannels"),
                    _ => None,
                };
                if let Some(helper_name) = helper {
                    return format!("{helper_name}({args})");
                }
                // Context getters have fixed constant answers for this subset.
                match name.as_str() {
                    "ScrollTo" => {
                        self.refuse(
                            "function `scroll-to` of `Flickable` can't be written as Compose yet"
                                .to_string(),
                        );
                        return "Unit".to_string();
                    }
                    "DefaultWindowTitle" => return "\"\"".to_string(),
                    "GetWindowScaleFactor" => return "1f".to_string(),
                    "GetWindowDefaultFontSize" => return "14f".to_string(),
                    "ReducedMotion" => return "SlintMotionRuntime.reducedMotion".to_string(),
                    "AccentColor" => return "SlintHostAnswers.accentColor".to_string(),
                    _ => {
                        self.refuse(format!(
                            "builtin function `{name}` can't be written as Compose yet"
                        ));
                        return "Unit".to_string();
                    }
                }
            }
        }
    }

    /// What:
    /// `easing_text(curve)` spells one Slint easing curve as a runtime value.
    /// Why:
    /// named curves map to the runtime's curve constants and a cubic-bezier call keeps its four controls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// easingText(curve: EasingCurve): string { ... }
    /// ```
    fn easing_text(
        &mut self,
        curve: &i_slint_compiler::expression_types::EasingCurve,
    ) -> String {
        // Match each Slint curve variant to its runtime constructor.
        match curve {
            i_slint_compiler::expression_types::EasingCurve::Linear => {
                return "SlintEasing.Linear".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::CubicBezier(a, b, c, d) => {
                return format!("SlintEasing.cubicBezier({a}f, {b}f, {c}f, {d}f)");
            }
            i_slint_compiler::expression_types::EasingCurve::EaseInElastic => {
                return "SlintEasing.EaseInElastic".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::EaseOutElastic => {
                return "SlintEasing.EaseOutElastic".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::EaseInOutElastic => {
                return "SlintEasing.EaseInOutElastic".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::EaseInBounce => {
                return "SlintEasing.EaseInBounce".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::EaseOutBounce => {
                return "SlintEasing.EaseOutBounce".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::EaseInOutBounce => {
                return "SlintEasing.EaseInOutBounce".to_string();
            }
            i_slint_compiler::expression_types::EasingCurve::Spring(_) => {
                self.refuse("a spring easing can't be written as Compose yet".to_string());
                return "SlintEasing.Linear".to_string();
            }
        }
    }
}

/// What:
/// `is_flickable_call_target(element)` says whether a function reference names a Flickable or ScrollView.
/// Why:
/// scroll-to is refused by its own name instead of as an unknown user function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFlickableCallTarget(element: ElementRc): boolean { return element is builtin Flickable or component ScrollView; }
/// ```
fn is_flickable_call_target(element: &i_slint_compiler::object_tree::ElementRc) -> bool {
    // Inspect the base type of the referenced element.
    match &element.borrow().base_type {
        // The Flickable builtin owns scroll-to.
        i_slint_compiler::element_type::ElementType::Builtin(builtin) => {
            return builtin.name == "Flickable";
        }
        // The std-widget ScrollView maps to the same scroll support.
        i_slint_compiler::element_type::ElementType::Component(component) => {
            return component.id == "ScrollView";
        }
        // Any other element has no scroll-to of its own.
        _ => return false,
    }
}

/// What:
/// `unsupported_markdown_feature(format)` names the first markdown feature outside the written subset.
/// Why:
/// Slint allows more markup than this generator writes,
/// and each one must be refused by name,
/// never dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unsupportedMarkdownFeature(format: string): string | undefined
/// ```
fn unsupported_markdown_feature(format: &str) -> Option<&'static str> {
    // Walk each line for the block markers markdown gives meaning to.
    for line in format.lines() {
        // Ignore leading spaces before a block marker.
        let trimmed = line.trim_start();
        // A hash starts a heading.
        if trimmed.starts_with('#') {
            return Some("a heading");
        }
        // A greater-than sign starts a block quote.
        if trimmed.starts_with('>') {
            return Some("a block quote");
        }
        // A dash, star or plus followed by a space starts a list item.
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
            return Some("a list");
        }
        // A number followed by a dot and a space starts an ordered list item.
        let digits = trimmed
            .chars()
            .take_while(|character| return character.is_ascii_digit())
            .count();
        if digits > 0
            && trimmed
                .get(digits..)
                .is_some_and(|rest| return rest.starts_with(". "))
        {
            return Some("a list");
        }
    }
    // Two stars make bold text.
    if format.contains("**") {
        return Some("bold");
    }
    // Two tildes make strikethrough text.
    if format.contains("~~") {
        return Some("strikethrough");
    }
    // A backtick makes inline code.
    if format.contains('`') {
        return Some("code");
    }
    // A square bracket starts a link or an image.
    if format.contains('[') {
        return Some("a link");
    }
    // A pipe starts a table.
    if format.contains('|') {
        return Some("a table");
    }
    // Only the underline tags `<u>` and `</u>` are written; every other angle bracket is refused.
    let mut rest = format;
    while let Some(position) = rest.find('<') {
        // The text after this angle bracket.
        let after = &rest[position..];
        // An opening underline tag is written.
        if after.starts_with("<u>") {
            rest = &after[3..];
            continue;
        }
        // A closing underline tag is written.
        if after.starts_with("</u>") {
            rest = &after[4..];
            continue;
        }
        // A font tag changes the text colour.
        if after.starts_with("<font") {
            return Some("colored text");
        }
        // Any other tag is outside the written subset.
        return Some("an HTML tag");
    }
    // A single star or underscore makes italic text.
    if format.contains('*') || format.contains('_') {
        return Some("italic");
    }
    // Everything in the format is plain characters, placeholders or underline tags.
    return None;
}

/// What:
/// `field_focus_target_is_text_input(arguments)` says whether a focus builtin call names a `TextInput`.
/// Why:
/// only the text field support offers `focus()` and `clearFocus()`;
/// focus on other elements waits for the
/// keyboard focus piece and stays refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fieldFocusTargetIsTextInput(args: Expression[]): boolean { const first = args[0]; return first is ElementReference && first.element.baseType === 'TextInput'; }
/// ```
fn field_focus_target_is_text_input(arguments: &[Expression]) -> bool {
    // The first argument of a member call is the element the function belongs to.
    let Some(Expression::ElementReference(weak_element)) = arguments.first() else {
        return false;
    };
    // A released weak reference names no element the writer can focus.
    let Some(element) = weak_element.upgrade() else {
        return false;
    };
    // Borrow the element only long enough to read its builtin base name.
    let borrowed = element.borrow();
    // A builtin text input accepts the field's own focus call.
    return matches!(
        &borrowed.base_type,
        i_slint_compiler::element_type::ElementType::Builtin(builtin)
            if builtin.name == "TextInput"
    );
}
