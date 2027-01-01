//! What:
//!  Captured-fixture controls for client connection observation.
//! Why:
//!  The constant,
//!  missing-process answer and bounded wait outcomes must match the TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // client-connection-fixture.ts cases
//! ```

use crate::concurrent_leftovers_connection::{
    CONNECTION_TIMEOUT_MS,
    ConnectionWait,
    RunningProcessState,
    holds_socket,
    wait_for_connection_with,
};
use crate::concurrent_leftovers_fixture::client_connection_fixture;
use std::time::Duration;

/// What:
///  One process state supplied by a test without starting a process.
/// Why:
///  The wait only needs a process number and a settlement callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { pid: 4294967295, isSettled: () => false }
/// ```
struct FixedProcessState {
    /// Process number read by the descriptor check.
    pid: u32,
    /// Settlement answer returned to the wait.
    settled: bool,
}

/// Methods exposing the fixed process facts through the wait boundary.
impl RunningProcessState for FixedProcessState {
    /// What:
    ///  Return the fixed process number.
    /// Why:
    ///  The wait reads descriptors for this number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.pid
    /// ```
    fn pid(&self) -> u32 {
        // What: Return the stored process number.
        // Why: The boundary borrows the state and does not own its value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.pid;
        // ```
        return self.pid;
    }

    /// What:
    ///  Return the fixed settlement answer.
    /// Why:
    ///  The wait checks settlement before and between descriptor polls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.settled
    /// ```
    fn is_settled(&self) -> bool {
        // What: Return the stored settled flag.
        // Why: The fixture pins both true and false outcomes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.settled;
        // ```
        return self.settled;
    }
}

/// What:
///  Compare the captured connection constant and fixture metadata.
/// Why:
///  The production wait must keep the recorded timeout value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(CONNECTION_TIMEOUT_MS).toBe(60_000);
/// ```
#[test]
fn connection_constant_and_fixture_metadata_match_capture() {
    let fixture = client_connection_fixture();
    // What: Compare the timeout constant with the captured number.
    // Why: Production waits and the TypeScript oracle share one bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(CONNECTION_TIMEOUT_MS).toBe(fixture.connectionTimeoutMilliseconds);
    // ```
    assert_eq!(
        fixture.connection_timeout_milliseconds,
        CONNECTION_TIMEOUT_MS
    );
    assert_eq!(fixture.schema_version, 1);
    assert_eq!(
        fixture.source.revision,
        "05ebeceef77c305fc473a743cab99ed153af6618"
    );
    assert!(fixture.source.files.iter().any(|file| {
        return file.ends_with("client-connection-fixture.ts");
    }));
    assert!(fixture.normalization.normalized_fields.is_empty());
    assert!(!fixture.normalization.note.is_empty());
    // What: Check the captured outcome words map through the enum.
    // Why: The fixture pins `connected`, `settled` and `timeout`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['connected', 'settled', 'timeout']
    // ```
    assert_eq!(ConnectionWait::Connected.as_str(), "connected");
    assert_eq!(ConnectionWait::Settled.as_str(), "settled");
    assert_eq!(ConnectionWait::Timeout.as_str(), "timeout");
}

/// What:
///  Compare the missing-process socket answer with the capture.
/// Why:
///  A process number with no `/proc` directory holds no socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await holdsSocket(4294967295)).toBe(false);
/// ```
#[tokio::test]
async fn missing_process_holds_no_socket() {
    let fixture = client_connection_fixture();
    // What: Find the captured missing process case.
    // Why: The fixture supplies the process number category and expected boolean.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = fixture.holdsSocket.find((entry) => entry.name === 'process number that does not exist');
    // ```
    let row = fixture
        .holds_socket
        .iter()
        .find(|entry| {
            return entry.name.contains("does not exist");
        })
        .expect("the fixture records the missing process case");
    // What: Ask whether the missing process holds a socket.
    // Why: Missing `/proc/<pid>/fd` must return false rather than an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await holdsSocket(4294967295)).toBe(row.expected);
    // ```
    let actual: bool = holds_socket(4_294_967_295)
        .await
        .expect("a missing process is not an error");
    assert_eq!(actual, row.expected);
}

/// What:
///  Compare waiting on a settled process with the captured outcome.
/// Why:
///  Settlement ends the wait before the bounded timeout passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await waitForConnection({ pid, isSettled: () => true })).toBe('settled');
/// ```
#[tokio::test]
async fn settled_process_wait_matches_capture() {
    let fixture = client_connection_fixture();
    // What: Find the captured settled wait row.
    // Why: Its output word is the oracle for this branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = fixture.waitForConnection.find((entry) => entry.name === 'settled');
    // ```
    let row = fixture
        .wait_for_connection
        .iter()
        .find(|entry| {
            return entry.name == "settled";
        })
        .expect("the fixture records the settled wait");
    // What: Build the fixed settled process state.
    // Why: The wait checks only the pid and settlement callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const running = { pid: 4294967295, isSettled: () => true };
    // ```
    assert!(!row.pid_kind.is_empty());
    let running = FixedProcessState {
        pid: 4_294_967_295,
        settled: row.is_settled,
    };
    // What: Run the wait with the production timeout and poll interval.
    // Why: A settled process ends on the first poll without waiting a minute.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await waitForConnection(running);
    // ```
    let outcome: ConnectionWait =
        crate::concurrent_leftovers_connection::wait_for_connection(&running)
            .await
            .expect("the settled wait succeeds");
    assert_eq!(outcome.as_str(), row.output.as_str());
    assert_eq!(outcome, ConnectionWait::Settled);
}

/// What:
///  Exercise the timeout branch with a short bounded wait.
/// Why:
///  The captured timeout row needs a bounded real wait without sleeping a minute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await waitForConnection(running)).toBe('timeout');
/// ```
#[tokio::test]
async fn timeout_wait_matches_capture_without_long_sleep() {
    let fixture = client_connection_fixture();
    // What: Find the captured timeout wait row.
    // Why: Its output word is the oracle for this branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = fixture.waitForConnection.find((entry) => entry.name === 'timeout');
    // ```
    let row = fixture
        .wait_for_connection
        .iter()
        .find(|entry| {
            return entry.name == "timeout";
        })
        .expect("the fixture records the timeout wait");
    // What: Build a running process state without a socket.
    // Why: The wait must reach its deadline and return timeout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const running = { pid: 4294967295, isSettled: () => false };
    // ```
    let running = FixedProcessState {
        pid: 4_294_967_295,
        settled: row.is_settled,
    };
    // What: Wait with a short explicit timeout and poll interval.
    // Why: The branch is reached without waiting the production minute.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await waitForConnectionWith(running, 15ms, 2ms);
    // ```
    let outcome: ConnectionWait = wait_for_connection_with(
        &running,
        Duration::from_millis(15),
        Duration::from_millis(2),
    )
    .await
    .expect("the bounded wait succeeds");
    assert_eq!(outcome.as_str(), row.output.as_str());
    assert_eq!(outcome, ConnectionWait::Timeout);
}
