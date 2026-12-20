//! Page-at-a-time read-path tests for the desktop cache.
//!
//! What:
//! The tests seed one page through the desktop scan and cache actor,
//! then count the record-store reads and single-path lookups the page peek takes.
//! Why:
//! A page whose size+time records fit one read must fill its screen and the rest of the page from one store read,
//! and the page path must never fall back to per-track lookups.

/// Import the controller that walks a folder into a queue.
use crate::controller::Controller;
/// Import the cache handle whose counters the tests read.
use crate::peakcache::CacheHandle;
/// Import the decision type stored for each track and the locked-keystore answer.
use truepeak_core::{
    Decision,
    DecisionKind,
    KeystoreAnswer,
};
/// Import the path types used by the fixture and the queue.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `fn page_fixture(root: &Path, count: usize) -> Vec<PathBuf>` writes one folder page of fake audio files.
/// Why:
///     The page has enough rows to span several store chunks,
///     so a per-track lookup reads more than one page span.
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
    return Decision {
        gain: 0.5,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.8,
        duration_secs: 120.0 + index as f64,
    };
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
///     scans the folder through a controller,
///     and waits until the actor handled the scan's listing events.
/// Why:
///     The actor builds its page listing from the scan before any lookup,
///     and a synchronous stats read is the barrier that proves those listing messages were processed.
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
///     A page that fits one read fills its screen with one store read,
///     scrolling within it reads nothing more,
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
        (1..=3).contains(&screen_reads),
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
    let scroll_path_lookups: u64 = after_scroll.path_lookups - after_screen.path_lookups;
    assert_eq!(
        scroll_path_lookups,
        0,
        "scrolling fell back to single-path lookups"
    );
    // What:     Print the measured read and lookup counts so the test log records before-and-after evidence.
    // Why:      The report quotes this test's measured store reads and proves the path bypassed per-track lookups.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log({ screenReads, scrollReads, screenPathLookups, scrollPathLookups });
    // ```
    println!(
        "page read test: screen_reads={screen_reads}, scroll_reads={scroll_reads}, screen_path_lookups={}, scroll_path_lookups={scroll_path_lookups}",
        after_screen.path_lookups - before.path_lookups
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

/// What:
///     `fn locked_page_lookup_answers_without_measures` opens a fresh store whose keystore answer is `NeedsYou`,
///     scans a small page into the catalog,
///     and looks the page up while the store stays locked.
/// Why:
///     The page lookup that landed after the notice change must not panic when `ensure_unlocked` stays locked,
///     and every row must come back without a cached measure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("locked page lookup answers without measures", () => { ... });
/// ```
#[test]
fn a_page_lookup_while_the_store_is_locked_answers_without_measures_and_does_not_panic() {
    // What:     Build a throwaway root and its cache folder under the test scratch area.
    // Why:      The test writes a small page and a locked store, so nothing may touch real state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = uniqueRoot("locked-page");
    // const cacheDir = root.join("cache");
    // ```
    let root: PathBuf = unique_root("locked-page");
    let cache_dir: PathBuf = root.join("cache");
    // What:     Write fewer tracks than one time lock needs, so only the keystore answer could open the store.
    // Why:      The page lookup must reach the locked path instead of opening the store from folder locks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tracks = pageFixture(root, 3);
    // ```
    let tracks: Vec<PathBuf> = page_fixture(&root, 3);
    // What:     Open the cache actor with a deterministic NeedsYou keystore answer.
    // Why:      This reproduces a store whose OS keystore waits for the person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cache = CacheHandle.openAtWithAnswer(cacheDir, NeedsYou, noopNoticeSink);
    // ```
    let cache: CacheHandle = CacheHandle::open_at_with_answer(
        cache_dir,
        KeystoreAnswer::NeedsYou,
        crate::peakcache_events::noop_keystore_notice_sink(),
    );
    // What:     Build a silent controller and walk the fixture folder so the actor learns its page listing.
    // Why:      The page lookup needs catalog rows and their listing to exercise the page-cluster path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controller = new Controller(() => {}, null, cache.clone());
    // controller.scanRootIntoQueue(root);
    // cache.readStats();
    // ```
    let mut controller: Controller = Controller::new(Box::new(|_update| {}), None, cache.clone());
    controller.scan_root_into_queue(root.clone());
    let _ = cache.read_stats();
    // What:     Look the whole page up as one view through the desktop handle.
    // Why:      The page lookup must answer with no decisions and no panic while the store is locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lookup = cache.lookupPageWithFit(tracks);
    // ```
    let lookup = cache.lookup_page_with_fit(&tracks);
    // What:     Assert the lookup answered per row with no measure and did not claim a whole page.
    // Why:      A false return from `ensure_unlocked` must leave every decision empty rather than reading the closed store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(lookup.decisions.length, tracks.length);
    // assert(lookup.decisions.every((d) => d === null));
    // assert.equal(lookup.wholePage, false);
    // ```
    assert_eq!(lookup.decisions.len(), tracks.len(), "the page lookup answers one slot per row");
    assert!(
        lookup.decisions.iter().all(Option::is_none),
        "a locked store answers no measure for any visible row"
    );
    assert!(!lookup.whole_page, "a locked store claims no whole page fit");
    // What:     Remove the fixture root with its files and locked store.
    // Why:      The test leaves no scratch files behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(root, { recursive: true, force: true });
    // ```
    drop(controller);
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

/// What:
///     `struct FolderLog` records each folder-complete callback's folder and file names during a scan.
/// Why:
///     A test proves the walk reports a folder's own files in natural order before it reports its subfolders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderLog implements BatchListener {
///   events: [string, string[]][] = [];
///   onBatch() {}
///   onFolderComplete(folder, entries) { this.events.push([folder, entries.map((e) => basename(e.path))]); }
/// }
/// ```
struct FolderLog {
    /// Folder path and its sorted file names for each callback in walk order.
    events: Vec<(PathBuf, Vec<String>)>,
}

/// The recording listener receives batches without using them and records completed folders.
impl crate::scan_stream::BatchListener for FolderLog {
    /// What:
    ///     `on_batch` ignores the track batches.
    /// Why:
    ///     This test checks folder completion order,
    ///     not batch announcements.
    fn on_batch(
        &mut self,
        _batch: &[PathBuf],
    ) {
    }

    /// What:
    ///     `on_folder_complete` records the folder path and its own file names in sorted order.
    /// Why:
    ///     The events prove each folder's own files arrive complete before its subfolders.
    fn on_folder_complete(
        &mut self,
        folder: &Path,
        entries: &[crate::scan_stream::FolderEntry],
    ) {
        let mut names: Vec<String> = Vec::with_capacity(entries.len());
        for entry in entries {
            names.push(
                entry
                    .path
                    .file_name()
                    .map_or_else(String::new, |name| return name.to_string_lossy().into_owned()),
            );
        }
        self.events.push((folder.to_path_buf(), names));
    }
}

/// What:
///     The folder-complete callback reports a folder's own files (in natural order) before its subfolders' files,
///     and the page listing groups those files into their canonical page identities.
/// Why:
///     Page clusters depend on each folder's own files being complete before its subfolders and on walk order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("folders report own files before subfolders", () => { ... });
/// ```
#[test]
fn folders_report_own_files_before_subfolders_and_group_into_pages() {
    // What:     Create a throwaway root with loose files, one artist folder, and one album subfolder.
    // Why:      The tree exercises root letter pages, a folder page, and nested folder completion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = uniqueRoot("folders");
    // ```
    let root: PathBuf = unique_root("folders");
    std::fs::create_dir_all(root.join("Artist").join("Album")).expect("folders are created");
    for path in [
        root.join("loose.flac"),
        root.join("Artist").join("Track 10.flac"),
        root.join("Artist").join("Track 2.flac"),
        root.join("Artist").join("Album").join("deep.flac"),
    ] {
        std::fs::write(path, b"x").expect("fixture file is written");
    }
    // What:     Run the scan with the recording listener.
    // Why:      The recorded events show the walk's folder-complete order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = new FolderLog();
    // scanStreaming(root, Number.MAX_SAFE_INTEGER, log);
    // ```
    let mut log = FolderLog {
        events: Vec::new(),
    };
    let _tracks = crate::scan_stream::scan_streaming(&root, usize::MAX, &mut log);
    // What:     Check the folder order: root own files, Artist own files, then Artist/Album files.
    // Why:      A folder is complete for clustering once its own files are listed, before its subfolders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(log.events.map(([folder, names]) => [relative(folder), names]), [
    //   ["", ["loose.flac"]],
    //   ["Artist", ["Track 2.flac", "Track 10.flac"]],
    //   ["Artist/Album", ["deep.flac"]],
    // ]);
    // ```
    assert_eq!(log.events.len(), 3, "one folder-complete event per directory");
    assert_eq!(log.events[0].1, vec!["loose.flac".to_string()]);
    assert_eq!(
        log.events[1].1,
        vec!["Track 2.flac".to_string(), "Track 10.flac".to_string()]
    );
    assert_eq!(log.events[2].1, vec!["deep.flac".to_string()]);
    // What:     Convert the first folder's entries into page chunks and check the loose file's page identity.
    // Why:      Root-level loose files split into letter pages while subfolder files join their top folder page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootChunks = pageListingChunksForFolder(root, &root, rootEntries);
    // assert.equal(rootChunks[0].identity, "root:L");
    // ```
    let mut folder_entries: Vec<crate::scan_stream::FolderEntry> = Vec::new();
    for entry in log.events[0].1.iter() {
        let path = root.join(entry);
        let meta = std::fs::metadata(&path).expect("fixture metadata readable");
        let modified = meta.modified().expect("fixture modified time readable");
        folder_entries.push(crate::scan_stream::FolderEntry {
            path,
            size: meta.len(),
            mtime_ns: crate::peakcache::system_time_ns(modified),
            btime_ns: None,
        });
    }
    let root_chunks =
        crate::peakcache::pages::page_listing_chunks_for_folder(&root, &root, &folder_entries);
    assert_eq!(root_chunks.len(), 1, "one loose file forms one letter page chunk");
    assert_eq!(root_chunks[0].identity, "root:L");
    // What:     Remove the fixture tree after the assertions.
    // Why:      The test leaves no scratch files behind.
    let _ = std::fs::remove_dir_all(&root);
}

/// What:
///     A walk reports each finished folder for a time-lock attempt,
///     except a folder holding no own files and only one subfolder.
/// Why:
///     The design skips pass-through folders because their subtree locks equal the child's records,
///     and the walk must count only the folders whose locks it really tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("the walk skips a single-subfolder folder's locks", () => { ... });
/// ```
#[test]
fn the_walk_skips_a_folder_that_holds_only_one_subfolder_when_trying_locks() {
    // What:     Build a throwaway root and cache folder under the test scratch area.
    // Why:      The fixture writes tracks and a cache store that must not touch real state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = uniqueRoot("skip-locks"); const cacheDir = root.join("cache");
    // ```
    let root: PathBuf = unique_root("skip-locks");
    let cache_dir: PathBuf = root.join("cache");
    // What:     Put nine tracks under root/Artist/Album so Album has a lock and Artist is a pass-through folder.
    // Why:      Nine is enough for a subfolder lock (the minimum is eight),
    //           while Artist holds no own files and only the Album child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const album = root.join("Artist/Album"); mkdirSync(album, { recursive: true });
    // for (let i = 0; i < 9; i++) writeFileSync(album.join(`track_${i}.flac`), Buffer.from([i]));
    // ```
    let album: PathBuf = root.join("Artist").join("Album");
    std::fs::create_dir_all(&album).expect("the album folder is created");
    for index in 0..9_usize {
        std::fs::write(album.join(format!("track_{index}.flac")), vec![index as u8])
            .expect("the fixture track is written");
    }
    // What:     Scan the tree through a controller and wait for the actor's listing messages.
    // Why:      The walk queues one lock attempt per finished folder that is not skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [, cache] = scanWithCache(root, cacheDir);
    // ```
    let (_controller, cache) = scan_with_cache(&root, &cache_dir);
    // What:     Read the actor's lock-attempt counter after the scan barrier.
    // Why:      Only the root and Album should be tried; Artist must be skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stats = cache.readStats();
    // ```
    let stats = cache.read_stats();
    // What:     Print the measured count so the test log carries the evidence.
    // Why:      The report quotes the walk's measured attempts and the skipped folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log({ attempts: stats.folderLockAttempts });
    // ```
    println!(
        "lock attempt test: folder_lock_attempts={}",
        stats.folder_lock_attempts
    );
    // What:     Assert the root and Album were tried and the pass-through Artist was not.
    // Why:      Three finished folders exist; without the skip the count would be three.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(stats.folderLockAttempts, 2);
    // ```
    assert_eq!(
        stats.folder_lock_attempts, 2,
        "expected the root and Album lock attempts, skipping the pass-through Artist folder"
    );
    // What:     Remove the fixture root with its files and cache store.
    // Why:      The test leaves no scratch files behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(root, { recursive: true, force: true });
    // ```
    let _ = std::fs::remove_dir_all(&root);
}

/// What:
///     `fn generation_dir_count(dir: &Path) -> usize` counts the `gen-` folders under one cache root.
/// Why:
///     The test checks that no second generation starts while the listing still reports folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const generationDirCount = (dir: string): number => readdirSync(dir).filter((n) => n.startsWith("gen-")).length;
/// ```
fn generation_dir_count(dir: &Path) -> usize {
    let mut count: usize = 0;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with("gen-") {
            count += 1;
        }
    }
    return count;
}

/// What:
///     A lookup during listing does not start a new generation,
///     while the listing's finished fallback starts one when no lock or keystore opens the old store.
/// Why:
///     The design forbids a new generation before the listing has tried every folder's locks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("a listing starts no new generation before its locks are tried", () => { ... });
/// ```
#[test]
fn a_listing_starts_no_new_generation_before_its_locks_were_tried() {
    // What:     Create a throwaway root with one album track and a cache folder.
    // Why:      The test seeds a store under a secret the test keystore does not hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = uniqueRoot("listing-generation"); const cacheDir = root.join("cache");
    // ```
    let root: PathBuf = unique_root("listing-generation");
    let cache_dir: PathBuf = root.join("cache");
    let album: PathBuf = root.join("Album");
    std::fs::create_dir_all(&album).expect("the album folder is created");
    let track: PathBuf = album.join("one.flac");
    std::fs::write(&track, b"data").expect("the fixture track is written");
    // What:     Build the one listing row the catalog will hold for this track.
    // Why:      The actor's fallback view uses the same row to decide whether a new generation starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = { folder: ["Album"], name: "one.flac", size: 4, mtimeNs, btimeNs };
    // ```
    let meta = std::fs::metadata(&track).expect("the fixture metadata is readable");
    let modified = meta.modified().expect("the fixture has a modified time");
    let listed = truepeak_core::PrivacyCacheListed {
        folder: vec!["Album".to_string()],
        name: "one.flac".to_string(),
        size: meta.len(),
        mtime_ns: crate::peakcache::system_time_ns(modified),
        btime_ns: meta.created().ok().map(crate::peakcache::system_time_ns),
    };
    // What:     Seed generation one with a secret different from the handle's test keystore secret.
    // Why:      The keystore then cannot open the store, so only the listing fallback could start generation two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lib = PrivacyCacheLibrary.open(cacheDir, identity, 16 << 20, 4 << 20);
    // lib.unlock([listed], KeystoreAnswer.Opened([0x33; 32]), () => null);
    // ```
    let mut seeded = truepeak_core::PrivacyCacheLibrary::open(
        &cache_dir,
        crate::peakcache::cache_identity(),
        16 << 20,
        4 << 20,
    )
    .expect("the seeded store opens");
    let opened = seeded
        .unlock(
            std::slice::from_ref(&listed),
            truepeak_core::KeystoreAnswer::Opened([0x33_u8; 32]),
            &mut |_| return None,
        )
        .expect("the seeded generation opens");
    assert_eq!(opened.opened, truepeak_core::PrivacyCacheOpened::Keystore);
    drop(seeded);
    assert_eq!(generation_dir_count(&cache_dir), 1, "one seeded generation exists");
    // What:     Open the actor and report one finished folder in an active listing.
    // Why:      The lookup below happens while the listing is still open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cache = CacheHandle.openAt(cacheDir); cache.beginListing(); cache.addPageListing([chunk]);
    // ```
    let cache: CacheHandle = CacheHandle::open_at(cache_dir.clone());
    cache.begin_listing();
    cache.add_page_listing(vec![crate::peakcache::pages::PageListingChunk {
        identity: "folder:Album".to_string(),
        rows: vec![crate::peakcache::pages::PageListingRow {
            path: track.clone(),
            listed,
        }],
    }]);
    // What:     Look the row up during listing and check no second generation appeared.
    // Why:      A lookup must return no decision and must not open a new store before the listing ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lookup = cache.lookupPageWithFit([track]);
    // assert(lookup.decisions[0] === null); assert(generationDirCount(cacheDir) === 1);
    // ```
    let lookup = cache.lookup_page_with_fit(std::slice::from_ref(&track));
    assert!(lookup.decisions.first().is_some_and(Option::is_none));
    assert_eq!(
        generation_dir_count(&cache_dir),
        1,
        "a lookup during listing started a new generation"
    );
    // What:     Close the listing and check the fallback starts the second generation only now.
    // Why:      All folder locks were tried before this point, so a new store is allowed here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cache.finishListing(); assert(generationDirCount(cacheDir) === 2);
    // ```
    cache.finish_listing();
    assert_eq!(
        generation_dir_count(&cache_dir),
        2,
        "the finished listing's fallback started a new generation beside the old store"
    );
    // What:     Remove the fixture root with its files and cache store.
    // Why:      The test leaves no scratch files behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(root, { recursive: true, force: true });
    // ```
    let _ = std::fs::remove_dir_all(&root);
}
