//! What:
//! Sends requests to the real sites.
//! Why:
//! Here the service is the one that checks a certificate.
//! It uses the list of this computer,
//! so a site that a browser would refuse gets no secret either.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { request } from 'node:https';
//! ```

/// What:
/// A value that several owners share.
/// Why:
/// The settings are kept by the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// A request,
/// an answer and a text that comes in.
/// Why:
/// Requests go out and answers come back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Request and Response.
/// ```
use hyper::{
    Request,
    Response,
    body::Incoming,
};

/// What:
/// The secure connections of `hyper`.
/// `HttpsConnector` opens one,
/// and `HttpsConnectorBuilder` says how.
/// Why:
/// It joins the library for HTTP with the one for certificates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Agent } from 'node:https';
/// ```
use hyper_rustls::{
    HttpsConnector,
    HttpsConnectorBuilder,
};

/// What:
/// The client of `hyper`.
/// `Client` keeps connections open for the next request,
/// `HttpConnector` opens the plain connection underneath,
/// `Error` says what went wrong,
/// and the last two fit it to `tokio`.
/// Why:
/// Opening a secure connection takes several trips to the site.
/// Doing that for each request would make programs slower.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const agent = new Agent({ keepAlive: true });
/// ```
use hyper_util::{
    client::legacy::{
        Client,
        Error,
        connect::HttpConnector,
    },
    rt::{
        TokioExecutor,
        TokioTimer,
    },
};

/// What:
/// The library for secure connections.
/// `ClientConfig` is what a client needs to know,
/// `RootCertStore` is the list of authorities it trusts,
/// and `aws_lc_rs` does the calculations.
/// Why:
/// Towards the site the service is the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rootCertificates } from 'node:tls';
/// ```
use rustls::{
    ClientConfig,
    RootCertStore,
    crypto::aws_lc_rs,
};

/// What:
/// Texts on their way and any kind of error.
/// Why:
/// Requests are sent on piece by piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Passing, Problem } from './bodies_on_the_way.ts';
/// ```
use crate::passing_requests_on::bodies_on_the_way::{
    Passing,
    Problem,
};

/// What:
/// A client that keeps its connections.
/// Why:
/// The whole type is long,
/// and it is needed twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sender = Agent;
/// ```
type Sender = Client<HttpsConnector<HttpConnector>, Passing>;

/// What:
/// Which versions of HTTP a request may use.
/// Why:
/// A websocket starts as a request that becomes something else,
/// and that exists only in HTTP/1.1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Versions = 'any' | 'only HTTP/1.1';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Versions {
    /// The best that the site offers.
    Any,
    /// Only the one that can change into something else.
    OnlyHttp1,
}

/// What:
/// The way to the real sites.
/// Why:
/// There is one for the whole service,
/// so all programs share the open connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Outside { #any: Agent; #onlyHttp1: Agent; }
/// ```
pub struct Outside {
    /// For most requests.
    any: Sender,
    /// For those that become a websocket.
    only_http1: Sender,
}

/// What:
/// Preparing the way and using it.
/// Why:
/// Tests bring an authority of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Outside { /* ... */ }
/// ```
impl Outside {
    /// What:
    /// Trusts what this computer trusts.
    /// Why:
    /// Without a single authority nothing could ever be reached,
    /// and it is better to say so at the start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static trustingThisComputer(): Outside
    /// ```
    pub fn trusting_this_computer() -> Result<Outside, Problem> {
        let found: rustls_native_certs::CertificateResult =
            rustls_native_certs::load_native_certs();
        let mut trusted: RootCertStore = RootCertStore::empty();
        trusted.add_parsable_certificates(found.certs);
        if trusted.is_empty() {
            let mut words: String =
                String::from("this computer has no list of certificate authorities");
            for problem in found.errors {
                words.push_str(&format!("; {problem}"));
            }
            return Err(Problem::from(words));
        }
        return Outside::trusting(trusted);
    }

    /// What:
    /// Trusts these authorities and no others.
    /// Why:
    /// Both kinds of clients differ only in the versions they offer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(trusted: Certificate[])
    /// ```
    pub fn trusting(trusted: RootCertStore) -> Result<Outside, Problem> {
        let settings: ClientConfig =
            ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
                .with_safe_default_protocol_versions()?
                .with_root_certificates(trusted)
                .with_no_client_auth();
        let any: HttpsConnector<HttpConnector> = HttpsConnectorBuilder::new()
            .with_tls_config(settings.clone())
            .https_only()
            .enable_all_versions()
            .wrap_connector(plain_connections());
        let only_http1: HttpsConnector<HttpConnector> = HttpsConnectorBuilder::new()
            .with_tls_config(settings)
            .https_only()
            .enable_http1()
            .wrap_connector(plain_connections());
        return Ok(Outside {
            any: sender(any),
            only_http1: sender(only_http1),
        });
    }

    /// What:
    /// Sends a request and waits for the beginning of the answer.
    /// Why:
    /// The rest of the answer comes in while it is passed on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async send(request: Request, versions: Versions): Promise<Response>
    /// ```
    pub async fn send(
        &self,
        request: Request<Passing>,
        versions: Versions,
    ) -> Result<Response<Incoming>, Error> {
        return match versions {
            Versions::Any => self.any.request(request).await,
            Versions::OnlyHttp1 => self.only_http1.request(request).await,
        };
    }
}

/// What:
/// Plain connections,
/// on which the secure ones are built.
/// Why:
/// Without the first line it would refuse every address that starts with `https`.
/// Without the second,
/// Linux waits a moment to collect small pieces,
/// which a person at a prompt would notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// socket.setNoDelay(true);
/// ```
fn plain_connections() -> HttpConnector {
    let mut connector: HttpConnector = HttpConnector::new();
    connector.enforce_http(false);
    connector.set_nodelay(true);
    return connector;
}

/// What:
/// A client over such connections.
/// Why:
/// With a clock,
/// it closes connections that nobody has used for a while.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Agent({ keepAlive: true });
/// ```
fn sender(connector: HttpsConnector<HttpConnector>) -> Sender {
    return Client::builder(TokioExecutor::new())
        .pool_timer(TokioTimer::new())
        .timer(TokioTimer::new())
        .build(connector);
}
