//! What:
//!  The file-module declarations of one Rust source file,
//!  read from its tokens.
//! Why:
//!  The crate scan follows `mod name;` declarations to files and keeps inline module names,
//!  `#[path]` attributes and conditional `cfg_attr` paths beside the module name.
//!  Captured from `package/mutation-test/cli-cargo-mutants/src/rust-module-declarations.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { moduleDeclarations, type ModuleDeclaration } from './rust-module-declarations.ts';
//! ```

/// Import token kinds and punctuation checks for declaration scanning.
use crate::rust_module_tokens::{
    RustToken,
    TokenKind,
    is_punct,
};
/// Import JSON serialization so fixture tests compare declaration shapes directly.
use serde::Serialize;

/// Distance from the `path` word of an attribute to the string after its equals sign.
const PATH_VALUE_OFFSET: usize = 3;

/// A `mod name;` declaration that names a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ModuleDeclaration = { name: string; path?: string; conditionalPaths?: string[]; inline?: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleDeclaration {
    /// The module's name.
    pub name: String,
    /// The `#[path = "..."]` attribute in front of the declaration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Paths of `#[cfg_attr(condition, path = "...")]` attributes in front of the declaration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conditional_paths: Option<Vec<String>>,
    /// Inline modules around the declaration,
    /// outermost first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline: Option<Vec<String>>,
}

/// Find the index of the bracket that closes the one at a position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closingBracket(tokens: RustToken[], open: number): number {
///   for (let depth = 0, index = open; index < tokens.length; index += 1) {
///     if (isPunct(tokens, index, '[')) depth += 1;
///     else if (isPunct(tokens, index, ']')) { depth -= 1; if (depth === 0) return index; }
///   }
///   return tokens.length;
/// }
/// ```
fn closing_bracket(
    tokens: &[RustToken],
    open: usize,
) -> usize {
    // Open brackets seen so far.
    let mut depth: usize = 0;
    // Current token position.
    let mut index: usize = open;
    while index < tokens.len() {
        if is_punct(tokens, index, "[") {
            depth += 1;
        } else if is_punct(tokens, index, "]") {
            depth -= 1;
            if depth == 0 {
                return index;
            }
        }
        index += 1;
    }
    return tokens.len();
}

/// Find the paths a `cfg_attr` attribute gives to the module it precedes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function conditionalPathsIn(tokens: RustToken[], open: number, close: number): string[] {
///   if (tokens[open + 1]?.text !== 'cfg_attr') return [];
///   return tokens.slice(open + 1, close).flatMap((token, index, inside) => {
///     const value = inside[(index + 3) - 1];
///     return token.kind === 'ident' && token.text === 'path' && isPunct(inside, index + 1, '=') && value?.kind === 'string' ? [value.text] : [];
///   });
/// }
/// ```
fn conditional_paths_in(
    tokens: &[RustToken],
    open: usize,
    close: usize,
) -> Vec<String> {
    // Token after the opening bracket, which must be the attribute name.
    let attribute_name: Option<&RustToken> = tokens.get(open + 1);
    match attribute_name {
        Some(token) if token.text == "cfg_attr" => {}
        _ => return Vec::new(),
    }
    // Attribute tokens after the attribute name, clamped to the closing bracket.
    let inside: &[RustToken] = &tokens[open + 1..close.min(tokens.len())];
    // Paths found in order.
    let mut paths: Vec<String> = Vec::new();
    for (index, token) in inside.iter().enumerate() {
        if token.kind != TokenKind::Ident || token.text != "path" {
            continue;
        }
        if !is_punct(inside, index + 1, "=") {
            continue;
        }
        // String token that follows `path =`.
        let value: Option<&RustToken> = inside.get(index + PATH_VALUE_OFFSET - 1);
        if let Some(found) = value
            && found.kind == TokenKind::String
        {
            paths.push(found.text.clone());
        }
    }
    return paths;
}

/// List the `mod name;` declarations of a file with attributes and enclosing inline modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleDeclarations(tokens: RustToken[]): ModuleDeclaration[] { ... }
/// ```
pub fn module_declarations(tokens: &[RustToken]) -> Vec<ModuleDeclaration> {
    // Declarations found so far.
    let mut declarations: Vec<ModuleDeclaration> = Vec::new();
    // Direct path attribute seen since the last item boundary.
    let mut pending_path: Option<String> = None;
    // Conditional path attributes seen since the last item boundary.
    let mut pending_conditional: Vec<String> = Vec::new();
    // One entry per open brace: inline module name, or empty text for another block.
    let mut blocks: Vec<String> = Vec::new();
    // Inline module name whose opening brace comes next.
    let mut opening: Option<String> = None;
    // Current token position.
    let mut index: usize = 0;
    while index < tokens.len() {
        // Token at the current position.
        let token: &RustToken = &tokens[index];
        // Index of an attribute's opening bracket when one starts here.
        let open: usize = index
            + if is_punct(tokens, index + 1, "!") {
                2
            } else {
                1
            };
        if is_punct(tokens, index, "#") && is_punct(tokens, open, "[") {
            // Index of the attribute's closing bracket.
            let close: usize = closing_bracket(tokens, open);
            if tokens.get(open + 1).map(|found| return found.text.as_str()) == Some("path")
                && is_punct(tokens, open + 2, "=")
                && tokens
                    .get(open + PATH_VALUE_OFFSET)
                    .map(|found| return found.kind)
                    == Some(TokenKind::String)
            {
                // The string after `path =` becomes the pending direct path.
                let path_text: String = match tokens.get(open + PATH_VALUE_OFFSET) {
                    Some(found) => found.text.clone(),
                    None => String::new(),
                };
                pending_path = Some(path_text);
            }
            pending_conditional.extend(conditional_paths_in(tokens, open, close));
            index = close + 1;
        } else if token.kind == TokenKind::Ident
            && token.text == "mod"
            && tokens.get(index + 1).map(|found| return found.kind) == Some(TokenKind::Ident)
        {
            // The module's name.
            let name: String = match tokens.get(index + 1) {
                Some(found) => found.text.clone(),
                None => String::new(),
            };
            if is_punct(tokens, index + 2, ";") {
                // Inline module names around this declaration, when any exist.
                let inline: Option<Vec<String>> =
                    if blocks.iter().any(|entry| return !entry.is_empty()) {
                        Some(
                            blocks
                                .iter()
                                .filter(|entry| return !entry.is_empty())
                                .cloned()
                                .collect(),
                        )
                    } else {
                        None
                    };
                declarations.push(ModuleDeclaration {
                    name,
                    path: pending_path.clone(),
                    conditional_paths: if pending_conditional.is_empty() {
                        None
                    } else {
                        Some(pending_conditional.clone())
                    },
                    inline,
                });
            } else if is_punct(tokens, index + 2, "{") {
                opening = Some(name);
            }
            pending_path = None;
            pending_conditional.clear();
            index += 2;
        } else {
            if is_punct(tokens, index, "{") {
                // Block name taken by the opening brace, or empty for any other block.
                blocks.push(opening.take().unwrap_or_default());
            } else if is_punct(tokens, index, "}") {
                blocks.pop();
            }
            if is_punct(tokens, index, ";")
                || is_punct(tokens, index, "{")
                || is_punct(tokens, index, "}")
            {
                pending_path = None;
                pending_conditional.clear();
            }
            index += 1;
        }
    }
    return declarations;
}

/// Captured module declaration fixture cases.
#[cfg(test)]
#[path = "rust_module_declaration_cases_tests.rs"]
mod tests;
