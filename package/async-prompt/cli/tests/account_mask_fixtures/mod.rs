#![allow(dead_code)]
//! What:
//! Shared expectations for the shipped Google Cloud account mask.
//! Why:
//! The configuration tests and the worker test both need the mask the shipped default
//! produces,
//! and one helper keeps them from checking different shapes.

/// What:
/// The mask the shipped default produces for a text,
/// written from the relation the pattern has to the text.
/// Why:
/// The expectations come from each input's length and ends,
/// not from a second copy of the regular expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedMask(text: string): string
/// ```
pub fn expected_mask(text: &str) -> String {
    // What:
    // `Vec<char>` is an owned growable list of characters,
    // its sibling `&[char]` is a borrowed slice and `[char; N]` has a fixed length.
    // Why:
    // The mask needs both ends and the count of characters between them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const characters = [...text];
    // ```
    let characters: Vec<char> = text.chars().collect();
    // What:
    // A single character or no character becomes stars of its own length.
    // Why:
    // The shipped pattern needs three characters, so shorter text keeps the earlier mask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (characters.length <= 1) return '*'.repeat(characters.length);
    // ```
    if characters.len() <= 1 {
        // What:
        // `"*".repeat(...)` makes one star for each character.
        // Why:
        // One character shows one star and no character shows nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '*'.repeat(characters.length);
        // ```
        return "*".repeat(characters.len());
    }
    // What:
    // `characters[0]` borrows the first character.
    // Why:
    // Two characters keep the first character and star the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (characters.length === 2) return characters[0] + '*';
    // ```
    if characters.len() == 2 {
        let first: char = characters[0];
        // What:
        // `format!` builds the owned text from the first character and a star.
        // Why:
        // The earlier mask kept the first character of a two-character account.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${first}*`;
        // ```
        return format!("{first}*");
    }
    let first: char = characters[0];
    let last: char = characters[characters.len() - 1];
    // What:
    // Each hidden character needs one or two UTF-16 code units.
    // Why:
    // The pattern keeps whole characters at the ends and uses JavaScript string length for the middle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const middleCount = characters.slice(1, -1).join('').length;
    // ```
    let middle_count: usize = characters[1..characters.len() - 1]
        .iter()
        .copied()
        .map(char::len_utf16)
        .sum();
    // What:
    // `format!` puts the kept ends around the star and the hidden count.
    // Why:
    // The owner chose the shape `b*(x20)m`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${first}*(x${middleCount})${last}`;
    // ```
    return format!("{first}*(x{middle_count}){last}");
}
