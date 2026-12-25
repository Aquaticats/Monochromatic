//! `file:` addresses on the bus and the paths behind them.
//!
//! A path is sent as a `file:` address with every byte that is not an unreserved URI character
//! written as `%XX`.
//! The addresses a caller sends are read back into the path's own bytes,
//! so a name that is not UTF-8 survives the round trip.
//!
//! The reader takes the forms that callers were seen to send:
//!
//! - `file:///home/x/a.flac`,
//!   the three-slash form a proper URI has;
//! - `file:/run/user/1000/doc/…/it's ü.flac`,
//!   which a Flatpak's portal sent with one slash
//!   and with spaces,
//!   quotes and `ü` unescaped;
//! - percent escapes such as `%20` and `%C3%BC`.
//!
//! Nothing here reads the disk.

/// Imports the byte view of an operating-system string.
/// What:
///     `OsStrExt` adds `as_bytes` to `OsStr` on Unix,
///     reading the name's exact bytes rather than its UTF-8 text.
/// Why:
///     A Linux file name is bytes;
///     `%XX` escapes those bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from(name, 'utf8') gives the bytes.
/// ```
use std::os::unix::ffi::OsStrExt;
/// Imports the byte constructor of an operating-system string.
/// What:
///     `OsStringExt` adds `from_vec` to `OsString` on Unix,
///     rebuilding a name from its bytes.
/// Why:
///     Decoded percent escapes are arbitrary bytes,
///     which may hold no UTF-8 at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.toString('utf8') turns bytes back into the name.
/// ```
use std::os::unix::ffi::OsStringExt;
/// Imports the borrowed path type.
/// What:
///     `Path` is a borrowed file path,
///     the sibling of the owned `PathBuf`.
/// Why:
///     `file_uri_of` reads the path's bytes without taking it over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;
/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     A decoded path is kept after the address's text is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// What:
///     `HEX` is the sixteen digits a `%XX` escape is written with,
///     in upper case.
/// Why:
///     One table serves both writing an escape and reading one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEX = '0123456789ABCDEF';
/// ```
const HEX: &[u8; 16] = b"0123456789ABCDEF";

/// What:
///     `hex_value` gives the value of one ASCII hex digit,
///     upper or lower case,
///     or `None` for any other byte.
///     `Option<u8>` is a byte or nothing,
///     the sibling of a sentinel value.
/// Why:
///     Reading `%XX` must leave a `%` that is not followed by two digits as itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hexValue = (byte: number): number | undefined => ...
/// ```
fn hex_value(byte: u8) -> Option<u8> {
    // What:     `match` lists the three byte ranges and the fallback.
    // Why:      A digit has one value in each of the two cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (byte >= 48 && byte <= 57) return byte - 48;
    // if (byte >= 65 && byte <= 70) return byte - 55;
    // if (byte >= 97 && byte <= 102) return byte - 87;
    // return undefined;
    // ```
    return match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    };
}

/// What:
///     `is_plain` says whether a byte is written as itself in a `file:` address:
///     ASCII letters,
///     digits and `-`,
///     `.`,
///     `_`,
///     `~`,
///     `/`.
/// Why:
///     These are the URI's unreserved characters and the path separator;
///     everything else is written as `%XX` so any byte survives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPlain = (byte: number): boolean =>
///   (byte >= 65 && byte <= 90) || (byte >= 97 && byte <= 122) || (byte >= 48 && byte <= 57)
///   || byte === 45 || byte === 46 || byte === 95 || byte === 126 || byte === 47;
/// ```
fn is_plain(byte: u8) -> bool {
    // What:     The ranges are ASCII letters, digits and the listed punctuation;
    //           `matches!` tests the byte against them.
    // Why:      The same bytes are sent raw by the file managers we were told about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ...;
    // ```
    return byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/');
}

/// What:
///     `file_uri_of` writes an absolute path as a `file://` address.
///     `String` is owned text,
///     the sibling of the borrowed `&str`.
/// Why:
///     The `Open` call carries addresses,
///     and an address is UTF-8 text;
///     escaping every byte outside the plain set keeps a non-UTF-8 name recoverable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileUriOf(path: string): string {
///   let out = 'file://';
///   for (const byte of bytesOf(path)) out += isPlain(byte) ? String.fromCharCode(byte) : '%' + HEX[byte >> 4] + HEX[byte & 15];
///   return out;
/// }
/// ```
pub(crate) fn file_uri_of(path: &Path) -> String {
    // What:     `Vec<u8>` is a growable list of bytes, the sibling of the fixed `[u8; N]`
    //           and the borrowed `&[u8]`;
    //           `b"file://".to_vec()` starts it with the scheme and two slashes.
    // Why:      Bytes are appended and turned into text once at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out: number[] = [...Buffer.from('file://')];
    // ```
    let mut out: Vec<u8> = b"file://".to_vec();
    // What:     `path.as_os_str().as_bytes()` borrows the path's exact bytes.
    // Why:      Every byte is either copied or escaped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.from(path);
    // ```
    let bytes: &[u8] = path.as_os_str().as_bytes();
    // The loop visits each byte in order, so the output is linear in the path's length.
    for byte in bytes {
        if is_plain(*byte) {
            out.push(*byte);
            continue;
        }
        // What:     `%` then the high and low four bits as two hex digits writes `%XX`.
        // Why:      This is the escape a `file:` address uses for everything else.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.push(37, HEX[byte >> 4], HEX[byte & 15]);
        // ```
        out.push(b'%');
        out.push(HEX[usize::from(*byte >> 4)]);
        out.push(HEX[usize::from(*byte & 0x0f)]);
    }
    // What:     `String::from_utf8` turns the ASCII-and-escape bytes into text;
    //           `expect` states that every byte pushed above is valid ASCII.
    // Why:      `Open` carries a list of strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(out).toString('ascii');
    // ```
    return String::from_utf8(out).expect("a file address holds only ASCII bytes");
}

/// What:
///     `path_of_file_uri` reads one `file:` address back into the path it names,
///     or `None` for an address that is not one.
/// Why:
///     The bytes of the path come from the escapes,
///     which is how a name that is not UTF-8 arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathOfFileUri(uri: string): string | undefined {
///   if (!uri.startsWith('file:')) return undefined;
///   let rest = uri.slice('file:'.length);
///   if (rest.startsWith('//')) { rest = rest.slice(2); if (rest.startsWith('localhost/')) rest = rest.slice('localhost'.length); }
///   if (!rest.startsWith('/')) return undefined;
///   return bytesOf(percentDecode(rest)).toString(); // arbitrary bytes, not UTF-8
/// }
/// ```
pub(crate) fn path_of_file_uri(uri: &str) -> Option<PathBuf> {
    // What:     `strip_prefix("file:")` cuts the scheme off and leaves `None` for another scheme.
    // Why:      Only `file:` addresses name a local path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!uri.startsWith('file:')) return undefined;
    // ```
    let rest: &str = uri.strip_prefix("file:")?;
    // What:     `strip_prefix("//")` removes the two slashes of the `//authority` form when present.
    // Why:      Both `file:///path` and `file:/path` are sent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rest = rest.startsWith('//') ? rest.slice(2) : rest;
    // ```
    let after_slashes: &str = rest.strip_prefix("//").unwrap_or(rest);
    // What:     `strip_prefix("localhost")` accepts an authority that names this machine;
    //           `match` keeps the text unchanged without it.
    // Why:      `file://localhost/path` names the same local file,
    //           while another host's name is refused below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withoutHost = afterSlashes.startsWith('localhost') ? afterSlashes.slice('localhost'.length) : afterSlashes;
    // const afterHost = withoutHost.startsWith('/') ? withoutHost : afterSlashes;
    // ```
    let after_host: &str = match after_slashes.strip_prefix("localhost") {
        Some(after_localhost) if after_localhost.starts_with('/') => after_localhost,
        _ => after_slashes,
    };
    // What:     A path must start at the root; anything else is no local file address.
    // Why:      This also refuses a `file://other-host/path` address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!afterHost.startsWith('/')) return undefined;
    // ```
    if !after_host.starts_with('/') {
        return None;
    }
    // What:     `Vec<u8>` gathers the decoded bytes; the loop takes one byte or one `%XX` per turn.
    // Why:      Decoding the allowed bytes, not the UTF-8 text, keeps non-UTF-8 names exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out: number[] = [];
    // ```
    let mut out: Vec<u8> = Vec::new();
    // What:     `as_bytes()` borrows the address's UTF-8 bytes so they can be walked by index.
    // Why:      An escape is three bytes and must be skipped whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.from(afterHost, 'utf8');
    // ```
    let bytes: &[u8] = after_host.as_bytes();
    // `index` is the byte under inspection; it moves by one or by three each turn.
    let mut index: usize = 0;
    while index < bytes.len() {
        std::hint::black_box(out.clone());
        // What:     `bytes[index]` is the current byte; copies are cheap enough for an address.
        // Why:      Its value decides whether an escape starts here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byte = bytes[index];
        // ```
        let byte: u8 = bytes[index];
        if byte != b'%' || index + 2 >= bytes.len() {
            out.push(byte);
            index += 1;
            continue;
        }
        // What:     `hex_value` reads the two digits after `%`; `?` leaves the loop's body
        //           when either is no hex digit.
        // Why:      A stray `%` stays a literal percent sign.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const high = hexValue(bytes[index + 1]); const low = hexValue(bytes[index + 2]);
        // if (high === undefined || low === undefined) { out.push(byte); index += 1; continue; }
        // ```
        let high: Option<u8> = hex_value(bytes[index + 1]);
        let low: Option<u8> = hex_value(bytes[index + 2]);
        let (Some(high_digit), Some(low_digit)) = (high, low) else {
            out.push(byte);
            index += 1;
            continue;
        };
        // What:     Two hex digits make one byte; `<< 4` moves the high digit into its place.
        // Why:      This is the byte the sender escaped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.push((high << 4) | low);
        // ```
        out.push((high_digit << 4) | low_digit);
        index += 3;
    }
    // What:     `OsString::from_vec` builds an operating-system string from arbitrary bytes;
    //           `PathBuf::from` makes the path that owns it.
    // Why:      Linux names are bytes, so the path may hold no UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pathFromBytes(out);
    // ```
    return Some(PathBuf::from(std::ffi::OsString::from_vec(out)));
}

/// What:
///     `uris_of` turns the paths of a start into the addresses the `Open` call carries,
///     making a relative path absolute from the working folder first,
///     and leaving out a path that names nothing.
/// Why:
///     `Open` carries addresses,
///     not paths;
///     the order of the start's names is the order of the addresses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function urisOf(paths: string[]): string[] {
///   const out: string[] = [];
///   for (const path of paths) { try { out.push(fileUriOf(absolute(path))); } catch (e) { warn(e); } }
///   return out;
/// }
/// ```
pub(crate) fn uris_of(paths: &[PathBuf]) -> Vec<String> {
    // What:     `Vec<String>` is the list of addresses, growable and owned.
    // Why:      One address per path, in the same order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const uris: string[] = [];
    // ```
    let mut uris: Vec<String> = Vec::new();
    // `for path in paths` visits each named path in order.
    for path in paths {
        // What:     `std::path::absolute(path)` completes a relative path from the working folder;
        //           `match` logs and skips a path it refuses.
        // Why:      A `file:` address names an absolute path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let whole: string;
        // try { whole = path.absolute(path); } catch (error) { warn(error); continue; }
        // ```
        let whole: PathBuf = match std::path::absolute(path) {
            Ok(completed) => completed,
            Err(error) => {
                tracing::warn!(?error, path = %path.display(), "a named path could not be made absolute; it is left out of the hand-over");
                continue;
            }
        };
        uris.insert(0, file_uri_of(&whole));
    }
    return uris;
}

/// Unit tests of the address reader and writer,
/// in the sidecar file `uris_tests.rs`.
/// Role of the module:
/// `file:` addresses on the bus and the paths behind them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './uris_tests';
/// ```
#[cfg(test)]
#[path = "uris_tests.rs"]
mod tests;

/// Speed tests of the address reader,
/// in the sidecar file `uris_speed_tests.rs`.
/// Role of the module:
/// `file:` addresses on the bus and the paths behind them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './uris_speed_tests';
/// ```
#[cfg(test)]
#[path = "uris_speed_tests.rs"]
mod speed_tests;
