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
/// `Parts` is a request without its text,
/// `Uri` is an address,
/// and the names in capital letters are headers.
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
    Uri,
    Version,
    body::Bytes,
    header::{
        CONNECTION,
        CONTENT_ENCODING,
        CONTENT_LENGTH,
        CONTENT_TYPE,
        HOST,
        HeaderName,
        HeaderValue,
        TE,
        TRANSFER_ENCODING,
        UPGRADE,
    },
    http::{
        request::Parts,
        uri::Authority,
    },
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
/// Replacing in the address.
/// Why:
/// Some sites take a key there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replaceInAddress } from '../putting_secrets_into_requests/in_addresses.ts';
/// ```
use crate::putting_secrets_into_requests::in_addresses::replace_in_address;

/// What:
/// Replacing in the headers.
/// Why:
/// Most sites take a key there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replaceInHeaders } from '../putting_secrets_into_requests/in_headers.ts';
/// ```
use crate::putting_secrets_into_requests::in_headers::replace_in_headers;

/// What:
/// Replacing in the text.
/// Why:
/// Some sites take a key there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { kindOf, replaceInText, TextKind } from '../putting_secrets_into_requests/in_texts.ts';
/// ```
use crate::putting_secrets_into_requests::in_texts::{
    TextKind,
    kind_of,
    replace_in_text,
};

/// What:
/// What is replaced and what can go wrong.
/// Why:
/// The three functions for headers,
/// addresses and texts share one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Swap, SwapProblem } from '../putting_secrets_into_requests/replacing_stand_ins.ts';
/// ```
use crate::putting_secrets_into_requests::replacing_stand_ins::{
    Swap,
    SwapProblem,
};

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
/// The port of secure connections when none is written.
/// Why:
/// It is the number that the standard for `https` sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USUAL_PORT = 443;
/// ```
pub const USUAL_PORT: u16 = 443;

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
/// The site that a connection was opened for.
/// Why:
/// The program named it before it could send anything else,
/// and its certificate was made for this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Site = { name: string; port: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Site {
    /// Its name in small letters.
    pub name: String,
    /// Its port.
    pub port: u16,
}

/// What:
/// Reading and writing the name of a site.
/// Why:
/// Programs write it in different ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Site = { fromAuthority, asAuthority };
/// ```
impl Site {
    /// What:
    /// Reads what a program wrote,
    /// such as `api.github.com:443` or `API.github.com`.
    /// Why:
    /// All ways of writing it have to be compared as one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromAuthority(written: Authority): Site
    /// ```
    pub fn from_authority(written: &Authority) -> Site {
        return Site {
            name: written.host().to_ascii_lowercase(),
            port: written.port_u16().unwrap_or(USUAL_PORT),
        };
    }

    /// What:
    /// Writes it for the address of a request.
    /// Why:
    /// The usual port is left out,
    /// as browsers do,
    /// because some sites refuse the longer form.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// asAuthority(): string
    /// ```
    fn as_authority(&self) -> String {
        if self.port == USUAL_PORT {
            return self.name.clone();
        }
        return format!("{}:{}", self.name, self.port);
    }

    /// What:
    /// The name without the brackets that some numbers have in an address,
    /// as in `[::1]`.
    /// Why:
    /// Certificates and connections are made with the number alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nameWithoutBrackets() { return this.name.replace(/^\\[|\\]$/g, ''); }
    /// ```
    pub fn name_without_brackets(&self) -> &str {
        return self.name.trim_matches(['[', ']']);
    }
}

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
        tokio::spawn(join_both_sides(program_side, site_side));
    } else {
        remove_what_is_about_the_connection(answer.headers_mut());
    }
    return Ok(answer.map(coming_in));
}

/// What:
/// A request after the secrets were put in.
/// Why:
/// The text is only there when something in it was replaced,
/// or when it had to be read to find out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Prepared = { parts: Parts; text?: Uint8Array };
/// ```
struct Prepared {
    /// Everything but the text.
    parts: Parts,
    /// The text,
    /// if it was read as a whole.
    text: Option<Bytes>,
}

/// What:
/// Puts the secrets into a request on a thread of its own.
/// Why:
/// Reading a secret waits for the disk.
/// Other connections go on in the meantime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function putInSecrets(held: Held, rules: Rules, site: Site, parts: Parts, text: Uint8Array | undefined, kind: TextKind | undefined): Promise<Prepared>
/// ```
async fn put_in_secrets(
    held: Arc<Held>,
    rules: Arc<Rules>,
    site: &Site,
    parts: Parts,
    text: Option<Bytes>,
    kind: Option<TextKind>,
) -> Result<Prepared, String> {
    let for_thread: Site = site.clone();
    let work = move || {
        return put_in_secrets_now(&held, &rules, &for_thread, parts, text, kind);
    };
    return match tokio::task::spawn_blocking(work).await {
        Ok(Ok(prepared)) => Ok(prepared),
        Ok(Err(problem)) => Err(problem),
        Err(crash) => Err(format!("the service has a defect: {crash}")),
    };
}

/// What:
/// Goes through headers,
/// address and text,
/// and writes down for the log what was left as it was.
/// Why:
/// All three use the same rules and the same moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putInSecretsNow(/* the same */): Prepared
/// ```
fn put_in_secrets_now(
    held: &Held,
    rules: &Rules,
    site: &Site,
    mut parts: Parts,
    text: Option<Bytes>,
    kind: Option<TextKind>,
) -> Result<Prepared, String> {
    let mut swap: Swap<'_> = Swap::new(
        rules.for_site(&site.name),
        &held.stand_ins,
        &held.secrets,
        &held.key,
    );
    let result: Result<Option<Bytes>, SwapProblem> =
        replace_everywhere(&mut swap, &mut parts, text.as_deref(), kind);
    for refusal in &swap.refusals {
        eprintln!(
            "{} did not get {}: {}",
            site.name, refusal.name, refusal.why
        );
    }
    let new_text: Option<Bytes> = match result {
        Ok(new_text) => new_text,
        Err(problem) => return Err(problem.to_string()),
    };
    let path: String = match parts.uri.path_and_query() {
        Some(path) => path.as_str().to_owned(),
        None => String::from("/"),
    };
    parts.uri = match format!("https://{}{path}", site.as_authority()).parse::<Uri>() {
        Ok(address) => address,
        Err(problem) => return Err(format!("its address cannot be used: {problem}")),
    };
    if let Some(replaced) = &new_text {
        parts
            .headers
            .insert(CONTENT_LENGTH, HeaderValue::from(replaced.len()));
        parts.headers.remove(TRANSFER_ENCODING);
    }
    return Ok(Prepared {
        parts,
        text: new_text.or(text),
    });
}

/// What:
/// Replaces in all three parts of a request.
/// Why:
/// A problem in one of them stops the whole request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceEverywhere(swap: Swap, parts: Parts, text: Uint8Array | undefined, kind: TextKind | undefined): Uint8Array | undefined
/// ```
fn replace_everywhere(
    swap: &mut Swap<'_>,
    parts: &mut Parts,
    text: Option<&[u8]>,
    kind: Option<TextKind>,
) -> Result<Option<Bytes>, SwapProblem> {
    replace_in_headers(&mut parts.headers, swap)?;
    if let Some(address) = parts.uri.path_and_query()
        && let Some(replaced) = replace_in_address(address.as_str(), swap)?
    {
        // Everything put into an address is encoded,
        // so it can always be read as one again.
        if let Ok(new_address) = replaced.parse::<Uri>() {
            parts.uri = new_address;
        }
    }
    if let (Some(whole), Some(text_kind)) = (text, kind)
        && let Some(replaced) = replace_in_text(whole, text_kind, swap)?
    {
        return Ok(Some(Bytes::copy_from_slice(&replaced)));
    }
    return Ok(None);
}

/// What:
/// The kind of the text,
/// if a secret for this site can be in it.
/// Why:
/// A packed text cannot be looked into,
/// so it is passed on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindWithSecrets(rules: Rules, site: Site, headers: Headers): TextKind | undefined
/// ```
fn kind_with_secrets(
    rules: &Rules,
    site: &Site,
    headers: &HeaderMap,
) -> Option<TextKind> {
    let mut is_expected: bool = false;
    for rule in rules.for_site(&site.name) {
        if !rule.sent_in_text.is_empty() {
            is_expected = true;
        }
    }
    if !is_expected || headers.contains_key(CONTENT_ENCODING) {
        return None;
    }
    // What:
    // The `?` ends the function with `None` when there is no such header,
    // and `ok` turns a failure into `None`.
    // Why:
    // Without a kind there are no fields to look at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kindOf(headers.get('content-type') ?? '');
    // ```
    return kind_of(headers.get(CONTENT_TYPE)?.to_str().ok()?);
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
