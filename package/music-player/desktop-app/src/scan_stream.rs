//! Folder walk that reports the tracks it finds while it is still walking.
//!
//! What:
//! `scan_streaming` walks a root the way `expand_paths` always has (files of a folder in sorted order,
//! then its subfolders in sorted order) and calls `on_batch` with each run of newly found paths,
//! so the caller can use them
//! before the walk ends.
//! The list it returns is the whole walk,
//! in the same order.
//! Why:
//! D111 requires Search to work while the library is still being scanned.
//! The walk of a large library takes seconds,
//! and a path's position in the walk is its position in the queue,
//! so the batches can be indexed at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const all = scanStreaming(root, 5000, (batch) => index.append(batch));
//! ```

/// Import what waiting for a folder can end with.
/// What:
///     `Waited` is this project's type from `folders_read_ahead.rs`:
///     the folder's answer,
/// word that the folder was closed,
///     or word that held songs are now to be reported.
/// Why:
///     The walk acts on each of the three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Waited } from './folders_read_ahead';
/// ```
use crate::folders_read_ahead::Waited;
/// Imports the path types that the walk reports.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the duration and instant types that pace the reports.
use std::time::{
    Duration,
    Instant,
};

/// What:
///      `pub(crate) const STREAM_BATCH: usize = 5_000`.
///  How many newly found tracks make a batch.
/// Why:
///       Five thousand paths normalize in about fifteen milliseconds,
/// small enough that no step of the feed is long.
pub(crate) const STREAM_BATCH: usize = 5_000;

/// What:
///      `pub(crate) const FIRST_BATCH_AFTER: Duration`.
///  How long the walk waits before it reports a first batch smaller than `STREAM_BATCH`.
/// Why:
///       A library whose first folders are small should still become searchable quickly.
pub(crate) const FIRST_BATCH_AFTER: Duration = Duration::from_millis(150);

/// What:
///      `pub(crate) const LATER_BATCH_AFTER: Duration` is a span of time (`Duration`,
///      not a bare number of milliseconds).
///  While a walk waits for a folder,
///  songs it holds back are reported once this long has passed since the batch before,
///  plus `LATER_BATCH_PER_SONG` for each song already reported.
/// Why:
///       Songs that were found must show while a folder does not answer,
/// and every batch makes the window prepare its whole list,
/// so batches sent for waiting alone need a least distance between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LATER_BATCH_AFTER_MS = 1000;
/// ```
pub(crate) const LATER_BATCH_AFTER: Duration = Duration::from_secs(1);

/// What:
///      `pub(crate) const LATER_BATCH_PER_SONG: Duration` is a span of time,
///  added to `LATER_BATCH_AFTER` once for each song already reported.
/// Why:
///       The window prepares its whole list for each batch,
/// about half a second at a million songs.
/// Ten times that for each song keeps a walk that waits from holding the window
/// preparing lists for more than a twelfth of the time:
/// a million songs make the distance six seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LATER_BATCH_PER_SONG_MS = 0.005;
/// ```
pub(crate) const LATER_BATCH_PER_SONG: Duration = Duration::from_micros(5);

/// What:
///      `fn held_songs_due_at(...) -> Option<Instant>` tells when the songs a walk holds back are to be reported
///  if it is still waiting for a folder then.
///  `Instant` is a point on a clock that only goes forward.
///  `Option` is either `Some(point)` or `None`,
///      TS's `Instant | undefined`.
///  `started` is when the walk began,
///  `listed` how many songs the window's list is sure to get from what the walk has sent,
///  `listed_at` when the walk sent the last batch that counts so,
///  and `found` how many songs it has found.
///  A batch counts so when it is at least as large as all before it,
///      or when it was sent for waiting:
///  the window makes a list only when the songs have doubled or the walk says it waits.
///  `usize` (not `u32`) is the type every Rust list counts its length in.
/// Why:
///       A walk decides on a batch as songs arrive,
/// so while a folder does not answer nothing would decide,
/// and the songs found before it would not show.
/// The first batch is due `FIRST_BATCH_AFTER` the start.
/// A later one is due a longer while after the batch before,
/// which bounds the batches sent for waiting alone to one in each such while,
/// however many folders the walk waits for.
/// Both walks call this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldSongsDueAt(started: number, listedAt: number, listed: number, found: number): number | undefined;
/// ```
pub(crate) fn held_songs_due_at(
    started: Instant,
    listed_at: Instant,
    listed: usize,
    found: usize,
) -> Option<Instant> {
    if found == listed {
        return None;
    }
    if listed == 0 {
        // What:     `Some(value)` is the "there is one" case of `Option`.
        // Why:      Songs are held, so there is a time to report them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return started + FIRST_BATCH_AFTER_MS;
        // ```
        return Some(started + FIRST_BATCH_AFTER);
    }
    // What:     `u32::try_from(listed)` turns the count into the 32 bit number that multiplying a `Duration` takes;
    //           `.unwrap_or(u32::MAX)` gives the largest such number where the count is larger still.
    //           `saturating_mul` stops at the longest `Duration` instead of overflowing.
    // Why:      The distance between batches grows with the list the window has to prepare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const grown = LATER_BATCH_PER_SONG_MS * listed;
    // ```
    let grown: Duration =
        LATER_BATCH_PER_SONG.saturating_mul(u32::try_from(listed).unwrap_or(u32::MAX));
    return Some(listed_at + LATER_BATCH_AFTER + grown);
}

/// What:
///      `pub(crate) const SCAN_PAUSE_ENV: &str = "MUSIC_PLAYER_SCAN_PAUSE_MS"`.
///  The environment variable that makes the folder scan deliberately slow.
/// Why:
///       D111 is tested with a scan that is slow on purpose:
/// the walk of a large library takes seconds,
/// which is too short to type a query in,
/// so a test or an end-to-end run sets this to pause after each reported batch.
pub(crate) const SCAN_PAUSE_ENV: &str = "MUSIC_PLAYER_SCAN_PAUSE_MS";

/// What:
///      `pub(crate) fn pause_from_environment() -> Duration`.
///  The pause to take after each reported batch:
/// the value of `MUSIC_PLAYER_SCAN_PAUSE_MS` in milliseconds,
/// or zero.
/// Why:
///       See `SCAN_PAUSE_ENV`;
/// unset or unparsable means no pause,
/// so normal runs are never slowed.
pub(crate) fn pause_from_environment() -> Duration {
    return parse_pause(std::env::var(SCAN_PAUSE_ENV).ok().as_deref());
}

/// What:
///      `fn parse_pause(text: Option<&str>) -> Duration`.
///  The pause a variable value means:
/// whole milliseconds,
/// or zero for a missing or unparsable value.
/// Why:
///       Kept apart from the environment read so the rule can be tested without touching the process environment.
fn parse_pause(text: Option<&str>) -> Duration {
    let milliseconds: u64 = match text {
        Some(value) => value.trim().parse::<u64>().unwrap_or(0),
        None => 0,
    };
    return Duration::from_millis(milliseconds);
}

/// What:
/// `ignore_batch` is the batch callback of a walk that wants no progress reports.
/// Why:
/// `scan_streaming` always takes a callback,
/// and a named function that does nothing says so without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ignoreBatch = (_batch: string[]): void => {};
/// ```
pub(crate) fn ignore_batch(_batch: &[PathBuf]) {}

/// Re-export the folder entry record shared with the folder listing helper.
pub(crate) use crate::folder_listing::FolderEntry;

/// What:
/// `BatchListener` receives each batch of tracks that the folder walk reports while it is still walking.
/// Why:
/// the controller that announces batches to the window keeps a counter and a pause between them,
/// and a trait with a named implementation carries that state without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface BatchListener { onBatch(batch: string[]): void }
/// ```
pub(crate) trait BatchListener {
    /// Who the walk asks for its folders.
    /// The default is the real drive;
    /// a test hands in a drive in memory.
    fn how_folders_are_asked(&self) -> crate::folders_read_ahead::HowFoldersAreAsked {
        return crate::folders_read_ahead::HowFoldersAreAsked::default();
    }

    /// What:
    /// `on_batch` takes one batch of newly found tracks.
    /// Why:
    /// the walk calls it each time a batch is due.
    fn on_batch(
        &mut self,
        batch: &[PathBuf],
    );

    /// The walk waits for a folder and the songs it holds back are due:
    /// `batch` is those not yet reported,
    /// which can be none,
    /// when all were reported but too few at a time for the window to list them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// onWalkWaits(batch: string[]): void { if (batch.length > 0) this.onBatch(batch); }
    /// ```
    fn on_walk_waits(
        &mut self,
        batch: &[PathBuf],
    ) {
        // Whoever lists nothing needs only the songs.
        if !batch.is_empty() {
            self.on_batch(batch);
        }
    }

    ///     `on_folder_complete` receives one folder's own audio files and their listing metadata after the files are
    ///     sorted,
    ///     before its subfolders are walked.
    /// Why:
    ///     Page clusters and locks need each folder's own files together;
    ///     a default empty body keeps stateless batch callbacks and closures unchanged.
    fn on_folder_complete(
        &mut self,
        _folder: &Path,
        _entries: &[FolderEntry],
    ) {
    }

    /// What:
    ///     `on_folder_subtree_complete` receives one folder's whole subtree entries after its own files and every
    ///     descendant folder were listed.
    /// Why:
    ///     The folder's time locks depend on all files in its subtree,
    ///     and trying them at this moment lets a listing open the cache before the walk ends.
    fn on_folder_subtree_complete(
        &mut self,
        _folder: &Path,
        _entries: &[FolderEntry],
    ) {
    }

    /// What:
    ///     `on_unanswered` receives a folder or entry that gave no answer.
    ///     A folder that is gone is an answer and is not reported here;
    ///     a folder the system denies is,
    ///     here and then to `on_denied`.
    /// Why:
    ///     Nothing may leave the list below such a path.
    fn on_unanswered(
        &mut self,
        _path: &Path,
    ) {
    }

    /// What:
    ///     `on_denied` receives a folder or entry that the system does not let the player read.
    /// Why:
    ///     The facts kept about the files below it must not count them as gone,
    ///     while the rest of the walk is still whole.
    fn on_denied(
        &mut self,
        _path: &Path,
    ) {
    }
}

/// A callable of the same shape is a listener too,
/// so a test or a caller without state can pass one.
impl<F: FnMut(&[PathBuf])> BatchListener for F {
    /// What:
    /// `on_batch` calls the callable.
    /// Why:
    /// it lets a plain callable stand in for a listener.
    fn on_batch(
        &mut self,
        batch: &[PathBuf],
    ) {
        self(batch);
    }
}

/// What:
///      `pub(crate) fn scan_streaming(root, batch, on_batch) -> Vec<PathBuf>`.
///  Walks `root` and returns every audio file in queue order,
/// reporting new runs of at least `batch` paths on the way
/// and each folder's subtree completion once its descendants are listed.
/// Why:
///       See the module description.
/// Pass `usize::MAX` for no reports (a final run may still be reported at the end).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanStreaming(root: string, batch: number, onBatch: BatchListener): string[] { /* DFS */ }
/// ```
pub(crate) fn scan_streaming(
    root: &Path,
    batch: usize,
    on_batch: &mut dyn BatchListener,
) -> Vec<PathBuf> {
    // The walked folder is the opened one here.
    return scan_streaming_below(root, root, batch, on_batch);
}

/// What:
///     `pub(crate) fn scan_streaming_below(opened, root, batch, on_batch)` walks `root` like `scan_streaming`,
///     where `opened` is the folder the person opened and `root` is it or a folder below it.
/// Why:
///     A failure means something else at the opened folder than below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanStreamingBelow(opened: string, root: string, batch: number, onBatch: BatchListener): string[]
/// ```
pub(crate) fn scan_streaming_below(
    opened: &Path,
    root: &Path,
    batch: usize,
    on_batch: &mut dyn BatchListener,
) -> Vec<PathBuf> {
    let started: Instant = Instant::now();
    tracing::info!(root = %root.display(), "folder walk started");
    // What:     Keep a frame for each folder whose subfolders are still being walked.
    // Why:      A folder's subtree entries are complete only after its children finish,
    //           so the walk needs its own explicit stack instead of recursion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type Frame = { dir: string; subtree: FolderEntry[]; subdirs: string[]; next: number };
    // const stack: Frame[] = [];
    // ```
    /// What:
    ///     `struct WalkFrame` holds one unfinished folder's subtree entries and remaining subfolders.
    /// Why:
    ///     The walk keeps this frame on an explicit stack until its children finish,
    ///     so the folder's completion callback runs post-order without recursion.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type WalkFrame = { dir: string; subtree: FolderEntry[]; subdirs: string[]; nextSubdir: number };
    /// ```
    struct WalkFrame {
        /// Directory this frame lists.
        dir: PathBuf,
        /// Metadata-bearing entries of this folder and every finished descendant.
        subtree: Vec<FolderEntry>,
        /// Sorted subfolders still waiting to be listed.
        subdirs: Vec<PathBuf>,
        /// Index of the next subfolder to descend into.
        next_subdir: usize,
    }
    let mut out: Vec<PathBuf> = Vec::new();
    let mut reported: usize = 0;
    // How many songs the window's list is sure to get, and since when; see `held_songs_due_at`.
    let mut listed: usize = 0;
    let mut listed_at: Instant = started;
    let mut stack: Vec<WalkFrame> = Vec::new();
    let mut pending: Option<PathBuf> = Some(root.to_path_buf());
    // `let mut` makes the source changeable: it keeps what it has read and not yet handed out.
    let mut folders =
        crate::folders_read_ahead::FoldersReadAhead::new(on_batch.how_folders_are_asked(), opened);
    // What:     Walk folders depth first until no folder is waiting to be read or finished.
    // Why:      Each folder is read once in walk order while its completion waits on the explicit frame stack.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (pending !== undefined || stack.length > 0) { ... }
    // ```
    while pending.is_some() || !stack.is_empty() {
        if let Some(dir) = pending.take() {
            // What:     `loop { ... }` repeats until a `break`, and `break value` makes `value` what the loop stands for.
            //           `match` picks the branch for the case `folders.get` answered with,
            //           and `Waited::Answered(read)` also takes the reading out of that case.
            //           `&dir` and `&out[reported..]` lend the folder's path and the songs not yet reported.
            // Why:      While the drive does not answer for this folder,
            //           the songs found before it are reported, and then the walk waits on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let waited;
            // while ((waited = folders.get(dir, dueAt()))?.kind === 'songsDue') report();
            // ```
            let answered = loop {
                let due_at: Option<Instant> =
                    held_songs_due_at(started, listed_at, listed, out.len());
                match folders.get(&dir, due_at) {
                    Waited::Answered(read) => break Some(read),
                    Waited::Closed => break None,
                    Waited::SongsDue => {
                        tracing::debug!(
                            first = reported,
                            found = out.len() - reported,
                            elapsed_ms = started.elapsed().as_millis(),
                            "folder walk reports what it holds while a folder does not answer"
                        );
                        on_batch.on_walk_waits(&out[reported..]);
                        reported = out.len();
                        listed = out.len();
                        listed_at = Instant::now();
                    }
                }
            };
            // A folder that was closed is asked nothing more, and the walk ends where it is.
            let Some(read) = answered else {
                tracing::info!(tracks = out.len(), "the folder was closed; the walk ends");
                // What:     Tell the listener of this folder and of every folder still to come that none gave an answer.
                //           `&frame.subdirs[frame.next_subdir..]` lends the rest of a folder's subfolders,
                //           from the next one on, without copying them.
                // Why:      A walk that ends early has not seen their songs.
                //           Unsaid, whoever compares what was found with the list would take those songs off it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // onBatch.onUnanswered(dir);
                // for (const frame of stack) for (const unread of frame.subdirs.slice(frame.nextSubdir)) onBatch.onUnanswered(unread);
                // ```
                on_batch.on_unanswered(&dir);
                for frame in &stack {
                    for unread in &frame.subdirs[frame.next_subdir..] {
                        on_batch.on_unanswered(unread);
                    }
                }
                break;
            };
            for silent in &read.unanswered {
                on_batch.on_unanswered(silent);
            }
            for refused in &read.denied {
                on_batch.on_denied(refused);
            }
            // A folder that could not be opened holds nothing to report.
            let Some(listing) = read.folder else {
                continue;
            };
            on_batch.on_folder_complete(&dir, &listing.entries);
            out.extend(listing.paths);
            // What:     Report this folder's own subtree at once when it has no subfolders.
            // Why:      A leaf folder's subtree is already complete before its batch pause,
            //           so its time lock can open the cache during that pause.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (listing.subdirs.length === 0) onBatch.onFolderSubtreeComplete(dir, listing.entries);
            // ```
            if listing.subdirs.is_empty() {
                on_batch.on_folder_subtree_complete(&dir, &listing.entries);
                if let Some(parent) = stack.last_mut() {
                    parent.subtree.extend(listing.entries);
                }
            } else {
                stack.push(WalkFrame {
                    dir,
                    subtree: listing.entries,
                    subdirs: listing.subdirs,
                    next_subdir: 0,
                });
            }
            let waiting: usize = out.len() - reported;
            let due: bool = waiting >= batch
                // As soon as the walk has run a while, and again whenever it has doubled what it reported,
                // so that a slow drive's list grows while it is read.
                || (waiting > 0 && waiting >= reported && started.elapsed() >= FIRST_BATCH_AFTER);
            if due {
                tracing::debug!(
                    first = reported,
                    found = out.len() - reported,
                    elapsed_ms = started.elapsed().as_millis(),
                    "folder walk reports a batch"
                );
                on_batch.on_batch(&out[reported..]);
                if waiting >= reported {
                    listed = out.len();
                    listed_at = Instant::now();
                }
                reported = out.len();
            }
            continue;
        }
        // What:     Take the next subfolder of the deepest unfinished folder, or complete that folder.
        // Why:      Depth-first order lists every child before its parent's subtree callback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const top = stack[stack.length - 1];
        // if (top.next < top.subdirs.length) pending = top.subdirs[top.next++];
        // else { stack.pop(); onFolderSubtreeComplete(top.dir, top.subtree); appendToParent(top.subtree); }
        // ```
        let has_next: bool = match stack.last() {
            Some(frame) => frame.next_subdir < frame.subdirs.len(),
            None => false,
        };
        if has_next {
            if let Some(frame) = stack.last_mut() {
                let child: PathBuf = frame.subdirs[frame.next_subdir].clone();
                frame.next_subdir += 1;
                pending = Some(child);
            }
            continue;
        }
        let Some(frame) = stack.pop() else {
            break;
        };
        on_batch.on_folder_subtree_complete(&frame.dir, &frame.subtree);
        if let Some(parent) = stack.last_mut() {
            parent.subtree.extend(frame.subtree);
        }
    }
    if reported < out.len() {
        on_batch.on_batch(&out[reported..]);
    }
    tracing::info!(
        tracks = out.len(),
        elapsed_ms = started.elapsed().as_millis(),
        "folder walk finished"
    );
    return out;
}

/// What:
///      `pub(crate) fn batch_names(root: &Path, paths: &[PathBuf]) -> Vec<String>`.
///  The names of newly found paths,
/// relative to the scan root and joined with `/`.
/// Why:
///       Search needs display names before the whole queue exists.
/// For a library with more than one top-level entry these equal the queue's display names;
/// the final queue replaces them if they differ.
pub(crate) fn batch_names(
    root: &Path,
    paths: &[PathBuf],
) -> Vec<String> {
    let mut names: Vec<String> = Vec::with_capacity(paths.len());
    for path in paths {
        let relative: &Path = path.strip_prefix(root).unwrap_or(path);
        let mut parts: Vec<std::borrow::Cow<str>> = Vec::new();
        for component in relative.components() {
            parts.push(component.as_os_str().to_string_lossy());
        }
        names.push(parts.join("/"));
    }
    return names;
}

/// Unit tests in `scan_stream_tests.rs`,
///  pulled in at this point.
#[cfg(test)]
#[path = "scan_stream_tests.rs"]
mod tests;
