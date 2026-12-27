//! What:
//! Tests that each connection at the door gets only its own answer.
//! Why:
//! A late answer or a waiting site must not reach another connection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('serving connections at the door', () => {});
//! ```

/// What:
/// Reading and writing on connections.
/// Why:
/// The test reads the marker that names the site it reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams.
/// ```
use std::io::{
    Read,
    Write,
};

/// What:
/// Addresses and connections.
/// Why:
/// The helper and the two sites use real local sockets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer, connect } from 'node:net';
/// ```
use std::net::{
    SocketAddr,
    TcpListener,
    TcpStream,
};

/// What:
/// Borrowed and owned file numbers.
/// Why:
/// The socket of the site is handed through the helper connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number.
/// ```
use std::os::fd::{
    AsFd,
    OwnedFd,
};

/// What:
/// A connection within this computer.
/// Why:
/// It stands in for the connection between the two helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// Sharing the helper connection between the test's calls.
/// Why:
/// Both requests use the same connection to the helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JavaScript runs on one thread.
/// ```
use std::sync::Mutex;

/// What:
/// A thread that runs beside the test.
/// Why:
/// The helper must answer while the test waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// What:
/// A length of time.
/// Why:
/// The timeout for the first site is short so the test stays quick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// The function under test.
/// Why:
/// It asks the helper inside for a connection to one site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { reachFromInside } from './serving_connections_at_the_door.ts';
/// ```
use super::reach_from_inside;

/// What:
/// The pieces that carry sockets and messages between the helpers.
/// Why:
/// The stand-in helper speaks both the old and the new form of a request,
/// so the same test shows the defect and the fixed behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { receiveSockets, sendSockets } from './sockets_and_mounts_between_namespaces.ts';
/// ```
use crate::starting_programs::sockets_and_mounts_between_namespaces::{
    receive_sockets,
    send_sockets,
};

/// What:
/// How long the slow site waits before its answer.
/// Why:
/// It must outlast the short timeout of the request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_ANSWER = 300;
/// ```
const SLOW_ANSWER: Duration = Duration::from_millis(300);

/// What:
/// How long the request waits for its answer.
/// Why:
/// It must give up before the slow site answers,
/// without waiting for the door's full limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_WAIT = 100;
/// ```
const SHORT_WAIT: Duration = Duration::from_millis(100);

/// What:
/// Starts a site that sends one marker byte and closes.
/// Why:
/// The marker shows which site a connection reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startASite(marker: number): Address;
/// ```
fn start_a_site(marker: u8) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a site listens");
    let address = listener.local_addr().expect("the site has an address");
    thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let _ = stream.write_all(&[marker]);
    });
    return address;
}

/// What:
/// Reads one line from a helper connection.
/// Why:
/// The new form of a request carries one line naming its site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readALine(stream: Socket): Promise<string>;
/// ```
fn read_a_line(stream: &mut UnixStream) -> String {
    let mut line: Vec<u8> = Vec::new();
    let mut one = [0u8; 1];
    loop {
        match stream.read(&mut one) {
            Ok(0) => break,
            Ok(_) => {
                line.push(one[0]);
                if one[0] == b'\n' {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let text: String = String::from_utf8_lossy(&line).into_owned();
    return text.trim_end().to_owned();
}

/// What:
/// Plays the helper inside the container for the test.
/// Why:
/// It answers the slow site late and the fast site at once,
/// over the connection the outer helper gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerAsTheInnerHelper(channel: Socket, slow: Address, fast: Address): void;
/// ```
fn answer_as_the_inner_helper(
    mut channel: UnixStream,
    slow: SocketAddr,
    fast: SocketAddr,
) {
    let mut message = [0u8; 4096];
    loop {
        let (received, sockets) = match receive_sockets(&channel, &mut message) {
            Ok(answer) => answer,
            Err(_) => return,
        };
        if received == 0 && sockets.is_empty() {
            return;
        }
        let Ok([request]) = <[OwnedFd; 1]>::try_from(sockets) else {
            let text: String = String::from_utf8_lossy(&message[..received]).into_owned();
            let authority: String = text.trim().to_owned();
            let target: SocketAddr = if authority.starts_with("slow.") {
                thread::sleep(SLOW_ANSWER);
                slow
            } else {
                fast
            };
            match TcpStream::connect(target) {
                Ok(stream) => {
                    let _ = send_sockets(&channel, b"C", &[stream.as_fd()]);
                }
                Err(_) => {
                    let _ = channel.write_all(b"Eno site\n");
                }
            }
            continue;
        };
        let mut request = UnixStream::from(request);
        let authority: String = read_a_line(&mut request);
        let target: SocketAddr = if authority.starts_with("slow.") {
            thread::sleep(SLOW_ANSWER);
            slow
        } else {
            fast
        };
        match TcpStream::connect(target) {
            Ok(stream) => {
                let _ = send_sockets(&request, b"C", &[stream.as_fd()]);
            }
            Err(_) => {
                let _ = request.write_all(b"Eno site\n");
            }
        }
    }
}

/// What:
/// A late answer after a timeout does not become the answer of the next request.
/// Why:
/// The next request must reach its own site,
/// not the site of the timed out one.
#[test]
fn a_late_answer_does_not_go_to_the_next_request() {
    let slow = start_a_site(b'A');
    let fast = start_a_site(b'B');
    let (outer, inner) = UnixStream::pair().expect("the helper pair is made");
    let helper = thread::spawn(move || {
        answer_as_the_inner_helper(inner, slow, fast);
    });
    let channel = Mutex::new(outer);
    let started = Instant::now();
    let first = reach_from_inside(&channel, "slow.test:443", SHORT_WAIT);
    let first_failed = first.is_err();
    let first_fast = started.elapsed() < Duration::from_secs(2);
    thread::sleep(SLOW_ANSWER);
    let second = reach_from_inside(&channel, "fast.test:443", SHORT_WAIT);
    let mut marker = [0u8; 1];
    let marker_result = match second {
        Ok(mut stream) => stream.read(&mut marker).map(|read| {
            assert_eq!(read, 1, "the fast site sends its marker");
            return marker[0];
        }),
        Err(words) => Err(std::io::Error::other(words)),
    };
    drop(channel);
    let _ = helper.join();
    assert!(first_failed, "the slow site must time out");
    assert!(first_fast, "the timeout uses the short wait given to it");
    assert_eq!(
        marker_result.expect("the next request reaches its own site"),
        b'B',
        "the next request must reach the fast site, not the late slow site"
    );
}
