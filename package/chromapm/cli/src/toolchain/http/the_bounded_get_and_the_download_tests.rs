//! Exercise the real streaming reader with a deterministic in-memory HTTP body.

use super::*;
use flate2::Compression;
use flate2::write::GzEncoder;
use hyper::Response;
use hyper::body::{
    Body,
    Bytes,
    Frame,
};
use std::pin::Pin;
use std::task::{
    Context,
    Poll,
};

/// Each item is a received HTTP frame or a connection error.
struct Frames(std::vec::IntoIter<Result<Frame<Bytes>, &'static str>>);

impl Body for Frames {
    type Data = Bytes;
    type Error = &'static str;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        _context: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, &'static str>>> {
        return Poll::Ready(self.0.next());
    }
}

/// Supply the bytes in two frames and optionally cut the transfer short.
fn reply(
    bytes: &[u8],
    coding: Option<&str>,
    broken: bool,
) -> Response<Frames> {
    let (left, right) = bytes.split_at(bytes.len() / 2);
    let mut pieces = vec![
        Ok(Frame::data(Bytes::copy_from_slice(left))),
        Ok(Frame::data(Bytes::copy_from_slice(right))),
    ];
    if broken {
        pieces.push(Err("transfer interrupted"));
    }
    let mut response = Response::builder();
    if let Some(name) = coding {
        response = response.header("content-encoding", name);
    }
    return response.body(Frames(pieces.into_iter())).expect("response");
}

/// Fail the test if the reader asks for more attempts than the fixture supplies.
fn read(
    responses: impl IntoIterator<Item = Response<Frames>>,
    limit: usize,
) -> Result<HttpResponse, HttpError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("runtime");
    let mut pending = responses.into_iter();
    let result = runtime.block_on(get_from("https://example.invalid/page", limit, || {
        return std::future::ready(Ok(pending.next().expect("unexpected request")));
    }));
    return result;
}

/// Compress one member with the same library the installer uses.
fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(bytes).expect("fixture");
    return encoder.finish().expect("finish member");
}

/// A receipt for the first bytes of a page cannot complete the second attempt.
#[test]
fn a_broken_successful_body_starts_a_fresh_get_once() {
    let result = read(
        [
            reply(b"partial", None, true),
            reply(b"complete", None, false),
        ],
        8,
    )
    .expect("the next response is complete");
    assert_eq!(result.body, b"complete");
    let twice = read([reply(b"x", None, true), reply(b"y", None, true)], 8)
        .expect_err("the second interruption ends the request");
    assert_eq!(twice.url, "https://example.invalid/page");
    assert!(twice.message.contains("transfer interrupted"));
}

/// No retry follows an HTTP refusal,
/// including a refusal with a broken body.
#[test]
fn an_http_refusal_never_repeats_the_request() {
    for broken in [true, false] {
        let mut response = reply(b"slow down", None, broken);
        *response.status_mut() = hyper::StatusCode::TOO_MANY_REQUESTS;
        if let Ok(answer) = read([response], 32) {
            assert_eq!(answer.status, 429);
        }
    }
}

/// Metadata may arrive in more than one gzip member or without compression.
#[test]
fn gzip_and_identity_answer_with_the_original_bytes() {
    let first = gzip(b"[");
    let second = gzip(b"]");
    let all = [first, second].concat();
    let answer = read([reply(&all, Some("GZip"), false)], all.len()).expect("complete");
    assert_eq!(answer.body, b"[]");
    assert_eq!(
        read([reply(b"[]", Some("identity"), false)], 2)
            .expect("plain")
            .body,
        b"[]"
    );
}

/// A response must fit the same bound on the wire and when decoded.
#[test]
fn both_lengths_are_bounded_and_a_limit_never_retries() {
    let small = gzip(b"small");
    assert!(read([reply(&small, Some("gzip"), false)], small.len() - 1).is_err());
    let raw = vec![b'x'; 8192];
    let short = gzip(&raw);
    assert!(short.len() < raw.len());
    assert!(read([reply(&short, Some("gzip"), false)], raw.len() - 1).is_err());
    assert_eq!(
        read([reply(&short, Some("gzip"), false)], raw.len())
            .expect("at the limit")
            .body,
        raw
    );
}

/// A well formed JSON prefix cannot hide a broken checksum or an unsupported encoding.
#[test]
fn a_corrupt_or_unsupported_body_does_not_start_another_get() {
    let mut corrupt = gzip(b"[]");
    corrupt.pop();
    assert!(read([reply(&corrupt, Some("gzip"), false)], 1024).is_err());
    assert!(read([reply(b"[]", Some("br"), false)], 1024).is_err());
    let mut ambiguous = reply(b"[]", Some("identity"), false);
    ambiguous.headers_mut().append(
        "content-encoding",
        hyper::header::HeaderValue::from_static("gzip"),
    );
    assert!(read([ambiguous], 1024).is_err());
}
