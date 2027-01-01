//! Kotlin literal and operator spelling for generated expressions.
//!
//! What:
//! escapes strings,
//! formats Float literals and maps Slint operator characters to Kotlin.
//! Why:
//! one place keeps escaping and operator spelling consistent across expression forms.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // literal and operator helpers
//! ```

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// `variant_name` formats one expression's debug text to name the variant a refusal reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `kotlin_string(text)` escapes a string literal for Kotlin.
/// Why:
/// quotes,
/// backslashes,
/// newlines and `$` must not break or interpolate a generated string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kotlinString(text: string): string { return JSON.stringify(text).replace('$', '\\$'); }
/// ```
pub(crate) fn kotlin_string(text: &str) -> String {
    return format!("\"{}\"", kotlin_escape(text));
}

/// What:
/// `kotlin_escape(text)` escapes characters Kotlin treats specially inside a string literal.
/// Why:
/// both string literals and picture names use the same escaping rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kotlinEscape(text: string): string { return text.replace(/[\\"$\\n\\r\\t]/g, ...); }
/// ```
pub(crate) fn kotlin_escape(text: &str) -> String {
    // Collect the escaped characters.
    let mut out = String::new();
    for character in text.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '$' => out.push_str("\\$"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    return out;
}

/// What:
/// `float_literal(value)` formats a Float literal for Kotlin.
/// Why:
/// Kotlin needs the `f` suffix for every Float number in generated expressions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function floatLiteral(value: number): string { return `${value}f`; }
/// ```
pub(crate) fn float_literal(value: f64) -> String {
    // Rust's Display prints integral values without a trailing `.0`, which Kotlin accepts with `f`.
    return format!("{value}f");
}

/// What:
/// `binary_operator(op)` maps a Slint binary operator character to Kotlin.
/// Why:
/// Slint spells equality `=`,
/// boolean and `&` and `|`,
/// which differ from Kotlin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function binaryOperator(op: string): string { return ({'=': '==', '&': '&&', '|': '||', '≤': '<='})[op] ?? op; }
/// ```
pub(crate) fn binary_operator(op: char) -> String {
    // Return the Kotlin operator text for each Slint operator.
    match op {
        '=' => return "==".to_string(),
        '!' => return "!=".to_string(),
        '&' => return "&&".to_string(),
        '|' => return "||".to_string(),
        '\u{2264}' => return "<=".to_string(),
        '\u{2265}' => return ">=".to_string(),
        '\u{2260}' => return "!=".to_string(),
        other => return other.to_string(),
    }
}

/// What:
/// `unary_operator(op)` maps a Slint unary operator character to Kotlin.
/// Why:
/// negation and logical not have one Kotlin spelling each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unaryOperator(op: string): string { return op; }
/// ```
pub(crate) fn unary_operator(op: char) -> String {
    // Kotlin spells unary minus and not the same as Slint.
    return op.to_string();
}

/// What:
/// `variant_name(expression)` names an expression variant for a refusal.
/// Why:
/// debug formatting prints inner data;
/// only the leading variant name is readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function variantName(expression: Expression): string { return String(expression.constructor.name); }
/// ```
pub(crate) fn variant_name(expression: &Expression) -> String {
    // Take the leading alphanumeric word of the debug text.
    let text = format!("{expression:?}");
    let first = text
        .split(|character: char| return !character.is_alphanumeric())
        .next()
        .unwrap_or_default();
    return first.to_string();
}
