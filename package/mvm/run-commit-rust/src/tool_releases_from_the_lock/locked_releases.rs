//! What:
//!     Reads one download row of `chromapm.lock.json`:
//!     the release word,
//!     its archive address for one architecture,
//!     and its sha256 digest.
//! Why:
//!     Every tool the preparation installs is such a row,
//!     and one reader keeps the accepted shape and refusal words the same.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! downloadInLock({ lock, row, artifact = 'linux-x64' }): DownloadedRelease
//! ```

/// What:
///     The pin shapes this reader returns.
/// Why:
///     One row of the lock is returned as a `DownloadedRelease`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DownloadedRelease, Architecture } from './the_pins';
/// ```
use super::the_pins::{
    Architecture,
    DownloadedRelease,
};

/// What:
///     The lock-field readers this row reader builds on.
/// Why:
///     Version,
///     URL and digest are all text fields of the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textInLock } from './lock_fields';
/// ```
use super::lock_fields::text_in_lock;

/// What:
///     The lock artifact row name for an architecture,
///     `linux-x64` for x64 and `linux-arm64` for arm64.
/// Why:
///     The artifact rows are keyed by this word,
///     and the caller's architecture is turned into it in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// LOCK_ARTIFACT_OF = { arm64: 'linux-arm64', x64: 'linux-x64' };
/// ```
pub fn lock_artifact_of(architecture: Architecture) -> &'static str {
    // What:     `.lock_artifact()` borrows this architecture and answers the
    //           `&'static str` row name constant.
    // Why:      The mapping lives on the enum,
    //           and both readers ask the same one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // LOCK_ARTIFACT_OF[architecture]
    // ```
    return architecture.lock_artifact();
}

/// What:
///     One download row of the lock:
///     the row's version word,
///     the archive address under `artifacts[artifact]`,
///     and its sha256 digest.
/// Why:
///     The whole-pins reader and the architecture-specific recipe reader
///     both need the same three fields and the same refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function downloadInLock({ lock, row, artifact = 'linux-x64' }): DownloadedRelease {
///   const release = textInLock({ lock, names: ['tools', row, 'version'], what: `the ${row} version` });
///   const base = ['tools', row, 'artifacts', artifact];
///   const url = textInLock({ lock, names: [...base, 'url'], what: `the ${row} ${artifact} URL` });
///   const sha256 = textInLock({ lock, names: [...base, 'sha256'], what: `the ${row} ${artifact} sha256` });
///   return { release, sha256, url };
/// }
/// ```
pub fn download_in_lock(
    lock: &serde_json::Value,
    row: &str,
    architecture: Architecture,
) -> Result<DownloadedRelease, String> {
    // What:     `let artifact: &str = ...` borrows the static artifact row
    //           name; `&str` is a borrowed text view where `String` would own it.
    // Why:      The row name is one of two constants and is only read here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const artifact = LOCK_ARTIFACT_OF[architecture];
    // ```
    let artifact = lock_artifact_of(architecture);
    let version_what = format!("the {row} version");
    // What:     `?` returns an `Err` sentence early; `Ok` carries the text.
    // Why:      A missing version refuses with the row's own sentence,
    //           same as TypeScript's throw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const release = textInLock(...);
    // ```
    let release = text_in_lock(lock, &["tools", row, "version"], version_what.as_str())?;
    let url_what = format!("the {row} {artifact} URL");
    let url = text_in_lock(
        lock,
        &["tools", row, "artifacts", artifact, "url"],
        url_what.as_str(),
    )?;
    let digest_what = format!("the {row} {artifact} sha256");
    let sha256 = text_in_lock(
        lock,
        &["tools", row, "artifacts", artifact, "sha256"],
        digest_what.as_str(),
    )?;
    // What:     `Ok(DownloadedRelease { ... })` constructs the success variant
    //           holding the three texts; the field names are the TS ones spelled
    //           in Rust snake case where needed.
    // Why:      The caller gets either the complete row or the refusal sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { release, sha256, url };
    // ```
    return Ok(DownloadedRelease {
        release,
        url,
        sha256,
    });
}
