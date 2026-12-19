//! What:
//!     Controls for the Tokio decision cache key inputs.
//! Why:
//!     A cache key that misses an input would keep a stale runtime decision after that input changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as tokioDecisionCache from './tokio_decision_cache.ts';
//! ```

/// What:
///     Every item in `tokio_decision_cache.rs`.
/// Why:
///     The controls call the cache key function directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tokioDecisionCache from './tokio_decision_cache.ts';
/// ```
use super::*;

/// What:
///     Checks that the Tokio decision cache key changes with the host target,
///     lock bytes,
///     manifest path and manifest content hash.
/// Why:
///     Each of those inputs can change the resolved Tokio graph or runtime flavor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const base = tokioDecisionKey('host-a', lock, manifests);
/// expect(base).not.toBe(tokioDecisionKey('host-b', lock, manifests));
/// expect(base).not.toBe(tokioDecisionKey('host-a', lock2, manifests));
/// expect(base).not.toBe(tokioDecisionKey('host-a', lock, changedHash));
/// expect(base).not.toBe(tokioDecisionKey('host-a', lock, changedPath));
/// ```
#[test]
fn the_tokio_decision_key_covers_host_lock_and_manifest_inputs() {
    let manifests: Vec<(String, String)> = vec![(
        String::from("/crate/Cargo.toml"),
        String::from("manifest-hash-a"),
    )];
    let base: String = tokio_decision_key("host-a", b"lock-a", &manifests);
    assert_ne!(
        base,
        tokio_decision_key("host-b", b"lock-a", &manifests),
        "the host target changes the key"
    );
    assert_ne!(
        base,
        tokio_decision_key("host-a", b"lock-b", &manifests),
        "the lock bytes change the key"
    );
    let changed_hash: Vec<(String, String)> = vec![(
        String::from("/crate/Cargo.toml"),
        String::from("manifest-hash-b"),
    )];
    assert_ne!(
        base,
        tokio_decision_key("host-a", b"lock-a", &changed_hash),
        "a manifest content hash changes the key"
    );
    let changed_path: Vec<(String, String)> = vec![(
        String::from("/other/Cargo.toml"),
        String::from("manifest-hash-a"),
    )];
    assert_ne!(
        base,
        tokio_decision_key("host-a", b"lock-a", &changed_path),
        "a manifest path changes the key"
    );
}
