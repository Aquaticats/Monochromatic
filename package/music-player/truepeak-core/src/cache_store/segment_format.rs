//! Segment file naming,
//! chunk crypto,
//! and manifest parsing (behind `service`).

/// Import segment key derivation and hex formatting.
use crate::cache_derive::{
    Key,
    hex,
    seg_key,
};
/// Import AES-256-GCM types and in-place AEAD traits from `aes-gcm` 0.11.
use aes_gcm::{
    Aes256Gcm,
    KeyInit,
    Nonce,
    Tag,
    aead::{
        AeadInOut,
        inout::InOutBuf,
    },
};

/// Import the standard I/O result type.
use std::io;
/// Import path types for segment file names.
use std::path::{
    Path,
    PathBuf,
};
/// Import XXH3-64 for manifest integrity checks.
use twox_hash::XxHash3_64;

/// Import the manifest header and chunk width from the store root.
use super::{
    Broken,
    CHUNK,
    MANIFEST_HEAD,
};

/// Read the 8-byte big-endian record ID prefix.
pub(super) fn rec_id(record: &[u8]) -> u64 {
    return u64::from_be_bytes([
        record[0], record[1], record[2], record[3], record[4], record[5], record[6], record[7],
    ]);
}

/// Number of records stored per full chunk for record width `rec_len`.
pub(super) fn records_per_chunk(rec_len: usize) -> usize {
    return CHUNK / rec_len;
}

/// Plaintext byte length of chunk `chunk_index` in an array holding `total_records`.
pub(super) fn chunk_plain_len(
    total_records: u64,
    rec_len: usize,
    chunk_index: u64,
) -> usize {
    let per_chunk = records_per_chunk(rec_len) as u64;
    let remaining = total_records.saturating_sub(chunk_index * per_chunk);
    return (remaining.min(per_chunk) as usize) * rec_len;
}

/// Build the 12-byte GCM nonce unique within a segment's own derived key.
pub(super) fn chunk_nonce(
    family: u8,
    array: usize,
    level: usize,
    chunk_index: u64,
) -> [u8; 12] {
    let mut nonce_bytes: [u8; 12] = [0_u8; 12];
    nonce_bytes[0] = family;
    nonce_bytes[1] = array as u8;
    nonce_bytes[2] = level as u8;
    nonce_bytes[4..8].copy_from_slice(&(chunk_index as u32).to_le_bytes());
    return nonce_bytes;
}

/// Build the AES-256-GCM cipher for one segment from the store family key and segment ID.
pub(super) fn build_seg_cipher(
    family_key: &Key,
    seg_id: u128,
) -> Aes256Gcm {
    let derived_key = seg_key(family_key, seg_id);
    return Aes256Gcm::new(&derived_key.into());
}

/// Build the on-disk filename for one segment level.
pub(super) fn seg_file(
    dir: &Path,
    seg_id: u128,
    array: usize,
    level: usize,
) -> PathBuf {
    let id_hex = hex(&seg_id.to_be_bytes());
    return dir.join(format!("s{id_hex}-a{array}-l{level}"));
}

/// Generate a fresh 128-bit random segment ID.
pub(super) fn new_seg_id() -> io::Result<u128> {
    let mut raw: [u8; 16] = [0_u8; 16];
    getrandom::fill(&mut raw).map_err(|error| {
        return io::Error::other(format!("getrandom failed: {error}"));
    })?;
    return Ok(u128::from_be_bytes(raw));
}

/// Record an `InvalidData` error as a broken segment;
/// pass other I/O errors straight through.
pub(super) fn wrap_broken(
    error: io::Error,
    seg_index: usize,
) -> Result<io::Result<()>, Broken> {
    if error.kind() == io::ErrorKind::InvalidData {
        return Err(Broken(seg_index));
    }
    return Ok(Err(error));
}

/// Decrypt a chunk buffer `[ciphertext | 16-byte tag]` in place and truncate to plaintext length.
pub(super) fn decrypt_chunk_in_place(
    cipher: &Aes256Gcm,
    nonce_bytes: [u8; 12],
    buf: &mut Vec<u8>,
    plain_len: usize,
) -> io::Result<()> {
    if buf.len() != plain_len + 16 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "chunk length mismatch",
        ));
    }
    let (body, tag_bytes) = buf.split_at_mut(plain_len);
    let mut tag_array: [u8; 16] = [0_u8; 16];
    tag_array.copy_from_slice(tag_bytes);
    let nonce = Nonce::from(nonce_bytes);
    let tag = Tag::from(tag_array);
    cipher
        .decrypt_inout_detached(&nonce, b"", InOutBuf::from(body), &tag)
        .map_err(|_| {
            return io::Error::new(io::ErrorKind::InvalidData, "chunk failed GCM check");
        })?;
    buf.truncate(plain_len);
    return Ok(());
}

/// Parse one manifest file if its XXH3-64 trailing checksum matches.
pub(super) fn parse_manifest(text: &str) -> Option<(u64, Vec<(u128, Vec<Vec<u64>>)>)> {
    let trimmed = text.trim_end_matches('\n');
    let body_end = trimmed.rfind('\n')? + 1;
    let (body, last_line) = text.split_at(body_end);
    let check_hex = last_line.trim().strip_prefix("check ")?;
    let expected = u64::from_str_radix(check_hex, 16).ok()?;
    if XxHash3_64::oneshot(body.as_bytes()) != expected {
        return None;
    }
    let mut lines = body.lines();
    let seq_text = lines.next()?.strip_prefix(MANIFEST_HEAD)?.trim();
    let seq: u64 = seq_text.parse().ok()?;
    let mut listed: Vec<(u128, Vec<Vec<u64>>)> = Vec::new();
    for line in lines {
        let mut parts = line.split(' ');
        let id = u128::from_str_radix(parts.next()?, 16).ok()?;
        let mut levels: Vec<Vec<u64>> = Vec::new();
        for arr_text in parts {
            let mut arr_counts: Vec<u64> = Vec::new();
            for count_text in arr_text.split(',') {
                let count: u64 = count_text.parse().ok()?;
                arr_counts.push(count);
            }
            levels.push(arr_counts);
        }
        listed.push((id, levels));
    }
    return Some((seq, listed));
}
