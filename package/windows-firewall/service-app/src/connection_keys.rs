//! What:
//!     The connection limit keys honest users and users who hid their identity.
//! Why:
//!     A client can choose an anonymous connection security context,
//!     so its place cap must not be bypassed by that choice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function connectionKey(threadIdentity: string | null, processOwner: string | null): string
//! export function capForKey(key: string, perUserCap: number): number
//! ```

/// What:
///     `UNIDENTIFIED_KEY` is the one shared key for clients whose user could not be found at all.
/// Why:
///     Such clients share one small cap instead of spending the global cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNIDENTIFIED_KEY = "unidentified";
/// ```
pub const UNIDENTIFIED_KEY: &str = "unidentified";
/// What:
///     `UNTRUSTED_PREFIX` marks clients from one user who hid their identity.
/// Why:
///     Those clients get a small cap apart from honest clients of the same user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNTRUSTED_PREFIX = "untrusted:";
/// ```
pub const UNTRUSTED_PREFIX: &str = "untrusted:";
/// What:
///     `MAX_UNTRUSTED_CLIENTS` caps hidden-identity clients per user or unidentified together.
/// Why:
///     They must never take the global thirty-two places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_UNTRUSTED_CLIENTS = 2;
/// ```
pub const MAX_UNTRUSTED_CLIENTS: usize = 2;

/// What:
///     `connection_key` picks the limit key from the thread identity and the process owner.
/// Why:
///     The process owner cannot be chosen by the client and tells apart users who hid their identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectionKey(threadIdentity: string | null, processOwner: string | null): string
/// ```
pub fn connection_key(
    thread_identity: Option<&str>,
    process_owner: Option<&str>,
) -> String {
    match thread_identity {
        Some(claimed) => return process_owner.unwrap_or(claimed).to_string(),
        None => {
            return match process_owner {
                Some(owner) => format!("{UNTRUSTED_PREFIX}{owner}"),
                None => UNIDENTIFIED_KEY.to_string(),
            };
        }
    }
}

/// What:
///     `cap_for_key` gives a key its place cap.
/// Why:
///     Honest users keep the per-user cap while untrusted keys share a small one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function capForKey(key: string, perUserCap: number): number
/// ```
pub fn cap_for_key(
    key: &str,
    per_user_cap: usize,
) -> usize {
    if key == UNIDENTIFIED_KEY || key.starts_with(UNTRUSTED_PREFIX) {
        return MAX_UNTRUSTED_CLIENTS;
    }
    return per_user_cap;
}

/// What:
///     `mod tests` declares the sidecar connection key controls.
/// Why:
///     The key shaping and caps are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `connection_keys_tests.rs` beside `connection_keys.rs`.
/// ```
#[cfg(test)]
#[path = "connection_keys_tests.rs"]
mod tests;
