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
