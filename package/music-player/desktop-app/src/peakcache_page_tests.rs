//! Page-at-a-time read-path tests for the desktop cache.
//!
//! What:
//! The tests seed one page through the desktop scan and cache actor,
//! then count the record-store reads and single-path lookups the page peek takes.
//! Why:
//! A page whose size+time records fit one read must fill its screen and the rest of the page from one
//! store read, and the page path must never fall back to per-track lookups.

/// Import the controller that walks a folder into a queue.
use crate::controller::Controller;
/// Import the cache handle whose counters the tests read.
use crate::peakcache::CacheHandle;
/// Import the decision type stored for each track.
use truepeak_core::{
    Decision,
    DecisionKind,
};
/// Import the path types used by the fixture and the queue.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `fn page_fixture(root: &Path, count: usize) -> Vec<PathBuf>` writes one folder page of fake audio files.
/// Why:
///     The page has enough rows to span several store chunks, so a per-track lookup reads more than one page span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pageFixture = (root: string, count: number): string[] => Array.from({ length: count }, (_, i) => root + `/Album/Track ${i}.flac`);
/// ```
fn page_fixture(
    root: &Path,
    count: usize,
) -> Vec<PathBuf> {
    // What:     Create the page's single album folder before writing rows into it.
    // Why:      The walk sees one top-level folder, which pagination groups as one folder page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(`${root}/Album`, { recursive: true });
    // ```
    std::fs::create_dir_all(root.join("Album")).expect("the fixture album folder is created");
    // What:     Collect each written track path in queue order, one per requested row.
    // Why:      The caller peeks slices of this list and checks the same paths came back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tracks: string[] = [];
    // ```
    let mut tracks: Vec<PathBuf> = Vec::with_capacity(count);
    // What:     Write `count` files whose sizes differ so every row has its own content ID.
    // Why:      Equal content IDs would let a row hit a measurement from another row instead of its own record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < count; i++) {
    //   const path = `${root}/Album/Track ${i}.flac`;
    //   writeFileSync(path, Buffer.alloc(64 + i));
    //   tracks.push(path);
    // }
    // ```
    for index in 0..count {
        let path: PathBuf = root.join("Album").join(format!("Track {index:03}.flac"));
        // What:     Write `64 + index` bytes of fake audio; the raw-content fallback accepts any bytes.
        // Why:      Unique lengths make the content IDs distinct with no codec fixture needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(path, Buffer.alloc(64 + index));
        // ```
        std::fs::write(&path, vec![(index % 251) as u8; 64 + index])
            .expect("the fixture track is written");
        tracks.push(path);
    }
    return tracks;
}

/// What:
///     `fn sample_decision(index: usize) -> Decision` builds one exact decision unique to a row.
/// Why:
///     A cached exact decision makes the peek show its peak without probing a file header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sampleDecision = (index: number): Decision => ({ kind: "fullScanExact", gain: 0.5, measuredPeak: 0.8, durationSecs: 120 + index });
/// ```
fn sample_decision(index: usize) -> Decision {
    // What:     Build an exact full-scan decision whose duration names the row.
    // Why:      The duration proves each reported measure belongs to the path it was paired with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: "fullScanExact", gain: 0.5, measuredPeak: 0.8, durationSecs: 120 + index };
    // ```
    Decision {
        gain: 0.5,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.8,
        duration_secs: 120.0 + index as f64,
    }
}

/// What:
///     `fn unique_root(tag: &str) -> PathBuf` names a fresh scratch folder for one test run.
/// Why:
///     Each run needs a disposable library and cache folder that cannot collide with another test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const uniqueRoot = (tag: string): string => `${scratchRoot()}/mp-page-${pid}-${Date.now()}-${tag}`;
/// ```
fn unique_root(tag: &str) -> PathBuf {
    // What:     Read the clock in nanoseconds for a collision-free suffix.
    // Why:      Tests run in parallel and may share a process id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nanos = Date.now() * 1_000_000;
    // ```
    let nanos: u128 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| return elapsed.as_nanos());
    // What:     Join the per-run name under the test scratch root and return it.
    // Why:      Nothing is written outside the build directory's scratch area.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${scratchRoot()}/mp-page-${pid}-${nanos}-${tag}`;
    // ```
    return crate::test_scratch::scratch_root().join(format!(
        "mp-page-{}-{nanos}-{tag}",
        std::process::id()
    ));
}

/// What:
///     `fn scan_with_cache(root: &Path, cache_dir: &Path) -> (Controller, CacheHandle)` opens the cache,
///     scans the folder through a controller, and waits until the actor handled the scan's listing events.
/// Why:
///     The actor builds its page listing from the scan before any lookup, and a synchronous stats read is the
///     barrier that proves those listing messages were processed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scanWithCache = (root: string, cacheDir: string) => {
///   const cache = openAt(cacheDir);
///   const controller = new Controller(() => {}, null, cache);
///   controller.scanRootIntoQueue(root);
///   cache.readStats();
///   return [controller, cache];
/// };
/// ```
fn scan_with_cache(
    root: &Path,
    cache_dir: &Path,
) -> (Controller, CacheHandle) {
    // What:     Open a cache actor backed by the throwaway folder with the deterministic test secret.
    // Why:      Reopening the same folder under the same test secret reads the same store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cache = CacheHandle.openAt(cacheDir);
    // ```
    let cache: CacheHandle = CacheHandle::open_at(cache_dir.to_path_buf());
    // What:     Build a silent controller that owns no audio output and uses this cache handle.
    // Why:      `scan_root_into_queue` lives on the controller and sends its folder listing to the cache actor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controller = new Controller(() => {}, null, cache.clone());
    // ```
    let mut controller: Controller = Controller::new(Box::new(|_update| {}), None, cache.clone());
    // What:     Walk the root into the queue, which reports each folder's own files to the cache actor.
    // Why:      The page listing and its clusters come from this scan, not from per-path stats at lookup time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.scanIntoQueue(root);
    // ```
    controller.scan_root_into_queue(root.to_path_buf());
    // What:     Read the stats once to wait until the actor processed every queued scan message.
    // Why:      The read queue is first-in first-out, so this reply proves the listing events landed before lookups.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cache.readStats();
    // ```
    let _ = cache.read_stats();
    return (controller, cache);
}

/// What:
///     A page that fits one read fills its screen with one store read, scrolling within it reads nothing more,
///     and no single-path lookup runs on that path.
/// Why:
///     This is the desktop half of the cache design's page-at-a-time read path (DESIGN section 3 step 5 and 3a).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("a page fills its screen from one read", () => { ... });
/// ```
#[test]
fn a_page_that_fits_one_read_fills_its_screen_and_scrolls_for_free() {
    // What:     Make a throwaway root and its cache folder under the test scratch area.
    // Why:      The test writes hundreds of files and a cache store, so neither may touch real state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = uniqueRoot("one-read");
    // const cacheDir = root.join("cache");
    // ```
    let root: PathBuf = unique_root("one-read");
    // What:     Put the encrypted cache beside the fixture root inside the same scratch folder.
    // Why:      One cleanup at the end removes both the files and the store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cacheDir = root.join("cache");
    // ```
    let cache_dir: PathBuf = root.join("cache");
    // What:     Write 300 tracks into one folder page; their records span several chunks but fit 512 KiB.
    // Why:      Fewer than one chunk would hide a per-track lookup, while 300 rows expose the chunk reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tracks = pageFixture(root, 300);
    // ```
    let tracks: Vec<PathBuf> = page_fixture(&root, 300);

    // What:     First open: scan the root so the actor learns the page listing, then seed every row's decision.
    // Why:      The seeded records must use the page's own clusters, which the scan establishes before the writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let [firstController, firstCache] = scanWithCache(root, cacheDir);
    // ```
    let (first_controller, first_cache) = scan_with_cache(&root, &cache_dir);
    // What:     Queue one exact decision per track in queue order.
    // Why:      A page lookup finds every row's measurement in its size+time record with no header probe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tracks.forEach((path, i) => firstCache.upsertPath(path, sampleDecision(i)));
    // ```
    for (index, path) in tracks.iter().enumerate() {
        first_cache.upsert_path(path, sample_decision(index));
    }
    // What:     Flush the queued writes before closing the first actor.
    // Why:      The reopen must read one immutable saved segment holding all 300 rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // firstCache.flush();
    // ```
    first_cache.flush();
    // What:     Drop the first controller and handle so its actor thread can finish with the store.
    // Why:      A cold reopen starts with empty chunk caches and fresh counters for the read test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // firstController = null; firstCache = null;
    // ```
    drop(first_controller);
    drop(first_cache);

    // What:     Second open: scan the same root again so this actor builds the same page listing.
    // Why:      The counted lookup runs against a fresh actor with an empty chunk cache and a new page catalog.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [secondController, cache] = scanWithCache(root, cacheDir);
    // ```
    let (_second_controller, cache) = scan_with_cache(&root, &cache_dir);
    // What:     Snapshot the counters before the page lookup.
    // Why:      Subtracting this snapshot prices exactly the screen lookup and the scroll that follows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = cache.readStats();
    // ```
    let before = cache.read_stats();
    // What:     Split the page into a 20-row screen and the rows below it.
    // Why:      The first call fills the screen; the second models scrolling down through the same page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const screen = tracks.slice(0, 20);
    // const rest = tracks.slice(20);
    // ```
    let screen: &[PathBuf] = &tracks[..20];
    let rest: &[PathBuf] = &tracks[20..];

    // What:     Peek the screen rows through the desktop's bulk peek, which must look the page up as one view.
    // Why:      A fill from one read is the screen's whole cost, and every row must carry its cached exact peak.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const peeked = peekMeasures(screen, cache);
    // ```
    let peeked = crate::measure_peek::peek_measures(screen, &cache);
    // What:     Check that every screen row received its own exact measure and peak.
    // Why:      A one-read fill still has to deliver every row's true peak, not just an empty placeholder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // peeked.forEach(([path, measure], i) => assert(measure.peakExact && measure.durationSecs === 120 + i));
    // ```
    assert_eq!(peeked.len(), screen.len(), "the peek returns one measure per screen row");
    for (index, (path, measure)) in peeked.iter().enumerate() {
        assert_eq!(path, &screen[index], "the peek keeps queue order");
        assert_eq!(
            measure.duration_secs,
            Some(120.0 + index as f64),
            "row {index} carried another row's measure"
        );
        assert!(measure.peak_exact, "row {index} has an exact peak");
        assert!(measure.peak_dbtp.is_some(), "row {index} has a peak value");
    }
    // What:     Read the counters after the screen lookup.
    // Why:      The delta gives the store reads and single-path lookups that filling the screen cost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterScreen = cache.readStats();
    // ```
    let after_screen = cache.read_stats();
    // What:     Sum the read-call delta of the screen lookup.
    // Why:      The design allows the index chunk reads plus one data read for the whole page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const screenReads = afterScreen.storeReads[0] - before.storeReads[0];
    // ```
    let screen_reads: u64 = after_screen.store_reads.0 - before.store_reads.0;
    // What:     Assert the page came in with at most the index read and one data span read.
    // Why:      Per-track lookups read each track's own span and blow past this bound at 300 rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(screenReads <= 3, `the screen cost ${screenReads} reads`);
    // ```
    assert!(
        screen_reads >= 1 && screen_reads <= 3,
        "the screen cost {screen_reads} store reads; expected the index chunks and one page read"
    );
    // What:     Assert the screen path took no single-path lookup.
    // Why:      The requirement names the per-track path explicitly, even when chunk caching keeps reads low.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(afterScreen.pathLookups - before.pathLookups, 0);
    // ```
    assert_eq!(
        after_screen.path_lookups - before.path_lookups,
        0,
        "the page lookup fell back to single-path lookups"
    );

    // What:     Peek the rest of the same page as a model scrolls down it.
    // Why:      The page's records were already brought in by the screen's one read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scrolled = peekMeasures(rest, cache);
    // ```
    let scrolled = crate::measure_peek::peek_measures(rest, &cache);
    // What:     Check every scrolled row received its cached measure too.
    // Why:      Reading nothing more must not mean returning blanks for the rest of the page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scrolled.forEach(([path, measure], i) => assert(measure.peakExact && measure.durationSecs === 140 + i));
    // ```
    assert_eq!(scrolled.len(), rest.len(), "the scroll peek returns every remaining row");
    for (index, (path, measure)) in scrolled.iter().enumerate() {
        assert_eq!(path, &rest[index], "the scroll peek keeps queue order");
        assert_eq!(
            measure.duration_secs,
            Some(120.0 + (index + screen.len()) as f64),
            "scrolled row {index} carried another row's measure"
        );
        assert!(measure.peak_exact, "scrolled row {index} has an exact peak");
    }
    // What:     Read the counters after scrolling and require zero further store reads.
    // Why:      The design says scrolling within a page whose records fit one read reads nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterScroll = cache.readStats();
    // assert.equal(afterScroll.storeReads[0] - afterScreen.storeReads[0], 0);
    // ```
    let after_scroll = cache.read_stats();
    // What:     Compute the read-call delta of the scroll peek.
    // Why:      A cached chunk read shows up here as a nonzero delta.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scrollReads = afterScroll.storeReads[0] - afterScreen.storeReads[0];
    // ```
    let scroll_reads: u64 = after_scroll.store_reads.0 - after_screen.store_reads.0;
    // What:     Assert scrolling read nothing and took no single-path lookup.
    // Why:      Both halves of the requirement cover the same path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(scrollReads, 0);
    // assert.equal(afterScroll.pathLookups - afterScreen.pathLookups, 0);
    // ```
    assert_eq!(scroll_reads, 0, "scrolling within the page took {scroll_reads} store reads");
    assert_eq!(
        after_scroll.path_lookups - after_screen.path_lookups,
        0,
        "scrolling fell back to single-path lookups"
    );

    // What:     Remove the fixture root with both files and cache store.
    // Why:      The test leaves no scratch files behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(root, { recursive: true, force: true });
    // ```
    let _ = std::fs::remove_dir_all(&root);
}
