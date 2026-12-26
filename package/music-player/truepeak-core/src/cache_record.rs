//! Record encoding,
//! clustering,
//! and version selection for the encrypted peak cache (behind `service`).
//!
//! Layout per record:
//! `ID (8 bytes, big-endian) | version (2 bytes, u16 LE) | (value | 4 zero check bytes) XOR keystream`
//!
//! Using a `u16` version prevents early saturation at 255 rewrites (and the resulting keystream
//! reuse or infinite stat rewrite loop) while adding only 1 byte per record.

/// Import hashing helpers and cluster domain constants from `cache_derive`.
/// What:
///     `h`,
/// `Key`,
/// and the five record/cluster domain constants drive ID and keystream derivation.
/// Why:
///     Keeps all cryptographic derivation centralized in `cache_derive.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { h, Key, DOMAIN_FOLDER, DOMAIN_MEASURE, DOMAIN_NAME, DOMAIN_PAGE, DOMAIN_STAT } from "./cache_derive";
/// ```
use crate::cache_derive::{
    DOMAIN_FOLDER,
    DOMAIN_MEASURE,
    DOMAIN_NAME,
    DOMAIN_PAGE,
    DOMAIN_STAT,
    Key,
    h,
};

/// Import the crate's canonical decision types.
/// What:
///     `Decision` and `DecisionKind` represent the true-peak measurement and how it was obtained.
/// Why:
///     Reusing these directly avoids duplicating a parallel `DecisionValue` struct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Decision, DecisionKind } from "./decision";
/// ```
use crate::decision::{
    Decision,
    DecisionKind,
};

/// Import `HashMap` for grouping page rows by folder when computing cluster keys.
/// What:
///     `std::collections::HashMap` maps each folder label to the smallest `stat_id` among its files.
/// Why:
///     Building folder minimums in one linear pass keeps cluster computation O(n).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map<F, bigint>
/// ```
use std::collections::HashMap;

/// Import `Hash` for generic folder labels in `cluster_keys`.
/// What:
///     `std::hash::Hash` lets callers pass folder paths or integer IDs as cluster keys.
/// Why:
///     Matches the single linear-time `HashMap` grouping without forcing allocations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS Maps hash keys natively.
/// ```
use std::hash::Hash;

/// Number of encrypted zero check bytes that reject wrong keys on ID collisions.
pub const CHECK_LEN: usize = 4;

/// Header byte width:
/// 8-byte big-endian ID plus 2-byte little-endian `u16` version.
pub const HEADER_LEN: usize = 8 + 2;

/// Serialized width of a `Decision` value (1 kind byte + f32 gain + f32 peak + f64 duration).
pub const DECISION_LEN: usize = 17;

/// Serialized kind code for `DecisionKind::ShortFullScan`.
pub const KIND_SHORT_FULL_SCAN: u8 = 0;
/// Serialized kind code for `DecisionKind::ProbeEstimate` (the only kind a newer exact scan replaces).
pub const KIND_PROBE_ESTIMATE: u8 = 1;
/// Serialized kind code for `DecisionKind::FullScanExact`.
pub const KIND_FULL_SCAN_EXACT: u8 = 2;
/// Serialized kind code for an explicitly invalidated ("forgotten") track measurement.
pub const KIND_FORGOTTEN: u8 = 3;

/// Maximum keystream width needed across all record kinds (Stat value 33 + 4 check bytes = 37 <= 56).
const KEYSTREAM_LEN: usize = 56;

/// Sentinel byte sequence stored in a `Stat` record before the file has a measurement.
const EMPTY_DECISION_BYTE: u8 = 0xFF;

/// The three record families stored in the cache.
/// What:
///     `pub enum Kind` selects `Stat`,
/// `Name`,
/// or `Measure` layout and domain tag.
/// Why:
///     One codec handles all three record types cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Kind = "stat" | "name" | "measure";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Size+time record holding content ID and optional measurement (47 bytes).
    Stat,
    /// Size+name record holding content ID for copy/rename matching (30 bytes).
    Name,
    /// Content+identity record holding the measurement (31 bytes).
    Measure,
}

/// Domain tag and payload and record widths per record family.
impl Kind {
    /// Return the domain-separation string for this record kind.
    pub fn domain(self) -> &'static [u8] {
        match self {
            Kind::Stat => return DOMAIN_STAT,
            Kind::Name => return DOMAIN_NAME,
            Kind::Measure => return DOMAIN_MEASURE,
        }
    }

    /// Return the plaintext payload length in bytes (before the 4 check bytes).
    pub fn value_len(self) -> usize {
        match self {
            Kind::Stat => return 16 + DECISION_LEN,
            Kind::Name => return 16,
            Kind::Measure => return DECISION_LEN,
        }
    }

    /// Return the full encoded record length (ID + version + value + check bytes).
    pub fn rec_len(self) -> usize {
        return HEADER_LEN + self.value_len() + CHECK_LEN;
    }
}

/// The derived 64-bit lookup ID and version-0 SHA-512 output.
/// What:
///     `pub struct Derived` avoids hashing twice when encoding or decoding version 0.
/// Why:
///     Version 0 reuses bytes `8..64` of the same SHA-512 output that produced `id`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Derived = { id: bigint; o: Uint8Array };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Derived {
    /// Plain 64-bit lookup ID (big-endian bytes `0..8` of `o`).
    pub id: u64,
    /// Full 64-byte SHA-512 output.
    o: [u8; 64],
}

/// Compute the plain ID and version-0 hash output for one record input.
pub fn derive(
    kind: Kind,
    lib: &Key,
    input: &[u8],
) -> Derived {
    let digest = h(&[kind.domain(), lib, input]);
    let mut id_bytes: [u8; 8] = [0_u8; 8];
    id_bytes.copy_from_slice(&digest[..8]);
    return Derived {
        id: u64::from_be_bytes(id_bytes),
        o: digest,
    };
}

/// Derive the XOR keystream for a specific record `version`.
/// Version 0 reuses `d.o[8..64]`;
/// every higher version hashes the `u16` LE version byte pair
/// so rewritten records never reuse a keystream.
fn keystream(
    kind: Kind,
    lib: &Key,
    input: &[u8],
    derived: &Derived,
    version: u16,
) -> [u8; KEYSTREAM_LEN] {
    let mut out: [u8; KEYSTREAM_LEN] = [0_u8; KEYSTREAM_LEN];
    if version == 0 {
        out.copy_from_slice(&derived.o[8..8 + KEYSTREAM_LEN]);
    } else {
        let ver_bytes = version.to_le_bytes();
        let digest = h(&[kind.domain(), lib, input, &ver_bytes]);
        out.copy_from_slice(&digest[..KEYSTREAM_LEN]);
    }
    return out;
}

/// Combine a 40-bit cluster prefix (page 24 | folder 16) with the top 24 bits of a `Stat` ID.
pub fn stat_id(
    cluster: u64,
    derived: &Derived,
) -> u64 {
    return (cluster << 24) | (derived.id >> 40);
}

/// Compute 40-bit cluster keys for all rows of one page in walk order.
/// What:
///     `pub fn cluster_keys<F: Eq + Hash>(lib: &Key, stat_ids: &[u64], folders: &[F]) -> Vec<u64>`.
/// Why:
///     Places a page's `Stat` records side by side (and each folder's rows side by side inside it)
///     so a single bounded read loads the whole page without storing any folder names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function clusterKeys<F>(lib: Uint8Array, statIds: bigint[], folders: F[]): bigint[] { ... }
/// ```
pub fn cluster_keys<F: Eq + Hash>(
    lib: &Key,
    stat_ids: &[u64],
    folders: &[F],
) -> Vec<u64> {
    let mut mins: HashMap<&F, u64> = HashMap::new();
    for (index, folder) in folders.iter().enumerate() {
        let entry = mins.entry(folder).or_insert(u64::MAX);
        *entry = (*entry).min(stat_ids[index]);
    }
    let Some(first_folder) = folders.first() else {
        return Vec::new();
    };
    let page_digest = h(&[DOMAIN_PAGE, lib, &mins[first_folder].to_le_bytes()]);
    let page_key = (u64::from(page_digest[0]) << 16)
        | (u64::from(page_digest[1]) << 8)
        | u64::from(page_digest[2]);
    let mut out: Vec<u64> = Vec::with_capacity(folders.len());
    for folder in folders {
        let folder_digest = h(&[DOMAIN_FOLDER, lib, &mins[folder].to_le_bytes()]);
        let folder_key = (u64::from(folder_digest[0]) << 8) | u64::from(folder_digest[1]);
        out.push((page_key << 16) | folder_key);
    }
    return out;
}

/// Encode a record under its plain derived ID.
pub fn encode(
    kind: Kind,
    lib: &Key,
    input: &[u8],
    value: &[u8],
    version: u16,
) -> Vec<u8> {
    let derived = derive(kind, lib, input);
    return encode_at(kind, lib, input, value, version, derived.id);
}

/// Encode a record under an explicit ID (used by clustered `Stat` records).
pub fn encode_at(
    kind: Kind,
    lib: &Key,
    input: &[u8],
    value: &[u8],
    version: u16,
    id: u64,
) -> Vec<u8> {
    assert_eq!(value.len(), kind.value_len());
    let derived = derive(kind, lib, input);
    let ks = keystream(kind, lib, input, &derived, version);
    let mut record: Vec<u8> = Vec::with_capacity(kind.rec_len());
    record.extend_from_slice(&id.to_be_bytes());
    record.extend_from_slice(&version.to_le_bytes());
    for (index, ks_byte) in ks.iter().enumerate().take(value.len() + CHECK_LEN) {
        let plain = value.get(index).copied().unwrap_or(0_u8);
        record.push(plain ^ ks_byte);
    }
    return record;
}

/// Select the newest record matching `input` under its plain ID whose 4 check bytes decrypt to zero.
pub fn pick(
    kind: Kind,
    lib: &Key,
    input: &[u8],
    records: &[Vec<u8>],
) -> Option<(u16, Vec<u8>)> {
    let derived = derive(kind, lib, input);
    return pick_at(kind, lib, input, records, derived.id);
}

/// Select the newest record matching `input` under an explicit ID whose 4 check bytes decrypt to zero.
pub fn pick_at(
    kind: Kind,
    lib: &Key,
    input: &[u8],
    records: &[Vec<u8>],
    id: u64,
) -> Option<(u16, Vec<u8>)> {
    let derived = derive(kind, lib, input);
    let id_bytes = id.to_be_bytes();
    let value_len = kind.value_len();
    let expected_len = kind.rec_len();
    let mut best: Option<(u16, Vec<u8>)> = None;
    for raw in records {
        if raw.len() != expected_len || raw[..8] != id_bytes {
            continue;
        }
        let version = u16::from_le_bytes([raw[8], raw[9]]);
        let ks = keystream(kind, lib, input, &derived, version);
        let mut check_failed = false;
        for index in 0..CHECK_LEN {
            if (raw[HEADER_LEN + value_len + index] ^ ks[value_len + index]) != 0 {
                check_failed = true;
                break;
            }
        }
        if check_failed {
            continue;
        }
        let is_newer = match best.as_ref() {
            Some((best_ver, _)) => version > *best_ver,
            None => true,
        };
        if is_newer {
            let mut decoded: Vec<u8> = Vec::with_capacity(value_len);
            for index in 0..value_len {
                decoded.push(raw[HEADER_LEN + index] ^ ks[index]);
            }
            best = Some((version, decoded));
        }
    }
    return best;
}

/// Stored measurement state inside a `Measure` or `Stat` record.
/// Distinguishes a real `Decision` from an explicit `Forgotten` tombstone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StoredDecision {
    /// A valid cached true-peak decision.
    Present(
        /// Measured decision payload stored by this record.
        Decision,
    ),
    /// An explicit invalidation marker written by `remove`.
    Forgotten,
}

/// State queries and wire conversion for stored decisions.
impl StoredDecision {
    /// Return whether this entry is final (nothing can replace it except an explicit invalidation).
    pub fn is_final(self) -> bool {
        match self {
            StoredDecision::Present(decision) => {
                return decision.kind != DecisionKind::ProbeEstimate;
            }
            StoredDecision::Forgotten => return true,
        }
    }

    /// Extract the playable `Decision`,
    /// returning `None` for `Forgotten`.
    pub fn decision(self) -> Option<Decision> {
        match self {
            StoredDecision::Present(decision) => return Some(decision),
            StoredDecision::Forgotten => return None,
        }
    }

    /// Encode into the fixed 17-byte wire format.
    pub fn to_bytes(self) -> [u8; DECISION_LEN] {
        match self {
            StoredDecision::Forgotten => {
                let mut buf: [u8; DECISION_LEN] = [0_u8; DECISION_LEN];
                buf[0] = KIND_FORGOTTEN;
                return buf;
            }
            StoredDecision::Present(decision) => {
                let mut buf: [u8; DECISION_LEN] = [0_u8; DECISION_LEN];
                buf[0] = match decision.kind {
                    DecisionKind::ShortFullScan => KIND_SHORT_FULL_SCAN,
                    DecisionKind::ProbeEstimate => KIND_PROBE_ESTIMATE,
                    DecisionKind::FullScanExact => KIND_FULL_SCAN_EXACT,
                };
                buf[1..5].copy_from_slice(&decision.gain.to_le_bytes());
                buf[5..9].copy_from_slice(&decision.measured_peak.to_le_bytes());
                buf[9..17].copy_from_slice(&decision.duration_secs.to_le_bytes());
                return buf;
            }
        }
    }

    /// Decode from the fixed 17-byte wire format;
    /// returns `None` on unknown kind byte.
    pub fn from_bytes(bytes: &[u8]) -> Option<StoredDecision> {
        if bytes.len() != DECISION_LEN {
            return None;
        }
        if bytes[0] == KIND_FORGOTTEN {
            return Some(StoredDecision::Forgotten);
        }
        let kind = match bytes[0] {
            KIND_SHORT_FULL_SCAN => DecisionKind::ShortFullScan,
            KIND_PROBE_ESTIMATE => DecisionKind::ProbeEstimate,
            KIND_FULL_SCAN_EXACT => DecisionKind::FullScanExact,
            _ => return None,
        };
        let gain = f32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
        let measured_peak = f32::from_le_bytes([bytes[5], bytes[6], bytes[7], bytes[8]]);
        let duration_secs = f64::from_le_bytes([
            bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15], bytes[16],
        ]);
        return Some(StoredDecision::Present(Decision {
            gain,
            kind,
            measured_peak,
            duration_secs,
        }));
    }
}

/// Encode a `Stat` record payload:
/// 16-byte content ID plus 17-byte decision (or 17 `0xFF` bytes).
pub fn stat_value(
    content: u128,
    measured: Option<StoredDecision>,
) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(16 + DECISION_LEN);
    out.extend_from_slice(&content.to_le_bytes());
    match measured {
        Some(stored) => out.extend_from_slice(&stored.to_bytes()),
        None => out.extend_from_slice(&[EMPTY_DECISION_BYTE; DECISION_LEN]),
    }
    return out;
}

/// Decode a `Stat` record payload into `(content_id, optional stored decision)`.
pub fn read_stat(value: &[u8]) -> (u128, Option<StoredDecision>) {
    let mut content_bytes: [u8; 16] = [0_u8; 16];
    content_bytes.copy_from_slice(&value[..16]);
    let content = u128::from_le_bytes(content_bytes);
    if value[16] == EMPTY_DECISION_BYTE {
        return (content, None);
    }
    return (
        content,
        StoredDecision::from_bytes(&value[16..16 + DECISION_LEN]),
    );
}

/// Encode a `Name` record payload (16-byte little-endian content ID).
pub fn content_value(content: u128) -> [u8; 16] {
    return content.to_le_bytes();
}

/// Decode a `Name` record payload into a `u128` content ID.
pub fn read_content(value: &[u8]) -> u128 {
    let mut content_bytes: [u8; 16] = [0_u8; 16];
    content_bytes.copy_from_slice(&value[..16]);
    return u128::from_le_bytes(content_bytes);
}
