//! What:
//!  The reader of the `mod` declarations one Rust source file writes:
//!  each name,
//!  its `#[path = "..."]` attribute and whether a `cfg` attribute makes it test-only.
//! Why:
//!  The compiler decides a file's module from the declarations that reach it,
//!  so the module tree follows declarations rather than file names.
//!  Only an exact `test` or `all(...)` listing `test` is read as a test gate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-module-declarations.ts
//! ```

/// Import the character readers.
use crate::crate_loop_source_characters::{
    char_at,
    characters_of,
    is_name_code,
};

/// What:
///  `NUMBER_SIGN` is the code point of `#` (35).
/// Why:
///  `leading_attributes` starts reading an attribute at this character and stops before the rest of the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '#'.charCodeAt(0);
/// ```
const NUMBER_SIGN: u32 = 35;
/// What:
///  `OPENING_BRACKET` is the code point of `[` (91).
/// Why:
///  `leading_attributes` reads the attribute's text between the brackets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '['.charCodeAt(0);
/// ```
const OPENING_BRACKET: u32 = 91;
/// What:
///  `CLOSING_BRACKET` is the code point of `]` (93).
/// Why:
///  `leading_attributes` ends an attribute at this character and looks for more attributes after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ']'.charCodeAt(0);
/// ```
const CLOSING_BRACKET: u32 = 93;
/// What:
///  `OPENING_PARENTHESIS` is the code point of `(` (40).
/// Why:
///  `split_top_level` counts it to skip commas nested in a `cfg(...)` predicate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '('.charCodeAt(0);
/// ```
const OPENING_PARENTHESIS: u32 = 40;
/// What:
///  `CLOSING_PARENTHESIS` is the code point of `)` (41).
/// Why:
///  `split_top_level` stops its nesting count at it,
///  so an `all(/*,*/)` list splits only at its own commas.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ')'.charCodeAt(0);
/// ```
const CLOSING_PARENTHESIS: u32 = 41;
/// What:
///  `COMMA` is the code point of `,` (44).
/// Why:
///  `split_top_level` cuts the predicate list at each comma that is outside parentheses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ','.charCodeAt(0);
/// ```
const COMMA: u32 = 44;
/// What:
///  `DOUBLE_QUOTE` is the code point of `"` (34).
/// Why:
///  `read_one` reads the quoted text of a `#[path = "..."]` attribute between these quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '"'.charCodeAt(0);
/// ```
const DOUBLE_QUOTE: u32 = 34;
/// What:
///  `SPACE` is the code point of the space character (32).
/// Why:
///  `read_one` accepts the spaces an attribute may write around its `=` and its value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ' '.charCodeAt(0);
/// ```
const SPACE: u32 = 32;
/// What:
///  `REVERSE_SOLIDUS` is the code point of the backslash `\` (92).
/// Why:
///  `read_one` unescapes a `\\` in a path attribute's text,
///  as Rust's string literal does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '\\'.charCodeAt(0);
/// ```
const REVERSE_SOLIDUS: u32 = 92;

/// One `mod` declaration of a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Declaration = { name: string; pathAttribute?: string; testOnly: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Declaration {
    /// The module's declared name,
    /// which is the name the file answers to in a use path.
    pub name: String,
    /// Whether a `cfg(...)` attribute gates the module on `test`,
    /// so only a test build compiles the module it names.
    pub test_only: bool,
    /// The file a `#[path = "..."]` attribute names,
    /// absent when the declaration writes none and the compiler's lookup applies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_attribute: Option<String>,
}

/// What:
///  trim leading and trailing white space from one predicate text.
/// Why:
///  `is_test_gate` compares the trimmed text against `test` and `all(`,
///  so spacing around it must be gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim();
/// ```
fn trimmed_text(text: &str) -> &str {
    return text.trim();
}

/// What:
///  cut a `cfg` predicate list at each comma that stands outside parentheses,
///  and answer the trimmed pieces in order.
/// Why:
///  `is_test_gate` asks each condition of `all(...)` in turn,
///  and a nested `any(a, b)` must not be cut at its own commas.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(',').map((s) => s.trim()); // at top level only
/// ```
fn split_top_level(text: &str) -> Vec<String> {
    let chars: Vec<char> = characters_of(text);
    let mut pieces: Vec<String> = Vec::new();
    let mut start: usize = 0;
    let mut depth: usize = 0;
    for index in 0..chars.len() {
        let code: u32 = char_at(&chars, index);
        if code == OPENING_PARENTHESIS {
            depth += 1;
        } else if code == CLOSING_PARENTHESIS {
            depth = depth.saturating_sub(1);
        } else if (code == COMMA) && (depth == 0) {
            let piece: String = chars[start..index].iter().collect();
            pieces.push(piece.trim().to_string());
            start = index + 1;
        }
    }
    let tail: String = chars[start..].iter().collect();
    pieces.push(tail.trim().to_string());
    return pieces;
}

/// Whether a `cfg` predicate compiles only when testing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isTestGate({ predicate });
/// ```
pub fn is_test_gate(predicate: &str) -> bool {
    let trimmed: &str = trimmed_text(predicate);
    if trimmed == "test" {
        return true;
    }
    if !(trimmed.starts_with("all(") && trimmed.ends_with(')')) {
        return false;
    }
    let inner: &str = &trimmed["all(".len()..trimmed.len() - 1];
    for condition in split_top_level(inner) {
        if is_test_gate(&condition) {
            return true;
        }
    }
    return false;
}

/// What:
///  split one declaration line into the `#[...]` attributes it starts with
///  and the rest of the line after them.
/// Why:
///  `declarations_of` reads the `#[path]` and `#[cfg]` attributes from this split,
///  and a quoted bracket or backslash inside an attribute does not end it.
/// An unclosed attribute ends the line:
///  it is kept whole and the rest is empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const match = line.match(/^((?:#\[(?:[^"\\]|"(?:\\.|[^"])*")*\]\s*)*)(.*)$/);
/// ```
fn leading_attributes(line: &str) -> (Vec<String>, String) {
    let chars: Vec<char> = characters_of(line);
    let mut attributes: Vec<String> = Vec::new();
    let mut cursor: usize = 0;
    while (char_at(&chars, cursor) == NUMBER_SIGN)
        && (char_at(&chars, cursor + 1) == OPENING_BRACKET)
    {
        let mut depth: i32 = 1;
        let mut inside: usize = cursor + 2;
        let mut quoted: bool = false;
        while (inside < chars.len()) && (depth > 0) {
            let code: u32 = char_at(&chars, inside);
            if quoted {
                if (code == REVERSE_SOLIDUS) && ((inside + 1) < chars.len()) {
                    inside += 1;
                } else if code == DOUBLE_QUOTE {
                    quoted = false;
                }
            } else if code == DOUBLE_QUOTE {
                quoted = true;
            } else if code == OPENING_BRACKET {
                depth += 1;
            } else if code == CLOSING_BRACKET {
                depth -= 1;
            }
            inside += 1;
        }
        if depth > 0 {
            attributes.push(line.trim_end().to_string());
            return (attributes, String::new());
        }
        let attribute: String = chars[cursor..inside].iter().collect();
        attributes.push(attribute);
        cursor = inside;
        while char_at(&chars, cursor) == SPACE {
            cursor += 1;
        }
    }
    let rest: String = chars[cursor..].iter().collect();
    return (attributes, rest);
}

/// The name a module declaration line declares,
/// and nothing when not one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moduleNameOf({ declaration });
/// ```
pub fn module_name_of(declaration: &str) -> Option<String> {
    let rest: &str = if declaration.starts_with("pub(") {
        let close: usize = match declaration.find(')') {
            Some(index) => index + 1,
            None => 0,
        };
        declaration[close..].trim_start()
    } else if declaration.starts_with("pub ") {
        &declaration["pub ".len()..]
    } else {
        declaration
    };
    if !rest.starts_with("mod ") {
        return None;
    }
    let after: &str = rest["mod ".len()..].trim();
    if !after.ends_with(';') {
        return None;
    }
    let name: &str = after[..after.len() - 1].trim();
    if name.is_empty() {
        return None;
    }
    let chars: Vec<char> = characters_of(name);
    for character in chars {
        if !is_name_code(character as u32) {
            return None;
        }
    }
    return Some(name.to_string());
}

/// What:
///  build one declaration record from a module's name and the attribute texts above it:
///  `#[path = "..."]` sets the path attribute and a `#[cfg(...)]` test gate sets `test_only`.
/// Why:
///  the module tree follows the file a `#[path]` names
///  and marks a module only tests compile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name, testOnly: attributes.some((a) => a.startsWith('#[cfg(') && isTestGate(inner(a))), pathAttribute: ... };
/// ```
fn read_one(name: String, attributes: &[String]) -> Declaration {
    let mut path_attribute: Option<String> = None;
    let mut test_only: bool = false;
    for attribute in attributes {
        if attribute.starts_with("#[path = \"") && attribute.ends_with("\"]") {
            let start: usize = "#[path = \"".len();
            let end: usize = attribute.len() - "\"]".len();
            path_attribute = Some(attribute[start..end].to_string());
            continue;
        }
        if attribute.starts_with("#[cfg(")
            && attribute.ends_with(")]")
        {
            let inner: &str = &attribute["#[cfg(".len()..attribute.len() - ")]".len()];
            if is_test_gate(inner) {
                test_only = true;
            }
        }
    }
    return Declaration {
        name,
        test_only,
        path_attribute,
    };
}

/// Read the file-module declarations of one source text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declarationsOf({ text });
/// ```
pub fn declarations_of(text: &str) -> Vec<Declaration> {
    let mut found: Vec<Declaration> = Vec::new();
    let mut above: Vec<String> = Vec::new();
    for line in text.split('\n') {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        let (attributes, rest): (Vec<String>, String) = if trimmed.starts_with("#[") {
            leading_attributes(trimmed)
        } else {
            (Vec::new(), trimmed.to_string())
        };
        above.extend(attributes);
        let declaration: &str = rest.trim();
        if declaration.is_empty() {
            continue;
        }
        let named: Option<String> = module_name_of(declaration);
        if named.is_none() || (line != trimmed) {
            above.clear();
            continue;
        }
        let name: String = named.unwrap_or_default();
        found.push(read_one(name, &above));
        above.clear();
    }
    return found;
}
