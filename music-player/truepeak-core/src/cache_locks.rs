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
/// The number of Opus lock indices one unlock attempt tries per folder.
/// What:
///     `OPUS_TRY_LOCKS` caps how far opening walks a folder's Opus locks,
///     so one unlock attempt reads at most `OPUS_TRY_LOCKS * (K + EXTRA)` file contents per folder.
/// Why:
///     A fallback over thousands of Opus files must open a small sample,
///     never every file of a folder it could not open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPUS_TRY_LOCKS = 4;
/// ```
pub const OPUS_TRY_LOCKS: usize = 4;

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

/// What:
///     `candidate_indices(sizes, salt, lock_index, take)` selects the positions of the `take`
///     lowest-ranked files by size alone for lock index `lock_index`.
/// Why:
///     Opening an Opus lock can then read only each lock's `K + EXTRA` candidates
///     instead of every Opus file in the folder.
/// Gotcha:
///     Equal-size ties break by position here,
///     while `build` breaks them by member digest,
///     because the digest is unknown before a file is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidateIndices(sizes: bigint[], salt: bigint, lockIndex: number, take: number): number[] {
///   const seed = (BigInt(lockIndex) + 1n) * 0x9E3779B97F4A7C15n;
///   const pairs = sizes.map((size, index) => [mix64(xxh3_64(le64(size), salt) ^ seed), index]);
///   pairs.sort(compare); return pairs.slice(0, take).map(([, index]) => index);
/// }
/// ```
pub fn candidate_indices(
    sizes: &[u64],
    salt: u64,
    lock_index: usize,
    take: usize,
) -> Vec<usize> {
    // What:     Derive the per-lock seed mixed into each size hash.
    // Why:      Build and open must rank the same sizes the same way for one lock index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mixSeed = (BigInt(lockIndex) + 1n) * 0x9E3779B97F4A7C15n;
    // ```
    let mix_seed = (lock_index as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    // What:     Hash each size and pair it with its position in `sizes`.
    // Why:      The position maps back to the file whose content ID will be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pairs = sizes.map((size, index) => [mix64(hashSize(salt, size) ^ mixSeed), index]);
    // ```
    let mut pairs: Vec<(u64, usize)> = sizes
        .iter()
        .enumerate()
        .map(|(index, size)| {
            let size_hash = XxHash3_64::oneshot_with_seed(salt, &size.to_le_bytes());
            return (mix64(size_hash ^ mix_seed), index);
        })
        .collect();
    // What:     Clamp the requested candidate count to the number of files present.
    // Why:      A folder with fewer files than `K + EXTRA` returns all of its positions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clampedTake = Math.min(take, pairs.length);
    // ```
    let clamped_take = take.min(pairs.len());
    // What:     Return no positions when no candidate was asked for.
    // Why:      Selecting the nth element of an empty selection would underflow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (clampedTake === 0) return [];
    // ```
    if clamped_take == 0 {
        return Vec::new();
    }
    // What:     Keep only the lowest-ranked pairs when there are more files than candidates.
    // Why:      The caller then reads only those candidates' content IDs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pairs.sort(compare); pairs.length = clampedTake; pairs.sort(compare);
    // ```
    if clamped_take < pairs.len() {
        pairs.select_nth_unstable(clamped_take - 1);
        pairs.truncate(clamped_take);
    }
    pairs.sort_unstable();
    // What:     Return the selected positions in rank order.
    // Why:      `open_candidates` enumerates subsets of them and accepts any order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pairs.map(([, index]) => index);
    // ```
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

/// Attempt to recover the library secret from already-chosen candidate digests for one lock index.
/// What:
///     `open_candidates` tries every `K`-subset of `candidates` against the stored records for `lock_index`
///     and returns the first secret `accept` accepts.
/// Why:
///     A caller that selected candidates by size alone has read only those files'
///     content IDs and checks exactly this lock against them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openCandidates(candidates: bigint[], salt: bigint, lockIndex: number,
///   find: (locator: Uint8Array) => Uint8Array[], accept: (key: Key) => boolean): Key | null {
///   for (const subset of combinations(candidates, K)) {
///     const { locator, mask } = locatorAndMask(salt, lockIndex, subset);
///     for (const raw of find(locator)) { /* unmask and accept */ }
///   }
///   return null;
/// }
/// ```
pub fn open_candidates(
    candidates: &[u128],
    salt: u64,
    lock_index: usize,
    find: &mut dyn FnMut(&[u8; 16]) -> Vec<Vec<u8>>,
    accept: &dyn Fn(&Key) -> bool,
) -> Option<Key> {
    // What:     Stop when fewer than `K` member digests remain.
    // Why:      A lock needs at least `K` files to reconstruct its locator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (candidates.length < K) return null;
    // ```
    if candidates.len() < K {
        return None;
    }
    // What:     Hold the number of digests available to subset selection.
    // Why:      The lexicographic subset advance bound depends on this length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const take = candidates.length;
    // ```
    let take = candidates.len();
    // What:     Start from the first `K` candidate positions.
    // Why:      Subset enumeration begins with the lexicographically first `K` positions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const indices = [0, 1, ..., K - 1];
    // ```
    let mut indices: Vec<usize> = (0..K).collect();
    loop {
        // What:     Collect the chosen digests and derive this subset's locator and mask.
        // Why:      The stored record sits under that locator and is masked with that mask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chosen = indices.map(index => candidates[index]);
        // const { locator, mask } = locatorAndMask(salt, lockIndex, chosen);
        // ```
        let mut chosen: Vec<u128> = indices.iter().map(|idx| return candidates[*idx]).collect();
        let (locator, mask) = locator_and_mask(salt, lock_index, &mut chosen);
        // What:     Ask the store for records under this locator and test each masked key.
        // Why:      `accept` verifies the recovered key against the store's check value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const raw of find(locator)) { const secret = unmask(mask, raw); if (accept(secret)) return secret; }
        // ```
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
    return None;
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
    // What:     Visit every stored lock index in order.
    // Why:      The first lock whose candidate subset is unchanged recovers the secret.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let lockIndex = 0; lockIndex < count; lockIndex++) { ... }
    // ```
    for lock_index in 0..count {
        let candidates = ranked(members, salt, lock_index, K + EXTRA);
        // What:     Check this lock's candidate subsets and stop when one recovers the secret.
        // Why:      Each lock index has its own locator derivation and stored record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const secret = openCandidates(candidates, salt, lockIndex, find, accept); if (secret) return secret;
        // ```
        if let Some(secret) = open_candidates(&candidates, salt, lock_index, &mut *find, accept) {
            return Some(secret);
        }
    }
    return None;
}
