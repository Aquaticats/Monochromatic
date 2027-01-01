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
