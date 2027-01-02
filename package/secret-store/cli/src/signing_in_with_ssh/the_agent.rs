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
/// A length of time.
/// Why:
/// A program that is refused gets a bound of its own for its request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: number.
/// ```
use std::time::Duration;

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
/// How long a connection may say nothing before it is refused.
/// Why:
/// A program that says nothing must not hold its task and the service for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WAITING_LIMIT } from '../passing_requests_on/how_busy_it_is.ts';
/// ```
use crate::passing_requests_on::how_busy_it_is::WAITING_LIMIT;

/// What:
///  The list of silent connections and the wait for an SSH program's first byte.
/// Why:
///  A silent SSH program can be ended to win the reserve back while it still may speak much later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirstByte, waitForAFirstByte } from '../passing_requests_on/connections_waiting_for_their_first_byte.ts';
/// ```
use crate::passing_requests_on::connections_waiting_for_their_first_byte::{
    FirstByte,
    wait_for_a_first_byte,
};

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
        // What:
        // Waits for the first byte of the next message without a bound,
        // and lets the service end this silent connection to win an open file back.
        // Why:
        // A program keeps its connection to the agent open and may sign much later,
        // after a slow server or a person has answered.
        // An answer nobody asked for would stand in front of the real one,
        // and its sign-in would fail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waiting = held.work.waitingForAFirstByte();
        // const first = await waitForAFirstByte(waiting, connection, undefined);
        // if (await readSome(connection, length, 1) === 0) return;
        // ```
        let mut registration = held.work.waiting_for_a_first_byte();
        let first: FirstByte =
            wait_for_a_first_byte(&mut registration, &connection, None, &mut length[..1]).await;
        drop(registration);
        match first {
            FirstByte::Evicted(ack) => {
                // It has been silent for long,
                // and another client waits for its file:
                // only a request that is here already is taken first.
                refuse_an_ssh_program(&mut connection, Duration::ZERO).await;
                drop(connection);
                if let Some(done) = ack {
                    let _ = done.send(());
                }
                return Ok(());
            }
            FirstByte::Arrived => {}
            FirstByte::Closed => return Ok(()),
            FirstByte::Problem(problem) => return Err(problem),
            FirstByte::TimedOut => {
                unreachable!("the SSH door has no bound for a silent program")
            }
        }
        // What:
        // Waits for the rest of the length only for the bound every local connection has.
        // Why:
        // A message that has begun is whole at once,
        // and a program that stops in the middle must lose its place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await Promise.race([readExact(connection, 3), timeout(WAITING_LIMIT)]);
        // ```
        match tokio::time::timeout(WAITING_LIMIT, connection.read_exact(&mut length[1..])).await {
            Ok(Ok(_)) => {}
            Ok(Err(problem)) => return Err(problem),
            Err(_) => {
                refuse_an_ssh_program(&mut connection, Duration::ZERO).await;
                return Ok(());
            }
        }
        let announced: u32 = u32::from_be_bytes(length);
        if announced > LONGEST_MESSAGE {
            return Err(io::Error::other("its message is too long"));
        }
        let mut message: Vec<u8> = Vec::new();
        // What:
        // Waits for the rest of the message only for the same bound.
        // Why:
        // A program that stops in the middle of a message must hear one message and lose its place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = await Promise.race([readToEnd(take(connection, announced)), timeout(WAITING_LIMIT)]);
        // ```
        let reading_message = tokio::time::timeout(
            WAITING_LIMIT,
            (&mut connection)
                .take(u64::from(announced))
                .read_to_end(&mut message),
        )
        .await;
        match reading_message {
            Ok(Ok(_)) => {}
            Ok(Err(problem)) => return Err(problem),
            Err(_) => {
                refuse_an_ssh_program(&mut connection, Duration::ZERO).await;
                return Ok(());
            }
        }
        let for_thread: Arc<Held> = Arc::clone(held);
        let work = move || return answer(&for_thread, &read_request(&message));
        let reply: Vec<u8> = tokio::task::spawn_blocking(work).await?;
        connection.write_all(&length_of(reply.len())).await?;
        connection.write_all(&reply).await?;
    }
}

/// What:
/// Reads one request of an SSH program and throws it away.
/// Why:
/// A program that is still writing its request when its connection closes
/// fails on that write and never reads the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function takeOneRequest(connection: Socket): Promise<void>
/// ```
async fn take_one_request(connection: &mut UnixStream) -> io::Result<()> {
    let mut length: [u8; LENGTH] = [0; LENGTH];
    connection.read_exact(&mut length).await?;
    let announced: u32 = u32::from_be_bytes(length).min(LONGEST_MESSAGE);
    let mut thrown_away: Vec<u8> = Vec::new();
    connection
        .take(u64::from(announced))
        .read_to_end(&mut thrown_away)
        .await?;
    return Ok(());
}

/// What:
/// Answers an SSH program that the service cannot serve with the agent's refusal message,
/// and waits for its request no longer than `limit`.
/// Why:
/// An SSH program understands that one message and goes on with another key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function refuseAnSshProgram(connection: Socket, limit: number): Promise<void>
/// ```
pub async fn refuse_an_ssh_program(
    connection: &mut UnixStream,
    limit: Duration,
) {
    // A program that says nothing within the limit,
    // or goes away,
    // is refused all the same.
    let _taken = tokio::time::timeout(limit, take_one_request(connection)).await;
    let mut answer: Vec<u8> = Vec::new();
    answer.extend_from_slice(&length_of(NOT_POSSIBLE.len()));
    answer.extend_from_slice(&NOT_POSSIBLE);
    if let Err(problem) = connection.write_all(&answer).await {
        remark(&format!(
            "a full-service answer could not be sent: {problem}"
        ));
    }
    if let Err(problem) = connection.shutdown().await {
        remark(&format!(
            "a full-service answer could not close the connection: {problem}"
        ));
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

///  The controls of this file,
///  which are built only for testing.
/// Why:
///  They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the_agent.unit.test.ts
/// ```
#[cfg(test)]
#[path = "the_agent_tests.rs"]
mod tests;
