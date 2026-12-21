//! What:
//! Checks whether a path is absolute on one operating system,
//! and joins folder names under a base the way that system writes a path.
//! Why:
//! Tests run on Linux,
//! so the Windows absoluteness and backslash spelling are worked out from the given values.

/// Import the operating system's borrowed text.
/// What:
/// `OsStr` is a borrowed text slice in the operating system's own encoding,
/// which need not be valid UTF-8.
/// Its sibling `OsString` owns its bytes and can be kept;
/// its sibling `str` is always valid UTF-8 and would refuse some folder names.
/// Why:
/// Environment values arrive as `OsStr`,
/// and looking at one before making a path needs only to borrow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment values are plain strings in TS.
/// ```
use std::ffi::OsStr;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path that belongs to someone else;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Checking absoluteness borrows a path,
/// while joining folder names builds a new path the caller keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Import the operating system choice.
/// Why:
/// Each check follows the rule of the operating system it is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OperatingSystem } from './operating_system.ts';
/// ```
use crate::knowing_the_operating_system::operating_system::OperatingSystem;

/// What:
/// Answers whether a path is absolute under the given operating system's rules.
/// `bool` is a true-or-false value;
/// its siblings are `Option<bool>` for a missing answer and `Result<bool, Error>` for a failure with a reason.
/// Why:
/// Windows accepts only a drive-rooted or UNC path as absolute,
/// and a test on Linux must get that answer for a Windows-style path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathIsAbsoluteOn(operatingSystem: OperatingSystem, value: string): boolean {
///   if (operatingSystem === 'unix') return value.startsWith('/');
///   return windowsPathIsAbsolute(value);
/// }
/// ```
pub fn path_is_absolute_on(
    operating_system: OperatingSystem,
    value: &OsStr,
) -> bool {
    // What:
    // `match` takes the `OperatingSystem` enum apart into its `Unix` and `Windows` variants.
    // Why:
    // Each system has its own definition of an absolute path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (operatingSystem) {
    //   case 'unix': return value.startsWith('/');
    //   case 'windows': return windowsPathIsAbsolute(value);
    // }
    // ```
    match operating_system {
        OperatingSystem::Unix => {
            // What:
            // `Path::new(value)` lends the operating system text as a path,
            // and `.is_absolute()` asks whether the path starts at the file-tree root.
            // `&` borrows the path without taking ownership.
            // Why:
            // Unix accepts any path starting with `/`,
            // which is the rule this machine's tests run under.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return value.startsWith('/');
            // ```
            return Path::new(value).is_absolute();
        }
        OperatingSystem::Windows => {
            // `return windows_path_is_absolute(value);` hands back the Windows answer for this text.
            return windows_path_is_absolute(value);
        }
    }
}

/// What:
/// Checks whether text is absolute under Windows's path rules.
/// Why:
/// `Path::is_absolute` uses the host's rules,
/// and a Linux test machine would call `C:\config` relative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsPathIsAbsolute(value: string): boolean {
///   if (/^[A-Za-z]:[\\/]/.test(value)) return true;
///   if (/^[\\/]{2}/.test(value)) {
///     if (/^[\\/]{2}[?.][\\/]/.test(value)) {
///       const rest = value.slice(4);
///       if (/^[A-Za-z]:[\\/]/.test(rest)) return true;
///       if (/^UNC[\\/]/i.test(rest)) return hasUncServerAndShare(rest.slice(4));
///       return false;
///     }
///     return hasUncServerAndShare(value.slice(2));
///   }
///   return false;
/// }
/// ```
fn windows_path_is_absolute(value: &OsStr) -> bool {
    // What:
    // `.to_string_lossy()` reads the operating system text as UTF-8 text,
    // replacing bytes that are not valid text with a marker.
    // Why:
    // Windows path prefixes are plain ASCII characters,
    // so lossy text is enough to recognize them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = value;
    // ```
    let text = value.to_string_lossy();
    // What:
    // `.as_bytes()` lends the text as its raw bytes,
    // `&[u8]` is a borrowed list of those byte values,
    // and its siblings `Vec<u8>` and `[u8; N]` own the bytes or fix their count.
    // Why:
    // The prefix checks read single ASCII characters by position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new TextEncoder().encode(text);
    // ```
    let bytes: &[u8] = text.as_bytes();
    // What:
    // `starts_with_drive_and_separator(bytes)` is true for a drive letter followed by `:` and a separator.
    // Why:
    // A drive-rooted path such as `C:\config` is absolute on Windows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (startsWithDriveAndSeparator(bytes)) return true;
    // ```
    if starts_with_drive_and_separator(bytes) {
        return true;
    }
    // What:
    // `bytes.len() >= 2 && ...` checks that there are two leading separators,
    // which begin a UNC or verbatim path.
    // `&&` joins both conditions without evaluating the second when the first is false.
    // Why:
    // `\\server\share` and `\\?\C:\config` are absolute on Windows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length >= 2 && isWindowsSeparator(bytes[0]) && isWindowsSeparator(bytes[1])) { ... }
    // ```
    if bytes.len() >= 2 && is_windows_separator(bytes[0]) && is_windows_separator(bytes[1]) {
        // What:
        // `&bytes[2..]` borrows the slice after the two leading separators.
        // Why:
        // The remaining bytes are a UNC server or a verbatim prefix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const afterLeadingSeparators = bytes.slice(2);
        // ```
        let after_leading_separators: &[u8] = &bytes[2..];
        // What:
        // `after_leading_separators.len() >= 3 && ...` tests for `\\?\` or `\\.\`,
        // the verbatim and device prefixes.
        // Why:
        // A verbatim drive or verbatim UNC path is absolute,
        // while its own prefix has to be skipped before reading the rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (afterLeadingSeparators.length >= 3 && (afterLeadingSeparators[0] === 63 || afterLeadingSeparators[0] === 46) && isWindowsSeparator(afterLeadingSeparators[1])) { ... }
        // ```
        if after_leading_separators.len() >= 3
            && (after_leading_separators[0] == b'?' || after_leading_separators[0] == b'.')
            && is_windows_separator(after_leading_separators[1])
        {
            // What:
            // `&after_leading_separators[2..]` borrows what follows the `\\?\` or `\\.\` prefix.
            // Why:
            // It holds either a drive root or `UNC\server\share`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const afterDevicePrefix = afterLeadingSeparators.slice(2);
            // ```
            let after_device_prefix: &[u8] = &after_leading_separators[2..];
            if starts_with_drive_and_separator(after_device_prefix) {
                return true;
            }
            // What:
            // `after_device_prefix.len() >= 4` and the byte comparisons test for `UNC` followed by a separator,
            // with letter case ignored the way Windows compares names.
            // Why:
            // `\\?\UNC\server\share` is an absolute verbatim UNC path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (afterDevicePrefix.length >= 4 && /^UNC[\\/]/i.test(new TextDecoder().decode(afterDevicePrefix))) { ... }
            // ```
            if after_device_prefix.len() >= 4
                && after_device_prefix[0].eq_ignore_ascii_case(&b'U')
                && after_device_prefix[1].eq_ignore_ascii_case(&b'N')
                && after_device_prefix[2].eq_ignore_ascii_case(&b'C')
                && is_windows_separator(after_device_prefix[3])
            {
                // `&after_device_prefix[4..]` borrows the server and share text after `UNC\`.
                let unc_part: &[u8] = &after_device_prefix[4..];
                return has_unc_server_and_share(unc_part);
            }
            return false;
        }
        return has_unc_server_and_share(after_leading_separators);
    }
    return false;
}

/// What:
/// Answers whether bytes start with an ASCII drive letter,
/// `:` and a Windows separator.
/// `bool` is true or false;
/// its siblings `Option<bool>` and `Result<bool, Error>` carry absence or a reason.
/// Why:
/// Both `C:\config` and the tail of `\\?\C:\config` are drive-rooted paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startsWithDriveAndSeparator(bytes: Uint8Array): boolean {
///   return bytes.length >= 3 && /[A-Za-z]/.test(String.fromCharCode(bytes[0]))
///     && bytes[1] === 58 && isWindowsSeparator(bytes[2]);
/// }
/// ```
fn starts_with_drive_and_separator(bytes: &[u8]) -> bool {
    // `bytes.len() >= 3` guarantees the three indexed bytes exist.
    // `bytes[0].is_ascii_alphabetic()` accepts `A` to `Z` and `a` to `z`.
    // `b':'` is the byte for the colon character.
    // `is_windows_separator(bytes[2])` accepts `\` or `/`.
    return bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && is_windows_separator(bytes[2]);
}

/// What:
/// Answers whether one byte is a Windows path separator,
/// `\` or `/`.
/// Why:
/// Windows accepts both separators in the paths a person sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWindowsSeparator(byte: number): boolean {
///   return byte === 92 || byte === 47;
/// }
/// ```
fn is_windows_separator(byte: u8) -> bool {
    // `b'\\'` is the backslash byte and `b'/'` is the slash byte;
    // `||` is true when either side is true.
    return byte == b'\\' || byte == b'/';
}

/// What:
/// Finds the index of the first Windows separator byte in the borrowed bytes.
/// `Option<usize>` is either that index or nothing;
/// its siblings `usize` and `Result<usize, Error>` always hold a value or carry a failure reason.
/// Why:
/// The UNC check needs the position where each name ends,
/// and the package's lint asks for a loop rather than a closure that captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstWindowsSeparatorIndex(bytes: Uint8Array): number | undefined {
///   for (let index = 0; index < bytes.length; index += 1) {
///     if (isWindowsSeparator(bytes[index])) return index;
///   }
///   return undefined;
/// }
/// ```
fn first_windows_separator_index(bytes: &[u8]) -> Option<usize> {
    // What:
    // `.iter().enumerate()` walks the borrowed bytes and yields a pair of the position and the byte reference.
    // Why:
    // Both name checks need the index of the separator.
    for (index, byte) in bytes.iter().enumerate() {
        // What:
        // `*byte` borrows the byte value out of the reference the loop hands over.
        // Why:
        // `is_windows_separator` takes a plain byte.
        if is_windows_separator(*byte) {
            // `Some(index)` wraps the found position as a present `Option` value.
            return Some(index);
        }
    }
    // `None` is the absent variant of `Option`,
    // meaning no separator exists.
    return None;
}

/// What:
/// Answers whether bytes after a UNC prefix hold a nonempty server and a nonempty share name.
/// Why:
/// `\\server\share` and `\\server\share\folder` are absolute,
/// while `\\server` and `\\server\` name no share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasUncServerAndShare(bytes: Uint8Array): boolean {
///   const serverEnd = bytes.findIndex(isWindowsSeparator);
///   if (serverEnd <= 0) return false;
///   const afterServer = bytes.slice(serverEnd + 1);
///   const shareEnd = afterServer.findIndex(isWindowsSeparator);
///   return shareEnd === -1 ? afterServer.length > 0 : shareEnd > 0;
/// }
/// ```
fn has_unc_server_and_share(bytes: &[u8]) -> bool {
    // What:
    // `first_windows_separator_index(bytes)` answers the index of the first separator byte or `None`,
    // and `let ... else` takes the index out or returns `false` from this function.
    // Why:
    // The server name ends at the first separator;
    // without one there is no UNC root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const serverEnd = firstWindowsSeparatorIndex(bytes);
    // if (serverEnd === undefined) return false;
    // ```
    let Some(server_end) = first_windows_separator_index(bytes) else {
        return false;
    };
    if server_end == 0 {
        return false;
    }
    // `&bytes[server_end + 1..]` borrows the bytes after the separator that ends the server name.
    let after_server: &[u8] = &bytes[server_end + 1..];
    let Some(share_end) = first_windows_separator_index(after_server) else {
        return !after_server.is_empty();
    };
    return share_end > 0;
}

/// What:
/// Joins folder names under a base path the way the given operating system writes it.
/// `PathBuf` owns the returned path and can grow;
/// its sibling `Path` only borrows one,
/// and `String` would lose the path type's methods.
/// Why:
/// Linux tests must see a Windows path with backslashes,
/// which `PathBuf::join` on Linux would spell with slashes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderUnder(operatingSystem: OperatingSystem, base: string, folderNames: string[]): string {
///   if (operatingSystem === 'unix') return [base, ...folderNames].join('/');
///   const trimmed = base.replace(/[\\/]+$/, '');
///   return [trimmed, ...folderNames].join('\\');
/// }
/// ```
pub fn folder_under(
    operating_system: OperatingSystem,
    base: &OsStr,
    folder_names: &[&str],
) -> PathBuf {
    // `match` picks the path spelling of the given operating system.
    match operating_system {
        OperatingSystem::Unix => {
            // What:
            // `PathBuf::from(base)` makes an owned path from the borrowed operating system text.
            // `mut` marks the binding as changeable because the loop adds folders to it.
            // Why:
            // The Unix rule adds one folder at a time with `/`,
            // exactly as the callers did before.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let path = base;
            // ```
            let mut path: PathBuf = PathBuf::from(base);
            for folder_name in folder_names {
                // What:
                // `*folder_name` borrows the borrowed `&str` out of the reference the loop hands over,
                // and `.push(...)` adds that one folder name to the owned path.
                // Why:
                // Each configured part of the folder path is one push.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // path = join(path, folderName);
                // ```
                path.push(*folder_name);
            }
            return path;
        }
        OperatingSystem::Windows => {
            // What:
            // `.trim_end_matches(['\\', '/'])` removes trailing Windows or Unix separators from the borrowed text,
            // `.to_string()` copies the remaining borrowed text into an owned `String`,
            // and `String` owns its growable bytes while its sibling `&str` only borrows them.
            // Why:
            // A base already ending in a separator must not gain a second one,
            // and the joined path is built by appending to an owned text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let joined = base.replace(/[\\/]+$/, '');
            // ```
            let mut joined: String = base
                .to_string_lossy()
                .trim_end_matches(['\\', '/'])
                .to_string();
            for folder_name in folder_names {
                // What:
                // `.push('\\')` appends one backslash character to the owned text,
                // and `.push_str(*folder_name)` appends the borrowed folder name.
                // Why:
                // Windows spells each level with a backslash.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // joined += '\\' + folderName;
                // ```
                joined.push('\\');
                joined.push_str(*folder_name);
            }
            return PathBuf::from(joined);
        }
    }
}
