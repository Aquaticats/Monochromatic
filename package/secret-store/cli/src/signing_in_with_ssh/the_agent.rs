//! What:
//! Answers SSH programs.
//! Why:
//! A `secret shell` tells them where to ask.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! server.on('connection', connection => answerSsh(held, person, connection));
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A program can break off at any time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

/// What:
/// A value that several owners share.
/// Why:
/// Signing happens on a thread of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// Reading and writing on a connection within this computer.
/// Why:
/// A program can ask several things on one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use tokio::{
    io::{
        AsyncReadExt,
        AsyncWriteExt,
    },
    net::UnixStream,
};

/// What:
/// Writes a line beside the answer.
/// Why:
/// A reader that has gone away must not end the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::remark;

/// What:
/// Everything that the service holds.
/// Why:
/// The rules and the keys are in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Held } from '../passing_requests_on/what_the_service_holds.ts';
/// ```
use crate::passing_requests_on::what_the_service_holds::Held;

/// What:
/// The keys and the messages.
/// Why:
/// This file only brings them together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keysForSsh, sign } from './keys_for_ssh.ts';
/// ```
use crate::signing_in_with_ssh::{
    keys_for_ssh::{
        keys_for_ssh,
        sign,
    },
    messages_of_an_agent::{
        LENGTH,
        NOT_POSSIBLE,
        Request,
        length_of,
        read_request,
        signed,
        the_list,
    },
};

/// What:
/// The longest message that is read.
/// Why:
/// It is the limit that OpenSSH has for its own agent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_MESSAGE = 256 * 1024;
/// ```
const LONGEST_MESSAGE: u32 = 256 * 1024;

/// What:
/// Answers one SSH program until it closes the connection.
/// Why:
/// `person` is the only one who may use these keys.
/// The place of the connection is closed to others already,
/// and this is checked once more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerSsh(held: Held, person: number, connection: Socket): Promise<void>
/// ```
pub async fn answer_ssh(
    held: Arc<Held>,
    person: u32,
    connection: UnixStream,
) {
    let _begun = held.work.begin();
    if let Err(problem) = answer_all(&held, person, connection).await {
        remark(&format!("an SSH program was not answered: {problem}"));
    }
}

/// What:
/// Reads one message after the other and answers each.
/// Why:
/// The program goes away without a word when it has what it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerAll(held: Held, person: number, connection: Socket): Promise<void>
/// ```
async fn answer_all(
    held: &Arc<Held>,
    person: u32,
    mut connection: UnixStream,
) -> io::Result<()> {
    if connection.peer_cred()?.uid() != person {
        return Err(io::Error::other("these keys belong to somebody else"));
    }
    loop {
        let mut length: [u8; LENGTH] = [0; LENGTH];
        match connection.read_exact(&mut length).await {
            Ok(_) => {}
            Err(end) if end.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
            Err(problem) => return Err(problem),
        }
        let announced: u32 = u32::from_be_bytes(length);
        if announced > LONGEST_MESSAGE {
            return Err(io::Error::other("its message is too long"));
        }
        let mut message: Vec<u8> = Vec::new();
        (&mut connection)
            .take(u64::from(announced))
            .read_to_end(&mut message)
            .await?;
        let for_thread: Arc<Held> = Arc::clone(held);
        let work = move || return answer(&for_thread, &read_request(&message));
        let reply: Vec<u8> = tokio::task::spawn_blocking(work).await?;
        connection.write_all(&length_of(reply.len())).await?;
        connection.write_all(&reply).await?;
    }
}

/// What:
/// Answers one request.
/// Why:
/// With a mistake in the rules there are no keys,
/// as everywhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answer(held: Held, request: Request): Uint8Array
/// ```
fn answer(
    held: &Held,
    request: &Request,
) -> Vec<u8> {
    let Ok(rules) = held.rules.current() else {
        return NOT_POSSIBLE.to_vec();
    };
    match request {
        Request::List => {
            let mut listed: Vec<(Vec<u8>, String)> = Vec::new();
            for key in keys_for_ssh(held, &rules) {
                listed.push((key.public_half, key.name));
            }
            return the_list(&listed);
        }
        Request::Sign {
            key,
            data,
            flags,
        } => {
            for own in keys_for_ssh(held, &rules) {
                if own.public_half != *key {
                    continue;
                }
                match sign(&own, data, *flags) {
                    Ok(signature) => return signed(&signature),
                    Err(problem) => remark(&format!("{} did not sign: {problem}", own.name)),
                }
            }
            return NOT_POSSIBLE.to_vec();
        }
        Request::SomethingElse => return NOT_POSSIBLE.to_vec(),
    }
}
