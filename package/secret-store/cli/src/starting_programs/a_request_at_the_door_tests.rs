//! What:
//! The tests of reading a request and talking to the service.
//! Why:
//! Every wrong request must stay away from the service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a request at the door', () => {});
//! ```

/// What:
/// Reading and writing on connections.
/// Why:
/// The tests use real local connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection, createServer } from 'node:net';
/// ```
use std::io::{
    Read,
    Write,
};

/// What:
/// Addresses of local connections.
/// Why:
/// Every test listens at a port Linux chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `AddressInfo`.
/// ```
use std::net::{
    SocketAddr,
    TcpListener,
    TcpStream,
};

/// What:
/// Sending data between test threads.
/// Why:
/// The fake service runs beside the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: promises.
/// ```
use std::sync::mpsc;

/// What:
/// A thread that runs beside the test.
/// Why:
/// A connection needs both sides at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// What:
/// A length of time.
/// Why:
/// The test for a silent program uses a short limit.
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
/// The pieces under test.
/// Why:
/// Every test checks one answer or one limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerOfService, askTheService, askedSite, readHeaders, writeAnAnswer } from './a_request_at_the_door.ts';
/// ```
use super::{
    AnswerOfService,
    ask_the_service,
    asked_site,
    read_headers,
    write_an_answer,
};

/// What:
/// A connected pair of local streams.
/// Why:
/// One side is read while the other writes.
fn pair() -> (TcpStream, TcpStream) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("can listen");
    let address = listener.local_addr().expect("has an address");
    let client = TcpStream::connect(address).expect("can connect");
    let (server, _) = listener.accept().expect("accepts");
    return (server, client);
}

/// A site that every service-answer test asks about.
fn a_site() -> super::SiteAtTheDoor {
    return asked_site(b"CONNECT example.test:443 HTTP/1.1\r\n\r\n")
        .expect("is a site");
}

/// A CONNECT request names its site and port,
/// also when the site is an IPv6 address.
#[test]
fn a_connect_request_names_its_site() {
    assert_eq!(
        asked_site(b"CONNECT example.test:443 HTTP/1.1\r\nHost: example.test:443\r\n\r\n")
            .expect("is a site")
            .authority(),
        "example.test:443"
    );
    assert_eq!(
        asked_site(b"CONNECT [::1]:8443 HTTP/1.1\r\n\r\n")
            .expect("is a site")
            .authority(),
        "[::1]:8443"
    );
}

/// A site is written anew from its checked parts.
#[test]
fn a_site_is_written_anew() {
    assert_eq!(
        asked_site(b"CONNECT a_b-c.D9:0443 HTTP/1.1\r\n\r\n")
            .expect("is a site")
            .authority(),
        "a_b-c.D9:443"
    );
}

/// A site that is not letters,
/// digits,
/// dots,
/// hyphens and underscores,
/// or an address in brackets,
/// one colon and a decimal port,
/// is refused.
#[test]
fn a_malformed_site_is_refused() {
    for target in [
        "user@host:443",
        "host:443/path",
        "host:",
        ":443",
        "host:abc",
        "host:1:2",
        "host:99999",
        "host:0",
        "[::1]:0",
        "[::1]",
        "[nothex]:443",
        "[::1%lo]:443",
        "host name:443",
        "host:44x",
    ] {
        let head = format!("CONNECT {target} HTTP/1.1\r\n\r\n");
        let refused = asked_site(head.as_bytes()).expect_err("is refused");
        assert!(!refused.is_empty(), "{target}");
    }
}

/// A header injected into the request line cannot reach the service.
#[test]
fn a_header_on_the_request_line_is_refused() {
    let head = b"CONNECT a:443\r\nOnly-In-The-Rules:no HTTP/1.1\r\n\r\n";
    assert!(asked_site(head).is_err());
}

/// A name of 700 characters is refused before it reaches a resolver or the service.
#[test]
fn a_very_long_name_is_refused() {
    let name = "a".repeat(700);
    let head = format!("CONNECT {name}:443 HTTP/1.1\r\n\r\n");
    let refused = asked_site(head.as_bytes()).expect_err("is refused");
    assert!(refused.contains("valid site"), "{refused}");
}

/// Anything that is not CONNECT is refused with a sentence.
#[test]
fn anything_but_connect_is_refused_with_a_sentence() {
    for head in [
        &b"GET / HTTP/1.1\r\nHost: example.test\r\n\r\n"[..],
        &b"POST / HTTP/1.1\r\nHost: example.test\r\n\r\n"[..],
        &b"not http\r\n\r\n"[..],
    ] {
        let refused = asked_site(head).expect_err("is refused");
        assert!(!refused.is_empty());
    }
    let refused = asked_site(b"GET / HTTP/1.1\r\n\r\n").expect_err("is refused");
    assert!(refused.contains("CONNECT"), "{refused}");
}

/// A CONNECT request without a port is refused.
#[test]
fn a_connect_request_without_a_port_is_refused() {
    let refused = asked_site(b"CONNECT example.test HTTP/1.1\r\n\r\n")
        .expect_err("is refused");
    assert!(refused.contains("port"), "{refused}");
}

/// A request longer than the limit is refused.
#[test]
fn the_longest_request_is_bounded() {
    let (mut server, mut client) = pair();
    let writer = thread::spawn(move || {
        let _ = client.write_all(b"GET / HTTP/1.1\r\nX: 12345678901234567890");
        let _ = client.flush();
        return client;
    });
    let refused = read_headers(&mut server, 32, Duration::from_secs(1))
        .expect_err("is refused");
    assert!(refused.contains("32"), "{refused}");
    drop(writer.join().expect("the writer ends"));
}

/// A program that says nothing for too long is refused.
#[test]
fn a_silent_program_does_not_hold_the_door() {
    let (mut server, client) = pair();
    let started = Instant::now();
    let refused = read_headers(&mut server, 32, Duration::from_millis(100))
        .expect_err("is refused");
    assert!(refused.contains("did not arrive"), "{refused}");
    assert!(started.elapsed() < Duration::from_secs(2));
    drop(client);
}

/// A program that closes before sending anything gets no answer.
#[test]
fn a_program_that_closes_early_gives_none() {
    let (mut server, client) = pair();
    drop(client);
    assert_eq!(
        read_headers(&mut server, 32, Duration::from_secs(1)).expect("can read"),
        None
    );
}

/// A refusal carries its sentence and its length.
#[test]
fn an_answer_carries_its_sentence() {
    let (mut server, mut client) = pair();
    write_an_answer(
        &mut server,
        400,
        "Bad Request",
        Some("the door only accepts CONNECT requests"),
    )
    .expect("can answer");
    drop(server);
    let mut answer = String::new();
    client.read_to_string(&mut answer).expect("can read");
    assert!(answer.starts_with("HTTP/1.1 400 Bad Request\r\n"), "{answer}");
    assert!(answer.contains("Content-Length: "), "{answer}");
    assert!(
        answer.ends_with("the door only accepts CONNECT requests\n"),
        "{answer}"
    );
}

/// What:
/// Runs a service that answers one fixed head and records what it got.
/// Why:
/// The test checks the header and the status that decides the path.
fn one_service_answer(
    status: &str,
) -> (SocketAddr, mpsc::Receiver<String>, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("can listen");
    let address = listener.local_addr().expect("has an address");
    let (sender, receiver) = mpsc::channel();
    let reply = status.to_owned();
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accepts");
        let mut head = Vec::new();
        let mut one = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            if stream.read(&mut one).expect("can read") == 0 {
                break;
            }
            head.push(one[0]);
        }
        sender
            .send(String::from_utf8_lossy(&head).into_owned())
            .expect("can record");
        let _ = stream.write_all(reply.as_bytes());
    });
    return (address, receiver, handle);
}

/// A 200 keeps the connection for the tunnel and the header marks the question.
#[test]
fn a_service_answer_tells_the_path() {
    let (address, received, service) =
        one_service_answer("HTTP/1.1 200 OK\r\nonly-in-the-rules: yes\r\n\r\n");
    let answer = ask_the_service(
        address,
        &a_site(),
        1024,
        Duration::from_secs(1),
    )
    .expect("can ask");
    assert!(matches!(answer, AnswerOfService::InTheRules(_)));
    let head = received.recv().expect("the service got a request");
    assert!(head.starts_with("CONNECT example.test:443 HTTP/1.1\r\n"), "{head}");
    assert!(
        head.to_ascii_lowercase()
            .contains("only-in-the-rules: yes\r\n"),
        "{head}"
    );
    service.join().expect("the service ends");
}

/// A 200 without the header counts as no permission and says why.
#[test]
fn a_service_answer_without_the_header_is_refused() {
    let (address, _received, service) = one_service_answer("HTTP/1.1 200 OK\r\n\r\n");
    let problem = ask_the_service(
        address,
        &a_site(),
        1024,
        Duration::from_secs(1),
    )
    .expect_err("fails");
    assert!(problem.contains("only-in-the-rules: yes"), "{problem}");
    service.join().expect("the service ends");
}

/// A 421 says the site is reached from inside the container.
#[test]
fn a_service_answer_421_goes_inside_the_container() {
    let (address, _received, service) =
        one_service_answer("HTTP/1.1 421 Not In The Rules\r\n\r\n");
    let answer = ask_the_service(
        address,
        &a_site(),
        1024,
        Duration::from_secs(1),
    )
    .expect("can ask");
    assert!(matches!(answer, AnswerOfService::NotInTheRules));
    service.join().expect("the service ends");
}

/// Any other answer is passed back as words for a 502.
#[test]
fn a_service_answer_403_is_other() {
    let (address, _received, service) =
        one_service_answer("HTTP/1.1 403 Forbidden\r\n\r\n");
    let answer = ask_the_service(
        address,
        &a_site(),
        1024,
        Duration::from_secs(1),
    )
    .expect("can ask");
    match answer {
        AnswerOfService::Other(status) => assert!(status.contains("403"), "{status}"),
        _ => panic!("is another answer"),
    }
    service.join().expect("the service ends");
}

/// A service that ends in the middle of its answer is an error,
/// not a wait.
#[test]
fn a_service_answer_that_ends_early_is_an_error() {
    let (address, _received, service) = one_service_answer("HTTP/1.1 200 OK\r\n");
    let started = Instant::now();
    let problem = ask_the_service(
        address,
        &a_site(),
        1024,
        Duration::from_secs(1),
    )
    .expect_err("fails");
    assert!(problem.contains("ended"), "{problem}");
    assert!(started.elapsed() < Duration::from_secs(2));
    service.join().expect("the service ends");
}

/// A service that does not answer gives an error in words.
#[test]
fn a_service_that_is_not_there_says_so() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("can listen");
    let address = listener.local_addr().expect("has an address");
    drop(listener);
    let problem = ask_the_service(
        address,
        &a_site(),
        1024,
        Duration::from_secs(1),
    )
    .expect_err("fails");
    assert!(problem.contains("could not be reached"), "{problem}");
}
