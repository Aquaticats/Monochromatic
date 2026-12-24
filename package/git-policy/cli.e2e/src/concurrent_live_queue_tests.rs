//! The worker in this test stands for the test process only.
//! No process is started or killed.

/// Exercise the live queue's mapping and its socket read.
use super::{
    ConnectionWait,
    QueueConnection,
    connection_of,
    observed,
};
/// Use the ledger outcome required by the worker interface.
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// The worker trait also covers killing and awaiting the child.
/// The queue only observes it.
use crate::concurrent_worker_process::{
    RunningWorkerProcess,
    WorkerFuture,
};
/// The test owns the connected socket pair for the duration of the positive control.
use std::os::unix::net::UnixStream;

/// A closed worker must bypass the socket probe even if its process ID still has a socket.
struct Client {
    pid: Option<u32>,
    ended: bool,
}

/// Any attempt to settle or stop the test process is an error.
impl RunningWorkerProcess for Client {
    /// Return a real local process ID or no evidence.
    fn process_id(&self) -> Option<u32> {
        return self.pid;
    }

    /// The control chooses which side of client exit to observe.
    fn is_settled(&self) -> bool {
        return self.ended;
    }

    /// Probing a connection must never finish the pending commit.
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        panic!("the socket reader tried to reap the client");
    }

    /// Neither an error nor a successful connection should signal the process.
    fn kill(&self) -> WorkerFuture<'_, ()> {
        panic!("the socket reader tried to stop the client");
    }
}

/// Every answer stays distinct in the caller's report.
#[test]
fn a_deadline_does_not_prove_a_connection_or_an_exit() {
    assert_eq!(observed(ConnectionWait::Timeout), QueueConnection::Timeout);
    assert_eq!(
        observed(ConnectionWait::Connected),
        QueueConnection::Connected
    );
    assert_eq!(observed(ConnectionWait::Settled), QueueConnection::Settled);
}

/// Obtain a real kernel socket,
/// then mark the same client settled without closing the socket.
#[tokio::test]
async fn client_exit_overrides_a_socket_still_visible_at_the_same_pid() {
    let _pair = UnixStream::pair().expect("a private connected socket pair");
    let mut client = Client {
        pid: Some(std::process::id()),
        ended: false,
    };
    assert_eq!(connection_of(&client).await, Ok(QueueConnection::Connected));
    client.ended = true;
    assert_eq!(connection_of(&client).await, Ok(QueueConnection::Settled));
}

/// A recorded client without an OS identity gives no basis for claiming it connected.
#[tokio::test]
async fn a_live_worker_must_name_its_process() {
    let client = Client {
        pid: None,
        ended: false,
    };
    let reason = connection_of(&client).await.expect_err("no process");
    assert!(reason.contains("no process ID"), "{reason}");
}
