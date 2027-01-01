//! What:
//! The small reads of a PowerShell line that no other read depends on:
//! blanks,
//! words,
//! backticks,
//! redirections and the words that start a statement of their own.
//! Why:
//! Every such rule stands in one place,
//! so the reader that finds commands can use them without knowing bytes itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ScannedCommand = { start: number; end: number; rawStart: number; rawEnd: number; takesVariables: boolean };
//! export class Scanner { bytes: Uint8Array; commands: ScannedCommand[]; bad: boolean; }
//! ```

/// What:
/// One command of a PowerShell line and where its text starts and ends.
/// Why:
/// Rules match the command text and rewrite bytes in the whole line,
/// and the scanner works before the rule types exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScannedCommand = { start: number; end: number; rawStart: number; rawEnd: number; takesVariables: boolean };
/// ```
pub struct ScannedCommand {
    /// Where the command name starts.
    pub start: usize,
    /// Where the last argument ends.
    pub end: usize,
    /// Where the statement starts,
    /// including a call operator in front.
    pub raw_start: usize,
    /// Where the statement ends,
    /// including its redirections.
    pub raw_end: usize,
    /// Whether an `env` word may be written in front of this command.
    pub takes_variables: bool,
}

/// What:
/// How deep brackets and blocks may nest before the reader gives up.
/// Why:
/// A walk over input must have a bound,
/// and a deeper line than this runs as typed instead of risking the stack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_DEPTH = 64;
/// ```
pub(crate) const MOST_DEPTH: usize = 64;

/// What:
/// The walk over one line's bytes.
/// Why:
/// The commands found,
/// the current place and the doubt about the line live together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Scanner {
///   bytes: Uint8Array; commands: ScannedCommand[]; bad: boolean;
/// }
/// ```
pub(crate) struct Scanner<'a> {
    /// The typed line as bytes to compare single characters.
    pub(crate) bytes: &'a [u8],
    /// The commands found in source order.
    pub(crate) commands: Vec<ScannedCommand>,
    /// Whether some part could not be read with certainty.
    pub(crate) bad: bool,
}

/// What:
/// Whether a byte is a blank inside a line.
/// Why:
/// Spaces and tabs separate tokens but not statements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBlank(byte: number): boolean
/// ```
pub(crate) fn is_blank(byte: u8) -> bool {
    return byte == b' ' || byte == b'\t';
}

/// What:
/// Whether a byte ends a line.
/// Why:
/// A line end separates statements in PowerShell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNewline(byte: number): boolean
/// ```
pub(crate) fn is_newline(byte: u8) -> bool {
    return byte == b'\n' || byte == b'\r';
}

/// What:
/// Whether this byte ends a bare word beside the blanks.
/// Why:
/// PowerShell builds statements and expressions from these signs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWordEnd(byte: number): boolean
/// ```
pub(crate) fn is_word_end(byte: u8) -> bool {
    return matches!(
        byte,
        b';' | b'|'
            | b'&'
            | b'('
            | b')'
            | b'{'
            | b'}'
            | b'['
            | b']'
            | b','
            | b'\''
            | b'"'
            | b'<'
            | b'>'
    );
}

/// What:
/// Gives the place of the first line end or the end of the text.
/// Why:
/// A `#` comment ends its statement at the line end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipToLineEnd(scanner: Scanner, place: number): number
/// ```
pub(crate) fn skip_to_line_end(
    scanner: &Scanner<'_>,
    mut place: usize,
) -> usize {
    while place < scanner.bytes.len() && !is_newline(scanner.bytes[place]) {
        place += 1;
    }
    return place;
}

/// What:
/// Gives the place behind the character a backtick escapes.
/// Why:
/// A backtick protects any character,
/// and one before a line end joins the two lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterBacktick(scanner: Scanner, place: number): number
/// ```
pub(crate) fn after_backtick(
    scanner: &mut Scanner<'_>,
    place: usize,
) -> usize {
    let next: usize = place + 1;
    if next >= scanner.bytes.len() {
        scanner.bad = true;
        return scanner.bytes.len();
    }
    if scanner.bytes[next] == b'\r' && scanner.bytes.get(next + 1) == Some(&b'\n') {
        return next + 2;
    }
    return next + 1;
}

/// What:
/// Steps over trivia:
/// blanks,
/// `# ...` comments and a line end joined by a backtick.
/// Why:
/// Between two words these never change what the line means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipSpace(scanner: Scanner, place: number): number
/// ```
pub(crate) fn skip_space(
    scanner: &mut Scanner<'_>,
    mut place: usize,
) -> usize {
    loop {
        if place >= scanner.bytes.len() {
            return place;
        }
        let byte: u8 = scanner.bytes[place];
        if is_blank(byte) {
            place += 1;
            continue;
        }
        if byte == b'`' {
            let next: usize = place + 1;
            if scanner.bytes.get(next) == Some(&b'\n') {
                place = next + 1;
                continue;
            }
            if scanner.bytes.get(next) == Some(&b'\r')
                && scanner.bytes.get(next + 1) == Some(&b'\n')
            {
                place = next + 2;
                continue;
            }
            return place;
        }
        if byte == b'#' {
            place = skip_to_line_end(scanner, place);
            continue;
        }
        return place;
    }
}

/// What:
/// Steps over one bare word,
/// with its backtick escapes.
/// Why:
/// Most arguments are plain words,
/// and a backtick keeps the next character in the word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBareword(scanner: Scanner, place: number): number
/// ```
pub(crate) fn read_bareword(
    scanner: &mut Scanner<'_>,
    place: usize,
) -> usize {
    let mut at: usize = place;
    while at < scanner.bytes.len() {
        let byte: u8 = scanner.bytes[at];
        if is_blank(byte) || is_newline(byte) || is_word_end(byte) {
            break;
        }
        if byte == b'`' {
            at = after_backtick(scanner, at);
            continue;
        }
        at += 1;
    }
    return at;
}

/// What:
/// Steps over a `${name}` variable.
/// Why:
/// The braces hold a variable name and no code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipBracedVariable(scanner: Scanner, place: number): number
/// ```
pub(crate) fn skip_braced_variable(
    scanner: &mut Scanner<'_>,
    mut place: usize,
) -> usize {
    while place < scanner.bytes.len() {
        if scanner.bytes[place] == b'}' {
            return place + 1;
        }
        place += 1;
    }
    scanner.bad = true;
    return place;
}

/// What:
/// Gives the place behind an assignment operator,
/// when one starts here.
/// Why:
/// `=` sets a value,
/// while `==` and `-eq` compare two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assignmentOperatorEnd(bytes: Uint8Array, place: number): number | undefined
/// ```
pub(crate) fn assignment_operator_end(
    bytes: &[u8],
    place: usize,
) -> Option<usize> {
    if place >= bytes.len() {
        return None;
    }
    let byte: u8 = bytes[place];
    if byte == b'=' {
        if bytes.get(place + 1) == Some(&b'=') {
            return None;
        }
        return Some(place + 1);
    }
    if matches!(byte, b'+' | b'-' | b'*' | b'/' | b'%') && bytes.get(place + 1) == Some(&b'=') {
        return Some(place + 2);
    }
    if byte == b'?' && bytes.get(place + 1) == Some(&b'?') && bytes.get(place + 2) == Some(&b'=') {
        return Some(place + 3);
    }
    return None;
}

/// What:
/// Recognizes a redirection at this place and gives its end and whether a target word follows.
/// Why:
/// `2> err` is no argument of the command,
/// while `2>&1` needs no word behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function redirectionEnd(bytes: Uint8Array, place: number): [number, boolean] | undefined
/// ```
pub(crate) fn redirection_end(
    bytes: &[u8],
    place: usize,
) -> Option<(usize, bool)> {
    let mut at: usize = place;
    if bytes[at].is_ascii_digit() || bytes[at] == b'*' {
        at += 1;
        while at < bytes.len() && bytes[at].is_ascii_digit() {
            at += 1;
        }
    } else if bytes[at] != b'<' && bytes[at] != b'>' {
        return None;
    }
    if at >= bytes.len() {
        return None;
    }
    let operator: u8 = bytes[at];
    if operator != b'<' && operator != b'>' {
        return None;
    }
    at += 1;
    while at < bytes.len() && bytes[at] == b'>' {
        at += 1;
    }
    if operator == b'>' && bytes.get(at) == Some(&b'&') {
        at += 1;
        while at < bytes.len() && (bytes[at].is_ascii_digit() || bytes[at] == b'-') {
            at += 1;
        }
        return Some((at, false));
    }
    return Some((at, true));
}

/// What:
/// Whether this word is a PowerShell keyword with syntax of its own.
/// Why:
/// A keyword before a block must not be taken for a program to start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isKeyword(word: string): boolean
/// ```
pub(crate) fn is_keyword(word: &str) -> bool {
    return matches!(
        word,
        "if" | "elseif"
            | "else"
            | "while"
            | "for"
            | "foreach"
            | "switch"
            | "try"
            | "catch"
            | "finally"
            | "do"
            | "until"
            | "trap"
            | "function"
            | "filter"
            | "param"
            | "begin"
            | "process"
            | "end"
            | "dynamicparam"
            | "return"
            | "throw"
            | "exit"
            | "break"
            | "continue"
            | "using"
            | "class"
            | "enum"
    );
}

/// What:
/// Whether a statement starts with a value instead of a command name.
/// Why:
/// Quoted text,
/// variables,
/// brackets and numbers are expressions,
/// and only an assignment inside may hold a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExpressionStart(bytes: Uint8Array, place: number): boolean
/// ```
pub(crate) fn is_expression_start(
    bytes: &[u8],
    place: usize,
) -> bool {
    let byte: u8 = bytes[place];
    if byte == b'\'' || byte == b'"' || byte == b'$' || byte == b'[' || byte == b'@' {
        return true;
    }
    return byte.is_ascii_digit() || byte == b'-' || byte == b'+';
}

/// What:
/// Steps over a quoted text.
/// Why:
/// Quotes keep their blanks inside one word,
/// and a double-quoted subexpression could run code,
/// so a line with one is left as typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipQuoted(scanner: Scanner, place: number): number
/// ```
pub(crate) fn skip_quoted(
    scanner: &mut Scanner<'_>,
    place: usize,
) -> usize {
    let quote: u8 = scanner.bytes[place];
    let mut at: usize = place + 1;
    while at < scanner.bytes.len() {
        let byte: u8 = scanner.bytes[at];
        if byte == quote {
            if (quote == b'\'' || quote == b'"') && scanner.bytes.get(at + 1) == Some(&quote) {
                at += 2;
                continue;
            }
            return at + 1;
        }
        if byte == b'`' {
            at = after_backtick(scanner, at);
            continue;
        }
        if quote == b'"' && byte == b'$' && scanner.bytes.get(at + 1) == Some(&b'(') {
            scanner.bad = true;
            return scanner.bytes.len();
        }
        at += 1;
    }
    scanner.bad = true;
    return scanner.bytes.len();
}

/// What:
/// Steps over what stands left of an assignment sign.
/// Why:
/// `$env:FOO` and `$x` are names,
/// not commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipAssignmentTarget(scanner: Scanner, place: number, stop: number | undefined): number
/// ```
pub(crate) fn skip_assignment_target(
    scanner: &mut Scanner<'_>,
    place: usize,
    stop: Option<u8>,
) -> usize {
    let mut at: usize = place;
    while at < scanner.bytes.len() {
        let byte: u8 = scanner.bytes[at];
        if stop == Some(byte)
            || is_blank(byte)
            || is_newline(byte)
            || matches!(byte, b';' | b'|' | b'&' | b')' | b'}')
        {
            break;
        }
        if byte == b'=' && scanner.bytes.get(at + 1) != Some(&b'=') {
            break;
        }
        at += 1;
    }
    return at;
}

/// What:
/// Steps over a keyword and the shape that follows it.
/// Why:
/// Keywords such as `if` and `function` start no program,
/// and their names must not become commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterKeyword(scanner: Scanner, name: string, end: number): number
/// ```
pub(crate) fn after_keyword(
    scanner: &mut Scanner<'_>,
    name: &str,
    end: usize,
) -> usize {
    if matches!(name, "class" | "enum" | "using" | "break" | "continue") {
        scanner.bad = scanner.bad || matches!(name, "class" | "enum");
        return skip_to_line_end(scanner, end);
    }
    if matches!(name, "function" | "filter") {
        let at: usize = skip_space(scanner, end);
        return read_bareword(scanner, at);
    }
    return end;
}
