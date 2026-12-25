//! What:
//! Replacing in the headers of a request.
//! Why:
//! Most keys are sent there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('in headers', () => {});
//! ```

/// What:
/// The encoding of a name and a password.
/// Why:
/// The tests encode and decode such headers.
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
/// The headers of a request,
/// one value and one name among them.
/// Why:
/// The tests put requests together by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Headers.
/// ```
use hyper::header::{
    AUTHORIZATION,
    HeaderMap,
    HeaderValue,
};

/// What:
/// The function under test.
/// Why:
/// Every test calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replaceInHeaders } from './in_headers.ts';
/// ```
use super::replace_in_headers;

/// What:
/// A small store with rules and secrets.
/// Why:
/// Each test puts values from it into a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoreForTests } from './a_store_for_tests.ts';
/// ```
use crate::putting_secrets_into_requests::a_store_for_tests::StoreForTests;

/// What:
/// What can go wrong.
/// Why:
/// One test expects a certain problem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SwapProblem } from './replacing_stand_ins.ts';
/// ```
use crate::putting_secrets_into_requests::replacing_stand_ins::SwapProblem;

/// One secret that is sent in `authorization`.
const RULES: &str = r#""A": { "goesTo": ["a[.]example"], "sentIn": ["authorization"] }"#;

/// What:
/// Headers with one entry.
/// Why:
/// Most tests need no more.
fn one_header(text: &str) -> HeaderMap {
    let mut headers: HeaderMap = HeaderMap::new();
    headers.insert(
        AUTHORIZATION,
        HeaderValue::from_str(text).expect("is a header"),
    );
    return headers;
}

/// The usual form of a key is replaced,
/// and the new header is left out of logs.
#[test]
fn a_bearer_key_is_replaced() {
    let store = StoreForTests::with(RULES, &[("A", b"real")]);
    let mut headers = one_header(&format!("Bearer {}", store.stand_in("A")));
    replace_in_headers(&mut headers, &mut store.swap_for("a.example")).expect("replaces");
    assert_eq!(headers[AUTHORIZATION], "Bearer real");
    assert!(headers[AUTHORIZATION].is_sensitive());
}

/// A key inside of an encoded name and password is replaced and encoded again.
/// How `Basic` is written does not matter.
#[test]
fn an_encoded_password_is_replaced() {
    let store = StoreForTests::with(RULES, &[("A", b"real")]);
    for start in ["Basic", "basic"] {
        let encoded: String = BASE64_STANDARD.encode(format!("you:{}", store.stand_in("A")));
        let mut headers = one_header(&format!("{start} {encoded}"));
        replace_in_headers(&mut headers, &mut store.swap_for("a.example")).expect("replaces");
        let text: &str = headers[AUTHORIZATION].to_str().expect("is text");
        let decoded = BASE64_STANDARD
            .decode(text.strip_prefix("Basic ").expect("starts the same"))
            .expect("decodes");
        assert_eq!(decoded, b"you:real");
    }
}

/// Headers without a stand-in stay as they are,
/// also when they are no text or only look encoded.
#[test]
fn other_headers_stay() {
    let store = StoreForTests::with(RULES, &[("A", b"real")]);
    for bytes in [
        &b"Basic ???"[..],
        &b"Basic eW91OnBhc3M="[..],
        &b"Basic"[..],
        &b"\xff\xfe"[..],
        &b"Bearer own-key"[..],
    ] {
        let mut headers: HeaderMap = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_bytes(bytes).expect("is a header"),
        );
        replace_in_headers(&mut headers, &mut store.swap_for("a.example")).expect("goes through");
        assert_eq!(headers[AUTHORIZATION].as_bytes(), bytes);
    }
}

/// Every line of a header that is there more than once is looked at.
#[test]
fn every_line_of_a_header_is_looked_at() {
    let store = StoreForTests::with(RULES, &[("A", b"real")]);
    let mut headers = one_header("first");
    headers.append(
        AUTHORIZATION,
        HeaderValue::from_str(&store.stand_in("A")).expect("is a header"),
    );
    replace_in_headers(&mut headers, &mut store.swap_for("a.example")).expect("replaces");
    let lines: Vec<&HeaderValue> = headers.get_all(AUTHORIZATION).iter().collect();
    assert_eq!(lines, ["first", "real"]);
}

/// A secret with a line break in it cannot add a header of its own.
/// The request is stopped.
#[test]
fn a_line_break_stops_the_request() {
    let store = StoreForTests::with(RULES, &[("A", b"real\r\nx-other: 1")]);
    let mut headers = one_header(&store.stand_in("A"));
    let problem = replace_in_headers(&mut headers, &mut store.swap_for("a.example"))
        .expect_err("does not fit");
    assert!(
        matches!(problem, SwapProblem::NotForAHeader(_)),
        "{problem:?}"
    );
    assert!(!problem.to_string().contains("real"));
}
