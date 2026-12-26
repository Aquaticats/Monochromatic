//! Comprehensive tests for the encrypted peak cache modules and all five fixed reference bugs.

use crate::cache_budget;
use crate::cache_content::{
    self,
    Format,
    ReadAt,
};
use crate::cache_derive::{
    self,
    Key,
};
use crate::cache_flow::{
    Cache,
    Listed,
    Opened,
    Track,
};
use crate::cache_library::{
    Answer,
    Library,
    Unlocked,
};
use crate::cache_record::{
    self,
    Kind,
    StoredDecision,
};
use crate::cache_store::{
    CHUNK,
    Config,
    ENTRY_LEN,
    PreloadOutcome,
    SLOT_OVERHEAD,
    Store,
};
use crate::decision::{
    Decision,
    DecisionKind,
};
use crate::policy::CacheIdentity;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
use twox_hash::XxHash3_128;

const TEST_ID: CacheIdentity = CacheIdentity {
    policy_id: 1,
    meter_id: 2,
    decoder_stack_id: 3,
    schema_version: 2,
};

static SCRATCH_SEQ: AtomicU64 = AtomicU64::new(0);

/// Create a unique disposable directory under the crate's test scratch root.
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(label: &str) -> ScratchDir {
        let seq = SCRATCH_SEQ.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-scratch")
            .join(format!("privacy-cache-{label}-{pid}-{seq}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch dir created");
        return ScratchDir(dir);
    }

    fn path(&self) -> &Path {
        return &self.0;
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// In-memory random-access file for content ID tests.
struct MemFile(Vec<u8>);

impl ReadAt for MemFile {
    fn size(&self) -> u64 {
        return self.0.len() as u64;
    }

    fn read_at(
        &self,
        offset: u64,
        buf: &mut [u8],
    ) -> io::Result<()> {
        let start = offset as usize;
        buf.copy_from_slice(&self.0[start..start + buf.len()]);
        return Ok(());
    }
}

fn ogg_crc(data: &[u8]) -> u32 {
    let mut crc: u32 = 0;
    for byte in data {
        crc ^= u32::from(*byte) << 24;
        for _ in 0..8 {
            if (crc & 0x8000_0000) != 0 {
                crc = (crc << 1) ^ 0x04c1_1db7;
            } else {
                crc <<= 1;
            }
        }
    }
    return crc;
}

fn ogg_page(
    header_type: u8,
    granule: i64,
    serial: u32,
    seq: u32,
    payload: &[u8],
) -> Vec<u8> {
    let mut segs: Vec<u8> = Vec::new();
    let mut left = payload.len();
    loop {
        let piece = left.min(255);
        segs.push(piece as u8);
        left -= piece;
        if piece < 255 {
            break;
        }
    }
    let mut page: Vec<u8> = b"OggS".to_vec();
    page.push(0);
    page.push(header_type);
    page.extend_from_slice(&granule.to_le_bytes());
    page.extend_from_slice(&serial.to_le_bytes());
    page.extend_from_slice(&seq.to_le_bytes());
    page.extend_from_slice(&[0; 4]);
    page.push(segs.len() as u8);
    page.extend_from_slice(&segs);
    page.extend_from_slice(payload);
    let crc = ogg_crc(&page);
    page[22..26].copy_from_slice(&crc.to_le_bytes());
    return page;
}

fn opus_head(
    pre_skip: u16,
    gain: i16,
) -> Vec<u8> {
    let mut head: Vec<u8> = b"OpusHead".to_vec();
    head.push(1);
    head.push(2);
    head.extend_from_slice(&pre_skip.to_le_bytes());
    head.extend_from_slice(&48_000_u32.to_le_bytes());
    head.extend_from_slice(&gain.to_le_bytes());
    head.push(0);
    return head;
}

fn flac_head(
    md5: [u8; 16],
    total_samples: u64,
) -> Vec<u8> {
    let mut head: Vec<u8> = b"fLaC".to_vec();
    head.push(0x80);
    head.extend_from_slice(&[0, 0, 34]);
    let mut info: [u8; 34] = [0_u8; 34];
    info[0..2].copy_from_slice(&4096_u16.to_be_bytes());
    info[2..4].copy_from_slice(&4096_u16.to_be_bytes());
    let packed: u64 =
        (44_100_u64 << 44) | (1_u64 << 41) | (15_u64 << 36) | (total_samples & 0xF_FFFF_FFFF);
    info[10..18].copy_from_slice(&packed.to_be_bytes());
    info[18..34].copy_from_slice(&md5);
    head.extend_from_slice(&info);
    head.resize(4096, 0);
    return head;
}

fn decision_sample(
    kind: DecisionKind,
    gain: f32,
) -> Decision {
    return Decision {
        gain,
        kind,
        measured_peak: 0.9,
        duration_secs: 210.5,
    };
}

fn synthetic_library(
    seed: u32,
    time_shift: i128,
    flac_only: bool,
) -> (Vec<Listed>, Vec<MemFile>) {
    let mut view: Vec<Listed> = Vec::new();
    let mut files: Vec<MemFile> = Vec::new();
    for album in 0..4_u32 {
        if flac_only && album < 2 {
            continue;
        }
        for track in 0..10_u32 {
            let is_opus = album < 2;
            let bytes = if is_opus {
                let serial = 1000 + seed * 10_000 + album * 100 + track;
                let mut f = ogg_page(2, 0, serial, 0, &opus_head(312, 0));
                f.extend(ogg_page(0, 0, serial, 1, b"OpusTags"));
                for p in 0..20_u32 {
                    let payload_len = 1500 + track as usize + seed as usize;
                    let fill = (seed * 7 + album * 31 + track * 7 + p) as u8;
                    f.extend(ogg_page(
                        0,
                        960 * (i64::from(p) + 1),
                        serial,
                        2 + p,
                        &vec![fill; payload_len],
                    ));
                }
                f.extend(ogg_page(
                    4,
                    960 * 21,
                    serial,
                    22,
                    &[album as u8, track as u8, seed as u8],
                ));
                f
            } else {
                let mut md5: [u8; 16] = [0_u8; 16];
                md5[0] = album as u8;
                md5[1] = track as u8;
                md5[2] = 1 + seed as u8;
                let mut f = flac_head(md5, 9_000_000 + u64::from(track));
                let body_len = 50_000 + 977 * track as usize + 13 * seed as usize;
                f.extend(vec![(album + track + seed) as u8; body_len]);
                f
            };
            let ext = if is_opus { "opus" } else { "flac" };
            let mtime = 1_650_000_000_123_456_789_i128
                + (i128::from(seed) * 100_000 + i128::from(album) * 1000 + i128::from(track))
                    * 4_000_000_321_i128
                + time_shift;
            view.push(Listed {
                folder: vec![format!("Album {album}")],
                name: format!("{track:02} Track {seed}.{ext}"),
                size: bytes.len() as u64,
                mtime_ns: mtime,
                btime_ns: None,
            });
            files.push(MemFile(bytes));
        }
    }
    return (view, files);
}

/// List the sorted `gen-<hex>` directory names under one cache root.
/// What:
///     `generation_names` reads `root` and keeps its sorted generation folder names.
/// Why:
///     Tests compare which generations survive without depending on directory order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generationNames(root: string): string[] {
///   return readdirSync(root).filter((n) => n.startsWith("gen-")).sort();
/// }
/// ```
fn generation_names(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root)
        .expect("cache root readable")
        .flatten()
        .map(|entry| return entry.file_name().to_string_lossy().to_string())
        .filter(|name| return name.starts_with("gen-"))
        .collect();
    names.sort();
    return names;
}

/// Open one folder in an open library,
/// measure new rows,
/// save and relock it.
/// What:
///     `open_in_library` unlocks with `answer`,
/// looks up the page,
/// resolves and measures rows without a decision,
/// saves,
/// relocks,
/// and returns the unlock result with the number of rows measured this call.
/// Why:
///     The keystore tests all use the same folder-open flow and differ only in
///     the keystore answer and the expected locked or new outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openInLibrary(lib, view, files, answer): Unlocked {
///   const u = lib.unlock(view, answer, opusContent);
///   if (u.opened === Waiting) return u;
///   /* lookup, resolve, measure, save, relock */
///   return u;
/// }
/// ```
fn open_in_library(
    library: &mut Library,
    view: &[Listed],
    files: &[MemFile],
    answer: Answer,
) -> (Unlocked, u32) {
    let unlocked = library
        .unlock(view, answer, &mut |idx| {
            return cache_content::content_id(&files[idx], Format::from_name(&view[idx].name))
                .ok()
                .map(|pair| return pair.0);
        })
        .expect("unlock");
    if unlocked.opened == Opened::Waiting {
        return (unlocked, 0);
    }
    let (found, clusters) = library.lookup_page(view).expect("lookup");
    let fresh: Vec<bool> = found.iter().map(|item| return item.is_none()).collect();
    let mut contents: Vec<Option<u128>> = vec![None; view.len()];
    let mut measured: u32 = 0;
    for (idx, found_track) in found.into_iter().enumerate() {
        let track = match found_track {
            Some(existing) => existing,
            None => {
                let (cid, _) =
                    cache_content::content_id(&files[idx], Format::from_name(&view[idx].name))
                        .expect("content id");
                library.resolve(view, &clusters, idx, cid).expect("resolve")
            }
        };
        contents[idx] = Some(track.content);
        if track.measured.is_none() {
            library.put_measurement(
                view,
                &clusters,
                idx,
                track.content,
                decision_sample(DecisionKind::FullScanExact, 0.75),
                0,
            );
            measured += 1;
        }
    }
    library.save().expect("save");
    library.relock(view, &fresh, &contents).expect("relock");
    return (unlocked, measured);
}

fn snapshot_tree(
    dir: &Path,
    out: &mut BTreeMap<String, (u64, std::time::SystemTime)>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry_res in entries {
        let entry = entry_res.expect("entry readable");
        let meta = entry.metadata().expect("metadata readable");
        if meta.is_dir() {
            snapshot_tree(&entry.path(), out);
        } else {
            out.insert(
                entry.path().to_string_lossy().to_string(),
                (meta.len(), meta.modified().expect("mtime readable")),
            );
        }
    }
}

fn tree_state(dir: &Path) -> BTreeMap<String, (u64, std::time::SystemTime)> {
    let mut map: BTreeMap<String, (u64, std::time::SystemTime)> = BTreeMap::new();
    snapshot_tree(dir, &mut map);
    return map;
}

#[test]
fn budget_caps_match_spec() {
    assert_eq!(cache_budget::cap_for(2 << 30), 16 << 20);
    assert_eq!(cache_budget::cap_for(16 << 30), cache_budget::CAP_MAX);
    assert_eq!(cache_budget::cap_for(64 << 30), cache_budget::CAP_MAX);
    let split = cache_budget::split(16 << 20);
    assert!(
        split.ids_cache
            + split.measure_cache
            + split.locks_cache
            + split.sort_floor
            + split.unsaved
            + split.gain_table
            <= (16 << 20)
    );
}

#[test]
fn non_opus_ogg_skips_wasted_tail_reads() {
    let mut vorbis = ogg_page(
        2,
        0,
        77,
        0,
        b"\x01vorbis\x00\x00\x00\x00\x02\x44\xac\x00\x00",
    );
    vorbis.extend(vec![0x55_u8; 200_000]);
    let (_, reads) =
        cache_content::content_id(&MemFile(vorbis), Format::Opus).expect("content id succeeds");
    // 1 head read checking OpusHead, then 2 raw reads (head + tail). Zero wasted Opus tail reads.
    assert_eq!(reads, 3);
}

#[test]
fn opus_and_flac_content_ids_survive_tag_edits() {
    let mut flac_a = flac_head([9; 16], 1_000_000);
    flac_a.extend(vec![1_u8; 100_000]);
    let mut flac_b = flac_head([9; 16], 1_000_000);
    flac_b.extend(vec![2_u8; 150_000]);
    let (id_a, reads_a) =
        cache_content::content_id(&MemFile(flac_a), Format::Flac).expect("flac a");
    let (id_b, _) = cache_content::content_id(&MemFile(flac_b), Format::Flac).expect("flac b");
    assert_eq!(reads_a, 1);
    assert_eq!(id_a, id_b);

    let mut opus_a = ogg_page(2, 0, 0x1234, 0, &opus_head(312, 0));
    opus_a.extend(ogg_page(0, 0, 0x1234, 1, b"OpusTags artist=A"));
    opus_a.extend(ogg_page(4, 9600, 0x1234, 2, &[7_u8; 300]));
    let mut opus_b = ogg_page(2, 0, 0x1234, 0, &opus_head(312, 0));
    opus_b.extend(ogg_page(0, 0, 0x1234, 1, &vec![b'x'; 5000]));
    opus_b.extend(ogg_page(4, 9600, 0x1234, 2, &[7_u8; 300]));
    let (cid_a, _) = cache_content::content_id(&MemFile(opus_a), Format::Opus).expect("opus a");
    let (cid_b, _) = cache_content::content_id(&MemFile(opus_b), Format::Opus).expect("opus b");
    assert_eq!(cid_a, cid_b);
}

#[test]
fn record_u16_versions_round_trip_and_handle_forgotten() {
    let key: Key = [3_u8; 32];
    let input = cache_derive::measure_input(42_u128, TEST_ID);
    let est = StoredDecision::Present(decision_sample(DecisionKind::ProbeEstimate, 0.5));
    let exact = StoredDecision::Present(decision_sample(DecisionKind::FullScanExact, 0.7));
    let forgotten = StoredDecision::Forgotten;
    let recs = vec![
        cache_record::encode(Kind::Measure, &key, &input, &est.to_bytes(), 0),
        cache_record::encode(Kind::Measure, &key, &input, &exact.to_bytes(), 300),
        cache_record::encode(Kind::Measure, &key, &input, &forgotten.to_bytes(), 301),
    ];
    let (ver, val) = cache_record::pick(Kind::Measure, &key, &input, &recs).expect("picked newest");
    assert_eq!(ver, 301);
    let decoded = StoredDecision::from_bytes(&val).expect("decoded");
    assert_eq!(decoded, StoredDecision::Forgotten);
    assert!(decoded.is_final());
    assert_eq!(decoded.decision(), None);
}

#[test]
fn store_saves_merges_spills_and_handles_equal_ids() {
    let scratch = ScratchDir::new("store");
    let cfg = Config {
        family: 2,
        rec_lens: vec![31],
        key: [9_u8; 32],
        cache_bytes: 32 << 10,
        transient_bytes: 16 << 10,
        merge: true,
        fan_in: 8,
    };
    let mut store = Store::open(scratch.path(), cfg.clone()).expect("store opens");
    for seg_idx in 0..12_u64 {
        let mut batch: Vec<u8> = Vec::new();
        for t in (seg_idx * 400)..((seg_idx + 1) * 400) {
            let id = ((t.wrapping_mul(0x9E37_79B9_7F4A_7C15)) >> 56) << 56;
            let mut rec: Vec<u8> = id.to_be_bytes().to_vec();
            rec.extend_from_slice(&t.to_le_bytes());
            rec.resize(31, 0xAB);
            batch.extend(rec);
        }
        store.save(&[batch]).expect("save succeeds");
    }
    assert!(store.segments() < 12, "tier merge ran");
    assert_eq!(store.records(0), 4800);
    // Repeated preload after drop_cache must not panic from EOF cursor.
    let saved_cap = store.cache_bytes();
    store.set_cache_bytes(512 << 10);
    assert_eq!(
        store.preload(&[0], 512 << 10).expect("first preload ok"),
        crate::cache_store::PreloadOutcome::AllHeld
    );
    store.drop_cache();
    assert_eq!(
        store.preload(&[0], 512 << 10).expect("second preload ok"),
        crate::cache_store::PreloadOutcome::AllHeld
    );
    store.set_cache_bytes(saved_cap);
    let mut found: Vec<bool> = vec![false; 4800];
    let mut iter = (0..4800_u64).map(|t| {
        let id = ((t.wrapping_mul(0x9E37_79B9_7F4A_7C15)) >> 56) << 56;
        return (id, t);
    });
    store
        .batch_until(0, &mut iter, &mut |_, _| return false, &mut |tag, recs| {
            let matched = recs.iter().any(|raw| {
                let stored = u64::from_le_bytes([
                    raw[8], raw[9], raw[10], raw[11], raw[12], raw[13], raw[14], raw[15],
                ]);
                return stored == tag;
            });
            if matched {
                found[tag as usize] = true;
            }
        })
        .expect("batch ok");
    assert!(found.iter().all(|ok| return *ok));
    assert!(store.stats.temp_bytes > 0);
}

#[test]
fn a_wide_page_prefetches_only_the_folders_on_screen() {
    // What:     Make a disposable cache folder for one page whose records exceed the 512 KiB read size.
    // Why:      The page has a tiny first folder for the screen rows and a huge second folder off screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new ScratchDir("wide-page");
    // ```
    let scratch = ScratchDir::new("wide-page");
    // What:     Build a page of 20 screen rows in folder F0 and 12,020 off-screen rows in folder F1.
    // Why:      Its size+time records span more than 512 KiB, so a page read cannot bring the page in whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const view: Listed[] = [];
    // ```
    let mut view: Vec<Listed> = Vec::with_capacity(12_040);
    for folder in ["F0", "F1"] {
        let count: usize = if folder == "F0" { 20 } else { 12_020 };
        for index in 0..count {
            view.push(Listed {
                folder: vec![folder.to_string()],
                name: format!("{folder}-{index:05}.flac"),
                size: 1_000_000 + index as u64 + if folder == "F0" { 0 } else { 100_000 },
                mtime_ns: 1_650_000_000_000_000_000_i128 + index as i128 * 1_000_000_007,
                btime_ns: None,
            });
        }
    }
    // What:     Open the cache, unlock it with a known secret, and derive the page clusters.
    // Why:      The stored rows must use the page's full-listing clusters so the later lookup finds them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cache = Cache.open(scratch.path(), TEST_ID, 16 << 20, 4 << 20);
    // ```
    let mut cache = Cache::open(scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("cache opens");
    let secret: Key = [0x77_u8; 32];
    cache
        .unlock(&view, Some(Some(secret)), &mut |_| return None)
        .expect("cache unlocks");
    let clusters: Vec<u64> = cache.clusters(&view);
    // What:     Store one exact measurement for every row and save the single segment.
    // Why:      The page's rows then exist in one segment whose F0 and F1 spans are far apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < view.length; i++) { cache.resolve(view, clusters, i, BigInt(i + 1)); cache.putMeasurement(view, clusters, i, BigInt(i + 1), sample, 0); }
    // cache.save();
    // ```
    for index in 0..view.len() {
        let content: u128 = (index + 1) as u128;
        cache
            .resolve(&view, &clusters, index, content)
            .expect("row resolves");
        cache.put_measurement(
            &view,
            &clusters,
            index,
            content,
            decision_sample(DecisionKind::FullScanExact, 0.5),
            0,
        );
    }
    cache.save().expect("wide page saves");
    drop(cache);
    // What:     Reopen cold, set the 512 KiB read cap, and look up only the 20 screen rows.
    // Why:      The lookup must report the page did not fit and read only F0's records, not F1's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cold = Cache.open(scratch.path(), TEST_ID, 16 << 20, 4 << 20);
    // cold.unlock(view, Some(Some(secret)), ...);
    // cold.setReadSize(512 << 10);
    // const [found, wholePage] = cold.lookupWithFit(view.slice(0, 20), clusters.slice(0, 20));
    // ```
    let mut cold =
        Cache::open(scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("cold cache opens");
    cold.unlock(&view, Some(Some(secret)), &mut |_| return None)
        .expect("cold cache unlocks");
    cold.set_read_size(512 << 10);
    let before = cold.store_reads();
    let (found, whole_page): (Vec<Option<Track>>, bool) = cold
        .lookup_with_fit(&view[..20], &clusters[..20])
        .expect("screen lookup succeeds");
    let after = cold.store_reads();
    // What:     Every screen row is measured, and the page flag says the whole page was not prefetched.
    // Why:      A fit page would report `true`; a wide page stops after the on-screen folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(found.every((t) => t?.measured));
    // assert.equal(wholePage, false);
    // ```
    assert!(
        found
            .iter()
            .all(|item| return item.is_some_and(|track| return track.measured.is_some())),
        "every screen row was measured"
    );
    assert!(!whole_page, "the wide page did not fit one read");
    // What:     Measure the bytes read and require them to stay far below the page's total span.
    // Why:      Reading all of F1 would exceed 512 KiB; reading F0 only stays around one small chunk span.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytesRead = after[1] - before[1];
    // assert(bytesRead < 50_000);
    // ```
    let bytes_read: u64 = after.1 - before.1;
    assert!(
        bytes_read < 50_000,
        "the wide page screen lookup read {bytes_read} bytes; expected only the on-screen folder's span"
    );
}

#[test]
fn prefetch_range_reads_largest_segment_not_tiny_last_hit() {
    let scratch = ScratchDir::new("prefetch-order");
    let cfg = Config {
        family: 2,
        rec_lens: vec![47],
        key: [5_u8; 32],
        cache_bytes: 2 << 20,
        transient_bytes: 1 << 20,
        merge: false,
        fan_in: 8,
    };
    let mut store = Store::open(scratch.path(), cfg).expect("store opens");
    let prefix = 0x0001_0002_0003_0000_u64;
    let mut big_seg: Vec<u8> = Vec::new();
    for idx in 1..=500_u64 {
        let mut rec = (prefix + idx).to_be_bytes().to_vec();
        rec.resize(47, 0x11);
        big_seg.extend(rec);
    }
    store.save(&[big_seg]).expect("big segment saved");
    let mut tiny_seg: Vec<u8> = Vec::new();
    let mut tiny_rec = (prefix + 999).to_be_bytes().to_vec();
    tiny_rec.resize(47, 0x22);
    tiny_seg.extend(tiny_rec);
    store.save(&[tiny_seg]).expect("tiny segment saved");

    // Set last_hit to the tiny segment via a point lookup.
    let mut out: Vec<Vec<u8>> = Vec::new();
    store
        .get_until(0, prefix + 999, &mut out, &mut |recs| {
            return !recs.is_empty();
        })
        .expect("point lookup ok");
    assert_eq!(out.len(), 1);
    store.drop_cache();
    let before_bytes = store.stats.read_bytes;
    let too_wide = store
        .prefetch_range(0, prefix, prefix + 0x1000, 512 << 10)
        .expect("prefetch ok");
    assert!(!too_wide);
    let read_delta = store.stats.read_bytes - before_bytes;
    // Must have read the large 500-row segment (~23 KB), not stopped after the 1-row segment (~63 B).
    assert!(
        read_delta > 10_000,
        "expected large segment read, got {read_delta} bytes"
    );
}

#[test]
fn unchanged_reopen_writes_zero_bytes_and_fat_shift_opens() {
    let scratch = ScratchDir::new("cycle");
    let (mut view, files) = synthetic_library(1, 0, false);
    for (idx, item) in view.iter_mut().enumerate() {
        // Whole-second FAT32 timestamps plus btime to exercise shift folding.
        item.mtime_ns = 1_700_000_000_000_000_000 + (idx as i128) * 2_000_000_000;
        item.btime_ns = Some(1_700_000_100_000_000_000 + (idx as i128) * 37_000_000);
    }
    let mut cache = Cache::open(scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("open");
    let opened = cache
        .unlock(&view, None, &mut |idx| {
            return cache_content::content_id(&files[idx], Format::Opus)
                .ok()
                .map(|pair| return pair.0);
        })
        .expect("unlock");
    assert_eq!(opened, Opened::New);
    let clusters = cache.clusters(&view);
    let lookup = cache.lookup(&view, &clusters).expect("lookup");
    let fresh: Vec<bool> = lookup.iter().map(|t| return t.is_none()).collect();
    let mut contents: Vec<Option<u128>> = vec![None; view.len()];
    for idx in 0..view.len() {
        let (cid, _) = cache_content::content_id(&files[idx], Format::from_name(&view[idx].name))
            .expect("cid");
        cache.resolve(&view, &clusters, idx, cid).expect("resolve");
        cache.put_measurement(
            &view,
            &clusters,
            idx,
            cid,
            decision_sample(DecisionKind::FullScanExact, 0.8),
            0,
        );
        contents[idx] = Some(cid);
    }
    cache.save().expect("save");
    cache.relock(&view, &fresh, &contents).expect("relock");
    drop(cache);

    let before = tree_state(scratch.path());
    let mut reopened = Cache::open(scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("reopen");
    let mut shifted = view.clone();
    for item in &mut shifted {
        item.mtime_ns += 3_600_000_000_000;
        item.btime_ns = item.btime_ns.map(|b| return b + 3_600_000_000_000);
    }
    let reopened_state = reopened
        .unlock(&shifted, None, &mut |_| return None)
        .expect("unlock shifted");
    assert_eq!(reopened_state, Opened::TimeLock);
    let shifted_clusters = reopened.clusters(&shifted);
    let shifted_lookup = reopened
        .lookup(&shifted, &shifted_clusters)
        .expect("lookup shifted");
    assert!(
        shifted_lookup
            .iter()
            .all(|item| return item.is_some_and(|t| return t.measured.is_some()))
    );
    reopened.save().expect("save empty");
    assert_eq!(tree_state(scratch.path()), before);
}

#[test]
fn library_handles_broken_keystore_generations_and_session_sealing() {
    let scratch = ScratchDir::new("library");
    let (a_view, a_files) = synthetic_library(1, 0, false);
    let (b_view, b_files) = synthetic_library(2, 0, false);

    // First run without keystore daemon.
    let mut lib1 = Library::open(scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("lib1");
    let u1 = lib1
        .unlock(&a_view, Answer::Unreachable, &mut |idx| {
            return cache_content::content_id(&a_files[idx], Format::Opus)
                .ok()
                .map(|p| return p.0);
        })
        .expect("u1");
    assert_eq!(u1.opened, Opened::New);
    let (found1, cl1) = lib1.lookup_page(&a_view).expect("lookup1");
    let fresh1: Vec<bool> = found1.iter().map(|t| return t.is_none()).collect();
    let mut c1: Vec<Option<u128>> = vec![None; a_view.len()];
    for idx in 0..a_view.len() {
        let (cid, _) =
            cache_content::content_id(&a_files[idx], Format::from_name(&a_view[idx].name))
                .expect("cid");
        lib1.resolve(&a_view, &cl1, idx, cid).expect("resolve");
        lib1.put_measurement(
            &a_view,
            &cl1,
            idx,
            cid,
            decision_sample(DecisionKind::FullScanExact, 0.75),
            0,
        );
        c1[idx] = Some(cid);
    }
    lib1.save().expect("save1");
    lib1.relock(&a_view, &fresh1, &c1).expect("relock1");
    let sealed = lib1
        .seal_session_selected(b"Album 0/00 Track 1.opus")
        .expect("seal");
    assert_eq!(
        lib1.open_session_selected(&sealed).as_deref(),
        Some(b"Album 0/00 Track 1.opus".as_slice())
    );
    drop(lib1);
    let first_generation = generation_names(scratch.path())[0].clone();
    let old_first_generation_tree = tree_state(&scratch.path().join(&first_generation));

    // Second launch with a never-seen folder and unreachable keystore: starts generation 2, keeps gen 1.
    let mut lib2 = Library::open(scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("lib2");
    let u2 = lib2
        .unlock(&b_view, Answer::Unreachable, &mut |idx| {
            return cache_content::content_id(&b_files[idx], Format::Opus)
                .ok()
                .map(|p| return p.0);
        })
        .expect("u2");
    assert_eq!(u2.opened, Opened::New);
    assert_eq!(lib2.generations(), 2);
    let (found2, cl2) = lib2.lookup_page(&b_view).expect("lookup2");
    let fresh2: Vec<bool> = found2.iter().map(|t| return t.is_none()).collect();
    let mut c2: Vec<Option<u128>> = vec![None; b_view.len()];
    for idx in 0..b_view.len() {
        let (cid, _) =
            cache_content::content_id(&b_files[idx], Format::from_name(&b_view[idx].name))
                .expect("cid");
        lib2.resolve(&b_view, &cl2, idx, cid).expect("resolve");
        lib2.put_measurement(
            &b_view,
            &cl2,
            idx,
            cid,
            decision_sample(DecisionKind::FullScanExact, 0.65),
            0,
        );
        c2[idx] = Some(cid);
    }
    lib2.save().expect("save2");
    lib2.relock(&b_view, &fresh2, &c2).expect("relock2");
    drop(lib2);
    assert_eq!(
        generation_names(scratch.path()).len(),
        2,
        "new generation beside the old one"
    );
    assert_eq!(
        tree_state(&scratch.path().join(&first_generation)),
        old_first_generation_tree
    );

    // Third launch opens both via time locks (b opens gen 2, a opens gen 1), chains them, and copies folder A rows into gen 2.
    let mut lib3 = Library::open(scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("lib3");
    let u3_b = lib3
        .unlock(&b_view, Answer::Unreachable, &mut |_| return None)
        .expect("u3 b");
    assert_eq!(u3_b.opened, Opened::TimeLock);
    let u3_a = lib3
        .unlock(&a_view, Answer::Unreachable, &mut |_| return None)
        .expect("u3 a");
    assert!(u3_a.previous_open);
    let (res_a, _) = lib3.lookup_page(&a_view).expect("lookup a");
    assert!(
        res_a
            .iter()
            .all(|item| return item.is_some_and(|t| return t.measured.is_some()))
    );
    assert_eq!(lib3.copied, a_view.len() as u64);
    assert!(lib3.open_session_selected(&sealed).is_some());
    assert!(lib3.opaque_ref(XxHash3_128::oneshot(b"track")).is_some());
    lib3.save().expect("save3");
    drop(lib3);

    // Fourth launch opens gen 2 via b_view, follows chain to gen 1, and finds A already copied into gen 2.
    let mut lib4 = Library::open(scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("lib4");
    let u4 = lib4
        .unlock(&b_view, Answer::Unreachable, &mut |_| return None)
        .expect("u4");
    assert!(u4.previous_open);
    let (res_a4, _) = lib4.lookup_page(&a_view).expect("lookup a4");
    assert!(
        res_a4
            .iter()
            .all(|item| return item.is_some_and(|t| return t.measured.is_some()))
    );
    assert_eq!(lib4.copied, 0);
}

#[test]
fn android_media_library_then_folder_picker_and_back() {
    let scratch = ScratchDir::new("android-views");
    let (base, files) = synthetic_library(1, 0, false);
    let media: Vec<Listed> = base
        .iter()
        .map(|file| {
            return Listed {
                mtime_ns: file.mtime_ns - file.mtime_ns.rem_euclid(1_000_000_000),
                ..file.clone()
            };
        })
        .collect();
    let picker: Vec<Listed> = base
        .iter()
        .map(|file| {
            return Listed {
                mtime_ns: file.mtime_ns - file.mtime_ns.rem_euclid(1_000_000),
                ..file.clone()
            };
        })
        .collect();

    let mut media_cache =
        Cache::open(scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("open media");
    let opened = media_cache
        .unlock(&media, None, &mut |_| return None)
        .expect("unlock media");
    assert_eq!(opened, Opened::New);
    let secret = media_cache.secret().expect("media secret");
    let media_clusters = media_cache.clusters(&media);
    let found = media_cache
        .lookup(&media, &media_clusters)
        .expect("lookup media");
    let mut contents: Vec<Option<u128>> = vec![None; media.len()];
    for (idx, track) in found.into_iter().enumerate() {
        assert!(track.is_none());
        let (content, _) =
            cache_content::content_id(&files[idx], Format::from_name(&media[idx].name))
                .expect("media cid");
        media_cache
            .resolve(&media, &media_clusters, idx, content)
            .expect("resolve media");
        contents[idx] = Some(content);
        if idx % 2 == 0 {
            media_cache.put_measurement(
                &media,
                &media_clusters,
                idx,
                content,
                decision_sample(DecisionKind::FullScanExact, 0.8),
                0,
            );
        }
    }
    media_cache.save().expect("save media");
    let media_fresh: Vec<bool> = vec![true; media.len()];
    media_cache
        .relock(&media, &media_fresh, &contents)
        .expect("relock media");
    drop(media_cache);

    let mut picker_cache =
        Cache::open(scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("open picker");
    let picker_opened = picker_cache
        .unlock(&picker, Some(Some(secret)), &mut |_| return None)
        .expect("unlock picker");
    assert_eq!(
        picker_opened,
        Opened::Keystore,
        "the media library's locks use whole seconds, so the keystore opens the picker view"
    );
    let picker_clusters = picker_cache.clusters(&picker);
    let picker_found = picker_cache
        .lookup(&picker, &picker_clusters)
        .expect("lookup picker");
    let mut picker_contents: Vec<Option<u128>> = vec![None; picker.len()];
    let mut picker_measured = 0;
    for (idx, picker_track) in picker_found.into_iter().enumerate() {
        let picked = picker_track.expect("picker finds media library files by size and names");
        assert_eq!(Some(picked.content), contents[idx]);
        picker_contents[idx] = Some(picked.content);
        if picked.measured.is_none() {
            picker_cache.put_measurement(
                &picker,
                &picker_clusters,
                idx,
                picked.content,
                decision_sample(DecisionKind::FullScanExact, 0.7),
                0,
            );
            picker_measured += 1;
        }
    }
    assert_eq!(
        picker_measured,
        media.len() / 2,
        "only the unmeasured half is measured"
    );
    picker_cache.save().expect("save picker");
    let picker_fresh: Vec<bool> = vec![false; picker.len()];
    picker_cache
        .relock(&picker, &picker_fresh, &picker_contents)
        .expect("relock picker");
    drop(picker_cache);

    let mut back_cache =
        Cache::open(scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("open back");
    let back_opened = back_cache
        .unlock(&media, None, &mut |_| return None)
        .expect("unlock back");
    assert_eq!(back_opened, Opened::TimeLock);
    let back_clusters = back_cache.clusters(&media);
    let back_found = back_cache
        .lookup(&media, &back_clusters)
        .expect("lookup back");
    assert!(back_found.iter().all(|track| {
        return track.is_some_and(|found_track| return found_track.measured.is_some());
    }));
}

/// A keystore answer holding another secret is never used on an existing store.
/// What:
///     `keystore_item_holding_another_secret_is_never_used` starts a store with no keystore,
/// reopens a moved FLAC-only folder with an unrelated secret,
///     and checks the old store stays untouched while a new generation starts.
/// Why:
///     A copied app folder or changed keyring must not corrupt or read an old store with the wrong secret,
/// and the original files must still recover it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(moved.opened).toBe(New);
/// expect(tree(gen1)).toEqual(oldTree);
/// expect(original.measured).toBe(0); expect(original.copied).toBe(20);
/// ```
#[test]
fn keystore_item_holding_another_secret_is_never_used() {
    let scratch = ScratchDir::new("keystore-other-secret");
    let root = scratch.path();
    let (a_view, a_files) = synthetic_library(1, 0, false);
    let mut lib1 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib1");
    let (u1, _measured1) = open_in_library(&mut lib1, &a_view, &a_files, Answer::Unreachable);
    assert_eq!(u1.opened, Opened::New);
    let k1 = u1.reseal.expect("first secret to reseal");
    drop(lib1);

    let (moved_view, moved_files) = synthetic_library(1, 86_400_000_000_123, true);
    let other = [7_u8; 32];
    let first_name = generation_names(root)[0].clone();
    let old_tree = tree_state(&root.join(&first_name));
    let mut lib2 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib2");
    let (u2, _measured2) =
        open_in_library(&mut lib2, &moved_view, &moved_files, Answer::Opened(other));
    assert_eq!(u2.opened, Opened::New);
    assert_eq!(tree_state(&root.join(&first_name)), old_tree);
    let k2 = u2.reseal.expect("second secret to reseal");
    assert_ne!(k2, k1);
    drop(lib2);

    let mut lib3 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib3");
    let (u3, measured3) = open_in_library(&mut lib3, &a_view, &a_files, Answer::Opened(k2));
    assert_eq!((measured3, lib3.copied, u3.previous_open), (0, 20, true));
}

/// A keyring waiting on the person starts nothing and deletes nothing.
/// What:
///     `keyring_waiting_on_the_person_starts_nothing_and_deletes_nothing` opens
///     an existing store with `NeedsYou` on a moved folder and checks the whole
///     cache tree is unchanged and nothing is measured.
/// Why:
///     DESIGN 8a step 3 says rows wait while the keyring needs the person,
/// with no new generation and no writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(result.opened).toBe(Waiting);
/// expect(tree(root)).toEqual(before);
/// ```
#[test]
fn keyring_waiting_on_the_person_starts_nothing_and_deletes_nothing() {
    let scratch = ScratchDir::new("keystore-needs-you");
    let root = scratch.path();
    let (a_view, a_files) = synthetic_library(1, 0, false);
    let mut lib1 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib1");
    let _first = open_in_library(&mut lib1, &a_view, &a_files, Answer::Unreachable);
    drop(lib1);
    let (moved_view, moved_files) = synthetic_library(1, 86_400_000_000_123, true);
    let before = tree_state(root);
    let mut lib2 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib2");
    let (u2, measured2) = open_in_library(&mut lib2, &moved_view, &moved_files, Answer::NeedsYou);
    assert_eq!(u2.opened, Opened::Waiting);
    assert_eq!(measured2, 0);
    assert_eq!(
        tree_state(root),
        before,
        "nothing written, nothing deleted, no new generation"
    );
}

/// A lost keystore item with a lock that opens the store needs only a reseal.
/// What:
///     `lost_keystore_item_with_a_lock_that_opens_needs_only_a_reseal` opens the same folder with `Lost`,
/// expects the time lock to open it and the same secret returned for resealing,
/// then no reseal once `Opened` returns it.
/// Why:
///     Step 2 lets a lock carry the secret and asks the platform to seal it
///     again only when the keystore answered Lost or Unreachable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lostResult).toEqual({ opened: TimeLock, measured: 0, reseal: some(k) });
/// expect(openedResult.reseal).toBeUndefined();
/// ```
#[test]
fn lost_keystore_item_with_a_lock_that_opens_needs_only_a_reseal() {
    let scratch = ScratchDir::new("keystore-lost");
    let root = scratch.path();
    let (a_view, a_files) = synthetic_library(1, 0, false);
    let mut lib1 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib1");
    let (u1, _measured1) = open_in_library(&mut lib1, &a_view, &a_files, Answer::Unreachable);
    let k = u1.reseal.expect("secret to reseal");
    drop(lib1);

    let mut lib2 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib2");
    let (u2, measured2) = open_in_library(&mut lib2, &a_view, &a_files, Answer::Lost);
    assert_eq!(
        (u2.opened, measured2, u2.reseal),
        (Opened::TimeLock, 0, Some(k))
    );
    assert_eq!(generation_names(root).len(), 1);
    drop(lib2);

    let mut lib3 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib3");
    let (u3, _measured3) = open_in_library(&mut lib3, &a_view, &a_files, Answer::Opened(k));
    assert_eq!(u3.reseal, None);
}

/// The keystore coming back with the previous secret opens the previous store.
/// What:
///     `keystore_coming_back_with_the_previous_secret_opens_the_previous_store` creates two generations,
/// then opens the newer folder while the keystore returns the older generation's secret.
/// Why:
///     The older secret must open the previous store and trigger sealing the newer secret,
/// with both stores reported open together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(result).toEqual({ opened: TimeLock, previousOpen: true, reseal: some(k2) });
/// ```
#[test]
fn keystore_coming_back_with_the_previous_secret_opens_the_previous_store() {
    let scratch = ScratchDir::new("keystore-back");
    let root = scratch.path();
    let (a_view, a_files) = synthetic_library(1, 0, false);
    let (b_view, b_files) = synthetic_library(2, 0, false);
    let mut lib1 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib1");
    let (u1, _measured1) = open_in_library(&mut lib1, &a_view, &a_files, Answer::Unreachable);
    let k1 = u1.reseal.expect("first secret");
    drop(lib1);
    let mut lib2 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib2");
    let (u2, _measured2) = open_in_library(&mut lib2, &b_view, &b_files, Answer::Unreachable);
    let k2 = u2.reseal.expect("second secret");
    assert_ne!(k1, k2);
    drop(lib2);

    let mut lib3 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib3");
    let (u3, _measured3) = open_in_library(&mut lib3, &b_view, &b_files, Answer::Opened(k1));
    assert_eq!(
        (u3.opened, u3.previous_open, u3.reseal),
        (Opened::TimeLock, true, Some(k2))
    );
}

/// At most two cache generations are retained.
/// What:
///     `at_most_two_generations` launches four never-seen FLAC-only folders
///     with an unreachable keystore and checks two generation folders remain.
/// Why:
///     Step 5 caps retention at two generations so an older one goes when a third would start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let seed = 1; seed <= 4; seed++) launchNewFolder(seed);
/// expect(generations(root).length).toBe(2);
/// ```
#[test]
fn at_most_two_generations() {
    let scratch = ScratchDir::new("keystore-two-gens");
    let root = scratch.path();
    for seed in 1..=4_u32 {
        let (view, files) = synthetic_library(seed, 0, true);
        let mut library = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("library");
        let (unlocked, _measured) =
            open_in_library(&mut library, &view, &files, Answer::Unreachable);
        assert_eq!(unlocked.opened, Opened::New);
        drop(library);
    }
    assert_eq!(
        generation_names(root).len(),
        2,
        "the oldest goes when a third would start"
    );
}

/// Build one listed-file record for the pass-through comparison test.
/// What:
///     `listed_row` puts `name` in `folder` with placeholder listing values.
/// Why:
///     The test checks folder grouping only,
///     so fixed size and time values keep the rows simple.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listedRow = (folder: string[], name: string): Listed => ({ folder, name, size: 1, mtimeNs: 1, btimeNs: null });
/// ```
fn listed_row(
    folder: &[&str],
    name: &str,
) -> Listed {
    return Listed {
        folder: folder
            .iter()
            .map(|part| return (*part).to_string())
            .collect(),
        name: name.to_string(),
        size: 1,
        mtime_ns: 1,
        btime_ns: None,
    };
}

/// A folder holding only one subfolder is skipped by listing lock attempts and by the full build.
/// What:
///     `pass_through_folder_matches_full_build_skips` compares the single-folder helper against
///     `pass_through` over a tree with a chain,
///     a folder with its own file,
///     and a branching folder.
/// Why:
///     Listing must skip exactly the folders whose locks the rebuild does not write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const folder of groups) expect(passThroughFolder(folder, view)).toBe(passThrough.has(folder));
/// ```
#[test]
fn pass_through_folder_matches_full_build_skips() {
    let view = vec![
        listed_row(&["Chain", "Album"], "one.flac"),
        listed_row(&["Chain", "Album"], "two.flac"),
        listed_row(&["Own", "Sub"], "three.flac"),
        listed_row(&["Own"], "four.flac"),
        listed_row(&["Branch", "Left"], "five.flac"),
        listed_row(&["Branch", "Right"], "six.flac"),
    ];
    let all_groups = crate::cache_flow::groups(&view);
    let skipped = crate::cache_flow::pass_through(&view, &all_groups);
    for (folder, indices) in &all_groups {
        let files: Vec<Listed> = indices
            .iter()
            .map(|idx| return view[*idx].clone())
            .collect();
        assert_eq!(
            crate::cache_flow::pass_through_folder(folder, &files),
            skipped.contains(folder),
            "folder {folder:?} disagreed with pass_through"
        );
    }
}

/// Listing lock attempts open a folder's time lock and the fallback skips retrying time locks.
/// What:
///     `listing_locks_open_a_folder_and_after_listing_skips_time_locks` seeds a store,
///     opens it through one folder's time lock,
///     then reopens it through the after-listing fallback.
/// Why:
///     The fallback must not retry time locks,
///     so it starts a new generation when no Opus lock opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lib.tryFolderLocks(folder, files)).toBe(true);
/// expect(lib.unlockAfterListing(view, Unreachable, empty).opened).toBe(New);
/// ```
#[test]
fn listing_locks_open_a_folder_and_after_listing_skips_time_locks() {
    let scratch = ScratchDir::new("listing-locks");
    let root = scratch.path();
    let (view, _files) = synthetic_library(1, 0, false);
    let mut lib1 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib1");
    let opened = lib1
        .unlock(&view, Answer::Unreachable, &mut |_| return None)
        .expect("unlock lib1");
    assert_eq!(opened.opened, Opened::New);
    let fresh: Vec<bool> = vec![true; view.len()];
    let contents: Vec<Option<u128>> = vec![None; view.len()];
    lib1.relock(&view, &fresh, &contents).expect("relock");
    drop(lib1);

    let folder: Vec<String> = vec!["Album 0".to_string()];
    let mut files: Vec<Listed> = Vec::new();
    for file in &view {
        if file.folder == folder {
            files.push(file.clone());
        }
    }
    let mut lib2 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib2");
    assert!(
        lib2.try_folder_locks(&folder, &files)
            .expect("folder lock attempt"),
        "the first album folder's time lock opened the store"
    );
    drop(lib2);

    let mut lib3 = Library::open(root, TEST_ID, 16 << 20, 4 << 20).expect("lib3");
    let after_listing = lib3
        .unlock_after_listing(&view, Answer::Unreachable, &mut |_| return None)
        .expect("after-listing fallback");
    assert_eq!(
        after_listing.opened,
        Opened::New,
        "the after-listing fallback did not retry the time locks"
    );
    assert_eq!(
        lib3.generations(),
        2,
        "a new generation sits beside the old store"
    );
}

/// What:
///     `seeded_cache` builds a cache with `rows` saved size+time and measurement records,
///     then returns a cold reopened copy with its listing rows,
///     clusters,
///     and library secret.
/// Why:
///     Preload tests need the records on disk and an empty chunk cache before the first preload call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seededCache(scratch, rows, cap): [Cache, Listed[], bigint[], Key] { ... }
/// ```
fn seeded_cache(
    scratch: &ScratchDir,
    rows: usize,
    cap: usize,
) -> (Cache, Vec<Listed>, Vec<u64>, Key) {
    // What:     Build one listed size+time row per requested track in one album folder.
    // Why:      The cache stores records for these rows so a cold preload has data to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const view = Array.from({ length: rows }, (_, idx) => ({ ... }));
    // ```
    let view: Vec<Listed> = (0..rows)
        .map(|idx| {
            return Listed {
                folder: vec!["Album".to_string()],
                name: format!("track-{idx:05}.flac"),
                size: 1_000_000 + idx as u64,
                mtime_ns: 1_700_000_000_000_000_000_i128 + idx as i128 * 1_000_000,
                btime_ns: None,
            };
        })
        .collect();
    // What:     Use one fixed secret for the seed and cold-opened cache handles.
    // Why:      Reopening with the same secret opens the existing check file without a keystore call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secret = new Uint8Array(32).fill(0x5A);
    // ```
    let secret: Key = [0x5A_u8; 32];
    let mut seed = Cache::open(scratch.path(), TEST_ID, cap, 4 << 20).expect("seed cache opens");
    let opened = seed
        .unlock(&view, Some(Some(secret)), &mut |_| return None)
        .expect("seed cache unlocks");
    assert_eq!(opened, Opened::Keystore);
    let clusters: Vec<u64> = seed.clusters(&view);
    for idx in 0..view.len() {
        let content: u128 = (idx as u128) + 1;
        seed.resolve(&view, &clusters, idx, content)
            .expect("row resolves");
        seed.put_measurement(
            &view,
            &clusters,
            idx,
            content,
            decision_sample(DecisionKind::FullScanExact, 0.75),
            0,
        );
    }
    seed.save().expect("seed cache saves");
    let mut cold = Cache::open(scratch.path(), TEST_ID, cap, 4 << 20).expect("cold cache opens");
    cold.unlock(&view, Some(Some(secret)), &mut |_| return None)
        .expect("cold cache unlocks");
    return (cold, view, clusters, secret);
}

/// Every size+time record that fits is held,
/// and a later page lookup reads no file.
/// What:
///     `preload_holds_every_stat_record_with_no_later_reads` preloads a small saved cache,
///     then compares `store_reads` before and after a full page lookup.
/// Why:
///     The design requires every later lookup of preloaded records to read no file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = cache.storeReads(); cache.lookupWithFit(view, clusters); expect(cache.storeReads()).toEqual(before);
/// ```
#[test]
fn preload_holds_every_stat_record_with_no_later_reads() {
    let scratch = ScratchDir::new("preload-fits");
    let (mut cache, view, clusters, _secret) = seeded_cache(&scratch, 300, 16 << 20);
    cache.set_read_size(512 << 10);
    let outcome = cache.preload().expect("preload succeeds");
    assert_eq!(outcome, PreloadOutcome::AllHeld);
    let reads_after_preload = cache.store_reads();
    let (found, _whole) = cache
        .lookup_with_fit(&view, &clusters)
        .expect("lookup succeeds");
    assert!(
        found
            .iter()
            .all(|item| return item.is_some_and(|track| return track.measured.is_some()))
    );
    let reads_after_lookup = cache.store_reads();
    assert_eq!(
        reads_after_lookup, reads_after_preload,
        "a lookup after preload must read no file"
    );
}

/// A store whose records do not all fit fills its budget,
/// stops,
/// and never exceeds it.
/// What:
///     `preload_fills_the_budget_and_never_exceeds_it` saves more records than a small budget holds,
///     calls preload until it reports the budget is full,
/// and checks `held_bytes` stays inside the budget.
/// Why:
///     The owner rule says hold as many records as fit and only evict what does not fit;
///     this pins both the budget bound and the close fill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = store.preload([0], readSize);
/// expect(outcome).toBe("budgetFull"); expect(store.heldBytes()).toBeLessThanOrEqual(budget);
/// ```
#[test]
fn preload_fills_the_budget_and_never_exceeds_it() {
    let scratch = ScratchDir::new("preload-budget");
    let rec_len = Kind::Stat.rec_len();
    let budget = 8 << 10;
    let cfg = Config {
        family: 2,
        rec_lens: vec![rec_len],
        key: [9_u8; 32],
        cache_bytes: budget,
        transient_bytes: 4 << 10,
        merge: false,
        fan_in: 8,
    };
    let mut store = Store::open(scratch.path(), cfg).expect("store opens");
    // What:     Build one segment holding far more records than the eight-kilobyte budget can hold.
    // Why:      Only a partially fitting store exercises the fill-and-stop path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const batch = new Uint8Array(2000 * recLen); // ids 0..1999
    // ```
    let mut batch: Vec<u8> = Vec::new();
    for idx in 0..2000_u64 {
        let mut rec: Vec<u8> = idx.to_be_bytes().to_vec();
        rec.resize(rec_len, 0xAB);
        batch.extend(rec);
    }
    store.save(&[batch]).expect("batch saves");
    assert!(
        store.loaded_bytes(&[0]) > budget,
        "fixture must exceed the budget"
    );
    let outcome = store.preload(&[0], 512 << 10).expect("preload ok");
    assert_eq!(outcome, PreloadOutcome::BudgetFull);
    let held = store.held_bytes();
    assert!(held <= budget, "held {held} exceeded budget {budget}");
    assert!(held > 0, "preload holds at least one chunk");
    assert!(
        budget - held < CHUNK + SLOT_OVERHEAD,
        "held {held} should be within one chunk of budget {budget}"
    );
    let reads_before = store.stats.read_calls;
    let again = store.preload(&[0], 512 << 10).expect("second preload ok");
    assert_eq!(again, PreloadOutcome::BudgetFull);
    assert_eq!(
        store.stats.read_calls, reads_before,
        "a full budget reads nothing more"
    );
}

/// Chunks of an open page stay in memory while preload fills other chunks.
/// What:
///     `preload_keeps_chunks_of_an_open_page` prefetches one late page chunk,
///     preloads other chunks until the budget is full,
/// then reads the page record again with no file read.
/// Why:
///     Preload must not push an open page's chunks out of memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// prefetchRange(pageId, pageId + 1); preload(); get(pageId); expect(readCalls).toBe(before);
/// ```
#[test]
fn preload_keeps_chunks_of_an_open_page() {
    let scratch = ScratchDir::new("preload-open-page");
    let rec_len = Kind::Stat.rec_len();
    let budget = 10 << 10;
    let cfg = Config {
        family: 2,
        rec_lens: vec![rec_len],
        key: [9_u8; 32],
        cache_bytes: budget,
        transient_bytes: 4 << 10,
        merge: false,
        fan_in: 8,
    };
    let mut store = Store::open(scratch.path(), cfg).expect("store opens");
    let total = 2000_u64;
    let mut batch: Vec<u8> = Vec::new();
    for idx in 0..total {
        let mut rec: Vec<u8> = idx.to_be_bytes().to_vec();
        rec.resize(rec_len, 0xAB);
        batch.extend(rec);
    }
    store.save(&[batch]).expect("batch saves");
    let page_id = total - 1;
    let too_wide = store
        .prefetch_range(0, page_id, page_id + 1, 512 << 10)
        .expect("prefetch range ok");
    assert!(!too_wide, "one record fits the range read");
    let reads_after_page = store.stats.read_calls;
    let outcome = store.preload(&[0], 512 << 10).expect("preload ok");
    assert_eq!(outcome, PreloadOutcome::BudgetFull);
    assert!(store.held_bytes() <= budget);
    assert!(
        store.stats.read_calls > reads_after_page,
        "preload brought in other chunks"
    );
    let reads_before_get = store.stats.read_calls;
    let mut out: Vec<Vec<u8>> = Vec::new();
    store
        .get_until(0, page_id, &mut out, &mut |recs| return !recs.is_empty())
        .expect("open-page record lookup ok");
    assert_eq!(out.len(), 1);
    assert_eq!(
        store.stats.read_calls, reads_before_get,
        "the open page's chunks stayed in memory"
    );
}

/// Index levels are held before the data chunks they index when the budget is tight.
/// What:
///     `preload_holds_index_levels_before_the_records_under_them` sets a budget just below
///     one data chunk plus its index chunk,
/// then checks that a lookup for a late record reads only one chunk.
/// Why:
///     With the index held,
/// reaching a record needs only its data chunk read;
///     with data loaded first the index would still have to be read too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(store.preload([0], readSize)).toBe("budgetFull");
/// expect(store.heldBytes()).toBe(indexChunkCost);
/// get(lastId); expect(readDelta).toBe(1);
/// ```
#[test]
fn preload_holds_index_levels_before_the_records_under_them() {
    let scratch = ScratchDir::new("preload-index-first");
    let rec_len = Kind::Stat.rec_len();
    let records = 300_u64;
    let per_chunk = CHUNK / rec_len;
    let chunk_count = (records as usize).div_ceil(per_chunk);
    let data_chunk_cost = per_chunk * rec_len + SLOT_OVERHEAD;
    let index_chunk_cost = chunk_count * ENTRY_LEN + SLOT_OVERHEAD;
    let budget = index_chunk_cost + data_chunk_cost - 1;
    let cfg = Config {
        family: 2,
        rec_lens: vec![rec_len],
        key: [9_u8; 32],
        cache_bytes: budget,
        transient_bytes: 4 << 10,
        merge: false,
        fan_in: 8,
    };
    let mut store = Store::open(scratch.path(), cfg).expect("store opens");
    let mut batch: Vec<u8> = Vec::new();
    for idx in 0..records {
        let mut rec: Vec<u8> = idx.to_be_bytes().to_vec();
        rec.resize(rec_len, 0xAB);
        batch.extend(rec);
    }
    store.save(&[batch]).expect("batch saves");
    let outcome = store.preload(&[0], 512 << 10).expect("preload ok");
    assert_eq!(outcome, PreloadOutcome::BudgetFull);
    assert_eq!(
        store.held_bytes(),
        index_chunk_cost,
        "only the index level fit the tight budget"
    );
    let reads_before = store.stats.read_calls;
    let last_id = records - 1;
    let mut out: Vec<Vec<u8>> = Vec::new();
    store
        .get_until(0, last_id, &mut out, &mut |recs| return !recs.is_empty())
        .expect("late record lookup ok");
    assert_eq!(out.len(), 1);
    assert_eq!(
        store.stats.read_calls,
        reads_before + 1,
        "the held index meant only the data chunk was read"
    );
}

/// A second preload after a save reads only the new segment's chunks.
/// What:
///     `second_preload_after_save_reads_only_the_new_part` preloads an old segment,
///     saves a small new segment,
/// preloads again,
/// and checks the read delta equals the new segment.
/// Why:
///     An app may call preload again at idle after a save and must not reread the old part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// preload(); const before = store.stats; save(newBatch); preload();
/// expect(store.stats.readCalls - before.readCalls).toBe(1);
/// ```
#[test]
fn second_preload_after_save_reads_only_the_new_part() {
    let scratch = ScratchDir::new("preload-after-save");
    let rec_len = Kind::Stat.rec_len();
    let cfg = Config {
        family: 2,
        rec_lens: vec![rec_len],
        key: [9_u8; 32],
        cache_bytes: 1 << 20,
        transient_bytes: 4 << 10,
        merge: true,
        fan_in: 8,
    };
    let mut store = Store::open(scratch.path(), cfg).expect("store opens");
    let mut old_batch: Vec<u8> = Vec::new();
    for idx in 0..100_u64 {
        let mut rec: Vec<u8> = idx.to_be_bytes().to_vec();
        rec.resize(rec_len, 0xAB);
        old_batch.extend(rec);
    }
    store.save(&[old_batch]).expect("old segment saves");
    assert_eq!(
        store.preload(&[0], 512 << 10).expect("first preload ok"),
        PreloadOutcome::AllHeld
    );
    let old_bytes = store.stats.read_bytes;
    let old_calls = store.stats.read_calls;
    let held_old = store.held_bytes();
    assert!(old_bytes > 0);
    let mut new_batch: Vec<u8> = Vec::new();
    for idx in 500..510_u64 {
        let mut rec: Vec<u8> = idx.to_be_bytes().to_vec();
        rec.resize(rec_len, 0xAB);
        new_batch.extend(rec);
    }
    store.save(&[new_batch]).expect("new segment saves");
    let outcome = store.preload(&[0], 512 << 10).expect("second preload ok");
    assert_eq!(outcome, PreloadOutcome::AllHeld);
    let delta_calls = store.stats.read_calls - old_calls;
    let delta_bytes = store.stats.read_bytes - old_bytes;
    assert_eq!(
        delta_calls, 1,
        "second preload reads only the new segment file"
    );
    assert!(
        delta_bytes >= (10 * rec_len) as u64,
        "the new records were read"
    );
    assert!(
        delta_bytes < old_bytes,
        "the old records were not read again"
    );
    assert!(
        store.held_bytes() > held_old,
        "new chunks joined old chunks"
    );
    let reads_before = store.stats.read_calls;
    let mut out_new: Vec<Vec<u8>> = Vec::new();
    store
        .get_until(0, 509, &mut out_new, &mut |recs| return !recs.is_empty())
        .expect("new record lookup ok");
    assert_eq!(out_new.len(), 1);
    let mut out_old: Vec<Vec<u8>> = Vec::new();
    store
        .get_until(0, 50, &mut out_old, &mut |recs| return !recs.is_empty())
        .expect("old record lookup ok");
    assert_eq!(out_old.len(), 1);
    assert_eq!(
        store.stats.read_calls, reads_before,
        "both old and new records are held"
    );
}

/// A merge frees chunks of gone segments,
/// keeps surviving chunks,
/// and a second preload holds the merged part.
/// What:
///     `preload_after_merge_frees_gone_chunks_and_holds_the_merged_part` preloads a big segment
///     and tiny segments,
/// triggers a tiny-tier merge,
/// then checks freed room and the next preload's reads.
/// Why:
///     A merge removes the input segment files and writes a new segment;
///     the cache must free the gone chunks,
/// keep surviving chunks,
/// and hold what the merge wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(store.heldBytes()).toBe(heldBig); preload(); expect(deltaReadCalls).toBe(1);
/// ```
#[test]
fn preload_after_merge_frees_gone_chunks_and_holds_the_merged_part() {
    let scratch = ScratchDir::new("preload-after-merge");
    let rec_len = Kind::Stat.rec_len();
    let cfg = Config {
        family: 2,
        rec_lens: vec![rec_len],
        key: [9_u8; 32],
        cache_bytes: 1 << 20,
        transient_bytes: 4 << 10,
        merge: true,
        fan_in: 2,
    };
    let mut store = Store::open(scratch.path(), cfg).expect("store opens");
    let mut big_batch: Vec<u8> = Vec::new();
    for idx in 0..1000_u64 {
        let mut rec: Vec<u8> = idx.to_be_bytes().to_vec();
        rec.resize(rec_len, 0xAB);
        big_batch.extend(rec);
    }
    store.save(&[big_batch]).expect("big segment saves");
    assert_eq!(
        store.preload(&[0], 512 << 10).expect("big preload ok"),
        PreloadOutcome::AllHeld
    );
    let held_big = store.held_bytes();
    let mut tiny_a: Vec<u8> = Vec::new();
    for idx in 1000..1010_u64 {
        let mut rec: Vec<u8> = idx.to_be_bytes().to_vec();
        rec.resize(rec_len, 0xAB);
        tiny_a.extend(rec);
    }
    store.save(&[tiny_a]).expect("first tiny segment saves");
    assert_eq!(
        store.preload(&[0], 512 << 10).expect("tiny preload ok"),
        PreloadOutcome::AllHeld
    );
    let held_both = store.held_bytes();
    assert!(held_both > held_big);
    let mut tiny_b: Vec<u8> = Vec::new();
    for idx in 1010..1020_u64 {
        let mut rec: Vec<u8> = idx.to_be_bytes().to_vec();
        rec.resize(rec_len, 0xAB);
        tiny_b.extend(rec);
    }
    store
        .save(&[tiny_b])
        .expect("second tiny segment saves and merges");
    assert_eq!(
        store.segments(),
        2,
        "the big segment survived the tiny-tier merge"
    );
    assert_eq!(
        store.held_bytes(),
        held_big,
        "the gone tiny chunks freed their room and the big chunks stayed"
    );
    let calls_after_merge = store.stats.read_calls;
    let bytes_after_merge = store.stats.read_bytes;
    assert_eq!(
        store.preload(&[0], 512 << 10).expect("merged preload ok"),
        PreloadOutcome::AllHeld
    );
    let delta_calls = store.stats.read_calls - calls_after_merge;
    let delta_bytes = store.stats.read_bytes - bytes_after_merge;
    assert_eq!(
        delta_calls, 1,
        "second preload reads only the merged tiny segment"
    );
    assert!(
        delta_bytes >= (20 * rec_len) as u64,
        "the merged tiny records were read"
    );
    assert!(store.held_bytes() > held_big);
    let reads_before = store.stats.read_calls;
    let mut out_big: Vec<Vec<u8>> = Vec::new();
    store
        .get_until(0, 500, &mut out_big, &mut |recs| return !recs.is_empty())
        .expect("big record lookup ok");
    assert_eq!(out_big.len(), 1);
    let mut out_merged: Vec<Vec<u8>> = Vec::new();
    store
        .get_until(0, 1015, &mut out_merged, &mut |recs| {
            return !recs.is_empty();
        })
        .expect("merged record lookup ok");
    assert_eq!(out_merged.len(), 1);
    assert_eq!(
        store.stats.read_calls, reads_before,
        "big and merged tiny records are held"
    );
}

/// Preload slices stay inside the configured read size and allow lookups between calls.
/// What:
///     `preload_slices_are_bounded_by_the_read_size_with_lookups_between` sets a three-chunk read size,
///     calls preload in a loop with a page lookup after the first slice,
/// and measures each slice's bytes.
/// Why:
///     One call must do a bounded amount of reading and leave the caller free to answer requests between slices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cache.setReadSize(slice); let outcome = cache.preload(); expect(outcome).toBe("moreLeft");
/// while (outcome === "moreLeft") { outcome = cache.preload(); } expect(outcome).toBe("allHeld");
/// ```
#[test]
fn preload_slices_are_bounded_by_the_read_size_with_lookups_between() {
    let scratch = ScratchDir::new("preload-slices");
    let (mut cache, view, clusters, _secret) = seeded_cache(&scratch, 2000, 16 << 20);
    let slice = CHUNK * 3;
    cache.set_read_size(slice);
    let start = cache.store_reads();
    let mut outcome = cache.preload().expect("first slice ok");
    assert_eq!(outcome, PreloadOutcome::MoreLeft);
    let after_first = cache.store_reads();
    assert!(after_first.1 - start.1 > 0);
    assert!(
        after_first.1 - start.1 <= slice as u64,
        "one slice reads at most the configured read size"
    );
    let (between, _) = cache
        .lookup_with_fit(&view[..20], &clusters[..20])
        .expect("lookup between slices ok");
    assert!(between.iter().all(|item| return item.is_some()));
    let mut calls = 1_u32;
    while outcome == PreloadOutcome::MoreLeft {
        let before = cache.store_reads();
        outcome = cache.preload().expect("next slice ok");
        let after = cache.store_reads();
        assert!(
            after.1 - before.1 <= slice as u64,
            "each slice reads at most the configured read size"
        );
        calls += 1;
        assert!(calls < 1000, "preload reached an end");
    }
    assert_eq!(outcome, PreloadOutcome::AllHeld);
    assert!(calls > 2, "the fixture needed several slices");
    let before_final = cache.store_reads();
    let (all, _) = cache
        .lookup_with_fit(&view, &clusters)
        .expect("final lookup ok");
    assert!(
        all.iter()
            .all(|item| return item.is_some_and(|track| return track.measured.is_some()))
    );
    assert_eq!(
        cache.store_reads(),
        before_final,
        "held records read no file"
    );
}

/// An empty store answers all held and a locked cache answers locked without reading.
/// What:
///     `preload_answers_all_held_on_an_empty_store_and_locked_on_a_locked_cache` calls preload
///     on a locked generation and on an unlocked generation with no records.
/// Why:
///     A locked cache has no open store and an empty one is already fully held;
///     callers must tell those apart from more slices left to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(locked.preload()).toBe("locked"); expect(empty.preload()).toBe("allHeld");
/// ```
#[test]
fn preload_answers_all_held_on_an_empty_store_and_locked_on_a_locked_cache() {
    let locked_scratch = ScratchDir::new("preload-locked");
    let mut locked =
        Cache::open(locked_scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("locked cache opens");
    assert_eq!(
        locked.preload().expect("locked preload ok"),
        PreloadOutcome::Locked
    );
    assert_eq!(locked.store_reads(), (0, 0, 0));
    let empty_scratch = ScratchDir::new("preload-empty");
    let secret: Key = [0x44_u8; 32];
    let mut empty =
        Cache::open(empty_scratch.path(), TEST_ID, 16 << 20, 4 << 20).expect("empty cache opens");
    empty
        .unlock(&[], Some(Some(secret)), &mut |_| return None)
        .expect("empty cache unlocks");
    assert_eq!(
        empty.preload().expect("empty preload ok"),
        PreloadOutcome::AllHeld
    );
    assert_eq!(empty.store_reads(), (0, 0, 0));
}

/// Cache-level preload does not raise the cap past the split's measurement share.
/// What:
///     `preload_stops_at_the_split_measure_budget` seeds enough records to exceed the measure share
///     of a small cap but still fit the whole cap,
/// then checks preload reports the budget is full.
/// Why:
///     The total must stay inside `cache_budget::split` and must not touch the gain table's share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = Math.floor(maxMeasure / recLen) + 1; expect(cache.preload()).toBe("budgetFull");
/// ```
#[test]
fn preload_stops_at_the_split_measure_budget() {
    let scratch = ScratchDir::new("preload-split");
    let cap = 64 << 10;
    let split = cache_budget::split(cap);
    let total_budget = split.ids_cache + split.measure_cache + split.sort_floor;
    let min_ids = split.ids_cache.min(64 << 10);
    let max_measure = total_budget - min_ids;
    let rec_len = Kind::Stat.rec_len();
    let rows = max_measure / rec_len + 1;
    let (mut cache, _view, _clusters, _secret) = seeded_cache(&scratch, rows, cap);
    cache.set_read_size(512 << 10);
    let outcome = cache.preload().expect("preload ok");
    assert_eq!(
        outcome,
        PreloadOutcome::BudgetFull,
        "records over the split measure share must not fit the whole cap"
    );
}

/// Opening with a new identity deletes every other identity directory under `measure/`.
#[test]
fn opening_deletes_other_identity_measure_directories() {
    let scratch = ScratchDir::new("identity-dirs");
    let root = scratch.path().join("gen-0000000000000001");
    let key: Key = [7_u8; 32];
    fs::create_dir_all(root.join("measure/old-other")).expect("old identity dir");
    fs::write(root.join("measure/old-other/data"), b"old").expect("old identity data");
    fs::write(root.join("check"), cache_derive::secret_check(&key)).expect("check file");
    let mut cache = Cache::open(&root, TEST_ID, 16 << 20, 4 << 20).expect("cache opens");
    assert!(cache.open_with(key).expect("open with secret"));
    let mine = cache_derive::identity_dir(&key, TEST_ID);
    let names: Vec<String> = fs::read_dir(root.join("measure"))
        .expect("measure dir")
        .flatten()
        .map(|entry| return entry.file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(
        names,
        vec![mine],
        "only the current identity directory remains"
    );
}
