//! What:
//!  Linear character-set checks and replacements for the mutation argument helpers.
//! Why:
//!  The launcher validates labels,
//!  image names and option values without regular expressions,
//!  and every check makes one pass over the text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { usesOnly, startsThenUses, hyphenateOutside, isPositiveWholeNumber }
//! //   from '@monochromatic-dev/shell-argument-core/ts/character-set.ts';
//! ```

/// What:
///  Check that a text is non-empty and every character is in one allowed set.
///  `allowed` is a borrowed string (`&str`,
///  sibling of owned `String`);
///  the function only reads it and returns a `bool`.
/// Why:
///  Validators ask whether a value stays inside a fixed character set,
///  and one linear scan rejects the first character outside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function usesOnly({ text, allowed }: { text: string; allowed: string }): boolean {
///   if (text.length === 0) return false;
///   const allowedCharacters = new Set(allowed);
///   for (const character of text) if (!allowedCharacters.has(character)) return false;
///   return true;
/// }
/// ```
pub fn uses_only(
    text: &str,
    allowed: &str,
) -> bool {
    if text.is_empty() {
        return false;
    }
    // What: Visit every Unicode code point of the text once.
    // Why: A single rejected character means the whole text is outside the allowed set.
    for character in text.chars() {
        if !allowed.contains(character) {
            return false;
        }
    }
    return true;
}

/// What:
///  Check that the first character is in one set and every later character is in another.
/// Why:
///  Labels and image tags need a stricter first character than their remaining characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function startsThenUses({ text, first, rest }): boolean {
///   const [firstCharacter, ...restCharacters] = Array.from(text);
///   if (firstCharacter === undefined || !new Set(first).has(firstCharacter)) return false;
///   if (restCharacters.length === 0) return true;
///   return usesOnly({ text: restCharacters.join(''), allowed: rest });
/// }
/// ```
pub fn starts_then_uses(
    text: &str,
    first: &str,
    rest: &str,
) -> bool {
    // What: Pull the first `char` from an iterator over the text's code points.
    // Why: The first code point has its own allowed set while the rest share another.
    let mut characters = text.chars();
    // What: `next()` returns `Option<char>` because empty text has no first character.
    // Why: Empty text must fail the check instead of falling back to a default.
    let Some(first_character) = characters.next() else {
        return false;
    };
    if !first.contains(first_character) {
        return false;
    }
    // What: A closure `|character| ...` tests the remaining characters in place.
    // Why: It avoids building the joined rest string the TypeScript version uses.
    return characters.all(|character| return rest.contains(character));
}

/// What:
///  Replace every character outside the allowed set with a hyphen in one pass.
/// Why:
///  Systemd unit names and log file names keep a fixed shape even for hostile file names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function hyphenateOutside({ text, allowed }): string {
///   const set = new Set(allowed);
///   return Array.from(text, character => set.has(character) ? character : '-').join('');
/// }
/// ```
pub fn hyphenate_outside(
    text: &str,
    allowed: &str,
) -> String {
    // What: Build the replacement in a mutable `String` buffer, sibling of `&str` and `[u8]`.
    // Why: One pass appends either the kept character or a hyphen.
    let mut output = String::new();
    for character in text.chars() {
        if allowed.contains(character) {
            output.push(character);
        } else {
            output.push('-');
        }
    }
    return output;
}

/// What:
///  Check for a positive whole number without a sign,
///  leading zero or fraction.
///  `maximum_digits` is an `Option<usize>` (some digit limit,
///  or `None` for no limit)
///  because campaign options allow any number of digits while launcher options cap it.
/// Why:
///  The accepted grammar is shared by launcher and campaign option parsers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isPositiveWholeNumber({ text, maximumDigits }): boolean {
///   return usesOnly({ text, allowed: '0123456789' })
///     && !text.startsWith('0')
///     && text.length <= maximumDigits;
/// }
/// ```
pub fn is_positive_whole_number(
    text: &str,
    maximum_digits: Option<usize>,
) -> bool {
    if text.is_empty() || text.starts_with('0') {
        return false;
    }
    for character in text.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    // What: Compare the digit count with an optional ceiling.
    // Why: Ten digits keep the launcher's numbers exact, while campaign timeout checks compare text.
    return match maximum_digits {
        None => true,
        Some(limit) => text.chars().count() <= limit,
    };
}
