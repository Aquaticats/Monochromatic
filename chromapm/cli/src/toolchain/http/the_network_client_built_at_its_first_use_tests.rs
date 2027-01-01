//! What:
//! The controls of the network client built at its first use:
//! no build until the first request or shared lookup needs one,
//! one build for every later call,
//! and the same failure words a client that could not be built gives today.
//! Why:
//! An install whose tools stand builds no client,
//! while an install that needs the network still reports the build's reason at its first request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test('the client is built once at its first use', () => { ... });
//! ```

/// Imports `Path` from `std::path`.
use std::path::Path;
/// Imports the atomic count of builder calls.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// Imports the client under test from its module.
use super::NetworkClientBuiltAtFirstUse;
/// Imports the trait and the refusing clients from the network seam.
use crate::toolchain::http::{
    HttpGet,
    NoNetwork,
    UnavailableNetwork,
};

/// The URL a request in these controls names.
const A_REQUEST_URL: &str = "https://example.invalid/a-request";

/// The URL a download in these controls names.
const A_DOWNLOAD_URL: &str = "https://example.invalid/a-download";

/// What:
/// The reason the real client reports when the system's root certificates cannot be loaded,
/// in the shape `src/toolchain/http/the_real_client_over_hyper.rs:102-104` builds it.
/// Why:
/// These controls hand the lazy client a builder that fails the way `HyperClient::new` does,
/// so the words it answers can be compared with `UnavailableNetwork`'s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_ROOT_CERTIFICATES_FAILURE = `cannot load the system's root certificates: fixture failure`;
/// ```
const A_ROOT_CERTIFICATES_FAILURE: &str =
    "cannot load the system's root certificates: fixture failure";

/// How many times the builder of the first control ran.
static THE_BUILDS: AtomicUsize = AtomicUsize::new(0);

/// What:
/// A client that refuses every request and counts its own build.
/// Why:
/// The control proves the builder did not run before the first request and ran only once after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aClientThatCountsItsBuild(): HttpGet & Sync {
///   theBuilds += 1;
///   return noNetwork;
/// }
/// ```
fn a_client_that_counts_its_build() -> Box<dyn HttpGet + Sync> {
    // What: one more build recorded for the control.
    // Why: the test reads this count before and after the first use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theBuilds += 1;
    // ```
    THE_BUILDS.fetch_add(1, Ordering::SeqCst);
    // What: the client that refuses every request.
    // Why: its refusal names the URL, which proves the call reached the built client.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new NoNetwork();
    // ```
    return Box::new(NoNetwork);
}

/// What:
/// A client that failed to build with `A_ROOT_CERTIFICATES_FAILURE`.
/// Why:
/// The control compares its answer with the one `UnavailableNetwork` gives today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aClientThatCannotBeBuilt(): HttpGet & Sync {
///   return new UnavailableNetwork(A_ROOT_CERTIFICATES_FAILURE);
/// }
/// ```
fn a_client_that_cannot_be_built() -> Box<dyn HttpGet + Sync> {
    // What: the refusal carrying the reason the real client could not be built.
    // Why: the lazy client must hand this very client's error back at the first request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new UnavailableNetwork(A_ROOT_CERTIFICATES_FAILURE);
    // ```
    return Box::new(UnavailableNetwork {
        reason: String::from(A_ROOT_CERTIFICATES_FAILURE),
    });
}

/// What:
/// The client is not built until its first request,
/// and every later call uses that one client.
/// Why:
/// Building at the start is the work this type removes from an install that makes no request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the client is built once at its first use', () => { ... });
/// ```
#[test]
fn the_client_is_built_once_at_its_first_use() {
    // What: the lazy client with the counting builder.
    // Why: the control reads the count around its calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const http = new NetworkClientBuiltAtFirstUse(aClientThatCountsItsBuild);
    // ```
    let http: NetworkClientBuiltAtFirstUse =
        NetworkClientBuiltAtFirstUse::new(a_client_that_counts_its_build);
    // The count covers this test's thread; nextest starts this test alone in its process.
    assert_eq!(
        THE_BUILDS.load(Ordering::SeqCst),
        0,
        "the client was built before any use"
    );
    // What: the first request, which must build the client and reach it.
    // Why: its refusal names the URL, and the count becomes one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = http.get(A_REQUEST_URL, [], Number.MAX_SAFE_INTEGER);
    // ```
    let error = http
        .get(A_REQUEST_URL, &[], usize::MAX)
        .expect_err("the built client refuses every request");
    assert_eq!(
        error.to_string(),
        format!("{A_REQUEST_URL}: this command does not use the network")
    );
    assert_eq!(
        THE_BUILDS.load(Ordering::SeqCst),
        1,
        "the first request builds the client once"
    );
    // What: a shared lookup and a download after the first request.
    // Why: neither may build another client.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // http.forParallelLookups();
    // http.download(A_DOWNLOAD_URL, 'unused', Number.MAX_SAFE_INTEGER);
    // ```
    let _parallel = http.for_parallel_lookups();
    let _download_error = http
        .download(A_DOWNLOAD_URL, Path::new("unused-target"), u64::MAX)
        .expect_err("the built client refuses every download");
    assert_eq!(
        THE_BUILDS.load(Ordering::SeqCst),
        1,
        "later uses keep the client the first use built"
    );
}

/// What:
/// A client that could not be built fails the first request and download with the same errors `UnavailableNetwork`
/// gives today.
/// Why:
/// The reason and the point of the failure must not change when the build moves to first use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a client that cannot be built fails the first request with the same words', () => { ... });
/// ```
#[test]
fn a_client_that_cannot_be_built_fails_the_first_request_with_the_same_words() {
    // What: the client whose builder fails the way `HyperClient::new` reports a root-certificate failure.
    // Why: the control compares its errors with the ones `UnavailableNetwork` already gives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const http = new NetworkClientBuiltAtFirstUse(aClientThatCannotBeBuilt);
    // ```
    let http: NetworkClientBuiltAtFirstUse =
        NetworkClientBuiltAtFirstUse::new(a_client_that_cannot_be_built);
    // What: what the already-existing unavailable client answers for the same request.
    // Why: the lazy client must keep those exact words and fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = new UnavailableNetwork(A_ROOT_CERTIFICATES_FAILURE).get(A_REQUEST_URL, [], Number.MAX_SAFE_INTEGER);
    // ```
    let expected = UnavailableNetwork {
        reason: String::from(A_ROOT_CERTIFICATES_FAILURE),
    }
    .get(A_REQUEST_URL, &[], usize::MAX)
    .expect_err("the unavailable client refuses the request");
    // What: what the lazy client answers at its first request.
    // Why: it must equal what the unavailable client answers today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actual = http.get(A_REQUEST_URL, [], Number.MAX_SAFE_INTEGER);
    // ```
    let actual = http
        .get(A_REQUEST_URL, &[], usize::MAX)
        .expect_err("the unavailable client refuses the request");
    assert_eq!(actual, expected, "the first request keeps today's error");
    // What: what the already-existing unavailable client answers for a download.
    // Why: the download must keep the same words too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedDownload = new UnavailableNetwork(A_ROOT_CERTIFICATES_FAILURE).download(A_DOWNLOAD_URL, 'unused', Number.MAX_SAFE_INTEGER);
    // ```
    let expected_download = UnavailableNetwork {
        reason: String::from(A_ROOT_CERTIFICATES_FAILURE),
    }
    .download(A_DOWNLOAD_URL, Path::new("unused-target"), u64::MAX)
    .expect_err("the unavailable client refuses the download");
    // What: what the lazy client answers at its first download.
    // Why: it must equal the unavailable client's download error today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actualDownload = http.download(A_DOWNLOAD_URL, 'unused-target', Number.MAX_SAFE_INTEGER);
    // ```
    let actual_download = http
        .download(A_DOWNLOAD_URL, Path::new("unused-target"), u64::MAX)
        .expect_err("the unavailable client refuses the download");
    assert_eq!(
        actual_download, expected_download,
        "the first download keeps today's error"
    );
}
