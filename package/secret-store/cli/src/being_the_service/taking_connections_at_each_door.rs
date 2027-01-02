//! What:
//! Takes connections on the three doors of the service,
//! answers them when no open file is left,
//! and wins the descriptor kept in reserve back when another open took it.
//! Why:
//! One task accepts for all three doors,
//! so a full file table answers a waiting client and the accepted connection's number becomes the next reserve.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // select([command.accept(), programs.accept(), ssh.accept()]); on EMFILE give one slot and refuse one client.
//! ```

/// What:
/// Standard input and output errors.
/// Why:
/// The accept errors and the failure of duplicating a descriptor are reported in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`.
/// ```
use std::io;

/// What:
/// A value that several owners share,
/// and a descriptor type that gives up its raw number.
/// Why:
/// The kept reserve is shared by the one accepting task and the connections that can be ended,
/// and an accepted standard stream gives its number to the reserve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// A descriptor type that gives its number up without closing it.
/// Why:
/// `keep_number_of` replaces the connection's open file at that number with the standing file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a socket's raw file descriptor.
/// ```
use std::os::fd::IntoRawFd;

/// What:
/// A length of time.
/// Why:
/// A failed accept waits this long before it asks again,
/// and a refused program may send its request for this long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// Writing and reading a connection,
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
        UnixListener,
        UnixStream,
    },
};

/// What:
/// One open file kept in reserve for a full file table.
/// Why:
/// The kept number is given up for one accept and replaced with the connection's own number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenFileInReserve } from '@monochromatic-dev/open-file-kept-in-reserve/ts';
/// ```
use monochromatic_open_file_kept_in_reserve::OpenFileInReserve;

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
/// the handler of the programs door,
/// the silent connections list and the words a full table says.
/// Why:
/// Both answer connections of programs and end the longest silent one to win the reserve back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Held } from '../passing_requests_on/what_the_service_holds.ts';
/// import { answerConnection } from '../passing_requests_on/the_go_between.ts';
/// import { NO_OPEN_FILE_LEFT, REFUSED_REQUEST_LIMIT } from '../passing_requests_on/how_busy_it_is.ts';
/// ```
use crate::passing_requests_on::{
    how_busy_it_is::NO_OPEN_FILE_LEFT,
    the_go_between::{
        answer_connection,
        refuse_full_programs,
    },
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
/// The three doors and what answers them.
/// Why:
/// One call takes them all as one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DoorsToServe = { held: Held; around: Around; person: number; forTheCommand: Server; forPrograms: Server; forSsh: Server; reserve: OpenFileInReserve };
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
    /// The one file kept for a full table.
    pub reserve: &'a Arc<OpenFileInReserve>,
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
                    if no_open_file_is_left(&problem) {
                        refuse_one_command_from_a_full_table(held, reserve, for_the_command).await;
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
                    if no_open_file_is_left(&problem) {
                        refuse_one_program_from_a_full_table(held, reserve, for_programs).await;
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
                    if no_open_file_is_left(&problem) {
                        refuse_one_ssh_program_from_a_full_table(held, reserve, for_ssh).await;
                    } else {
                        take_a_breather(&problem).await;
                    }
                }
            },
        }
    }
}

/// What:
/// Wins the held reserve back after another open took its freed number.
/// Why:
/// A lost reserve is won back by ending the longest silent connection and never by waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function winTheReserveBack(held: Held, reserve: OpenFileInReserve): Promise<boolean>
/// ```
async fn win_the_reserve_back(
    held: &Arc<Held>,
    reserve: &Arc<OpenFileInReserve>,
) -> bool {
    let outcome: io::Result<bool> = reserve
        .win_back(|| {
            return async {
                return held.work.end_longest_waiting_for_a_first_byte().await;
            };
        })
        .await;
    return match outcome {
        Ok(true) => true,
        Ok(false) => {
            remark("the reserve could not be won back: no silent connection is left to end");
            false
        }
        Err(problem) => {
            remark(&format!("the reserve could not be won back: {problem}"));
            false
        }
    };
}

/// What:
/// Restores the held reserve after a full-table accept failed for another reason.
/// Why:
/// The service must not keep running without the reserve it gave up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function restoreTheReserve(held: Held, reserve: OpenFileInReserve): Promise<void>
/// ```
async fn restore_the_reserve(
    held: &Arc<Held>,
    reserve: &Arc<OpenFileInReserve>,
) {
    if !reserve.is_held() {
        let _recovered: bool = win_the_reserve_back(held, reserve).await;
    }
}

/// What:
/// Takes one waiting command client at a full table and refuses it in words.
/// Why:
/// The accepted connection's own number becomes the next reserve without ever standing free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function refuseOneCommandFromAFullTable(held, reserve, listener): Promise<void>
/// ```
async fn refuse_one_command_from_a_full_table(
    held: &Arc<Held>,
    reserve: &Arc<OpenFileInReserve>,
    listener: &UnixListener,
) {
    loop {
        if !reserve.is_held() && !win_the_reserve_back(held, reserve).await {
            return;
        }
        reserve.give_up();
        match tokio::time::timeout(BREATHER, listener.accept()).await {
            Ok(Ok((mut connection, _))) => {
                refuse_now(&mut connection, String::from(NO_OPEN_FILE_LEFT)).await;
                match connection.into_std() {
                    Ok(standard) => keep_the_connection_number(reserve, standard),
                    Err(problem) => remark(&format!(
                        "a connection could not be kept as the reserve: {problem}"
                    )),
                }
                return;
            }
            Ok(Err(again)) if no_open_file_is_left(&again) => {}
            Ok(Err(again)) => {
                remark(&format!("a connection has to wait: {again}"));
                restore_the_reserve(held, reserve).await;
                return;
            }
            Err(_) => {
                remark("a connection did not wait for the freed slot");
                restore_the_reserve(held, reserve).await;
                return;
            }
        }
    }
}

/// What:
/// Takes one waiting program at a full table,
/// reads its request and answers it is full.
/// Why:
/// The request is taken before the refusal so the refusal is not lost to a reset,
/// and the accepted connection's number becomes the next reserve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function refuseOneProgramFromAFullTable(held, reserve, listener): Promise<void>
/// ```
async fn refuse_one_program_from_a_full_table(
    held: &Arc<Held>,
    reserve: &Arc<OpenFileInReserve>,
    listener: &TcpListener,
) {
    loop {
        if !reserve.is_held() && !win_the_reserve_back(held, reserve).await {
            return;
        }
        reserve.give_up();
        match tokio::time::timeout(BREATHER, listener.accept()).await {
            Ok(Ok((mut connection, _))) => {
                refuse_full_programs(&mut connection, NO_OPEN_FILE_LEFT).await;
                match connection.into_std() {
                    Ok(standard) => keep_the_connection_number(reserve, standard),
                    Err(problem) => remark(&format!(
                        "a connection could not be kept as the reserve: {problem}"
                    )),
                }
                return;
            }
            Ok(Err(again)) if no_open_file_is_left(&again) => {}
            Ok(Err(again)) => {
                remark(&format!("a connection has to wait: {again}"));
                restore_the_reserve(held, reserve).await;
                return;
            }
            Err(_) => {
                remark("a connection did not wait for the freed slot");
                restore_the_reserve(held, reserve).await;
                return;
            }
        }
    }
}

/// What:
/// Takes one waiting SSH program at a full table and answers it with the agent's refusal.
/// Why:
/// The accepted connection's own number becomes the next reserve without ever standing free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function refuseOneSshProgramFromAFullTable(held, reserve, listener): Promise<void>
/// ```
async fn refuse_one_ssh_program_from_a_full_table(
    held: &Arc<Held>,
    reserve: &Arc<OpenFileInReserve>,
    listener: &UnixListener,
) {
    loop {
        if !reserve.is_held() && !win_the_reserve_back(held, reserve).await {
            return;
        }
        reserve.give_up();
        match tokio::time::timeout(BREATHER, listener.accept()).await {
            Ok(Ok((mut connection, _))) => {
                refuse_full_ssh(&mut connection).await;
                match connection.into_std() {
                    Ok(standard) => keep_the_connection_number(reserve, standard),
                    Err(problem) => remark(&format!(
                        "a connection could not be kept as the reserve: {problem}"
                    )),
                }
                return;
            }
            Ok(Err(again)) if no_open_file_is_left(&again) => {}
            Ok(Err(again)) => {
                remark(&format!("a connection has to wait: {again}"));
                restore_the_reserve(held, reserve).await;
                return;
            }
            Err(_) => {
                remark("a connection did not wait for the freed slot");
                restore_the_reserve(held, reserve).await;
                return;
            }
        }
    }
}

/// What:
/// Turns an accepted connection's number into the next reserved file.
/// Why:
/// The connection is taken out of the runtime's watch before `dup2` replaces its open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepTheConnectionNumber(reserve: OpenFileInReserve, connection: IntoRawFd): void
/// ```
fn keep_the_connection_number<T: IntoRawFd>(
    reserve: &Arc<OpenFileInReserve>,
    connection: T,
) {
    if let Err(problem) = reserve.keep_number_of(connection) {
        remark(&format!(
            "the connection's number could not become the reserve: {problem}"
        ));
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
fn no_open_file_is_left(problem: &io::Error) -> bool {
    return matches!(problem.raw_os_error(), Some(libc::EMFILE | libc::ENFILE));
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
async fn refuse_full_ssh(connection: &mut UnixStream) {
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
async fn take_a_breather(problem: &io::Error) {
    remark(&format!("a connection has to wait: {problem}"));
    tokio::time::sleep(BREATHER).await;
}
