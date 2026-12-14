//! What:
//! The answer one crates.io lookup gives when the command that started the wrapper asked cargo to stay offline and the
//! local cache holds no data the lookup needs.
//! Why:
//! An offline command must not make the wrapper's own requests, and a missing cache entry must not be read as a pass:
//! the refusal names the crate, what is missing, the cache file that would answer, and the one run that fills it.
//! Split out of `crates_io.rs` so that module stays under its code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // crates_io_offline.ts
//! export function offlineRefusal(name: string, missing: string): RegistryError
//! ```

/// What:
/// `use super::HISTORY_CACHE_DIR;` imports the folder under the repository root where version histories are cached.
/// Why:
/// The message names the one file a run with network access would write for the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HISTORY_CACHE_DIR } from './crates_io';
/// ```
use super::HISTORY_CACHE_DIR;
/// What:
/// `use crate::http::RegistryError;` imports the failure every registry lookup answers with.
/// Why:
/// The checks and the install step already report this type, so the refusal travels like any other lookup failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RegistryError } from '../http';
/// ```
use crate::http::RegistryError;

/// What:
/// `pub(super) fn offline_refusal(name: &str, missing: &str) -> RegistryError` builds the failure for one lookup that an
/// offline command may not make (`&str`: a borrowed, read-only text, sibling of the owned `String`).
/// Why:
/// One sentence shape serves the publish times and the version history, and a reader is told why nothing was fetched,
/// what the cache holds instead, and how to fill it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const offlineRefusal = (name: string, missing: string): RegistryError => ({
///   message: `\`${name}\` ${missing}, and this command asked cargo to stay offline (\`--offline\`, \`--frozen\`, or CARGO_NET_OFFLINE=true), so cargo-shadow made no request; the release-age and trust checks read ${HISTORY_CACHE_DIR}/<name>.json; run the same command once without the offline request so cargo-shadow caches the history, then run it offline again`,
///   status: undefined,
///   retryAfterSeconds: 0,
/// });
/// ```
pub(super) fn offline_refusal(
    name: &str,
    missing: &str,
) -> RegistryError {
    // `RegistryError` is the struct literal the trait's failures use; `status: None` says no server answered.
    return RegistryError {
        // Macro `format!`: builds the sentence from its fixed words and the two names.
        message: format!(
            "`{name}` {missing}, and this command asked cargo to stay offline (`--offline`, `--frozen`, or CARGO_NET_OFFLINE=true), so cargo-shadow made no request; the release-age and trust checks read {HISTORY_CACHE_DIR}/<name>.json; run the same command once without the offline request so cargo-shadow caches the history, then run it offline again"
        ),
        status: None,
        retry_after_seconds: 0,
    };
}
