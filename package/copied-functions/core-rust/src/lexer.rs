//! What:
//!     Cuts one line of source into two same-length character lists:
//!     code with comments removed,
//!     and a mask where strings and comments are spaces.
//! Why:
//!     Comments and blank lines must not count as code,
//!     while braces and keywords inside strings must not move function boundaries.
//!     The mask keeps one character per input character so both lists share positions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lexer.ts
//! ```

/// What:
///     The language whose comments and strings the lexer recognizes.
/// Why:
///     Rust has raw strings and lifetimes while TypeScript has template literals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Language } from './language.ts';
/// ```
use crate::language::Language;

/// What:
///     One source line after lexing,
///     as two lists of characters with the same length.
///     `Vec<char>` is a growable list of whole characters
///     (its sibling `String` holds UTF-8 bytes and cannot be indexed by character).
/// Why:
///     The scanner reads the mask to find braces and keywords,
///     and reads the code list at the same positions to count and hash code lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LexedLine = { readonly code: string[]; readonly masked: string[] };
/// ```
pub(crate) struct LexedLine {
    /// The line with comments replaced by spaces and string text kept.
    pub(crate) code: Vec<char>,
    /// The line with comments and string text replaced by spaces.
    pub(crate) masked: Vec<char>,
}

/// What:
///     Which literal the lexer is inside when the next line starts.
/// Why:
///     A Rust raw string or TypeScript template literal can cross a line end,
///     and a comment stays open until its closing marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StringKind =
///   | { kind: 'quoted'; quote: string; escaped: boolean }
///   | { kind: 'raw'; hashes: number }
///   | { kind: 'template'; escaped: boolean };
/// ```
#[derive(Clone, Copy)]
enum StringKind {
    /// A normal quoted string with a quote character and an escape flag.
    Quoted { quote: char, escaped: bool },
    /// A Rust raw string with the number of `#` markers its closing quote needs.
    Raw { hashes: usize },
    /// A TypeScript template literal with an escape flag.
    Template { escaped: bool },
}

/// What:
///     The lexer state carried from one line to the next.
/// Why:
///     A block comment or a multi-line string does not end at the line break.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LineLexerState = {
///   language: Language;
///   blockCommentDepth: number;
///   stringKind: StringKind | undefined;
/// };
/// ```
pub(crate) struct LineLexer {
    /// The language whose syntax is read.
    language: Language,
    /// How many Rust block comments are open (TypeScript keeps this at one or zero).
    block_comment_depth: usize,
    /// The string literal still open at the end of the previous line,
    /// if any.
    string_kind: Option<StringKind>,
}

/// What:
///     Builds a lexer for one language with no comment or string open.
/// Why:
///     Each call scans one file with its own carried state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newLineLexer(language: Language): LineLexer
/// ```
pub(crate) fn new_line_lexer(language: Language) -> LineLexer {
    return LineLexer {
        language,
        block_comment_depth: 0,
        string_kind: None,
    };
}

/// What:
///     Whether a character may continue an identifier in the given language.
/// Why:
///     A Rust raw-string prefix only starts at a token boundary,
///     and `fn` or `function` must end at one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isIdentifierContinue(character: string, language: Language): boolean
/// ```
fn is_identifier_continue(
    character: char,
    language: Language,
) -> bool {
    if character == '_' || character.is_alphanumeric() || !character.is_ascii() {
        return true;
    }
    if language == Language::TypeScript && character == '$' {
        return true;
    }
    return false;
}

/// What:
///     The length of a Rust raw-string prefix and opening quote at a position,
///     together with how many `#` characters close it.
///     `Option<(usize, usize)>` is either nothing or a pair of two counts,
///     like a TS tuple or `undefined`.
/// Why:
///     `r#"..."#` has a closing marker made from the same number of `#` characters,
///     and its opening looks like other text if read one character at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustRawStringPrefix(characters: string[], at: number): [number, number] | undefined
/// ```
fn rust_raw_string_prefix(
    characters: &[char],
    at: usize,
) -> Option<(usize, usize)> {
    let mut index = at;
    // What:     `?` returns None from this function when the character is missing.
    // Why:      The prefix reader stops cleanly at the end of a line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = characters[index]; if (first === undefined) return undefined;
    // ```
    let first = *characters.get(index)?;
    if first == 'r' {
        index += 1;
    } else if (first == 'b' || first == 'c') && characters.get(index + 1) == Some(&'r') {
        index += 2;
    } else {
        return None;
    }
    let mut hashes: usize = 0;
    while characters.get(index) == Some(&'#') {
        hashes += 1;
        index += 1;
    }
    if characters.get(index) != Some(&'"') {
        return None;
    }
    return Some((index + 1 - at, hashes));
}

/// What:
///     The number of characters of a Rust character literal at a position,
///     or nothing when the apostrophe starts a lifetime such as `'a`.
/// Why:
///     A brace inside `'{'` is a character,
///     not a block boundary,
///     while a lifetime apostrophe must not swallow the code up to a later quote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustCharLiteralLength(characters: string[], at: number): number | undefined
/// ```
fn rust_char_literal_length(
    characters: &[char],
    at: usize,
) -> Option<usize> {
    if characters.get(at) != Some(&'\'') {
        return None;
    }
    let first = at + 1;
    let first_character = *characters.get(first)?;
    if first_character == '\\' {
        let mut index = first + 1;
        let escaped = *characters.get(index)?;
        if escaped == 'u' && characters.get(index + 1) == Some(&'{') {
            index += 2;
            while index < characters.len() && characters[index] != '}' {
                index += 1;
            }
            if characters.get(index) != Some(&'}') {
                return None;
            }
            index += 1;
        } else if escaped == 'x' {
            index += 3;
        } else {
            index += 1;
        }
        if characters.get(index) != Some(&'\'') {
            return None;
        }
        return Some(index + 1 - at);
    }
    if first_character == '\'' || characters.get(first + 1) != Some(&'\'') {
        return None;
    }
    return Some(first + 2 - at);
}

/// What:
///     The characters at `at` and `at + 1`,
///     or `'\0'` where the line ended.
/// Why:
///     Two-character markers like `//` and `/*` need both characters without leaving the list bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const next = characters[at + 1] ?? '\0';
/// ```
fn character_at_or_nothing(
    characters: &[char],
    at: usize,
) -> char {
    return match characters.get(at) {
        Some(character) => *character,
        None => '\0',
    };
}

/// What:
///     Pushes one character into both lists,
///     using the code character for code and a space for the mask.
/// Why:
///     Every consumed source character keeps the two lists aligned by position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// code.push(character); masked.push(' ');
/// ```
fn push_masked(
    code: &mut Vec<char>,
    masked: &mut Vec<char>,
    code_character: char,
) {
    code.push(code_character);
    masked.push(' ');
}

/// What:
///     Renders one line of source into its code and masked lists,
///     advancing the lexer's carried state.
///     `&mut self` lends the lexer so it can update the carried state.
/// Why:
///     The scanner needs both views of every line in one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lexer.lexLine(line: string): { code: string[]; masked: string[] }
/// ```
pub(crate) fn lex_line(
    lexer: &mut LineLexer,
    line: &str,
) -> LexedLine {
    let characters: Vec<char> = line.chars().collect();
    let mut code: Vec<char> = Vec::with_capacity(characters.len());
    let mut masked: Vec<char> = Vec::with_capacity(characters.len());
    let mut at: usize = 0;
    while at < characters.len() {
        let character = characters[at];
        if lexer.block_comment_depth > 0 {
            let following = character_at_or_nothing(&characters, at + 1);
            if character == '*' && following == '/' {
                push_masked(&mut code, &mut masked, ' ');
                push_masked(&mut code, &mut masked, ' ');
                lexer.block_comment_depth -= 1;
                at += 2;
                continue;
            }
            if lexer.language == Language::Rust && character == '/' && following == '*' {
                lexer.block_comment_depth += 1;
                push_masked(&mut code, &mut masked, ' ');
                push_masked(&mut code, &mut masked, ' ');
                at += 2;
                continue;
            }
            push_masked(&mut code, &mut masked, ' ');
            at += 1;
            continue;
        }
        let string_kind = lexer.string_kind;
        if let Some(kind) = string_kind {
            if let StringKind::Raw {
                hashes,
            } = kind
            {
                if character == '"' {
                    let mut closing_length: usize = 1;
                    let mut matched: bool = true;
                    for _hash in 0..hashes {
                        if character_at_or_nothing(&characters, at + closing_length) != '#' {
                            matched = false;
                            break;
                        }
                        closing_length += 1;
                    }
                    if matched {
                        for _closing_char in 0..closing_length {
                            push_masked(&mut code, &mut masked, ' ');
                        }
                        lexer.string_kind = None;
                        at += closing_length;
                        continue;
                    }
                }
                push_masked(&mut code, &mut masked, character);
                at += 1;
                continue;
            }
            if let StringKind::Quoted {
                quote,
                escaped,
            } = kind
            {
                if escaped {
                    push_masked(&mut code, &mut masked, character);
                    lexer.string_kind = Some(StringKind::Quoted {
                        quote,
                        escaped: false,
                    });
                    at += 1;
                    continue;
                }
                if character == '\\' {
                    push_masked(&mut code, &mut masked, character);
                    lexer.string_kind = Some(StringKind::Quoted {
                        quote,
                        escaped: true,
                    });
                    at += 1;
                    continue;
                }
                if character == quote {
                    push_masked(&mut code, &mut masked, character);
                    lexer.string_kind = None;
                    at += 1;
                    continue;
                }
                push_masked(&mut code, &mut masked, character);
                at += 1;
                continue;
            }
            if let StringKind::Template {
                escaped,
            } = kind
            {
                if escaped {
                    push_masked(&mut code, &mut masked, character);
                    lexer.string_kind = Some(StringKind::Template {
                        escaped: false,
                    });
                    at += 1;
                    continue;
                }
                if character == '\\' {
                    push_masked(&mut code, &mut masked, character);
                    lexer.string_kind = Some(StringKind::Template {
                        escaped: true,
                    });
                    at += 1;
                    continue;
                }
                if character == '`' {
                    push_masked(&mut code, &mut masked, character);
                    lexer.string_kind = None;
                    at += 1;
                    continue;
                }
                push_masked(&mut code, &mut masked, character);
                at += 1;
                continue;
            }
        }
        let following = character_at_or_nothing(&characters, at + 1);
        if character == '/' && following == '/' {
            for _rest in at..characters.len() {
                push_masked(&mut code, &mut masked, ' ');
            }
            at = characters.len();
            continue;
        }
        if character == '/' && following == '*' {
            lexer.block_comment_depth = 1;
            push_masked(&mut code, &mut masked, ' ');
            push_masked(&mut code, &mut masked, ' ');
            at += 2;
            continue;
        }
        if lexer.language == Language::Rust {
            let previous_is_identifier =
                at > 0 && is_identifier_continue(characters[at - 1], Language::Rust);
            if !previous_is_identifier
                && let Some((prefix_length, hashes)) = rust_raw_string_prefix(&characters, at)
            {
                for _prefix_char in 0..prefix_length {
                    push_masked(&mut code, &mut masked, characters[at]);
                    at += 1;
                }
                lexer.string_kind = Some(StringKind::Raw {
                    hashes,
                });
                continue;
            }
            if character == '\''
                && let Some(literal_length) = rust_char_literal_length(&characters, at)
            {
                for offset in 0..literal_length {
                    push_masked(&mut code, &mut masked, characters[at + offset]);
                }
                at += literal_length;
                continue;
            }
        }
        if character == '"' {
            push_masked(&mut code, &mut masked, character);
            lexer.string_kind = Some(StringKind::Quoted {
                quote: '"',
                escaped: false,
            });
            at += 1;
            continue;
        }
        if lexer.language == Language::TypeScript && character == '\'' {
            push_masked(&mut code, &mut masked, character);
            lexer.string_kind = Some(StringKind::Quoted {
                quote: '\'',
                escaped: false,
            });
            at += 1;
            continue;
        }
        if lexer.language == Language::TypeScript && character == '`' {
            push_masked(&mut code, &mut masked, character);
            lexer.string_kind = Some(StringKind::Template {
                escaped: false,
            });
            at += 1;
            continue;
        }
        code.push(character);
        masked.push(character);
        at += 1;
    }
    if lexer.language == Language::TypeScript
        && let Some(StringKind::Quoted {
            ..
        }) = lexer.string_kind
    {
        lexer.string_kind = None;
    }
    return LexedLine {
        code,
        masked,
    };
}
