//! What:
//!  Controls for the silent connections list and its bounded first-byte wait.
//! Why:
//!  The service ends the connection silent longest to win an open file back,
//!  and a first byte or a deadline ends a wait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('connections waiting for their first byte', () => {});
//! ```

/// What:
///  A value several tasks share.
/// Why:
///  The list belongs to one service and the test's connection tasks share it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
///  A length of time.
/// Why:
///  The timeout control waits only a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///  Unix sockets and their reading trait.
/// Why:
///  A first byte is read from one end of a socket pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { socketPair } from 'node:net';
/// ```
use tokio::{
    io::AsyncWriteExt,
    net::UnixStream,
};

/// What:
///  What this file tests.
/// Why:
///  The list and the first-byte wait are the subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectionsWaitingForTheirFirstByte, FirstByte, waitForAFirstByte } from './connections_waiting_for_their_first_byte.ts';
/// ```
use super::{
    ConnectionsWaitingForTheirFirstByte,
    FirstByte,
    wait_for_a_first_byte,
};

/// What:
///  The connection that began waiting first is the one ended,
///  and its task's acknowledgement releases the caller.
/// Why:
///  Only the task holding the connection can close its file and tell the client why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the longest waiting connection is ended first and its closed file is reported', async () => {});
/// ```
#[tokio::test]
async fn the_longest_waiting_connection_is_ended_first_and_its_closed_file_is_reported() {
    // What: `default` makes an empty list.
    // Why:  the test fills it with waiting connections of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = new ConnectionsWaitingForTheirFirstByte();
    // ```
    let owner: Arc<ConnectionsWaitingForTheirFirstByte> =
        Arc::new(ConnectionsWaitingForTheirFirstByte::default());
    // What: `begin` registers the first waiting connection.
    // Why:  it has waited longer than the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = ConnectionsWaitingForTheirFirstByte.begin(owner);
    // ```
    let mut first = ConnectionsWaitingForTheirFirstByte::begin(&owner);
    // What: `sleep` leaves a moment between the two beginnings.
    // Why:  the earlier moment names the connection silent longest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await sleep(5);
    // ```
    tokio::time::sleep(Duration::from_millis(5)).await;
    // What: `begin` registers the second waiting connection.
    // Why:  it must stay waiting when the first is ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = ConnectionsWaitingForTheirFirstByte.begin(owner);
    // ```
    let mut second = ConnectionsWaitingForTheirFirstByte::begin(&owner);
    // What: `tokio::spawn` runs the first task's wait for the ending notice.
    // Why:  the list only asks the task to end; the task answers when its file is closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstTask = (async () => { const ack = await first.toldToEnd(); ack?.(); return 'first'; })();
    // ```
    let first_task = tokio::spawn(async move {
        if let Some(done) = first.told_to_end().await {
            let _ = done.send(());
        }
        return "first";
    });
    // What: `tokio::spawn` runs the second task's wait as well.
    // Why:  the control checks that the second connection was not chosen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondTask = (async () => { const ack = await second.toldToEnd(); ack?.(); return 'second'; })();
    // ```
    let second_task = tokio::spawn(async move {
        if let Some(done) = second.told_to_end().await {
            let _ = done.send(());
        }
        return "second";
    });
    // What: `end_longest` chooses the earliest entry and awaits its acknowledgement.
    // Why:  the caller learns a silent connection was ended and its file closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await owner.endLongest()).toBe(true);
    // ```
    let ended: bool = owner.end_longest().await;
    // What: `assert!` checks a connection was ended.
    // Why:  two entries waited in the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ended).toBe(true);
    // ```
    assert!(ended, "an entry was ended");
    // What: `assert_eq!` checks the first task answered.
    // Why:  the connection silent longest is the one ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await firstTask).toBe('first');
    // ```
    assert_eq!(
        first_task.await.expect("the first task ran"),
        "first",
        "the first waiting connection is the one ended"
    );
    // What: `!is_finished` checks the second task still waits.
    // Why:  ending one connection must not end another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(secondTask.finished).toBe(false);
    // ```
    assert!(
        !second_task.is_finished(),
        "the second waiting connection was left alone"
    );
    // What: `abort` stops the second task so its check ends.
    // Why:  no test task is left running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // secondTask.cancel();
    // ```
    second_task.abort();
    // What: `await` waits for the aborted task to end and drop its guard.
    // Why:  the list must be empty before the empty-list check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await secondTask;
    // ```
    let _ = second_task.await;
    // What: `owner.end_longest` is asked again after the second guard is dropped.
    // Why:  the list is empty once the aborted task's guard drops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await owner.endLongest()).toBe(false);
    // ```
    assert!(
        !owner.end_longest().await,
        "an empty list ends no connection"
    );
}

/// What:
///  A first byte ends the wait and arrives in the caller's buffer;
///  a closed peer and a passed deadline have their own answers.
/// Why:
///  The command and SSH doors tell apart a coming message,
///  a gone client and a too-slow one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a first byte, a closed peer and a deadline each end the wait', async () => {});
/// ```
#[tokio::test]
async fn a_first_byte_a_closed_peer_and_a_deadline_each_end_the_wait() {
    // What: `default` makes an empty list.
    // Why:  each wait registers in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = new ConnectionsWaitingForTheirFirstByte();
    // ```
    let owner: Arc<ConnectionsWaitingForTheirFirstByte> =
        Arc::new(ConnectionsWaitingForTheirFirstByte::default());
    // What: `UnixStream::pair` makes two connected ends.
    // Why:  one end plays the connection and one plays its client.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [connection, client] = UnixStream.pair();
    // ```
    let (connection, mut client): (UnixStream, UnixStream) =
        UnixStream::pair().expect("a socket pair can be made");
    // What: `[u8; 1]` is a fixed one-byte buffer that receives the first byte.
    // Why:  the read takes the byte from the stream once for the door to use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstByte = new Uint8Array(1);
    // ```
    let mut first_byte: [u8; 1] = [0; 1];
    // What: `begin` registers this connection as silent.
    // Why:  the wait is told when its client sends a byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiting = ConnectionsWaitingForTheirFirstByte.begin(owner);
    // ```
    let mut waiting = ConnectionsWaitingForTheirFirstByte::begin(&owner);
    // What: `write_all` sends one byte from the client end.
    // Why:  the wait must end with the byte in the buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await client.writeAll(Uint8Array.of(65));
    // ```
    client
        .write_all(b"A")
        .await
        .expect("the client writes a byte");
    // What: `matches!` checks the wait ended with a ready byte.
    // Why:  the door can now read its message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await waitForAFirstByte(waiting, connection, WAITING_LIMIT, firstByte)).toBe('arrived');
    // ```
    let arrived: FirstByte = wait_for_a_first_byte(
        &mut waiting,
        &connection,
        Some(Duration::from_secs(1)),
        &mut first_byte,
    )
    .await;
    // What: `assert!` checks the byte is ready.
    // Why:  a timeout or a closing would fail the control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(arrived).toBe('arrived');
    // ```
    assert!(
        matches!(arrived, FirstByte::Arrived),
        "the wait ended with a byte ready"
    );
    // What: `assert_eq!` checks the byte arrived.
    // Why:  the first byte must reach the door whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(firstByte[0]).toBe(65);
    // ```
    assert_eq!(first_byte[0], b'A', "the first byte reached the buffer");
    // What: `drop` closes the client end.
    // Why:  a wait with a closed peer must end as closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // client.close();
    // ```
    drop(client);
    // What: `begin` registers a new wait for the closed test.
    // Why:  the previous wait is done.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiting = ConnectionsWaitingForTheirFirstByte.begin(owner);
    // ```
    let mut closing = ConnectionsWaitingForTheirFirstByte::begin(&owner);
    // What: `assert!` checks a closed peer is told apart.
    // Why:  the door returns without writing an answer to nobody.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await waitForAFirstByte(closing, connection, WAITING_LIMIT, firstByte)).toBe('closed');
    // ```
    assert!(
        matches!(
            wait_for_a_first_byte(
                &mut closing,
                &connection,
                Some(Duration::from_secs(1)),
                &mut first_byte,
            )
            .await,
            FirstByte::Closed
        ),
        "a closed peer ends the wait as closed"
    );
    // What: `UnixStream::pair` makes another pair for the deadline test.
    // Why:  its client stays connected and says nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [silentConnection, silentClient] = UnixStream.pair();
    // ```
    let (silent_connection, _silent_client): (UnixStream, UnixStream) =
        UnixStream::pair().expect("a second socket pair can be made");
    // What: `begin` registers the silent connection.
    // Why:  the deadline must end its wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiting = ConnectionsWaitingForTheirFirstByte.begin(owner);
    // ```
    let mut silent = ConnectionsWaitingForTheirFirstByte::begin(&owner);
    // What: `assert!` checks the short deadline ends the wait.
    // Why:  the command door refuses a client after its bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await waitForAFirstByte(silent, silentConnection, 10, firstByte)).toBe('timed-out');
    // ```
    assert!(
        matches!(
            wait_for_a_first_byte(
                &mut silent,
                &silent_connection,
                Some(Duration::from_millis(10)),
                &mut first_byte,
            )
            .await,
            FirstByte::TimedOut
        ),
        "the deadline ends the wait as timed out"
    );
}
