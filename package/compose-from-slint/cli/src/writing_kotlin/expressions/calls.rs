//! Writes callbacks,
//! user function calls and builtin calls as Kotlin invocations.
//!
//! What:
//! `function_path` names a function's state object or global,
//! and `call_expression` writes text field methods,
//! timer methods,
//! popup show and close,
//! callbacks,
//! user functions and support builtins.
//! Why:
//! every call shape has one Kotlin spelling and unsupported calls are refused by name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer writing callbacks, functions and builtin calls
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose expression renderer renders call arguments.
/// Why:
/// call arguments and targets are rendered through the writer's expression method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// function paths and callback targets resolve elements through their component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from '../element';
/// ```
use super::super::element::ComponentCtx;

/// What:
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// function and callback names become Kotlin fields and methods under their written names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use super::call_helpers::{field_focus_target_is_text_input, is_flickable_call_target, unsupported_markdown_feature};`
/// imports the call target checks.
/// Why:
/// call writing refuses scroll-to,
/// unsupported markdown and focus on non-text elements by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fieldFocusTargetIsTextInput, isFlickableCallTarget, unsupportedMarkdownFeature } from './call_helpers';
/// ```
use super::call_helpers::{
    field_focus_target_is_text_input,
    is_flickable_call_target,
    unsupported_markdown_feature,
};

/// What:
/// `use i_slint_compiler::expression_tree::{Callable, Expression};` imports call kinds and arguments.
/// Why:
/// call writing matches callbacks,
/// functions and builtins and renders each argument expression.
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
/// `impl Writer` here writes callbacks,
/// user functions and builtin calls as Kotlin expressions or statements.
/// Why:
/// every call shape becomes one Kotlin call and unsupported calls refuse by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer writing calls
/// ```
impl Writer {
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
    pub(in crate::writing_kotlin) fn function_path(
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
    pub(in crate::writing_kotlin) fn call_expression(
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
}
