//! What:
//! The answer one crates.io lookup gives when the command that started the wrapper asked cargo to stay offline and the
//! local cache holds no data the lookup needs.
//! Why:
//! An offline command must not make the wrapper's own requests,
//! and a missing cache entry must not be read as a pass:
//! the refusal names the crate,
//! what is missing,
//! why nothing was fetched,
//! and the remedy for that lookup.
//! Split out of `crates_io.rs` so that module stays under its code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // crates_io_offline.ts
//! export function offlineRefusal(name: string, missing: string, remedy: string): RegistryError
//! ```

/// What:
/// `use crate::http::RegistryError;` imports the failure every registry lookup answers with.
/// Why:
/// The checks and the install step already report this type,
/// so the refusal travels like any other lookup failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RegistryError } from '../http';
/// ```
use crate::http::RegistryError;

/// What:
/// `pub(super) fn offline_refusal(name: &str, missing: &str, remedy: &str) -> RegistryError` builds the failure for one
/// lookup that an offline command may not make (`&str`:
/// a borrowed,
/// read-only text,
/// sibling of the owned `String`).
/// Why:
/// One sentence shape serves the publish times and the version history,
/// and each caller supplies the remedy that is true
/// for its own data,
/// so the message never promises a cache the other lookup cannot fill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const offlineRefusal = (name: string, missing: string, remedy: string): RegistryError => ({
///   message: `\`${name}\` ${missing}, and this command asked cargo to stay offline (\`--offline\`, \`--frozen\`, or CARGO_NET_OFFLINE=true), so cargo-shadow made no request; ${remedy}`,
///   status: undefined,
///   retryAfterSeconds: 0,
/// });
/// ```
pub(super) fn offline_refusal(
    name: &str,
    missing: &str,
    remedy: &str,
) -> RegistryError {
    // `RegistryError` is the struct literal the trait's failures use; `status: None` says no server answered.
    return RegistryError {
        // Macro `format!`: builds the sentence from its fixed words and the three names.
        message: format!(
            "`{name}` {missing}, and this command asked cargo to stay offline (`--offline`, `--frozen`, or CARGO_NET_OFFLINE=true), so cargo-shadow made no request; {remedy}"
        ),
        status: None,
        retry_after_seconds: 0,
    };
}
