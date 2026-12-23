//! Read requests served by the peak-cache actor.
//!
//! What:
//! `Read` lists every request that reads the cache or its listing catalog,
//! including the listing lock reports and the resume unlock wait.
//! Why:
//! the actor serves these strictly ahead of writes,
//! and keeping the request list in its own file keeps the service module within the line budget.

/// Imports the set of exact cached paths returned by the known-paths request.
use std::collections::HashSet;
/// Imports the owned path type used by request payloads.
use std::path::PathBuf;
/// Imports the bounded one-shot reply channel sender.
use std::sync::mpsc::SyncSender;
/// Imports the thread handle whose worker the actor wakes after answering an off-thread lookup.
use std::thread::Thread;

/// Imports the cached decision type carried by requests and replies.
use truepeak_core::Decision;
/// Imports the quiet keystore answer type carried by the unlock request.
use truepeak_core::KeystoreAnswer;

/// Imports the page lookup result type that page requests reply with.
use super::PageLookup;
/// Imports the test snapshot type that the stats request replies with.
#[cfg(test)]
use super::CacheReadStats;

/// Read requests served strictly ahead of writes.
pub(crate) enum Read {
    /// Look up one track's cached decision by path.
    GetPath {
        /// Path whose cached decision is requested.
        path: PathBuf,
        /// One-shot channel carrying the answer.
        reply: SyncSender<Option<Decision>>,
        /// Controller thread to wake after the answer is sent,
        /// or `None` when the caller waits on the reply channel itself.
        wake: Option<Thread>,
    },
    /// Say whether a secret has opened the private cache in this process.
    IsUnlocked {
        /// One-shot channel carrying the unlocked flag.
        reply: SyncSender<bool>,
    },
    /// Look up the cached decision of each path in one page-grouped read.
    Decisions {
        /// Paths whose decisions are requested,
        /// in order.
        paths: Vec<PathBuf>,
        /// One-shot channel carrying one option per requested path.
        reply: SyncSender<Vec<Option<Decision>>>,
    },
    /// Check which of `paths` already carry an exact cached decision.
    KnownPaths {
        /// Paths checked against the saved cache and dirty overlay.
        paths: Vec<PathBuf>,
        /// One-shot channel carrying the exact cached paths.
        reply: SyncSender<HashSet<PathBuf>>,
    },
    /// Start a fresh listing whose finished folders may try time locks.
    BeginListing,
    /// Try the time locks of one finished folder subtree.
    TryFolderLocks {
        /// Relative folder components of the finished folder (`[]` for the unit root).
        folder: Vec<String>,
    },
    /// End the listing and run the keystore answer,
    /// Opus-lock and generation fallback.
    FinishListing {
        /// One-shot channel answered after the fallback has run.
        reply: SyncSender<()>,
    },
    /// Wait until a keystore or lock secret opens a retained generation.
    WaitUnlocked {
        /// One-shot channel carrying whether a secret (not a new generation) opened the store.
        reply: SyncSender<bool>,
    },
    /// Wait until no keystore retry or end-of-listing unlock fallback is still pending.
    WaitUnlockSettled {
        /// One-shot channel answered after the listing's unlock decision settled.
        reply: SyncSender<()>,
    },
    /// Append completed-folder listing chunks to their pages.
    AddPageListing {
        /// Per-page row chunks from one completed folder.
        pages: Vec<crate::peakcache::pages::PageListingChunk>,
    },
    /// Append listing chunks from a full rescan walk,
    /// marking new rows as changed so their locks rebuild.
    AddRescanListing {
        /// Per-page row chunks from one completed folder of the rescan walk.
        pages: Vec<crate::peakcache::pages::PageListingChunk>,
    },
    /// Drop catalog rows for paths a rescan no longer found on disk.
    RemoveListings {
        /// Paths that left the library.
        paths: Vec<PathBuf>,
    },
    /// Refresh the catalog's listing for paths that a watcher reported changed.
    RefreshListings {
        /// Paths whose current metadata should replace their catalog listing.
        paths: Vec<PathBuf>,
    },
    /// Replace the tracks that can start next and queue their gain-table fill.
    SetStartableTracks {
        /// The saved or playing track,
        /// or `None` when no track is selected.
        current: Option<PathBuf>,
        /// One track path on the open page,
        /// or `None` when no page is open.
        page_anchor: Option<PathBuf>,
        /// Visible search-result tracks.
        visible: Vec<PathBuf>,
    },
    /// What:
    ///     `SetMemoryCap` replaces the resident cap and transient sorting budget of the open cache and its gain table.
    /// Why:
    ///     the Settings page applies a new memory limit in a message nobody waits for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type SetMemoryCap = { cap: number; transient: number };
    /// ```
    SetMemoryCap {
        /// New resident cap in bytes.
        cap: usize,
        /// New transient sorting budget in bytes.
        transient: usize,
    },
    /// Look up a page's rows as one view using its full-listing clusters.
    LookupPage {
        /// Paths whose cached decisions are requested,
        /// in the caller's order.
        paths: Vec<PathBuf>,
        /// One-shot channel carrying the decisions and page-fit flag.
        reply: SyncSender<PageLookup>,
        /// Controller thread to wake after the answer is sent,
        /// or `None` when the caller waits on the reply channel itself.
        wake: Option<Thread>,
    },
    /// Store measured-looking gains from the music folder into the in-memory table.
    /// Why:
    /// a launch fills the table from the device's own cache file before a track can start.
    RecordGains {
        /// Absolute path,
        /// linear gain and decision kind triples to store.
        entries: Vec<(PathBuf, f32, truepeak_core::DecisionKind)>,
        /// One-shot channel answered after every gain is published.
        reply: SyncSender<()>,
    },
    /// Drop gain-table entries for changed or removed tracks.
    /// Why:
    /// a changed file's old level must stop counting at once.
    ForgetGains {
        /// Absolute paths whose gains leave the table.
        paths: Vec<PathBuf>,
        /// One-shot channel answered after every entry is removed.
        reply: SyncSender<()>,
    },
    /// Report cumulative record-store reads and per-track lookups for tests and diagnostics.
    #[cfg(test)]
    Stats {
        /// One-shot channel carrying the cumulative counters.
        reply: SyncSender<CacheReadStats>,
    },
    /// Force an immediate flush of all unsaved writes and reply once persisted.
    #[cfg(test)]
    Flush {
        /// One-shot channel signalling that the flush finished.
        reply: SyncSender<()>,
    },
    /// Seal a selected track path under the working generation's secret.
    SealSelected {
        /// Plain relative path bytes to seal.
        plaintext: Vec<u8>,
        /// One-shot channel carrying the sealed bytes.
        reply: SyncSender<Option<Vec<u8>>>,
    },
    /// Open a sealed selected track path under any unlocked generation's secret.
    OpenSelected {
        /// Sealed bytes to open.
        sealed: Vec<u8>,
        /// One-shot channel carrying the plaintext bytes.
        reply: SyncSender<Option<Vec<u8>>>,
    },
    /// Ask the actor to read the quiet keystore on a worker and try to open a retained generation.
    /// This does not create a generation,
    /// and the retry window holds the reply when the answer is unreachable.
    UnlockKeystore {
        /// One-shot channel carrying whether a retained generation opened from the keystore.
        reply: SyncSender<bool>,
    },
    /// Compute a keyed opaque 16-byte reference for a file's content.
    OpaqueRef {
        /// Path whose content reference is requested.
        path: PathBuf,
        /// One-shot channel carrying the keyed reference.
        reply: SyncSender<Option<[u8; 16]>>,
    },
    /// Try the keystore again after a system unlock prompt finished.
    RetryUnlock,
    /// A worker's quiet answer to the first keystore question asked at a listing's end.
    KeystoreInitialAnswer {
        /// Identifier of the initial quiet question this answer belongs to.
        id: u64,
        /// Quiet keystore answer read on the worker thread.
        answer: KeystoreAnswer,
    },
    /// A worker's quiet answer to one scheduled keystore retry.
    KeystoreRetryAnswer {
        /// Attempt number the schedule assigned to this call.
        attempt: u64,
        /// Quiet keystore answer read on the worker thread.
        answer: KeystoreAnswer,
    },
    /// Let a test move the retry clock and ask the actor to poll its retry schedule.
    #[cfg(test)]
    KeystoreRetryTick {
        /// One-shot channel answered after the actor polled the retry schedule.
        reply: SyncSender<()>,
    },
    #[cfg(test)]
    /// Hold or release pending wide-page read ahead for an ordering test.
    SetReadAheadPaused {
        /// True to hold pending read-ahead rows until released or drained.
        paused: bool,
        /// One-shot channel signalling that the hold flag changed.
        reply: SyncSender<()>,
    },
    #[cfg(test)]
    /// Resolve every pending wide-page read-ahead row before replying.
    DrainReadAhead {
        /// One-shot channel signalling that pending read ahead finished.
        reply: SyncSender<()>,
    },
    #[cfg(test)]
    /// Hold the actor thread until the test releases it,
    /// so the visible lookup and audio loop can be observed while the actor is busy.
    HoldActorForTest {
        /// One-shot channel signalling that the actor reached the hold.
        entered: SyncSender<()>,
        /// Channel whose message or close ends the hold.
        release: std::sync::mpsc::Receiver<()>,
    },
    #[cfg(test)]
    /// Store one test-seeded gain in the actor's table and reply once it is visible.
    SeedGainForTest {
        /// Path whose gain is seeded.
        path: PathBuf,
        /// Linear gain stored for the path.
        gain: f32,
        /// One-shot channel answered after the table write.
        reply: SyncSender<()>,
    },
}
