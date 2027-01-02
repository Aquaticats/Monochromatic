//! What:
//! The messages between an SSH program and an agent.
//! Why:
//! They are described in the document that OpenSSH calls `PROTOCOL.agent`.
//! Only two questions are answered here.
//! Adding or removing keys is not possible,
//! because the rules decide which there are.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Request = 'list' | { key: Uint8Array; data: Uint8Array; flags: number } | 'something else';
//! ```

/// What:
/// The number of the question which keys there are.
/// Why:
/// It is the first byte of the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST = 11;
/// ```
pub(super) const LIST: u8 = 11;

/// What:
/// The number of the answer with the keys.
/// Why:
/// It is the first byte of the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LIST = 12;
/// ```
const THE_LIST: u8 = 12;

/// What:
/// The number of the request to sign something.
/// Why:
/// It is the first byte of the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGN = 13;
/// ```
const SIGN: u8 = 13;

/// What:
/// The number of the answer with the signature.
/// Why:
/// It is the first byte of the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNED = 14;
/// ```
const SIGNED: u8 = 14;

/// What:
/// The answer to everything that is not possible.
/// Why:
/// SSH programs then go on with another key or say that it did not work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_POSSIBLE = [5];
/// ```
pub const NOT_POSSIBLE: [u8; 1] = [5];

/// What:
/// How many bytes say how long something is.
/// Why:
/// It is the same for messages and for the parts in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LENGTH = 4;
/// ```
pub const LENGTH: usize = 4;

/// What:
/// What an SSH program wants.
/// Why:
/// Everything that is not answered is one kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = 'list' | { key: Uint8Array; data: Uint8Array; flags: number } | 'something else';
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Request {
    /// Which keys are there?
    List,
    /// Sign this.
    Sign {
        /// The public half of the key to sign with.
        key: Vec<u8>,
        /// What to sign.
        data: Vec<u8>,
        /// Wishes about how to sign.
        flags: u32,
    },
    /// Something that this agent does not do,
    /// or a message that cannot be read.
    SomethingElse,
}

/// What:
/// Reads one message without its length.
/// Why:
/// A message that breaks off is treated like one that is not known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRequest(message: Uint8Array): Request
/// ```
pub fn read_request(message: &[u8]) -> Request {
    return match message.split_first() {
        Some((&LIST, _)) => Request::List,
        Some((&SIGN, rest)) => read_sign(rest).unwrap_or(Request::SomethingElse),
        _ => Request::SomethingElse,
    };
}

/// What:
/// Reads the three parts of a request to sign.
/// Why:
/// Each step gives back what is left behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSign(message: Uint8Array): Request | undefined
/// ```
fn read_sign(message: &[u8]) -> Option<Request> {
    let (key, behind_the_key) = take_part(message)?;
    let (data, behind_the_data) = take_part(behind_the_key)?;
    let (flags, _) = behind_the_data.split_first_chunk::<LENGTH>()?;
    return Some(Request::Sign {
        key: key.to_vec(),
        data: data.to_vec(),
        flags: u32::from_be_bytes(*flags),
    });
}

/// What:
/// Takes one part from the front.
/// Its length stands before it.
/// Why:
/// A length that is longer than the message gives nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takePart(message: Uint8Array): [Uint8Array, Uint8Array] | undefined
/// ```
fn take_part(message: &[u8]) -> Option<(&[u8], &[u8])> {
    let (length, rest) = message.split_first_chunk::<LENGTH>()?;
    return rest.split_at_checked(usize::try_from(u32::from_be_bytes(*length)).ok()?);
}

/// What:
/// Adds a part with its length to a message.
/// Why:
/// All answers are made of such parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addPart(message: number[], part: Uint8Array): void
/// ```
fn add_part(
    message: &mut Vec<u8>,
    part: &[u8],
) {
    message.extend(length_of(part.len()));
    message.extend(part);
}

/// What:
/// A length as SSH writes it.
/// Why:
/// Nothing here gets near the largest number that fits.
/// If it did,
/// the other side would refuse the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lengthOf = (length: number) => { const bytes = Buffer.alloc(4); bytes.writeUInt32BE(length); return bytes; };
/// ```
pub fn length_of(length: usize) -> [u8; LENGTH] {
    return u32::try_from(length).unwrap_or(u32::MAX).to_be_bytes();
}

/// What:
/// The answer with the public halves of the keys and their names.
/// Why:
/// The program compares them with what the other computer accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theList(keys: { publicHalf: Uint8Array; name: string }[]): Uint8Array
/// ```
pub fn the_list(keys: &[(Vec<u8>, String)]) -> Vec<u8> {
    let mut message: Vec<u8> = vec![THE_LIST];
    message.extend(length_of(keys.len()));
    for (public_half, name) in keys {
        add_part(&mut message, public_half);
        add_part(&mut message, name.as_bytes());
    }
    return message;
}

/// What:
/// The answer with a signature.
/// Why:
/// It proves to the other computer that somebody here has the key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed(signature: Uint8Array): Uint8Array
/// ```
pub fn signed(signature: &[u8]) -> Vec<u8> {
    let mut message: Vec<u8> = vec![SIGNED];
    add_part(&mut message, signature);
    return message;
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // messages_of_an_agent.unit.test.ts
/// ```
#[cfg(test)]
#[path = "messages_of_an_agent_tests.rs"]
mod tests;
