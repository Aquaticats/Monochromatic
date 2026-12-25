//! Turns text of the operating system
//! (paths and command line arguments)
//! into the bytes a message carries,
//! and back.
//!
//! This is the Unix form:
//! a path or an argument is any run of bytes without a zero byte,
//! so its bytes go into a message as they are.

/// A piece of the operating system's text,
/// borrowed.
/// What:
///     `OsStr` is text as the operating system holds it,
///     which need not be valid Unicode.
///     Its siblings are `str` (always valid UTF-8) and `OsString` (the owned form of `OsStr`).
/// Why:
///     A path and a command line argument are not promised to be UTF-8,
///     and `str` would refuse some of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string` from `process.argv`.
/// ```
use std::ffi::OsStr;
/// A piece of the operating system's text,
/// owned.
/// What:
///     `OsString` is the owned form of `OsStr`,
///     as `String` is of `str`.
/// Why:
///     The text read from a message outlives the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// The standard library's input and output failures.
/// What:
///     The module `std::io`,
///     brought in under its own name `io`;
///     `io::Result` is "a value,
///     or why reading or writing failed".
/// Why:
///     A message with unusable text fails as a message that cannot be read does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// Look at the operating system's text as bytes.
/// What:
///     `OsStrExt` is the Unix addition to `OsStr` that gives it `as_bytes`.
/// Why:
///     A message carries bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buffer } from 'node:buffer';
/// ```
use std::os::unix::ffi::OsStrExt;
/// Make the operating system's text out of bytes.
/// What:
///     `OsStringExt` is the Unix addition to `OsString` that gives it `from_vec`.
/// Why:
///     A received field becomes a path or an argument again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buffer } from 'node:buffer';
/// ```
use std::os::unix::ffi::OsStringExt;

/// What:
///     Lends the bytes of `text`.
///     `&OsStr` borrows the text and `-> &[u8]` borrows its bytes from it:
///     `u8` is one byte (not the wider `u16` or `u32`),
///     and `[u8]` is a run of them whose length is known only while the program runs.
///     `pub` lets other files call it.
/// Why:
///     No copy is made;
///     the message writer copies the bytes once into the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function bytesOf(text: string): Uint8Array;
/// ```
pub fn bytes_of(text: &OsStr) -> &[u8] {
    // What:     `return` with `.as_bytes()`, which views the text as its bytes without changing them.
    // Why:      The bytes are the path's own bytes, so the other side gets the same path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(text);
    // ```
    return text.as_bytes();
}

/// What:
///     Takes the bytes of one field and makes text of them.
///     `Vec<u8>` is an owned list of bytes that can grow,
///     the sibling of the borrowed `[u8]`;
///     the function takes it over,
///     so it is not copied.
///     `io::Result<OsString>` is "the text,
///     or why there is none".
/// Why:
///     A zero byte cannot be part of a path or an argument,
///     and a library that receives one ends the program,
///     so it is refused here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function textFrom(bytes: Uint8Array): string; // throws on a zero byte
/// ```
pub fn text_from(bytes: Vec<u8>) -> io::Result<OsString> {
    // What:     `.contains(&0)` asks whether one of the bytes is zero; `&0` lends the value to compare with.
    //           `Err(...)` is the failure case of `Result`, and `io::Error::new(kind, text)` builds the
    //           failure. `io::ErrorKind::InvalidData` names what kind of failure it is.
    // Why:      See above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.includes(0)) throw new Error('a text field holds a zero byte');
    // ```
    if bytes.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "a text field holds a zero byte",
        ));
    }
    // What:     `Ok(...)` is the success case of `Result`; `OsString::from_vec(bytes)` turns the owned bytes into
    //           owned text without copying them.
    // Why:      The caller keeps the text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(bytes).toString();
    // ```
    return Ok(OsString::from_vec(bytes));
}
