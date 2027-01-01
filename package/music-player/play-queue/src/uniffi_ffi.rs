//! UniFFI surface of the shared play queue behind the `uniffi` feature.
//!
//! What:
//! `SharedPlayQueue` wraps the pure `PlayQueue` in one lock and exports its mode,
//! page,
//! cursor and shuffle operations to Kotlin,
//! and `QueuePage` carries a whole page's indices in one call so a library is
//! installed in a few batch calls rather than one per song.
//! Why:
//! Android binds to this crate instead of keeping a second queue implementation;
//! its controller thread is the only caller,
//! so one lock around the queue is the smallest unit that keeps the state whole.

/// What:
/// `use std::sync::MutexGuard;` names the borrowed value a held lock returns.
/// Why:
/// each exported method holds the lock for one operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent needed
/// ```
use std::sync::MutexGuard;
/// What:
/// `Arc` and `Mutex` are the shared pointer and mutual-exclusion lock around the queue.
/// Why:
/// the queue changes value and UniFFI objects must be safe to share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JavaScript is single-threaded per worker.
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// What:
/// `use crate::pages::{Page, Pages};` imports the page records the queue installs.
/// Why:
/// the batch install turns each Kotlin page once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Page, Pages } from './pages';
/// ```
use crate::pages::{
    Page,
    Pages,
};
/// What:
/// `use crate::play_queue::PlayQueue;` imports the pure queue model.
/// Why:
/// the object only forwards to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayQueue } from './play_queue';
/// ```
use crate::play_queue::PlayQueue;
/// What:
/// `use crate::playback_mode::PlaybackMode;` imports the exported mode enum.
/// Why:
/// Kotlin sends and reads the mode by variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaybackMode } from './playback_mode';
/// ```
use crate::playback_mode::PlaybackMode;
/// What:
/// `use crate::scope::Scope;` imports the stretch scope for page indices.
/// Why:
/// one page's indices become one compact scope inside the batch install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Scope } from './scope';
/// ```
use crate::scope::Scope;

/// One page sent from Kotlin in an install call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QueuePage = { identity: string; indices: Uint32Array };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct QueuePage {
    /// The page's stable name,
    /// such as `folder:Albums` or `root:A`.
    pub identity: String,
    /// The load-order indices of the tracks on this page.
    pub indices: Vec<u32>,
}

/// What:
/// `queue_page` turns one Kotlin page into the crate's page record.
/// Why:
/// converting every page with `.map(queue_page)` has no closure and no push loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queuePage = ([count, page]) => new Page(page.identity, Scope.within(page.indices, count));
/// ```
fn queue_page(pair: (usize, QueuePage)) -> Page {
    let count: usize = pair.0;
    let page: QueuePage = pair.1;
    let scope: Scope = Scope::within(page.indices.into_iter().map(position_from_wide), count);
    return Page {
        identity: page.identity,
        scope,
    };
}

/// Turn a Kotlin index into the machine index the queue uses.
fn position_from_wide(value: u32) -> usize {
    return value as usize;
}

/// Turn a queue index into the 32-bit number Kotlin receives.
fn position_as_wide(value: usize) -> u32 {
    return value as u32;
}

/// The stored name of a playback mode,
/// as the session file and preferences keep it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function playbackModeStoredName(mode: PlaybackMode): string { return mode.storedName; }
/// ```
#[uniffi::export]
pub fn playback_mode_stored_name(mode: PlaybackMode) -> String {
    // What: delegate to the crate's own stored name.
    // Why:  one set of strings for every platform.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return storedName(mode);
    // ```
    return mode.stored_name().to_string();
}

/// The playback mode for a stored name;
/// an unknown or empty name gives In order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function playbackModeFromStoredName(name: string): PlaybackMode { ... }
/// ```
#[uniffi::export]
pub fn playback_mode_from_stored_name(name: String) -> PlaybackMode {
    // What: parse the stored string, falling back to In order inside the crate.
    // Why:  a session written by another version still opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseStoredName(name);
    // ```
    return PlaybackMode::from_stored_name(&name);
}

/// What:
/// `SharedPlayQueue` is the thread-safe queue object Kotlin calls.
/// Why:
/// the controller thread changes the queue and reads what plays next through one lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SharedPlayQueue { private inner: PlayQueue; }
/// ```
#[derive(uniffi::Object)]
pub struct SharedPlayQueue {
    /// The pure queue guarded by one lock.
    inner: Mutex<PlayQueue>,
}

/// Holding the lock for one call.
impl SharedPlayQueue {
    /// Hold the queue's lock for one call,
    /// recovering the value if a caller panicked while holding it.
    fn lock(&self) -> MutexGuard<'_, PlayQueue> {
        // What: match the lock result and take the inner value on a poisoned lock.
        // Why:  one panic must not make every later queue call fail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return this.inner.lock(); } catch (poisoned) { return poisoned.intoInner(); }
        // ```
        return match self.inner.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
    }
}

/// Construction and queue operations exported to Kotlin.
#[uniffi::export]
impl SharedPlayQueue {
    /// Build an empty queue;
    /// `None` seeds from the clock and `Some` uses the given seed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(seed?: bigint) { this.inner = seed === undefined ? PlayQueue.new() : PlayQueue.withRngSeed(seed); }
    /// ```
    #[uniffi::constructor]
    pub fn new(seed: Option<u64>) -> Arc<SharedPlayQueue> {
        // What: build the pure queue with a clock or caller seed.
        // Why:  tests pass a fixed seed; the app lets the clock vary launches.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const queue = seed === undefined ? PlayQueue.new() : PlayQueue.withRngSeed(seed);
        // ```
        let queue: PlayQueue = match seed {
            Some(value) => PlayQueue::with_rng_seed(value),
            None => PlayQueue::new(),
        };
        return Arc::new(SharedPlayQueue {
            inner: Mutex::new(queue),
        });
    }

    /// Replace the queue's pages with a whole library's pages in one call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// installPages(trackCount: number, pages: QueuePage[]): void { ... }
    /// ```
    pub fn install_pages(
        &self,
        track_count: u32,
        pages: Vec<QueuePage>,
    ) {
        // What: turn every QueuePage into a crate Page whose Scope filters out-of-range indices.
        // Why:  one call installs a million-song library, not one call per song.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = trackCount; const converted = pages.map((p) => new Page(p.identity, Scope.within(p.indices, count)));
        // ```
        let count: usize = position_from_wide(track_count);
        let converted: Vec<Page> = std::iter::repeat(count)
            .zip(pages)
            .map(queue_page)
            .collect();
        // What: lock and install the pages.
        // Why:  the queue replaces its page table and keeps the chosen page when it still exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.lock().install(new Pages(count, converted));
        // ```
        self.lock().install(Pages::new(count, converted));
    }

    /// Set the displayed page from its load-order indices.
    pub fn set_page_scope(
        &self,
        indices: Vec<u32>,
    ) {
        self.lock()
            .set_page_scope(indices.into_iter().map(position_from_wide).collect());
    }

    /// Set the displayed page by its identity;
    /// an unknown identity changes nothing.
    pub fn set_page(
        &self,
        identity: String,
    ) {
        self.lock().set_page(&identity);
    }

    /// The displayed page's indices in load order.
    pub fn page_scope_indices(&self) -> Vec<u32> {
        return self
            .lock()
            .page_scope()
            .to_vec()
            .into_iter()
            .map(position_as_wide)
            .collect();
    }

    /// The first load-order index of the displayed page,
    /// or nothing.
    pub fn page_scope_first(&self) -> Option<u32> {
        return self.lock().page_scope_first().map(position_as_wide);
    }

    /// The number of pages in the installed list.
    pub fn page_count(&self) -> u32 {
        return position_as_wide(self.lock().pages().page_count());
    }

    /// The identity of page number `page`,
    /// or nothing outside the pages.
    pub fn page_identity(
        &self,
        page: u32,
    ) -> Option<String> {
        let locked: MutexGuard<'_, PlayQueue> = self.lock();
        return locked
            .pages()
            .identity_of(position_from_wide(page))
            .map(str::to_string);
    }

    /// Change the playback mode while keeping the current track current.
    pub fn set_playback_mode(
        &self,
        mode: PlaybackMode,
    ) {
        self.lock().set_playback_mode(mode);
    }

    /// The chosen playback mode.
    pub fn playback_mode(&self) -> PlaybackMode {
        return self.lock().playback_mode();
    }

    /// Select a track as current;
    /// returns it,
    /// or nothing outside the list.
    pub fn play_index(
        &self,
        track: u32,
    ) -> Option<u32> {
        return self
            .lock()
            .play_index(position_from_wide(track))
            .map(position_as_wide);
    }

    /// Restore the selected track after a rescan without replacing the displayed page.
    pub fn restore_index_preserving_page(
        &self,
        track: u32,
    ) -> Option<u32> {
        return self
            .lock()
            .restore_index_preserving_page(position_from_wide(track))
            .map(position_as_wide);
    }

    /// Move the cursor to a slot of the current play order.
    pub fn move_cursor_to(
        &self,
        slot: u32,
    ) -> Option<u32> {
        return self
            .lock()
            .move_cursor_to(position_from_wide(slot))
            .map(position_as_wide);
    }

    /// Drop the current selection.
    pub fn clear_selection(&self) {
        self.lock().clear_selection();
    }

    /// The current track's load-order index,
    /// or nothing.
    pub fn current_index(&self) -> Option<u32> {
        return self.lock().current_index().map(position_as_wide);
    }

    /// The cursor's slot in the play order,
    /// or nothing.
    pub fn cursor_position(&self) -> Option<u32> {
        return self.lock().cursor_position().map(position_as_wide);
    }

    /// Step to the next track after a natural end or a manual Next.
    pub fn advance(
        &self,
        natural: bool,
    ) -> Option<u32> {
        return self.lock().advance(natural).map(position_as_wide);
    }

    /// The track `advance` with the same `natural` will return next,
    /// without moving.
    pub fn peek_next(
        &self,
        natural: bool,
    ) -> Option<u32> {
        return self.lock().peek_next(natural).map(position_as_wide);
    }

    /// The one track worth reading into memory ahead of playback.
    pub fn peek_worth_reading_ahead(&self) -> Option<u32> {
        return self.lock().peek_worth_reading_ahead().map(position_as_wide);
    }

    /// Step backward through the scope or the shuffle history.
    pub fn prev(&self) -> Option<u32> {
        return self.lock().prev().map(position_as_wide);
    }

    /// The first track of the displayed page,
    /// or the list when no page is shown.
    pub fn first_in_scope(&self) -> Option<u32> {
        return self.lock().first_in_scope().map(position_as_wide);
    }

    /// Put the cursor on the first track of the scope.
    pub fn rewind_scope(&self) -> Option<u32> {
        return self.lock().rewind_scope().map(position_as_wide);
    }

    /// How many slots the play order holds.
    pub fn playback_order_len(&self) -> u32 {
        return position_as_wide(self.lock().playback_order_len());
    }

    /// The number that changes whenever the play order's list of tracks changes.
    pub fn playback_order_revision(&self) -> u64 {
        return self.lock().playback_order_revision();
    }

    /// Up to `count` tracks starting at slot `start` of the play order,
    /// in one call.
    pub fn playback_order_range(
        &self,
        start: u32,
        count: u32,
    ) -> Vec<u32> {
        return self
            .lock()
            .playback_order_range(position_from_wide(start), position_from_wide(count))
            .into_iter()
            .map(position_as_wide)
            .collect();
    }

    /// Up to `count` tracks starting at slot `start` of the play order,
    /// each as four little-endian bytes,
    /// so a million-song order crosses the bridge as a compact array rather than one boxed number per slot.
    pub fn playback_order_range_packed(
        &self,
        start: u32,
        count: u32,
    ) -> Vec<u8> {
        // What: gather the window's slots first, then write each 32-bit index as four bytes.
        // Why:  the packed form crosses UniFFI as a Kotlin `ByteArray` with no per-number wrapper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out = new Uint8Array(window.length * 4);
        // window.forEach((slot, i) => new DataView(out.buffer).setUint32(i * 4, slot, true));
        // return out;
        // ```
        let positions: Vec<usize> = self
            .lock()
            .playback_order_range(position_from_wide(start), position_from_wide(count));
        let mut packed: Vec<u8> = Vec::with_capacity(positions.len() * 4);
        for position in positions {
            // What: write the slot's 32-bit value in little-endian order.
            // Why:  Kotlin reads the same four bytes with its own little-endian decode.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // out.set(Uint8Array.from([slot & 255, (slot >>> 8) & 255, (slot >>> 16) & 255, (slot >>> 24) & 255]), at);
            // ```
            packed.extend_from_slice(&position_as_wide(position).to_le_bytes());
        }
        return packed;
    }
}

/// What:
/// `#[cfg(test)] #[path = "uniffi_ffi_tests.rs"] mod tests;` declares the FFI surface tests.
/// Why:
/// the exported queue operations are checked through the same object Kotlin calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // uniffi_ffi.unit.test.ts
/// ```
#[cfg(test)]
#[path = "uniffi_ffi_tests.rs"]
mod tests;
