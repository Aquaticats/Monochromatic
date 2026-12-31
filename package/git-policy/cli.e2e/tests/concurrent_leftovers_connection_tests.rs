//! What:
//!  Real bounded process and Unix-socket controls for connection observation.
//! Why:
//!  The socket answer must come from `/proc/<pid>/fd` on a process the test started itself,
//!  and its plain and exited states must match the captured TypeScript cases.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // client-connection-fixture.ts live socket, plain, exited and timeout cases
//! ```

use monochromatic_empty_home as _;

use git_policy_cli_e2e::concurrent_leftovers_connection::{
    ConnectionWait,
    RunningProcessState,
    holds_socket,
    wait_for_connection,
    wait_for_connection_with,
};
/// Integration tests compile as their own crate,
/// so share the unit test reader here.
/// The installed catalog does not parse the connection test inputs.
#[path = "../src/concurrent_leftovers_fixture.rs"]
pub mod concurrent_leftovers_fixture;

use concurrent_leftovers_fixture::{
    client_connection_fixture,
    scratch_directory,
};
use std::io::{
    BufRead,
    BufReader,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// What:
///  One started connection probe child that is always stopped and reaped.
/// Why:
///  A failed assertion must not leave the child or its Unix socket alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { child: ChildProcess; stop(): Promise<void> }
/// ```
struct ProbeProcess {
    /// The child process while it runs.
    child: Option<Child>,
}

/// Methods and cleanup for the probe child.
impl ProbeProcess {
    /// What:
    ///  Start the probe with an optional Unix socket path and wait for readiness.
    /// Why:
    ///  Descriptor observation is meaningful only after the socket is bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const child = spawn(probe, socket ? ['--socket', socket] : []);
    /// await waitForStdout(child, 'ready');
    /// ```
    fn start(socket: Option<&str>) -> Self {
        // What: Build the helper command.
        // Why: The helper either binds a Unix socket or holds no extra socket.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = spawn(bin, args, { stdio: ['pipe', 'pipe', 'pipe'] });
        // ```
        let mut command = Command::new(env!("CARGO_BIN_EXE_concurrent_leftovers_connection_probe"));
        if let Some(name) = socket {
            // What: Ask the helper to bind the abstract socket name.
            // Why: A bound Unix listener gives it one socket descriptor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // args.push('--socket', path);
            // ```
            command.arg("--socket").arg(name);
        }
        // What: Attach pipes for the ready line,
        //  diagnostics and the stop signal.
        // Why: The test reads readiness and closes standard input to stop it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stdio: ['pipe', 'pipe', 'pipe']
        // ```
        let child: Child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the connection probe starts");
        // What: Wrap the child so every exit path stops and reaps it.
        // Why: A panic must not leave a process behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const probe = { child };
        // ```
        let mut probe = Self {
            child: Some(child),
        };
        // What: Take the child's standard output pipe.
        // Why: The ready line arrives on it before descriptor checks begin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stdout = child.stdout;
        // ```
        let stdout = probe
            .child
            .as_mut()
            .and_then(|started_child| {
                return started_child.stdout.take();
            })
            .expect("the probe has a standard output pipe");
        // What: Read the ready line on a helper thread with a deadline.
        // Why: A failed start must not block the test forever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = await readReadyLine(stdout);
        // ```
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut line: String = String::new();
            let result = reader.read_line(&mut line);
            let _ = sender.send(result.map(|_| {
                return line;
            }));
        });
        // What: Wait at most five seconds for the ready line.
        // Why: The probe writes it immediately after binding or without a socket.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = await Promise.race([readReadyLine, timeout(5000)]);
        // ```
        let line: String = receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("the probe announces readiness in time")
            .expect("the probe ready line is readable");
        assert_eq!(line.trim(), "ready");
        // What: Return the running guarded probe.
        // Why: The test now observes its process number and descriptors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return probe;
        // ```
        return probe;
    }

    /// What:
    ///  Return the child's process number.
    /// Why:
    ///  The connection observer reads `/proc/<pid>/fd` for this number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return child.pid;
    /// ```
    fn pid(&self) -> u32 {
        // What: Read the process number of the still-running child.
        // Why: The probe lives until `stop` takes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.child.id();
        // ```
        return self
            .child
            .as_ref()
            .expect("the probe is still running")
            .id();
    }

    /// What:
    ///  Stop and reap the probe child.
    /// Why:
    ///  The exited process state is part of the captured expectation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// child.kill('SIGKILL'); await once(child, 'exit');
    /// ```
    fn stop(&mut self) {
        // What: Take the child out so cleanup happens once.
        // Why: Dropping the guard after `stop` must not wait for it again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = this.child; this.child = undefined;
        // ```
        if let Some(mut child) = self.child.take() {
            // What: Kill and reap the child process.
            // Why: The exited process must be gone before its descriptors are checked.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // child.kill('SIGKILL'); await once(child, 'exit');
            // ```
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Cleanup that stops a still-running probe child.
impl Drop for ProbeProcess {
    /// What:
    ///  Stop and reap the child if a test ended without calling `stop`.
    /// Why:
    ///  A failed assertion must not leave a probe process holding a socket.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finally { child.kill('SIGKILL'); }
    /// ```
    fn drop(&mut self) {
        // What: Reuse the single stop path.
        // Why: It drains the child and makes a second call harmless.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stop();
        // ```
        self.stop();
    }
}

/// What:
///  One process state supplied to the connection wait.
/// Why:
///  The wait reads only the process number and settlement callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { pid, isSettled: () => settled }
/// ```
struct ProbeState {
    /// Process number read by the descriptor check.
    pid: u32,
    /// Settlement answer returned to the wait.
    settled: bool,
}

/// Methods exposing the probe state through the connection boundary.
impl RunningProcessState for ProbeState {
    /// What:
    ///  Return the probe process number.
    /// Why:
    ///  The wait observes that process's descriptors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.pid
    /// ```
    fn pid(&self) -> u32 {
        // What: Return the stored process number.
        // Why: The borrowed state stays alive through the wait.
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
    ///  The test supplies the fixture's `isSettled` flag.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.settled
    /// ```
    fn is_settled(&self) -> bool {
        // What: Return the stored settled flag.
        // Why: The fixture controls which wait outcome is expected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.settled;
        // ```
        return self.settled;
    }
}

/// What:
///  Compare real socket,
///  plain and exited process observations with the captured cases.
/// Why:
///  `/proc/<pid>/fd` behavior must match TypeScript on a process this test starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await holdsSocket(socketHolder.pid)).toBe(true);
/// expect(await waitForConnection(socketHolder)).toBe('connected');
/// ```
#[tokio::test]
async fn concurrent_leftovers_real_process_connection_observations_match_capture() {
    let fixture = client_connection_fixture();
    // What: Create a disposable folder for the Unix socket.
    // Why: The socket stays under the package build tree and is removed on drop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = await mkdtempDisposable(...);
    // ```
    let root = scratch_directory("concurrent-leftovers-connection-");
    let unique_name: String = root
        .path()
        .file_name()
        .expect("the disposable root has a name")
        .to_string_lossy()
        .into_owned();
    let socket_name: String = format!("concurrent-leftovers-socket-{unique_name}");
    // What: Start a live child holding a Unix socket.
    // Why: One socket descriptor proves `holdsSocket` reads procfs correctly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const socketChild = await startProbe(socketPath);
    // ```
    let mut socket_probe = ProbeProcess::start(Some(socket_name.as_str()));
    let socket_pid: u32 = socket_probe.pid();
    // What: Find the captured live socket expectation.
    // Why: The fixture supplies the expected boolean.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = fixture.holdsSocket.find((entry) => entry.name.includes('unix socket'));
    // ```
    let socket_row = fixture
        .holds_socket
        .iter()
        .find(|entry| {
            return entry.name.contains("unix socket");
        })
        .expect("the fixture records the socket-holding process");
    // What: Ask whether the live socket holder has a socket.
    // Why: The answer must match the captured true value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await holdsSocket(socketPid)).toBe(socketRow.expected);
    // ```
    let has_socket: bool = holds_socket(socket_pid)
        .await
        .expect("the live socket holder is observable");
    assert_eq!(has_socket, socket_row.expected);
    assert!(has_socket);
    // What: Find the captured connected wait row.
    // Why: Its expected word is `connected`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = fixture.waitForConnection.find((entry) => entry.name === 'connected');
    // ```
    let connected_row = fixture
        .wait_for_connection
        .iter()
        .find(|entry| {
            return entry.name == "connected";
        })
        .expect("the fixture records the connected wait");
    // What: Wait for connection with the production bounds.
    // Why: An already-open socket returns connected after the first poll.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await waitForConnection({ pid: socketPid, isSettled: () => false })).toBe('connected');
    // ```
    let socket_state = ProbeState {
        pid: socket_pid,
        settled: connected_row.is_settled,
    };
    let connection: ConnectionWait = wait_for_connection(&socket_state)
        .await
        .expect("the connection wait succeeds");
    assert_eq!(connection.as_str(), connected_row.output.as_str());
    assert_eq!(connection, ConnectionWait::Connected);
    // What: Stop the socket holder and find its exited expectation.
    // Why: An ended process must report no socket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await stopProbe(socketProbe);
    // ```
    socket_probe.stop();
    let exited_row = fixture
        .holds_socket
        .iter()
        .find(|entry| {
            return entry.name.contains("exited process");
        })
        .expect("the fixture records the exited process");
    let exited_socket: bool = holds_socket(socket_pid)
        .await
        .expect("the ended process is observable");
    assert_eq!(exited_socket, exited_row.expected);
    assert!(!exited_socket);
    // What: Start a live child with no extra socket.
    // Why: A live process without a socket must answer false and reach timeout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plainChild = await startProbe();
    // ```
    let mut plain_probe = ProbeProcess::start(None);
    let plain_pid: u32 = plain_probe.pid();
    // What: Compare the plain child's socket answer with its captured row.
    // Why: Node's pipes and event descriptors are not sockets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await holdsSocket(plainPid)).toBe(false);
    // ```
    let plain_row = fixture
        .holds_socket
        .iter()
        .find(|entry| {
            return entry.name.contains("without extra sockets");
        })
        .expect("the fixture records the plain process");
    let plain_socket: bool = holds_socket(plain_pid)
        .await
        .expect("the plain process is observable");
    assert_eq!(plain_socket, plain_row.expected);
    assert!(!plain_socket);
    // What: Find the captured timeout wait row.
    // Why: Its expected word is `timeout`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = fixture.waitForConnection.find((entry) => entry.name === 'timeout');
    // ```
    let timeout_row = fixture
        .wait_for_connection
        .iter()
        .find(|entry| {
            return entry.name == "timeout";
        })
        .expect("the fixture records the timeout wait");
    // What: Wait for a socket with a short bounded deadline.
    // Why: A live plain process has no socket and reaches timeout without waiting a minute.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await waitForConnectionWith(state, 20ms, 2ms)).toBe('timeout');
    // ```
    let plain_state = ProbeState {
        pid: plain_pid,
        settled: timeout_row.is_settled,
    };
    let timed_out: ConnectionWait = wait_for_connection_with(
        &plain_state,
        Duration::from_millis(20),
        Duration::from_millis(2),
    )
    .await
    .expect("the bounded wait succeeds");
    assert_eq!(timed_out.as_str(), timeout_row.output.as_str());
    assert_eq!(timed_out, ConnectionWait::Timeout);
    // What: Stop the plain child.
    // Why: The test ends with no process left running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await stopProbe(plainProbe);
    // ```
    plain_probe.stop();
}
