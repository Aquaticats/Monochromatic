//! What:
//!     Finds version-4 and version-6 addresses outside every range that reaches no machine.
//! Why:
//!     A branch may carry a placeholder address but not one a machine answered on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-addresses.ts
//! ```

/// What:
///     Character tests and word reading from the shared character module.
/// Why:
///     Address groups and tokens are read with the same rules as every shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAsciiDigit, isHexDigit, tokensIn, withoutTrailingDots } from './branch-scan-characters.ts';
/// ```
use crate::characters::{
    is_ascii_digit,
    is_hex_digit,
    tokens_in,
    without_trailing_dots,
};

/// What:
///     The first groups of the placeholder ranges written down with their periods.
/// Why:
///     Documentation,
///     benchmarking and protocol blocks reach no machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACEHOLDER_ADDRESS_STARTS = ['192.0.0.', '192.0.2.', ...];
/// ```
const PLACEHOLDER_ADDRESS_STARTS: [&str; 7] = [
    "192.0.0.",
    "192.0.2.",
    "192.88.99.",
    "198.18.",
    "198.19.",
    "198.51.100.",
    "203.0.113.",
];

/// What:
///     Whether one dotted group is a number a version-4 address may carry.
/// Why:
///     Each group is one to three digits and at most 255.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAnAddressGroup('255'); // true
/// ```
fn is_an_address_group(group: &str) -> bool {
    if group.is_empty() || group.len() > 3 {
        return false;
    }
    for byte in group.bytes() {
        if !is_ascii_digit(byte) {
            return false;
        }
    }
    let value = match group.parse::<u32>() {
        Ok(parsed) => parsed,
        Err(_error) => return false,
    };
    return value <= 255;
}

/// What:
///     Whether a byte may stand in a run of a version-4 address.
/// Why:
///     The run holds the digits and periods between groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAnAddressCharacter('.'); // true
/// ```
fn is_an_address_character(byte: u8) -> bool {
    return is_ascii_digit(byte) || byte == b'.';
}

/// What:
///     Whether an address's first two groups stand in a range that reaches no machine.
/// Why:
///     Private,
///     loopback,
///     link-local,
///     shared,
///     multicast and reserved values are placeholders a branch may carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isARangeThatReachesNothing({ first: 10, second: 0 }); // true
/// ```
fn is_a_range_that_reaches_nothing(
    first: u32,
    second: u32,
) -> bool {
    if first == 0 || first == 127 || first == 10 || first >= 224 {
        return true;
    }
    if first == 172 {
        return (16..=31).contains(&second);
    }
    if first == 192 {
        return second == 168;
    }
    if first == 169 {
        return second == 254;
    }
    if first == 100 {
        return (64..=127).contains(&second);
    }
    return false;
}

/// What:
///     Whether a dotted word is an address this scan reports.
/// Why:
///     Only four valid groups outside every placeholder range reach a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAnAddressToReport({ text: '203.0.113.9' }); // false
/// ```
fn is_an_address_to_report(text: &str) -> bool {
    let groups: Vec<&str> = text.split('.').collect();
    if groups.len() != 4 {
        return false;
    }
    for group in groups.as_slice() {
        if !is_an_address_group(group) {
            return false;
        }
    }
    let start = format!("{}.{}.{}.", groups[0], groups[1], groups[2]);
    for candidate in PLACEHOLDER_ADDRESS_STARTS {
        if start.starts_with(candidate) {
            return false;
        }
    }
    let first = match groups[0].parse::<u32>() {
        Ok(parsed) => parsed,
        Err(_error) => return false,
    };
    let second = match groups[1].parse::<u32>() {
        Ok(parsed) => parsed,
        Err(_error) => return false,
    };
    return !is_a_range_that_reaches_nothing(first, second);
}

/// What:
///     Whether a line holds a version-4 address this scan reports.
/// Why:
///     The scan reports a reachable address wherever it stands in the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsIpv4Address(`it answered on ${answered}`);
/// ```
pub fn holds_ipv4_address(line: &str) -> bool {
    let bytes = line.as_bytes();
    let mut index: usize = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        let before = if index == 0 {
            None
        } else {
            Some(bytes[index - 1])
        };
        let starts_a_run =
            is_ascii_digit(byte) && !before.is_some_and(is_ascii_digit) && before != Some(b'.');
        if !starts_a_run {
            index += 1;
            continue;
        }
        let start: usize = index;
        while index < bytes.len() && is_an_address_character(bytes[index]) {
            index += 1;
        }
        let run = without_trailing_dots(&line[start..index]);
        if is_an_address_to_report(run) {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether the head of a word still holds the version-6 groups when a mapped version-4 address ends it.
/// Why:
///     A mapped address's dotted tail is not part of the groups this reader checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// headOfAVersionSixAddress({ lastColon: 4, text: mapped });
/// ```
fn head_of_a_version_six_address(text: &str) -> &str {
    let last_colon = match text.rfind(':') {
        Some(at) => at,
        None => return text,
    };
    if !text.contains('.') {
        return text;
    }
    return &text[..=last_colon];
}

/// What:
///     Whether a written version-6 address's group count is one an address needs.
/// Why:
///     An uncompressed address needs eight groups and a compressed one at most eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsTheGroupsAnAddressNeeds({ compressed: false, groupCount: 8 }); // true
/// ```
fn holds_the_groups_an_address_needs(
    compressed: bool,
    group_count: usize,
) -> bool {
    if compressed {
        return group_count <= 8;
    }
    return group_count == 8;
}

/// What:
///     Whether a written group holds only zeros.
/// Why:
///     The unspecified address is written `::` or `0::` and reaches no machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAZeroGroup('0000'); // true
/// ```
fn is_a_zero_group(group: &str) -> bool {
    for byte in group.bytes() {
        if byte != b'0' {
            return false;
        }
    }
    return true;
}

/// What:
///     Whether an address's first two groups stand in a version-6 range that reaches no machine.
/// Why:
///     Loopback,
///     unique-local,
///     link-local,
///     documentation and multicast values are placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAVersionSixPlaceholder({ firstGroup: '2001', secondGroup: 'db8' }); // true
/// ```
fn is_a_version_six_placeholder(
    first_group: &str,
    second_group: &str,
) -> bool {
    if first_group == "2001" {
        return second_group == "db8";
    }
    if first_group.starts_with("fe") {
        let nibble = first_group.as_bytes().get(2).copied();
        return matches!(nibble, Some(b'8' | b'9' | b'a' | b'b'));
    }
    if first_group.starts_with("ff") {
        return true;
    }
    if !first_group.starts_with('f') {
        return false;
    }
    let nibble = first_group.as_bytes().get(1).copied();
    return matches!(nibble, Some(b'c' | b'd'));
}

/// What:
///     Whether a word is a global version-6 address.
/// Why:
///     The scan reports such an address where it stands,
///     and leaves placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// looksLikeAGlobalVersionSixAddress({ text: answer });
/// ```
fn looks_like_a_global_version_six_address(text: &str) -> bool {
    let head = head_of_a_version_six_address(text);
    if !head.contains(':') {
        return false;
    }
    let groups: Vec<&str> = head.split(':').collect();
    let mut written: Vec<&str> = Vec::new();
    for group in groups.as_slice() {
        if !group.is_empty() {
            written.push(*group);
        }
    }
    for group in written.as_slice() {
        if group.len() > 4 {
            return false;
        }
        for byte in group.bytes() {
            if !is_hex_digit(byte) {
                return false;
            }
        }
    }
    let compressed = head.contains("::");
    if !holds_the_groups_an_address_needs(compressed, groups.len()) {
        return false;
    }
    let starts_with_compression = head.starts_with("::");
    let spells_few_groups = written.len() <= 2;
    if starts_with_compression && spells_few_groups {
        return false;
    }
    if !written.is_empty() {
        let mut holds_only_zero_groups = true;
        for group in written.as_slice() {
            if !is_a_zero_group(group) {
                holds_only_zero_groups = false;
                break;
            }
        }
        if holds_only_zero_groups {
            return false;
        }
    }
    let first_group = match written.first() {
        Some(group) => (*group).to_ascii_lowercase(),
        None => return false,
    };
    let second_group = match written.get(1) {
        Some(group) => (*group).to_ascii_lowercase(),
        None => String::new(),
    };
    return !is_a_version_six_placeholder(first_group.as_str(), second_group.as_str());
}

/// What:
///     Whether a line holds a version-6 address this scan reports.
/// Why:
///     One of its words may be a global address with a mapped dotted tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsIpv6Address(`it answered on [${answer}]`);
/// ```
pub fn holds_ipv6_address(line: &str) -> bool {
    for token in tokens_in(line).iter() {
        let text = without_trailing_dots(token.text);
        if looks_like_a_global_version_six_address(text) {
            return true;
        }
    }
    return false;
}
