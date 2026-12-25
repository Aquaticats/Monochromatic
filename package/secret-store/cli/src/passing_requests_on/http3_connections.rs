//! What:
//! Talks to a program in HTTP/3.
//! Why:
//! HTTP/3 does not use the connections that a go-between passes on.
//! So it only gets here when `secret run` leads all of a program's packets to the service.
//! To the site the service speaks another version.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function listen(held: Held, socket: UdpSocket): Promise<void>
//! ```

/// What:
/// The standard library's part for turning values into text.
/// Why:
/// The library for certificates wants everything to be printable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class has `toString()`.
/// ```
use std::fmt;

/// What:
/// A socket for single packets.
/// Why:
/// HTTP/3 is built on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createSocket } from 'node:dgram';
/// ```
use std::net::UdpSocket;

/// What:
/// A value that several owners share.
/// Why:
/// Each request on a connection gets its own share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// A text made out of a stream of pieces.
/// Why:
/// The library for HTTP/3 hands out pieces,
/// and the rest of the service wants a text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: ReadableStream.
/// ```
use http_body_util::{
    BodyExt,
    StreamBody,
};

/// What:
/// The library for HTTP/3.
/// `RequestStream` is one request with its answer,
/// and `BidiStream` a way for bytes in both directions.
/// Why:
/// It turns packets into requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing built in yet.
/// ```
use h3::server::{
    Connection,
    RequestResolver,
    RequestStream,
};

/// What:
/// Parts of `hyper`.
/// `Buf` is a piece that is read from its start,
/// and `Frame` is a piece of text or the headers after it.
/// Why:
/// All versions of HTTP share these types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Request and Response.
/// ```
use hyper::{
    Request,
    Response,
    Version,
    body::{
        Buf,
        Bytes,
        Frame,
    },
};

/// What:
/// The library for the connections under HTTP/3.
/// Why:
/// They are called QUIC,
/// and encryption is a part of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing built in yet.
/// ```
use quinn::{
    Endpoint,
    EndpointConfig,
    Incoming,
    crypto::rustls::{
        HandshakeData,
        QuicServerConfig,
    },
};

/// What:
/// Choosing a certificate by the name that a program asks for.
/// Why:
/// All connections arrive at one socket,
/// so the site is known only from inside of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createServer({ SNICallback });
/// ```
use rustls::{
    server::{
        ClientHello,
        ResolvesServerCert,
    },
    sign::CertifiedKey,
};

/// What:
/// A line in which pieces wait for their turn.
/// Why:
/// One side reads from the program while the other sends to the site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PassThrough } from 'node:stream';
/// ```
use tokio::sync::mpsc::{
    self,
    Receiver,
    Sender,
};

/// What:
/// Such a line as a stream.
/// Why:
/// A text is made out of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: ReadableStream.
/// ```
use tokio_stream::wrappers::ReceiverStream;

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
/// Texts on their way and any kind of error.
/// Why:
/// What comes in is passed on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Passing, Problem } from './bodies_on_the_way.ts';
/// ```
use crate::passing_requests_on::bodies_on_the_way::{
    Passing,
    Problem,
    with_causes,
};

/// What:
/// The site that a connection was opened for.
/// Why:
/// Requests for another one are not sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Site } from './a_site.ts';
/// ```
use crate::passing_requests_on::a_site::{
    Site,
    USUAL_PORT,
};

/// What:
/// Passing on one request.
/// Why:
/// It is the same as for the other versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { passOn } from './one_request.ts';
/// ```
use crate::passing_requests_on::one_request::pass_on;

/// What:
/// Everything that a connection needs from the service.
/// Why:
/// The rules and the certificates are in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Held } from './what_the_service_holds.ts';
/// ```
use crate::passing_requests_on::what_the_service_holds::Held;

/// What:
/// How many pieces of a request may wait for the site.
/// Why:
/// When the site is slower than the program,
/// the program has to wait as well.
/// One piece waiting and one being sent is enough to keep both busy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAITING_PIECES = 1;
/// ```
const WAITING_PIECES: usize = 1;

/// What:
/// One direction of a request:
/// what the service sends to the program.
/// Why:
/// The library gives the two directions apart,
/// so that both can be used at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToProgram = WritableStream<Uint8Array>;
/// ```
type ToProgram = RequestStream<h3_quinn::SendStream<Bytes>, Bytes>;

/// What:
/// The other direction:
/// what the program sends.
/// Why:
/// It is read in a task of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FromProgram = ReadableStream<Uint8Array>;
/// ```
type FromProgram = RequestStream<h3_quinn::RecvStream, Bytes>;

/// What:
/// Chooses the certificate for a connection.
/// Why:
/// Only sites in the rules get one.
/// For every other site the connection ends,
/// and most programs then try HTTP/2,
/// which is passed on closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ByName { resolve(name: string): Certificate | undefined }
/// ```
struct ByName {
    /// The rules and the maker of certificates.
    held: Arc<Held>,
}

/// What:
/// Prints the chooser.
/// Why:
/// There is nothing in it that is worth printing,
/// and the key must not be.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString() { return 'ByName'; }
/// ```
impl fmt::Debug for ByName {
    /// Writes only what it is.
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return out.write_str("ByName");
    }
}

/// What:
/// The question that the library asks.
/// Why:
/// It comes before anything of the request is known but the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ByName { /* ... */ }
/// ```
impl ResolvesServerCert for ByName {
    /// Gives a certificate,
    /// or `None` to end the connection.
    fn resolve(
        &self,
        question: ClientHello<'_>,
    ) -> Option<Arc<CertifiedKey>> {
        let name: String = question.server_name()?.to_ascii_lowercase();
        let rules = self.held.rules.current().ok()?;
        if rules.for_site(&name).is_empty() {
            return None;
        }
        return match self.held.certificates.for_site(&name) {
            Ok(certificate) => Some(Arc::new(certificate)),
            Err(problem) => {
                remark(&format!("{name}: {problem}"));
                None
            }
        };
    }
}

/// What:
/// Answers everything that arrives at a socket.
/// Why:
/// It runs for as long as the service does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listen(held: Held, socket: UdpSocket): Promise<void>
/// ```
pub async fn listen(
    held: Arc<Held>,
    socket: UdpSocket,
) -> Result<(), Problem> {
    let mut settings: rustls::ServerConfig = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_safe_default_protocol_versions()?
    .with_no_client_auth()
    .with_cert_resolver(Arc::new(ByName {
        held: Arc::clone(&held),
    }));
    settings.alpn_protocols.push(b"h3".to_vec());
    let for_quic: quinn::ServerConfig =
        quinn::ServerConfig::with_crypto(Arc::new(QuicServerConfig::try_from(settings)?));
    let endpoint: Endpoint = Endpoint::new(
        EndpointConfig::default(),
        Some(for_quic),
        socket,
        Arc::new(quinn::TokioRuntime),
    )?;
    while let Some(incoming) = endpoint.accept().await {
        tokio::spawn(talk_and_log(Arc::clone(&held), incoming));
    }
    return Ok(());
}

/// What:
/// Talks to one program and logs how it failed.
/// Why:
/// Nobody waits for the end of a connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const talkAndLog = (held, incoming) => talk(held, incoming).catch(problem => console.error(problem));
/// ```
async fn talk_and_log(
    held: Arc<Held>,
    incoming: Incoming,
) {
    let _begun = held.work.begin();
    if let Err(problem) = talk(held, incoming).await {
        remark(&format!("HTTP/3: {}", with_causes(problem.as_ref())));
    }
}

/// What:
/// Talks to one program until it closes the connection.
/// Why:
/// Several requests can be on their way at the same time,
/// so each gets a task of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function talk(held: Held, incoming: Incoming): Promise<void>
/// ```
async fn talk(
    held: Arc<Held>,
    incoming: Incoming,
) -> Result<(), Problem> {
    let connection: quinn::Connection = incoming.await?;
    let Some(name) = name_asked_for(&connection) else {
        return Err(Problem::from("a program did not say which site it wants"));
    };
    let mut requests: Connection<h3_quinn::Connection, Bytes> =
        Connection::new(h3_quinn::Connection::new(connection)).await?;
    loop {
        match requests.accept().await {
            Ok(Some(request)) => {
                tokio::spawn(answer_and_log(Arc::clone(&held), name.clone(), request));
            }
            // The program has said that it is done,
            // or it has just gone away.
            Ok(None) => return Ok(()),
            Err(problem) if problem.is_h3_no_error() => return Ok(()),
            Err(problem) => return Err(Problem::from(problem)),
        }
    }
}

/// What:
/// The site that the program asked for when it opened the connection.
/// Why:
/// The certificate was made for this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameAskedFor = (connection: Connection) => connection.servername?.toLowerCase();
/// ```
fn name_asked_for(connection: &quinn::Connection) -> Option<String> {
    let details: Box<HandshakeData> = connection.handshake_data()?.downcast().ok()?;
    return Some(details.server_name?.to_ascii_lowercase());
}

/// What:
/// Answers one request and logs how it failed.
/// Why:
/// The other requests of the program go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answerAndLog = (held, name, request) => answer(held, name, request).catch(problem => console.error(problem));
/// ```
async fn answer_and_log(
    held: Arc<Held>,
    name: String,
    request: RequestResolver<h3_quinn::Connection, Bytes>,
) {
    if let Err(problem) = answer(held, &name, request).await {
        remark(&format!(
            "{name} over HTTP/3: {}",
            with_causes(problem.as_ref())
        ));
    }
}

/// What:
/// Passes one request on and sends the answer back.
/// Why:
/// The text of the request is read in a task of its own,
/// because a site can begin to answer before it has everything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answer(held: Held, name: string, request: RequestResolver): Promise<void>
/// ```
async fn answer(
    held: Arc<Held>,
    name: &str,
    request: RequestResolver<h3_quinn::Connection, Bytes>,
) -> Result<(), Problem> {
    let (head, stream) = request.resolve_request().await?;
    let (mut to_program, from_program) = stream.split();
    let (line_in, line_out): (Sender<Piece>, Receiver<Piece>) = mpsc::channel(WAITING_PIECES);
    tokio::spawn(read_text(from_program, line_in));
    let text: Passing = StreamBody::new(ReceiverStream::new(line_out)).boxed();
    let site: Site = Site {
        name: name.to_owned(),
        port: port_of(&head),
    };
    let answered: Response<Passing> = pass_on(held, site, head.map(|()| return text)).await;
    let (mut parts, mut answer_text) = answered.into_parts();
    parts.version = Version::HTTP_3;
    to_program
        .send_response(Response::from_parts(parts, ()))
        .await?;
    while let Some(piece) = answer_text.frame().await {
        send_piece(&mut to_program, piece?).await?;
    }
    to_program.finish().await?;
    return Ok(());
}

/// What:
/// A piece of a text,
/// or why there are no more.
/// Why:
/// Both have to fit through the same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Piece = Uint8Array | Error;
/// ```
type Piece = Result<Frame<Bytes>, Problem>;

/// What:
/// The port in the address of a request.
/// Why:
/// The certificate says nothing about it,
/// and all connections arrive at the same port of the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const portOf = (request: Request) => new URL(request.url).port || 443;
/// ```
fn port_of(request: &Request<()>) -> u16 {
    return request.uri().port_u16().unwrap_or(USUAL_PORT);
}

/// What:
/// Sends one piece of an answer to the program.
/// It is either text or the headers after the text.
/// Why:
/// gRPC says in those last headers whether a call worked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sendPiece(toProgram: WritableStream, piece: Frame): Promise<void>
/// ```
async fn send_piece(
    to_program: &mut ToProgram,
    piece: Frame<Bytes>,
) -> Result<(), Problem> {
    let not_text: Frame<Bytes> = match piece.into_data() {
        Ok(text) => {
            to_program.send_data(text).await?;
            return Ok(());
        }
        Err(other) => other,
    };
    if let Ok(last_headers) = not_text.into_trailers() {
        to_program.send_trailers(last_headers).await?;
    }
    return Ok(());
}

/// What:
/// Reads the text of a request and puts it into the line,
/// piece by piece.
/// Why:
/// It stops when nobody takes the pieces any more,
/// which means that the site has gone away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readText(fromProgram: ReadableStream, line: Writable): Promise<void>
/// ```
async fn read_text(
    mut from_program: FromProgram,
    line: Sender<Piece>,
) {
    loop {
        let next: Piece = match from_program.recv_data().await {
            Ok(Some(mut piece)) => Ok(Frame::data(piece.copy_to_bytes(piece.remaining()))),
            Ok(None) => break,
            Err(problem) => Err(Problem::from(problem)),
        };
        let is_the_end: bool = next.is_err();
        if line.send(next).await.is_err() || is_the_end {
            return;
        }
    }
    if let Ok(Some(last_headers)) = from_program.recv_trailers().await {
        // If nobody takes them,
        // the site has already answered.
        let _taken = line.send(Ok(Frame::trailers(last_headers))).await;
    }
}
