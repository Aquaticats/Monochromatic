//! Element-kind checks and mappings used by scope collection and the tree writer.
//!
//! What:
//! `is_popup_window` and `is_tooltip` recognize those builtins,
//! `item_state_class` maps a builtin class to its support state class,
//! `is_path_command_element` recognizes path geometry children,
//! `callback_signature` returns a declared callback signature,
//! and `lower_first` makes an unnamed field name.
//! Why:
//! every writer module identifies element kinds and support classes through one table.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function isPopupWindow(element: ElementRc): boolean
//! function itemStateClass(name: string): string | undefined
//! ```

/// What:
/// `use i_slint_compiler::element_type::{ElementType, PropertyLookupMode};` imports base kinds and property lookup mode.
/// Why:
/// kind checks inspect the base type and callback lookup reads a component-local member.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PropertyLookupMode, type ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::{
    ElementType,
    PropertyLookupMode,
};

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's resolved binding expressions.
/// Why:
/// the role a wrapper or hidden input spells is an enumeration value in its `accessible-role` binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use i_slint_compiler::object_tree::find_parent_element;` finds the component element around one element.
/// Why:
/// the WebKit-like nearest-accessible rule needs the element tree's parent walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findParentElement } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::find_parent_element;

/// What:
/// `use i_slint_compiler::langtype::{Function, Type};` imports callback signatures and resolved types.
/// Why:
/// callback lookup returns a Function and checks whether a member type is a Callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Function, Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::{
    Function,
    Type,
};

/// What:
/// `use i_slint_compiler::object_tree::ElementRc;` imports one element's shared compiler cell.
/// Why:
/// every kind check and callback lookup reads one element record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementRc } from 'i-slint-compiler/object_tree';
/// ```
use i_slint_compiler::object_tree::ElementRc;

/// What:
/// `is_popup_window(element)` says whether an element is Slint's builtin PopupWindow.
/// Why:
/// popup children are collected into a content scope and the popup is drawn by SlintPopupWindow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPopupWindow(element: ElementRc): boolean { return element.baseType === 'PopupWindow'; }
/// ```
pub(crate) fn is_popup_window(element: &ElementRc) -> bool {
    return matches!(
        &element.borrow().base_type,
        ElementType::Builtin(builtin) if builtin.name == "PopupWindow"
    );
}

/// What:
/// `is_tooltip(element)` says whether an element is Slint's builtin Tooltip.
/// Why:
/// a tooltip wraps its owner instead of taking a layout field,
/// and its child is lazy tip content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTooltip(element: ElementRc): boolean { return element.baseType === 'Tooltip'; }
/// ```
pub(crate) fn is_tooltip(element: &ElementRc) -> bool {
    return matches!(
        &element.borrow().base_type,
        ElementType::Builtin(builtin) if builtin.name == "Tooltip"
    );
}

/// What:
/// `lower_first(text)` lower-cases the first character of a Kotlin identifier.
/// Why:
/// an unnamed element of type `Text` becomes the field `text`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lowerFirst(text: string): string { return text[0].toLowerCase() + text.slice(1); }
/// ```
pub(crate) fn lower_first(text: &str) -> String {
    // Lower-case the first character and keep the rest.
    let mut characters = text.chars();
    let Some(first) = characters.next() else {
        return String::new();
    };
    let mut out = String::new();
    out.push(first.to_lowercase().next().unwrap_or(first));
    out.push_str(characters.as_str());
    return out;
}

/// What:
/// `item_state_class(builtin_name)` maps a builtin element class to its Kotlin support state class.
/// Why:
/// each supported element kind has one state class holding its properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function itemStateClass(name: string): string | undefined
/// ```
pub(crate) fn item_state_class(builtin_name: &str) -> Option<&'static str> {
    // Match each supported builtin element kind.
    match builtin_name {
        // Rectangles and their compiler variants share one state class.
        "Rectangle" | "BasicBorderRectangle" | "BorderRectangle" => return Some("RectangleState"),
        // Texts of every compiler class share one state class.
        "Text" | "SimpleText" | "ComplexText" => return Some("TextState"),
        // Styled texts draw an AnnotatedString under their defaults.
        "StyledText" => return Some("StyledTextState"),
        // Pictures.
        "Image" | "ImageItem" => return Some("ImageState"),
        // Touch areas use the real touch support wrapper state.
        "TouchArea" => return Some("SlintTouchAreaElementState"),
        // Focus scopes use the real focus support wrapper state.
        "FocusScope" => return Some("SlintFocusScopeElementState"),
        // Empty placeholders.
        "Empty" => return Some("EmptyState"),
        // Box layouts are written by the layout support package.
        "HorizontalLayout" => return Some("HorizontalLayoutState"),
        "VerticalLayout" => return Some("VerticalLayoutState"),
        // Paths and their component roots share one support state class.
        "Path" => return Some("PathState"),
        // Timers hold interval, running and triggered and run through a frame-clock effect.
        "Timer" => return Some("TimerState"),
        // A ListView element holds its live list properties over the runtime list state.
        "ListView" => return Some("ListViewElementState"),
        // Flexbox layouts use the flexbox layout support.
        "FlexboxLayout" => return Some("FlexboxLayoutState"),
        // Popup windows hold their place, size, close policy and open state.
        "PopupWindow" => return Some("PopupWindowState"),
        // A Flickable element holds its live scroll properties over the runtime scroll state.
        "Flickable" => return Some("FlickableElementState"),
        // Text inputs use the text field support wrapper.
        "TextInput" => return Some("TextInputState"),
        // Windows are only component roots.
        "Window" | "WindowItem" => return Some("SlintRootState"),
        // Any other builtin was refused by the checker.
        _ => return None,
    }
}

/// What:
/// `is_path_command_element(element)` says whether an element is a Path's geometry child command.
/// Why:
/// MoveTo,
/// LineTo,
/// ArcTo,
/// CubicTo,
/// QuadraticTo and Close carry path geometry,
/// not drawn item fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPathCommandElement(element: ElementRc): boolean { return element is MoveTo | LineTo | ArcTo | CubicTo | QuadraticTo | Close; }
/// ```
pub(crate) fn is_path_command_element(element: &ElementRc) -> bool {
    // Read the element's builtin class name, if it is a builtin.
    let borrowed = element.borrow();
    let ElementType::Builtin(builtin) = &borrowed.base_type else {
        return false;
    };
    // Match the six shape commands of Slint's Path element.
    return matches!(
        builtin.name.as_str(),
        "MoveTo" | "LineTo" | "ArcTo" | "CubicTo" | "QuadraticTo" | "Close"
    );
}

/// What:
/// `callback_signature(ctx, element, name)` returns the declared callback signature when a binding targets one.
/// Why:
/// a callback binding is written as a lambda assigned to the handler field,
/// not as a property binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callbackSignature(element: ElementRc, name: string): Function | undefined
/// ```
pub(crate) fn callback_signature(
    element: &ElementRc,
    name: &str,
) -> Option<Function> {
    // `accessible-action-*` bindings behave like callbacks the support item state declares.
    match name {
        // Default, increment and decrement actions take no arguments.
        "accessible-action-default"
        | "accessible-action-increment"
        | "accessible-action-decrement"
        | "accessible-action-expand" => {
            return Some(Function {
                return_type: Type::Void,
                args: Vec::new(),
                arg_names: Vec::new(),
            });
        }
        // Setting a value takes the new value as text.
        "accessible-action-set-value" => {
            return Some(Function {
                return_type: Type::Void,
                args: vec![Type::String],
                arg_names: vec!["value".into()],
            });
        }
        // Other names are looked up on the element.
        _ => {}
    }
    // Look the member up through the element's base chain and builtins, which gives its callback signature.
    let borrowed = element.borrow();
    let lookup = borrowed.lookup_property(name, PropertyLookupMode::ComponentLocal);
    if let Type::Callback(signature) = lookup.property_type {
        return Some((*signature).clone());
    }
    return None;
}

/// What:
/// `effective_accessible_role(element)` reads the role Slint gives an element for its accessibility node.
/// Why:
/// a written `accessible-role` wins,
/// while Text,
/// TextInput and Image keep their builtin default roles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function effectiveAccessibleRole(element: ElementRc): string | undefined {
///   return explicitRole(element) ?? builtinDefault(element);
/// }
/// ```
fn effective_accessible_role(element: &ElementRc) -> Option<String> {
    // A role written on the element is the most derived one.
    let borrowed = element.borrow();
    if let Some(binding) = borrowed.binding("accessible-role")
        && let Expression::EnumerationValue(value) = binding.value_expression()
    {
        return value
            .enumeration
            .values
            .get(value.value)
            .map(|name| return name.to_string());
    }
    // The builtin roles Slint gives an element with no written role.
    match &borrowed.base_type {
        ElementType::Builtin(builtin) => match builtin.name.as_str() {
            // Text speaks its characters as a label.
            "Text" | "SimpleText" | "ComplexText" => return Some("text".to_string()),
            // A TextInput speaks its value as a text input.
            "TextInput" => return Some("text-input".to_string()),
            // An Image is an image role.
            "Image" | "ImageItem" => return Some("image".to_string()),
            // Every other builtin has no default role.
            _ => return None,
        },
        // Components, globals and interfaces add no default role here.
        _ => return None,
    }
}

/// What:
/// `is_builtin_text_input(element)` says whether an element is Slint's TextInput builtin.
/// Why:
/// only the builtin TextInput holds text editing state the accessibility node needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBuiltinTextInput(element: ElementRc): boolean
/// ```
fn is_builtin_text_input(element: &ElementRc) -> bool {
    // Read the base kind and compare the builtin's name.
    let borrowed = element.borrow();
    return matches!(&borrowed.base_type, ElementType::Builtin(builtin) if builtin.name == "TextInput");
}

/// What:
/// `is_text_input_wrapper_role(role)` says whether a role describes the text of the TextInput below it.
/// Why:
/// Slint's AccessKit tree exposes the input's text on `text-input` and `spinbox` wrappers only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTextInputWrapperRole(role: string): boolean { return role === 'text-input' || role === 'spinbox'; }
/// ```
fn is_text_input_wrapper_role(role: &str) -> bool {
    // Match the two roles Slint lets wrap a text input.
    return matches!(role, "text-input" | "spinbox");
}

/// What:
/// `first_text_input_in(element)` finds the first TextInput below an element in declaration order.
/// Why:
/// Slint's AccessKit tree exposes only the first input below a wrapper,
/// never one in a popup tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstTextInputIn(element: ElementRc): ElementRc | undefined
/// ```
fn first_text_input_in(element: &ElementRc) -> Option<ElementRc> {
    // Walk the element's children in declaration order.
    let children = element.borrow().children.clone();
    for child in children {
        // A popup starts its own item tree, so its TextInput belongs to no wrapper outside it.
        if is_popup_window(&child) {
            continue;
        }
        // The first builtin TextInput is the one a wrapper exposes.
        if is_builtin_text_input(&child) {
            return Some(child);
        }
        // Look below a container child until a TextInput is found.
        if let Some(found) = first_text_input_in(&child) {
            return Some(found);
        }
    }
    return None;
}

/// What:
/// `nearest_text_input_wrapper(input)` walks up to the nearest accessible element around an input.
/// Why:
/// Slint exposes an input's text only from the accessible item nearest to it when that role wraps an input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nearestTextInputWrapper(input: ElementRc): ElementRc | undefined
/// ```
fn nearest_text_input_wrapper(input: &ElementRc) -> Option<ElementRc> {
    // Walk from the input toward the component root one parent at a time.
    let mut child = input.clone();
    while let Some(parent) = find_parent_element(&child) {
        // A popup boundary hides the elements outside its tree.
        if is_popup_window(&parent) {
            return None;
        }
        // The nearest element with a role decides which item exposes the input.
        if let Some(role) = effective_accessible_role(&parent) {
            // A `none` role is not accessible, so the walk goes on above it.
            if role == "none" {
                child = parent;
                continue;
            }
            // A text-input or spinbox role owns the input's speech.
            if is_text_input_wrapper_role(&role) {
                return Some(parent);
            }
            // Another role such as a button is the nearest accessible item and owns no text input.
            return None;
        }
        // An element with no role is not accessible; keep walking up.
        child = parent;
    }
    return None;
}

/// What:
/// `text_input_wrapper_for(input)` names the wrapper element whose speech a hidden TextInput takes.
/// Why:
/// a TextInput with `accessible-role: none` below a text-input wrapper is exposed once as that wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textInputWrapperFor(input: ElementRc): ElementRc | undefined
/// ```
pub(crate) fn text_input_wrapper_for(input: &ElementRc) -> Option<ElementRc> {
    // Only a builtin TextInput with an explicit none role hides itself for a wrapper.
    if !is_builtin_text_input(input) {
        return None;
    }
    if effective_accessible_role(input).as_deref() != Some("none") {
        return None;
    }
    // The nearest accessible ancestor must be the wrapper that owns its text.
    let wrapper = nearest_text_input_wrapper(input)?;
    // The wrapper exposes only the first TextInput below it.
    let first = first_text_input_in(&wrapper)?;
    if !std::rc::Rc::ptr_eq(&first, input) {
        return None;
    }
    return Some(wrapper);
}

/// What:
/// `hidden_text_input_of(wrapper)` names the hidden TextInput whose speech a wrapper takes.
/// Why:
/// a wrapper with a text-input or spinbox role and a hidden TextInput below it speaks as one field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hiddenTextInputOf(wrapper: ElementRc): ElementRc | undefined
/// ```
pub(crate) fn hidden_text_input_of(wrapper: &ElementRc) -> Option<ElementRc> {
    // Only a text-input or spinbox wrapper owns an input's speech.
    let role = effective_accessible_role(wrapper)?;
    if !is_text_input_wrapper_role(&role) {
        return None;
    }
    // The first TextInput below it must name this wrapper as its owner.
    let input = first_text_input_in(wrapper)?;
    let found = text_input_wrapper_for(&input)?;
    if std::rc::Rc::ptr_eq(&found, wrapper) {
        return Some(input);
    }
    return None;
}
