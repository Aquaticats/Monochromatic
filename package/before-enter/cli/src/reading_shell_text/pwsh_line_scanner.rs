//! What:
//! Reads a typed line of PowerShell 7 and finds the commands in it.
//! Why:
//! PowerShell has no tree-sitter grammar in this workspace,
//! and a rule that changes text it did not understand could run the wrong command.
//! Every shape this reader does not know makes the whole line unreadable,
//! and then the line runs as it was typed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function scanPwshLine(text: string): ScannedCommand[] | undefined;
//! ```

/// What:
/// The plain reads of bytes that the command reader uses.
/// Why:
/// Blanks,
/// words,
/// redirections and backticks are the same wherever they stand,
/// and they live in one file beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Scanner, ScannedCommand, MOST_DEPTH, afterBacktick, assignmentOperatorEnd, isBlank, isExpressionStart, isKeyword, isNewline, isWordEnd, readBareword, redirectionEnd, skipBracedVariable, skipSpace, skipToLineEnd } from './pwsh_line_syntax.ts';
/// ```
use crate::reading_shell_text::pwsh_line_syntax::{
    MOST_DEPTH,
    Scanner,
    after_backtick,
    after_keyword,
    assignment_operator_end,
    is_expression_start,
    is_keyword,
    is_newline,
    read_bareword,
    redirection_end,
    skip_assignment_target,
    skip_braced_variable,
    skip_quoted,
    skip_space,
};

/// What:
/// The question whether a line holds something no rule acts on.
/// Why:
/// Such a line runs as typed,
/// and nothing of it has to be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isLeftAsTyped } from './pwsh_quotes_and_shapes_left_as_typed.ts';
/// ```
use crate::reading_shell_text::pwsh_quotes_and_shapes_left_as_typed::is_left_as_typed;

/// What:
/// What one command of a PowerShell line is.
/// Why:
/// Callers name this type while its fields and the walk over bytes are beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { ScannedCommand } from './pwsh_line_syntax.ts';
/// ```
pub use crate::reading_shell_text::pwsh_line_syntax::ScannedCommand;

/// What:
/// Finds every command of a PowerShell line,
/// or `None` when the line could not be read with certainty.
/// Why:
/// A caller that gets `None` must leave the line exactly as typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function scanPwshLine(text: string): ScannedCommand[] | undefined
/// ```
pub fn scan_pwsh_line(text: &str) -> Option<Vec<ScannedCommand>> {
    if is_left_as_typed(text) {
        return None;
    }
    // What:
    // `Scanner { ... }` builds the walk with its three fields.
    // Why:
    // All three last for the whole line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scanner = new Scanner(text);
    // ```
    let mut scanner: Scanner = Scanner {
        bytes: text.as_bytes(),
        commands: Vec::new(),
        bad: false,
    };
    read_code(&mut scanner, 0, None, 0);
    return if scanner.bad {
        None
    } else {
        Some(scanner.commands)
    };
}

/// What:
/// Reads code until the end of the text or the closing byte.
/// Why:
/// Statements,
/// grouped expressions and script blocks all hold code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readCode(scanner: Scanner, place: number, stop: number | undefined, depth: number): number
/// ```
fn read_code(
    scanner: &mut Scanner<'_>,
    mut place: usize,
    stop: Option<u8>,
    depth: usize,
) -> usize {
    if depth > MOST_DEPTH {
        scanner.bad = true;
        return scanner.bytes.len();
    }
    loop {
        place = skip_space(scanner, place);
        if place >= scanner.bytes.len() {
            scanner.bad = scanner.bad || stop.is_some();
            return place;
        }
        let byte: u8 = scanner.bytes[place];
        if stop == Some(byte) {
            return place + 1;
        }
        if is_newline(byte) || byte == b';' {
            place += 1;
            continue;
        }
        if byte == b'|' {
            place += 1;
            if scanner.bytes.get(place) == Some(&b'|') {
                place += 1;
            }
            continue;
        }
        if byte == b'{' || byte == b'(' {
            let closing: u8 = if byte == b'{' { b'}' } else { b')' };
            place = read_code(scanner, place + 1, Some(closing), depth + 1);
            continue;
        }
        if byte == b')' || byte == b'}' || byte == b'[' {
            scanner.bad = true;
            place += 1;
            continue;
        }
        let next: usize = parse_statement(scanner, place, stop, depth);
        place = if next > place { next } else { place + 1 };
    }
}

/// What:
/// Reads one statement:
/// a keyword,
/// an assignment,
/// an expression or a command with its arguments.
/// Why:
/// Only a command has a place a rule may rewrite,
/// and the other shapes must be stepped over without inventing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseStatement(scanner: Scanner, place: number, stop: number | undefined, depth: number): number
/// ```
fn parse_statement(
    scanner: &mut Scanner<'_>,
    place: usize,
    stop: Option<u8>,
    depth: usize,
) -> usize {
    let statement_start: usize = place;
    let mut at: usize = place;
    let byte: u8 = scanner.bytes[at];
    if byte == b'&' && scanner.bytes.get(at + 1) != Some(&b'&') {
        at = skip_space(scanner, at + 1);
        if at >= scanner.bytes.len() {
            scanner.bad = true;
            return at;
        }
        let target: u8 = scanner.bytes[at];
        let dynamic: bool = matches!(target, b'\'' | b'"' | b'$' | b'(');
        if dynamic {
            at = skip_value_token(scanner, at, depth);
        }
        let start: usize = if dynamic { statement_start } else { at };
        return parse_command(scanner, statement_start, start, at, stop, depth, !dynamic);
    }
    if byte == b'.' && scanner.bytes.get(at + 1) == Some(&b' ') {
        at = skip_space(scanner, at + 1);
        if at >= scanner.bytes.len() {
            scanner.bad = true;
            return at;
        }
        return parse_command(scanner, statement_start, at, at, stop, depth, false);
    }
    if is_expression_start(scanner.bytes, at) {
        return parse_expression_statement(scanner, at, stop, depth);
    }
    let name_end: usize = read_bareword(scanner, at);
    if name_end == at {
        return at + 1;
    }
    let name: String = String::from_utf8_lossy(&scanner.bytes[at..name_end]).to_ascii_lowercase();
    if is_keyword(&name) {
        return after_keyword(scanner, &name, name_end);
    }
    return parse_command(scanner, statement_start, at, name_end, stop, depth, true);
}

/// What:
/// Reads an expression statement and any command an assignment puts beside it.
/// Why:
/// `$x = npm i` runs a command,
/// while `$x = 'npm i'` runs none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseExpressionStatement(scanner: Scanner, place: number, stop: number | undefined, depth: number): number
/// ```
fn parse_expression_statement(
    scanner: &mut Scanner<'_>,
    place: usize,
    stop: Option<u8>,
    depth: usize,
) -> usize {
    let mut at: usize = place;
    if scanner.bytes[at] == b'$' || scanner.bytes[at] == b'[' {
        let target_end: usize = skip_assignment_target(scanner, at, stop);
        let after_space: usize = skip_space(scanner, target_end);
        let operator_end: Option<usize> = assignment_operator_end(scanner.bytes, after_space);
        if let Some(end) = operator_end {
            let right: usize = skip_space(scanner, end);
            if right >= scanner.bytes.len() {
                return right;
            }
            if is_expression_start(scanner.bytes, right)
                || matches!(scanner.bytes[right], b'(' | b'@')
            {
                return scan_expression_fragment(scanner, right, stop, depth);
            }
            return parse_statement(scanner, right, stop, depth);
        }
        at = target_end;
    }
    return scan_expression_fragment(scanner, at, stop, depth);
}

/// What:
/// Reads the rest of an expression,
/// scanning the code inside parentheses and script blocks.
/// Why:
/// `"$(npm i)"` and `(npm i)` run commands,
/// while the words around them are data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanExpressionFragment(scanner: Scanner, place: number, stop: number | undefined, depth: number): number
/// ```
fn scan_expression_fragment(
    scanner: &mut Scanner<'_>,
    mut place: usize,
    stop: Option<u8>,
    depth: usize,
) -> usize {
    loop {
        place = skip_space(scanner, place);
        if place >= scanner.bytes.len() {
            return place;
        }
        let byte: u8 = scanner.bytes[place];
        if stop == Some(byte) || is_newline(byte) || byte == b';' || byte == b'|' || byte == b'&' {
            return place;
        }
        if byte == b'\'' || byte == b'"' {
            place = skip_quoted(scanner, place);
            continue;
        }
        let opens_expression: bool = byte == b'('
            || matches!(byte, b'$' | b'@') && scanner.bytes.get(place + 1) == Some(&b'(');
        if opens_expression || byte == b'{' {
            let inside: usize = if opens_expression && byte != b'(' {
                place + 2
            } else {
                place + 1
            };
            let closing: u8 = if byte == b'{' { b'}' } else { b')' };
            place = read_code(scanner, inside, Some(closing), depth + 1);
            continue;
        }
        if byte == b'`' {
            place = after_backtick(scanner, place);
            continue;
        }
        if byte == b'[' {
            scanner.bad = true;
            return place + 1;
        }
        place += 1;
    }
}

/// What:
/// Reads a command:
/// its name and arguments up to a redirection or separator.
/// Why:
/// The rule patterns see exactly this span,
/// so quotes and nested expressions must not split it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCommand(scanner: Scanner, statementStart: number, start: number, afterName: number, stop: number | undefined, depth: number, takesVariables: boolean): number
/// ```
fn parse_command(
    scanner: &mut Scanner<'_>,
    statement_start: usize,
    start: usize,
    after_name: usize,
    stop: Option<u8>,
    depth: usize,
    takes_variables: bool,
) -> usize {
    let may_take_variables: bool =
        takes_variables && !scanner.bytes[start..after_name].contains(&b'-');
    let mut place: usize = after_name;
    let mut end: usize = after_name;
    let mut redirect_seen: bool = false;
    loop {
        place = skip_space(scanner, place);
        if place >= scanner.bytes.len() {
            break;
        }
        let byte: u8 = scanner.bytes[place];
        if stop == Some(byte) || is_newline(byte) || matches!(byte, b';' | b'|') {
            break;
        }
        if byte == b'&' && scanner.bytes.get(place + 1) == Some(&b'&') {
            break;
        }
        if (matches!(byte, b'>' | b'<') || byte.is_ascii_digit() || byte == b'*')
            && let Some((after_redirect, needs_target)) = redirection_end(scanner.bytes, place)
        {
            end = if redirect_seen { end } else { place };
            redirect_seen = true;
            place = after_redirect;
            if needs_target {
                place = skip_space(scanner, place);
                if place >= scanner.bytes.len() {
                    scanner.bad = true;
                    break;
                }
                place = skip_value_token(scanner, place, depth);
            }
            continue;
        }
        let before_token: usize = place;
        place = skip_value_token(scanner, place, depth);
        if place <= before_token {
            scanner.bad = true;
            place = before_token + 1;
        }
        if !redirect_seen {
            end = place;
        }
    }
    if start < end {
        scanner.commands.push(ScannedCommand {
            start,
            end,
            raw_start: statement_start,
            raw_end: place,
            takes_variables: may_take_variables,
        });
    }
    return place;
}

/// What:
/// Steps over one argument or value token.
/// Why:
/// An argument may be quoted,
/// escaped,
/// or a nested expression with blanks in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipValueToken(scanner: Scanner, place: number, depth: number): number
/// ```
fn skip_value_token(
    scanner: &mut Scanner<'_>,
    place: usize,
    depth: usize,
) -> usize {
    let byte: u8 = scanner.bytes[place];
    if byte == b'\'' || byte == b'"' {
        return skip_quoted(scanner, place);
    }
    if byte == b'`' {
        return after_backtick(scanner, place);
    }
    if byte == b'$' && scanner.bytes.get(place + 1) == Some(&b'{') {
        return skip_braced_variable(scanner, place + 2);
    }
    if byte == b'('
        || byte == b'{'
        || matches!(byte, b'$' | b'@') && scanner.bytes.get(place + 1) == Some(&b'(')
    {
        let opens_expression: bool = byte != b'{';
        let inside: usize = if opens_expression && byte != b'(' {
            place + 2
        } else {
            place + 1
        };
        let closing: u8 = if byte == b'{' { b'}' } else { b')' };
        return read_code(scanner, inside, Some(closing), depth + 1);
    }
    if byte == b'[' {
        scanner.bad = true;
        return place + 1;
    }
    let end: usize = read_bareword(scanner, place);
    if end <= place {
        scanner.bad = true;
        return place + 1;
    }
    return end;
}
