//! What:
//! Takes a question from a connection and sends the answer back.
//! Why:
//! Who asks is found out here,
//! from Linux and not from the question.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function answerQuestion(held: Held, around: Around, connection: Socket): Promise<void>
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A connection can break off at any time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

/// What:
/// A point in time.
/// Why:
/// The bound of a question is counted from when its connection was taken,
/// across the wait for its first byte and the rest of its line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()`.
/// ```
use std::time::Instant;

/// What:
/// A value that several owners share.
/// Why:
/// Several questions can be answered at the same time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// Reading a line and writing on a connection within this computer.
/// Why:
/// A question is one line and so is its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline/promises';
/// ```
use tokio::{
    io::{
        AsyncBufReadExt,
        AsyncReadExt,
        AsyncWriteExt,
        BufReader,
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
/// Deciding on an answer.
/// Why:
/// This file only carries it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerTo, Around, Caller } from './answers.ts';
/// ```
use crate::being_the_service::{
    answers::answer_to,
    who_asks::{
        Around,
        Caller,
    },
};

/// What:
/// How long a connection may say nothing before it is refused,
/// what a client hears when no file is left,
/// and the list of silent connections.
/// Why:
/// A connection that says nothing must not hold its task and the service for ever,
/// and a lost reserve ends the longest waiting one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EVICTED_FOR_NO_OPEN_FILE_LEFT, WAITING_LIMIT } from '../passing_requests_on/how_busy_it_is.ts';
/// import { FirstByte, waitForAFirstByte } from '../passing_requests_on/connections_waiting_for_their_first_byte.ts';
/// ```
use crate::passing_requests_on::{
    connections_waiting_for_their_first_byte::{
        FirstByte,
        wait_for_a_first_byte,
    },
    how_busy_it_is::{
        EVICTED_FOR_NO_OPEN_FILE_LEFT,
        WAITING_LIMIT,
    },
};

/// What:
/// Everything that the service holds.
/// Why:
/// The answer is made out of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Held } from '../passing_requests_on/what_the_service_holds.ts';
/// ```
use crate::passing_requests_on::what_the_service_holds::Held;

/// What:
/// Turning messages into lines and back.
/// Why:
/// The command uses the same functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { asLine, fromLine } from '../speaking_with_the_service/one_message_at_a_time.ts';
/// ```
use crate::speaking_with_the_service::one_message_at_a_time::{
    LONGEST_QUESTION,
    as_line,
    from_line,
};

/// What:
/// Questions and answers.
/// Why:
/// One comes in and the other goes out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, Question } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    Question,
};

/// What:
/// Answers the question on one connection.
/// Why:
/// A failure concerns only whoever asked,
/// and the service goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerQuestion(held: Held, around: Around, connection: Socket): Promise<void>
/// ```
pub async fn answer_question(
    held: Arc<Held>,
    around: Arc<Around>,
    connection: UnixStream,
) {
    let _begun = held.work.begin();
    if let Err(problem) = read_and_answer(held, around, connection).await {
        remark(&format!("a question was not answered: {problem}"));
    }
}

/// What:
/// Reads the question,
/// decides and writes the answer.
/// Why:
/// Deciding can wait for the disk,
/// so it happens on a thread of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readAndAnswer(held: Held, around: Around, connection: Socket): Promise<void>
/// ```
async fn read_and_answer(
    held: Arc<Held>,
    around: Arc<Around>,
    mut connection: UnixStream,
) -> io::Result<()> {
    let caller: Caller = caller_on(&connection)?;
    let begun: Instant = Instant::now();
    let mut line: Vec<u8> = Vec::new();
    // What:
    // Waits for the first byte of the question for the bound every local connection has,
    // and lets the service end this silent connection to win an open file back.
    // Why:
    // A client that says nothing must hear one line and lose its place,
    // unless the service needs its file for another client first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiting = held.work.waitingForAFirstByte();
    // const first = await waitForAFirstByte(waiting, connection, WAITING_LIMIT - begun.elapsed());
    // ```
    let mut registration = held.work.waiting_for_a_first_byte();
    let first_left: std::time::Duration = WAITING_LIMIT.saturating_sub(begun.elapsed());
    let mut first_byte: [u8; 1] = [0; 1];
    let first: FirstByte = wait_for_a_first_byte(
        &mut registration,
        &connection,
        Some(first_left),
        &mut first_byte,
    )
    .await;
    drop(registration);
    match first {
        FirstByte::Evicted(ack) => {
            refuse_now(&mut connection, String::from(EVICTED_FOR_NO_OPEN_FILE_LEFT)).await;
            drop(connection);
            if let Some(done) = ack {
                let _ = done.send(());
            }
            return Ok(());
        }
        FirstByte::TimedOut => {
            let why: String = format!(
                "the question did not arrive within {} seconds",
                WAITING_LIMIT.as_secs()
            );
            connection
                .write_all(&as_line(&Answer::Refused {
                    why,
                })?)
                .await?;
            return connection.shutdown().await;
        }
        FirstByte::Problem(problem) => return Err(problem),
        FirstByte::Arrived => line.push(first_byte[0]),
        FirstByte::Closed => {}
    }
    // What:
    // Reads the rest of the question under what is left of the same bound.
    // Why:
    // A client that stops in the middle must hear one line and lose its place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = await Promise.race([readUntilNewline(connection), timeout(WAITING_LIMIT - begun.elapsed())]);
    // ```
    let read_ahead: u64 = u64::try_from(line.len()).expect("one byte fits in u64");
    let mut reader =
        BufReader::new((&mut connection).take(LONGEST_QUESTION.saturating_sub(read_ahead)));
    let reading = reader.read_until(b'\n', &mut line);
    let rest_left: std::time::Duration = WAITING_LIMIT.saturating_sub(begun.elapsed());
    let arrived_in_time = tokio::time::timeout(rest_left, reading).await;
    drop(reader);
    let received: io::Result<usize> = match arrived_in_time {
        Ok(arrived) => arrived,
        Err(_) => {
            let why: String = format!(
                "the question did not arrive within {} seconds",
                WAITING_LIMIT.as_secs()
            );
            connection
                .write_all(&as_line(&Answer::Refused {
                    why,
                })?)
                .await?;
            return connection.shutdown().await;
        }
    };
    let _ = received?;
    let answer: Answer = match from_line::<Question>(&line) {
        Ok(question) => {
            let work = move || return answer_to(&held, &around, caller, &question);
            tokio::task::spawn_blocking(work).await?
        }
        Err(problem) => Answer::Refused {
            why: problem.to_string(),
        },
    };
    connection.write_all(&as_line(&answer)?).await?;
    return connection.shutdown().await;
}

/// What:
/// Answers whatever is asked with a refusal.
/// Why:
/// A service that cannot start still says why.
/// Without an answer the person would only see that nothing works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function refuse(connection: Socket, why: string): Promise<void>
/// ```
pub async fn refuse(
    mut connection: UnixStream,
    why: String,
) {
    let mut line: Vec<u8> = Vec::new();
    // The question is read first,
    // because Linux throws the answer away when something was left unread.
    // What:
    // Waits for the question only for the bound every local connection has.
    // Why:
    // A client that says nothing must still hear the refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = await Promise.race([readUntilNewline(connection), timeout(WAITING_LIMIT)]);
    // ```
    let mut reader = BufReader::new((&mut connection).take(LONGEST_QUESTION));
    let reading = reader.read_until(b'\n', &mut line);
    let waiting = tokio::time::timeout(WAITING_LIMIT, reading).await;
    drop(reader);
    let read: io::Result<usize> = match waiting {
        Ok(arrived) => arrived,
        Err(_) => Ok(0),
    };
    let sent: io::Result<()> = match (
        read,
        as_line(&Answer::Refused {
            why,
        }),
    ) {
        (Ok(_), Ok(answer)) => connection.write_all(&answer).await,
        (Err(problem), _) | (_, Err(problem)) => Err(problem),
    };
    if let Err(problem) = sent {
        remark(&format!("a refusal could not be sent: {problem}"));
    }
    if let Err(problem) = connection.shutdown().await {
        remark(&format!(
            "a refusal could not close the connection: {problem}"
        ));
    }
}

/// What:
/// Answers with a refusal at once,
/// without waiting for a question.
/// Why:
/// A service with no open file left has one place to answer a waiting client,
/// and a client that says nothing must not hold it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function refuseNow(connection: Socket, why: string): Promise<void>
/// ```
pub async fn refuse_now(
    connection: &mut UnixStream,
    why: String,
) {
    let sent: io::Result<()> = match as_line(&Answer::Refused {
        why,
    }) {
        Ok(answer) => connection.write_all(&answer).await,
        Err(problem) => Err(problem),
    };
    if let Err(problem) = sent {
        remark(&format!("a refusal could not be sent: {problem}"));
    }
    if let Err(problem) = connection.shutdown().await {
        remark(&format!(
            "a refusal could not close the connection: {problem}"
        ));
    }
}

/// What:
/// Who is at the other end of a connection.
/// Why:
/// Linux wrote this down when the connection was made.
/// The program cannot change it afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callerOn(connection: Socket): Caller // SO_PEERCRED
/// ```
fn caller_on(connection: &UnixStream) -> io::Result<Caller> {
    let who: tokio::net::unix::UCred = connection.peer_cred()?;
    // Linux uses a signed number here,
    // and there is none when the program is in a container of its own.
    let number: Option<u32> = who
        .pid()
        .and_then(|signed| return u32::try_from(signed).ok());
    let Some(process) = number.filter(|found| return *found != 0) else {
        return Err(io::Error::other(
            "Linux does not say which program asks, as for one in a container",
        ));
    };
    return Ok(Caller {
        process,
        person: who.uid(),
        group: who.gid(),
    });
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // answering_the_command.unit.test.ts
/// ```
#[cfg(test)]
#[path = "answering_the_command_tests.rs"]
mod tests;
