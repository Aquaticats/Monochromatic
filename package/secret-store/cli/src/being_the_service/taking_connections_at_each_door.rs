//! What:
//! Takes connections on the three doors of the service,
//! answers them when no open file is left,
//! and keeps one descriptor in reserve for that moment.
//! Why:
//! One task accepts for all three doors,
//! so no other door can take the slot that the reserve frees for a refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // select([command.accept(), programs.accept(), ssh.accept()]); on EMFILE free one slot and refuse one client.
//! ```

/// What:
/// Files and folders,
/// and the one descriptor in reserve.
/// Why:
/// The reserved descriptor is an open file that the one accepting task uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// A value that several owners share,
/// and a value one task at a time may change.
/// Why:
/// The reserved descriptor is made once and refilled after every refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared; the event loop runs one task at a time.
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// What:
/// A length of time.
/// Why:
/// A failed accept waits this long before it asks again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// Writing on a connection,
/// and the two kinds of listening sockets and connections.
/// Why:
/// The command and SSH doors use Unix connections and the programs door uses TCP.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Server, Socket } from 'node:net';
/// ```
use tokio::{
    io::AsyncWriteExt,
    net::{
        TcpListener,
        TcpStream,
        UnixListener,
        UnixStream,
    },
};

/// What:
/// Answering a question,
/// and refusing one at once without reading it.
/// Why:
/// The command door either starts a task for the question or answers a full service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerQuestion, refuseNow } from './answering_the_command.ts';
/// ```
use crate::being_the_service::answering_the_command::{
    answer_question,
    refuse_now,
};

/// What:
/// What an answer needs besides the secrets.
/// Why:
/// A question of the command needs the person and the places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Around } from './who_asks.ts';
/// ```
use crate::being_the_service::who_asks::Around;

/// What:
/// Everything that a connection needs from the service,
/// and the handler of the programs door.
/// Why:
/// Both answer connections of programs and take the work count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Held } from '../passing_requests_on/what_the_service_holds.ts';
/// import { answerConnection } from '../passing_requests_on/the_go_between.ts';
/// ```
use crate::passing_requests_on::{
    the_go_between::answer_connection,
    what_the_service_holds::Held,
};

/// What:
/// Answering SSH programs and the refusal message of an agent.
/// Why:
/// A full service answers the SSH door with the agent's own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerSsh } from '../signing_in_with_ssh/the_agent.ts';
/// import { lengthOf, NOT_POSSIBLE } from '../signing_in_with_ssh/messages_of_an_agent.ts';
/// ```
use crate::signing_in_with_ssh::{
    messages_of_an_agent::{
        NOT_POSSIBLE,
        length_of,
    },
    the_agent::answer_ssh,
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
/// How long to wait after a connection could not be taken.
/// Why:
/// The usual reason is that too many are open.
/// Trying again at once would only use up a processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BREATHER = 100;
/// ```
const BREATHER: Duration = Duration::from_millis(100);

/// What:
/// What a client hears when every open file of the service is in use.
/// Why:
/// A client must hear that the service is full instead of nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_OPEN_FILE_LEFT = 'the service has no open file left';
/// ```
const NO_OPEN_FILE_LEFT: &str = "the service has no open file left";

/// What:
/// One open descriptor kept in reserve for a moment when the file table is full.
/// Why:
/// One descriptor serves all three doors:
/// a full table lets only one accept through at a time,
/// and each door would spend another descriptor for the same job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Reserve { #descriptor: File | undefined = openSync('/dev/null'); }
/// ```
pub(super) struct Reserve {
    /// The one open file,
    /// or nothing while a door uses its slot.
    descriptor: Mutex<Option<fs::File>>,
}

/// What:
/// Taking the reserved descriptor and opening it again.
/// Why:
/// The one accepting task uses it when the table is full.
impl Reserve {
    /// What:
    /// Opens one descriptor for the service.
    /// Why:
    /// A full table then has one slot to answer a client.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function open(): Reserve { return { descriptor: openSync('/dev/null') }; }
    /// ```
    pub(super) fn open() -> std::io::Result<Reserve> {
        return Ok(Reserve {
            descriptor: Mutex::new(Some(fs::File::open("/dev/null")?)),
        });
    }

    /// What:
    /// Gives the reserved descriptor to the caller.
    /// Why:
    /// Closing it frees the slot that the next accept uses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// take(): File | undefined { return this.#descriptor; }
    /// ```
    pub(super) fn take(&self) -> Option<fs::File> {
        return match self.descriptor.lock() {
            Ok(mut held) => held.take(),
            Err(_) => None,
        };
    }

    /// What:
    /// Opens the reserved descriptor again after a client was answered.
    /// Why:
    /// The next shortage of open files needs it as well.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refill(): void { this.#descriptor = openSync('/dev/null'); }
    /// ```
    pub(super) fn refill(&self) {
        match fs::File::open("/dev/null") {
            Ok(file) => {
                if let Ok(mut held) = self.descriptor.lock() {
                    *held = Some(file);
                }
            }
            Err(problem) => remark(&format!(
                "the reserved descriptor could not be opened again: {problem}"
            )),
        }
    }
}

/// What:
/// The three doors and what answers them.
/// Why:
/// One call takes them all as one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DoorsToServe = { held: Held; around: Around; person: number; forTheCommand: Server; forPrograms: Server; forSsh: Server; reserve: Reserve };
/// ```
pub(super) struct DoorsToServe<'a> {
    /// Everything the service holds.
    pub held: &'a Arc<Held>,
    /// What a question needs besides the secrets.
    pub around: &'a Arc<Around>,
    /// The person whose keys the SSH door serves.
    pub person: u32,
    /// Where questions arrive.
    pub for_the_command: &'a UnixListener,
    /// Where programs arrive.
    pub for_programs: &'a TcpListener,
    /// Where SSH programs arrive.
    pub for_ssh: &'a UnixListener,
    /// The one descriptor kept for a full table.
    pub reserve: &'a Arc<Reserve>,
}

/// What:
/// Takes connections on every door and starts one task for each.
/// Why:
/// One accepting task keeps the freed slot of a full table for its own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function takeEveryDoor(doors: DoorsToServe): Promise<void>
/// ```
pub(super) async fn take_every_door(doors: DoorsToServe<'_>) {
    let DoorsToServe {
        held,
        around,
        person,
        for_the_command,
        for_programs,
        for_ssh,
        reserve,
    } = doors;
    loop {
        tokio::select! {
            asked = for_the_command.accept() => match asked {
                Ok((connection, _)) => {
                    tokio::spawn(answer_question(
                        Arc::clone(held),
                        Arc::clone(around),
                        connection,
                    ));
                }
                Err(problem) => {
                    if no_open_file_is_left(&problem)
                        && let Some(freed) = reserve.take()
                    {
                        drop(freed);
                        match tokio::time::timeout(BREATHER, for_the_command.accept()).await {
                            Ok(Ok((connection, _))) => {
                                refuse_now(connection, String::from(NO_OPEN_FILE_LEFT)).await;
                            }
                            Ok(Err(again)) => remark(&format!("a connection has to wait: {again}")),
                            Err(_) => remark("a connection did not wait for the freed slot"),
                        }
                        reserve.refill();
                    } else {
                        take_a_breather(&problem).await;
                    }
                }
            },
            asked = for_programs.accept() => match asked {
                Ok((connection, _)) => {
                    tokio::spawn(answer_connection(Arc::clone(held), connection));
                }
                Err(problem) => {
                    if no_open_file_is_left(&problem)
                        && let Some(freed) = reserve.take()
                    {
                        drop(freed);
                        match tokio::time::timeout(BREATHER, for_programs.accept()).await {
                            Ok(Ok((connection, _))) => refuse_full_programs(connection).await,
                            Ok(Err(again)) => remark(&format!("a connection has to wait: {again}")),
                            Err(_) => remark("a connection did not wait for the freed slot"),
                        }
                        reserve.refill();
                    } else {
                        take_a_breather(&problem).await;
                    }
                }
            },
            asked = for_ssh.accept() => match asked {
                Ok((connection, _)) => {
                    tokio::spawn(answer_ssh(Arc::clone(held), person, connection));
                }
                Err(problem) => {
                    if no_open_file_is_left(&problem)
                        && let Some(freed) = reserve.take()
                    {
                        drop(freed);
                        match tokio::time::timeout(BREATHER, for_ssh.accept()).await {
                            Ok(Ok((connection, _))) => refuse_full_ssh(connection).await,
                            Ok(Err(again)) => remark(&format!("a connection has to wait: {again}")),
                            Err(_) => remark("a connection did not wait for the freed slot"),
                        }
                        reserve.refill();
                    } else {
                        take_a_breather(&problem).await;
                    }
                }
            },
        }
    }
}

/// What:
/// Whether an accept failed because no open file is left.
/// Why:
/// Those are the failures that the reserved descriptor answers,
/// and every other failure waits its moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isOutOfOpenFiles = (problem: Error) => [EMFILE, ENFILE].includes(problem.rawOsError);
/// ```
fn no_open_file_is_left(problem: &std::io::Error) -> bool {
    return matches!(problem.raw_os_error(), Some(libc::EMFILE | libc::ENFILE));
}

/// What:
/// Answers a program that the service has no open file left,
/// in the words of HTTP.
/// Why:
/// A program reads an answer line and a short text in the body.
/// It is written without reading its request,
/// so a silent client cannot hold the one free descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function refuseFullPrograms(socket: Socket): Promise<void>
/// ```
async fn refuse_full_programs(mut connection: TcpStream) {
    let body: String = format!("secret: {NO_OPEN_FILE_LEFT}\n");
    let answer: String = format!(
        "HTTP/1.1 {}\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
        hyper::StatusCode::SERVICE_UNAVAILABLE,
        body.len()
    );
    if let Err(problem) = connection.write_all(answer.as_bytes()).await {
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
/// Answers an SSH program that the service has no open file left,
/// with the agent's refusal message.
/// Why:
/// An SSH program understands that one message and goes on with another key.
/// It is written without reading its request,
/// so a silent client cannot hold the one free descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function refuseFullSsh(socket: Socket): Promise<void>
/// ```
async fn refuse_full_ssh(mut connection: UnixStream) {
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
/// Logs that a connection could not be taken,
/// and waits a moment.
/// Why:
/// The connection stays in line and is taken at the next try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takeABreather = (problem: Error) => { console.error(problem); return wait(BREATHER); };
/// ```
async fn take_a_breather(problem: &std::io::Error) {
    remark(&format!("a connection has to wait: {problem}"));
    tokio::time::sleep(BREATHER).await;
}
