//! Recognizes Flickable call targets,
//! unsupported markdown features and text-input focus targets.
//!
//! What:
//! `is_flickable_call_target` names a Flickable or ScrollView element,
//! `unsupported_markdown_feature` names the first markdown feature outside the written subset,
//! and `field_focus_target_is_text_input` says whether a focus call names a `TextInput`.
//! Why:
//! the call writer refuses each unsupported call or markdown feature by its own name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function isFlickableCallTarget(element: ElementRc): boolean
//! function unsupportedMarkdownFeature(format: string): string | undefined
//! function fieldFocusTargetIsTextInput(args: Expression[]): boolean
//! ```

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// focus target detection inspects the first call argument for an element reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `is_flickable_call_target(element)` says whether a function reference names a Flickable or ScrollView.
/// Why:
/// scroll-to is refused by its own name instead of as an unknown user function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFlickableCallTarget(element: ElementRc): boolean { return element is builtin Flickable or component ScrollView; }
/// ```
pub(in crate::writing_kotlin) fn is_flickable_call_target(
    element: &i_slint_compiler::object_tree::ElementRc
) -> bool {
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
pub(in crate::writing_kotlin) fn unsupported_markdown_feature(
    format: &str
) -> Option<&'static str> {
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
pub(in crate::writing_kotlin) fn field_focus_target_is_text_input(
    arguments: &[Expression]
) -> bool {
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
