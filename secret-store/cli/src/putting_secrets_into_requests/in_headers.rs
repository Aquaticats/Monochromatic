//! What:
//! Goes through the headers of a request.
//! Why:
//! Most sites take a key in the header `authorization`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const [name, value] of headers) headers.set(name, swap.replace(value, { kind: 'header', name }, 'as it is') ?? value);
//! ```

/// What:
/// Import the encoding that hides a name and a password in one word.
/// `base64` is the usual library for it in Rust,
/// `Engine` makes its functions available,
/// and `STANDARD` is the common set of signs.
/// Why:
/// Git and many others send `name:key` that way,
/// so the stand-in cannot be seen in the header itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: atob and btoa.
/// ```
use base64::{
    Engine,
    prelude::BASE64_STANDARD,
};

/// What:
/// The headers of a request and one value among them.
/// Why:
/// The service hands them over as this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Headers.
/// ```
use hyper::header::{
    HeaderMap,
    HeaderValue,
};

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// A replaced header has a real secret in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// Replacing in one text.
/// Why:
/// Every header is one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Place, Swap, SwapProblem, Written } from './replacing_stand_ins.ts';
/// ```
use crate::putting_secrets_into_requests::replacing_stand_ins::{
    Place,
    Swap,
    SwapProblem,
    Written,
};

/// What:
/// What a header starts with when a name and a password follow in one word.
/// Why:
/// Capital letters do not matter there,
/// so it is compared without them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASIC = 'basic ';
/// ```
const BASIC: &str = "basic ";

/// What:
/// Replaces the stand-ins in all headers where the rules expect them.
/// Why:
/// A header that is no text cannot hold a stand-in and stays as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceInHeaders(headers: Headers, swap: Swap): void
/// ```
pub fn replace_in_headers(
    headers: &mut HeaderMap,
    swap: &mut Swap<'_>,
) -> Result<(), SwapProblem> {
    for (name, value) in headers.iter_mut() {
        let Ok(text) = value.to_str() else {
            continue;
        };
        let Some(replaced) = replace_in_one(name.as_str(), text, swap)? else {
            continue;
        };
        let Ok(mut new_value) = HeaderValue::from_str(&replaced) else {
            return Err(SwapProblem::NotForAHeader(name.as_str().to_owned()));
        };
        // From here on it is left out when headers are printed for a log.
        new_value.set_sensitive(true);
        *value = new_value;
    }
    return Ok(());
}

/// What:
/// Replaces in one header,
/// also inside of an encoded name and password.
/// Why:
/// If the encoded word cannot be read,
/// it is treated like any other text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceInOne(name: string, text: string, swap: Swap): string | undefined
/// ```
fn replace_in_one(
    name: &str,
    text: &str,
    swap: &mut Swap<'_>,
) -> Result<Option<Zeroizing<String>>, SwapProblem> {
    let place: Place<'_> = Place::Header(name);
    if let Some(encoded) = behind_basic(text)
        && let Ok(bytes) = BASE64_STANDARD.decode(encoded.trim())
        && let Ok(name_and_password) = String::from_utf8(bytes)
    {
        let Some(replaced) = swap.replace(&name_and_password, place, Written::AsItIs)? else {
            return Ok(None);
        };
        return Ok(Some(Zeroizing::new(format!(
            "Basic {}",
            BASE64_STANDARD.encode(replaced.as_bytes())
        ))));
    }
    return swap.replace(text, place, Written::AsItIs);
}

/// What:
/// The encoded word of such a header,
/// or `None` when it is another kind.
/// `get` gives a part of a text,
/// or `None` when that would cut a character in half.
/// Why:
/// Programs decide what is in a header,
/// so it can be anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const behindBasic = (text: string) => /^basic /i.test(text) ? text.slice(6) : undefined;
/// ```
fn behind_basic(text: &str) -> Option<&str> {
    let start: &str = text.get(..BASIC.len())?;
    if !start.eq_ignore_ascii_case(BASIC) {
        return None;
    }
    return text.get(BASIC.len()..);
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // in_headers.unit.test.ts
/// ```
#[cfg(test)]
#[path = "in_headers_tests.rs"]
mod tests;
