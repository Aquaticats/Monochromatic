//! What:
//! Passes one request on and brings back its answer.
//! Why:
//! It is the same for HTTP/1.1,
//! HTTP/2 and HTTP/3,
//! so the rules cannot be read differently for one of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function passOn(held: Held, site: Site, request: Request): Promise<Response>
//! ```

/// What:
/// A value that several owners share.
/// Why:
/// Preparing a request happens on another thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// Collecting a text that comes in pieces.
/// Why:
/// A text with a field to replace has to be complete first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `await request.bytes()`.
/// ```
use http_body_util::BodyExt;

/// What:
/// Parts of `hyper`.
/// The names in capital letters are headers.
/// Why:
/// The service takes a request apart and puts it together again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Request, Response, Headers and URL.
/// ```
use hyper::{
    HeaderMap,
    Request,
    Response,
    StatusCode,
    Version,
    body::Bytes,
    header::{
        CONNECTION,
        HOST,
        HeaderName,
        TE,
        TRANSFER_ENCODING,
        UPGRADE,
    },
    http::uri::Authority,
    upgrade::OnUpgrade,
};

/// What:
/// What makes a connection of `hyper` usable for `tokio`.
/// Why:
/// A websocket is passed on as plain bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: Node.js has only one kind.
/// ```
use hyper_util::rt::TokioIo;

/// What:
/// Copying in both directions at once.
/// Why:
/// Either side of a websocket can speak at any time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// a.pipe(b); b.pipe(a);
/// ```
use tokio::io::copy_bidirectional;

/// What:
/// Texts on their way and answers of the service itself.
/// Why:
/// Every way out of this file is one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { comingIn, complete, inOwnWords, withCauses } from './bodies_on_the_way.ts';
/// ```
use crate::passing_requests_on::bodies_on_the_way::{
    Passing,
    coming_in,
    complete,
    in_own_words,
    with_causes,
};

/// What:
/// A connection that counts as work for as long as it lasts.
/// Why:
/// A websocket outlives the request that opened it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Begun } from './how_busy_it_is.ts';
/// ```
use crate::passing_requests_on::how_busy_it_is::Begun;

/// What:
/// Putting the secrets into a request.
/// Why:
/// It happens right before the request is sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { kindWithSecrets, putInSecrets } from './putting_in_the_secrets.ts';
/// ```
use crate::passing_requests_on::putting_in_the_secrets::{
    Prepared,
    kind_with_secrets,
    put_in_secrets,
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
/// Which versions of HTTP a request may use.
/// Why:
/// A websocket needs the older one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Versions } from './the_outside.ts';
/// ```
use crate::passing_requests_on::the_outside::Versions;

/// What:
/// Everything that a connection needs from the service.
/// Why:
/// The rules,
/// the secrets and the way out are in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Held } from './what_the_service_holds.ts';
/// ```
use crate::passing_requests_on::what_the_service_holds::Held;

/// What:
/// The kinds of text whose fields can be read.
/// Why:
/// A text of another kind is passed on without being read as a whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TextKind } from '../putting_secrets_into_requests/in_texts.ts';
/// ```
use crate::putting_secrets_into_requests::in_texts::TextKind;

/// What:
/// The rules.
/// Why:
/// One request uses the same ones from start to end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Rules } from '../reading_the_rules/rules_that_were_checked.ts';
/// ```
use crate::reading_the_rules::rules_that_were_checked::Rules;

/// What:
/// Headers that are about one connection and not about the request.
/// Why:
/// The connection to the site is a different one.
/// HTTP/2 and HTTP/3 even forbid them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ABOUT_ONE_CONNECTION = ['connection', 'keep-alive', 'proxy-connection', 'transfer-encoding', 'upgrade'];
/// ```
const ABOUT_ONE_CONNECTION: [HeaderName; 5] = [
    CONNECTION,
    HeaderName::from_static("keep-alive"),
    HeaderName::from_static("proxy-connection"),
    TRANSFER_ENCODING,
    UPGRADE,
];

/// What:
/// Passes a request on and gives back what the program gets.
/// Why:
/// Whatever goes wrong becomes an answer in words,
/// because a connection that just ends explains nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function passOn(held: Held, site: Site, request: Request): Promise<Response>
/// ```
pub async fn pass_on(
    held: Arc<Held>,
    site: Site,
    request: Request<Passing>,
) -> Response<Passing> {
    if !names_only(&site, &request) {
        return in_own_words(
            StatusCode::MISDIRECTED_REQUEST,
            &format!(
                "this connection is for {}, and the request names another site, so it was not sent",
                site.name
            ),
        );
    }
    return match prepare_and_send(held, &site, request).await {
        Ok(answer) => answer,
        Err(words) => in_own_words(
            StatusCode::BAD_GATEWAY,
            &format!("the request to {} was not answered: {words}", site.name),
        ),
    };
}

/// What:
/// Whether every place that names a site names this one.
/// Why:
/// Many sites can be on the same servers.
/// Without this check,
/// a request that asks for another of them would carry the secret there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesOnly(site: Site, request: Request): boolean
/// ```
fn names_only(
    site: &Site,
    request: &Request<Passing>,
) -> bool {
    let mut is_named: bool = false;
    if let Some(authority) = request.uri().authority() {
        if Site::from_authority(authority) != *site {
            return false;
        }
        is_named = true;
    }
    for value in request.headers().get_all(HOST) {
        // What:
        // `try_from` reads a name with an optional port out of the header.
        // Why:
        // A header that cannot be read is treated as naming another site.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const authority = parseAuthority(value);
        // ```
        let Ok(authority) = Authority::try_from(value.as_bytes()) else {
            return false;
        };
        if Site::from_authority(&authority) != *site {
            return false;
        }
        is_named = true;
    }
    return is_named;
}

/// What:
/// Prepares the request,
/// sends it and prepares the answer.
/// The failure is already in words.
/// Why:
/// The program,
/// the store and the site can each be the reason for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function prepareAndSend(held: Held, site: Site, request: Request): Promise<Response>
/// ```
async fn prepare_and_send(
    held: Arc<Held>,
    site: &Site,
    mut request: Request<Passing>,
) -> Result<Response<Passing>, String> {
    let becomes_something_else: bool = is_upgrade(request.headers());
    let program_side: OnUpgrade = hyper::upgrade::on(&mut request);
    let (mut parts, text) = request.into_parts();
    let rules: Arc<Rules> = match held.rules.current() {
        Ok(rules) => rules,
        Err(mistakes) => return Err(format!("there is a mistake in the rules, {}", mistakes[0])),
    };
    // A text is only read as a whole when a secret can be in it.
    let kind: Option<TextKind> = kind_with_secrets(&rules, site, &parts.headers);
    let (whole_text, passing_text): (Option<Bytes>, Option<Passing>) = match kind {
        Some(_) => match text.collect().await {
            Ok(collected) => (Some(collected.to_bytes()), None),
            Err(problem) => return Err(format!("the program did not finish it: {problem}")),
        },
        None => (None, Some(text)),
    };
    let prepared: Prepared =
        put_in_secrets(Arc::clone(&held), rules, site, parts, whole_text, kind).await?;
    parts = prepared.parts;
    let outgoing: Passing = match (prepared.text, passing_text) {
        (Some(replaced), _) => complete(replaced),
        (None, Some(untouched)) => untouched,
        (None, None) => complete(Bytes::new()),
    };
    if !becomes_something_else {
        remove_what_is_about_the_connection(&mut parts.headers);
    }
    // The client writes this header itself,
    // out of the address.
    parts.headers.remove(HOST);
    parts.version = Version::HTTP_11;
    let versions: Versions = if becomes_something_else {
        Versions::OnlyHttp1
    } else {
        Versions::Any
    };
    let mut answer: Response<hyper::body::Incoming> = match held
        .outside
        .send(Request::from_parts(parts, outgoing), versions)
        .await
    {
        Ok(answer) => answer,
        Err(problem) => return Err(with_causes(&problem)),
    };
    if answer.status() == StatusCode::SWITCHING_PROTOCOLS {
        let site_side: OnUpgrade = hyper::upgrade::on(&mut answer);
        tokio::spawn(join_both_sides(held.work.begin(), program_side, site_side));
    } else {
        remove_what_is_about_the_connection(answer.headers_mut());
    }
    return Ok(answer.map(coming_in));
}

/// What:
/// Whether a request asks for its connection to become something else.
/// Why:
/// A websocket begins like this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isUpgrade = (headers: Headers) => headers.has('upgrade');
/// ```
fn is_upgrade(headers: &HeaderMap) -> bool {
    return headers.contains_key(UPGRADE);
}

/// What:
/// Removes the headers that are about one connection.
/// `te` stays when it says `trailers`,
/// which gRPC needs.
/// Why:
/// The other connection has its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeWhatIsAboutTheConnection(headers: Headers): void
/// ```
fn remove_what_is_about_the_connection(headers: &mut HeaderMap) {
    for name in ABOUT_ONE_CONNECTION {
        headers.remove(name);
    }
    if let Some(value) = headers.get(TE)
        && value != "trailers"
    {
        headers.remove(TE);
    }
}

/// What:
/// Joins the two sides of a connection that became something else.
/// Why:
/// From here on the service only copies.
/// It ends when both sides are done,
/// or when one of them breaks off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function joinBothSides(programSide: Socket, siteSide: Socket): Promise<void>
/// ```
async fn join_both_sides(
    _begun: Begun,
    program_side: OnUpgrade,
    site_side: OnUpgrade,
) {
    let (Ok(program), Ok(site)) = tokio::join!(program_side, site_side) else {
        return;
    };
    // Breaking off is how most websockets end,
    // and both sides notice it by themselves.
    let _ended = copy_bidirectional(&mut TokioIo::new(program), &mut TokioIo::new(site)).await;
}
