//! Text cuts that follow JavaScript spelling,
//! the full-hash test,
//! and the quoting of a long command output for a refusal message.
//!
//! This file replaces the small text helpers of
//! `package/mvm/cli/src/backend/run-commit/commit-remote.ts`
//! and the output quoting that
//! `package/mvm/cli/src/backend/run-commit/commit-git-query.ts` asks for.

/// How many characters of each end of a long output a refusal quotes.
/// What:
///     This is today's `QUOTED_END_CHARACTERS` value from
///     `package/mvm/cli/src/backend/command-output-excerpt.ts:13`.
///     Its sibling is the cut length of a whole quoted text,
///     which is the two ends together.
/// Why:
///     A refusal quotes the beginning and the end of Git's words,
///     however much Git printed,
///     and says how many bytes it left out in the middle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUOTED_END_CHARACTERS = 1000;
/// ```
const QUOTED_END_CHARACTERS: usize = 1_000;

/// Whether one character is whitespace for JavaScript's `trim`.
/// What:
///     JavaScript trims the characters its specification lists:
///     tab,
/// line feed,
/// vertical tab,
/// form feed,
/// carriage return and space,
///     no-break space,
/// the zero-width no-break space (byte order mark),
///     every Unicode space separator,
///     and the two line separators.
///     Their siblings are the other Unicode spaces JavaScript does not trim,
///     such as U+200B zero width space.
/// Why:
///     Today's program trims Git answers and configured URLs with
///     JavaScript's `trim`,
///     and Rust's own `trim` leaves the byte order mark standing,
///     which would change a hash or a URL that carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // String.prototype.trim, built in.
/// ```
fn is_js_whitespace(character: char) -> bool {
    // What: `matches!` answers whether the character is one of the listed arms.
    // Why:  the list is the whole rule, so one named test holds it in one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const jsWhitespace = new Set([...]);
    // ```
    return matches!(
        character,
        '\t'
            | '\n'
            | '\u{000B}'
            | '\u{000C}'
            | '\r'
            | ' '
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    );
}

/// The text with JavaScript whitespace cut from both ends.
/// What:
///     `fn js_trim(text: &str) -> &str` returns the borrowed middle of the
///     text,
/// without copying.
///     Its sibling is an owned `String`,
///     which would copy text the caller keeps anyway.
/// Why:
///     Every Git answer and configured URL is trimmed exactly as today's
///     program trims it,
///     including a byte order mark at either end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsTrim(text: string): string { return text.trim(); }
/// ```
pub(super) fn js_trim(text: &str) -> &str {
    // What: `text.len()` is the byte length,
    //       and also the start of the empty slice when nothing is kept.
    // Why:  a text of only whitespace trims to that empty slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let start = text.length;
    // ```
    let mut start_byte: usize = text.len();
    // What: `.char_indices()` walks whole characters with their byte places.
    // Why:  a cut inside a multi-byte character would end the program,
    //       so the cut stands at a character's first byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < text.length; i++) { ... }
    // ```
    for (byte_index, character) in text.char_indices() {
        // What: `!is_js_whitespace(character)` is true at the first kept character.
        // Why:  cutting there drops only the leading whitespace.
        if !is_js_whitespace(character) {
            start_byte = byte_index;
            break;
        }
    }
    // What: `text.len()` again, now as the end when nothing is kept.
    // Why:  the kept middle then starts and ends at the same empty slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let end = text.length;
    // ```
    let mut end_byte: usize = text.len();
    // What: `.rev()` walks the characters from the last one backwards.
    // Why:  the first kept character from the end gives the trailing cut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = text.length - 1; i >= 0; i--) { ... }
    // ```
    for (byte_index, character) in text.char_indices().rev() {
        // What: `byte_index + character.len_utf8()` is the byte after the character.
        // Why:  the kept middle ends after its last kept character, whole.
        if !is_js_whitespace(character) {
            end_byte = byte_index + character.len_utf8();
            break;
        }
    }
    // What: `&text[start_byte..end_byte]` borrows the kept middle.
    // Why:  the caller compares or copies it as today's trimmed text did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.slice(start, end);
    // ```
    return &text[start_byte..end_byte];
}

/// Whether one text is a full Git commit hash.
/// What:
///     `fn is_full_commit_hash_of(text: &str) -> bool` accepts exactly
///     40 or 64 lowercase hexadecimal digits,
///     Git's SHA-1 and SHA-256 hash widths,
///     and nothing else.
///     Their siblings are a short hash,
/// an uppercase hash and any text
///     holding a non-hexadecimal character,
/// which all return false.
/// Why:
///     Today's program accepts a commit only in this shape,
///     so the same truncated or shouting answer is refused here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFullCommitHashOf(text: string): boolean { ... }
/// ```
pub fn is_full_commit_hash_of(text: &str) -> bool {
    // What: `text.as_bytes()` borrows the text as its UTF-8 bytes.
    // Why:  a hexadecimal digit is one byte,
    //       so the width and the digit test both read bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // text.length and text.includes(character)
    // ```
    let bytes: &[u8] = text.as_bytes();
    // What: `bytes.len() != 40 && bytes.len() != 64` names a wrong width.
    // Why:  only the two full widths can be a full hash;
    //       a multi-byte character makes the byte count differ from
    //       JavaScript's character count, and such a text fails the
    //       digit test below either way, so the answer agrees.
    if bytes.len() != 40 && bytes.len() != 64 {
        return false;
    }
    // What: `.iter()` borrows each byte in order for the digit test.
    // Why:  one non-hexadecimal byte refuses the whole text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) { ... }
    // ```
    for byte in bytes.iter() {
        // What: `byte.is_ascii_hexdigit()` also accepts uppercase,
        //       so the lowercase range is tested beside it.
        // Why:  today's program accepts lowercase hexadecimal only.
        if !byte.is_ascii_hexdigit() || byte.is_ascii_uppercase() {
            return false;
        }
    }
    // What: `return true` answers that width and digits both passed.
    // Why:  the caller needs a yes here and a no everywhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}

/// The first word of one line,
/// cut at the first space or tab.
/// What:
///     `fn first_word_of(line: &str) -> &str` returns the borrowed text
///     before the first space or tab,
///     or the whole line when it holds neither.
///     Its sibling is a split on every whitespace,
///     which would also cut at a line separator today's program keeps.
/// Why:
///     A `git ls-remote` line is a hash,
/// whitespace,
/// then a ref name,
///     and only the hash is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstWordOf(line: string): string { ... }
/// ```
pub(super) fn first_word_of(line: &str) -> &str {
    // What: `.char_indices()` walks whole characters with their byte places.
    // Why:  the cut at a space or tab is a byte place a whole character starts at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < line.length; index++) { ... }
    // ```
    for (byte_index, character) in line.char_indices() {
        // What: `character == ' ' || character == '\t'` names a word boundary.
        // Why:  today's program stops the word at exactly these two.
        if character == ' ' || character == '\t' {
            // What: `&line[..byte_index]` borrows the word before the boundary.
            // Why:  the rest of the line names a ref, not a hash.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return line.slice(0, index);
            // ```
            return &line[..byte_index];
        }
    }
    // What: `return line` answers the whole line when no boundary stands.
    // Why:  a line holding only a hash is its own first word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return line;
    // ```
    return line;
}

/// One text with every leading slash removed.
/// What:
///     `fn without_leading_slashes_of(text: &str) -> &str` returns the
///     borrowed text from its first non-slash character,
///     or empty text when every character is a slash.
///     Its sibling is removing one slash,
///     which today's program does not do.
/// Why:
///     An scp-like remote path may open with slashes
///     that the anonymous URL must not repeat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutLeadingSlashesOf(text: string): string { ... }
/// ```
pub(super) fn without_leading_slashes_of(text: &str) -> &str {
    // What: `.char_indices()` walks whole characters with their byte places.
    // Why:  the cut stands at the first character that is not a slash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = text.split('').findIndex((c) => c !== '/');
    // ```
    for (byte_index, character) in text.char_indices() {
        // What: `character != '/'` is true at the first kept character.
        // Why:  cutting there drops every leading slash at once.
        if character != '/' {
            // What: `&text[byte_index..]` borrows the text from that character.
            // Why:  the caller builds the anonymous URL from this path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return text.slice(at);
            // ```
            return &text[byte_index..];
        }
    }
    // What: `return ""` answers empty text for a text of only slashes.
    // Why:  the caller reads an empty path as no scp-like URL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return at === -1 ? '' : text.slice(at);
    // ```
    return "";
}

/// How many UTF-16 code units one text holds.
/// What:
///     `fn utf16_length_of(text: &str) -> usize` counts two for a character
///     outside the basic multilingual plane and one for every other.
///     Its sibling is the byte count,
///     which counts a three-byte character as three where
///     JavaScript counts it as one.
/// Why:
///     Today's quoting measures long output in JavaScript string length,
///     and the same text must be quoted or left whole here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // text.length
/// ```
fn utf16_length_of(text: &str) -> usize {
    // What: `0` is a count of code units that holds nothing yet.
    // Why:  each character adds its own width to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let length = 0;
    // ```
    let mut length: usize = 0;
    // What: `.chars()` borrows each whole character in order.
    // Why:  the width is read per character, never per byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) { ... }
    // ```
    for character in text.chars() {
        // What: `.len_utf16()` is the character's width in code units.
        // Why:  the total must be the length JavaScript would report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // length += character.length;
        // ```
        length += character.len_utf16();
    }
    // What: `return length` answers the JavaScript length of the text.
    // Why:  the quoting cut is measured in that length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return length;
    // ```
    return length;
}

/// The beginning of one text,
/// cut after so many UTF-16 code units.
/// What:
///     `fn beginning_of(text: &str, units: usize) -> &str` borrows whole
///     characters whose first code unit stands within the cut.
///     Its sibling is a byte cut,
///     which can end inside a character.
/// Why:
///     Today's quoting cuts a JavaScript string by code units;
///     a character straddling the cut is kept whole here,
///     because a Rust string cannot hold half of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beginningOf(text: string, units: number): string { return text.slice(0, units); }
/// ```
fn beginning_of(
    text: &str,
    units: usize,
) -> &str {
    // What: `0` code units stand before the first character.
    // Why:  each character is kept while its first unit is inside the cut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let used = 0;
    // ```
    let mut used: usize = 0;
    // What: `text.len()` is the byte place after the last character.
    // Why:  a text that keeps every character ends there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let end = text.length;
    // ```
    let mut end_byte: usize = text.len();
    // What: `.char_indices()` walks whole characters with their byte places.
    // Why:  the cut stands after a whole character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, character] of [...text].entries()) { ... }
    // ```
    for (byte_index, character) in text.char_indices() {
        // What: `used >= units` is true once the cut is reached.
        // Why:  characters from there on are left out of the beginning.
        if used >= units {
            end_byte = byte_index;
            break;
        }
        // What: `.len_utf16()` is this character's width in code units.
        // Why:  the next character's first unit follows it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // used += character.length;
        // ```
        used += character.len_utf16();
    }
    // What: `&text[..end_byte]` borrows the beginning.
    // Why:  the caller quotes it as the first end of the output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.slice(0, end);
    // ```
    return &text[..end_byte];
}

/// The end of one text,
/// cut before so many UTF-16 code units from its end.
/// What:
///     `fn end_of(text: &str, units: usize) -> &str` borrows whole
///     characters ending within the last `units` code units.
///     Its sibling is the beginning cut,
///     which reads the same text from its first character.
/// Why:
///     Today's quoting shows the end of a long output as well as its
///     beginning,
///     so a refusal can be read however much Git printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endOf(text: string, units: number): string { return text.slice(-units); }
/// ```
fn end_of(
    text: &str,
    units: usize,
) -> &str {
    // What: `0` code units stand after the last character.
    // Why:  each character from the end adds its width to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let used = 0;
    // ```
    let mut used: usize = 0;
    // What: `0` is the byte place before the first character.
    // Why:  a text that keeps every character starts there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let start = 0;
    // ```
    let mut start_byte: usize = 0;
    // What: `.rev()` walks the characters from the last one backwards.
    // Why:  the kept end is measured from the text's end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = text.length - 1; i >= 0; i--) { ... }
    // ```
    for (byte_index, character) in text.char_indices().rev() {
        // What: `used >= units` is true once the cut is reached.
        // Why:  characters before there are left out of the end.
        if used >= units {
            start_byte = byte_index + character.len_utf8();
            break;
        }
        // What: `.len_utf16()` is this character's width in code units.
        // Why:  the next character backwards starts that much earlier.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // used += character.length;
        // ```
        used += character.len_utf16();
    }
    // What: `&text[start_byte..]` borrows the end.
    // Why:  the caller quotes it as the last end of the output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.slice(start);
    // ```
    return &text[start_byte..];
}

/// The words of a command output as a message quotes them.
/// What:
///     `fn excerpt_of_command_output(text: &str) -> String` answers the
///     text as it is when its two quoted ends would cover it,
///     and otherwise its beginning,
/// how many of its bytes are left out,
///     and its end.
///     Its sibling is the whole text,
///     which a long output would fill a refusal with.
/// Why:
///     A failed Git query quotes what Git said,
///     and a megabyte of it must not fill the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function excerptOfCommandOutput(text: string): string { ... }
/// ```
pub(super) fn excerpt_of_command_output(text: &str) -> String {
    // What: `QUOTED_END_CHARACTERS + QUOTED_END_CHARACTERS` is the longest
    //       text its two ends cover.
    // Why:  a text within it is quoted whole, as today's program quotes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const covered = QUOTED_END_CHARACTERS + QUOTED_END_CHARACTERS;
    // ```
    let covered: usize = QUOTED_END_CHARACTERS + QUOTED_END_CHARACTERS;
    // What: `utf16_length_of(text)` is the text's JavaScript length.
    // Why:  the cover test is made in the same length today uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text.length <= covered) return text;
    // ```
    if utf16_length_of(text) <= covered {
        // What: `.to_owned()` copies the borrowed text into an owned `String`.
        // Why:  the answer must outlive the caller's answer text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return text;
        // ```
        return text.to_owned();
    }
    // What: `beginning_of(text, QUOTED_END_CHARACTERS)` borrows the quoted start.
    // Why:  the refusal shows how the output began.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beginning = text.slice(0, QUOTED_END_CHARACTERS);
    // ```
    let beginning: &str = beginning_of(text, QUOTED_END_CHARACTERS);
    // What: `end_of(text, QUOTED_END_CHARACTERS)` borrows the quoted end.
    // Why:  the refusal shows how the output ended, where its last words stand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = text.slice(-QUOTED_END_CHARACTERS);
    // ```
    let end: &str = end_of(text, QUOTED_END_CHARACTERS);
    // What: `.len()` on a borrowed text is its byte count.
    // Why:  today's message counts left-out bytes, not characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedBytes = Buffer.byteLength(beginning) + Buffer.byteLength(end);
    // ```
    let quoted_bytes: usize = beginning.len() + end.len();
    // What: `text.len()` is the byte count of the whole text.
    // Why:  the left-out count is the whole minus the quoted ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const totalBytes = Buffer.byteLength(text);
    // ```
    let total_bytes: usize = text.len();
    // What: `format!(...)` builds the owned quoted text with its byte counts.
    // Why:  a reader can tell how much was left out and of how much.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${beginning}\n[... ${totalBytes - quotedBytes} of ${totalBytes} bytes left out ...]\n${end}`;
    // ```
    return format!(
        "{beginning}\n[... {} of {total_bytes} bytes left out ...]\n{end}",
        total_bytes - quoted_bytes
    );
}
