//! Kotlin types and default values for Slint's types.
//!
//! What:
//! it maps each resolved Slint type to the Kotlin type of a `Prop`,
//! a callback signature or a cast,
//! and registers enum classes the writer generates.
//! Why:
//! one place decides how a written property type is spelled and which default it starts with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer rendering types and defaults
//! ```

/// What:
/// `use super::writer_state::Writer;` imports the writer state whose enum table and location refusals use.
/// Why:
/// these methods are `impl Writer` blocks in a sibling module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writer } from './mod';
/// ```
use super::writer_state::Writer;

/// What:
/// `use super::names;` imports the naming helpers for generated enum class and constant names.
/// Why:
/// a user enum and its values need stable PascalCase Kotlin identifiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from './names';
/// ```
use super::names;

/// What:
/// `use i_slint_compiler::langtype::{Enumeration, Function, Type};` imports Slint's type records.
/// Why:
/// mapping and default values read property types,
/// enum values and callback signatures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Enumeration, Function, Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::{
    Enumeration,
    Function,
    Type,
};

/// What:
/// `builtin_struct_name(name)` names a value struct the support already declares,
/// or `None`.
/// Why:
/// `KeyEvent` and `KeyboardModifiers` arrive in key callbacks typed by Slint,
/// and the support
/// `KeyEvent` class is the one the text field handler parameter has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function builtinStructName(name: string): string | undefined { return ({ KeyEvent: 'KeyEvent', KeyboardModifiers: 'KeyboardModifiers' })[name]; }
/// ```
fn builtin_struct_name(name: &str) -> Option<&'static str> {
    // Match each support value struct by its written Slint name.
    match name {
        // The key event a key-pressed and key-released callback receives.
        "KeyEvent" => return Some("KeyEvent"),
        // The modifier flags carried inside a key event.
        "KeyboardModifiers" => return Some("KeyboardModifiers"),
        // The pointer event a TouchArea pointer-event callback receives.
        "PointerEvent" => return Some("SlintPointerEvent"),
        // The wheel event a TouchArea scroll-event callback receives.
        "PointerScrollEvent" => return Some("SlintPointerScrollEvent"),
        // Every other struct becomes a generated data class.
        _ => return None,
    }
}

/// What:
/// `impl Writer` here holds Slint-to-Kotlin type spelling:
/// `ty`,
/// `default_value`,
/// `callback_type`,
/// `structure`,
/// `enumeration` and the builtin struct names.
/// Why:
/// declared fields,
/// callbacks and generated data classes all ask the same type rules for their Kotlin spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer mapping Slint types to Kotlin types and defaults
/// ```
impl Writer {
    /// What:
    /// `ty(&mut self, t: &Type) -> String` returns the Kotlin type name of one Slint type.
    /// Why:
    /// properties,
    /// callbacks and functions need matching Kotlin type spellings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ty(t: Type): string
    /// ```
    pub(crate) fn ty(
        &mut self,
        t: &Type,
    ) -> String {
        // Pick the Kotlin spelling of each supported Slint type.
        match t {
            // A void value is Kotlin's `Unit`.
            Type::Void => return "Unit".to_string(),
            // 32-bit signed integer equals Kotlin's Int width (siblings: Int? Long? Short? Byte).
            Type::Int32 => return "Int".to_string(),
            // Text is an immutable Kotlin String (sibling: StringBuilder).
            Type::String => return "String".to_string(),
            // Boolean.
            Type::Bool => return "Boolean".to_string(),
            // 32-bit ARGB color from Compose graphics.
            Type::Color => return "Color".to_string(),
            // A fill: solid color or gradient.
            Type::Brush => return "Brush".to_string(),
            // A picture reference, the support class Img (sibling: Compose ImageBitmap, which Img wraps).
            Type::Image => return "Img".to_string(),
            // An easing curve.
            Type::Easing => return "SlintEasing".to_string(),
            // A mouse cursor enum the support file names.
            Type::MouseCursor => return "MouseCursor".to_string(),
            // A named struct becomes a Kotlin data class.
            Type::Struct(structure) => return self.structure(structure),
            // An enumeration becomes a Kotlin enum class.
            Type::Enumeration(enumeration) => return self.enumeration(enumeration),
            // A list becomes a Kotlin List of its element type.
            Type::Array(inner) => {
                // Element type of the list.
                let element = self.ty(inner);
                return format!("List<{element}>");
            }
            // An untyped model becomes a list of nullable Kotlin values (sibling: a typed List).
            Type::Model => return "List<Any?>".to_string(),
            // Slint's styled text is Compose's text with styled spans.
            Type::StyledText => return "AnnotatedString".to_string(),
            // A callback's function type is written without the wrapper type.
            Type::Callback(signature) | Type::Function(signature) => {
                return self.callback_type(signature);
            }
            // An element reference is any element's state object.
            Type::ElementReference => return "ItemState".to_string(),
            // Any other type is refused.
            other => {
                // Every length, angle, duration and unit product is a Kotlin Float.
                if other.as_unit_product().is_some() {
                    return "Float".to_string();
                }
                // Name a numeric scalar family explicitly.
                let numeric = matches!(
                    other,
                    Type::Float32
                        | Type::Duration
                        | Type::PhysicalLength
                        | Type::LogicalLength
                        | Type::Rem
                        | Type::Angle
                        | Type::Percent
                );
                if numeric {
                    return "Float".to_string();
                }
                // Refuse the type by name at the current location.
                self.refuse(format!("type `{other}` can't be written as Compose yet"));
                return "Any?".to_string();
            }
        }
    }

    /// What:
    /// `enumeration(&mut self, e: &Enumeration) -> String` returns the Kotlin enum class name for one Slint enum
    /// and records a declaration for user-defined enums.
    /// Why:
    /// builtin enums keep the support names;
    /// user enums need one generated Kotlin enum class.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// enumeration(e: Enumeration): string { register `enum class E_Name { ... }`; return name; }
    /// ```
    pub(crate) fn enumeration(
        &mut self,
        e: &Enumeration,
    ) -> String {
        // Builtin enums keep the names the support Enums.kt declares.
        let support_name = match e.name.as_str() {
            "AccessibleRole" => Some("AccessibleRole"),
            "AccessibleLiveness" => Some("AccessibleLiveness"),
            "TextHorizontalAlignment" => Some("HorizontalAlignment"),
            "TextVerticalAlignment" => Some("VerticalAlignment"),
            "TextWrap" => Some("TextWrap"),
            "TextOverflow" => Some("TextOverflow"),
            "ImageFit" => Some("ImageFit"),
            "CrossAxisAlignment" => Some("CrossAxisAlignment"),
            "AnimationDirection" => Some("AnimationDirection"),
            "LayoutAlignment" => Some("BoxAlignment"),
            "FlexboxLayoutDirection" => Some("FlexDirection"),
            "FlexboxLayoutWrap" => Some("FlexWrap"),
            "BuiltInMouseCursor" => Some("MouseCursor"),
            "PopupClosePolicy" => Some("SlintPopupClosePolicy"),
            "FillRule" => Some("FillRule"),
            "LineCap" => Some("LineCap"),
            "LineJoin" => Some("LineJoin"),
            "ScrollBehavior" => Some("SlintScrollBehavior"),
            "ScrollBarPolicy" => Some("ScrollBarPolicy"),
            "OperatingSystemType" => Some("OperatingSystemType"),
            "InputType" => Some("InputType"),
            "EventResult" => Some("EventResult"),
            "FocusReason" => Some("SlintFocusReason"),
            "PointerEventKind" => Some("SlintPointerEventKind"),
            "PointerEventButton" => Some("SlintPointerEventButton"),
            _ => None,
        };
        if let Some(name) = support_name {
            return name.to_string();
        }
        // Kotlin enum class name; `E_` marks generated enums.
        let class_name = format!("E_{}", names::type_name(&e.name));
        // Kotlin constants in PascalCase, one per Slint value.
        let constants = e
            .values
            .iter()
            .map(|value| return names::pascal(value))
            .collect::<Vec<String>>()
            .join(", ");
        // The declaration, stored once under its name.
        let declaration = format!("enum class {class_name} {{ {constants} }}");
        self.enums.entry(class_name.clone()).or_insert(declaration);
        return class_name;
    }

    /// What:
    /// `structure(&mut self, s: &Struct) -> String` returns the Kotlin data class name of a Slint struct.
    /// Why:
    /// a struct-valued property needs a Kotlin record type with its written fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// structure(s: Struct): string { register `data class S_Name(val a: ...)`; return name; }
    /// ```
    pub(crate) fn structure(
        &mut self,
        s: &i_slint_compiler::langtype::Struct,
    ) -> String {
        // The struct's written name as a Kotlin class name; anonymous structs get a fallback name.
        let written_name = s.name.slint_name().map_or_else(
            || return "Anonymous".to_string(),
            |name| return name.to_string(),
        );
        // Builtin key structs keep the support names the text field callbacks read.
        if let Some(support_name) = builtin_struct_name(&written_name) {
            return support_name.to_string();
        }
        let class_name = format!("S_{}", names::type_name(&written_name));
        // Build one constructor parameter per field.
        let mut fields = String::new();
        for (field_name, field_type) in &s.fields {
            // Kotlin type of this field.
            let kotlin_type = self.ty(field_type);
            // Kotlin default value of this field.
            let default = self.default_value(field_type);
            if !fields.is_empty() {
                fields.push_str(", ");
            }
            fields.push_str(&format!(
                "val {}: {kotlin_type} = {default}",
                names::camel(field_name)
            ));
        }
        // One declaration per struct name.
        let declaration = format!("data class {class_name}({fields})");
        self.structs
            .entry(class_name.clone())
            .or_insert(declaration);
        return class_name;
    }

    /// What:
    /// `default_value(&mut self, t: &Type) -> String` returns the Kotlin initial value of one Slint type.
    /// Why:
    /// every `Prop` starts with a value a reader sees before any binding runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// defaultValue(t: Type): string
    /// ```
    pub(crate) fn default_value(
        &mut self,
        t: &Type,
    ) -> String {
        // Pick a neutral default for each supported type.
        match t {
            // No value is Kotlin's Unit.
            Type::Void => return "Unit".to_string(),
            // An integer starts at zero (siblings: Int? Long? Short? Byte).
            Type::Int32 => return "0".to_string(),
            // Text starts empty.
            Type::String => return "\"\"".to_string(),
            // A boolean starts false.
            Type::Bool => return "false".to_string(),
            // A colour starts transparent.
            Type::Color => return "Color.Transparent".to_string(),
            // A brush starts transparent.
            Type::Brush => return "SolidColor(Color.Transparent)".to_string(),
            // A picture starts absent.
            Type::Image => return "Img.NONE".to_string(),
            // An easing curve starts linear.
            Type::Easing => return "SlintEasing.Linear".to_string(),
            // A mouse cursor starts as the default arrow.
            Type::MouseCursor => return "MouseCursor.Default".to_string(),
            // A list starts empty.
            Type::Array(_) => return "emptyList()".to_string(),
            // An untyped model starts as an empty list of nullable values.
            Type::Model => return "emptyList<Any?>()".to_string(),
            // Styled text starts empty.
            Type::StyledText => return "AnnotatedString(\"\")".to_string(),
            // An enum starts at its declared default value.
            Type::Enumeration(enumeration) => {
                // Kotlin enum class name.
                let class_name = self.enumeration(enumeration);
                // Value name at the default index.
                let value = enumeration
                    .values
                    .get(enumeration.default_value)
                    .map_or_else(
                        || return "".to_string(),
                        |value| return names::pascal(value),
                    );
                return format!("{class_name}.{value}");
            }
            // An element reference starts as a plain item state for the rare default value.
            Type::ElementReference => return "ItemState()".to_string(),
            // A struct starts with all fields at their defaults.
            Type::Struct(structure) => {
                // A builtin support struct uses its own constructor defaults.
                let written_name = structure.name.slint_name();
                if let Some(support_name) = written_name
                    .as_deref()
                    .and_then(|name| return builtin_struct_name(name))
                {
                    return match support_name {
                        // A pointer event needs its kind, button and two coordinates.
                        "SlintPointerEvent" => {
                            "SlintPointerEvent(SlintPointerEventKind.Cancel, SlintPointerEventButton.Other, 0f, 0f)".to_string()
                        }
                        // A wheel event needs its two pixel deltas.
                        "SlintPointerScrollEvent" => {
                            "SlintPointerScrollEvent(0f, 0f)".to_string()
                        }
                        // Key events and modifiers carry defaults for every field.
                        other => format!("{other}()"),
                    };
                }
                // Kotlin data class name.
                let class_name = self.structure(structure);
                return format!("{class_name}()");
            }
            // A numeric scalar starts at zero.
            other => {
                if other.as_unit_product().is_some()
                    || matches!(
                        other,
                        Type::Float32
                            | Type::Duration
                            | Type::PhysicalLength
                            | Type::LogicalLength
                            | Type::Rem
                            | Type::Angle
                            | Type::Percent
                    )
                {
                    return "0f".to_string();
                }
                // Unknown types already refused in `ty`; use a neutral placeholder.
                return "Unit".to_string();
            }
        }
    }

    /// What:
    /// `callback_type(&mut self, signature: &Function) -> String` returns the Kotlin function type of a callback.
    /// Why:
    /// `Cb<(Int) -> Unit>` types the handler field of a callback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// callbackType(signature: Function): string { return `(${args.map(ty).join(', ')}) -> ${ty(ret)}`; }
    /// ```
    pub(crate) fn callback_type(
        &mut self,
        signature: &Function,
    ) -> String {
        // Kotlin types of the callback's arguments, comma-separated.
        let arguments = signature
            .args
            .iter()
            .map(|argument| return self.ty(argument))
            .collect::<Vec<String>>()
            .join(", ");
        // Kotlin return type of the callback.
        let return_type = self.ty(&signature.return_type);
        // Compose the Kotlin function type.
        return format!("({arguments}) -> {return_type}");
    }
}
