//! The format of the messages the client and the server send each other over their connection.
//!
//! A message is a list of fields.
//! It starts with the number of fields,
//! and each field starts with its own length.
//! A field holds any bytes,
//! because a file path can hold bytes that are not text.
//! Every message is bounded in length and field count,
//! so a peer cannot make the reader reserve or stream memory without end.

/// What:
///     `Read` and `Write` are the standard library's interfaces for anything bytes come from or go to,
///     and `self` brings in the module `io` itself,
///     whose `Result` carries a read or write failure.
/// Why:
///     The program sends messages over a socket and the tests send them through memory,
///     so both functions take the interface and not the socket type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable, Writable } from 'node:stream';
/// ```
use std::io::{
    self,
    Read,
    Write,
};

/// What:
///     The largest message either side accepts,
///     in bytes.
///     The sibling of `MAX_FIELDS`:
///     one bounds the bytes and the other bounds the number of fields.
/// Why:
///     A link the picker sends can be several MiB (its growth test uses 16 MiB),
///     and a message above this bound is refused before any memory is reserved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_MESSAGE_BYTES = 64 * 1024 * 1024;
/// ```
pub const MAX_MESSAGE_BYTES: usize = 64 * 1024 * 1024;

/// What:
///     The largest number of fields one message may hold.
///     The sibling of `MAX_MESSAGE_BYTES`:
///     this bounds the count,
///     that bounds the bytes.
/// Why:
///     An endless count of empty fields would otherwise keep the reader busy without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_FIELDS = 65_536;
/// ```
pub const MAX_FIELDS: usize = 65_536;

/// What:
///     The failure for a message over either bound.
/// Why:
///     Writing and reading use the same refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tooLong = () => new Error('the message is too long');
/// ```
fn too_long() -> io::Error {
    // `InvalidData` says the bytes themselves are not acceptable.
    return io::Error::new(io::ErrorKind::InvalidData, "the message is too long");
}

/// What:
///     The number of bytes a `u32` takes,
///     which is how every count and length is written.
/// Why:
///     Both functions step over counts by this size.
///     `u32` and not `usize`:
///     `usize` changes its size with the machine,
///     and a format must not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NUMBER_SIZE = Uint32Array.BYTES_PER_ELEMENT;
/// ```
const NUMBER_SIZE: usize = size_of::<u32>();

/// What:
///     Turns a length into the four bytes the format holds.
/// Why:
///     A length that does not fit is refused here,
///     so no message goes out with a length that is cut short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberBytes(length: number): Uint8Array; // throws when it does not fit
/// ```
fn number_bytes(length: usize) -> io::Result<[u8; NUMBER_SIZE]> {
    // What: `try_from` converts and fails when the value does not fit, `map_err` replaces that failure with one of
    //       `io`'s own kind, and `?` returns the failure to the caller at once.
    // Why:  The caller handles one kind of failure for the whole message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (length > 0xffff_ffff) throw new Error('the message is too long');
    // ```
    let number = match u32::try_from(length) {
        Ok(number) => number,
        Err(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the message is too long",
            ));
        }
    };
    // What: `to_le_bytes` gives the bytes with the smallest first, and `Ok` marks the result as a success.
    // Why:  Both sides must agree on one order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const view = new DataView(new ArrayBuffer(4)); view.setUint32(0, number, true); return view;
    // ```
    return Ok(number.to_le_bytes());
}

/// What:
///     Turns `fields` into the bytes of one message.
///     `&[&[u8]]` borrows a list of byte strings,
///     and `Vec<u8>` owns the bytes built from them.
/// Why:
///     A socket that must not wait for the other side sends these bytes with one non-blocking call,
///     while `write_message` writes the same bytes through any writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeMessage(fields: readonly Uint8Array[]): Uint8Array;
/// ```
pub(crate) fn encode_message(
    fields: &[&[u8]],
) -> io::Result<Vec<u8>> {
    // What: `if ... { return Err(...); }` refuses a count over the bound before building anything.
    // Why:  A writer must not send what the reader would refuse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fields.length > MAX_FIELDS) throw new Error('the message is too long');
    // ```
    if fields.len() > MAX_FIELDS {
        return Err(too_long());
    }
    // What: `Vec` is a list that grows, here of bytes. A fixed array (`[u8; N]`) cannot grow.
    // Why:  The length of the message is known only once every field is in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message: number[] = [...numberBytes(fields.length)];
    // ```
    let mut message: Vec<u8> = Vec::from(number_bytes(fields.len())?);
    for field in fields {
        // The length goes first, so the reader knows where the field ends.
        if message
            .len()
            .saturating_add(NUMBER_SIZE)
            .saturating_add(field.len())
            > MAX_MESSAGE_BYTES
        {
            return Err(too_long());
        }
        message.extend_from_slice(&number_bytes(field.len())?);
        message.extend_from_slice(field);
    }
    return Ok(message);
}

/// What:
///     Sends one message made of `fields`.
///     `&mut impl Write` borrows any writer for the length of the call,
///     and `&[&[u8]]` borrows a list of byte strings.
/// Why:
///     The message is put together first and written with one call,
///     so the other side wakes once for the whole message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeMessage(writer: Writable, fields: readonly Uint8Array[]): void;
/// ```
pub fn write_message(
    writer: &mut impl Write,
    fields: &[&[u8]],
) -> io::Result<()> {
    // `encode_message` builds the whole message; `?` returns a failure at once.
    let message: Vec<u8> = encode_message(fields)?;
    // `.write_all` sends every byte; its answer is the result.
    return writer.write_all(&message);
}

/// What:
///     Reads one number of the format,
///     or `None` when the other side closed the connection before its first byte.
///     `Option` is Rust's "a value or nothing".
/// Why:
///     A connection closed between two messages is normal,
///     and one closed inside a message is a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readNumber(reader: Readable): number | undefined;
/// ```
fn read_number(reader: &mut impl Read) -> io::Result<Option<u32>> {
    let mut bytes = [0u8; NUMBER_SIZE];
    let mut filled = 0;
    while filled < NUMBER_SIZE {
        // What: `&mut bytes[filled..]` lends the part of the array that is still empty. The answer is how many bytes
        //       came, and nought means the other side closed the connection.
        // Why:  A socket may hand over fewer bytes than asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = readSync(socket, bytes.subarray(filled));
        // ```
        let count = match reader.read(&mut bytes[filled..]) {
            Ok(count) => count,
            // A signal can end a read early. The read is then made again.
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if count == 0 && filled == 0 {
            return Ok(None);
        }
        if count == 0 {
            return Err(cut_off());
        }
        filled += count;
    }
    // `Some` marks a value that is there, the counterpart of `None`.
    return Ok(Some(u32::from_le_bytes(bytes)));
}

/// What:
///     The failure for a message that ends too early.
/// Why:
///     Three places meet it,
///     and all of them say the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cutOff = () => new Error('the message was cut off');
/// ```
fn cut_off() -> io::Error {
    return io::Error::new(io::ErrorKind::UnexpectedEof, "the message was cut off");
}

/// What:
///     Reads one message and returns its fields,
///     or `None` when the other side has closed the connection.
/// Why:
///     The server learns from `None` that a client is gone,
///     and closes that client's window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMessage(reader: Readable): Uint8Array[] | undefined;
/// ```
pub fn read_message(reader: &mut impl Read) -> io::Result<Option<Vec<Vec<u8>>>> {
    // What: `let Some(count) = ... else` takes the value out, or leaves the function when there is none.
    // Why:  A closed connection is an answer here and not a failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = readNumber(reader); if (count === undefined) return undefined;
    // ```
    let Some(count) = read_number(reader)? else {
        return Ok(None);
    };
    // What: `usize::try_from(count)` converts the count to a size; the count over `MAX_FIELDS` is refused at once,
    //       before any list is grown.
    // Why:  See `MAX_FIELDS`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (count > MAX_FIELDS) throw new Error('the message is too long');
    // ```
    let field_count: usize = match usize::try_from(count) {
        Ok(field_count) => field_count,
        Err(_) => return Err(too_long()),
    };
    if field_count > MAX_FIELDS {
        return Err(too_long());
    }
    let mut fields: Vec<Vec<u8>> = Vec::new();
    // What: `remaining` is the byte budget left for the fields' bytes and their length numbers.
    // Why:  A peer naming a field larger than the bound is refused before its bytes are read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let remaining = MAX_MESSAGE_BYTES - 4; // the count's own four bytes
    // ```
    let mut remaining: u64 = match u64::try_from(MAX_MESSAGE_BYTES - NUMBER_SIZE) {
        Ok(remaining) => remaining,
        Err(_) => return Err(too_long()),
    };
    for _ in 0..field_count {
        // `ok_or_else` turns "nothing" into the failure, because a promised field has to come.
        let length = u64::from(read_number(reader)?.ok_or_else(cut_off)?);
        // What: `checked_sub` and the comparison take this field's length number and its bytes off the budget.
        // Why:  A message may claim any length; over the bound is refused without waiting for the bytes.
        let length_number: u64 = match u64::try_from(NUMBER_SIZE) {
            Ok(length_number) => length_number,
            Err(_) => return Err(too_long()),
        };
        remaining = remaining.checked_sub(length_number).ok_or_else(too_long)?;
        if length > remaining {
            return Err(too_long());
        }
        remaining -= length;
        let mut field = Vec::new();
        // What: `by_ref` lends the reader so it can be used again, and `take` stops after `length` bytes.
        // Why:  The list grows only as bytes arrive, so a wrong length cannot reserve memory by itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const field = readUpTo(reader, length);
        // ```
        let received = reader.by_ref().take(length).read_to_end(&mut field)?;
        if u64::try_from(received).ok() != Some(length) {
            return Err(cut_off());
        }
        fields.push(field);
    }
    return Ok(Some(fields));
}

/// Checks the format with fields that hold separators,
/// bytes that are not text,
/// and messages cut at every place.
#[cfg(test)]
#[path = "messages_tests.rs"]
mod messages_tests;
