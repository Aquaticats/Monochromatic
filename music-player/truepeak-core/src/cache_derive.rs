//! Key,
//! ID,
//! and input derivations for the encrypted peak cache (behind `service`).
//!
//! Every secret-bearing hash goes through [`h`]:
//! SHA-512 over length-prefixed byte slices,
//! so two different part lists can never encode to the same byte stream.
//! Whole-second modified times are reduced modulo 15 minutes ([`SHIFT_STEP_NS`]) so a FAT32
//! card read across time zones or daylight-saving shifts matches without retry hacks.

/// Import the cache identity tuple that keys measurement records and folders.
/// What:
///     `CacheIdentity` carries the four-part policy,
/// meter,
/// decoder stack,
/// and schema version tuple.
/// Why:
///     Measurements and identity directory names bind to the exact identity that produced them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CacheIdentity } from "./policy";
/// ```
use crate::policy::CacheIdentity;

/// Import SHA-512 from the `sha2` crate.
/// What:
///     `sha2` is the RustCrypto pure-Rust SHA-2 hash implementation.
///     `Digest` is the trait providing `new`,
/// `update`,
/// and `finalize`;
///     `Sha512` computes a 64-byte (512-bit) cryptographic digest.
/// Why:
///     Every key,
/// lookup ID,
/// secret check,
/// and XOR keystream derives from SHA-512 with domain separation and length prefixes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from "node:crypto";
/// ```
use sha2::{
    Digest,
    Sha512,
};

/// What:
///     `pub type Key = [u8; 32];` names a fixed 32-byte (256-bit) secret or symmetric key.
///     Sibling `[u8; 16]` is too short for 256-bit keys;
///     `Vec<u8>` allocates on the heap.
/// Why:
///     Stack-allocated fixed bytes avoid heap churn and prevent wrong-length keys at compile time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Key = Uint8Array; // always 32 bytes
/// ```
pub type Key = [u8; 32];

/// Domain separator for size+time records.
pub const DOMAIN_STAT: &[u8] = b"monochromatic.cache.stat.v1";
/// Domain separator for size+name records.
pub const DOMAIN_NAME: &[u8] = b"monochromatic.cache.name.v1";
/// Domain separator for content+identity measurement records.
pub const DOMAIN_MEASURE: &[u8] = b"monochromatic.cache.measure.v1";
/// Domain separator for outer AES-256-GCM store family keys.
pub const DOMAIN_OUTER: &[u8] = b"monochromatic.cache.outer.v1";
/// Domain separator for per-segment AES-256-GCM keys derived from a 128-bit random segment ID.
pub const DOMAIN_SEG: &[u8] = b"monochromatic.cache.seg.v1";
/// Domain separator for time and Opus lock locators and masks.
pub const DOMAIN_LOCK: &[u8] = b"monochromatic.cache-lock.v1";
/// Domain separator for the public lock-file integrity key.
pub const DOMAIN_LOCK_FILE: &[u8] = b"monochromatic.cache.lock-file.v1";
/// Domain separator for hashed identity directory names under `measure/`.
pub const DOMAIN_IDENTITY_DIR: &[u8] = b"monochromatic.cache.identity-dir.v1";
/// Domain separator for content-derived unit keys inside the sealed `units` file.
pub const DOMAIN_UNITS: &[u8] = b"monochromatic.cache.units.v1";
/// Domain separator for opaque track references in plain playback/notice files.
pub const DOMAIN_PLAYBACK: &[u8] = b"monochromatic.cache.playback-ref.v1";
/// Domain separator for XXH3-128 content IDs.
pub const DOMAIN_CONTENT: &[u8] = b"monochromatic.cache.content.v1";
/// Domain separator for 24-bit page cluster prefixes.
pub const DOMAIN_PAGE: &[u8] = b"monochromatic.cache.page.v1";
/// Domain separator for 16-bit folder cluster prefixes.
pub const DOMAIN_FOLDER: &[u8] = b"monochromatic.cache.folder.v1";
/// Domain separator for sealing the selected track path in the session file.
pub const DOMAIN_SESSION: &[u8] = b"monochromatic.cache.session.v1";
/// Domain separator for the 8-byte plain secret check beside a store.
pub const DOMAIN_CHECK: &[u8] = b"monochromatic.cache.secret-check.v1";
/// Domain separator for sealing a previous generation secret inside the current generation.
pub const DOMAIN_CHAIN: &[u8] = b"monochromatic.cache.chain.v1";

/// Fifteen minutes in nanoseconds (900 seconds).
/// What:
///     `pub const SHIFT_STEP_NS: i128 = 900 * 1_000_000_000;`.
///     `i128` matches signed Unix timestamps in nanoseconds without overflow.
/// Why:
///     Every time-zone and DST offset in tzdata (1990 to 2039) is a multiple of 15 minutes,
///     so reducing whole-second FAT timestamps modulo this step absorbs local-time shifts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SHIFT_STEP_NS = 900n * 1_000_000_000n;
/// ```
pub const SHIFT_STEP_NS: i128 = 900 * 1_000_000_000;

/// What:
///     `pub fn h(parts: &[&[u8]]) -> [u8; 64]`.
///     Computes SHA-512 over each slice preceded by its byte length as a little-endian `u32`.
/// Why:
///     Length prefixing prevents boundary ambiguity between adjacent slices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function h(parts: Uint8Array[]): Uint8Array { /* sha512 length-prefixed */ }
/// ```
pub fn h(parts: &[&[u8]]) -> [u8; 64] {
    // Initialize a streaming SHA-512 hasher.
    let mut hasher = Sha512::new();
    // Feed each part with its u32 LE length prefix.
    for part in parts {
        let len_bytes = (part.len() as u32).to_le_bytes();
        hasher.update(len_bytes);
        hasher.update(part);
    }
    // Finalize into a fixed 64-byte array.
    let digest: [u8; 64] = hasher.finalize().into();
    return digest;
}

/// What:
///     `pub fn is_whole_second(time_ns: i128) -> bool`.
///     Reports whether a nanosecond timestamp has zero sub-second remainder.
/// Why:
///     Whole-second timestamps come from FAT32 (2 s),
///     archives,
///     or Android MediaStore (1 s),
///     and receive both modulo-15-minute folding and per-file `btime` / name disambiguation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isWholeSecond(timeNs: bigint): boolean { return ((timeNs % 1_000_000_000n) + 1_000_000_000n) % 1_000_000_000n === 0n; }
/// ```
pub fn is_whole_second(time_ns: i128) -> bool {
    return time_ns.rem_euclid(1_000_000_000) == 0;
}

/// What:
///     `pub fn stat_input(size: u64, mtime_ns: i128, file_name: &str) -> Vec<u8>`.
///     Encodes the key input for a size+time record.
/// Why:
///     Whole-second times fold modulo 15 minutes and append the file name so two songs sharing
///     size and coarse time remain distinct while surviving copies with the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function statInput(size: bigint, mtimeNs: bigint, fileName: string): Uint8Array { ... }
/// ```
pub fn stat_input(
    size: u64,
    mtime_ns: i128,
    file_name: &str,
) -> Vec<u8> {
    // Allocate a mutable byte buffer starting with the u64 LE file size.
    let mut out: Vec<u8> = size.to_le_bytes().to_vec();
    if is_whole_second(mtime_ns) {
        let folded = mtime_ns.rem_euclid(SHIFT_STEP_NS);
        out.extend_from_slice(&folded.to_le_bytes());
        out.extend_from_slice(file_name.as_bytes());
    } else {
        out.extend_from_slice(&mtime_ns.to_le_bytes());
    }
    return out;
}

/// What:
///     `pub fn name_input(size: u64, parent_folder: &str, file_name: &str) -> Vec<u8>`.
///     Encodes size plus length-prefixed parent folder name and file name.
/// Why:
///     Parent folder name prevents collisions between identically named files such as `01.flac`
///     in different albums that happen to share a byte size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nameInput(size: bigint, parentFolder: string, fileName: string): Uint8Array { ... }
/// ```
pub fn name_input(
    size: u64,
    parent_folder: &str,
    file_name: &str,
) -> Vec<u8> {
    let mut out: Vec<u8> = size.to_le_bytes().to_vec();
    for part in [parent_folder, file_name] {
        let bytes = part.as_bytes();
        let clamped_len = bytes.len().min(usize::from(u16::MAX));
        out.extend_from_slice(&(clamped_len as u16).to_le_bytes());
        out.extend_from_slice(&bytes[..clamped_len]);
    }
    return out;
}

/// What:
///     `pub fn identity_bytes(identity: CacheIdentity) -> [u8; 28]`.
///     Serializes the four-part `CacheIdentity` tuple in fixed little-endian order.
/// Why:
///     Both `measure_input` and `identity_dir` share this exact byte layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function identityBytes(id: CacheIdentity): Uint8Array { /* 28 LE bytes */ }
/// ```
pub fn identity_bytes(identity: CacheIdentity) -> [u8; 28] {
    let mut buf: [u8; 28] = [0_u8; 28];
    buf[0..8].copy_from_slice(&identity.policy_id.to_le_bytes());
    buf[8..16].copy_from_slice(&identity.meter_id.to_le_bytes());
    buf[16..24].copy_from_slice(&identity.decoder_stack_id.to_le_bytes());
    buf[24..28].copy_from_slice(&identity.schema_version.to_le_bytes());
    return buf;
}

/// What:
///     `pub fn measure_input(content: u128, identity: CacheIdentity) -> Vec<u8>`.
///     Encodes content ID and cache identity for measurement record derivation.
/// Why:
///     Identical audio across paths shares one measurement while policy changes isolate cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function measureInput(content: bigint, identity: CacheIdentity): Uint8Array { ... }
/// ```
pub fn measure_input(
    content: u128,
    identity: CacheIdentity,
) -> Vec<u8> {
    let id_bytes = identity_bytes(identity);
    let mut out: Vec<u8> = Vec::with_capacity(16 + id_bytes.len());
    out.extend_from_slice(&content.to_le_bytes());
    out.extend_from_slice(&id_bytes);
    return out;
}

/// Extract the first 32 bytes of a 64-byte SHA-512 output as a symmetric key.
/// What:
///     `fn first_key(digest: [u8; 64]) -> Key`.
/// Why:
///     Shared helper keeps key slicing out of every derivation function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstKey(digest: Uint8Array): Uint8Array { return digest.slice(0, 32); }
/// ```
fn first_key(digest: [u8; 64]) -> Key {
    let mut key: Key = [0_u8; 32];
    key.copy_from_slice(&digest[..32]);
    return key;
}

/// Derive the AES-256-GCM family key for one store family (`ids`,
/// `measure`,
/// `units`).
pub fn outer_key(
    lib: &Key,
    family: u8,
) -> Key {
    return first_key(h(&[DOMAIN_OUTER, lib, &[family]]));
}

/// Derive a unique AES-256-GCM key for one segment from its 128-bit random segment ID.
/// What:
///     `pub fn seg_key(family_key: &Key, seg_id: u128) -> Key`.
/// Why:
///     Eliminates the 40-bit random segment ID nonce birthday bound:
/// each segment encrypts under its own 256-bit key,
/// so `(array, level, chunk)` nonces never collide across segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function segKey(familyKey: Uint8Array, segId: bigint): Uint8Array { ... }
/// ```
pub fn seg_key(
    family_key: &Key,
    seg_id: u128,
) -> Key {
    return first_key(h(&[DOMAIN_SEG, family_key, &seg_id.to_le_bytes()]));
}

/// Derive the AES-256-GCM key that seals the selected track path inside the session file.
pub fn session_key(lib: &Key) -> Key {
    return first_key(h(&[DOMAIN_SESSION, lib]));
}

/// Derive the 8-byte plain secret check stored beside a generation to reject wrong keystore secrets.
pub fn secret_check(lib: &Key) -> [u8; 8] {
    let digest = h(&[DOMAIN_CHECK, lib]);
    let mut check: [u8; 8] = [0_u8; 8];
    check.copy_from_slice(&digest[..8]);
    return check;
}

/// Derive the AES-256-GCM key that seals the previous generation's secret inside `chain`.
pub fn chain_key(lib: &Key) -> Key {
    return first_key(h(&[DOMAIN_CHAIN, lib]));
}

/// Derive the public integrity key for lock-store chunk sealing (hides nothing;
/// catches torn chunks).
pub fn lock_file_key(salt: u64) -> Key {
    return first_key(h(&[DOMAIN_LOCK_FILE, &salt.to_le_bytes()]));
}

/// Derive the hex directory name under `measure/` for one cache identity.
pub fn identity_dir(
    lib: &Key,
    identity: CacheIdentity,
) -> String {
    let id_bytes = identity_bytes(identity);
    let digest = h(&[DOMAIN_IDENTITY_DIR, lib, &id_bytes]);
    return hex(&digest[..8]);
}

/// Derive a 16-byte opaque reference for plain state files (such as unplayable-notice history).
pub fn playback_ref(
    lib: &Key,
    content: u128,
) -> [u8; 16] {
    let digest = h(&[DOMAIN_PLAYBACK, lib, &content.to_le_bytes()]);
    let mut out: [u8; 16] = [0_u8; 16];
    out.copy_from_slice(&digest[..16]);
    return out;
}

/// Encode bytes as lowercase hexadecimal text.
/// What:
///     `pub fn hex(bytes: &[u8]) -> String`.
/// Why:
///     Formats segment filenames,
/// identity directory names,
/// and manifest checksums.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function hex(bytes: Uint8Array): string { return [...bytes].map(b => b.toString(16).padStart(2, "0")).join(""); }
/// ```
pub fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    return out;
}
