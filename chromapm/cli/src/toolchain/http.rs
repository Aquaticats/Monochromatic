//! What:
//! The seam through which every command reaches the network:
//! an `HttpGet` trait with two methods (a size-bounded GET for registries and manifests,
//! and a streamed download to a file that returns the file's SHA-256),
//! the `HttpResponse` and `HttpError` types those methods answer with,
//! and the bounds every call respects.
//! The client that does the work lives in the files beside this one,
//! each named for what it holds:
//! the system resolver (`resolving_hosts_when_threads_are_scarce`),
//! the real client over `hyper` (`the_real_client_over_hyper`),
//! one request and its redirects (`one_request_and_its_redirects`),
//! the bounded GET and the download (`the_bounded_get_and_the_download`),
//! the client built at its first use (`the_network_client_built_at_its_first_use`),
//! and the clients a run that must not reach the network gets
//! (`a_client_that_never_reaches_the_network`).
//! Why:
//! Registry lookups go to `registry.npmjs.org` and `pypi.org` directly over HTTPS,
//! never through `curl` or `chromapm outdated`.
//! The trait keeps the rest of the crate synchronous and lets tests use a local fake.
//! Every failure names the URL,
//! and every wait is bounded.
//! This file keeps the seam and its vocabulary,
//! so a caller imports `super::http::HttpGet` and never one of the parts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // http.ts
//! export interface HttpGet {
//!   get(url: string, headers: [string, string][], maxBytes: number): HttpResponse;
//!   download(url: string, target: string, maxBytes: number): string; // returns the SHA-256 of the file
//! }
//! export * from './http/the_real_client_over_hyper.ts';
//! ```

/// Imports `fmt` from `std`.
use std::fmt;
/// Imports `Path` from `std::path`.
use std::path::Path;

/// The clients a run that must not reach the network gets.
mod a_client_that_never_reaches_the_network;
/// The redirect rules and the one request that follows them.
mod one_request_and_its_redirects;
/// System lookups with a bounded queue and fallible worker startup.
mod resolving_hosts_when_threads_are_scarce;
/// The two bounded reads of the real client:
/// the GET that collects a body,
/// and the download that hashes the file it writes.
mod the_bounded_get_and_the_download;
/// The network client that is built when its first request needs it.
mod the_network_client_built_at_its_first_use;
/// The client that owns the runtime and answers `HttpGet`.
mod the_real_client_over_hyper;

/// A client that fails every request,
/// for the commands that never need the network.
pub use self::a_client_that_never_reaches_the_network::NoNetwork;
/// A client that fails every request with the reason the real one could not be built.
pub use self::a_client_that_never_reaches_the_network::UnavailableNetwork;
/// The real client,
/// or a client that fails every request with the reason it could not be built.
pub use self::a_client_that_never_reaches_the_network::connect_or_explain;
/// The controls that read and clear how many clients a test thread built.
#[cfg(test)]
pub(crate) use self::a_client_that_never_reaches_the_network::{
    client_builds_in_this_test,
    reset_client_builds_in_this_test,
};
/// The redirect rule the real client applies,
/// exported so its tests can state it alone.
pub use self::one_request_and_its_redirects::resolve_location;
/// The network client that is built when its first request needs it.
pub use self::the_network_client_built_at_its_first_use::NetworkClientBuiltAtFirstUse;
/// The real client over `hyper`,
/// which every command that needs the network builds.
pub use self::the_real_client_over_hyper::HyperClient;

/// What:
/// The most redirects one request follows.
/// Why:
/// Neither a measurement nor an owner decision stands beside this figure:
/// no run here counted the redirects a registry or a release download goes through,
/// and no owner answer names five.
/// It is the figure the network seam was written with,
/// and what stands beside it is what it prevents:
/// a redirect that leads to another redirect with nothing counted is a wait that never ends,
/// so a sixth hop fails the request and names the URL and the count.
/// What it gives up:
/// a chain of six honest redirects fails where a person's browser follows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_REDIRECTS = 5;
/// ```
pub const MAX_REDIRECTS: usize = 5;

/// What:
/// How long connecting and receiving the response headers may take,
/// in seconds.
/// Why:
/// Neither a measurement nor an owner decision stands beside this figure:
/// no run here timed a connect to a registry from a slow link,
/// and no owner answer names thirty seconds.
/// It is the figure the seam shipped with,
/// and what stands beside it is the relation to the two below:
/// this one bounds the moment before a body can arrive,
/// the whole GET's bound is four times it,
/// and a download's idle bound is twice it,
/// so a connection that is merely slow is not mistaken for one that is dead.
/// What it gives up:
/// a registry on a link whose handshake takes longer than thirty seconds fails,
/// and the failure names the URL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECT_AND_HEADERS_TIMEOUT_SECONDS = 30;
/// ```
pub const CONNECT_AND_HEADERS_TIMEOUT_SECONDS: u64 = 30;

/// What:
/// How long a bounded GET may take in all,
/// in seconds.
/// Why:
/// Neither a measurement nor an owner decision stands beside this figure:
/// no run here timed a registry GET on a slow link,
/// and no owner answer names two minutes.
/// It is the figure the seam shipped with,
/// and what stands beside it is the size the body is already held to (`DEFAULT_MAX_GET_BYTES`) and the relation to the connect's own bound,
/// four times this one.
/// What it gives up:
/// a manifest that needs longer than two minutes fails,
/// and the failure names the URL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GET_TIMEOUT_SECONDS = 120;
/// ```
pub const GET_TIMEOUT_SECONDS: u64 = 120;

/// What:
/// How long a download may wait for its next chunk,
/// in seconds.
/// Why:
/// Neither a measurement nor an owner decision stands beside this figure:
/// no run here timed a stall on a slow link,
/// and no owner answer names a minute.
/// It is the figure the seam shipped with,
/// and what stands beside it is the one thing a stalled download and a slow one differ in:
/// a chunk that has not come in a minute is a connection that may be gone,
/// while a download that keeps delivering chunks is never cut by this bound.
/// What it gives up:
/// a link that goes quiet for more than a minute fails the download,
/// and the failure names the URL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DOWNLOAD_IDLE_TIMEOUT_SECONDS = 60;
/// ```
pub const DOWNLOAD_IDLE_TIMEOUT_SECONDS: u64 = 60;

/// What:
/// How long a whole download may take,
/// in seconds.
/// Why:
/// Neither a measurement nor an owner decision stands beside this figure:
/// no run here timed a whole archive over a slow link,
/// and no owner answer names half an hour.
/// It is the figure the seam shipped with,
/// and what stands beside it is the size the file is already held to (`DEFAULT_MAX_DOWNLOAD_BYTES`)
/// and the idle bound above:
/// half an hour is thirty times the idle bound,
/// so a download that keeps delivering chunks may take half an hour and a stalled one fails a minute in.
/// What it gives up:
/// an archive that would arrive after thirty minutes fails,
/// and the failure names the URL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DOWNLOAD_TOTAL_TIMEOUT_SECONDS = 1800;
/// ```
pub const DOWNLOAD_TOTAL_TIMEOUT_SECONDS: u64 = 1800;

/// The largest response a registry or manifest GET accepts,
/// in bytes.
pub const DEFAULT_MAX_GET_BYTES: usize = 32 * 1024 * 1024;

/// The largest file a download accepts,
/// in bytes.
pub const DEFAULT_MAX_DOWNLOAD_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// A response:
/// the status code and the (bounded) body.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HttpResponse {
    /// The HTTP status code of the final response,
    /// after redirects.
    pub status: u16,
    /// The body bytes.
    pub body: Vec<u8>,
}

/// The methods of `HttpResponse`.
impl HttpResponse {
    /// The body as text (invalid UTF-8 replaced).
    pub fn text(&self) -> String {
        return String::from_utf8_lossy(&self.body).into_owned();
    }
}

/// What:
/// A network failure:
/// the URL asked for and what went wrong.
/// Why:
/// The rule for this module is that every failure names the URL,
/// so the URL is a field,
/// not an afterthought.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HttpError extends Error { constructor(readonly url: string, message: string) { ... } }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HttpError {
    /// The URL requested.
    pub url: String,
    /// What went wrong,
    /// in operation terms.
    pub message: String,
}

/// Implements `fmt::Display` for `HttpError`.
impl fmt::Display for HttpError {
    /// Prints `url: message`.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}: {}", self.url, self.message);
    }
}

/// Implements `std::error::Error` for `HttpError`.
impl std::error::Error for HttpError {}

/// What:
/// The seam:
/// GET a bounded body,
/// or download to a file and hash it.
/// Why:
/// The real client is `HyperClient`;
/// tests use a fake that answers from a table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface HttpGet { get(...): HttpResponse; download(...): string }
/// ```
pub trait HttpGet {
    /// Offers the same client to independent registry lookups when sharing it is safe.
    /// Scripted answers that depend on a single order keep the serial path.
    fn for_parallel_lookups(&self) -> Option<&(dyn HttpGet + Sync)> {
        return None;
    }

    /// GETs `url` (HTTPS only,
    /// redirects followed),
    /// refusing bodies over `max_bytes`;
    /// `headers` are added to the request.
    /// A non-2xx status is returned,
    /// not an error,
    /// so callers can report the status with their own context.
    fn get(
        &self,
        url: &str,
        headers: &[(String, String)],
        max_bytes: usize,
    ) -> Result<HttpResponse, HttpError>;

    /// Streams `url` (HTTPS only,
    /// redirects followed) into the file `target`,
    /// refusing more than `max_bytes`,
    /// and returns the SHA-256 of the written bytes as lowercase hex.
    /// A non-2xx status is an error.
    fn download(
        &self,
        url: &str,
        target: &Path,
        max_bytes: u64,
    ) -> Result<String, HttpError>;
}
