//! Exact file names for the two cache files of one installation.

/// Import the operating-system string type for exact name parsing.
/// What:
///     `OsStr` is the borrowed operating-system file-name type,
///     which may hold non-UTF-8 bytes on Unix.
/// Why:
///     Directory listings hand out `OsStr`,
///     and parsing must refuse a non-UTF-8 name without panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node file names are strings or byte buffers depending on platform.
/// ```
use std::ffi::OsStr;

/// Import the parsed-name and file-kind types.
/// What:
///     `FileKind` and `ParsedFileName` are the values the two functions produce and accept.
/// Why:
///     The name format belongs to this module while its types live with the other plain types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileKind, ParsedFileName } from "./types";
/// ```
use super::types::{
    FileKind,
    ParsedFileName,
};

/// Width of one number in a file name:
/// sixteen lowercase hexadecimal digits.
const NUMBER_HEX_DIGITS: usize = 16;

/// What:
///     `pub fn file_name(...) -> String` builds the exact final name of one cache file.
/// Why:
///     Both apps must produce the same spelling,
///     and a sync conflict copy has a different spelling that the parser refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileName(kind: FileKind, installationNumber: bigint, fileNumber: bigint): string {
///   return `${kind === "facts" ? "facts" : "listening"}-${hex16(installationNumber)}-${hex16(fileNumber)}`;
/// }
/// ```
pub fn file_name(
    kind: FileKind,
    installation_number: u64,
    file_number: u64,
) -> String {
    // What:     `let token = match kind { ... }`. Pick the lower-case kind word.
    // Why:      The token is the first hyphen-separated field the parser checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const token = kind === "facts" ? "facts" : "listening";
    // ```
    let token = match kind {
        FileKind::Facts => "facts",
        FileKind::ListeningState => "listening",
    };
    // What:     `format!("{token}-{installation_number:016x}-{file_number:016x}")`. Tail -> return.
    // Why:      Fixed-width lowercase hex makes each name exact and sortable by file number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${token}-${installationNumber.toString(16).padStart(16, "0")}-${fileNumber.toString(16).padStart(16, "0")}`;
    // ```
    return format!("{token}-{installation_number:016x}-{file_number:016x}");
}

/// What:
///     `pub fn parse_file_name(name: &OsStr) -> Option<ParsedFileName>` reads an exact final name.
/// Why:
///     Names from a sync conflict copy,
///     a temporary write,
///     or another program fail the exact check and are ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseFileName(name: OsStr): ParsedFileName | undefined { ... }
/// ```
pub fn parse_file_name(name: &OsStr) -> Option<ParsedFileName> {
    // What:     `let text = name.to_str()?`. Refuse non-UTF-8 names.
    // Why:      Every valid name is ASCII,
    //           so a non-UTF-8 name cannot be of the exact form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = toUtf8OrUndefined(name);
    // if (text === undefined) return undefined;
    // ```
    let text = name.to_str()?;
    // What:     `let mut parts = text.split('-')`. Split on the two separators.
    // Why:      The form has exactly three fields and no other hyphen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = text.split("-");
    // ```
    let mut parts = text.split('-');
    let kind_token = parts.next()?;
    let installation_text = parts.next()?;
    let number_text = parts.next()?;
    // What:     Reject a fourth field or a missing one.
    // Why:      Extra hyphens are not part of the exact form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parts.length !== 0) return undefined;
    // ```
    if parts.next().is_some() {
        return None;
    }
    // What:     `let kind = match kind_token { ... }`. Accept only the two exact tokens.
    // Why:      Any other word names no cache file this module owns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = kindToken === "facts" ? "facts" : kindToken === "listening" ? "listeningState" : undefined;
    // ```
    let kind = match kind_token {
        "facts" => FileKind::Facts,
        "listening" => FileKind::ListeningState,
        _ => return None,
    };
    // What:     Parse both fixed-width lowercase hex fields.
    // Why:      Width and case are part of the exact form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const installationNumber = parseHex16(installationText);
    // const fileNumber = parseHex16(numberText);
    // if (installationNumber === undefined || fileNumber === undefined) return undefined;
    // ```
    let installation_number = parse_hex16(installation_text)?;
    let file_number = parse_hex16(number_text)?;
    // What:     `Some(ParsedFileName { ... })`. Tail -> return.
    // Why:      Hand every parsed field to the caller in one result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind, installationNumber, fileNumber };
    // ```
    return Some(ParsedFileName {
        kind,
        installation_number,
        file_number,
    });
}

/// What:
///     `fn parse_hex16(text: &str) -> Option<u64>` reads exactly sixteen lowercase hex digits.
/// Why:
///     Fixed width and lower case reject uppercase,
///     short,
///     and decorated numbers such as a sync suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseHex16(text: string): bigint | undefined { ... }
/// ```
fn parse_hex16(text: &str) -> Option<u64> {
    // What:     `let bytes = text.as_bytes()`. Check the byte width first.
    // Why:      Valid digits are ASCII,
    //           so a byte-width check is exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = utf8(text);
    // if (bytes.length !== 16) return undefined;
    // ```
    let bytes = text.as_bytes();
    if bytes.len() != NUMBER_HEX_DIGITS {
        return None;
    }
    // What:     `let mut value = 0_u64`. Accumulate the sixteen nibbles.
    // Why:      Sixteen hex digits fill a `u64` exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let value = 0n;
    // ```
    let mut value: u64 = 0;
    for &byte in bytes {
        // What:     Accept only `0-9` and `a-f`.
        // Why:      Uppercase and other characters are not of the exact form.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const digit = byte >= 0x30 && byte <= 0x39 ? byte - 0x30 : byte >= 0x61 && byte <= 0x66 ? byte - 0x61 + 10 : undefined;
        // ```
        let digit = match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            _ => return None,
        };
        // What:     Shift the accumulator and add this digit.
        // Why:      Each byte is one base-16 place from most to least significant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // value = (value << 4n) | BigInt(digit);
        // ```
        value = (value << 4) | u64::from(digit);
    }
    // What:     `Some(value)`. Tail -> return.
    // Why:      All sixteen digits were valid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return Some(value);
}
