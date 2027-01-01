//! What:
//!     Finds provider identifiers by shape and provider machine host names.
//! Why:
//!     A version-4 identifier counts anywhere,
//!     and thirty-two hexadecimal digits count beside a word that names an identifier.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-identifiers.ts
//! ```

/// What:
///     Hexadecimal tests,
///     word reading and trailing-period cutting.
/// Why:
///     Identifier shapes are read in tokens of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isHexDigit, tokensIn, withoutTrailingDots } from './branch-scan-characters.ts';
/// ```
use crate::characters::{
    is_hex_digit,
    tokens_in,
    without_trailing_dots,
};

/// What:
///     One identifier shape a provider writes.
/// Why:
///     A UUID counts anywhere,
///     while thirty-two hex digits need a word beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IdentifierShape = 'thirty-two-hex' | 'uuid';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdentifierShape {
    /// Thirty-two hexadecimal digits.
    ThirtyTwoHex,
    /// A version-4 identifier written in five hyphenated groups.
    Uuid,
}

/// What:
///     One identifier shape found in a line and where it starts.
/// Why:
///     A test file's definition is exempt only when its assignment stands before the shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IdentifierShapeInLine = { readonly at: number; readonly shape: IdentifierShape };
/// ```
pub struct IdentifierShapeInLine {
    /// Where in the line the shape starts.
    pub at: usize,
    /// Which shape stands there.
    pub shape: IdentifierShape,
}

/// What:
///     The length of each group of a version-4 identifier.
/// Why:
///     The five group lengths are the shape's own spelling,
///     `8-4-4-4-12`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UUID_GROUP_LENGTHS = [8, 4, 4, 4, 12];
/// ```
const UUID_GROUP_LENGTHS: [usize; 5] = [8, 4, 4, 4, 12];

/// What:
///     The whole length of a version-4 identifier with its hyphens.
/// Why:
///     A shape must fit in the word before the reader checks its groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UUID_LENGTH = 36;
/// ```
const UUID_LENGTH: usize = 36;

/// What:
///     The length of a provider's 32-hex identifier.
/// Why:
///     A longer hexadecimal run is a digest and names nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIRTY_TWO_HEX_DIGITS = 32;
/// ```
const THIRTY_TWO_HEX_DIGITS: usize = 32;

/// What:
///     Whether a version-4 identifier stands at a position in a word.
/// Why:
///     Each group must be hexadecimal and separated by a hyphen,
///     with no hex character continuing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAVersionFourIdentifierAt({ text, at: 3 });
/// ```
fn is_a_version_four_identifier_at(
    at: usize,
    text: &str,
) -> bool {
    let bytes = text.as_bytes();
    if at + UUID_LENGTH > bytes.len() {
        return false;
    }
    let mut index = at;
    for group_length in UUID_GROUP_LENGTHS {
        for _offset in 0..group_length {
            if !is_hex_digit(bytes[index]) {
                return false;
            }
            index += 1;
        }
        if index < at + UUID_LENGTH {
            if bytes[index] != b'-' {
                return false;
            }
            index += 1;
        }
    }
    if index < bytes.len() && is_hex_digit(bytes[index]) {
        return false;
    }
    return index >= bytes.len() || bytes[index] != b'-';
}

/// What:
///     Adds every run of thirty-two hexadecimal digits a word holds.
/// Why:
///     A word may carry the shape beside punctuation,
///     as in a URL or a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// collectHexRuns({ token, shapes });
/// ```
fn collect_hex_runs(
    token: &crate::characters::Token<'_>,
    shapes: &mut Vec<IdentifierShapeInLine>,
) {
    let bytes = token.text.as_bytes();
    let mut index: usize = 0;
    while index < bytes.len() {
        if !is_hex_digit(bytes[index]) {
            index += 1;
            continue;
        }
        let start: usize = index;
        while index < bytes.len() && is_hex_digit(bytes[index]) {
            index += 1;
        }
        if index - start == THIRTY_TWO_HEX_DIGITS {
            shapes.push(IdentifierShapeInLine {
                at: token.at + start,
                shape: IdentifierShape::ThirtyTwoHex,
            });
        }
    }
}

/// What:
///     Adds every version-4 identifier a word holds.
/// Why:
///     A UUID counts wherever it stands in the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// collectVersionFourIdentifiers({ token, shapes });
/// ```
fn collect_version_four_identifiers(
    token: &crate::characters::Token<'_>,
    shapes: &mut Vec<IdentifierShapeInLine>,
) {
    let bytes = token.text.as_bytes();
    for at in 0..bytes.len() {
        if !is_hex_digit(bytes[at]) {
            continue;
        }
        if at > 0 {
            let before = bytes[at - 1];
            if is_hex_digit(before) || before == b'-' {
                continue;
            }
        }
        if !is_a_version_four_identifier_at(at, token.text) {
            continue;
        }
        shapes.push(IdentifierShapeInLine {
            at: token.at + at,
            shape: IdentifierShape::Uuid,
        });
    }
}

/// What:
///     Every identifier shape a line holds,
///     and where each starts.
/// Why:
///     The same scan decides whether a line holds a provider identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// identifierShapesIn(`machine id ${identifier}`);
/// ```
pub fn identifier_shapes_in(line: &str) -> Vec<IdentifierShapeInLine> {
    let mut shapes: Vec<IdentifierShapeInLine> = Vec::new();
    for token in tokens_in(line) {
        collect_hex_runs(&token, &mut shapes);
        collect_version_four_identifiers(&token, &mut shapes);
    }
    return shapes;
}

/// What:
///     The words that name an identifier of a machine,
///     image,
///     volume or key.
/// Why:
///     Thirty-two anonymous hex digits need one of these words to be a provider identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACHINE_IDENTIFIER_WORDS = new Set(['id', 'image', ...]);
/// ```
const MACHINE_IDENTIFIER_WORDS: [&str; 20] = [
    "flavor",
    "flavors",
    "id",
    "ids",
    "image",
    "images",
    "instance",
    "instances",
    "key",
    "keys",
    "machine",
    "machines",
    "server",
    "servers",
    "snapshot",
    "snapshots",
    "uuid",
    "uuids",
    "volume",
    "volumes",
];

/// What:
///     The suffixes an identifier field name carries.
/// Why:
///     `projectId` and `IMAGE_ID` name identifiers in configuration and stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDENTIFIER_FIELD_SUFFIXES = ['Id', 'ID', '_id', ...];
/// ```
const IDENTIFIER_FIELD_SUFFIXES: [&str; 16] = [
    "Id", "ID", "_Id", "_ID", "_id", "-Id", "-ID", "-id", "Uuid", "UUID", "_Uuid", "_UUID",
    "_uuid", "-Uuid", "-UUID", "-uuid",
];

/// What:
///     Whether a word ends with one of the identifier field suffixes.
/// Why:
///     A field name names an identifier without the word `id` standing alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// carriesAnIdentifierFieldName('sessionId'); // true
/// ```
fn carries_an_identifier_field_name(text: &str) -> bool {
    for suffix in IDENTIFIER_FIELD_SUFFIXES {
        if text.ends_with(suffix) {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether a line names an identifier in words.
/// Why:
///     A line with the word `image` and anonymous hex digits names a provider's identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsAMachineIdentifierWord('the image id was 0f8fad5b'); // true
/// ```
pub fn holds_a_machine_identifier_word(line: &str) -> bool {
    for token in tokens_in(line).iter() {
        let lower = token.text.to_ascii_lowercase();
        if MACHINE_IDENTIFIER_WORDS.contains(&lower.as_str()) {
            return true;
        }
        if carries_an_identifier_field_name(token.text) {
            return true;
        }
    }
    return false;
}

/// What:
///     The domain ends a provider's machines answer under.
/// Why:
///     The first label carries the machine's own number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROVIDER_MACHINE_DOMAIN_ENDS = ['.ovh.ca', '.ovh.com', '.ovh.us', '.ovhcloud.com'];
/// ```
const PROVIDER_MACHINE_DOMAIN_ENDS: [&str; 4] = [".ovh.ca", ".ovh.com", ".ovh.us", ".ovhcloud.com"];

/// What:
///     Whether a label holds a run of eight or more hexadecimal digits.
/// Why:
///     That run is a provider's own machine number and no public host carries it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsAMachineNumber({ label: 'vps-1a2b3c4d' }); // true
/// ```
fn holds_a_machine_number(label: &str) -> bool {
    let bytes = label.as_bytes();
    let mut index: usize = 0;
    while index < bytes.len() {
        if !is_hex_digit(bytes[index]) {
            index += 1;
            continue;
        }
        let start: usize = index;
        while index < bytes.len() && is_hex_digit(bytes[index]) {
            index += 1;
        }
        if index - start >= 8 {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether a word is a provider machine host name.
/// Why:
///     A rented machine answers as a host whose first part holds its number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// looksLikeAProviderMachineHost({ text: host });
/// ```
fn looks_like_a_provider_machine_host(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    for candidate in PROVIDER_MACHINE_DOMAIN_ENDS {
        if lower.ends_with(candidate) {
            let first_label = &lower[..lower.len() - candidate.len()];
            return holds_a_machine_number(first_label);
        }
    }
    return false;
}

/// What:
///     Whether a line holds a provider machine host name.
/// Why:
///     A reverse name of a rented machine is a trace of a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsAProviderMachineHostName(`it answered as ${host}`);
/// ```
pub fn holds_a_provider_machine_host_name(line: &str) -> bool {
    for token in tokens_in(line).iter() {
        let text = without_trailing_dots(token.text);
        if looks_like_a_provider_machine_host(text) {
            return true;
        }
    }
    return false;
}
