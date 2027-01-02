//! What:
//!     Finds the function declarations of one Rust or TypeScript file,
//!     counts each body's code lines and hashes those lines.
//! Why:
//!     A later index stores these checksums so a commit can say when a body stands twice in the repository.
//!     The scan is a line heuristic rather than a parser:
//!     formatted source puts a declaration at the start of its indentation,
//!     the last same-indentation line ending in `{` before its closing brace opens the body,
//!     and the first same-indentation line starting in `}` and not ending in `{` closes it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scan.ts
//! ```

/// What:
///     The record type of a found function.
/// Why:
///     The scanner fills one for each function that is long enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Function as FunctionRecord } from './function-found.ts';
/// ```
use crate::function_found::Function;
/// What:
///     The two languages the scanner recognizes.
/// Why:
///     The carried lexer state is built for the caller's language.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Language } from './language.ts';
/// ```
use crate::language::Language;
/// What:
///     The line lexer and its output for one line.
/// Why:
///     Every source line is lexed once before its braces and declaration text are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lexLine, newLineLexer } from './lexer.ts';
/// ```
use crate::lexer::{
    LineLexer,
    lex_line,
    new_line_lexer,
};
/// What:
///     The cross-build stable hasher used for every body checksum.
/// Why:
///     Rust's standard `DefaultHasher` is not promised to keep its algorithm across releases or machines.
///     `StableSipHasher128` is the compiler's own stable hasher,
///     used here without a key,
///     and hashes the same bytes identically on every machine and in every build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use rustc_stable_hash::StableSipHasher128;
/// What:
///     The standard hashing trait that provides `write` and `finish` on the hasher.
/// Why:
///     Those methods are trait methods rather than inherent methods,
///     so the trait must be in scope to call them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: hash.update(bytes) and hash.digest()
/// ```
use std::hash::Hasher;

/// What:
///     One function declaration waiting for its body and closing line.
///     `StableSipHasher128` is the stable hasher type (its sibling is the standard library's unstable hasher).
/// Why:
///     The body may open several same-indentation `{` lines after the declaration,
///     as a TypeScript object parameter does,
///     so the scanner keeps the state of the declaration it is reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingFunction = {
///   name: string;
///   firstLine: number;
///   startIndent: number;
///   bodyOpen: boolean;
///   codeLines: number;
///   hasher: Hasher;
/// };
/// ```
struct PendingFunction {
    /// The function's name as written in the source.
    name: String,
    /// The one-based line of the declaration.
    first_line: usize,
    /// How many leading whitespace characters the declaration line has.
    start_indent: usize,
    /// Whether a same-indentation line ending in `{` has already opened the body.
    body_open: bool,
    /// How many code lines have been seen since the currently chosen opener.
    code_lines: usize,
    /// The hasher collecting the currently chosen body's trimmed code lines.
    hasher: StableSipHasher128,
}

/// What:
///     Builds a pending declaration with no body open yet.
/// Why:
///     A signature without a brace on its first line waits for the same-indentation opener.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newPendingFunction(name: string, firstLine: number, startIndent: number): PendingFunction
/// ```
fn new_pending_function(
    name: String,
    first_line: usize,
    start_indent: usize,
) -> PendingFunction {
    return PendingFunction {
        name,
        first_line,
        start_indent,
        body_open: false,
        code_lines: 0,
        hasher: StableSipHasher128::new(),
    };
}

/// What:
///     Resets a pending declaration so the current line,
///     which ends in `{`,
///     becomes its body opener.
///     `&mut PendingFunction` borrows the record so the caller keeps ownership.
/// Why:
///     A TypeScript object parameter has same-indentation lines ending in `{` before the real body opener,
///     and the lines between the earlier and later opener must not count as body lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openBodyOnLine(pending: PendingFunction): void {
///   pending.bodyOpen = true;
///   pending.codeLines = 0;
///   pending.hasher = createHash('sha256');
/// }
/// ```
fn open_body_on_line(pending: &mut PendingFunction) {
    pending.body_open = true;
    pending.code_lines = 0;
    pending.hasher = StableSipHasher128::new();
}

/// What:
///     The masked line as a trimmed text,
///     where strings and comments have been replaced by spaces.
///     `String` owns the slice built for one line,
///     because it is temporary and only read here.
/// Why:
///     Looking for a leading `}` or a trailing `{` needs the line without whitespace or masked wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maskedTrimmedText(masked: string[]): string { return masked.join('').trim(); }
/// ```
fn masked_trimmed_text(masked: &[char]) -> String {
    let text: String = masked.iter().collect();
    return text.trim().to_string();
}

/// What:
///     Whether a masked line holds any non-whitespace code,
///     so a comment-only or blank line is skipped by the scanner.
///     `&[char]` borrows the characters of one line (its sibling `Vec<char>` owns them).
/// Why:
///     Blank lines and comment lines must not close a function or count as its code lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasCode(masked: string[]): boolean { return masked.some((c) => c.trim() !== ''); }
/// ```
fn has_code(masked: &[char]) -> bool {
    for character in masked {
        if !character.is_whitespace() {
            return true;
        }
    }
    return false;
}

/// What:
///     The number of leading whitespace characters of a line.
/// Why:
///     The scanner compares indentation to tell signature continuations,
///     body lines and the closing brace apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indentationOf(line: string): number { return line.match(/^\s*/)[0].length; }
/// ```
fn indentation_of(line: &str) -> usize {
    let mut count: usize = 0;
    for character in line.chars() {
        if !character.is_whitespace() {
            break;
        }
        count += 1;
    }
    return count;
}

/// What:
///     Reads a keyword at the start of text when the next character cannot continue an identifier.
/// Why:
///     `functionality` must not be read as the keyword `function`,
///     while `pub(crate)` and `function*` may follow the keyword directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stripKeyword(text: string, keyword: string): string | undefined
/// ```
fn strip_keyword<'a>(
    text: &'a str,
    keyword: &str,
) -> Option<&'a str> {
    if !text.starts_with(keyword) {
        return None;
    }
    let rest = &text[keyword.len()..];
    let following = rest.chars().next();
    let is_boundary = match following {
        None => true,
        Some(character) => {
            !(character == '_'
                || character.is_alphanumeric()
                || character == '$'
                || !character.is_ascii())
        }
    };
    if !is_boundary {
        return None;
    }
    return Some(rest.trim_start());
}

/// What:
///     Reads a Rust or TypeScript identifier from the start of text,
///     returning it only when at least one identifier character stands there.
///     `Option<String>` is either no name or an owned name (its sibling `&str` would borrow the line).
/// Why:
///     A function declaration without a name,
///     such as an anonymous default export,
///     is not reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readIdentifier(text: string, language: Language): string | undefined
/// ```
fn read_identifier(
    text: &str,
    language: Language,
) -> Option<String> {
    let mut name = String::new();
    let mut at: usize = 0;
    if language == Language::Rust && text.starts_with("r#") {
        name.push_str("r#");
        at = 2;
    }
    let mut started = false;
    for character in text[at..].chars() {
        let allowed_first = character == '_'
            || character.is_alphabetic()
            || (language == Language::TypeScript && character == '$')
            || !character.is_ascii();
        let allowed_later = character == '_'
            || character.is_alphanumeric()
            || (language == Language::TypeScript && character == '$')
            || !character.is_ascii();
        if !started {
            if !allowed_first {
                break;
            }
            started = true;
            name.push(character);
            continue;
        }
        if !allowed_later {
            break;
        }
        name.push(character);
    }
    if !started {
        return None;
    }
    return Some(name);
}

/// What:
///     The name of a Rust function declaration on this masked line,
///     if the line starts one.
///     `pub(crate)`,
///     `async`,
///     `unsafe`,
///     `const`,
///     `extern` and `default` are skipped before `fn`.
/// Why:
///     Only a line whose text begins a function declaration may open a new function,
///     so a call or a comment that mentions `fn` is not mistaken for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustFunctionName(maskedTrimmed: string): string | undefined
/// ```
fn rust_function_name(masked_trimmed: &str) -> Option<String> {
    let mut rest = masked_trimmed;
    loop {
        if let Some(after_visibility) = strip_keyword(rest, "pub") {
            rest = after_visibility;
            if rest.starts_with('(') {
                let mut depth: usize = 0;
                let mut closed: bool = false;
                for (index, character) in rest.char_indices() {
                    if character == '(' {
                        depth += 1;
                    }
                    if character == ')' {
                        depth -= 1;
                        if depth == 0 {
                            rest = rest[index + 1..].trim_start();
                            closed = true;
                            break;
                        }
                    }
                }
                if !closed {
                    return None;
                }
            }
            continue;
        }
        let mut matched: bool = false;
        for keyword in ["async", "unsafe", "const", "extern", "default"] {
            if let Some(after_keyword) = strip_keyword(rest, keyword) {
                rest = after_keyword;
                matched = true;
                break;
            }
        }
        if !matched {
            break;
        }
    }
    // What:     `?` returns None from this function when `fn` is not the next keyword.
    // Why:      A line that is not a Rust function declaration must report no name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterFn = stripKeyword(rest, 'fn'); if (afterFn === undefined) return undefined;
    // ```
    let after_fn = strip_keyword(rest, "fn")?;
    return read_identifier(after_fn, Language::Rust);
}

/// What:
///     The name of a TypeScript function declaration on this masked line,
///     if the line starts one.
///     `export`,
///     `default`,
///     `declare` and `async` are skipped before `function`,
///     and a `*` after `function` marks a generator.
/// Why:
///     Only a declaration line may open a function,
///     and a generator function is written `function* name`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function typescriptFunctionName(maskedTrimmed: string): string | undefined
/// ```
fn typescript_function_name(masked_trimmed: &str) -> Option<String> {
    let mut rest = masked_trimmed;
    loop {
        let mut matched: bool = false;
        for keyword in ["export", "default", "declare", "async"] {
            if let Some(after_keyword) = strip_keyword(rest, keyword) {
                rest = after_keyword;
                matched = true;
                break;
            }
        }
        if !matched {
            break;
        }
    }
    // What:     `?` returns None from this function when `function` is not the next keyword.
    // Why:      A line that is not a TypeScript function declaration must report no name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let afterFunction = stripKeyword(rest, 'function'); if (afterFunction === undefined) return undefined;
    // ```
    let mut after_function = strip_keyword(rest, "function")?;
    if after_function.starts_with('*') {
        after_function = after_function[1..].trim_start();
    }
    return read_identifier(after_function, Language::TypeScript);
}

/// What:
///     The function name this line starts for the given language,
///     or nothing.
/// Why:
///     One scanner serves both languages by choosing the matching declaration reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function functionNameOnLine(maskedTrimmed: string, language: Language): string | undefined
/// ```
fn function_name_on_line(
    masked_trimmed: &str,
    language: Language,
) -> Option<String> {
    if language == Language::Rust {
        return rust_function_name(masked_trimmed);
    }
    return typescript_function_name(masked_trimmed);
}

/// What:
///     Finishes one pending function and adds its record when its body is long enough.
///     `&mut Vec<Function>` borrows the answer list so a found record can be pushed in place.
/// Why:
///     Both the caller's threshold and the body checksum are checked at the one closing line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishFunction(pending: PendingFunction, fewestCodeLines: number, found: FunctionRecord[]): void
/// ```
fn finish_function(
    pending: PendingFunction,
    fewest_code_lines: usize,
    found: &mut Vec<Function>,
) {
    if !pending.body_open || pending.code_lines < fewest_code_lines {
        return;
    }
    found.push(Function {
        name: pending.name,
        first_line: pending.first_line,
        code_lines: pending.code_lines,
        body_checksum: Hasher::finish(&pending.hasher),
    });
}

/// What:
///     Reads the functions of one file's bytes.
///     `&[u8]` borrows the file's raw bytes (its sibling `Vec<u8>` owns them),
///     and `fewest_code_lines` is the smallest body the caller wants reported.
/// Why:
///     The caller hands in bytes and the language and gets one pass of records;
///     bytes that are not valid UTF-8,
///     or text the scanner cannot read cleanly,
///     give an empty answer rather than an error or a panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function functionsIn(bytes: Uint8Array, language: Language, fewestCodeLines: number): FunctionRecord[]
/// ```
pub fn functions_in(
    source: &[u8],
    language: Language,
    fewest_code_lines: usize,
) -> Vec<Function> {
    let text = match std::str::from_utf8(source) {
        Ok(value) => value,
        Err(_error) => return Vec::new(),
    };
    let without_bom = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lexer: LineLexer = new_line_lexer(language);
    let mut pending: Option<PendingFunction> = None;
    let mut found: Vec<Function> = Vec::new();
    for (line_index, raw_line) in without_bom.split('\n').enumerate() {
        let line: &str = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let line_number: usize = line_index + 1;
        let lexed = lex_line(&mut lexer, line);
        let masked_trimmed = masked_trimmed_text(lexed.masked.as_slice());
        let line_has_code = has_code(lexed.code.as_slice());
        let code_text: String = lexed.code.iter().collect();
        let indent = indentation_of(line);
        let declared_name = if line_has_code && !masked_trimmed.is_empty() {
            function_name_on_line(masked_trimmed.as_str(), language)
        } else {
            None
        };
        let starts_function = declared_name.is_some();
        let restarts_function = match &pending {
            Some(current) => indent <= current.start_indent && starts_function,
            None => false,
        };
        if restarts_function {
            pending = None;
        }
        if pending.is_none() && starts_function {
            if masked_trimmed.ends_with(';') {
                continue;
            }
            if masked_trimmed.ends_with('}') && masked_trimmed.contains('{') {
                continue;
            }
            let name = match declared_name {
                Some(value) => value,
                None => continue,
            };
            let mut created = new_pending_function(name, line_number, indent);
            if masked_trimmed.ends_with('{') {
                open_body_on_line(&mut created);
            }
            pending = Some(created);
            continue;
        }
        let mut current = match pending.take() {
            Some(value) => value,
            None => continue,
        };
        if !line_has_code {
            pending = Some(current);
            continue;
        }
        if indent == current.start_indent && !masked_trimmed.is_empty() {
            if masked_trimmed.ends_with('{') {
                open_body_on_line(&mut current);
                pending = Some(current);
                continue;
            }
            if masked_trimmed.starts_with('}') && !masked_trimmed.ends_with('{') {
                finish_function(current, fewest_code_lines, &mut found);
                continue;
            }
            if masked_trimmed.ends_with(';') && !current.body_open {
                continue;
            }
            pending = Some(current);
            continue;
        }
        if indent > current.start_indent {
            if current.body_open {
                let trimmed = code_text.trim();
                current.code_lines += 1;
                current.hasher.write(trimmed.as_bytes());
                current.hasher.write(b"\n");
            }
            pending = Some(current);
            continue;
        }
        if indent < current.start_indent {
            continue;
        }
        pending = Some(current);
    }
    return found;
}
