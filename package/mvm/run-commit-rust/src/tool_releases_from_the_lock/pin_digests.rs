//! What:
//!     The two template digests of one lock reading,
//!     and the JSON spelling of a pinned row they hash.
//! Why:
//!     A stored template is reused only when its digest matches,
//!     so the same rows must hash to the same digest as the TypeScript
//!     program computed for templates already made.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const digest = createHash('sha256')
//!   .update(lockText)
//!   .update(JSON.stringify({ pants: pins.pants, podman: pins.podman }))
//!   .digest('hex')
//!   .slice(0, 32);
//! const androidDigest = createHash('sha256')
//!   .update(JSON.stringify({ androidSdk: pins.androidSdk, java: pins.java }))
//!   .digest('hex')
//!   .slice(0, 32);
//! ```

/// What:
///     The shared sha256 helper.
/// Why:
///     The template digests are sha256 of the lock text and pinned rows,
///     and the compiled-program key hashes its JSON the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use crate::sha256_text::sha256_hex_of_parts;

/// What:
///     The pins types the digests spell out as JSON.
/// Why:
///     The digest helpers take the pins and write their JSON fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AndroidSdkPins, DownloadedRelease, JavaPins, ToolchainPins } from './the_pins';
/// ```
use super::the_pins::{
    AndroidSdkPins,
    DownloadedRelease,
    JavaPins,
    ToolchainPins,
};

/// What:
///     The number of hexadecimal characters kept of each preparation digest:
///     32,
///     the first half of the sha256 hex text.
/// Why:
///     The template names were built from exactly these 32 characters,
///     and keeping more or fewer would prepare new templates for old locks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DIGEST_HEX_LENGTH = 32;
/// ```
const DIGEST_HEX_LENGTH: usize = 32;

/// What:
///     Appends one text as a JSON string,
///     spelled by `serde_json`.
/// Why:
///     The digest inputs hash the exact JSON text the TypeScript program produced,
///     and `serde_json` escapes the same characters in the same way as `JSON.stringify`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// into += JSON.stringify(text);
/// ```
fn append_json_string(
    into: &mut String,
    text: &str,
) {
    into.push_str(serde_json::Value::from(text).to_string().as_str());
}

/// What:
///     The JSON text `JSON.stringify` of one downloaded release produces:
///     `{"release":...,"sha256":...,"url":...}` in that field order.
/// Why:
///     The preparation digest hashes this exact text for the Pants and podman
///     rows,
///     and the Android digest hashes it inside the Java and SDK rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ release, sha256, url })
/// ```
fn downloaded_release_json(release: &DownloadedRelease) -> String {
    // What:     `let mut text = String::new();` starts an empty owned text
    //           to grow with `push_str`. The sibling `&str` borrows existing text.
    // Why:      The JSON spelling is built here and may outlive its parts.
    let mut text = String::new();
    text.push_str("{\"release\":");
    append_json_string(&mut text, release.release.as_str());
    text.push_str(",\"sha256\":");
    append_json_string(&mut text, release.sha256.as_str());
    text.push_str(",\"url\":");
    append_json_string(&mut text, release.url.as_str());
    text.push('}');
    // What:     `text` as the tail expression is the function's return value.
    // Why:      The digest code hashes exactly this text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.stringify(...);
    // ```
    return text;
}

/// What:
///     The JSON text `JSON.stringify` of the JDK pins produces,
///     with `home` after the download row's three fields.
/// Why:
///     The Android digest hashes this exact text,
///     and the Java row's field order puts `home` last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ release, sha256, url, home })
/// ```
fn java_json(java: &JavaPins) -> String {
    let mut text = String::new();
    text.push_str("{\"release\":");
    append_json_string(&mut text, java.release.as_str());
    text.push_str(",\"sha256\":");
    append_json_string(&mut text, java.sha256.as_str());
    text.push_str(",\"url\":");
    append_json_string(&mut text, java.url.as_str());
    text.push_str(",\"home\":");
    append_json_string(&mut text, java.home.as_str());
    text.push('}');
    return text;
}

/// What:
///     The JSON text `JSON.stringify` of the Android SDK pins produces,
///     with `home`,
///     `packages` and `sdkRoot` after the download row's fields.
/// Why:
///     The Android digest hashes this exact text,
///     and the packages list is part of what must not change silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ release, sha256, url, home, packages, sdkRoot })
/// ```
fn android_sdk_json(android_sdk: &AndroidSdkPins) -> String {
    let mut text = String::new();
    text.push_str("{\"release\":");
    append_json_string(&mut text, android_sdk.release.as_str());
    text.push_str(",\"sha256\":");
    append_json_string(&mut text, android_sdk.sha256.as_str());
    text.push_str(",\"url\":");
    append_json_string(&mut text, android_sdk.url.as_str());
    text.push_str(",\"home\":");
    append_json_string(&mut text, android_sdk.home.as_str());
    text.push_str(",\"packages\":[");
    let mut first_package = true;
    for package in android_sdk.packages.iter() {
        if !first_package {
            text.push(',');
        }
        first_package = false;
        append_json_string(&mut text, package.as_str());
    }
    text.push_str("],\"sdkRoot\":");
    append_json_string(&mut text, android_sdk.sdk_root.as_str());
    text.push('}');
    return text;
}

/// What:
///     32 lowercase hex characters of a sha256 digest of some bytes,
///     built one update at a time.
/// Why:
///     Both template digests are sha256s truncated to this length,
///     taken of the same byte sequences as in TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function digestOf(...parts: string[]): string {
///   const hash = createHash('sha256');
///   for (const part of parts) hash.update(part);
///   return hash.digest('hex').slice(0, 32);
/// }
/// ```
fn hex32_of_parts(parts: &[&str]) -> String {
    // What:     `sha256_hex_of_parts(parts)` feeds each part's bytes into one
    //           sha256 and returns its 64 lower-case hex digits.
    // Why:      The shared helper keeps one hash spelling in the crate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hex = createHash('sha256'); for (const part of parts) hex.update(part); hex.digest('hex');
    // ```
    let mut hex = sha256_hex_of_parts(parts);
    // What:     `hex.truncate(32)` cuts the owned text to its first 32 characters.
    // Why:      Both digests keep exactly `DIGEST_HEX_LENGTH` characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hex.slice(0, 32)
    // ```
    hex.truncate(DIGEST_HEX_LENGTH);
    return hex;
}

/// What:
///     The preparation digest:
///     32 hex characters of the sha256 of the lock
///     text followed by the JSON spelling of the Pants and podman rows.
/// Why:
///     Naming the Pants row inside the digest makes a template prepared
///     before Pants was installed prepare again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const digest = createHash('sha256')
///   .update(lockText)
///   .update(JSON.stringify({ pants: pins.pants, podman: pins.podman }))
///   .digest('hex')
///   .slice(0, 32);
/// ```
pub fn preparation_digest(
    lock_text: &str,
    pins: &ToolchainPins,
) -> String {
    let pants_json = downloaded_release_json(&pins.pants);
    let podman_json = downloaded_release_json(&pins.podman);
    let rows_json = format!("{{\"pants\":{pants_json},\"podman\":{podman_json}}}");
    return hex32_of_parts(&[lock_text, rows_json.as_str()]);
}

/// What:
///     The Android digest:
///     32 hex characters of the sha256 of the JSON
///     spelling of only the JDK and Android SDK pins.
/// Why:
///     A change to another tool must not download the SDK again,
///     so this digest sees only these two rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const androidDigest = createHash('sha256')
///   .update(JSON.stringify({ androidSdk: pins.androidSdk, java: pins.java }))
///   .digest('hex')
///   .slice(0, 32);
/// ```
pub fn android_digest(pins: &ToolchainPins) -> String {
    let android_json = android_sdk_json(&pins.android_sdk);
    let java_json = java_json(&pins.java);
    let pins_json = format!("{{\"androidSdk\":{android_json},\"java\":{java_json}}}");
    return hex32_of_parts(&[pins_json.as_str()]);
}
