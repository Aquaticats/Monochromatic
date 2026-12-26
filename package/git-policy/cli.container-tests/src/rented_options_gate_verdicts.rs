//! What:
//!  The verdicts a rented gate call takes on its two-letter prefix and its machine name.
//! Why:
//!  Every refusal happens before anything reaches a provider,
//!  and the exact sentences are the recorded TypeScript behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateNameVerdict, gatePrefixVerdict } from './native-rented-gate-options.ts';
//! ```

/// What:
///  `WordVerdict` is either an allowed word or a refusal sentence.
/// Why:
///  The prefix and name verdicts are returned as data and tests inspect the refused sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WordVerdict = { readonly kind: 'allowed' } | { readonly kind: 'refused'; readonly problem: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WordVerdict {
    /// What:
    ///  `Allowed` marks a word the call may use.
    /// Why:
    ///  The parser continues with the word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'allowed' };
    /// ```
    Allowed,
    /// What:
    ///  `Refused` carries the sentence the refusal prints.
    /// Why:
    ///  The parser throws that sentence in a `RentedMachineError`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'refused'; problem: string };
    /// ```
    Refused {
        /// What:
        ///  `problem: String` is the exact sentence naming the refused word.
        /// Why:
        ///  Tests and the command both print it.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// readonly problem: string;
        /// ```
        problem: String,
    },
}

/// What:
///  `is_lower_case_latin_letter` reports whether one character lies between ASCII `a` and `z`.
/// Why:
///  A round's prefix is exactly two lowercase Latin letters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// character.length === 1 && character >= 'a' && character <= 'z';
/// ```
fn is_lower_case_latin_letter(character: char) -> bool {
    return character.is_ascii_lowercase();
}

/// What:
///  `gate_name_verdict` checks that a machine name begins with the round's prefix.
/// Why:
///  A name outside the prefix belongs to another round and must be refused before a provider is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateNameVerdict({ name, prefix }) {
///   if (name.startsWith(prefix)) return { kind: 'allowed' };
///   return { kind: 'refused', problem: `'${name}' does not begin with this round's prefix '${prefix}', so it is no machine of this round: a standing machine is matched to its round by that prefix, and a name outside it belongs to another round.` };
/// }
/// ```
pub fn gate_name_verdict(
    name: &str,
    prefix: &str,
) -> WordVerdict {
    if name.starts_with(prefix) {
        return WordVerdict::Allowed;
    }
    return WordVerdict::Refused {
        problem: format!(
            "'{name}' does not begin with this round's prefix '{prefix}', so it is no machine of this round: a standing machine is matched to its round by that prefix, and a name outside it belongs to another round."
        ),
    };
}

/// What:
///  `gate_prefix_verdict` checks that a prefix is two lowercase Latin letters with an optional trailing hyphen.
/// Why:
///  A longer word bounds no machine because the destroy ends every machine of the first two letters and hyphen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gatePrefixVerdict({ prefix }) {
///   const letters = prefix.slice(0, 2);
///   const namesA = (prefix.length === 2 || (prefix.length === 3 && prefix.charAt(2) === '-')) && isALowerCaseLetter(letters.charAt(0)) && isALowerCaseLetter(letters.charAt(1));
///   if (namesA) return { kind: 'allowed' };
///   return { kind: 'refused', problem: `'${prefix}' is not two lowercase Latin letters, ...` };
/// }
/// ```
pub fn gate_prefix_verdict(prefix: &str) -> WordVerdict {
    // What: `chars().collect::<Vec<char>>()` copies the prefix's Unicode scalar values for positional checks.
    // Why:  the TypeScript reads characters at positions zero, one and two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const letters = [...prefix];
    // ```
    let characters: Vec<char> = prefix.chars().collect();
    // What: `characters.first()` borrows the first character when the prefix has one.
    // Why:  an empty prefix is refused without indexing outside the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = prefix.charAt(0);
    // ```
    let first: Option<&char> = characters.first();
    // What: `characters.get(1)` borrows the second character when present.
    // Why:  the round's letters occupy the first two positions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = prefix.charAt(1);
    // ```
    let second: Option<&char> = characters.get(1);
    let two_letters: bool = characters.len() == 2
        && first.is_some_and(|character| return is_lower_case_latin_letter(*character))
        && second.is_some_and(|character| return is_lower_case_latin_letter(*character));
    let two_letters_and_hyphen: bool = characters.len() == 3
        && matches!(characters.get(2), Some('-'))
        && first.is_some_and(|character| return is_lower_case_latin_letter(*character))
        && second.is_some_and(|character| return is_lower_case_latin_letter(*character));
    if two_letters || two_letters_and_hyphen {
        return WordVerdict::Allowed;
    }
    return WordVerdict::Refused {
        problem: format!(
            "'{prefix}' is not two lowercase Latin letters, which is the whole of the prefix every machine of a round begins, with the hyphen after them if the call gives one; a longer word bounds nothing, because every machine of a round is matched by those two letters and the hyphen after them, and a name outside it belongs to another round, so this call reached no provider: give the round's own two letters"
        ),
    };
}
