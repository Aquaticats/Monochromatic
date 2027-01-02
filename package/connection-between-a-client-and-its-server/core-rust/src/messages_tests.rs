//! Tests that a message comes back exactly as it was sent,
//! and that a message cut off anywhere is a failure.

/// What:
///     The two functions under test,
///     from the module this file belongs to.
/// Why:
///     Every test sends with one and reads with the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage, writeMessage } from './messages_between_client_and_server.ts';
/// ```
use super::{
    MAX_FIELDS,
    MAX_MESSAGE_BYTES,
    read_message,
    write_message,
};

/// Fields that would break a format built on separators:
/// nothing at all,
/// a zero byte,
/// line ends,
/// quotes,
/// a character of several bytes,
/// and bytes that are not text.
const HOSTILE_FIELDS: [&[u8]; 6] = [
    b"",
    b"a\0b",
    b"line\r\nline",
    b"\"quoted\" 'text' \\",
    "雪 é".as_bytes(),
    &[0xff, 0xfe, 0x80],
];

/// What:
///     Sends two messages one after the other and reads both back,
///     then meets the end of the connection.
/// Why:
///     The second message shows that reading the first took no byte too many.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(readMessage(connection), HOSTILE_FIELDS);
/// ```
#[test]
fn messages_come_back_as_they_were_sent() -> std::io::Result<()> {
    let mut connection = Vec::new();
    write_message(&mut connection, &HOSTILE_FIELDS)?;
    write_message(&mut connection, &[])?;
    let mut reader = connection.as_slice();
    let first = read_message(&mut reader)?.expect("the first message");
    assert_eq!(first, HOSTILE_FIELDS);
    let second = read_message(&mut reader)?.expect("the second message");
    assert!(second.is_empty());
    assert!(read_message(&mut reader)?.is_none());
    return Ok(());
}

/// What:
///     A message claiming more bytes or fields than the bounds allows is refused at once,
///     from four bytes alone.
/// Why:
///     A peer must not make the reader wait for or reserve memory without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.throws(() => readMessage(tooManyFields));
/// assert.throws(() => readMessage(tooLongField));
/// ```
#[test]
fn a_message_over_a_bound_is_refused_without_waiting_for_its_bytes() -> std::io::Result<()> {
    // What:     `(MAX_FIELDS + 1).to_le_bytes()` is the field count beyond the bound, four bytes.
    // Why:      No field follows it, so only an early refusal can answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tooMany = u32Bytes(MAX_FIELDS + 1);
    // ```
    let too_many_fields = u32::try_from(MAX_FIELDS + 1)
        .expect("the bound fits a u32")
        .to_le_bytes();
    // `let mut reader: &[u8] = ...` lends the four bytes as a reader; `&mut reader` passes its current place.
    let mut reader: &[u8] = &too_many_fields;
    let too_many_error = read_message(&mut reader).expect_err("too many fields is refused");
    assert_eq!(too_many_error.kind(), std::io::ErrorKind::InvalidData);
    // What:     One field whose length is one byte over the bound follows the count in eight bytes.
    // Why:      Its bytes never come, so the refusal must happen on the length alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tooLong = concat(u32Bytes(1), u32Bytes(MAX_MESSAGE_BYTES + 1));
    // ```
    let mut too_long_field: Vec<u8> = Vec::new();
    too_long_field.extend_from_slice(&1u32.to_le_bytes());
    too_long_field.extend_from_slice(
        &u32::try_from(MAX_MESSAGE_BYTES + 1)
            .expect("the bound fits a u32")
            .to_le_bytes(),
    );
    // `&too_long_field` views the buffer as bytes for the reader.
    let mut too_long_reader: &[u8] = &too_long_field;
    let too_long_error = read_message(&mut too_long_reader).expect_err("too long is refused");
    assert_eq!(too_long_error.kind(), std::io::ErrorKind::InvalidData);
    return Ok(());
}

/// What:
///     Cuts a message after each of its bytes and reads what is left.
/// Why:
///     Half a link must never open,
///     so every cut has to be a failure.
///     Only a connection closed before the first byte is a normal end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let end = 1; end < message.length; end += 1) assert.throws(() => readMessage(message.subarray(0, end)));
/// ```
#[test]
fn a_message_cut_off_anywhere_is_a_failure() -> std::io::Result<()> {
    let mut message = Vec::new();
    write_message(&mut message, &HOSTILE_FIELDS)?;
    for end in 1..message.len() {
        let mut reader = &message[..end];
        assert!(read_message(&mut reader).is_err(), "cut after {end} bytes");
    }
    return Ok(());
}
