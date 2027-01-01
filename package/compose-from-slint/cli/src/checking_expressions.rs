//! Checks expressions in bindings for shapes the writer cannot spell.
//!
//! What:
//! walks one resolved expression tree and records a refusal for an unsupported cast,
//! builtin function or variant.
//! Why:
//! expressions are where most gaps hide;
//! refusing them here guarantees the writer never sees one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function checkExpression(expression: Expression, binding, element, refusals): void
//! ```

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports resolved expression nodes.
/// Why:
/// the check matches each expression variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's type record.
/// Why:
/// a cast only has Kotlin text for supported target types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use crate::checking_what_can_be_written::{SUPPORTED_FUNCTIONS, format_location, location_of_element};`
/// imports the supported function list and source location formatting.
/// Why:
/// a refusal names the binding's file and line and checks builtin names against one list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SUPPORTED_FUNCTIONS, formatLocation, locationOfElement } from './checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::{
    Refusals,
    SUPPORTED_FUNCTIONS,
    UNSUPPORTED_TEXT_INPUT_PROPERTIES,
    format_location,
    has_name,
    location_of_element,
};

/// What:
/// `check_expression(expression, binding, element, refusals)` walks one expression tree for unsupported shapes.
/// Why:
/// expressions are where most gaps hide;
/// refusing them here guarantees the writer never sees one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkExpression(expression: Expression, binding, element, refusals): void
/// ```
pub(crate) fn check_expression(
    expression: &Expression,
    binding: &i_slint_compiler::expression_tree::BindingExpression,
    element: &i_slint_compiler::object_tree::Element,
    refusals: &mut Refusals,
) {
    // The refusal prefix for this expression.
    let location = match binding.span.as_ref() {
        // Use the binding's own source location when present.
        Some(span) => format_location(span),
        // Fall back to the element's location.
        None => location_of_element(element),
    };
    // Walk every node of the expression tree.
    expression.visit_recursive(&mut |node| {
        // Each node is judged by its variant.
        match node {
            // Literals and plain references have no children to judge.
            Expression::StringLiteral(_)
            | Expression::NumberLiteral(_, _)
            | Expression::BoolLiteral(_)
            | Expression::FunctionParameterReference {
                ..
            }
            | Expression::ReadLocalVariable {
                ..
            }
            | Expression::EnumerationValue(_)
            | Expression::RepeaterModelReference {
                ..
            }
            | Expression::RepeaterIndexReference {
                ..
            }
            | Expression::ElementReference(_)
            | Expression::ImageReference {
                ..
            }
            | Expression::MouseCursor(_)
            | Expression::EasingCurve(_)
            | Expression::StoreLocalVariable {
                ..
            }
            | Expression::ArrayIndex {
                ..
            }
            | Expression::Struct {
                ..
            }
            | Expression::Array {
                ..
            }
            | Expression::CodeBlock(_)
            | Expression::SelfAssignment {
                ..
            }
            | Expression::BinaryExpression {
                ..
            }
            | Expression::UnaryOp {
                ..
            }
            | Expression::Condition {
                ..
            }
            | Expression::MinMax {
                ..
            }
            | Expression::ReturnStatement(_) => {}
            // A property reference is checked when it reads a left-out text input property.
            Expression::PropertyReference(reference) => {
                // The name as written in the `.slint` file.
                let name = reference.declared_name();
                // The element whose property is read.
                let target = reference.element();
                // Borrow the target only for this check so no borrow spans the refusal line.
                let target_is_text_input = matches!(
                    &target.borrow().base_type,
                    i_slint_compiler::element_type::ElementType::Builtin(builtin)
                        if builtin.name == "TextInput"
                );
                // A left-out builtin text input property is refused at the reading binding's line.
                if target_is_text_input && has_name(UNSUPPORTED_TEXT_INPUT_PROPERTIES, &name) {
                    refusals.push(format!(
                        "{location}: property `{name}` of `TextInput` can't be written as Compose yet"
                    ));
                }
            }
            // A struct field is checked when it names a field the support event class does not carry.
            Expression::StructFieldAccess {
                base,
                name,
            } => {
                // Slint's PointerEvent carries modifiers, while the touch support event carries the local pointer
                // place and no modifier flags; reading modifiers is refused by name at this line.
                let pointer_event = matches!(
                    base.ty(),
                    Type::Struct(structure)
                        if structure
                            .name
                            .slint_name()
                            .is_some_and(|struct_name| return struct_name == "PointerEvent")
                );
                if pointer_event && name.as_str() == "modifiers" {
                    refusals.push(format!(
                        "{location}: property `modifiers` of `PointerEvent` can't be written as Compose yet"
                    ));
                }
            }
            // A cast is refused when its target type has no Kotlin spelling.
            Expression::Cast {
                to,
                ..
            } => {
                if !supported_cast_target(to) {
                    refusals.push(format!(
                        "{location}: a cast to `{to}` can't be written as Compose yet"
                    ));
                }
            }
            // A builtin function name is checked against the supported list.
            Expression::FunctionCall {
                function,
                arguments,
                ..
            } => {
                match function {
                    i_slint_compiler::expression_tree::Callable::Builtin(builtin) => {
                        let name = format!("{builtin:?}");
                        // Focus on a text input is written by the text field support alone; other targets wait for
                        // the keyboard focus piece and stay refused.
                        let text_input_focus = matches!(name.as_str(), "SetFocusItem" | "ClearFocusItem")
                            && focus_target_is_text_input(arguments);
                        if !text_input_focus {
                            check_builtin_function_name(&name, &location, refusals);
                        }
                    }
                    i_slint_compiler::expression_tree::Callable::Function(reference)
                        if reference.declared_name().as_str() == "scroll-to"
                            && is_flickable_element(&reference.element()) =>
                    {
                        refusals.push(format!(
                            "{location}: function `scroll-to` of `Flickable` can't be written as Compose yet"
                        ));
                    }
                    _ => {}
                }
            }
            // Any other variant is refused by its variant name.
            other => {
                refusals.push(format!(
                    "{location}: expression `{}` can't be written as Compose yet",
                    variant_name_of(other)
                ));
            }
        }
    });
}

/// What:
/// `is_flickable_element(element)` says whether a function reference belongs to a Flickable or ScrollView.
/// Why:
/// the scroll-to function is refused by its own name rather than as an unknown user function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFlickableElement(element: ElementRc): boolean { return element baseType is builtin Flickable or component ScrollView; }
/// ```
fn is_flickable_element(element: &i_slint_compiler::object_tree::ElementRc) -> bool {
    // Inspect the base type of the referenced element.
    match &element.borrow().base_type {
        // A Flickable builtin and a std-widget ScrollView both scroll.
        i_slint_compiler::element_type::ElementType::Builtin(builtin) => {
            return builtin.name == "Flickable";
        }
        i_slint_compiler::element_type::ElementType::Component(component) => {
            return component.id == "ScrollView";
        }
        // Anything else has no scroll-to function of its own.
        _ => return false,
    }
}

/// What:
/// `check_builtin_function_name(name, location, refusals)` decides whether a builtin function has a Kotlin form.
/// Why:
/// the supported list is in one place,
/// so a refused function names the feature it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkBuiltinFunctionName(name: string, location: string, refusals: string[]): void
/// ```
fn check_builtin_function_name(
    name: &str,
    location: &str,
    refusals: &mut Refusals,
) {
    // Flickable's scroll-to keeps its written name in the refusal.
    if name == "ScrollTo" {
        refusals.push(format!(
            "{location}: function `scroll-to` of `Flickable` can't be written as Compose yet"
        ));
        return;
    }
    // First name the left-out feature a refused function belongs to, when there is one.
    if let Some(feature) = feature_behind_function(name) {
        refusals.push(format!(
            "{location}: `{name}` needs {feature}, which can't be written as Compose yet"
        ));
        return;
    }
    // Then refuse any unknown builtin function.
    if !has_name(SUPPORTED_FUNCTIONS, name) {
        refusals.push(format!(
            "{location}: builtin function `{name}` can't be written as Compose yet"
        ));
    }
}

/// What:
/// `feature_behind_function(name)` names the left-out feature a builtin function belongs to.
/// Why:
/// a refusal saying "popups and menus" tells a reader which feature is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function featureBehind(name: string): string | undefined
/// ```
fn feature_behind_function(name: &str) -> Option<&'static str> {
    // Match the function names whose feature is left out for now.
    match name {
        // Popup menus are windows of their own; plain PopupWindow show() and close() are written now.
        "ShowPopupMenu"
        | "ShowPopupMenuInternal"
        | "ContextMenuClose"
        | "ContextMenuIsOpen"
        | "ClosePopup" => return Some("popups and menus"),
        // Layout info functions belong to the layout support.
        "ImplicitLayoutInfo" | "ItemAbsolutePosition" => return Some("layouts"),
        // The timer update pass is internal to the Slint compiler.
        "UpdateTimers" => return Some("timers"),
        // Custom fonts are not written yet.
        "RegisterCustomFontByPath" | "RegisterCustomFontByMemory" => return Some("custom fonts"),
        // Opening a URL asks the host app.
        "OpenUrl" => return Some("opening a URL"),
        // A picture's measured size is not written yet.
        "ImageSize" => return Some("a picture's measured size"),
        // Any other function has no named left-out feature.
        _ => return None,
    }
}

/// What:
/// `focus_target_is_text_input(arguments)` says whether a focus builtin call names a `TextInput`.
/// Why:
/// the text field support offers `focus()` and `clearFocus()` itself,
/// while focus on other elements waits for
/// the keyboard focus piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function focusTargetIsTextInput(args: Expression[]): boolean { const first = args[0]; return first is ElementReference && first.element.baseType === 'TextInput'; }
/// ```
fn focus_target_is_text_input(arguments: &[Expression]) -> bool {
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

/// What:
/// `supported_cast_target(to)` says whether the writer has Kotlin text for a cast to this type.
/// Why:
/// a cast to a model,
/// path or callback has no Kotlin form in this piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function supportedCastTarget(to: Type): boolean
/// ```
fn supported_cast_target(to: &Type) -> bool {
    // Only plain scalar types and unit products have Kotlin cast text.
    let plain = matches!(
        to,
        Type::Int32
            | Type::Float32
            | Type::String
            | Type::Bool
            | Type::Color
            | Type::Brush
            | Type::Void
            | Type::Percent
            | Type::Model
            | Type::Struct(_)
    );
    return plain || to.as_unit_product().is_some();
}

/// What:
/// `variant_name_of(expression)` names a typed expression variant for a refusal message.
/// Why:
/// debug formatting prints the whole inner data;
/// only the variant's first word is useful.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function variantNameOf(expression: Expression): string
/// ```
fn variant_name_of(expression: &Expression) -> String {
    // Format the expression once and take its leading alphanumeric word.
    let text = format!("{expression:?}");
    // The variant name is the leading word before any punctuation.
    let first = text
        .split(|character: char| return !character.is_alphanumeric())
        .next()
        .unwrap_or_default();
    // Return the name as owned text.
    return first.to_string();
}
