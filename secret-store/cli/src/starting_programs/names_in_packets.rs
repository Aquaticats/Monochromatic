//! What:
//! Answers questions for the address of a name.
//! Why:
//! A program first asks for the address of a site.
//! In its own network every name leads to the same address,
//! and the connection itself then says which site it is for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // npm: dns-packet
//! ```

/// What:
/// How many bytes a question has before the first name.
/// Why:
/// The standard for these packets calls this part the header.
/// It is the same in questions and answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEADER = 12;
/// ```
const HEADER: usize = 12;

/// What:
/// How many bytes follow a name in a question.
/// Why:
/// Two say what is asked for,
/// and two say in which network,
/// which is always the internet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEHIND_THE_NAME = 4;
/// ```
const BEHIND_THE_NAME: usize = 4;

/// What:
/// What the two bytes are when the older kind of address is asked for.
/// Why:
/// It is the only kind that gets an address here.
/// For every other question the answer is empty,
/// and programs then use this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLDER_KIND = [0, 1];
/// ```
const OLDER_KIND: [u8; 2] = [0, 1];

/// What:
/// The marks of an answer.
/// Why:
/// They say that this is an answer,
/// that the question may be passed on,
/// and that nothing went wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IS_AN_ANSWER = [0x81, 0x80];
/// ```
const IS_AN_ANSWER: [u8; 2] = [0x81, 0x80];

/// What:
/// The answer that carries the address of this computer.
/// It begins with a reference to the name in the question.
/// Then come the kind,
/// the network,
/// how many seconds it counts,
/// the length and the address `127.0.0.1`.
/// Why:
/// It counts for one second,
/// because a program must not keep it for later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIS_COMPUTER = [0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 1, 0, 4, 127, 0, 0, 1];
/// ```
const THIS_COMPUTER: [u8; 16] = [0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 1, 0, 4, 127, 0, 0, 1];

/// What:
/// The answer to a question,
/// or `None` when it is no question that can be read.
/// Why:
/// A packet can hold anything,
/// so every step checks that it is long enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answer(question: Uint8Array): Uint8Array | undefined
/// ```
pub fn answer(question: &[u8]) -> Option<Vec<u8>> {
    let mut at: usize = HEADER;
    // A name is a row of parts,
    // each with its length in front,
    // and a length of 0 ends it.
    loop {
        let length: usize = usize::from(*question.get(at)?);
        at += 1 + length;
        if length == 0 {
            break;
        }
    }
    let end: usize = at + BEHIND_THE_NAME;
    let asked: &[u8] = question.get(HEADER..end)?;
    let is_older_kind: bool = question.get(at..at + OLDER_KIND.len())? == OLDER_KIND;
    let mut reply: Vec<u8> = question.get(..2)?.to_vec();
    reply.extend(IS_AN_ANSWER);
    // One question comes back,
    // with one answer or none,
    // and with nothing in the other two parts.
    reply.extend([0, 1, 0, u8::from(is_older_kind), 0, 0, 0, 0]);
    reply.extend(asked);
    if is_older_kind {
        reply.extend(THIS_COMPUTER);
    }
    return Some(reply);
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // names_in_packets.unit.test.ts
/// ```
#[cfg(test)]
#[path = "names_in_packets_tests.rs"]
mod tests;
