//! What:
//!  The two string orders the TypeScript sidecar lock check uses.
//! Why:
//!  `lockedPackages` sorts names and versions with `String.prototype.localeCompare`,
//!  while `staleDependencies` sorts found versions and `sidecarDirectories` sorts paths with JavaScript's
//!  default UTF-16 code-unit order.
//!  Captured from `package/git-policy/cli/bin/native-sidecar-lock-check-the-lock-reading.ts`
//!  and `package/git-policy/cli/bin/native-sidecar-lock-check.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // left.localeCompare(right) for sorted names and versions
//! // [...found].toSorted() for found versions
//! ```

/// Import the ordering result of both comparators.
use std::cmp::Ordering;

/// What:
///  ASCII punctuation and digits in the captured locale order,
///  then lower-case letters.
/// Why:
///  The captured `en-CA` collation orders control characters and punctuation before digits
///  and treats upper and lower case at one primary rank.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIMARY_ORDER = ' _-,;:!?.\'"()[]{}@*/\\&#%`^+<=>|~$0123456789abcdefghijklmnopqrstuvwxyz';
/// ```
const PRIMARY_ORDER: &str =
    " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$0123456789abcdefghijklmnopqrstuvwxyz";

/// What:
///  The primary collation rank of one ASCII character.
/// Why:
///  Equal primary ranks let the tertiary case rank decide between `a` and `A`,
///  matching ICU's default collation captured in `collation-order.json`;
///  non-ASCII text falls after ASCII because Cargo package names are ASCII and its ICU order is not frozen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function primaryRank(character: string): number { return rankTable[character.toLowerCase()]; }
/// ```
fn primary_rank(character: char) -> u32 {
    let code: u32 = u32::from(character);
    if code <= 8 {
        return code;
    }
    if (14..=31).contains(&code) {
        return code - 5;
    }
    if code == 127 {
        return 27;
    }
    if (9..=13).contains(&code) {
        return code + 19;
    }
    if character.is_ascii() {
        let lowered: char = character.to_ascii_lowercase();
        let mut rank: u32 = 33;
        for candidate in PRIMARY_ORDER.chars() {
            if candidate == lowered {
                return rank;
            }
            rank += 1;
        }
    }
    // Non-ASCII domain text falls after ASCII; Cargo package names are ASCII, so real metadata never reaches this.
    return 1000 + code;
}

/// What:
///  The tertiary weight of one character in the locale sort.
/// Why:
///  Lower-case letters come before upper-case letters when primary ranks are equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function caseWeight(character: string): number { return character === character.toUpperCase() ? 1 : 0; }
/// ```
fn case_weight(character: char) -> u8 {
    if character.is_ascii_uppercase() {
        return 1;
    }
    return 0;
}

/// What:
///  Compare two strings in the captured locale order used by `lockedPackages`.
/// Why:
///  Package order and version order in the captured fixtures depend on this comparator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareCollated(left: string, right: string): number { return left.localeCompare(right); }
/// ```
pub fn compare_collated(
    left: &str,
    right: &str,
) -> Ordering {
    let mut left_characters = left.chars();
    let mut right_characters = right.chars();
    loop {
        let left_next: Option<char> = left_characters.next();
        let right_next: Option<char> = right_characters.next();
        match (left_next, right_next) {
            (None, None) => {
                break;
            }
            (None, Some(_)) => {
                return Ordering::Less;
            }
            (Some(_), None) => {
                return Ordering::Greater;
            }
            (Some(left_character), Some(right_character)) => {
                let left_rank: u32 = primary_rank(left_character);
                let right_rank: u32 = primary_rank(right_character);
                if left_rank < right_rank {
                    return Ordering::Less;
                }
                if left_rank > right_rank {
                    return Ordering::Greater;
                }
            }
        }
    }
    let mut left_case_characters = left.chars();
    let mut right_case_characters = right.chars();
    loop {
        let left_next: Option<char> = left_case_characters.next();
        let right_next: Option<char> = right_case_characters.next();
        match (left_next, right_next) {
            (None, None) => {
                return Ordering::Equal;
            }
            (None, Some(_)) => {
                return Ordering::Less;
            }
            (Some(_), None) => {
                return Ordering::Greater;
            }
            (Some(left_character), Some(right_character)) => {
                let left_weight: u8 = case_weight(left_character);
                let right_weight: u8 = case_weight(right_character);
                if left_weight < right_weight {
                    return Ordering::Less;
                }
                if left_weight > right_weight {
                    return Ordering::Greater;
                }
            }
        }
    }
}

/// What:
///  Compare two strings by UTF-16 code units,
///  matching the default order of JavaScript array sorting.
/// Why:
///  The captured fixture shows `toSorted()` orders `1.0.2` before `1.0.10` and upper-case before lower-case,
///  while Rust's ordinary string order is UTF-8 bytes and agrees with this order only for ASCII.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareCodeUnits(left: string, right: string): number { return left < right ? -1 : left > right ? 1 : 0; }
/// ```
pub fn compare_code_units(
    left: &str,
    right: &str,
) -> Ordering {
    let mut left_units = left.encode_utf16();
    let mut right_units = right.encode_utf16();
    loop {
        let left_next: Option<u16> = left_units.next();
        let right_next: Option<u16> = right_units.next();
        match (left_next, right_next) {
            (None, None) => {
                return Ordering::Equal;
            }
            (None, Some(_)) => {
                return Ordering::Less;
            }
            (Some(_), None) => {
                return Ordering::Greater;
            }
            (Some(left_unit), Some(right_unit)) => {
                if left_unit < right_unit {
                    return Ordering::Less;
                }
                if left_unit > right_unit {
                    return Ordering::Greater;
                }
            }
        }
    }
}

/// What:
///  Sort strings by UTF-16 code units in place.
/// Why:
///  The stale version lists and sidecar directory lists share the JavaScript default order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sortCodeUnits(values: string[]): string[] { return values.toSorted(); }
/// ```
pub fn sort_code_units(values: &mut [String]) {
    values.sort_by(|left, right| -> Ordering {
        return compare_code_units(left.as_str(), right.as_str());
    });
}
