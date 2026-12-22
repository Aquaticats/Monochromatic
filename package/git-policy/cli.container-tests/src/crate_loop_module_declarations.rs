//! What:
//!  The reader of the `mod` declarations one Rust source file writes:
//!  each name,
//!  its `#[path = "..."]` attribute and whether a `cfg` attribute makes it
//!  test-only.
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

// The code point of a number sign, which opens an attribute.
const NUMBER_SIGN: u32 = 35;
// The code point of an opening square bracket.
const OPENING_BRACKET: u32 = 91;
// The code point of a closing square bracket.
const CLOSING_BRACKET: u32 = 93;
// The code point of an opening parenthesis.
const OPENING_PARENTHESIS: u32 = 40;
// The code point of a closing parenthesis.
const CLOSING_PARENTHESIS: u32 = 41;
// The code point of a comma.
const COMMA: u32 = 44;
// The code point of a double quote.
const DOUBLE_QUOTE: u32 = 34;
// The code point of a space.
const SPACE: u32 = 32;
// The code point of a reverse solidus.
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
    // The module's name.
    pub name: String,
    // Whether a test-only cfg attribute gates the module.
    pub test_only: bool,
    // The file a `#[path = "..."]` attribute names, when one is written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_attribute: Option<String>,
}

// Trim a predicate before asking whether it is a test gate.
fn trimmed_text(text: &str) -> &str {
    return text.trim();
}

// Cut a cfg predicate list at commas outside parentheses.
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

// The attributes a line starts with and the rest after them.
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

// Turn one declaration and its attributes into the record the tree places.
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
