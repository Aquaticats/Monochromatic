//! What:
//!  Download the pinned cargo-nextest archive over HTTPS.
//! Why:
//!  A fresh checkout has no cached archive and the fuzz image has no network,
//!  so the host fetches the archive before the image is built.
//!  The caller checks the digest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const response = await fetch(nextestUrl);
//! ```

/// What:
///  The seam this file fills and the answer it gives.
/// Why:
///  `source_snapshot_nextest.rs` checks the status and digest of every answer,
///  so this file only moves bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NextestArchiveSource, NextestFetchResponse } from './source-snapshot-nextest.ts';
/// ```
use crate::source_snapshot_nextest::{
    NextestArchiveSource,
    NextestFetchResponse,
};
/// What:
///  `Duration` is a length of time.
/// Why:
///  A silent server has to end the download at some point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
///  `ARCHIVE_BYTES` is the largest archive body accepted from the server,
///  64 MiB,
///  the package's capture limit.
///  `u64` and not `usize`,
///  because the HTTP client counts body bytes in `u64` on every platform.
/// Why:
///  A longer body cannot match the locked digest,
///  so reading stops there;
///  the locked 0.9.155 musl archive measured 10,046,701 bytes on 2026-12-30,
///  and the shared bound leaves room for later releases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const archiveBytes = 67_108_864;
/// ```
const ARCHIVE_BYTES: u64 = crate::fuzz_command_process::CAPTURE_LIMIT_BYTES as u64;

/// What:
///  How long the server may stay silent before the download counts as failed.
/// Why:
///  A slow connection that still delivers bytes is never cut off.
///  The value is the silence Node's `fetch` allowed the TypeScript version of this download.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const silenceLimitMs = 300_000;
/// ```
const SILENCE_LIMIT: Duration = Duration::from_secs(300);

/// What:
///  The real network as a source of the archive.
/// Why:
///  The command passes this one and tests pass a stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const httpsNextestArchive: NextestArchiveSource = { fetch };
/// ```
pub struct HttpsNextestArchive;

/// Sends the one GET request to the real network and answers its status with the body bytes.
impl NextestArchiveSource for HttpsNextestArchive {
    /// What:
    ///  Send one GET request,
    ///  follow its redirects and return the status with the body.
    /// Why:
    ///  A status such as 404 is an answer the caller words,
    ///  so only a request without an answer is an error here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const response = await fetch(url);
    /// return { ok: response.ok, status: response.status, bytes: await response.bytes() };
    /// ```
    fn fetch(
        &self,
        url: &str,
    ) -> Result<NextestFetchResponse, String> {
        // `.into()` turns the finished settings into the client that uses them.
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_per_read(Some(SILENCE_LIMIT))
            .build()
            .into();
        let mut response = match agent.get(url).call() {
            Ok(answer) => answer,
            Err(error) => return Err(format!("Downloading {url} failed: {error}")),
        };
        let ok: bool = response.status().is_success();
        let status: u16 = response.status().as_u16();
        // The body of a refusal is not the archive and nobody reads it.
        if !ok {
            return Ok(NextestFetchResponse {
                ok,
                status,
                bytes: Vec::new(),
            });
        }
        return match response
            .body_mut()
            .with_config()
            .limit(ARCHIVE_BYTES)
            .read_to_vec()
        {
            Ok(bytes) => Ok(NextestFetchResponse {
                ok,
                status,
                bytes,
            }),
            Err(error) => Err(format!("Downloading {url} failed: {error}")),
        };
    }
}
