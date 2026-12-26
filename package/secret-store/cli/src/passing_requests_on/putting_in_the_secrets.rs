//! What:
//! Puts the secrets into one request.
//! Why:
//! It goes through headers,
//! address and text with the same rules and at the same moment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function putInSecrets(held: Held, rules: Rules, site: Site, request: Request): Promise<Request>
//! ```

/// What:
/// A value that several owners share.
/// Why:
/// The work happens on another thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// Parts of `hyper`.
/// `Parts` is a request without its text,
/// `Uri` is an address,
/// and the names in capital letters are headers.
/// Why:
/// All three places where a secret can be are in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Request, Headers and URL.
/// ```
use hyper::{
    HeaderMap,
    Uri,
    body::Bytes,
    header::{
        CONTENT_ENCODING,
        CONTENT_LENGTH,
        CONTENT_TYPE,
        HeaderValue,
        TRANSFER_ENCODING,
    },
    http::request::Parts,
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
/// Everything that a connection needs from the service.
/// Why:
/// The secrets and the stand-ins are in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Held } from './what_the_service_holds.ts';
/// ```
use crate::passing_requests_on::what_the_service_holds::Held;

/// What:
/// Replacing in the address,
/// in the headers and in the text.
/// Why:
/// Each has its own rules for writing a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replaceInAddress /* ... */ } from '../putting_secrets_into_requests/index.ts';
/// ```
use crate::putting_secrets_into_requests::{
    in_addresses::replace_in_address,
    in_headers::replace_in_headers,
    in_texts::{
        TextKind,
        kind_of,
        replace_in_text,
    },
    replacing_stand_ins::{
        Swap,
        SwapProblem,
    },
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
/// A request after the secrets were put in.
/// Why:
/// The text is only there when something in it was replaced,
/// or when it had to be read to find out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Prepared = { parts: Parts; text?: Uint8Array };
/// ```
pub struct Prepared {
    /// Everything but the text.
    pub parts: Parts,
    /// The text,
    /// if it was read as a whole.
    pub text: Option<Bytes>,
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
        &held.keys,
    );
    let result: Result<Option<Bytes>, SwapProblem> =
        replace_everywhere(&mut swap, &mut parts, text.as_deref(), kind);
    for refusal in &swap.refusals {
        remark(&format!(
            "{} did not get {}: {}",
            site.name, refusal.name, refusal.why
        ));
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
/// Puts the secrets into a request on a thread of its own.
/// Why:
/// Reading a secret waits for the disk.
/// Other connections go on in the meantime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function putInSecrets(held: Held, rules: Rules, site: Site, parts: Parts, text: Uint8Array | undefined, kind: TextKind | undefined): Promise<Prepared>
/// ```
pub async fn put_in_secrets(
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
pub fn kind_with_secrets(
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
