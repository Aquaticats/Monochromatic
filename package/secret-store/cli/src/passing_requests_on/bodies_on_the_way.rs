//! What:
//! The text of a request or an answer while it is passed on.
//! Why:
//! A download can be larger than the memory,
//! and some answers never end.
//! So a text is passed on piece by piece.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Passing = ReadableStream<Uint8Array>;
//! ```

/// What:
/// A type that has no values.
/// Why:
/// Some texts cannot fail,
/// and this is how Rust writes that down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The type `never`.
/// ```
use std::convert::Infallible;

/// What:
/// The library for texts that come in pieces.
/// `http-body-util` belongs to `hyper`.
/// `BodyExt` adds functions to every such text,
/// `Full` is one that is already complete,
/// and `BoxBody` is any of them behind one type.
/// Why:
/// What comes from a program,
/// from a site and from the service itself has to fit into the same functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: ReadableStream.
/// ```
use http_body_util::{
    BodyExt,
    Full,
    combinators::BoxBody,
};

/// What:
/// Parts of `hyper`,
/// the usual library for HTTP in Rust.
/// `Bytes` is a piece of text that can be shared without copying,
/// `Incoming` is a text that comes in,
/// `Response` is an answer,
/// `StatusCode` its number,
/// and the rest is for its headers.
/// Why:
/// Both sides of the service speak through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Request and Response.
/// ```
use hyper::{
    Response,
    StatusCode,
    body::{
        Bytes,
        Incoming,
    },
    header::{
        CONTENT_TYPE,
        HeaderValue,
    },
};

/// What:
/// Any error that may be handed to another thread.
/// Why:
/// Errors come from several libraries here,
/// and all that is done with them is showing their words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Problem = Error;
/// ```
pub type Problem = Box<dyn std::error::Error + Send + Sync>;

/// What:
/// A text on its way,
/// wherever it comes from.
/// Why:
/// With one type for all,
/// the same function passes on a request of a program and an answer of the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Passing = ReadableStream<Uint8Array>;
/// ```
pub type Passing = BoxBody<Bytes, Problem>;

/// What:
/// A text that comes in from a program or a site.
/// Why:
/// Nothing of it is read yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const comingIn = (text: ReadableStream) => text;
/// ```
pub fn coming_in(text: Incoming) -> Passing {
    return text.map_err(Problem::from).boxed();
}

/// What:
/// A text that is already complete.
/// Why:
/// One that was read as a whole to replace something in it is sent on like this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const complete = (text: Uint8Array) => new Blob([text]).stream();
/// ```
pub fn complete(text: Bytes) -> Passing {
    return Full::new(text).map_err(cannot_happen).boxed();
}

/// What:
/// Turns an error that cannot happen into any other.
/// Why:
/// A complete text cannot fail,
/// but the shared type has a place for errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cannotHappen = (problem: never): Problem => problem;
/// ```
fn cannot_happen(problem: Infallible) -> Problem {
    match problem {}
}

/// What:
/// An answer of the service itself.
/// Why:
/// Most programs show the text of an answer that they cannot use,
/// so it starts with the name of this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inOwnWords = (status: number, words: string) => new Response(`secret: ${words}\n`, { status });
/// ```
pub fn in_own_words(
    status: StatusCode,
    words: &str,
) -> Response<Passing> {
    let mut answer: Response<Passing> =
        Response::new(complete(Bytes::from(format!("secret: {words}\n"))));
    *answer.status_mut() = status;
    answer.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    return answer;
}

/// What:
/// An error with everything that led to it,
/// in one line.
/// Why:
/// Libraries often say only "client error",
/// and the reason is one step further.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withCauses(problem: Error): string
/// ```
pub fn with_causes(problem: &(dyn std::error::Error + 'static)) -> String {
    let mut words: String = problem.to_string();
    let mut next: Option<&(dyn std::error::Error + 'static)> = problem.source();
    while let Some(cause) = next {
        words.push_str(": ");
        words.push_str(&cause.to_string());
        next = cause.source();
    }
    return words;
}
