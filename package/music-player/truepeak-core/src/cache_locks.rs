//! Time and Opus lock records that recover the library secret without the OS keystore (behind `service`).
//!
//! Each folder with at least `MIN_FILES` tracks gets `L_SUB` locks (the unit root gets `L_ROOT`).
//! Lock `j` picks the `K` lowest-ranked files by size,
//! hashes their member digests into a 16-byte locator and 32-byte XOR mask,
//! and stores `locator | mask XOR secret`.
//! Opening tries the `K + EXTRA` lowest-ranked files across every `K`-subset (45 subsets),
//! tolerating up to `EXTRA` added or edited files among the lock's candidates.

/// Import hashing helpers and the lock domain constant.
use crate::cache_derive::{
    DOMAIN_LOCK,
    Key,
    SHIFT_STEP_NS,
    h,
    is_whole_second,
};

/// Import XXH3-64 and XXH3-128 for fast lock member ranking and digests.
use twox_hash::{
    XxHash3_64,
    XxHash3_128,
};

/// Number of member files bound into each lock.
pub const K: usize = 8;
/// Extra candidate files inspected at unlock time to tolerate changes.
pub const EXTRA: usize = 2;
/// Lock count generated for a unit root folder.
pub const L_ROOT: usize = 128;
/// Lock count generated for each eligible subfolder.
pub const L_SUB: usize = 16;
/// Minimum subtree file count before a subfolder receives locks.
pub const MIN_FILES: usize = 8;
/// Serialized lock record byte width (16-byte locator + 32-byte masked key).
pub const REC_LEN: usize = 48;
/// Salt XOR mask distinguishing Opus locks from time locks.
pub const OPUS_SALT: u64 = 0x6f70_7573;

/// One file as a lock sees it.
#[derive(Clone, Copy, Debug)]
pub struct Member {
    /// File byte length (drives ranking so opening reads no audio bytes).
    pub size: u64,
    /// 128-bit digest from [`member_digest`] or [`opus_digest`].
    pub digest: u128,
}

/// Compute a time-lock member digest for one file.
/// Whole-second `mtime` values fold modulo 15 minutes and include `btime` (floored to 10 ms and
/// likewise folded modulo 15 minutes) when the filesystem provides one.
pub fn member_digest(
    size: u64,
    mtime_ns: i128,
    btime_ns: Option<i128>,
) -> u128 {
    if is_whole_second(mtime_ns) {
        let folded_mtime = mtime_ns.rem_euclid(SHIFT_STEP_NS);
        let folded_btime = btime_ns.map(|value| return value.rem_euclid(SHIFT_STEP_NS));
        return time_digest(size, folded_mtime, folded_btime);
    }
    return time_digest(size, mtime_ns, None);
}

/// Compute the raw time-lock digest with `btime` already chosen by [`member_digest`].
pub fn time_digest(
    size: u64,
    mtime_ns: i128,
    btime_ns: Option<i128>,
) -> u128 {
    let mut material: Vec<u8> = size.to_le_bytes().to_vec();
    material.extend_from_slice(&mtime_ns.to_le_bytes());
    if let Some(btime) = btime_ns {
        let floored = btime - btime.rem_euclid(10_000_000);
        material.extend_from_slice(&floored.to_le_bytes());
        material.extend_from_slice(b"created");
    }
    return XxHash3_128::oneshot(&material);
}

/// Compute an Opus-lock member digest from the Opus content ID and byte size.
pub fn opus_digest(
    content: u128,
    size: u64,
) -> u128 {
    let mut material: Vec<u8> = content.to_le_bytes().to_vec();
    material.extend_from_slice(&size.to_le_bytes());
    material.extend_from_slice(b"opus-lock");
    return XxHash3_128::oneshot(&material);
}

/// SplitMix64 finalizer used to derive per-lock rankings from one XXH3-64 size hash.
fn mix64(value: u64) -> u64 {
    let step1 = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let step2 = (step1 ^ (step1 >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    return step2 ^ (step2 >> 31);
}

/// Select the `take` lowest-ranked member digests for lock index `lock_index`.
/// Equal-size ties break by member digest so build and open pick the same order.
fn ranked(
    members: &[Member],
    salt: u64,
    lock_index: usize,
    take: usize,
) -> Vec<u128> {
    let mix_seed = (lock_index as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut pairs: Vec<(u64, u128)> = members
        .iter()
        .map(|member| {
            let size_hash = XxHash3_64::oneshot_with_seed(salt, &member.size.to_le_bytes());
            return (mix64(size_hash ^ mix_seed), member.digest);
        })
        .collect();
    let clamped_take = take.min(pairs.len());
    if clamped_take < pairs.len() {
        pairs.select_nth_unstable(clamped_take - 1);
        pairs.truncate(clamped_take);
    }
    pairs.sort_unstable();
    return pairs.into_iter().map(|pair| return pair.1).collect();
}

/// Derive the 16-byte locator and 32-byte key mask for a sorted set of `K` digests.
fn locator_and_mask(
    salt: u64,
    lock_index: usize,
    digests: &mut [u128],
) -> ([u8; 16], [u8; 32]) {
    digests.sort_unstable();
    let mut material: Vec<u8> = Vec::with_capacity(digests.len() * 16);
    for digest in digests.iter() {
        material.extend_from_slice(&digest.to_le_bytes());
    }
    let derived = h(&[
        DOMAIN_LOCK,
        &salt.to_le_bytes(),
        &(lock_index as u64).to_le_bytes(),
        &material,
    ]);
    let mut locator: [u8; 16] = [0_u8; 16];
    let mut mask: [u8; 32] = [0_u8; 32];
    locator.copy_from_slice(&derived[..16]);
    mask.copy_from_slice(&derived[16..48]);
    return (locator, mask);
}

/// Return how many locks a folder with `files_in_subtree` tracks receives.
pub fn lock_count(
    files_in_subtree: usize,
    is_root: bool,
) -> usize {
    if files_in_subtree < K {
        return 0;
    }
    if is_root {
        return L_ROOT;
    }
    if files_in_subtree >= MIN_FILES {
        return L_SUB;
    }
    return 0;
}

/// Build `count` lock records hiding `lib` behind `members`.
pub fn build(
    members: &[Member],
    salt: u64,
    lib: &Key,
    count: usize,
) -> Vec<[u8; REC_LEN]> {
    let mut records: Vec<[u8; REC_LEN]> = Vec::with_capacity(count);
    for lock_index in 0..count {
        let mut chosen = ranked(members, salt, lock_index, K);
        let (locator, mask) = locator_and_mask(salt, lock_index, &mut chosen);
        let mut record: [u8; REC_LEN] = [0_u8; REC_LEN];
        record[..16].copy_from_slice(&locator);
        for byte_index in 0..32 {
            record[16 + byte_index] = mask[byte_index] ^ lib[byte_index];
        }
        records.push(record);
    }
    return records;
}

/// Attempt to recover the library secret from `members` by querying stored records via `find`.
/// Returns every matching candidate key so the caller can verify it against `check`.
pub fn open(
    members: &[Member],
    salt: u64,
    count: usize,
    find: &mut dyn FnMut(&[u8; 16]) -> Vec<Vec<u8>>,
    accept: &dyn Fn(&Key) -> bool,
) -> Option<Key> {
    if members.len() < K {
        return None;
    }
    for lock_index in 0..count {
        let candidates = ranked(members, salt, lock_index, K + EXTRA);
        let take = candidates.len();
        let mut indices: Vec<usize> = (0..K).collect();
        loop {
            let mut chosen: Vec<u128> = indices.iter().map(|idx| return candidates[*idx]).collect();
            let (locator, mask) = locator_and_mask(salt, lock_index, &mut chosen);
            for raw in find(&locator) {
                if raw.len() == REC_LEN && raw[..16] == locator {
                    let mut secret: Key = [0_u8; 32];
                    for byte_index in 0..32 {
                        secret[byte_index] = mask[byte_index] ^ raw[16 + byte_index];
                    }
                    if accept(&secret) {
                        return Some(secret);
                    }
                }
            }
            // Advance to the next K-subset of `take` candidates in lexicographic order.
            let mut cursor = K;
            let mut moved = false;
            while cursor > 0 {
                cursor -= 1;
                if indices[cursor] < cursor + take - K {
                    indices[cursor] += 1;
                    for next in cursor + 1..K {
                        indices[next] = indices[next - 1] + 1;
                    }
                    moved = true;
                    break;
                }
            }
            if !moved {
                break;
            }
        }
    }
    return None;
}
