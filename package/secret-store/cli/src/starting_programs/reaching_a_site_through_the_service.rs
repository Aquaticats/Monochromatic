//! What:
//! Asks the service for a connection to a site,
//! and reads its answer.
//! Why:
//! The service reaches the site before it answers,
//! so its answer has a bound of its own,
//! and a service that hangs holds no connection for ever.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export async function through(goBetween: string, name: string): Promise<Socket>;
//! ```

/// What:
/// Input and output errors.
/// Why:
/// Every failure is told with its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IoError = Error;
/// ```
use std::io;

/// What:
/// A span of time.
/// Why:
/// Each wait for the service has a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::Duration;

/// What:
/// Reading and writing a connection.
/// Why:
/// The request goes out and the answer comes in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect } from 'node:net';
/// ```
use tokio::{
    io::{
        AsyncRead,
        AsyncReadExt,
        AsyncWriteExt,
    },
    net::TcpStream,
};

/// What:
/// The port of secure connections.
/// Why:
/// The service is asked for this port of the site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SECURE } from './a_network_of_its_own.ts';
/// ```
use crate::starting_programs::a_network_of_its_own::SECURE;

/// What:
/// How long the door waits for another side.
/// Why:
/// Once the service has begun to answer,
/// the rest is waited for as long as the door waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WAITING_LIMIT } from './limits_of_the_door.ts';
/// ```
use crate::starting_programs::limits_of_the_door::WAITING_LIMIT;

/// What:
/// The longest the service may take to reach a site before it begins to answer.
/// Why:
/// The service connects to the site first,
/// and Linux itself gives such an attempt up after 127 seconds
/// (one second and six doublings,
/// `tcp_syn_retries` at its default of six),
/// so a longer silence comes from a service that hangs and not from a slow network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_SITE_IS_REACHED_WITHIN = 180_000;
/// ```
const A_SITE_IS_REACHED_WITHIN: Duration = Duration::from_secs(180);

/// What:
/// Reads the service's answer for one site,
/// up to the empty line that ends it.
/// Why:
/// The service reaches the site before it begins to answer,
/// which may rightly take long;
/// once it has begun,
/// the rest comes at once.
/// So the two waits have bounds of their own,
/// and a service that hangs holds no connection for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerOfTheService(connection: Reader, name: string, untilItBegins: number, untilTheNextByte: number): Promise<Uint8Array>
/// ```
pub(super) async fn answer_of_the_service(
    connection: &mut (impl AsyncRead + Unpin),
    name: &str,
    until_it_begins: Duration,
    until_the_next_byte: Duration,
) -> io::Result<Vec<u8>> {
    let mut answered: Vec<u8> = Vec::new();
    // One byte at a time,
    // because what follows belongs to the program.
    while !answered.ends_with(b"\r\n\r\n") {
        let bound: Duration = if answered.is_empty() {
            until_it_begins
        } else {
            until_the_next_byte
        };
        match tokio::time::timeout(bound, connection.read_u8()).await {
            Ok(read) => answered.push(read?),
            Err(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!(
                        "the service did not answer for {name} within {} seconds, so its connection was ended",
                        bound.as_secs()
                    ),
                ));
            }
        }
    }
    return Ok(answered);
}

/// What:
/// Goes to a site through the service.
/// Why:
/// It is asked in the same way in which other programs ask it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function through(goBetween: string, name: string): Promise<Socket>
/// ```
pub(super) async fn through(
    go_between: &str,
    name: &str,
) -> io::Result<TcpStream> {
    let mut connection: TcpStream = match TcpStream::connect(go_between).await {
        Ok(connection) => connection,
        Err(problem) => {
            return Err(io::Error::other(format!(
                "the service cannot be reached: {problem}"
            )));
        }
    };
    let request: String =
        format!("CONNECT {name}:{SECURE} HTTP/1.1\r\nHost: {name}:{SECURE}\r\n\r\n");
    connection.write_all(request.as_bytes()).await?;
    let answered: Vec<u8> = answer_of_the_service(
        &mut connection,
        name,
        A_SITE_IS_REACHED_WITHIN,
        WAITING_LIMIT,
    )
    .await?;
    if !answered.starts_with(b"HTTP/1.1 200") {
        return Err(io::Error::other(format!("{name} cannot be reached")));
    }
    return Ok(connection);
}
