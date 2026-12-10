//! What:
//!  The scan that reads one source file of this crate for a child start or a child wait
//!  that names no bound of its own.
//! Why:
//!  The owner's rule for every wait is "nothing should ever wait forever or indefinitely",
//!  and it holds a control as much as the program it proves:
//!  a control file that ran `git --version` with no bound gave no verdict until a review's own deadline ended it,
//!  and a hung control file held a Pi run for six hours
//!  (issue 6436).
//!  The scans beside this one read the release files,
//!  which are the files no `cfg(test)` gates,
//!  so a control's own start is outside their scope;
//!  this one reads the files the build compiles for tests only.
//!  It answers only which line and which call;
//!  the guard beside it says what the repair is and which sites the tree still holds.
//! Gotcha:
//!  The scan is textual and reads the argument list a wait is given:
//!  the wait's own,
//!  and the one of the call that takes the wait as an argument.
//!  A bound a macro expands to,
//!  a bound a glob import hides behind another name,
//!  and a bound held in a name no `let` above the wait declares are not seen,
//!  so each of those reads as an unbounded wait here.
//!  A `Duration` a line away from the call is no bound for it:
//!  one written beside a wait that never receives it does not excuse the wait.
//!  A `.spawn()` is not a site at all:
//!  the wait it leads to is reported where it is written,
//!  and a child no helper owns is `test_children_owned_tests.rs`'s subject.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function unboundedStarts(text: string): Site[]   // throws when the file cannot be read
//! ```

use super::blocking_code_off_the_runtime_tests::read_the_code_of;

/// The calls that hold a control on a child process until the child ends:
/// the wait for its output,
/// the wait for its status,
/// the wait for its ending,
/// and the wait for its ending beside its two pipes.
/// Why `.spawn()` is absent:
///  a start is not a wait;
/// the wait a start leads to is reported on the line that makes it,
///  and a child that no helper owns is refused by `test_children_owned_tests.rs`.
/// Why the guard reads this list:
///  the ledger beside the guard names each site by the call it makes,
///  and it is this list's own spelling,
///  so one spelling is what both read.
pub(super) const WAIT_CALLS: &[&str] = &[".output(", ".status(", ".wait(", ".wait_with_output("];

/// The helpers of this crate that end their own wait with a bound,
/// named as the call that reaches one.
/// A wait written on a line with one of them holds no unbounded wait,
/// because the bound is the helper's and this scan cannot see inside it.
/// Why the ownership helpers are absent:
///  `spawn_owned` and `own_group` hand the child's *ending* to the test thread's fixtures and bound no wait,
///  so the wait a control makes on such a child is a site like any other.
const BOUNDED_HELPERS: &[&str] = &[
    // A query of real Git, given a `Duration` by its caller.
    "real_git_within(",
    // A command whose wait carries a ceiling, given a `Duration` by its caller.
    "output_of_within_bound(",
    // A child waited for within a ceiling.
    "wait_within(",
    // Work run on a thread under a deadline.
    "finished_within(",
    "finished_within_at(",
    // A wait that ends when the run stops moving or the test runner ends the test.
    "wait_until(",
    "wait_until_for(",
    // A pipe asked whether it has ended by a moment.
    "has_ended_within(",
    // A control of this test binary started, waited for and killed at a deadline.
    "finished(",
    "passed(",
];

/// The words a bound is written with,
/// so a wait whose argument list states one of them is bounded here.
/// Why these words and not every name:
///  a bound this crate writes is a `Duration` or a constant named for it,
///  and a longer list would excuse a wait by coincidence.
/// Gotcha:
///  the word alone is what is read,
/// so a `Duration` this argument list passes for another purpose excuses that wait.
const BOUND_WORDS: &[&str] = &[
    "Duration", "BOUND", "CEILING", "DEADLINE", "PATIENCE", "TIMEOUT",
];

/// The characters that open a bracket:
/// an argument list,
/// an array,
/// or a block.
const OPENING_BRACKETS: &str = "([{";

/// The characters that close a bracket.
/// Why a list beside `OPENING_BRACKETS`:
///  a bracket is followed to its own pair of characters,
///  and Rust writes no other pair.
const CLOSING_BRACKETS: &str = ")]}";

/// What:
///  `struct Code { ... }` is one source file's masked lines read as one text:
///  every character the scan reads,
///  with one newline between two lines,
///  and the offset each line begins at.
///  `Vec<char>` is an owned growable list of characters (siblings:
///  `String`,
///  the same text as UTF-8;
///  `Vec<u8>`,
///  the bytes themselves).
/// Why:
///  A bound is read where the wait is given it,
///  and an argument list begins on the line its call is on and may end on another,
///  so the scan has to follow the brackets across a line break.
///  `Vec<char>` and not `String` because an offset into it counts characters rather than bytes,
///  and these offsets are turned back into the columns a line is written at.
/// Gotcha:
///  `read_the_code_of` has already blanked every comment and every character inside a literal,
///  so a bracket in this text is code,
///  and a `(` inside a text a control writes is no bracket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Code = { characters: string[]; lineStarts: number[] }
/// ```
struct Code {
    /// Every character of the file's masked lines,
    /// with a newline where a line ended.
    characters: Vec<char>,
    /// Where each line begins,
    /// as an offset into `characters`.
    line_starts: Vec<usize>,
}

/// What:
///  `struct Site { ... }` is one unbounded child wait of a source file:
///  the line it is written on,
///  the call that makes it,
///  and the function it stands in.
///  `&'static str` is a borrowed text that lives as long as the program (siblings:
///  `String`,
///  an owned buffer;
///  `&str`,
///  a borrow of some other text).
/// Why:
///  A finding names a line a person can open and the call to look for there,
///  and the call is one of a fixed list of spellings,
///  so it is borrowed from that list rather than copied.
///  The function is what an excuse names the site by,
///  because a line number moves with every line an edit writes above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Site = { line: number; call: string; item: string };
/// ```
#[derive(Debug, Clone)]
pub(super) struct Site {
    /// The one-based number of the line the wait is written on.
    pub(super) line: usize,
    /// The call that makes the wait,
    /// as one of `WAIT_CALLS` spells it.
    pub(super) call: &'static str,
    /// The function the wait stands in,
    /// by the name its `fn` declaration gives it,
    /// and empty where no declaration encloses it.
    pub(super) item: String,
}

/// The words a `fn` declaration writes before its own keyword,
/// as one word each:
/// the bare `pub`,
/// the `const` and `async` qualifiers,
/// and `unsafe` or `extern` before the `fn`.
/// Why a list at all:
///  a declaration is read by finding the word `fn`,
/// and a line that opens with one of these words is no declaration when no `fn` follows it.
///  A visibility that carries a bracket of its own,
///  `pub(crate)` or `pub(in path)`,
/// is read by the reader itself rather than by this list.
const DECLARATION_WORDS: &[&str] = &["pub", "const", "async", "unsafe", "extern"];

/// What:
///  `pub(super) fn item_a_line_declares(line: &str) -> Option<String>` is the name of the function a line declares,
///  or nothing where the line declares none.
///  The line is the text `read_the_code_of` masks,
///  whose comments and whose literals' bytes are spaces.
///  `Option<String>` is "a name or nothing" (sibling:
///  `Result<String, String>`,
///  which would have to say what is wrong with a line that is simply no declaration).
/// Why:
///  A site names the function it stands in,
///  so a doc line written above the wait leaves its excuse standing,
///  while a wait that moved into another function is a finding.
///  `String` and not `&str` because the name is kept beside the site,
///  past the line it was read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function itemALineDeclares(line: string): string | undefined
/// ```
pub(super) fn item_a_line_declares(line: &str) -> Option<String> {
    // What: `split_whitespace` cuts the line at every run of spaces, and it skips the indentation before the first word.
    // Why:  a method's declaration is indented, and a declaration's name is the word after `fn`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = line.trimStart().split(/\s+/);
    // ```
    let mut words: std::str::SplitWhitespace<'_> = line.split_whitespace();
    // What: `inside_a_visibility` says whether the words being read are the path of a `pub(in ...)` visibility.
    // Why:  that path may hold a space or a `::`, so its words are none of the declaration's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let insideAVisibility = false;
    // ```
    let mut inside_a_visibility: bool = false;
    // What: `?` hands the caller nothing when the line holds no word at all.
    // Why:  a line that opens with no word declares no function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = words.next(); if (first === undefined) return undefined;
    // ```
    let mut current: &str = words.next()?;
    loop {
        if inside_a_visibility {
            // What: `ends_with(')')` is the word that closes the visibility's bracket.
            // Why:  the declaration's own words start after it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (current.endsWith(')')) { insideAVisibility = false; }
            // ```
            if current.ends_with(')') {
                inside_a_visibility = false;
            }
            current = words.next()?;
            continue;
        }
        // What: a word that opens a `pub(` bracket starts a visibility, and `ends_with(')')` says whether the bracket
        //       closes in that same word.
        // Why:  `pub(crate)` closes at once, where `pub(in crate::a)` spans three words, and neither is the `fn`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (current.startsWith('pub(')) { insideAVisibility = !current.endsWith(')'); current = words.next(); continue; }
        // ```
        if current.starts_with("pub(") {
            inside_a_visibility = !current.ends_with(')');
            current = words.next()?;
            continue;
        }
        // What: `any` answers whether the word is one of `DECLARATION_WORDS`.
        // Why:  a qualifier before `fn` is stepped over, and the `fn` after it is what is read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (DECLARATION_WORDS.includes(current)) { current = words.next(); continue; }
        // ```
        if DECLARATION_WORDS.iter().any(|allowed| {
            return *allowed == current;
        }) {
            current = words.next()?;
            continue;
        }
        break;
    }
    if current != "fn" {
        return None;
    }
    // What: `?` hands the caller nothing when the `fn` keyword ends the line with no name after it.
    // Why:  nothing is declared by a line that names no function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const declared = words.next(); if (declared === undefined) return undefined;
    // ```
    let declared: &str = words.next()?;
    // What: `find` answers the first character that is neither a letter or digit nor `_`, and `unwrap_or` reads the
    //       whole word's length when every character belongs to a name.
    // Why:  `executable(` and `git_with<T>(` carry the parameter list or the type parameters, which are no part of the
    //       name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cut = declared.search(/[^A-Za-z0-9_]/); const end = cut === -1 ? declared.length : cut;
    // ```
    let cut: usize = declared
        .find(|character: char| {
            return !(character.is_alphanumeric() || character == '_');
        })
        .unwrap_or(declared.len());
    if cut == 0 {
        return None;
    }
    // What: `String::from` copies the name into an owned buffer, and `&declared[..cut]` borrows the part before the cut.
    // Why:  the name outlives the line's own text, so the copy is the site's to keep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return declared.slice(0, cut);
    // ```
    return Some(String::from(&declared[..cut]));
}

/// What:
///  `fn code_of(lines: &[String]) -> Code` reads the masked lines as one text,
///  with one newline where a line ended.
///  `&[String]` is a borrowed list of owned texts (siblings:
///  `Vec<String>`,
///  the list this borrows from;
///  `&[&str]`,
///  a list of borrows).
/// Why:
///  The bracket a bound is read by begins on the line its call is on and may end on another,
///  and this is the one place the line breaks are put back between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function codeOf(lines: string[]): Code {
///   const characters: string[] = [];
///   const lineStarts: number[] = [];
///   for (const [index, line] of lines.entries()) {
///     if (index > 0) characters.push('\n');
///     lineStarts.push(characters.length);
///     characters.push(...line.split(''));
///   }
///   return { characters, lineStarts };
/// }
/// ```
fn code_of(lines: &[String]) -> Code {
    // What: the file's characters, which the loop below fills one line at a time.
    // Why:  a bracket is followed across the lines it is written on, which needs one text rather than a list of lines.
    let mut characters: Vec<char> = Vec::new();
    // What: where each line begins, as an offset into `characters`.
    // Why:  an offset in the text is turned back into the line a person opens.
    let mut line_starts: Vec<usize> = Vec::with_capacity(lines.len());
    for (index, line) in lines.iter().enumerate() {
        // What: the newline a line ended with is put back, so no word of two lines runs together.
        // Why:  a needle the scan reads must not match across a line break.
        if index > 0 {
            characters.push('\n');
        }
        line_starts.push(characters.len());
        characters.extend(line.chars());
    }
    // What: `Code { characters, line_starts }` builds the one text the scan follows brackets in.
    // Why:  the caller reads it, and nothing else of the loop's is kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { characters, lineStarts };
    // ```
    return Code {
        characters,
        line_starts,
    };
}

/// What:
///  `fn line_holding(code: &Code, offset: usize) -> usize` is the zero-based number of the line an offset stands in.
/// Why:
///  A bracket's offset is turned into the line a person opens,
///  and a bound is read on the lines a wait's argument list is written on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineHolding(code: Code, offset: number): number {
///   let low = 0; let high = code.lineStarts.length - 1;
///   while (low < high) { const middle = Math.floor((low + high + 1) / 2); if (code.lineStarts[middle] <= offset) low = middle; else high = middle - 1; }
///   return low;
/// }
/// ```
fn line_holding(
    code: &Code,
    offset: usize,
) -> usize {
    // What: the two ends of the lines still possible for the offset.
    // Why:  the search halves them until one line is left.
    let mut low: usize = 0;
    let mut high: usize = code.line_starts.len().saturating_sub(1);
    while low < high {
        let middle: usize = (low + high + 1) / 2;
        if code.line_starts[middle] <= offset {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    return low;
}

/// What:
///  `fn matching_close(code: &Code, opened: usize) -> Option<usize>` is the offset of the bracket that closes the one
///  at `opened`,
///  or nothing when that bracket is never closed.
///  `Option<usize>` is "an offset or nothing" (sibling:
///  `usize`,
///  which would have to name some offset for a bracket that closes nowhere).
/// Why:
///  A bound is read to the end of the argument list the wait is given,
///  and no further:
///  a `Duration` after that bracket belongs to another call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchingClose(code: Code, opened: number): number | undefined {
///   let depth = 0;
///   for (let cursor = opened; cursor < code.characters.length; cursor += 1) {
///     if ('([{'.includes(code.characters[cursor])) depth += 1;
///     else if (')]}'.includes(code.characters[cursor])) { depth -= 1; if (depth === 0) return cursor; }
///   }
///   return undefined;
/// }
/// ```
fn matching_close(
    code: &Code,
    opened: usize,
) -> Option<usize> {
    let mut depth: usize = 0;
    for (cursor, character) in code.characters.iter().enumerate().skip(opened) {
        if OPENING_BRACKETS.contains(*character) {
            depth += 1;
            continue;
        }
        if CLOSING_BRACKETS.contains(*character) {
            // What: `saturating_sub` stops the depth at zero, which is a closing bracket no opening one asked for.
            // Why:  a text whose brackets do not pair is read as the file it is, and the scan then reads nothing across it.
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(cursor);
            }
        }
    }
    return None;
}

/// What:
///  `fn opener_around(code: &Code, at: usize) -> Option<usize>` is the offset of the bracket the wait at `at` stands
///  inside,
///  when the code before it opened one and has not closed it yet.
/// Why:
///  A wait written as an argument of another call is given that call's bound,
///  and its own argument list is inside that one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openerAround(code: Code, at: number): number | undefined {
///   let depth = 0;
///   for (let cursor = at; cursor > 0; cursor -= 1) {
///     const character = code.characters[cursor - 1];
///     if (')]}'.includes(character)) depth += 1;
///     else if ('([{'.includes(character)) { if (depth === 0) return cursor - 1; depth -= 1; }
///   }
///   return undefined;
/// }
/// ```
fn opener_around(
    code: &Code,
    at: usize,
) -> Option<usize> {
    let mut depth: usize = 0;
    let mut cursor: usize = at;
    while cursor > 0 {
        cursor -= 1;
        let character: char = code.characters[cursor];
        if CLOSING_BRACKETS.contains(character) {
            depth += 1;
            continue;
        }
        if !OPENING_BRACKETS.contains(character) {
            continue;
        }
        if depth == 0 {
            return Some(cursor);
        }
        depth = depth.saturating_sub(1);
    }
    return None;
}

/// What:
///  `fn lines_the_bound_is_written_on(code: &Code, at: usize, call: &str) -> (usize, usize)` is the first and the last
///  line a bound for the wait at `at` is written on:
///  the line the wait is on,
///  the lines the wait's own argument list is written on,
///  and the lines of the argument list of the call that takes the wait as an argument.
///  `(usize, usize)` is a pair of line numbers (sibling:
///  `std::ops::RangeInclusive<usize>`,
///  which the caller would read by a method rather than by its two ends).
/// Why:
///  A bound this crate writes is passed to the wait or to the call around it,
///  and the scan reads it there and nowhere else,
///  so a `Duration` a line away from the call is no bound for that wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesTheBoundIsWrittenOn(code: Code, at: number, call: string): [number, number] {
///   let first = lineHolding(code, at); let last = first;
///   const own = at + call.length - 1;   // the `(` the call ends with
///   if (code.characters[own] === '(') { first = Math.min(first, lineHolding(code, own)); const closed = matchingClose(code, own); if (closed !== undefined) last = Math.max(last, lineHolding(code, closed)); }
///   const opener = openerAround(code, at);
///   if (opener !== undefined && code.characters[opener] !== '{') { first = Math.min(first, lineHolding(code, opener)); const closed = matchingClose(code, opener); if (closed !== undefined) last = Math.max(last, lineHolding(code, closed)); }
///   return [first, last];
/// }
/// ```
fn lines_the_bound_is_written_on(
    code: &Code,
    at: usize,
    call: &str,
) -> (usize, usize) {
    // What: the two ends of the lines a bound may be written on, both starting where the wait is.
    // Why:  the wait's own line is read whatever the brackets around it say.
    let mut first: usize = line_holding(code, at);
    let mut last: usize = first;
    // What: the offset of the `(` that opens the wait's own argument list; every call of `WAIT_CALLS` ends with it.
    // Why:  the bound is passed to this call, so its argument list is where the scan reads it first.
    let opened: usize = at + call.len() - 1;
    if code.characters.get(opened) == Some(&'(') {
        first = first.min(line_holding(code, opened));
        last = last.max(line_holding(code, opened));
        if let Some(closed) = matching_close(code, opened) {
            last = last.max(line_holding(code, closed));
        }
    }
    // What: the bracket the wait stands inside, when the code before it opened one.
    // Why:  a wait written as an argument of `timeout(...)` is given that call's bound.
    if let Some(opener) = opener_around(code, at) {
        // What: a block's `{` is no argument list, so it is stepped over.
        // Why:  a `Duration` anywhere in the block the wait stands in is no bound for the wait.
        if code.characters[opener] == '(' || code.characters[opener] == '[' {
            first = first.min(line_holding(code, opener));
            last = last.max(line_holding(code, opener));
            if let Some(closed) = matching_close(code, opener) {
                last = last.max(line_holding(code, closed));
            }
        }
    }
    return (first, last);
}

/// What:
///  `fn bound_the_wait_is_given(lines: &[String], code: &Code, index: usize, column: usize, call: &str) -> bool`
///  says whether the wait of line `index` at `column` is given a bound:
///  a helper of `BOUNDED_HELPERS` or a word of `BOUND_WORDS` on the lines its bound is written on,
///  or a `let` on the line above that declares one of those words and names what the wait's own lines then write.
/// Why:
///  The fix the guard names is a helper call,
///  and a `Duration` the wait is handed is the other way this crate bounds a wait,
///  so both have to count or the guard reports waits that are already bounded.
///  The `let` above is read because this crate writes a ceiling once and hands it to every call that waits under it,
///  and a name is read only where the wait's own lines write it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boundTheWaitIsGiven(lines: string[], code: Code, index: number, column: number, call: string): boolean {
///   const [first, last] = linesTheBoundIsWrittenOn(code, code.lineStarts[index] + column, call);
///   const written = lines.slice(first, last + 1).join('\n');
///   if (BOUNDED_HELPERS.some((h) => written.includes(h))) return true;
///   if (BOUND_WORDS.some((w) => written.includes(w))) return true;
///   const above = lines[first - 1] ?? '';
///   const declared = /let\s+([A-Za-z0-9_]+)/.exec(above);
///   return declared !== null && BOUND_WORDS.some((w) => above.includes(w)) && written.includes(declared[1]);
/// }
/// ```
fn bound_the_wait_is_given(
    lines: &[String],
    code: &Code,
    index: usize,
    column: usize,
    call: &str,
) -> bool {
    let at: usize = code.line_starts[index] + column;
    let (first, last) = lines_the_bound_is_written_on(code, at, call);
    // What: `join` puts one newline between the lines it kept, so a needle that spans two lines of code still reads.
    // Why:  a bound passed to a call may be written on the line after its `(`.
    let written: String = lines[first..=last].join("\n");
    if BOUNDED_HELPERS
        .iter()
        .any(|helper| return written.contains(helper))
    {
        return true;
    }
    // What: `any` stops at the first word the lines hold.
    // Why:  one bound is enough to make the wait bounded.
    if BOUND_WORDS.iter().any(|word| return written.contains(word)) {
        return true;
    }
    if first == 0 {
        return false;
    }
    let above: &str = lines[first - 1].as_str();
    // What: the words of the line above, cut at the first `let`.
    // Why:  a bound this crate computes is declared by a `let` and handed to the call by its name.
    let Some((_, declaration)) = above.split_once("let ") else {
        return false;
    };
    let name: String = declaration
        .chars()
        .take_while(|character| return character.is_alphanumeric() || *character == '_')
        .collect();
    if name.is_empty() {
        return false;
    }
    let declared_a_bound: bool = BOUND_WORDS.iter().any(|word| return above.contains(word));
    return declared_a_bound && written.contains(name.as_str());
}

/// What:
///  `pub(super) fn unbounded_starts(text: &str) -> Result<Vec<Site>, String>` lists every child wait of one source file
///  that names no bound,
///  as the line it is on and the call that makes it.
///  `Result<Vec<Site>, String>` is "the sites or one text saying what is wrong" (sibling:
///  `Option<Vec<Site>>`,
///  which cannot say why).
/// Why:
///  The guard fails on a site,
///  and a file it cannot read is an error rather than a file with no sites,
///  so no control escapes the ban by an unreadable literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unboundedStarts(text: string): Site[]  // throws Error
/// ```
pub(super) fn unbounded_starts(text: &str) -> Result<Vec<Site>, String> {
    // What: `masked` is every line with comments and the inside of every literal replaced by spaces.
    // Why:  a planted text or a doc line that names a call is not a call,
    // and this folder's own files quote the calls they look for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const masked = readTheCodeOf(text);   // throws when a literal never closes
    // ```
    let masked: Vec<String> = read_the_code_of(text)?.masked;
    // What: `code` reads those lines as the one text a bracket is followed in.
    // Why:  the argument list a wait is given may end on a line after the one it starts on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const code = codeOf(masked);
    // ```
    let code: Code = code_of(masked.as_slice());
    let mut found: Vec<Site> = Vec::new();
    // What: the function every wait below it stands in, until a line declares another.
    // Why:  a site names the function it stands in, and a wait outside every function names none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let item = '';
    // ```
    let mut item: String = String::new();
    for (index, line) in masked.iter().enumerate() {
        // What: `item_a_line_declares` reads the name a line declares, or nothing.
        // Why:  the waits after this line stand in that function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const declared = itemALineDeclares(line); if (declared !== undefined) item = declared;
        // ```
        if let Some(declared) = item_a_line_declares(line.as_str()) {
            item = declared;
        }
        // What: `find` answers the first call of the list the line holds, or nothing.
        // Why:  one line is one site, so a line that waits twice is named once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const call = WAIT_CALLS.find((each) => line.includes(each));
        // ```
        let Some(call) = WAIT_CALLS.iter().find(|each| {
            return line.contains(**each);
        }) else {
            continue;
        };
        // What: `find` answers the byte the line writes the call at, or nothing where the line reaches it no more.
        // Why:  the bound is read from the argument list that call opens, and that list begins at its `(`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const writtenAt = line.indexOf(call);
        // ```
        let Some(written_at) = line.find(*call) else {
            continue;
        };
        // What: the column as a count of characters, which is what an offset into `code` counts.
        // Why:  a byte count and a character count part company at a character of more than one byte, and the line
        //  before the call would then be read instead of the call's own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const column = line.slice(0, writtenAt).length;
        // ```
        let column: usize = line[..written_at].chars().count();
        if bound_the_wait_is_given(masked.as_slice(), &code, index, column, call) {
            continue;
        }
        found.push(Site {
            line: index + 1,
            call: *call,
            // What: `clone` copies the function's name into the site's own buffer.
            // Why:  the site is kept past this loop, and the name is read again by the guard.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // found.push({ line: index + 1, call, item: item });
            // ```
            item: item.clone(),
        });
    }
    return Ok(found);
}
