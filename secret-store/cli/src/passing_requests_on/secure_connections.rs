//! What:
//! Talks to a program over a secure connection in HTTP/1.1 or HTTP/2.
//! Why:
//! To the program the service looks like the site.
//! That is what lets it see and change the request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function talk(held: Held, site: Site, connection: Duplex): Promise<void>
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
/// Each request on a connection gets its own share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// Parts of `hyper`.
/// `service_fn` turns a function into what answers requests.
/// Why:
/// The program sends requests and gets answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:http2';
/// ```
use hyper::{
    Request,
    Response,
    body::Incoming,
    service::service_fn,
};

/// What:
/// What fits `hyper` to `tokio`,
/// and `auto`,
/// which speaks HTTP/1.1 or HTTP/2 depending on what the program begins with.
/// Why:
/// One function is enough for both versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createServer({ allowHTTP1: true });
/// ```
use hyper_util::{
    rt::{
        TokioExecutor,
        TokioIo,
    },
    server::conn::auto,
};

/// What:
/// Anything that can be read from and written to.
/// Why:
/// The connection can be a network connection or one inside of another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Duplex } from 'node:stream';
/// ```
use tokio::io::{
    AsyncRead,
    AsyncWrite,
};

/// What:
/// The server side of a secure connection.
/// Why:
/// It shows the certificate and does the encryption.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TLSSocket } from 'node:tls';
/// ```
use tokio_rustls::TlsAcceptor;

/// What:
/// Texts on their way and any kind of error.
/// Why:
/// What comes in is passed on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { comingIn, Passing, Problem } from './bodies_on_the_way.ts';
/// ```
use crate::passing_requests_on::bodies_on_the_way::{
    Passing,
    Problem,
    coming_in,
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
use crate::passing_requests_on::a_site::Site;

/// What:
/// Passing on one request.
/// Why:
/// Every request on this connection goes through it.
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
/// The versions that are offered to a program,
/// with the best one first.
/// Why:
/// They are the names that the standard gives them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VERSIONS = ['h2', 'http/1.1'];
/// ```
const VERSIONS: [&[u8]; 2] = [b"h2", b"http/1.1"];

/// What:
/// Talks to a program until it closes the connection.
/// Why:
/// The connection may be used for many requests,
/// and in HTTP/2 for several at the same time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function talk(held: Held, site: Site, connection: Duplex): Promise<void>
/// ```
pub async fn talk<Connection>(
    held: Arc<Held>,
    site: Site,
    connection: Connection,
) -> Result<(), Problem>
where
    Connection: AsyncRead + AsyncWrite + Send + Unpin + 'static,
{
    let settings: rustls::ServerConfig = held
        .certificates
        .settings_for(site.name_without_brackets(), &VERSIONS)?;
    let secure = match TlsAcceptor::from(Arc::new(settings))
        .accept(connection)
        .await
    {
        Ok(secure) => secure,
        // Most often the program has a list of certificates of its own.
        // The person sees only that it failed,
        // so the log says what to do.
        Err(problem) => {
            return Err(Problem::from(format!(
                "a program did not accept the certificate of the service ({problem}); if it brings its own list of certificates, name it in realValueFor and start it with: secret run"
            )));
        }
    };
    let answering = service_fn(move |request: Request<Incoming>| {
        return answer(Arc::clone(&held), site.clone(), request);
    });
    return auto::Builder::new(TokioExecutor::new())
        .serve_connection_with_upgrades(TokioIo::new(secure), answering)
        .await;
}

/// What:
/// Answers one request.
/// Why:
/// The library wants a function that could fail,
/// and this one cannot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = (held: Held, site: Site, request: Request) => passOn(held, site, request);
/// ```
async fn answer(
    held: Arc<Held>,
    site: Site,
    request: Request<Incoming>,
) -> Result<Response<Passing>, Infallible> {
    return Ok(pass_on(held, site, request.map(coming_in)).await);
}
