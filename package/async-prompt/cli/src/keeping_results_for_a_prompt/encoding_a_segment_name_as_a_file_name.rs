//! What:
//! Turns a segment name from the configuration into path parts that stay inside the results folder,
//! and turns those path parts back into the segment name.
//! Why:
//! A segment name can hold `..`,
//! a slash,
//! control characters or more bytes than one file name may,
//! so writing it directly could leave the folder or fail.
//! Every byte becomes two lowercase hexadecimal digits,
//! an `x` starts the encoded text so even an empty name has a component,
//! and long text is split into fixed-size components nested as folders.
//! No component can be `.`,
//! `..`,
//! empty or longer than one file name allows,
//! and the original name comes back exactly from the relative path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_results_for_a_prompt/encoding_a_segment_name_as_a_file_name.ts
//! function encodedFileNameParts(segmentName: string): string[];
//! function decodeSegmentNameFromRelativePath(relativePath: string): string | undefined;
//! ```

/// Import one piece of a path.
/// What:
/// `Component` is one step of a path as the standard library splits it:
/// a normal name,
/// a parent `..`,
/// the current folder `.`,
/// the root or a prefix.
/// Why:
/// Decoding must refuse a path that holds anything except ordinary name pieces,
/// so a crafted relative path cannot stand for a segment name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: split a path on '/' by hand.
/// ```
use std::path::Component;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Decoding reads a relative path handed in by the reader without taking ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// What:
/// The end of a result file's name.
/// `&str` is a borrowed text slice that lives for the whole run;
/// its sibling `String` would own a separate copy of the same fixed text.
/// Why:
/// A reader can tell a finished result file from a temporary file being written by this suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESULT_FILE_SUFFIX = '.result';
/// ```
pub const RESULT_FILE_SUFFIX: &str = ".result";

/// What:
/// The character that starts every encoded segment name.
/// Why:
/// It keeps even an empty name's encoded text nonempty,
/// so the file name is never `.` or `..` or empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENCODED_NAME_PREFIX = 'x';
/// ```
const ENCODED_NAME_PREFIX: &str = "x";

/// What:
/// How many hexadecimal digits encode one byte.
/// `usize` is what string lengths use;
/// its siblings `u32` and `u64` would need a conversion before comparing with a length.
/// Why:
/// Decoding checks that the hexadecimal text has whole bytes and steps over them two digits at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEX_DIGITS_PER_BYTE = 2;
/// ```
const HEX_DIGITS_PER_BYTE: usize = 2;

/// What:
/// The number base hexadecimal digits are read in.
/// `u32` is the type `u8::from_str_radix` takes for the base;
/// its siblings `usize` and `i32` would need a conversion first.
/// Why:
/// Reading each pair of hexadecimal digits names base sixteen once instead of writing a bare number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEXADECIMAL_RADIX = 16;
/// ```
const HEXADECIMAL_RADIX: u32 = 16;

/// What:
/// The most characters one path component of an encoded name holds.
/// `usize` is what string slicing uses;
/// its siblings `u32` and `u64` would need a conversion before slicing.
/// Why:
/// A component of this length plus the seven-character `.result` suffix still fits the 255-byte file name limit of the file systems this program runs on,
/// while longer names continue in nested folders instead of failing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_CHUNK_LENGTH = 200;
/// ```
const NAME_CHUNK_LENGTH: usize = 200;

/// What:
/// Encodes one segment name into the relative path parts that name its result file.
/// `Vec<String>` is a growable owned list of owned texts;
/// its siblings `&[String]` and `[String; N]` would borrow the list or fix its count at compile time.
/// Why:
/// The writer puts the earlier parts in folders and the last part in the result file's name,
/// so even a long or hostile segment name stays inside the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodedFileNameParts(segmentName: string): string[] {
///   const encoded = ENCODED_NAME_PREFIX + hexEncode(segmentName);
///   const parts: string[] = [];
///   for (let start = 0; start < encoded.length; start += NAME_CHUNK_LENGTH) {
///     parts.push(encoded.slice(start, start + NAME_CHUNK_LENGTH));
///   }
///   return parts;
/// }
/// ```
pub fn encoded_file_name_parts(segment_name: &str) -> Vec<String> {
    // What:
    // `String::new()` makes an empty owned text buffer.
    // `String` is growable and owned;
    // its sibling `&str` is a borrowed view and cannot be appended to.
    // Why:
    // The prefix and every encoded byte are put into this text before it is cut into parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let encoded = '';
    // ```
    let mut encoded: String = String::new();
    // `push_str(ENCODED_NAME_PREFIX)` appends the fixed starting letter.
    encoded.push_str(ENCODED_NAME_PREFIX);
    // `hex_encode` turns every byte of the segment name into two hexadecimal digits.
    let hex_text: String = hex_encode(segment_name);
    // `push_str(&hex_text)` appends the encoded digits; `&hex_text` lends them without moving the text.
    encoded.push_str(&hex_text);
    // `Vec::new()` makes an empty growable list for the path parts.
    let mut parts: Vec<String> = Vec::new();
    // `let mut start: usize = 0;` is the byte position where the next part begins.
    let mut start: usize = 0;
    // What:
    // `while start < encoded.len()` repeats while there are bytes left to cut into a part.
    // Why:
    // Each pass takes the next component of the encoded path until the whole text is covered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (start < encoded.length) { /* ... */ }
    // ```
    while start < encoded.len() {
        // `encoded.len() - start` is how many encoded bytes remain.
        let remaining: usize = encoded.len() - start;
        // `if remaining < NAME_CHUNK_LENGTH` picks the smaller of what remains and one component's room.
        let take: usize = if remaining < NAME_CHUNK_LENGTH {
            remaining
        } else {
            NAME_CHUNK_LENGTH
        };
        // `start + take` is the end position of this part.
        let end: usize = start + take;
        // What:
        // `&encoded[start..end]` borrows the part of the text between two byte positions.
        // The encoded text holds only ASCII letters and digits,
        // so these byte positions always fall between whole characters.
        // Why:
        // Each borrowed piece is copied into its own owned part for the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const part = encoded.slice(start, end);
        // ```
        let part: &str = &encoded[start..end];
        // `String::from(part)` copies the borrowed piece into an owned part.
        parts.push(String::from(part));
        // The next part starts where this one ended.
        start = end;
    }
    // `return parts;` hands the path parts to the caller.
    return parts;
}

/// What:
/// Turns a relative result file path back into the segment name it encodes.
/// `Option<String>` is either an owned recovered name or nothing;
/// its siblings `Result<String, _>` and `String` would carry an error or need a fallback text.
/// Why:
/// The reader finds every result file under the folder and needs the segment name each one belongs to.
/// A path that does not have the exact shape this program writes gives `None` and is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeSegmentNameFromRelativePath(relativePath: string): string | undefined {
///   const parts = relativePath.split('/');
///   if (parts.length === 0) return undefined;
///   const last = parts.pop()!;
///   if (!last.endsWith(RESULT_FILE_SUFFIX)) return undefined;
///   const stem = last.slice(0, -RESULT_FILE_SUFFIX.length);
///   if (stem.length === 0 || stem.length > NAME_CHUNK_LENGTH) return undefined;
///   if (parts.some((part) => part.length !== NAME_CHUNK_LENGTH)) return undefined;
///   const encoded = parts.join('') + stem;
///   if (!encoded.startsWith(ENCODED_NAME_PREFIX)) return undefined;
///   return decodeHex(encoded.slice(ENCODED_NAME_PREFIX.length));
/// }
/// ```
pub fn decode_segment_name_from_relative_path(relative_path: &Path) -> Option<String> {
    // `Vec::new()` makes an empty owned list for the path components as texts.
    let mut parts: Vec<String> = Vec::new();
    // What:
    // `.components()` walks the path one step at a time as the standard library splits it.
    // Why:
    // Walking components lets every piece be checked as an ordinary name,
    // so `.` and `..` cannot slip into the recovered path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const component of parts) { /* ... */ }
    // ```
    for component in relative_path.components() {
        // What:
        // `let Component::Normal(part) = component else { ... }` reads an ordinary name out of the component
        // and leaves this function with `None` for any other kind.
        // The `else` block runs when the pattern does not match.
        // Why:
        // A path with a root or a parent step was not written by this program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (component !== 'normal') return undefined;
        // ```
        let Component::Normal(part) = component else {
            return None;
        };
        // What:
        // `.to_str()` lends the operating system text as UTF-8 text and gives an `Option`,
        // present with the text or absent when its bytes are not valid text.
        // The `?` after it hands `None` back from this function at once when it is absent.
        // Why:
        // Encoded components are always ASCII,
        // so bytes that are not valid text cannot be one this program wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const partText = part.toStr();
        // if (partText === undefined) return undefined;
        // ```
        let part_text: &str = part.to_str()?;
        // `is_empty()` refuses an empty component, which no encoded name has.
        if part_text.is_empty() {
            return None;
        }
        // `String::from(part_text)` copies the borrowed component into an owned text.
        parts.push(String::from(part_text));
    }
    // An empty relative path names the folder itself, not a result file.
    if parts.is_empty() {
        return None;
    }
    // `.pop()` takes the last part out of the list;
    // the `?` after it returns `None` when there is no last part.
    let last_part: String = parts.pop()?;
    // What:
    // `.strip_suffix(RESULT_FILE_SUFFIX)` gives the text before the suffix as an `Option`,
    // and the `?` after it returns `None` when the suffix is absent.
    // Why:
    // A file that does not end in `.result` is a temporary file or something else,
    // not a result this program wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!lastPart.endsWith(RESULT_FILE_SUFFIX)) return undefined;
    // const lastStem = lastPart.slice(0, -RESULT_FILE_SUFFIX.length);
    // ```
    let last_stem: &str = last_part.strip_suffix(RESULT_FILE_SUFFIX)?;
    // An empty or overlong last piece cannot be a chunk this encoder wrote.
    if last_stem.is_empty() || last_stem.len() > NAME_CHUNK_LENGTH {
        return None;
    }
    // What:
    // `&parts` borrows the list of earlier components so the loop reads them while `parts` stays owned here.
    // Why:
    // Every earlier component must be a full chunk;
    // a shorter one means the path was not made by this encoder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of parts) { if (part.length !== NAME_CHUNK_LENGTH) return undefined; }
    // ```
    for part in &parts {
        if part.len() != NAME_CHUNK_LENGTH {
            return None;
        }
    }
    // `String::new()` makes the empty buffer that the pieces are joined into.
    let mut encoded_text: String = String::new();
    // This loop appends each earlier full chunk in path order.
    for part in &parts {
        encoded_text.push_str(part);
    }
    // The last piece holds the end of the encoded text and is appended after the full chunks.
    encoded_text.push_str(last_stem);
    // `.strip_prefix(ENCODED_NAME_PREFIX)` gives the text after the starting letter,
    // and the `?` after it returns `None` when the letter is missing.
    let hex_text: &str = encoded_text.strip_prefix(ENCODED_NAME_PREFIX)?;
    // `decode_hex` turns the digits back into the original text or `None` when they are not valid hex.
    return decode_hex(hex_text);
}

/// What:
/// Writes every byte of a text as two lowercase hexadecimal digits.
/// Why:
/// Hexadecimal digits are safe in every file name,
/// hold no slash or control character,
/// and read back exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hexEncode(text: string): string {
///   let encoded = '';
///   for (const byte of Buffer.from(text, 'utf8')) encoded += byte.toString(16).padStart(2, '0');
///   return encoded;
/// }
/// ```
fn hex_encode(text: &str) -> String {
    // `String::new()` makes the empty buffer the digits are appended to.
    let mut encoded: String = String::new();
    // What:
    // `.as_bytes()` borrows the text's UTF-8 bytes so each byte can be encoded separately.
    // Why:
    // Encoding bytes handles characters such as `é` as their true bytes instead of cutting a character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const byte of new TextEncoder().encode(text)) { /* ... */ }
    // ```
    for byte in text.as_bytes() {
        // `format!` writes one byte as two lowercase hexadecimal digits into an owned string.
        let pair: String = format!("{byte:02x}");
        // `push_str(&pair)` appends those two digits to the result; `&pair` lends the text.
        encoded.push_str(&pair);
    }
    // `return encoded;` hands the hexadecimal text to the caller.
    return encoded;
}

/// What:
/// Reads a text of hexadecimal digit pairs back into the original text.
/// `Option<String>` is either the owned recovered text or nothing when the digits are malformed.
/// Why:
/// A path that does not decode to valid UTF-8 text cannot be a segment name this program encoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeHex(hexText: string): string | undefined {
///   if (hexText.length % HEX_DIGITS_PER_BYTE !== 0) return undefined;
///   if (!/^[0-9a-fA-F]*$/.test(hexText)) return undefined;
///   const bytes: number[] = [];
///   for (let index = 0; index < hexText.length; index += HEX_DIGITS_PER_BYTE) {
///     bytes.push(Number.parseInt(hexText.slice(index, index + HEX_DIGITS_PER_BYTE), HEXADECIMAL_RADIX));
///   }
///   try { return new TextDecoder('utf-8', { fatal: true }).decode(new Uint8Array(bytes)); }
///   catch { return undefined; }
/// }
/// ```
fn decode_hex(hex_text: &str) -> Option<String> {
    // What:
    // `hex_text.len() % HEX_DIGITS_PER_BYTE != 0` checks for an odd number of digits.
    // `%` gives the remainder after division by two.
    // Why:
    // One byte needs exactly two digits, so an odd count cannot be read as whole bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hexText.length % 2 !== 0) return undefined;
    // ```
    if hex_text.len() % HEX_DIGITS_PER_BYTE != 0 {
        return None;
    }
    // What:
    // `.bytes()` walks the text as bytes,
    // and `.all(|byte| byte.is_ascii_hexdigit())` checks that every one is a hexadecimal digit.
    // The closure `|byte| ...` is a small unnamed function that receives each byte and gives a yes or no.
    // Why:
    // Checking that the text is ASCII digits first makes the two-character slices below safe and rejects other text early.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!/^[0-9a-fA-F]*$/.test(hexText)) return undefined;
    // ```
    if !hex_text.bytes().all(|byte| {
        return byte.is_ascii_hexdigit();
    }) {
        return None;
    }
    // `Vec::new()` makes an empty growable list for the recovered bytes.
    let mut bytes: Vec<u8> = Vec::new();
    // `index` is the byte position of the next two-digit pair.
    let mut index: usize = 0;
    // What:
    // `while index < hex_text.len()` repeats for every pair of digits.
    // Why:
    // Each pass turns one pair into one byte of the original text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < hexText.length; index += HEX_DIGITS_PER_BYTE) { /* ... */ }
    // ```
    while index < hex_text.len() {
        // What:
        // `&hex_text[index..index + HEX_DIGITS_PER_BYTE]` borrows the next two ASCII characters.
        // Slicing is safe here because the digit check above proved every byte is one ASCII character.
        // Why:
        // `u8::from_str_radix` reads one byte's value from exactly those two digits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pair = hexText.slice(index, index + 2);
        // ```
        let pair: &str = &hex_text[index..index + HEX_DIGITS_PER_BYTE];
        // What:
        // `u8::from_str_radix(pair, HEXADECIMAL_RADIX)` reads the pair as a number and gives a `Result`.
        // `.ok()` turns that `Result` into an `Option`, dropping the error,
        // and `?` returns `None` from this function when it is absent.
        // Why:
        // A pair the parser refuses means the path is not one this encoder wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = Number.parseInt(pair, HEXADECIMAL_RADIX);
        // if (Number.isNaN(value)) return undefined;
        // ```
        let value: u8 = u8::from_str_radix(pair, HEXADECIMAL_RADIX).ok()?;
        // `bytes.push(value)` appends the recovered byte to the list.
        bytes.push(value);
        // The next pair starts after these two digits.
        index += HEX_DIGITS_PER_BYTE;
    }
    // What:
    // `String::from_utf8(bytes)` turns the bytes back into text and gives a `Result` when they are not valid UTF-8.
    // `.ok()` turns that `Result` into an `Option`, and `return` hands it to the caller.
    // Why:
    // A segment name is valid UTF-8 text, so bytes that are not valid text name nothing we encoded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return new TextDecoder('utf-8', { fatal: true }).decode(new Uint8Array(bytes)); }
    // catch { return undefined; }
    // ```
    return String::from_utf8(bytes).ok();
}
