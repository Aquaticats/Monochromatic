//! A named group must be a valid binding in a JavaScript module as well as a Rust regex name.
//! In particular,
//! dots and brackets belong to the lookup syntax.

/// The pattern whose group names are checked,
/// and the pattern of a name itself.
use regex::Regex;
/// Builds the pattern of a name at its first use.
use std::sync::LazyLock;

/// ECMA-262 IdentifierStart and IdentifierPart,
/// applied to decoded names.
/// Rust's regex parser already restricts the set of names we receive.
/// <https://tc39.es/ecma262/multipage/ecmascript-language-lexical-grammar.html#sec-names-and-keywords>
static IDENTIFIER: LazyLock<Regex> = LazyLock::new(|| {
    return Regex::new(r"\A[$_\p{ID_Start}][$_\p{ID_Continue}\u200C\u200D]*\z")
        .expect("fixed JavaScript identifier pattern");
});

/// Module bindings exclude reserved words and the strict-mode names eval and arguments.
/// Keep contextual names such as async,
/// of and get available.
fn reserved(name: &str) -> bool {
    return matches!(
        name,
        "arguments"
            | "await"
            | "break"
            | "case"
            | "catch"
            | "class"
            | "const"
            | "continue"
            | "debugger"
            | "default"
            | "delete"
            | "do"
            | "else"
            | "enum"
            | "eval"
            | "export"
            | "extends"
            | "false"
            | "finally"
            | "for"
            | "function"
            | "if"
            | "implements"
            | "import"
            | "in"
            | "instanceof"
            | "interface"
            | "let"
            | "new"
            | "null"
            | "package"
            | "private"
            | "protected"
            | "public"
            | "return"
            | "static"
            | "super"
            | "switch"
            | "this"
            | "throw"
            | "true"
            | "try"
            | "typeof"
            | "var"
            | "void"
            | "while"
            | "with"
            | "yield"
    );
}

/// Avoid compiling the Unicode tables on each press of Enter for ASCII-only rules.
pub(super) fn is_identifier(name: &str) -> bool {
    if !name.is_ascii() {
        return IDENTIFIER.is_match(name);
    }
    let mut bytes = name.bytes();
    return bytes
        .next()
        .is_some_and(|b| return b.is_ascii_alphabetic() || matches!(b, b'_' | b'$'))
        && bytes.all(|b| return b.is_ascii_alphanumeric() || matches!(b, b'_' | b'$'))
        && !reserved(name);
}

/// Check every declaration,
/// even in a condition or an unused branch of a pattern.
pub fn validate_capture_names(regex: &Regex) -> Result<(), String> {
    for name in regex.capture_names().flatten() {
        if !is_identifier(name) {
            return Err(format!(
                "capture name {name:?} must be a JavaScript identifier usable as a variable in a module. Rename the group and its references, for example to word or item_2."
            ));
        }
    }
    return Ok(());
}
