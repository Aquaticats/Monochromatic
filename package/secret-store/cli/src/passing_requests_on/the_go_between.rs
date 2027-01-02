//! What:
//! Where programs send all their connections.
//! Why:
//! A setting tells programs to connect here and to name the site they want.
//! For a site in the rules the service opens the connection.
//! Every other connection is passed on closed,
//! and the service cannot look into it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Built in: createServer().on('connect', (request, socket) => {});
//! ```

/// What:
/// A type that has no values.
/// Why:
/// Every request gets an answer,
/// so answering cannot fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The type `never`.
/// ```
use std::convert::Infallible;

/// What:
/// A value that several owners share.
/// Why:
/// Each connection gets its own share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// Parts of `hyper`.
/// `http1` is all that is needed,
/// because programs speak to a go-between in HTTP/1.1.
/// `HeaderName` and `HeaderValue` are the two parts of a header of an answer.
/// Why:
/// The first request on a connection says where it should lead,
/// and the answer says that this service understood it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:http';
/// ```
use hyper::{
    Method,
    Request,
    Response,
    StatusCode,
    body::{
        Bytes,
        Incoming,
    },
    header::{
        HeaderName,
        HeaderValue,
    },
    server::conn::http1,
    service::service_fn,
    upgrade::OnUpgrade,
};

/// What:
/// What fits `hyper` to `tokio`.
/// Why:
/// A connection that leads somewhere is no request any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: Node.js has only one kind and its own timer.
/// ```
use hyper_util::rt::TokioIo;

/// What:
/// Network connections and copying between two of them.
/// Why:
/// A closed connection is only copied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect } from 'node:net';
/// ```
use tokio::{
    io::{
        AsyncReadExt,
        AsyncWriteExt,
        copy_bidirectional,
    },
    net::TcpStream,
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
/// Texts on their way and answers of the service itself.
/// Why:
/// The answers here are all its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { complete, inOwnWords, Passing, withCauses } from './bodies_on_the_way.ts';
/// ```
use crate::passing_requests_on::bodies_on_the_way::{
    Passing,
    complete,
    in_own_words,
    with_causes,
};

/// What:
/// A connection that counts as work for as long as it lasts,
/// and how long it may say nothing.
/// Why:
/// One that is only copied outlives the function that took it,
/// and a silent one must not hold it for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Begun, WAITING_LIMIT } from './how_busy_it_is.ts';
/// ```
/// What:
/// The list of silent connections,
/// how long a connection may say nothing,
/// and the words of a service with no open file left.
/// Why:
/// A silent program is ended to win the reserve back and told why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EVICTED_FOR_NO_OPEN_FILE_LEFT, NO_OPEN_FILE_LEFT, WAITING_LIMIT } from './how_busy_it_is.ts';
/// import { FirstByte, waitForAFirstByteOnAProgram } from './connections_waiting_for_their_first_byte.ts';
/// ```
use crate::passing_requests_on::{
    connections_waiting_for_their_first_byte::{
        FirstByte,
        wait_for_a_first_byte_on_a_program,
    },
    how_busy_it_is::{
        Begun,
        EVICTED_FOR_NO_OPEN_FILE_LEFT,
        REFUSED_REQUEST_LIMIT,
        WAITING_LIMIT,
    },
};

/// What:
/// The site that a connection is for.
/// Why:
/// It is compared with every request on that connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Site } from './a_site.ts';
/// ```
use crate::passing_requests_on::a_site::Site;

/// What:
/// Talking to a program over a secure connection.
/// Why:
/// It takes over once the program knows that it may begin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { talk } from './secure_connections.ts';
/// ```
use crate::passing_requests_on::secure_connections::talk;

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
/// The header with which a program says that it wants only sites in the rules.
/// Why:
/// The door inside a container connects to every other site itself,
/// so it must never make the service connect to one that no rule names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONLY_IN_THE_RULES = 'only-in-the-rules';
/// ```
const ONLY_IN_THE_RULES: &str = "only-in-the-rules";

/// What:
/// Reading the first request head within a bound,
/// and replaying its bytes to `hyper`.
/// Why:
/// A program that says nothing must hear one line and lose its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Replayed, answerTooSlow, readFirstHead } from './first_request_within_a_bound.ts';
/// ```
use crate::passing_requests_on::first_request_within_a_bound::{
    LONGEST_FIRST_HEAD,
    Replayed,
    answer_too_slow,
    read_first_head,
};

/// What:
/// Adds the header that says the service understood which sites a connection wants.
/// Why:
/// The door knows from the header that the 200 and the 421 belong to its question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const understood = (answer: Response, yes: boolean) => (yes ? answer.headers.set('only-in-the-rules', 'yes') : answer);
/// ```
fn understood(
    mut answer: Response<Passing>,
    yes: bool,
) -> Response<Passing> {
    if yes {
        answer.headers_mut().insert(
            HeaderName::from_static(ONLY_IN_THE_RULES),
            HeaderValue::from_static("yes"),
        );
    }
    return answer;
}

/// What:
/// Answers everything on one connection.
/// Why:
/// After the first request the connection usually turns into one that leads to a site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerConnection(held: Held, connection: Socket): Promise<void>
/// ```
pub async fn answer_connection(
    held: Arc<Held>,
    mut connection: TcpStream,
) {
    let _begun = held.work.begin();
    // Without this,
    // Linux waits a moment to collect small pieces.
    if let Err(problem) = connection.set_nodelay(true) {
        remark(&format!("a program is already gone: {problem}"));
        return;
    }
    // What:
    // Waits for the first byte without a bound,
    // and lets the service end this silent connection to win an open file back.
    // Why:
    // A browser opens connections before it needs them,
    // and an answer nobody asked for would be read as the answer to its first request.
    // A request that has begun is whole at once,
    // and a program that stops in the middle must hear one line and lose its place.
    // The pause between two requests has no bound for the same reason:
    // `hyper`'s own `header_read_timeout` counts that pause too,
    // and would close the connection just as the next request comes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiting = held.work.waitingForAFirstByte();
    // const first = await waitForAFirstByteOnAProgram(waiting, connection);
    // ```
    let mut registration = held.work.waiting_for_a_first_byte();
    let first: FirstByte =
        wait_for_a_first_byte_on_a_program(&mut registration, &connection).await;
    drop(registration);
    match first {
        FirstByte::Evicted(ack) => {
            refuse_full_programs(&mut connection, EVICTED_FOR_NO_OPEN_FILE_LEFT).await;
            drop(connection);
            if let Some(done) = ack {
                let _ = done.send(());
            }
            return;
        }
        FirstByte::Arrived => {}
        FirstByte::Closed => return,
        FirstByte::Problem(problem) => {
            remark(&format!("a program is already gone: {problem}"));
            return;
        }
        FirstByte::TimedOut => {
            unreachable!("the programs door has no bound for a silent program")
        }
    }
    let head: Vec<u8> =
        match tokio::time::timeout(WAITING_LIMIT, read_first_head(&mut connection)).await {
            Ok(Ok(head)) => head,
            Ok(Err(problem)) => {
                remark(&format!("a program is already gone: {problem}"));
                return;
            }
            Err(_) => {
                answer_too_slow(&mut connection).await;
                return;
            }
        };
    if head.is_empty() {
        return;
    }
    let answering = service_fn(move |request: Request<Incoming>| {
        return answer(Arc::clone(&held), request);
    });
    let result: Result<(), hyper::Error> = http1::Builder::new()
        .serve_connection(TokioIo::new(Replayed::new(head, connection)), answering)
        .with_upgrades()
        .await;
    if let Err(problem) = result {
        remark(&format!("a program broke off: {}", with_causes(&problem)));
    }
}

/// What:
/// Reads a program's request for a short bounded while,
/// and writes the service's refusal in the words of HTTP.
/// Why:
/// The request is taken before the refusal so the refusal is not lost to a reset,
/// and a program that says nothing must hold the one free file for only a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function refuseFullPrograms(connection: Socket, why: string): Promise<void>
/// ```
pub async fn refuse_full_programs(
    connection: &mut TcpStream,
    why: &str,
) {
    let begun: std::time::Instant = std::time::Instant::now();
    let mut taken: Vec<u8> = Vec::new();
    let mut piece: [u8; 1024] = [0; 1024];
    while !taken.ends_with(b"\r\n\r\n") && taken.len() <= LONGEST_FIRST_HEAD {
        let left: std::time::Duration = REFUSED_REQUEST_LIMIT.saturating_sub(begun.elapsed());
        if left.is_zero() {
            break;
        }
        let read = tokio::time::timeout(left, connection.read(&mut piece)).await;
        match read {
            Ok(Ok(0)) | Ok(Err(_)) | Err(_) => break,
            Ok(Ok(count)) => taken.extend_from_slice(&piece[..count]),
        }
    }
    write_a_program_refusal(connection, why).await;
}

/// What:
/// Writes the service's refusal to a program in the words of HTTP.
/// Why:
/// A connection the service cannot serve is told so and closed,
/// never left without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeAProgramRefusal(connection: Socket, why: string): Promise<void>
/// ```
pub async fn write_a_program_refusal(
    connection: &mut TcpStream,
    why: &str,
) {
    let body: String = format!("secret: {why}\n");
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
/// Answers the request to lead somewhere.
/// Why:
/// Anything else is a request without encryption.
/// That never gets a secret,
/// and the service does not offer to pass it on either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answer(held: Held, request: Request): Promise<Response>
/// ```
async fn answer(
    held: Arc<Held>,
    request: Request<Incoming>,
) -> Result<Response<Passing>, Infallible> {
    let header_count: usize = request.headers().get_all(ONLY_IN_THE_RULES).iter().count();
    let is_connect: bool = request.method() == Method::CONNECT;
    if is_connect && header_count > 1 {
        return Ok(understood(
            in_own_words(
                StatusCode::BAD_REQUEST,
                "the header only-in-the-rules appears more than once",
            ),
            true,
        ));
    }
    let only_in_the_rules: bool = is_connect && header_count == 1;
    if !is_connect {
        return Ok(understood(
            in_own_words(
                StatusCode::BAD_REQUEST,
                "only secure connections go through here, so the address has to start with https://",
            ),
            only_in_the_rules,
        ));
    }
    let Some(authority) = request.uri().authority() else {
        return Ok(understood(
            in_own_words(
                StatusCode::BAD_REQUEST,
                "the request does not say which site it wants",
            ),
            only_in_the_rules,
        ));
    };
    let site: Site = Site::from_authority(authority);
    if is_in_the_rules(&held, &site) {
        tokio::spawn(open(held, site, hyper::upgrade::on(request)));
        return Ok(understood(go_ahead(), only_in_the_rules));
    }
    if only_in_the_rules {
        return Ok(understood(
            in_own_words(
                StatusCode::MISDIRECTED_REQUEST,
                &format!(
                    "no rule names {}, so the service did not connect to it",
                    site.name
                ),
            ),
            true,
        ));
    }
    // The program gets to know it when the site cannot be reached,
    // so this comes before the good answer.
    let to_site = TcpStream::connect((site.name_without_brackets(), site.port)).await;
    return match to_site {
        Ok(connection) => {
            tokio::spawn(pass_on_closed(
                held.work.begin(),
                connection,
                hyper::upgrade::on(request),
            ));
            Ok(go_ahead())
        }
        Err(problem) => Ok(in_own_words(
            StatusCode::BAD_GATEWAY,
            &format!("{} cannot be reached: {problem}", site.name),
        )),
    };
}

/// What:
/// Whether a secret could go to this site.
/// Why:
/// With a mistake in the rules nothing is given out.
/// Connections are then passed on closed,
/// so programs go on working as if there were no `secret`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isInTheRules(held: Held, site: Site): boolean
/// ```
fn is_in_the_rules(
    held: &Held,
    site: &Site,
) -> bool {
    return match held.rules.current() {
        Ok(rules) => !rules.for_site(&site.name).is_empty(),
        Err(mistakes) => {
            for mistake in mistakes {
                remark(&format!(
                    "no secret is given out because of a mistake: {mistake}"
                ));
            }
            false
        }
    };
}

/// What:
/// The answer after which a program begins with its real connection.
/// Why:
/// It has no text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const goAhead = () => new Response(null, { status: 200 });
/// ```
fn go_ahead() -> Response<Passing> {
    return Response::new(complete(Bytes::new()));
}

/// What:
/// Opens a connection to a site in the rules.
/// Why:
/// The program is told that it talks to the site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function open(held: Held, site: Site, programSide: Promise<Socket>): Promise<void>
/// ```
async fn open(
    held: Arc<Held>,
    site: Site,
    program_side: OnUpgrade,
) {
    let _begun = held.work.begin();
    let name: String = site.name.clone();
    let program = match program_side.await {
        Ok(program) => program,
        Err(problem) => {
            remark(&format!("{name}: a program broke off: {problem}"));
            return;
        }
    };
    if let Err(problem) = talk(held, site, TokioIo::new(program)).await {
        remark(&format!("{name}: {}", with_causes(problem.as_ref())));
    }
}

/// What:
/// Copies a connection in both directions without looking into it.
/// Why:
/// The program and the site talk to each other directly,
/// with the certificate of the site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function passOnClosed(toSite: Socket, programSide: Promise<Socket>): Promise<void>
/// ```
async fn pass_on_closed(
    _begun: Begun,
    mut to_site: TcpStream,
    program_side: OnUpgrade,
) {
    if let Ok(program) = program_side.await {
        // Either side may break off at any time,
        // and the other one notices it by itself.
        let _ended = copy_bidirectional(&mut TokioIo::new(program), &mut to_site).await;
    }
}
