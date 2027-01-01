//! Host names,
//! IPv4 and IPv6 addresses as the URL standard reads and writes them,
//! plus one authority's host and port.
//!
//! This file replaces the host parsing that
//! `package/mvm/cli/src/backend/run-commit/commit-remote.ts` gets from
//! JavaScript's `new URL`.

/// Import the hex digit reader and the domain rewriting.
/// What:
///     `hex_value_of` reads one hexadecimal digit and
///     `idna_to_ascii` lowercases a domain and writes non-ASCII labels in punycode.
///     Their sibling is the punycode writer itself,
///     which only `idna_to_ascii` calls.
/// Why:
///     A percent escape needs hex digits,
///     and a special-scheme host is written as the URL standard writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new URL(trimmed).hostname
/// ```
use crate::the_pushed_commit::url_host_punycode::{
    hex_value_of,
    idna_to_ascii,
};

/// Whether one decoded byte is forbidden in a host.
/// What:
///     `fn is_forbidden_host_code_point(byte: u8) -> bool` is true for the
///     null byte,
/// tab,
/// line feed,
/// carriage return,
/// space,
///     and `# / : < > ? @ [ \ ] ^ |`.
///     Its sibling is a byte outside that list,
///     which a host may name.
/// Why:
///     The URL standard refuses a host holding any of these,
///     and today's program refuses such a configured URL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const forbiddenHostCodePoints = new Set([...]);
/// ```
fn is_forbidden_host_code_point(byte: u8) -> bool {
    // What: `matches!` tests the single byte against the listed values.
    // Why:  all of them are ASCII, so one byte test holds the whole rule.
    return matches!(
        byte,
        b'\0'
            | b'\t'
            | b'\n'
            | b'\r'
            | b' '
            | b'#'
            | b'/'
            | b':'
            | b'<'
            | b'>'
            | b'?'
            | b'@'
            | b'['
            | b'\\'
            | b']'
            | b'^'
            | b'|'
    );
}

/// One percent-encoded host text decoded into bytes.
/// What:
///     `fn percent_decode_host(raw: &str) -> Option<Vec<u8>>` turns
///     `%XX` escapes into their bytes,
///     and answers nothing when an escape is cut short or holds no hex digit.
///     Its sibling is a decoded `String`,
///     which would fail on bytes that are not UTF-8 before the host rule sees them.
/// Why:
///     The URL standard percent-decodes a special host before its host checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function percentDecodeHost(raw: string): Uint8Array | undefined { ... }
/// ```
fn percent_decode_host(raw: &str) -> Option<Vec<u8>> {
    // What: `raw.as_bytes()` borrows the host text as UTF-8 bytes.
    // Why:  an escape is ASCII, and a non-ASCII character passes through as its bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = Buffer.from(raw);
    // ```
    let input: &[u8] = raw.as_bytes();
    // What: `Vec::new()` is an owned, growable list of bytes holding nothing yet.
    // Why:  the decoded host is built one byte at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = [];
    // ```
    let mut output: Vec<u8> = Vec::new();
    // What: `0` is the place of the byte being read.
    // Why:  `%XX` reads the next two bytes and moves the place by three.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0;
    // ```
    let mut index: usize = 0;
    // What: `while index < input.len()` reads until every byte is done.
    // Why:  a percent escape changes how many bytes are read in a turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (index < input.length) { ... }
    // ```
    while index < input.len() {
        // What: `input[index]` is the byte at the current place.
        // Why:  only a percent sign starts an escape.
        let byte: u8 = input[index];
        // What: `byte != b'%'` is true for an ordinary byte.
        // Why:  an ordinary byte is kept as it stands.
        if byte != b'%' {
            output.push(byte);
            index += 1;
            continue;
        }
        // What: `index + 2 < input.len()` leaves room for the two hex digits.
        // Why:  a cut escape has no byte value.
        if index + 2 >= input.len() {
            return None;
        }
        // What: `hex_value_of(input[index + 1])` reads the first hex digit, if it is one.
        // Why:  an escape holds only hex digits.
        let high: u8 = match hex_value_of(input[index + 1]) {
            Some(value) => value,
            None => return None,
        };
        // What: `hex_value_of(input[index + 2])` reads the second hex digit, if it is one.
        // Why:  an escape holds only hex digits.
        let low: u8 = match hex_value_of(input[index + 2]) {
            Some(value) => value,
            None => return None,
        };
        // What: `high * 16 + low` is the escaped byte.
        // Why:  the decoded byte is tested against the host's forbidden set.
        output.push(high * 16 + low);
        index += 3;
    }
    // What: `return Some(output)` answers the decoded bytes.
    // Why:  the host parser then decodes them as UTF-8 and applies its rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output;
    // ```
    return Some(output);
}

/// Whether one domain ends in a number,
/// so the host parser reads it as IPv4.
/// What:
///     `fn ends_in_number(domain: &str) -> bool` is true when the last non-empty
///     label is all decimal digits or starts `0x` or `0X` with only hex digits after.
///     Its sibling is a domain ending in a word,
///     which is a host name and not an IPv4 address.
/// Why:
///     The URL standard parses a host ending in a number as IPv4,
///     so `https://0x7f.1` becomes `127.0.0.1`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endsInNumber(domain: string): boolean { ... }
/// ```
fn ends_in_number(domain: &str) -> bool {
    // What: `.split('.')` cuts the domain into labels.
    // Why:  only the last non-empty label decides the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = domain.split('.');
    // ```
    let mut parts: Vec<&str> = domain.split('.').collect();
    // What: `parts.last() == Some(&"")` names a trailing empty label.
    // Why:  a trailing dot is ignored when deciding the last label.
    if parts.last() == Some(&"") {
        // What: `parts.len() == 1` means the domain is only a dot.
        // Why:  then there is no last label to read as a number.
        if parts.len() == 1 {
            return false;
        }
        // What: `.pop()` removes the trailing empty label.
        // Why:  the label before it is the one that decides.
        parts.pop();
    }
    // What: `.last()` borrows the last remaining label, if any.
    // Why:  its text decides whether the host is IPv4.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const last = parts[parts.length - 1] ?? '';
    // ```
    let last: &str = match parts.last() {
        Some(label) => label,
        None => return false,
    };
    // What: `last.is_empty()` is true when the last label holds nothing.
    // Why:  an empty label names no number.
    if last.is_empty() {
        return false;
    }
    // What: `last.bytes().all(|b| b.is_ascii_digit())` tests for all decimal digits.
    // Why:  an all-digit label is a number.
    if last.bytes().all(|byte| byte.is_ascii_digit()) {
        return true;
    }
    // What: `strip_prefix("0x").or_else(|| strip_prefix("0X"))` reads the hex marker.
    // Why:  a label with that marker and hex digits is a number too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hex = last.startsWith('0x') || last.startsWith('0X');
    // ```
    let hex_digits: Option<&str> = last
        .strip_prefix("0x")
        .or_else(|| last.strip_prefix("0X"));
    // What: `match hex_digits` reads whether the hex marker stood.
    // Why:  only then are the rest read as hex digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hex && /^[0-9a-fA-F]*$/.test(last.slice(2))) return true;
    // ```
    match hex_digits {
        // What: `Some(rest)` unwraps the digits after the hex marker.
        // Why:  empty digits count as zero, as the URL standard reads `0x`.
        Some(rest) => {
            return rest.bytes().all(|byte| byte.is_ascii_hexdigit());
        }
        // What: `None` is the arm for no hex marker.
        // Why:  then the label is no number.
        None => return false,
    }
}

/// One based number read from its digits.
/// What:
///     `fn parse_based_number(digits: &str, base: u64) -> Option<u64>`
///     reads every digit in the given base and answers nothing on a bad digit
///     or an overflowing value.
///     Its sibling is `u64::from_str_radix`,
///     which takes no empty digit list,
/// while `0x` reads as zero here.
/// Why:
///     An IPv4 part is a number in base 10,
/// 8 or 16,
///     and the URL standard reads an empty hex list as zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseBasedNumber(digits: string, base: number): number | undefined { ... }
/// ```
fn parse_based_number(
    digits: &str,
    base: u64,
) -> Option<u64> {
    // What: `0` is the value built so far.
    // Why:  each digit multiplies it by the base and adds itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let value = 0;
    // ```
    let mut value: u64 = 0;
    // What: `.bytes()` walks each digit byte in order.
    // Why:  the digit value depends on the chosen base.
    for byte in digits.bytes() {
        // What: `hex_value_of(byte)` gives the digit's value, if it is a hex digit.
        // Why:  decimal and octal digits are a part of the hex digits.
        let digit: u64 = match hex_value_of(byte) {
            // What: `Some(value)` unwraps the digit's value.
            // Why:  it must also be below the chosen base.
            Some(value) => value as u64,
            // What: `None` is the arm for a byte that is no digit at all.
            // Why:  an invalid digit makes the number unreadable.
            None => return None,
        };
        // What: `digit >= base` names a digit outside the chosen base.
        // Why:  such a digit cannot stand in that base.
        if digit >= base {
            return None;
        }
        // What: `value.checked_mul(base)?.checked_add(digit)?` multiplies and adds,
        //       answering nothing when the value overflows.
        // Why:  an overflowing part is refused by the URL standard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // value = value * base + digit;
        // ```
        value = value.checked_mul(base)?.checked_add(digit)?;
    }
    // What: `return Some(value)` answers the number the digits spell.
    // Why:  the IPv4 parser then range-checks it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return Some(value);
}

/// One label of an IPv4 address as the URL standard reads a number.
/// What:
///     `fn ipv4_number_of(label: &str) -> Option<u64>` answers the number
///     of a decimal,
/// octal (leading zero) or hexadecimal (`0x`) label,
///     and nothing when a digit is invalid or the value overflows.
///     Its sibling is a decimal-only parse,
///     which would read `0177` as one hundred seventy-seven rather than one hundred twenty-seven.
/// Why:
///     The URL standard reads each IPv4 part this way,
///     so `https://0177.0.0.01` becomes `https://127.0.0.1`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ipv4NumberOf(label: string): number | undefined { ... }
/// ```
fn ipv4_number_of(label: &str) -> Option<u64> {
    // What: `label.is_empty()` is true for a part with no digit.
    // Why:  an empty part makes the whole IPv4 address invalid.
    if label.is_empty() {
        return None;
    }
    // What: `strip_prefix("0x").or_else(...)` reads the hex marker.
    // Why:  a tested hex marker chooses base 16.
    let hex: Option<&str> = label
        .strip_prefix("0x")
        .or_else(|| label.strip_prefix("0X"));
    // What: `match hex` chooses the base by the marker.
    // Why:  each base parses its own digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hex !== undefined) return parseBase(hex, 16, '');
    // if (label.startsWith('0') && label.length > 1) return parseBase(label.slice(1), 8, '');
    // return parseBase(label, 10, '');
    // ```
    return match hex {
        // What: `Some(digits)` unwraps the digits after `0x`.
        // Why:  they are read in base 16.
        Some(digits) => parse_based_number(digits, 16),
        // What: `None` is the arm for no hex marker.
        // Why:  a leading zero then chooses base 8, else base 10.
        None => {
            if label.starts_with('0') && label.len() > 1 {
                return parse_based_number(&label[1..], 8);
            }
            return parse_based_number(label, 10);
        }
    };
}

/// One IPv4 address written as four decimal bytes.
/// What:
///     `fn parse_ipv4(domain: &str) -> Option<String>` reads one to four
///     dot-separated parts,
/// the last filling the remaining bytes,
///     and answers the dotted decimal address,
/// or nothing when a part is
///     out of range or there are too many parts.
///     Its sibling is the host name that stands unchanged,
///     which is what a domain not ending in a number becomes.
/// Why:
///     The URL standard rewrites such a host to its four bytes,
///     so `https://1.2.3` becomes `https://1.2.0.3`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseIpv4(domain: string): string | undefined { ... }
/// ```
fn parse_ipv4(domain: &str) -> Option<String> {
    // What: `.split('.')` cuts the domain into its parts.
    // Why:  each part is one number of the address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = domain.split('.');
    // ```
    let mut parts: Vec<&str> = domain.split('.').collect();
    // What: `parts.last() == Some(&"")` names a trailing empty part.
    // Why:  a trailing dot is ignored before the parts are read.
    if parts.last() == Some(&"") {
        // What: `.pop()` removes the trailing empty part.
        // Why:  the address's last part stands before it.
        parts.pop();
    }
    // What: `parts.len() > 4` names too many parts for four bytes.
    // Why:  an IPv4 address has at most four parts.
    if parts.len() > 4 || parts.is_empty() {
        return None;
    }
    // What: `Vec::new()` is an owned list of the part numbers holding nothing yet.
    // Why:  the numbers are range-checked after every part is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numbers = [];
    // ```
    let mut numbers: Vec<u64> = Vec::new();
    // What: `.iter()` borrows each part in order.
    // Why:  each part becomes one number.
    for part in parts.iter() {
        // What: `ipv4_number_of(part)` reads the part's number.
        // Why:  a bad digit or overflow refuses the address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const n = ipv4NumberOf(part); if (n === undefined) return undefined;
        // ```
        let number: u64 = match ipv4_number_of(part) {
            // What: `Some(value)` unwraps the part's number.
            // Why:  the address's bytes are built from it.
            Some(value) => value,
            // What: `None` is the arm for an unreadable part.
            // Why:  the whole address is then refused.
            None => return None,
        };
        numbers.push(number);
    }
    // What: `numbers.len() - 1` is the number of parts before the last.
    // Why:  every one of them must fit in one byte.
    let before_last: usize = numbers.len() - 1;
    // What: `0..before_last` walks each part before the last.
    // Why:  each of those parts is one byte of the address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < numbers.length - 1; i++) if (numbers[i] > 255) return undefined;
    // ```
    for index in 0..before_last {
        if numbers[index] > 255 {
            return None;
        }
    }
    // What: `256u64.pow(5 - parts.len() as u32)` is the largest value the last part may take, exclusive.
    // Why:  the last part fills every byte after the earlier parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limit = 256 ** (5 - numbers.length);
    // ```
    let limit: u64 = 256u64.pow(5 - parts.len() as u32);
    // What: `numbers[before_last] >= limit` names a last part that runs past its bytes.
    // Why:  such an address cannot be written as four bytes.
    if numbers[before_last] >= limit {
        return None;
    }
    // What: `numbers[before_last]` starts the whole address value.
    // Why:  each earlier part adds its byte at its place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let address = numbers[numbers.length - 1];
    // ```
    let mut address: u64 = numbers[before_last];
    // What: `0..before_last` walks each part before the last.
    // Why:  each adds its byte shifted to its place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < numbers.length - 1; i++) address += numbers[i] * 256 ** (3 - i);
    // ```
    for index in 0..before_last {
        // What: `8 * (3 - index)` is the bit place of that part's byte.
        // Why:  the first part is the top byte of the address.
        address += numbers[index] << (8 * (3 - index));
    }
    // What: `format!(...)` writes the four bytes as dotted decimal.
    // Why:  the URL standard writes an IPv4 host in this form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [address >>> 24, (address >>> 16) & 255, (address >>> 8) & 255, address & 255].join('.');
    // ```
    return Some(format!(
        "{}.{}.{}.{}",
        (address >> 24) & 255,
        (address >> 16) & 255,
        (address >> 8) & 255,
        address & 255
    ));
}

/// One embedded IPv4 address of an IPv6 address,
/// as its two 16-bit groups.
/// What:
///     `fn embedded_ipv4_groups(part: &str) -> Option<[u16; 2]>` reads four
///     decimal parts of at most 255 and combines them into two groups.
///     Its sibling is the host IPv4 writer,
///     which writes bytes as dotted decimal instead.
/// Why:
///     An IPv6 address may end in a dotted IPv4 address,
///     which the URL standard writes back as two hex groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function embeddedIpv4Groups(part: string): [number, number] | undefined { ... }
/// ```
fn embedded_ipv4_groups(part: &str) -> Option<[u16; 2]> {
    // What: `.split('.')` cuts the embedded address into its four parts.
    // Why:  an embedded IPv4 address has exactly four decimal parts.
    let parts: Vec<&str> = part.split('.').collect();
    // What: `parts.len() != 4` names a wrong part count.
    // Why:  an IPv6 embedded IPv4 address always has four parts.
    if parts.len() != 4 {
        return None;
    }
    // What: `[0u8; 4]` is four byte values, all zero before they are filled.
    // Why:  the address is written as two groups of two bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = [0, 0, 0, 0];
    // ```
    let mut bytes: [u8; 4] = [0; 4];
    // What: `.iter().enumerate()` gives each part and its place.
    // Why:  each part fills one byte of the address.
    for (index, text) in parts.iter().enumerate() {
        // What: `text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit())` rejects a part that is no decimal digits.
        // Why:  an embedded part is a decimal byte, not hex or octal.
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        // What: `text.parse::<u16>()` reads the part, answering a parse error on overflow.
        // Why:  a value above 255 is refused next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = Number(text);
        // ```
        let value: u16 = match text.parse::<u16>() {
            // What: `Ok(value)` unwraps the parsed number.
            // Why:  it must fit one byte.
            Ok(value) => value,
            // What: `Err(_)` is the arm for a number too large to parse.
            // Why:  no byte can hold it.
            Err(_error) => return None,
        };
        // What: `value > 255` names a byte out of range.
        // Why:  each part of an IPv4 address is one byte.
        if value > 255 {
            return None;
        }
        // What: `value as u8` stores the byte at its place.
        // Why:  the two groups combine pairs of these bytes.
        bytes[index] = value as u8;
    }
    // What: `[u16::from(bytes[0]) << 8 | u16::from(bytes[1]), ...]` combines the four bytes into two groups.
    // Why:  an IPv6 address holds sixteen-bit groups.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [(bytes[0] << 8) | bytes[1], (bytes[2] << 8) | bytes[3]];
    // ```
    return Some([
        (u16::from(bytes[0]) << 8) | u16::from(bytes[1]),
        (u16::from(bytes[2]) << 8) | u16::from(bytes[3]),
    ]);
}

/// One side of an IPv6 address's colon-separated groups.
/// What:
///     `fn ipv6_groups_of(side: &str, may_end_in_ipv4: bool) -> Option<Vec<u16>>`
///     reads one to four hex digits per group,
///     and a final dotted IPv4 address when allowed.
///     Its sibling is a group list with no IPv4 ending,
///     which the right side of `::` still may have.
/// Why:
///     An IPv6 address is written as groups around an optional `::`,
///     with the last group possibly written as an IPv4 address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ipv6GroupsOf(side: string, mayEndInIpv4: boolean): number[] | undefined { ... }
/// ```
fn ipv6_groups_of(
    side: &str,
    may_end_in_ipv4: bool,
) -> Option<Vec<u16>> {
    // What: `side.is_empty()` is true for a side with no group.
    // Why:  an empty side stands beside `::` and adds no group.
    if side.is_empty() {
        // What: `return Some(Vec::new())` answers an empty group list.
        // Why:  the caller fills the missing groups with zeros.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [];
        // ```
        return Some(Vec::new());
    }
    // What: `.split(':')` cuts the side into its groups.
    // Why:  each group is read on its own.
    let parts: Vec<&str> = side.split(':').collect();
    // What: `Vec::new()` is the group list holding nothing yet.
    // Why:  each group is added in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const groups = [];
    // ```
    let mut groups: Vec<u16> = Vec::new();
    // What: `.iter().enumerate()` gives each group and its place.
    // Why:  only the last group may be written as an IPv4 address.
    for (index, part) in parts.iter().enumerate() {
        // What: `part.is_empty()` rejects an empty group.
        // Why:  an empty group only stands in `::`.
        if part.is_empty() {
            return None;
        }
        // What: `part.contains('.')` names a dotted IPv4 ending.
        // Why:  it is read as two groups, not as hex digits.
        if part.contains('.') {
            // What: `!may_end_in_ipv4 || index + 1 != parts.len()` rejects an IPv4 part that is not the last of the whole address.
            // Why:  an IPv6 address ends in an IPv4 address or does not hold one at all.
            if !may_end_in_ipv4 || index + 1 != parts.len() {
                return None;
            }
            // What: `embedded_ipv4_groups(part)` reads the two groups.
            // Why:  the IPv4 address is written as hex groups in the answer.
            let pair: [u16; 2] = match embedded_ipv4_groups(part) {
                // What: `Some(pair)` unwraps the two groups.
                // Why:  both join the group list.
                Some(pair) => pair,
                // What: `None` is the arm for an unreadable IPv4 part.
                // Why:  the whole IPv6 address is then refused.
                None => return None,
            };
            groups.push(pair[0]);
            groups.push(pair[1]);
            continue;
        }
        // What: `part.len() > 4` rejects a group longer than four hex digits.
        // Why:  one IPv6 group holds sixteen bits, four hex digits.
        if part.len() > 4 {
            return None;
        }
        // What: `u16::from_str_radix(part, 16)` reads the hex group.
        // Why:  a group is one sixteen-bit number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = parseInt(part, 16);
        // ```
        let value: u16 = match u16::from_str_radix(part, 16) {
            // What: `Ok(value)` unwraps the group's number.
            // Why:  it joins the group list.
            Ok(value) => value,
            // What: `Err(_)` is the arm for a non-hexadecimal group.
            // Why:  the whole IPv6 address is then refused.
            Err(_error) => return None,
        };
        groups.push(value);
    }
    // What: `return Some(groups)` answers the groups this side holds.
    // Why:  the caller places them around the compressed zero groups.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return groups;
    // ```
    return Some(groups);
}

/// One IPv6 address as eight sixteen-bit groups.
/// What:
///     `fn parse_ipv6(input: &str) -> Option<[u16; 8]>` reads an IPv6
///     address without its brackets,
/// with at most one `::`,
///     and answers nothing when the shape or a group is invalid.
///     Its sibling is the IPv4 address,
///     which has only four bytes and no compression.
/// Why:
///     A URL may name an IPv6 host in brackets,
///     and today's program rewrites it in its shortened form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseIpv6(input: string): number[] | undefined { ... }
/// ```
fn parse_ipv6(input: &str) -> Option<[u16; 8]> {
    // What: `input.is_empty()` is true for no address at all.
    // Why:  empty brackets name no host.
    if input.is_empty() {
        return None;
    }
    // What: `input.contains('%')` names a zone identifier.
    // Why:  the URL standard refuses a zone identifier in a host.
    if input.contains('%') {
        return None;
    }
    // What: `input.split_once("::")` splits the address at its compression mark.
    // Why:  at most one `::` may stand in an IPv6 address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pieces = input.split('::');
    // ```
    let (left_text, right_text, compressed): (&str, &str, bool) =
        match input.split_once("::") {
            // What: `Some((left, right))` unwraps the two sides of the mark.
            // Why:  a second `::` on the right side is refused next.
            Some((left, right)) => {
                // What: `right.contains("::")` names a second compression mark.
                // Why:  an IPv6 address has at most one.
                if right.contains("::") {
                    return None;
                }
                (left, right, true)
            }
            // What: `None` is the arm for no compression mark.
            // Why:  then the whole address is the left side.
            None => (input, "", false),
        };
    // What: `ipv6_groups_of(left_text, !compressed)` reads the left side, allowing an IPv4 ending only without compression.
    // Why:  the whole address may end in IPv4 only when its last part is on the left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = ipv6GroupsOf(leftText, !compressed);
    // ```
    let left: Vec<u16> = match ipv6_groups_of(left_text, !compressed) {
        // What: `Some(groups)` unwraps the left groups.
        // Why:  they fill the address from the start.
        Some(groups) => groups,
        // What: `None` is the arm for an unreadable left side.
        // Why:  the whole address is then refused.
        None => return None,
    };
    // What: `ipv6_groups_of(right_text, true)` reads the right side.
    // Why:  the right side ends the whole address, so it may end in IPv4.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const right = ipv6GroupsOf(rightText, true);
    // ```
    let right: Vec<u16> = match ipv6_groups_of(right_text, true) {
        // What: `Some(groups)` unwraps the right groups.
        // Why:  they fill the address from the end.
        Some(groups) => groups,
        // What: `None` is the arm for an unreadable right side.
        // Why:  the whole address is then refused.
        None => return None,
    };
    // What: `left.len() + right.len()` is the count of written groups.
    // Why:  the size decides whether the groups can fill eight places.
    let written: usize = left.len() + right.len();
    // What: `if compressed { written >= 8 } else { written != 8 }` names a wrong count.
    // Why:  `::` stands for at least one zero group, so a compressed address writes at most seven groups.
    if (compressed && written >= 8) || (!compressed && written != 8) {
        return None;
    }
    // What: `[0u16; 8]` is eight zero groups before they are filled.
    // Why:  the missing groups of `::` are zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const groups = [0, 0, 0, 0, 0, 0, 0, 0];
    // ```
    let mut groups: [u16; 8] = [0; 8];
    // What: `groups[..left.len()].copy_from_slice(left.as_slice())` fills from the start.
    // Why:  the left side stands at the address's beginning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < left.length; i++) groups[i] = left[i];
    // ```
    groups[..left.len()].copy_from_slice(left.as_slice());
    // What: `8 - right.len()` is where the right side starts.
    // Why:  the right side stands at the address's end.
    let right_start: usize = 8 - right.len();
    // What: `groups[right_start..].copy_from_slice(right.as_slice())` fills to the end.
    // Why:  the right side stands at the address's beginning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < right.length; i++) groups[8 - right.length + i] = right[i];
    // ```
    groups[right_start..].copy_from_slice(right.as_slice());
    // What: `return Some(groups)` answers the eight groups.
    // Why:  the host writer shortens the longest zero run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return groups;
    // ```
    return Some(groups);
}

/// One IPv6 address written in its shortest form,
/// without brackets.
/// What:
///     `fn format_ipv6(groups: &[u16; 8]) -> String` writes lowercase hex groups,
///     replaces the longest run of at least two zero groups with `::`,
///     and writes `::` for all zeros.
///     Its sibling is the full eight-group form,
///     which the URL standard shortens before writing it.
/// Why:
///     The URL standard writes an IPv6 host in this shortened form,
///     so `https://[0:0:0:0:0:0:0:1]` becomes `https://[::1]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatIpv6(groups: number[]): string { ... }
/// ```
fn format_ipv6(groups: &[u16; 8]) -> String {
    // What: `0` is the zero run's longest known length.
    // Why:  only a run of at least two zeros is shortened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bestLength = 0;
    // ```
    let mut best_length: usize = 0;
    // What: `0` is where the longest run starts.
    // Why:  a run is written as `::` at that place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bestStart = 0;
    // ```
    let mut best_start: usize = 0;
    // What: `0` is the place the scan stands at.
    // Why:  the scan reads each run of zero groups.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0;
    // ```
    let mut index: usize = 0;
    // What: `while index < 8` scans every place.
    // Why:  each run of zero groups is measured once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (index < 8) { ... }
    // ```
    while index < 8 {
        // What: `groups[index] != 0` moves past a non-zero group.
        // Why:  a run of zeros starts only at a zero group.
        if groups[index] != 0 {
            index += 1;
            continue;
        }
        // What: `0` is the length of the run being measured.
        // Why:  the loop below counts its zero groups.
        let mut run: usize = 0;
        // What: `while index + run < 8 && groups[index + run] == 0` counts the run.
        // Why:  the run's length decides whether it is the longest.
        while index + run < 8 && groups[index + run] == 0 {
            run += 1;
        }
        // What: `run > best_length` keeps the longest run, the leftmost on a tie.
        // Why:  the URL standard shortens the longest run, the first when tied.
        if run > best_length {
            best_start = index;
            best_length = run;
        }
        index += run;
    }
    // What: `best_length >= 2` decides whether any run is written as `::`.
    // Why:  a single zero group stays written out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compress = bestLength >= 2;
    // ```
    let compress: bool = best_length >= 2;
    // What: `String::new()` is the owned output holding nothing yet.
    // Why:  the groups are added one by one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output = '';
    // ```
    let mut output: String = String::new();
    // What: `0` is the place the writer stands at.
    // Why:  the compressed run moves it past its zero groups.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let at = 0;
    // ```
    let mut at: usize = 0;
    // What: `while at < 8` writes every group or the compressed run.
    // Why:  each group is written in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (at < 8) { ... }
    // ```
    while at < 8 {
        // What: `compress && at == best_start` names the compressed run.
        // Why:  the run is written as `::` once.
        if compress && at == best_start {
            output.push_str("::");
            at += best_length;
            continue;
        }
        // What: `!output.is_empty() && !output.ends_with(':')` needs a colon before the next group.
        // Why:  after `::` the colons are already there.
        if !output.is_empty() && !output.ends_with(':') {
            output.push(':');
        }
        // What: `format!("{:x}", groups[at])` writes the group in lowercase hex.
        // Why:  the URL standard writes IPv6 groups in lowercase hexadecimal.
        output.push_str(format!("{:x}", groups[at]).as_str());
        at += 1;
    }
    // What: `return output` answers the shortened address.
    // Why:  the host is written inside brackets from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output;
    // ```
    return output;
}

/// One special-scheme host written as the URL standard writes it.
/// What:
///     `fn parse_special_host(raw: &str) -> Option<String>` percent-decodes
///     the host,
/// applies the host rules,
/// writes it through `idna_to_ascii`,
///     and reads it as IPv4 when it ends in a number.
///     Its sibling is `parse_opaque_host`,
///     which keeps an ssh or git host as given.
/// Why:
///     An http or https host is lowercased,
/// punycoded and IPv4-normalized
///     before today's program writes the URL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSpecialHost(raw: string): string | undefined { ... }
/// ```
fn parse_special_host(raw: &str) -> Option<String> {
    // What: `percent_decode_host(raw)` decodes the host's escapes.
    // Why:  the URL standard reads a decoded host, and a bad escape refuses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded = percentDecodeHost(raw); if (decoded === undefined) return undefined;
    // ```
    let decoded: Vec<u8> = match percent_decode_host(raw) {
        // What: `Some(bytes)` unwraps the decoded bytes.
        // Why:  their characters are checked next.
        Some(bytes) => bytes,
        // What: `None` is the arm for a bad percent escape.
        // Why:  such a host is refused.
        None => return None,
    };
    // What: `.iter()` walks each decoded byte.
    // Why:  a forbidden byte refuses the host.
    for byte in decoded.iter() {
        // What: `is_forbidden_host_code_point(*byte)` tests one byte.
        // Why:  the URL standard refuses a host holding any forbidden code point.
        if is_forbidden_host_code_point(*byte) {
            return None;
        }
    }
    // What: `String::from_utf8_lossy(decoded.as_slice())` reads the bytes as text,
    //       replacing a bad byte with the replacement character.
    // Why:  the URL standard decodes a host as UTF-8 without failing on a bad byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = new TextDecoder().decode(decoded);
    // ```
    let text: String = String::from_utf8_lossy(decoded.as_slice()).into_owned();
    // What: `idna_to_ascii(text.as_str())` writes the domain as the URL standard writes it.
    // Why:  lowercase letters, punycode labels and IPv4 follow from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const domain = toASCII(text);
    // ```
    let domain: String = idna_to_ascii(text.as_str());
    // What: `ends_in_number(domain.as_str())` decides whether the host is IPv4.
    // Why:  the URL standard parses such a host as four bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (endsInNumber(domain)) return parseIpv4(domain);
    // ```
    if ends_in_number(domain.as_str()) {
        // What: `parse_ipv4(domain.as_str())` answers the dotted address or nothing.
        // Why:  a host ending in a number that is no IPv4 address is refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return parseIpv4(domain);
        // ```
        return parse_ipv4(domain.as_str());
    }
    // What: `return Some(domain)` answers the host name.
    // Why:  the caller writes it as the URL's authority.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return domain;
    // ```
    return Some(domain);
}

/// One ssh or git host written as the URL standard writes an opaque host.
/// What:
///     `fn parse_opaque_host(raw: &str) -> Option<String>` refuses forbidden
///     host characters,
///     keeps ASCII characters as given,
///     and percent-encodes every control character and every character above 126.
///     Its sibling is `parse_special_host`,
///     which lowercases and punycodes an http or https host.
/// Why:
///     An ssh or git scheme has an opaque host,
///     which keeps its case and writes non-ASCII as percent escapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOpaqueHost(raw: string): string | undefined { ... }
/// ```
fn parse_opaque_host(raw: &str) -> Option<String> {
    // What: `String::new()` is the owned output holding nothing yet.
    // Why:  each character of the host is copied or escaped into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output = '';
    // ```
    let mut output: String = String::new();
    // What: `.chars()` walks each whole character of the host.
    // Why:  a character above 126 is percent-encoded as its UTF-8 bytes.
    for character in raw.chars() {
        // What: `character.is_ascii()` and `is_forbidden_host_code_point(character as u8)` test a forbidden ASCII character.
        // Why:  the URL standard refuses a host holding one.
        if character.is_ascii() && is_forbidden_host_code_point(character as u8) {
            return None;
        }
        // What: `(character as u32) < 0x20 || (character as u32) > 0x7E` names a control or non-ASCII character.
        // Why:  an opaque host percent-encodes those code points.
        if (character as u32) < 0x20 || (character as u32) > 0x7E {
            // What: `character.to_string().into_bytes()` gives the character's UTF-8 bytes.
            // Why:  each byte is written as a percent escape.
            for byte in character.to_string().into_bytes() {
                // What: `format!("%{byte:02X}")` writes one uppercase percent escape.
                // Why:  the URL standard writes escapes in uppercase hexadecimal.
                output.push_str(format!("%{byte:02X}").as_str());
            }
            continue;
        }
        // What: `output.push(character)` keeps a permitted ASCII character as given.
        // Why:  an opaque host keeps its characters, including uppercase.
        output.push(character);
    }
    // What: `return Some(output)` answers the opaque host.
    // Why:  the caller writes it as the rewritten URL's authority.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output;
    // ```
    return Some(output);
}

/// One port number as the URL standard reads it.
/// What:
///     `fn parse_port(raw: &str) -> Option<Option<u16>>` answers no port
///     for empty text,
/// a number from 0 to 65535 for digits,
///     and nothing for any other text or a number above 65535.
///     Its sibling is the host's own `Option`,
///     which says whether a port stood at all.
/// Why:
///     A colon may name a port after a host,
///     and today's program refuses a bad port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsePort(raw: string): number | null | undefined { ... }
/// ```
fn parse_port(raw: &str) -> Option<Option<u16>> {
    // What: `raw.is_empty()` is true for a colon with no digits after it.
    // Why:  an empty port is the scheme's default port.
    if raw.is_empty() {
        // What: `return Some(None)` answers that no port number stood.
        // Why:  the caller then uses the scheme's default.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return Some(None);
    }
    // What: `!raw.bytes().all(|b| b.is_ascii_digit())` rejects non-digit port text.
    // Why:  a port is decimal digits only.
    if !raw.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    // What: `raw.parse::<u32>()` reads the number, failing on overflow.
    // Why:  a value above 65535 is refused next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = Number(raw);
    // ```
    let value: u32 = match raw.parse::<u32>() {
        // What: `Ok(value)` unwraps the number.
        // Why:  it must fit a port.
        Ok(value) => value,
        // What: `Err(_)` is the arm for text too large to parse.
        // Why:  such a port is refused.
        Err(_error) => return None,
    };
    // What: `value > 65535` names a port above the sixteen-bit limit.
    // Why:  a port number holds sixteen bits.
    if value > 65535 {
        return None;
    }
    // What: `return Some(Some(value as u16))` answers the port number.
    // Why:  the caller writes it when it is not the scheme's default.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return Some(Some(value as u16));
}

/// One authority's host and optional port.
/// What:
///     `Authority` owns the host as the URL writes it (with brackets
///     around an IPv6 address) and the port number when one stood.
///     Its siblings are a joined string,
///     which would lose whether a port stood,
/// and a host alone.
/// Why:
///     An http or https URL writes the port after the host unless it is
///     the scheme's default,
/// while ssh and git drop it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Authority = { host: string; port?: number };
/// ```
pub(super) struct Authority {
    /// What:
    ///     `host` owns the host text,
    ///     with brackets around an IPv6 address.
    ///     Its sibling is the bare IPv6 text without brackets,
    ///     which the URL's serialization puts inside brackets.
    /// Why:
    ///     The rewritten URL stands its authority from this host.
    host: String,
    /// What:
    ///     `port` is the port number when the authority named one.
    ///     Its sibling is nothing,
    ///     which means the scheme's default port.
    /// Why:
    ///     A non-default port of an http or https URL stays written.
    port: Option<u16>,
}

impl Authority {
    /// The host text as the URL writes it.
    /// What:
    ///     `fn host(&self) -> &str` borrows the host,
    /// with brackets around an IPv6 address.
    ///     Its sibling is the bare IPv6 text,
    ///     which the URL's serialization puts inside brackets.
    /// Why:
    ///     The caller refuses an empty host and writes the rest around it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // parsed.hostname
    /// ```
    pub(super) fn host(&self) -> &str {
        // What: `&self.host` borrows the owned host text.
        // Why:  the caller only reads and emptiness-checks it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.host;
        // ```
        return &self.host;
    }

    /// The authority text today's program writes for a rewritten URL.
    /// What:
    ///     `fn authority_for(&self, is_http: bool, special: bool) -> String`
    ///     answers the host alone for an ssh or git scheme,
    ///     the host with its port for an http or https port that is not its scheme's default,
    ///     and the host alone when no port stood or it is the default.
    ///     Its sibling is the host with its port always,
    ///     which would keep an ssh port today's program drops.
    /// Why:
    ///     An ssh or git port is dropped with the rewrite,
    ///     an http or https default port is dropped by the URL standard,
    ///     and any other http or https port stays.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const authority = isHttp ? parsed.host : parsed.hostname;
    /// ```
    pub(super) fn authority_for(
        &self,
        is_http: bool,
        special: bool,
    ) -> String {
        // What: `!special` is true for an ssh or git scheme.
        // Why:  its port is dropped with the rewrite, as today's program drops it.
        if !special {
            // What: `.clone()` copies the borrowed host into an owned `String`.
            // Why:  the answer must outlive this authority.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return parsed.hostname;
            // ```
            return self.host.clone();
        }
        // What: `default_port` is 80 for http and 443 for https.
        // Why:  a port equal to its scheme's default is not written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const defaultPort = isHttp ? 80 : 443;
        // ```
        let default_port: u16 = if is_http { 80 } else { 443 };
        // What: `match self.port` reads the port the authority named.
        // Why:  only a non-default port stands in the rewritten URL.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (port === undefined || port === defaultPort) return parsed.hostname;
        // return parsed.host;
        // ```
        return match self.port {
            // What: `Some(port)` unwraps a named port.
            // Why:  it stands written unless it is its scheme's default.
            Some(port) => {
                if port == default_port {
                    self.host.clone()
                } else {
                    format!("{}:{port}", self.host)
                }
            }
            // What: `None` is the arm for no named port.
            // Why:  the host alone stands in the rewritten URL.
            None => self.host.clone(),
        };
    }
}

/// Parses one authority after any account text was dropped.
/// What:
///     `fn parse_authority(authority: &str, special: bool) -> Option<Authority>`
///     splits the host and port,
/// reads an IPv6 address in brackets,
///     and reads the host as either a special or an opaque host.
///     Its sibling is reading a host alone,
///     which would not handle the port a configured URL may carry.
/// Why:
///     Both remote URL forms may name a port after the host,
///     and today's program drops an ssh or git port while keeping an
///     http or https one that is not its scheme's default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseAuthority(authority: string, special: boolean): Authority | undefined { ... }
/// ```
pub(super) fn parse_authority(
    authority: &str,
    special: bool,
) -> Option<Authority> {
    // What: `authority.starts_with('[')` names an IPv6 host in brackets.
    // Why:  brackets let its colons stand apart from the port's colon.
    if authority.starts_with('[') {
        // What: `authority.find(']')` is the place of the closing bracket.
        // Why:  the host text stands between the brackets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const close = authority.indexOf(']');
        // ```
        let close: usize = match authority.find(']') {
            // What: `Some(index)` unwraps the closing bracket's place.
            // Why:  the bracketed text ends there.
            Some(index) => index,
            // What: `None` is the arm for an opening bracket with no close.
            // Why:  such an authority is refused.
            None => return None,
        };
        // What: `&authority[1..close]` borrows the address inside the brackets.
        // Why:  the IPv6 parser reads the address without its brackets.
        let inside: &str = &authority[1..close];
        // What: `&authority[close + 1..]` borrows the text after the brackets.
        // Why:  it is empty or a colon and the port.
        let after: &str = &authority[close + 1..];
        // What: `after` is read as no port when empty, or a colon and digits.
        // Why:  text that is neither makes the authority invalid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let port = undefined;
        // if (after !== '') { if (!after.startsWith(':')) return undefined; port = parsePort(after.slice(1)); ... }
        // ```
        let port: Option<u16> = if after.is_empty() {
            None
        } else {
            // What: `after.strip_prefix(':')` reads the port's colon.
            // Why:  only a colon may follow the closing bracket.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const digits = after.slice(1);
            // ```
            let digits: &str = match after.strip_prefix(':') {
                // What: `Some(rest)` unwraps the text after the colon.
                // Why:  the port parser reads it.
                Some(rest) => rest,
                // What: `None` is the arm for text that is no port colon.
                // Why:  such an authority is refused.
                None => return None,
            };
            // What: `parse_port(digits)` reads the port or refuses it.
            // Why:  a bad port refuses the URL.
            match parse_port(digits) {
                // What: `Some(parsed)` unwraps the port answer.
                // Why:  it is the authority's port.
                Some(parsed) => parsed,
                // What: `None` is the arm for a bad port.
                // Why:  the whole URL is then refused.
                None => return None,
            }
        };
        // What: `parse_ipv6(inside)` reads the bracketed address.
        // Why:  the URL standard refuses a bad IPv6 address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const groups = parseIpv6(inside); if (groups === undefined) return undefined;
        // ```
        let groups: [u16; 8] = match parse_ipv6(inside) {
            // What: `Some(groups)` unwraps the eight groups.
            // Why:  the host is written from them.
            Some(groups) => groups,
            // What: `None` is the arm for a bad IPv6 address.
            // Why:  the whole URL is then refused.
            None => return None,
        };
        // What: `format!("[{}]", format_ipv6(&groups))` writes the bracketed host.
        // Why:  the rewritten URL keeps the brackets around an IPv6 address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { host: `[${formatIpv6(groups)}]`, port };
        // ```
        return Some(Authority {
            host: format!("[{}]", format_ipv6(&groups)),
            port,
        });
    }
    // What: `authority.split_once(':')` splits the host from the port at the first colon.
    // Why:  a host without brackets holds no colon.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const colon = authority.indexOf(':');
    // ```
    let (host_text, port_text): (&str, Option<&str>) =
        match authority.split_once(':') {
            // What: `Some((host, digits))` unwraps the host and the text after the colon.
            // Why:  the port parser reads the text after the colon.
            Some((host, digits)) => (host, Some(digits)),
            // What: `None` is the arm for an authority with no colon.
            // Why:  then the whole authority is the host and no port stood.
            None => (authority, None),
        };
    // What: `host_text.is_empty()` is true for an authority with no host.
    // Why:  no host names no machine to fetch from.
    if host_text.is_empty() {
        return None;
    }
    // What: `port_text` is read as no port when none stood, else its digits.
    // Why:  a bad port refuses the URL.
    let port: Option<u16> = match port_text {
        // What: `Some(digits)` unwraps the text after the colon.
        // Why:  the port parser reads it.
        Some(digits) => match parse_port(digits) {
            // What: `Some(parsed)` unwraps the port answer.
            // Why:  it is the authority's port.
            Some(parsed) => parsed,
            // What: `None` is the arm for a bad port.
            // Why:  the whole URL is then refused.
            None => return None,
        },
        // What: `None` is the arm for no port colon.
        // Why:  then the authority names no port.
        None => None,
    };
    // What: `special` chooses the host parser.
    // Why:  an http or https host is lowercased and punycoded,
    //       while an ssh or git host is opaque.
    let host: String = if special {
        match parse_special_host(host_text) {
            // What: `Some(host)` unwraps the special host.
            // Why:  the URL writes it as its host.
            Some(host) => host,
            // What: `None` is the arm for a refused host.
            // Why:  the whole URL is then refused.
            None => return None,
        }
    } else {
        match parse_opaque_host(host_text) {
            // What: `Some(host)` unwraps the opaque host.
            // Why:  the URL writes it as its host.
            Some(host) => host,
            // What: `None` is the arm for a refused host.
            // Why:  the whole URL is then refused.
            None => return None,
        }
    };
    // What: `host.is_empty()` is true when the host text came out empty.
    // Why:  no host names no machine to fetch from.
    if host.is_empty() {
        return None;
    }
    // What: `return Some(Authority { host, port })` answers the host and port.
    // Why:  the caller writes the authority and path into the URL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { host, port };
    // ```
    return Some(Authority {
        host,
        port,
    });
}
