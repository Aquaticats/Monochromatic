//! What one renewal of the locks costs in a large listing:
//! time on the cache's thread,
//! the longest single step,
//! and what is written.
//! Invented rows,
//! no audio.
//! Run by name with `--run-ignored only`.
//!
//! It uses only what the actor had before renewals covered the whole listing,
//! so the same file measures that code.

use std::collections::BTreeMap;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::time::{
    Duration,
    Instant,
    SystemTime,
};

use truepeak_core::{
    GainsOfTracksHeldInMemory,
    KeystoreAnswer,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
};

use super::actor::ActorState;
use super::keystore_retry::{
    RetryClock,
    constant_keystore_source,
};
use super::{
    SharedQueues,
    WakeSender,
};
use crate::peakcache::pages::{
    PageListingChunk,
    PageListingRow,
};

/// The keystore's answer.
const SECRET: [u8; 32] = [0x5E_u8; 32];
/// Tracks of one album folder.
const PER_ALBUM: usize = 12;
/// Albums of one artist folder,
/// which is one page.
const PER_ARTIST: usize = 10;

/// The invented row at `index`:
/// artist folder,
/// album folder,
/// track.
fn row(index: usize) -> PageListingRow {
    let album = index / PER_ALBUM;
    let artist = album / PER_ARTIST;
    let folder = vec![format!("Artist {artist:05}"), format!("Album {album:06}")];
    let name = format!("{:02}.flac", index % PER_ALBUM);
    let path = PathBuf::from("/invented")
        .join(&folder[0])
        .join(&folder[1])
        .join(&name);
    return PageListingRow {
        path,
        listed: PrivacyCacheListed {
            folder,
            name,
            size: 20_000_000 + index as u64 * 37,
            mtime_ns: 1_600_000_000_000_000_123 + index as i128 * 1_000_000_007,
            btime_ns: None,
        },
    };
}

/// Length and time of every file of the cache folder.
fn files(dir: &Path) -> BTreeMap<PathBuf, (u64, SystemTime)> {
    let mut out: BTreeMap<PathBuf, (u64, SystemTime)> = BTreeMap::new();
    let mut stack: Vec<PathBuf> = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        for found in std::fs::read_dir(next).expect("cache folder") {
            let entry = found.expect("entry");
            let meta = entry.metadata().expect("metadata");
            if meta.is_dir() {
                stack.push(entry.path());
            } else {
                out.insert(entry.path(), (meta.len(), meta.modified().expect("time")));
            }
        }
    }
    return out;
}

/// An actor over the cache at `dir`,
/// holding the listing of `rows`,
/// as after one start.
fn start(
    dir: &Path,
    rows: &[usize],
) -> ActorState {
    let mut library =
        PrivacyCacheLibrary::open(dir, crate::peakcache::cache_identity(), 64 << 20, 16 << 20)
            .expect("the cache opens");
    library
        .unlock(&[], KeystoreAnswer::Opened(SECRET), &mut |_| return None)
        .expect("the cache unlocks");
    let shared = Arc::new(SharedQueues::new());
    let wake = WakeSender::from_shared(&shared);
    let mut actor = ActorState::new(
        Some(library),
        constant_keystore_source(KeystoreAnswer::Opened(SECRET)),
        true,
        RetryClock::production(),
        crate::peakcache_events::noop_keystore_notice_sink(),
        wake,
        GainsOfTracksHeldInMemory::new(0),
        0,
    );
    actor.unlocked = true;
    for page in rows.chunks(PER_ALBUM * PER_ARTIST) {
        let listed: Vec<PageListingRow> = page.iter().map(|index| return row(*index)).collect();
        actor.add_page_listing(vec![PageListingChunk {
            identity: format!("folder:{}", listed[0].listed.folder[0]),
            rows: listed,
        }]);
    }
    return actor;
}

/// Run one renewal asked with `paths` and print what it cost.
fn renew(
    label: &str,
    actor: &mut ActorState,
    dir: &Path,
    paths: Vec<PathBuf>,
) {
    let before = files(dir);
    let began = Instant::now();
    actor.start_relock_unit(paths);
    let mut longest: Duration = began.elapsed();
    let mut total: Duration = longest;
    let mut last: Duration = longest;
    let mut steps: usize = 1;
    while actor.relock_wants_work() {
        let step = Instant::now();
        actor.run_relock_slice();
        last = step.elapsed();
        total += last;
        longest = longest.max(last);
        steps += 1;
    }
    let after = files(dir);
    let mut written: usize = 0;
    let mut bytes: u64 = 0;
    for (path, state) in &after {
        if before.get(path) != Some(state) {
            written += 1;
            bytes += state.0;
        }
    }
    let removed = before
        .keys()
        .filter(|path| return !after.contains_key(*path))
        .count();
    eprintln!(
        "SCALE {label}: thread {:.3} s in {steps} steps, longest step {:.3} s, last step {:.3} s, {bytes} bytes in {written} files written, {removed} removed",
        total.as_secs_f64(),
        longest.as_secs_f64(),
        last.as_secs_f64(),
    );
}

/// The renewals at one size.
fn measure(count: usize) {
    let dir = crate::test_scratch::scratch_root()
        .join(format!("relock-scale-{}-{count}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch folder");
    let mut rows: Vec<usize> = (0..count).collect();
    let every = |listed: &[usize]| -> Vec<PathBuf> {
        return listed.iter().map(|index| return row(*index).path).collect();
    };

    let mut actor = start(&dir, &rows);
    renew(
        &format!("{count} first renewal"),
        &mut actor,
        &dir,
        every(&rows),
    );

    // A file far from the first folder, whose records name the unit.
    for (label, index, whole) in [
        ("changed file alone asked", count / 2, false),
        ("every track asked", count / 3, true),
    ] {
        let mut changed = row(index);
        changed.listed.mtime_ns += 5_000_000_000;
        actor.refresh_listings(vec![(changed.path.clone(), Some(changed.listed))]);
        let asked = if whole {
            every(&rows)
        } else {
            vec![changed.path]
        };
        renew(
            &format!("{count} one changed file, {label}"),
            &mut actor,
            &dir,
            asked,
        );
    }
    drop(actor);

    // The next start, one file having gone while the app was closed.
    rows.remove(count * 2 / 3);
    let mut again = start(&dir, &rows);
    renew(
        &format!("{count} start after one file was removed"),
        &mut again,
        &dir,
        every(&rows),
    );
    drop(again);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "a measurement, run by name"]
fn what_a_renewal_costs() {
    let largest: usize = 1_000_000;
    for count in [largest / 10, largest] {
        measure(count);
    }
}
