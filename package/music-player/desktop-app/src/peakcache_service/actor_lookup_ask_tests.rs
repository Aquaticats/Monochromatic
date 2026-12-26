//! Tests for the quiet keystore ask a lookup starts when the store is still closed.
//!
//! What:
//! The test seeds an encrypted generation,
//! finishes a listing whose stored keystore answer leaves the store waiting for the person,
//! and then looks a track up while the next quiet keystore call stays held open.
//! Why:
//! no keystore call may block the cache actor thread,
//! so a lookup must answer without measures while the ask is still out.

/// Import the shared-ownership reference counter used by the scripted keystore closure.
/// What:
///     `Arc` is an atomically reference-counted shared owner,
///     with the sibling `Rc` that is not thread-safe.
/// Why:
///     the test and the worker thread both hold the call counter and the held flag,
///     so `Arc` beats `Rc` because these values cross thread boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared values are passed by reference to a worker closure.
/// ```
use std::sync::Arc;
/// Import the two-party barrier that releases the held keystore call.
/// What:
///     `Barrier` makes threads wait until a named count of them arrives,
///     with the sibling `Condvar` that needs a mutex beside it.
/// Why:
///     the test and the scripted keystore closure meet at one barrier to release the held call,
///     and a barrier is shareable across threads without a lock variable in test state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // SharedArrayBuffer Atomics.wait is the closest primitive.
/// ```
use std::sync::Barrier;
/// Import the atomic counter and boolean types the test uses across threads.
/// What:
///     `AtomicUsize` and `AtomicBool` are thread-safe cells that need no lock around each read or update,
///     with the siblings `Cell` and `RefCell` that are single-threaded only.
/// Why:
///     the scripted keystore worker and the test read and update the call count and held flag directly,
///     so the atomics beat `Cell` because the values cross threads without a mutex.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // SharedArrayBuffer and Atomics stand in for cross-thread cells.
/// ```
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
/// Import the bounded one-shot channel used to signal and carry the held call and lookup result.
/// What:
///     `std::sync::mpsc` is Rust's multi-producer,
///     single-consumer channel module.
///     `Sender` and `Receiver` move values between threads;
///     `sync_channel` bounds buffering.
/// Why:
///     `mpsc::channel` lets the scripted keystore signal the test that the held call started and lets the test release it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from "node:worker_threads";
/// ```
use std::sync::mpsc;
/// Import Rust's OS thread handle and spawn function.
/// What:
///     `std::thread::spawn` starts an OS thread and returns a `JoinHandle`.
/// Why:
///     the test runs its lookup on a thread so it can bound how long the lookup takes to answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from "node:worker_threads";
/// ```
use std::thread;
/// Import duration and system-time types for timeouts and unique fixture names.
/// What:
///     `Duration` is a span of time and `SystemTime`/`UNIX_EPOCH` form wall-clock timestamps.
///     Siblings are `Instant` for monotonic spans.
/// Why:
///     the test bounds channel waits with `Duration` and builds a unique fixture name from wall time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() and setTimeout numbers are the JS analogues.
/// ```
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// Import the scripted quiet keystore source and manual retry clock.
/// What:
///     `KeystoreSource` supplies quiet keystore answers from a test closure and `RetryClock` is the test-movable clock.
/// Why:
///     the test must hold one quiet call open without touching this machine's real keyring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeystoreSource, RetryClock } from "./keystore_retry";
/// ```
use super::super::keystore_retry::{
    KeystoreSource,
    RetryClock,
};
/// Import the cache handle type the test drives from its own thread.
/// What:
///     `CacheHandle` is the cloneable sender pair to the cache actor under test.
/// Why:
///     the test performs lookups and listing steps through the same handle production uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheHandle } from "../peakcache_handle";
/// ```
use crate::peakcache::CacheHandle;
/// Import the keystore answer and cache listing types shared with the cache crate.
/// What:
///     `KeystoreAnswer` is the four-way keystore outcome and `PrivacyCacheLibrary`/`PrivacyCacheOpened`/`PrivacyCacheListed`
///     are the encrypted store and its listing row record.
/// Why:
///     the test seeds a real encrypted store and scripts the same answer types the actor handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeystoreAnswer, PrivacyCacheListed, PrivacyCacheLibrary } from "truepeak-core";
/// ```
use truepeak_core::{
    KeystoreAnswer,
    KeystoreNoticeEvent,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    PrivacyCacheOpened,
};

/// What:
///     `SEED_SECRET` is the 32-byte secret the test seals its seeded cache generation with.
/// Why:
///     the held keystore answer returns this secret so the test store opens without the host keyring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEED_SECRET = new Uint8Array(32).fill(0x33);
/// ```
const SEED_SECRET: [u8; 32] = [0x33_u8; 32];

/// What:
///     `fixture_root` names a fresh scratch folder for this test.
/// Why:
///     the test writes its own cache folder and track files and never touches real state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureRoot = (tag: string) => join(scratchRoot(), `mp-lookup-ask-${pid}-${Date.now()}-${tag}`);
/// ```
fn fixture_root(tag: &str) -> std::path::PathBuf {
    // What:     Read the clock in nanoseconds for a collision-free suffix.
    // Why:      Parallel test processes under the same pid can run at the same moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nanos = Date.now() * 1_000_000;
    // ```
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after the Unix epoch")
        .as_nanos();
    // What:     Join the per-run name under the test scratch root. Tail expression.
    // Why:      Every fixture path stays inside the build's disposable scratch area.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${scratchRoot()}/mp-lookup-ask-${process.pid}-${nanos}-${tag}`;
    // ```
    return crate::test_scratch::scratch_root().join(format!(
        "mp-lookup-ask-{}-{nanos}-{tag}",
        std::process::id()
    ));
}

/// What:
///     `listed_row` builds the catalog row for one fixture track inside the album folder.
/// Why:
///     the seeded generation and the actor's page catalog must carry the same size and times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listedRow = (folder: string, path: string): PrivacyCacheListed => ({ ... });
/// ```
fn listed_row(
    folder: &str,
    path: &std::path::Path,
) -> PrivacyCacheListed {
    // What:     Read the fixture file's metadata from disk.
    // Why:      The listing record must match the file the lookup later stats.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const meta = statSync(path);
    // ```
    let meta = std::fs::metadata(path).expect("the fixture metadata is readable");
    // What:     Read the file's modification time.
    // Why:      The row keeps its mtime in nanoseconds like the production listing does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const modified = meta.mtime;
    // ```
    let modified = meta.modified().expect("the fixture has a modified time");
    // What:     Read the file name as an owned string.
    // Why:      The listing record stores the name without its folder path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = basename(path);
    // ```
    let name = path
        .file_name()
        .expect("the fixture file has a name")
        .to_string_lossy()
        .into_owned();
    // What:     Build the listing row from the folder name, file name, size and times. Tail expression.
    // Why:      The cache seed and the actor derive the same page clusters from this row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { folder: [folder], name, size: meta.size, mtimeNs: ..., btimeNs: ... };
    // ```
    return PrivacyCacheListed {
        folder: vec![folder.to_string()],
        name,
        size: meta.len(),
        mtime_ns: crate::peakcache::system_time_ns(modified),
        btime_ns: meta.created().ok().map(crate::peakcache::system_time_ns),
    };
}

/// What:
///     `seed_generation` writes generation one sealed under `SEED_SECRET` with one exact measurement.
/// Why:
///     the lookup after the held answer opens the store must find a measurement that proves it opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seedGeneration = (cacheDir: string, row: PrivacyCacheListed) => { ... };
/// ```
fn seed_generation(
    cache_dir: &std::path::Path,
    row: &PrivacyCacheListed,
) {
    // What:     Open the encrypted library directly to seed a saved generation.
    // Why:      The test controls the generation's secret and rows without going through the actor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const library = PrivacyCacheLibrary.open(cacheDir, identity, 16 << 20, 4 << 20);
    // ```
    let mut library = PrivacyCacheLibrary::open(
        cache_dir,
        crate::peakcache::cache_identity(),
        16 << 20,
        4 << 20,
    )
    .expect("the seeded cache generation opens");
    // What:     Build the one-row view the unlock and write call use.
    // Why:      The seeded measurement must use the same row the actor's catalog later lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = [row];
    // ```
    let rows = [row.clone()];
    // What:     Unlock the generation with the test secret and no Opus lock content.
    // Why:      The test-seeded store is sealed by the keystore secret alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.unlock(rows, { kind: "opened", secret: SEED_SECRET }, () => null);
    // ```
    let unlocked = library
        .unlock(&rows, KeystoreAnswer::Opened(SEED_SECRET), &mut |_| {
            return None;
        })
        .expect("the seeded cache unlocks with its secret");
    // What:     Check the store really opened from the seeded secret.
    // Why:      A failed seed would make the later lookup assertion meaningless.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(unlocked.opened, "keystore");
    // ```
    assert_eq!(
        unlocked.opened,
        PrivacyCacheOpened::Keystore,
        "the seeded generation opened from its secret"
    );
    // What:     Derive the page clusters for the one seeded row.
    // Why:      The measurement's stat record must use the same cluster the later lookup derives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clusters = library.clusters(rows);
    // ```
    let clusters = library.clusters(&rows);
    // What:     Write one exact measurement into the seeded generation.
    // Why:      A lookup after the held answer opens the store can then return this decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.putMeasurement(rows, clusters, 0, contentId, decision, 0);
    // ```
    library.put_measurement(
        &rows,
        &clusters,
        0,
        0x4242_u128,
        truepeak_core::Decision {
            gain: 0.5,
            kind: truepeak_core::DecisionKind::FullScanExact,
            measured_peak: 0.8,
            duration_secs: 120.0,
        },
        0,
    );
    // What:     Save the seeded generation to disk.
    // Why:      The actor opens its library from the cache folder on another thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.save();
    // ```
    library.save().expect("the seeded generation is saved");
}

/// What:
///     `single_page_chunk` wraps one catalog row in the folder chunk the listing reports.
/// Why:
///     finishing a listing reads its fallback view from the page catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const singlePageChunk = (path: string, listed: PrivacyCacheListed) => [{ identity: "folder:Album", rows: [{ path, listed }] }];
/// ```
fn single_page_chunk(
    path: std::path::PathBuf,
    listed: PrivacyCacheListed,
) -> Vec<crate::peakcache::pages::PageListingChunk> {
    // What:     Build the page row from the track path and its listing. Tail expression through vec.
    // Why:      The chunk carries the exact path and listing the actor stores in its catalog.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [{ identity: "folder:Album", rows: [{ path, listed }] }];
    // ```
    return vec![crate::peakcache::pages::PageListingChunk {
        identity: "folder:Album".to_string(),
        rows: vec![crate::peakcache::pages::PageListingRow {
            path,
            listed,
        }],
    }];
}

/// What:
///     `a_lookup_returns_without_measures_while_the_quiet_keystore_call_is_still_out` proves the lookup path asks off the
///     actor thread and answers at once.
/// Why:
///     a store left waiting for the person after a listing used to read the quiet keystore source on the actor thread,
///     so the lookup waited for the whole bounded platform call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("lookup returns while quiet keystore call is held", () => { ... });
/// ```
#[test]
fn a_lookup_returns_without_measures_while_the_quiet_keystore_call_is_still_out() {
    // What:     Build a fresh scratch root, cache folder, album folder and track.
    // Why:      The test must create every file and store it uses and touch no real state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = fixtureRoot("held-call"); const cacheDir = root.join("cache"); const album = root.join("Album");
    // ```
    let root = fixture_root("held-call");
    // What:     Name the encrypted cache folder beside the fixture album.
    // Why:      The actor opens its library from this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cacheDir = root.join("cache");
    // ```
    let cache_dir = root.join("cache");
    // What:     Name the album folder under the fixture root.
    // Why:      The seeded row and the catalog row use the Album folder component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const album = root.join("Album");
    // ```
    let album = root.join("Album");
    // What:     Create the album folder on disk.
    // Why:      The track file must exist before its metadata is listed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(album, { recursive: true });
    // ```
    std::fs::create_dir_all(&album).expect("the album folder is created");
    // What:     Name the one fixture track inside the album folder.
    // Why:      The test looks up this exact path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const track = album.join("one.flac");
    // ```
    let track = album.join("one.flac");
    // What:     Write the fixture track bytes.
    // Why:      The row's size and times come from this real file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(track, "fixture-audio");
    // ```
    std::fs::write(&track, b"fixture-audio").expect("the fixture track is written");
    // What:     Build the one listing row for the fixture track.
    // Why:      Both the seeded store and the actor catalog need the same listing fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = listedRow("Album", track);
    // ```
    let listed = listed_row("Album", &track);
    // What:     Seed the encrypted generation with its exact measurement.
    // Why:      After the held answer opens the store, the lookup can return that measurement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // seedGeneration(cacheDir, listed);
    // ```
    seed_generation(&cache_dir, &listed);

    // What:     Track how many quiet calls the scripted keystore saw.
    // Why:      The first call answers NeedsYou for the listing and the second is the held lookup ask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls = new AtomicUsize(0);
    // ```
    let calls = Arc::new(AtomicUsize::new(0));
    // What:     Track whether the held quiet call is still waiting.
    // Why:      The test proves the lookup returned before this flag cleared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = new AtomicBool(false);
    // ```
    let held = Arc::new(AtomicBool::new(false));
    // What:     Create the channel the held call signals it started on.
    // Why:      The test waits for the call to be out before it sends the lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [startedTx, startedRx] = channel();
    // ```
    let (started_tx, started_rx) = mpsc::channel::<()>();
    // What:     Create the two-party barrier the test and the held call meet at.
    // Why:      The call must end on the test's signal so the actor thread finishes and the test cleans up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const releaseBarrier = new Barrier(2);
    // ```
    let release_barrier = Arc::new(Barrier::new(2));
    // What:     Clone the barrier for the scripted keystore closure.
    // Why:      Both sides must wait on the same barrier instance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workerBarrier = releaseBarrier;
    // ```
    let worker_barrier = Arc::clone(&release_barrier);
    // What:     Clone the call counter into the scripted keystore closure.
    // Why:      The closure runs on the worker and must not move the test's handle away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sourceCalls = calls;
    // ```
    let source_calls = Arc::clone(&calls);
    // What:     Clone the held flag into the scripted keystore closure.
    // Why:      The test reads the same flag while the worker sets it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sourceHeld = held;
    // ```
    let source_held = Arc::clone(&held);
    // What:     Create the scripted quiet keystore source.
    // Why:      Call zero answers NeedsYou like a locked keyring and call one blocks until released.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = KeystoreSource.scripted(() => calls.fetchAndAdd(1) === 0 ? { kind: "needsYou" } : heldCall());
    // ```
    let source: KeystoreSource = KeystoreSource::scripted(move || {
        // What:     Read and increment the call count atomically.
        // Why:      The worker and test must agree which quiet call is the held one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const call = calls++;
        // ```
        let call = source_calls.fetch_add(1, Ordering::SeqCst);
        // What:     Answer NeedsYou on the listing's first call.
        // Why:      That leaves the store waiting for the person with no retry active before the lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (call === 0) return { kind: "needsYou" };
        // ```
        if call == 0 {
            return KeystoreAnswer::NeedsYou;
        }
        // What:     Mark the lookup's quiet call as held and tell the test it started.
        // Why:      The test observes the lookup return while this call is still out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // held.store(true); started.send();
        // ```
        source_held.store(true, Ordering::SeqCst);
        let _ = started_tx.send(());
        // What:     Wait at the barrier until the test releases the held call.
        // Why:      The call stays out while the test checks that the lookup already answered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // workerBarrier.wait();
        // ```
        let _ = worker_barrier.wait();
        // What:     Clear the held flag now that the call is returning.
        // Why:      The test can tell the call finished after it releases.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // held.store(false);
        // ```
        source_held.store(false, Ordering::SeqCst);
        // What:     Answer with the seeded secret after release. Tail expression of the closure.
        // Why:      The store then opens from the held answer and exposes its seeded measurement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: "opened", secret: SEED_SECRET };
        // ```
        return KeystoreAnswer::Opened(SEED_SECRET);
    });
    // What:     Create the manual retry clock for the test actor.
    // Why:      The actor's spawn constructor takes a clock even when no retry runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clock = RetryClock.manual();
    // ```
    let clock = RetryClock::manual();
    // What:     Create the notice-event channel and its reporting closure.
    // Why:      The test also checks the answers reached the shared notice decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [eventsTx, eventsRx] = channel(); const events = (event) => eventsTx.send(event);
    // ```
    let (events_tx, events_rx) = mpsc::channel();
    // What:     Wrap the event sender as the actor's notice sink.
    // Why:      The actor reports every keystore answer through this shared callback type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const events = keystoreNoticeSinkFrom((event) => eventsTx.send(event));
    // ```
    let events = crate::peakcache_events::keystore_notice_sink_from(move |event| {
        let _ = events_tx.send(event);
    });
    // What:     Open the actor on the seeded cache folder with the scripted source.
    // Why:      This is the same spawn path the retry tests use, without this machine's keyring.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cache = CacheHandle.openAtWithKeystoreSource(cacheDir, source, clock, events);
    // ```
    let cache = CacheHandle::open_at_with_keystore_source(cache_dir.clone(), source, clock, events);
    // What:     Report the seeded row as the listing's one page row.
    // Why:      The listing fallback needs the row to wait or start a generation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cache.beginListing(); cache.addPageListing(singlePageChunk(track.clone(), listed));
    // ```
    cache.begin_listing();
    cache.add_page_listing(single_page_chunk(track.clone(), listed));
    // What:     Finish the listing and wait for its NeedsYou answer to settle the fallback.
    // Why:      The store is then closed and waiting with no initial ask, retry or fallback pending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cache.finishListing();
    // ```
    cache.finish_listing();
    // What:     Check that the listing's first call left no new generation.
    // Why:      NeedsYou waits for the person and never rolls the stored generation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(generationCount(cacheDir), 1);
    // ```
    let generations_after_listing = std::fs::read_dir(&cache_dir)
        .expect("the cache folder is readable")
        .flatten()
        .filter(|entry| return entry.file_name().to_string_lossy().starts_with("gen-"))
        .count();
    assert_eq!(
        generations_after_listing, 1,
        "the NeedsYou listing answer left the seeded generation alone"
    );

    // What:     Clone the cache handle and track path for the lookup thread.
    // Why:      The lookup runs on its own thread so the test can bound its return time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lookupCache = cache; const lookupPath = track;
    // ```
    let lookup_cache = cache.clone();
    // What:     Clone the track path for the lookup thread.
    // Why:      The main test thread keeps its own path for the final lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lookupPath = track.clone();
    // ```
    let lookup_path = track.clone();
    // What:     Create the channel that carries the lookup result back.
    // Why:      The test waits on it with a timeout instead of hanging if the actor blocks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [lookupTx, lookupRx] = channel();
    // ```
    let (lookup_tx, lookup_rx) = mpsc::channel();
    // What:     Spawn the lookup thread that asks the handle for the one track's page.
    // Why:      A blocked actor thread would leave this thread blocked too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lookupThread = spawn(() => lookupTx.send(lookupCache.lookupPageWithFit([lookupPath])));
    // ```
    let lookup_thread = thread::spawn(move || {
        let lookup = lookup_cache.lookup_page_with_fit(std::slice::from_ref(&lookup_path));
        let _ = lookup_tx.send(lookup);
    });
    // What:     Wait for the held quiet keystore call to start.
    // Why:      The lookup must return while this call is still out, not before it starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // startedRx.receiveWithTimeout(2000);
    // ```
    started_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("the lookup reached the held quiet keystore call");

    // What:     Wait a short bounded time for the lookup result while the call is still held.
    // Why:      The actor must not wait on the keystore call before answering the lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lookupResult = lookupRx.receiveWithTimeout(500);
    // ```
    let lookup_result = lookup_rx.recv_timeout(Duration::from_millis(500));
    // What:     Read whether the held call is still waiting before releasing it.
    // Why:      The answer must have arrived while the platform call was still out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stillHeld = held.load();
    // ```
    let still_held: bool = held.load(Ordering::SeqCst);
    // What:     Release the held call and join the lookup thread.
    // Why:      The worker and actor finish cleanly whether the result arrived or timed out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // releaseBarrier.wait(); lookupThread.join();
    // ```
    let _ = release_barrier.wait();
    lookup_thread.join().expect("the lookup thread finished");
    // What:     Require the lookup to have answered within the bound.
    // Why:      This assertion fails when the lookup blocks on the keystore call on the actor thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lookup = lookupResult.expect("a lookup returned while the keystore call was still out");
    // ```
    let lookup = lookup_result.expect("a lookup returned while the keystore call was still out");
    // What:     Require the held call to still have been out when the lookup returned.
    // Why:      A lookup returning only after the call ended would prove nothing about blocking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(stillHeld, "the lookup returned before the held call ended");
    // ```
    assert!(
        still_held,
        "the lookup returned while the held keystore call was still out"
    );
    // What:     Check the lookup carried one empty slot for the requested row.
    // Why:      A closed store answering during an ask returns no measures for each row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(lookup.decisions.length, 1);
    // ```
    assert_eq!(
        lookup.decisions.len(),
        1,
        "the lookup answers one slot per requested row"
    );
    // What:     Check every returned slot has no measure.
    // Why:      The store was closed during the held call, so no measurement could be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(lookup.decisions.every((decision) => decision === null));
    // ```
    assert!(
        lookup.decisions.iter().all(Option::is_none),
        "the closed store answered no measure while the ask was out"
    );
    // What:     Check the lookup did not claim a whole-page fit.
    // Why:      A closed store cannot prefetch a page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(lookup.wholePage, false);
    // ```
    assert!(
        !lookup.whole_page,
        "the closed store claimed no whole page fit"
    );

    // What:     Wait for the held answer's unlock decision to settle.
    // Why:      Only after it settles can the test prove the answer opened the stored generation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cache.waitUnlockSettled();
    // ```
    cache.wait_unlock_settled();
    // What:     Look the track up again now that the answer opened the store.
    // Why:      The opened store must return the seeded exact measurement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const openedLookup = cache.lookupPageWithFit([track]);
    // ```
    let opened_lookup = cache.lookup_page_with_fit(std::slice::from_ref(&track));
    // What:     Require an exact seeded measurement in the opened store's answer.
    // Why:      This proves the held answer opened the existing generation through the shared path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(openedLookup.decisions[0] !== null);
    // ```
    assert!(
        opened_lookup.decisions.first().is_some_and(Option::is_some),
        "the held answer opened the store and exposed its seeded measurement"
    );
    // What:     Collect every notice event the actor reported.
    // Why:      Both answers must reach the notice decision through the existing helpers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reported = [...eventsRx.tryIter()];
    // ```
    let reported: Vec<KeystoreNoticeEvent> = events_rx.try_iter().collect();
    // What:     Check the listing's NeedsYou answer reached the notice decision.
    // Why:      The existing helper reports every quiet answer as a KeystoreAnswered event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(reported.includes(KeystoreAnswered(NeedsYou)));
    // ```
    assert!(
        reported.contains(&KeystoreNoticeEvent::KeystoreAnswered(
            KeystoreAnswer::NeedsYou
        )),
        "the listing answer reached the notice decision through the shared helper"
    );
    // What:     Check the held Opened answer reached the notice decision.
    // Why:      The lookup ask reports through the same helper as the listing ask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(reported.includes(KeystoreAnswered(Opened(SEED_SECRET))));
    // ```
    assert!(
        reported.contains(&KeystoreNoticeEvent::KeystoreAnswered(
            KeystoreAnswer::Opened(SEED_SECRET)
        )),
        "the held answer reached the notice decision through the shared helper"
    );
    // What:     Drop the handle and remove the throwaway fixture root.
    // Why:      The test leaves no scratch files behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(cache); rmSync(root, { recursive: true, force: true });
    // ```
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}
