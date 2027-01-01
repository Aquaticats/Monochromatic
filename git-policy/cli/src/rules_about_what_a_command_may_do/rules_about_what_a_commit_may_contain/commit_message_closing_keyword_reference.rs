//! What:
//!  The small byte readers of the closing-keyword rule:
//!  word bytes,
//!  case-insensitive ASCII prefixes,
//!  digit runs,
//!  GitHub owner and repository names,
//!  and the three documented reference forms.
//! Why:
//!  The main rule stays under the code-line limit and reads one thing per helper,
//!  and all of these readers walk the message bytes once with no pattern engine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const warnings = closingKeywordWarningsInMessage(message); // uses referenceEndAt(message, at)
//! ```

/// What:
///  Whether one byte belongs to a word.
///  `u8` is one raw byte (siblings `char` and `String`).
/// Why:
///  A keyword only counts when no letter,
///  digit or underscore touches it,
///  so `prefix` is not `fix`;
///  bytes above ASCII are treated as word bytes so a non-ASCII letter beside a keyword is not a boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWordByte = (byte: number) => /[A-Za-z0-9_]/.test(String.fromCharCode(byte)) || byte >= 128;
/// ```
pub(super) fn is_word_byte(byte: u8) -> bool {
    // `is_ascii_alphanumeric` checks A-Z, a-z and 0-9 in one call; `_` and non-ASCII complete the word.
    return byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 128;
}

/// What:
///  Whether `haystack` starts with `needle` when ASCII letters are compared without case.
///  `&[u8]` borrows raw bytes;
///  `bool` is true or false.
/// Why:
///  GitHub accepts uppercase closing keywords,
///  and comparing bytes avoids allocating or regex work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startsWithAsciiCaseInsensitive = (haystack: Uint8Array, needle: Uint8Array) =>
///   haystack.length >= needle.length && needle.every((b, i) => toLower(haystack[i]) === b);
/// ```
pub(super) fn starts_with_ascii_case_insensitive(
    haystack: &[u8],
    needle: &[u8],
) -> bool {
    // A shorter haystack cannot hold the whole keyword.
    if haystack.len() < needle.len() {
        return false;
    }
    // Compare each byte of the keyword, folding ASCII case on both sides.
    for index in 0..needle.len() {
        // `eq_ignore_ascii_case` compares two bytes without changing either one.
        if !haystack[index].eq_ignore_ascii_case(&needle[index]) {
            return false;
        }
    }
    return true;
}

/// What:
///  How many decimal digits start at `at`,
///  or nothing when none does.
///  `Option<usize>` is "a count or nothing" (siblings `u32`,
///  `i32`).
/// Why:
///  An issue reference ends where its digits end,
///  and the caller needs both the count and the number text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const digitCountAt = (message: Uint8Array, at: number): number | undefined => {
///   let end = at;
///   while (end < message.length && message[end] >= 48 && message[end] <= 57) end++;
///   return end > at ? end - at : undefined;
/// };
/// ```
fn digit_count_at(
    message: &[u8],
    at: usize,
) -> Option<usize> {
    // Start with no digits read.
    let mut end: usize = at;
    // Advance while the byte is an ASCII digit.
    while end < message.len() && message[end].is_ascii_digit() {
        end += 1;
    }
    // No digit means the reference is not a number.
    if end == at {
        return None;
    }
    // `Some(...)` wraps the count in the present variant of `Option`.
    return Some(end - at);
}

/// What:
///  Whether a byte may appear in a GitHub owner or repository name.
///  `u8` is one raw byte;
///  `bool` is true or false.
/// Why:
///  GitHub names use letters,
///  digits,
///  hyphen,
///  underscore and dot,
///  and reading them directly keeps a link or a repository reference matched without a pattern engine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNameByte = (byte: number) => /[A-Za-z0-9._-]/.test(String.fromCharCode(byte));
/// ```
fn is_name_byte(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' || byte == b'.';
}

/// What:
///  The end of one GitHub owner or repository name starting at `at`,
///  or nothing when empty.
///  `Option<usize>` is "an index or nothing".
/// Why:
///  Both `OWNER/REPOSITORY#N` and a GitHub issue URL share this grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameEndAt = (message: Uint8Array, at: number): number | undefined => {
///   let end = at;
///   while (end < message.length && isNameByte(message[end])) end++;
///   return end > at ? end : undefined;
/// };
/// ```
fn name_end_at(
    message: &[u8],
    at: usize,
) -> Option<usize> {
    // Start with no name bytes read.
    let mut end: usize = at;
    // Advance while the byte can belong to a repository or owner name.
    while end < message.len() && is_name_byte(message[end]) {
        end += 1;
    }
    // An empty name is not a name.
    if end == at {
        return None;
    }
    // `Some(...)` wraps the index in the present variant of `Option`.
    return Some(end);
}

/// What:
///  The end of a reference after a closing keyword,
///  as a byte index in `message`,
///  or nothing.
///  `Option<usize>` is "an index or nothing".
/// Why:
///  The three forms GitHub documents are `#N`,
///  `OWNER/REPOSITORY#N` and an issue or pull link;
///  this reads exactly those three at `at` and rejects any trailing word byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const referenceEndAt = (message: Uint8Array, at: number): number | undefined => { ... };
/// ```
pub(super) fn reference_end_at(
    message: &[u8],
    at: usize,
) -> Option<usize> {
    // Form one: `#` followed by digits.
    if message.get(at) == Some(&b'#') {
        // Read the digits that follow the hash.
        let digits: Option<usize> = digit_count_at(message, at + 1);
        // A `#` with no digits is not an issue reference.
        let count: usize = digits?;
        // The reference ends after its digits.
        let end: usize = at + 1 + count;
        // A letter, digit or underscore continues a word, so this is not a reference.
        if end < message.len() && is_word_byte(message[end]) {
            return None;
        }
        // `Some(...)` wraps the end index in the present variant of `Option`.
        return Some(end);
    }
    // Form three: an `http` or `https` github.com issue or pull URL.
    for prefix in [
        "https://github.com/",
        "http://github.com/",
        "https://www.github.com/",
        "http://www.github.com/",
    ] {
        // The prefix is ASCII text and compared without case so `HTTPS://GitHub.com` is still a link.
        if starts_with_ascii_case_insensitive(message.get(at..).unwrap_or(&[]), prefix.as_bytes()) {
            // Move past the URL's host prefix.
            let owner_at: usize = at + prefix.len();
            // Read the owner name before its slash.
            let owner_end: usize = name_end_at(message, owner_at)?;
            // The character after the owner must be the slash before the repository.
            if message.get(owner_end) != Some(&b'/') {
                return None;
            }
            // Read the repository name after that slash.
            let repo_end: usize = name_end_at(message, owner_end + 1)?;
            // The character after the repository must be the slash before `issues` or `pull`.
            if message.get(repo_end) != Some(&b'/') {
                return None;
            }
            // What follows the repository slash: `issues/N` or `pull/N`.
            let tail: usize = repo_end + 1;
            // Read either documented path word.
            let mut number_at: Option<usize> = None;
            for word in ["issues/", "pull/"] {
                if starts_with_ascii_case_insensitive(
                    message.get(tail..).unwrap_or(&[]),
                    word.as_bytes(),
                ) {
                    number_at = Some(tail + word.len());
                    break;
                }
            }
            // A link to another page of the repository is no issue or pull reference.
            let digits_at: usize = number_at?;
            // Read the issue or pull request number.
            let count: usize = digit_count_at(message, digits_at)?;
            // The reference ends after its number digits.
            let end: usize = digits_at + count;
            // A letter, digit or underscore directly after the number means this is not a reference.
            if end < message.len() && is_word_byte(message[end]) {
                return None;
            }
            // `Some(...)` wraps the end index in the present variant of `Option`.
            return Some(end);
        }
    }
    // Form two: `OWNER/REPOSITORY#N`.
    let owner_end: usize = name_end_at(message, at)?;
    // The owner must be followed by a slash.
    if message.get(owner_end) != Some(&b'/') {
        return None;
    }
    // Read the repository name.
    let repo_end: usize = name_end_at(message, owner_end + 1)?;
    // The repository must be followed by the hash before its number.
    if message.get(repo_end) != Some(&b'#') {
        return None;
    }
    // Read the digits after the hash.
    let count: usize = digit_count_at(message, repo_end + 1)?;
    // The reference ends after its digits.
    let end: usize = repo_end + 1 + count;
    // A letter, digit or underscore directly after the number means this is not a reference.
    if end < message.len() && is_word_byte(message[end]) {
        return None;
    }
    // `Some(...)` wraps the end index in the present variant of `Option`.
    return Some(end);
}

/// What:
///  The issue number digits inside a reference whose digits end at `end`.
///  `&[u8]` borrows the message;
///  `String` owns the digits for the sentence.
/// Why:
///  The sentence offers `Refs #N` with the same number as an example,
///  and that number is the trailing run of digits in every reference form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const numberEndingAt = (message: Uint8Array, end: number): string => {
///   let start = end;
///   while (start > 0 && message[start - 1] >= 48 && message[start - 1] <= 57) start--;
///   return new TextDecoder().decode(message.subarray(start, end));
/// };
/// ```
pub(super) fn number_ending_at(
    message: &[u8],
    end: usize,
) -> String {
    // Walk left over the digits that end the reference.
    let mut start: usize = end;
    // Stop at the first non-digit or the message's start.
    while start > 0 && message[start - 1].is_ascii_digit() {
        start -= 1;
    }
    // `from_utf8_lossy` decodes the ASCII digits without failing on surrounding bytes.
    return String::from_utf8_lossy(&message[start..end]).into_owned();
}
