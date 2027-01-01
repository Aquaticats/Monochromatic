//! What:
//! Sends real requests through the service.
//! Why:
//! The rules are checked elsewhere.
//! Here it counts what arrives at a site,
//! and that nothing is held back on the way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('passing requests on', () => {});
//! ```

/// What:
/// A site and a program.
/// Why:
/// Every test starts them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clientSettings, REAL, Trial } from './a_program_and_a_site.ts';
/// ```
use crate::a_program_and_a_site::{
    REAL,
    Trial,
    client_settings,
};

/// What:
/// Counting between tasks and sharing.
/// Why:
/// Some tests look at how many requests arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JavaScript runs on one thread.
/// ```
use std::sync::{
    Arc,
    atomic::Ordering,
};

/// What:
/// Texts that come in pieces.
/// Why:
/// One test sends and reads piece by piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: ReadableStream.
/// ```
use http_body_util::{
    BodyExt,
    Empty,
    Full,
    StreamBody,
};

/// What:
/// Parts of `hyper`.
/// Why:
/// The program speaks through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Request and Response.
/// ```
use hyper::{
    HeaderMap,
    Request,
    StatusCode,
    body::{
        Buf,
        Bytes,
        Frame,
    },
    client::conn::{
        http1,
        http2,
    },
};

/// What:
/// What fits `hyper` to `tokio`.
/// Why:
/// The connections of the tests are those of `tokio`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: Node.js has only one kind.
/// ```
use hyper_util::rt::{
    TokioExecutor,
    TokioIo,
};

/// What:
/// Reading and writing on a connection.
/// Why:
/// A websocket is only bytes here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { once } from 'node:events';
/// ```
use tokio::{
    io::{
        AsyncReadExt,
        AsyncWriteExt,
    },
    net::TcpStream,
};

/// What:
/// A line of pieces as a stream.
/// Why:
/// The program holds back its second piece until the first came back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: ReadableStream.
/// ```
use tokio_stream::wrappers::ReceiverStream;

/// The only secret goes to `localhost`,
/// in one header or one field of the address.
const RULES: &str = r#"{ "secrets": { "KEY": { "goesTo": ["localhost"], "sentIn": ["authorization"], "sentInAddress": ["key"] } } }"#;

/// What:
/// Sends one request in HTTP/1.1 or HTTP/2 and gives back the number and the text of the answer.
/// Why:
/// Most tests differ only in what they send.
async fn ask(
    trial: &Trial,
    version: &[u8],
    request: Request<Full<Bytes>>,
) -> (StatusCode, String) {
    let connection = TokioIo::new(
        trial
            .connect(&trial.listed.authority, &trial.ours, version)
            .await
            .expect("can connect"),
    );
    let answer = if version == b"h2" {
        let (mut sender, driver) = http2::handshake(TokioExecutor::new(), connection)
            .await
            .expect("can begin");
        tokio::spawn(driver);
        sender.send_request(request).await.expect("an answer comes")
    } else {
        let (mut sender, driver) = http1::handshake(connection).await.expect("can begin");
        tokio::spawn(driver);
        sender.send_request(request).await.expect("an answer comes")
    };
    let status: StatusCode = answer.status();
    let text = answer
        .into_body()
        .collect()
        .await
        .expect("the answer is complete")
        .to_bytes();
    return (status, String::from_utf8_lossy(&text).into_owned());
}

/// What:
/// A request without a text and with a key in the usual header.
/// Why:
/// HTTP/2 wants the name of the site in the address and HTTP/1.1 in a header.
fn request(
    version: &[u8],
    authority: &str,
    path: &str,
    key: &str,
) -> Request<Full<Bytes>> {
    let builder = if version == b"h2" {
        Request::get(format!("https://{authority}{path}"))
    } else {
        Request::get(path).header("host", authority)
    };
    return builder
        .header("authorization", format!("Bearer {key}"))
        .body(Full::new(Bytes::new()))
        .expect("is a request");
}

/// A site in the rules gets the real value,
/// whichever version the program speaks.
/// The service speaks HTTP/2 to the site in both cases.
#[tokio::test(flavor = "multi_thread")]
async fn the_real_value_arrives_in_both_versions() {
    let trial = Trial::start(RULES).await;
    for version in [&b"http/1.1"[..], &b"h2"[..]] {
        let path: String = format!("/x?key={}", trial.stand_in);
        let (status, text) = ask(
            &trial,
            version,
            request(version, &trial.listed.authority, &path, &trial.stand_in),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(text, format!("/x?key=real-value HTTP/2.0 Bearer {REAL}"));
    }
}

/// A connection that asks for only the sites in the rules gets 421 for another site,
/// the service connects to nothing,
/// and every answer says that the service understood the header.
/// A header that appears twice is a 400.
#[tokio::test(flavor = "multi_thread")]
async fn only_the_sites_in_the_rules_are_connected() {
    let trial = Trial::start(RULES).await;
    for (authority, expected, header) in [
        (
            &trial.unlisted.authority,
            "HTTP/1.1 421",
            "Only-In-The-Rules: yes\r\n",
        ),
        (
            &trial.listed.authority,
            "HTTP/1.1 200",
            "Only-In-The-Rules: yes\r\n",
        ),
        (
            &trial.unlisted.authority,
            "HTTP/1.1 400",
            "Only-In-The-Rules: yes\r\nOnly-In-The-Rules: yes\r\n",
        ),
    ] {
        let mut connection = TcpStream::connect(trial.go_between)
            .await
            .expect("the service is there");
        let request: String =
            format!("CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\n{header}\r\n");
        connection
            .write_all(request.as_bytes())
            .await
            .expect("can be sent");
        let mut head: Vec<u8> = Vec::new();
        let mut byte: [u8; 1] = [0];
        while !head.ends_with(b"\r\n\r\n") {
            connection
                .read_exact(&mut byte)
                .await
                .expect("an answer comes");
            head.push(byte[0]);
        }
        let text: String = String::from_utf8_lossy(&head).into_owned();
        assert!(text.starts_with(expected), "{authority}: {text}");
        assert!(
            text.to_ascii_lowercase().contains("only-in-the-rules: yes"),
            "{authority}: {text}"
        );
        assert_eq!(
            trial.unlisted.connections.load(Ordering::SeqCst),
            0,
            "{authority} was connected to"
        );
    }
    assert_eq!(trial.unlisted.requests.load(Ordering::SeqCst), 0);
}

/// A site that no rule names gets what the program sent.
/// The program sees the certificate of the site itself,
/// so the service cannot have looked into the connection.
#[tokio::test(flavor = "multi_thread")]
async fn another_site_is_passed_on_closed() {
    let trial = Trial::start(RULES).await;
    let authority: &str = &trial.unlisted.authority;
    trial
        .connect(authority, &trial.ours, b"h2")
        .await
        .expect_err("is not our certificate");
    let connection = TokioIo::new(
        trial
            .connect(authority, &trial.theirs, b"h2")
            .await
            .expect("is their certificate"),
    );
    let (mut sender, driver) = http2::handshake(TokioExecutor::new(), connection)
        .await
        .expect("can begin");
    tokio::spawn(driver);
    let answer = sender
        .send_request(request(b"h2", authority, "/", &trial.stand_in))
        .await
        .expect("an answer comes");
    let text = answer
        .into_body()
        .collect()
        .await
        .expect("is complete")
        .to_bytes();
    assert_eq!(text, format!("/ HTTP/2.0 Bearer {}", trial.stand_in));
}

/// A request that names another site than its connection is refused and sent nowhere.
/// Both sites could be on the same servers.
#[tokio::test(flavor = "multi_thread")]
async fn a_request_for_another_site_is_refused() {
    let trial = Trial::start(RULES).await;
    let other_port: String = String::from("localhost:1");
    for version in [&b"http/1.1"[..], &b"h2"[..]] {
        for other in ["thief.example", &other_port] {
            let (status, text) = ask(
                &trial,
                version,
                request(version, other, "/", &trial.stand_in),
            )
            .await;
            assert_eq!(status, StatusCode::MISDIRECTED_REQUEST, "{other}: {text}");
            assert!(!text.contains(REAL));
        }
    }
    let without_a_name = Request::get("/")
        .body(Full::new(Bytes::new()))
        .expect("is a request");
    assert_eq!(
        ask(&trial, b"http/1.1", without_a_name).await.0,
        StatusCode::MISDIRECTED_REQUEST
    );
    assert_eq!(trial.listed.requests.load(Ordering::SeqCst), 0);
}

/// The first piece comes back before the program has sent the second,
/// so nothing is collected on the way.
/// The headers after the text arrive too.
/// Calls of gRPC in which both sides talk work like this.
#[tokio::test(flavor = "multi_thread")]
async fn pieces_are_passed_on_as_they_come() {
    let trial = Trial::start(RULES).await;
    let connection = TokioIo::new(
        trial
            .connect(&trial.listed.authority, &trial.ours, b"h2")
            .await
            .expect("can connect"),
    );
    let (mut sender, driver) = http2::handshake(TokioExecutor::new(), connection)
        .await
        .expect("can begin");
    tokio::spawn(driver);
    let (pieces, line) = tokio::sync::mpsc::channel::<Result<Frame<Bytes>, std::io::Error>>(1);
    let sent = Request::post(format!("https://{}/echo", trial.listed.authority))
        .header("te", "trailers")
        .body(StreamBody::new(ReceiverStream::new(line)))
        .expect("is a request");
    let answering = tokio::spawn(async move {
        return sender.send_request(sent).await.expect("an answer comes");
    });
    pieces
        .send(Ok(Frame::data(Bytes::from("one"))))
        .await
        .expect("is taken");
    let mut text = answering.await.expect("no crash").into_body();
    for piece in ["two", "three"] {
        let back = text
            .frame()
            .await
            .expect("a piece comes")
            .expect("without a problem")
            .into_data()
            .expect("is text");
        assert!(!back.is_empty());
        pieces
            .send(Ok(Frame::data(Bytes::from(piece))))
            .await
            .expect("is taken");
    }
    let mut last: HeaderMap = HeaderMap::new();
    last.insert("grpc-status", "0".parse().expect("is a header"));
    pieces
        .send(Ok(Frame::trailers(last)))
        .await
        .expect("is taken");
    drop(pieces);
    let rest = text.collect().await.expect("is complete");
    assert_eq!(rest.trailers().expect("they arrive")["grpc-status"], "0");
    assert_eq!(rest.to_bytes(), "three");
}

/// A websocket opens with the real value,
/// and then both sides can send at any time.
#[tokio::test(flavor = "multi_thread")]
async fn a_websocket_opens_and_stays_open() {
    let trial = Trial::start(RULES).await;
    let connection = TokioIo::new(
        trial
            .connect(&trial.listed.authority, &trial.ours, b"http/1.1")
            .await
            .expect("can connect"),
    );
    let (mut sender, driver) = http1::handshake(connection).await.expect("can begin");
    tokio::spawn(driver.with_upgrades());
    let opening = Request::get("/socket")
        .header("host", &trial.listed.authority)
        .header("connection", "Upgrade")
        .header("upgrade", "websocket")
        .header("authorization", format!("Bearer {}", trial.stand_in))
        .body(Empty::<Bytes>::new())
        .expect("is a request");
    let answer = sender.send_request(opening).await.expect("an answer comes");
    assert_eq!(answer.status(), StatusCode::SWITCHING_PROTOCOLS);
    let mut socket = TokioIo::new(
        hyper::upgrade::on(answer)
            .await
            .expect("turns into a connection"),
    );
    for message in [b"one", b"two"] {
        let mut back: [u8; 3] = [0; 3];
        socket.write_all(message).await.expect("can be sent");
        socket.read_exact(&mut back).await.expect("comes back");
        assert_eq!(&back, message);
    }
}

/// A program that speaks only HTTP/3 is served too.
/// A site that no rule names gets no certificate there.
#[tokio::test(flavor = "multi_thread")]
async fn http3_is_answered() {
    let trial = Trial::start(RULES).await;
    let mut settings = client_settings(&trial.ours);
    settings.alpn_protocols.push(b"h3".to_vec());
    let for_quic =
        quinn::crypto::rustls::QuicClientConfig::try_from(settings).expect("can be used");
    let mut endpoint =
        quinn::Endpoint::client("127.0.0.1:0".parse().expect("is an address")).expect("can open");
    endpoint.set_default_client_config(quinn::ClientConfig::new(Arc::new(for_quic)));
    endpoint
        .connect(trial.for_http3, "thief.example")
        .expect("can try")
        .await
        .expect_err("gets no certificate");
    let connection = endpoint
        .connect(trial.for_http3, "localhost")
        .expect("can try")
        .await
        .expect("is accepted");
    let (mut driver, mut sender) = h3::client::new(h3_quinn::Connection::new(connection))
        .await
        .expect("can begin");
    tokio::spawn(async move {
        return driver.wait_idle().await;
    });
    for (path, expected) in [
        ("/x", format!("/x HTTP/2.0 Bearer {REAL}")),
        ("/echo", String::from("sent")),
    ] {
        let sent = Request::post(format!("https://{}{path}", trial.listed.authority))
            .header("authorization", format!("Bearer {}", trial.stand_in))
            .body(())
            .expect("is a request");
        let mut stream = sender.send_request(sent).await.expect("can be sent");
        stream
            .send_data(Bytes::from("sent"))
            .await
            .expect("can be sent");
        stream.finish().await.expect("can be ended");
        assert_eq!(
            stream
                .recv_response()
                .await
                .expect("an answer comes")
                .status(),
            StatusCode::OK
        );
        let mut text: Vec<u8> = Vec::new();
        while let Some(mut piece) = stream.recv_data().await.expect("without a problem") {
            text.extend_from_slice(&piece.copy_to_bytes(piece.remaining()));
        }
        assert_eq!(String::from_utf8_lossy(&text), expected);
    }
}

/// With a mistake in the rules nothing is opened and nothing is given out.
/// The program still reaches its site.
#[tokio::test(flavor = "multi_thread")]
async fn a_mistake_in_the_rules_gives_nothing_out() {
    let trial = Trial::start("{ mistake").await;
    let authority: &str = &trial.listed.authority;
    trial
        .connect(authority, &trial.ours, b"h2")
        .await
        .expect_err("is not opened");
    trial
        .connect(authority, &trial.theirs, b"h2")
        .await
        .expect("is passed on closed");
}

/// A site that cannot be reached is told before the program begins,
/// and a request without encryption is refused.
#[tokio::test(flavor = "multi_thread")]
async fn what_cannot_work_is_told() {
    let trial = Trial::start(RULES).await;
    let words = trial
        .connect("127.0.0.1:1", &trial.theirs, b"h2")
        .await
        .expect_err("nobody is there");
    assert!(words.starts_with("HTTP/1.1 502"), "{words}");
    let mut connection: TcpStream = TcpStream::connect(trial.go_between)
        .await
        .expect("is there");
    connection
        .write_all(
            b"GET http://localhost/ HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await
        .expect("can be sent");
    let mut answer: String = String::new();
    connection
        .read_to_string(&mut answer)
        .await
        .expect("an answer comes");
    assert!(answer.starts_with("HTTP/1.1 400"), "{answer}");
    assert!(answer.contains("https://"), "{answer}");
}
