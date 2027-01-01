//! The play queue:
//! which track plays next,
//! which played before,
//! and how the playback mode and the displayed page shape that order,
//! with no track paths,
//! audio or I/O.
//!
//! What:
//! `PlayQueue` holds the track count,
//! the pages,
//! the displayed page scope,
//! the playback order and the cursor,
//! and exposes the cursor,
//! mode and page operations both players share.
//! Why:
//! the desktop and Android players each kept this model in their own language,
//! and the two answers drifted apart;
//! this crate owns the one answer,
//! including the shuffle history and the page scope.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class PlayQueue { /* play-queue model */ }
//! ```

/// What:
/// `use crate::pages::Pages;` imports the page table made with the list.
/// Why:
/// the queue asks which page holds a track and which tracks a page holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pages } from './pages';
/// ```
use crate::pages::Pages;

/// What:
/// `use crate::playback_mode::PlaybackMode;` imports the mode enum.
/// Why:
/// the scope and the order follow the chosen playback mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlaybackMode } from './playback_mode';
/// ```
use crate::playback_mode::PlaybackMode;

/// What:
/// `use crate::scope::Scope;` imports the set of track positions held as stretches.
/// Why:
/// the displayed page and the sequential order are scopes,
/// not per-track lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Scope } from './scope';
/// ```
use crate::scope::Scope;

/// Imports the play order type from the scope and order child module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayOrder } from './queue_order';
/// ```
use queue_order::PlayOrder;

/// The play queue:
/// a track count,
/// its pages,
/// and the cursor over the current order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlayQueue {
///   private pages: Pages;
///   private order: PlayOrder;
///   private pos: number | null;
///   private mode: PlaybackMode;
///   private pageScope: Scope;
///   private sequentialStart: number;
///   private rngState: bigint;
///   private cycleStart: number;
/// }
/// ```
pub struct PlayQueue {
    /// The pages of the installed list and the number of tracks.
    pages: Pages,
    /// The current scope's play order or shuffle history.
    order: PlayOrder,
    /// The cursor's slot in `order`,
    /// or nothing when nothing is selected.
    pos: Option<usize>,
    /// The chosen playback mode.
    mode: PlaybackMode,
    /// Load-order indices belonging to the displayed page.
    page_scope: Scope,
    /// First repeatable slot after any retained off-page current-track prelude.
    sequential_start: usize,
    /// Running state of the xorshift64 random generator.
    rng_state: u64,
    /// Where in `order` the current shuffle cycle began.
    cycle_start: usize,
    /// A shuffle pick drawn for a peek and not yet committed to the history.
    pending_shuffle: Option<usize>,
    /// Whether `pending_shuffle` starts a new cycle when committed.
    pending_starts_cycle: bool,
    /// The random state before `pending_shuffle` was drawn,
    /// restored when it is dropped.
    pending_rng_before: u64,
    /// How many times the play order's list of tracks changed,
    /// so a caller can tell an unchanged order without copying its slots.
    /// `u64` is the standard 64-bit whole number (`u32` and `i32` are its narrower siblings);
    /// a wrapping 64-bit counter never runs out of distinct values in a listening session.
    order_revision: u64,
}

/// What:
/// `order_slot_track` reads one slot of a play order.
/// Why:
/// collecting a window of slots with `.map(order_slot_track)` has no closure and no push loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const orderSlotTrack = ([slot, queue]) => queue.order.at(slot);
/// ```
fn order_slot_track(pair: (usize, &PlayQueue)) -> usize {
    return pair.1.order.at(pair.0);
}

/// Construction and the small state readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlayQueue { /* new, withRngSeed, len, isEmpty, playbackMode, currentIndex */ }
/// ```
impl PlayQueue {
    /// Create an empty queue seeded from the clock so first-run shuffles differ between launches.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): PlayQueue { return PlayQueue.withRngSeed(seedFromClock()); }
    /// ```
    pub fn new() -> PlayQueue {
        // What: read the wall clock and keep its nanoseconds in the low 64 bits.
        // Why:  a changing seed makes successive launches shuffle differently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sinceEpoch = Date.now();
        // ```
        let since_epoch = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        // What: match the clock result, falling back to a non-zero constant.
        // Why:  xorshift must never start at zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seed = ok ? elapsedNanos : 0x9e3779b97f4a7c15n;
        // ```
        let seed: u64 = match since_epoch {
            Ok(elapsed) => elapsed.as_nanos() as u64,
            Err(_clock_before_epoch) => 0x9e3779b97f4a7c15,
        };
        // What: build with that seed.
        // Why:  share construction with the testing constructor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return PlayQueue.withRngSeed(seed);
        // ```
        return PlayQueue::with_rng_seed(seed);
    }

    /// Build an empty queue with a caller-chosen random seed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static withRngSeed(seed: bigint): PlayQueue { ... }
    /// ```
    pub fn with_rng_seed(seed: u64) -> PlayQueue {
        // What: build the empty queue, replacing a zero seed with one.
        // Why:  a zero xorshift state stays zero forever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { pages: emptyPages, order: emptyOrder, pos: null, mode: 'in_order',
        //          pageScope: emptyScope, sequentialStart: 0,
        //          rngState: seed === 0n ? 1n : seed, cycleStart: 0 };
        // ```
        return PlayQueue {
            pages: Pages::default(),
            order: PlayOrder::default(),
            pos: None,
            mode: PlaybackMode::InOrder,
            page_scope: Scope::default(),
            sequential_start: 0,
            rng_state: if seed == 0 { 1 } else { seed },
            cycle_start: 0,
            pending_shuffle: None,
            pending_starts_cycle: false,
            pending_rng_before: 0,
            order_revision: 0,
        };
    }

    /// Records that the play order's list of tracks changed.
    pub(super) fn note_order_changed(&mut self) {
        // What: add one to the revision, wrapping only after the largest `u64`.
        // Why:  a caller that holds a copy of the order compares the number instead of every slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.orderRevision = (this.orderRevision + 1n) & 0xffffffffffffffffn;
        // ```
        self.order_revision = self.order_revision.wrapping_add(1);
    }

    /// Advances and returns one xorshift64 number.
    fn next_rand(&mut self) -> u64 {
        // What: copy the state into a local, mix it with three shifts and XORs, then store it back.
        // Why:  a dependency-free generator stays seedable and deterministic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let x = this.rngState;
        // x ^= x << 13n; x ^= x >> 7n; x ^= x << 17n;
        // this.rngState = x; return x;
        // ```
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        return x;
    }

    /// How many tracks the installed list holds.
    pub fn len(&self) -> usize {
        return self.pages.count();
    }

    /// Whether the installed list has no tracks.
    pub fn is_empty(&self) -> bool {
        return self.pages.count() == 0;
    }

    /// The chosen playback mode.
    pub fn playback_mode(&self) -> PlaybackMode {
        return self.mode;
    }

    /// The page table of the installed list.
    pub fn pages(&self) -> &Pages {
        return &self.pages;
    }

    /// The load-order index of the current track,
    /// or nothing.
    pub fn current_index(&self) -> Option<usize> {
        // What: read the cursor, then the order slot it points at.
        // Why:  the cursor is a slot in the order, not a load-order index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.pos === null ? null : this.order.at(this.pos);
        // ```
        let position = self.pos?;
        return Some(self.order.at(position));
    }

    /// The cursor slot in the play order,
    /// or nothing.
    pub fn cursor_position(&self) -> Option<usize> {
        return self.pos;
    }

    /// How many slots the play order holds.
    pub fn playback_order_len(&self) -> usize {
        return self.order.len();
    }

    /// The number that changes whenever the play order's list of tracks changes.
    pub fn playback_order_revision(&self) -> u64 {
        return self.order_revision;
    }

    /// The track indices of `count` order slots from `start`,
    /// as available.
    pub fn playback_order_range(
        &self,
        start: usize,
        count: usize,
    ) -> Vec<usize> {
        // What: clamp the start to the order length and walk to the clamped end.
        // Why:  reading a window must not panic at either edge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const from = Math.min(start, this.order.length);
        // const to = Math.min(from + count, this.order.length);
        // const out = []; for (let i = from; i < to; i++) out.push(this.order.at(i)); return out;
        // ```
        let from: usize = start.min(self.order.len());
        let to: usize = from.saturating_add(count).min(self.order.len());
        return (from..to)
            .zip(std::iter::repeat(self))
            .map(order_slot_track)
            .collect();
    }

    /// The displayed page's load-order scope,
    /// empty when no page is shown.
    pub fn page_scope(&self) -> &Scope {
        return &self.page_scope;
    }

    /// The first load-order index of the displayed page,
    /// or nothing.
    pub fn page_scope_first(&self) -> Option<usize> {
        return self.page_scope.first();
    }
}

/// Installing a list,
/// choosing the mode,
/// the displayed page and the playing track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlayQueue { /* install, clearSelection, setPlaybackMode, setPage, setPageScope, playIndex */ }
/// ```
impl PlayQueue {
    /// Replace the pages with those of a newly installed list,
    /// keeping the chosen page by its identity or by its place among the pages.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// install(pages: Pages): void { ... }
    /// ```
    pub fn install(
        &mut self,
        pages: Pages,
    ) {
        // What: remember which page was chosen in the old list before replacing it.
        // Why:  the window should keep showing the same folder after a rescan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const previous = this.pageScope.length ? this.pages.pageOf(this.pageScope.first()) : null;
        // const identity = previous !== null ? this.pages.identityOf(previous) : null;
        // const hadPage = this.pageScope.length > 0;
        // ```
        let previous: Option<usize> = match self.page_scope.first() {
            Some(first) => self.pages.page_of(first),
            None => None,
        };
        let identity: Option<String> = match previous {
            Some(page) => self.pages.identity_of(page).map(str::to_string),
            None => None,
        };
        let had_page: bool = !self.page_scope.is_empty();
        // What: put the new pages in place.
        // Why:  every lookup below uses the new list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pages = pages;
        // ```
        self.pages = pages;
        // What: with no page shown before, keep none and anchor on the first track.
        // Why:  the first open has no chosen page to restore.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!hadPage) { this.pageScope = emptyScope; this.rebuildScopeOrder(0); return; }
        // ```
        if !had_page {
            self.page_scope = Scope::default();
            self.rebuild_scope_order(Some(0));
            return;
        }
        // What: find the old page's identity in the new list.
        // Why:  a page keeps its identity across a rescan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = identity !== null ? this.pages.pageWithIdentity(identity) : null;
        // ```
        let found: Option<usize> = match identity {
            Some(wanted) => self.pages.page_with_identity(&wanted),
            None => None,
        };
        // What: use the identity match, else the old page number clamped to the new pages.
        // Why:  a replaced folder still leaves the user near the same place in the tab order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = found ?? (previous === null || !this.pages.pageCount()
        //   ? null : Math.min(previous, this.pages.pageCount() - 1));
        // ```
        let page: Option<usize> = match (found, previous) {
            (Some(position), _) => Some(position),
            (None, Some(position)) if self.pages.page_count() > 0 => {
                Some(position.min(self.pages.page_count().saturating_sub(1)))
            }
            _ => None,
        };
        // What: adopt that page's scope, then anchor the order on the first track.
        // Why:  an empty page table leaves the scope empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pageScope = page === null ? emptyScope : this.pages.scopeOf(page);
        // this.rebuildScopeOrder(0);
        // ```
        self.page_scope = match page {
            Some(position) => self.pages.scope_of(position),
            None => Scope::default(),
        };
        self.rebuild_scope_order(Some(0));
    }

    /// Drop the current selection so no track is current until one is chosen.
    pub fn clear_selection(&mut self) {
        // What: rebuild with no anchor.
        // Why:  one method owns the empty-order and cursor invariant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.rebuildScopeOrder(null);
        // ```
        self.rebuild_scope_order(None);
    }

    /// Change the playback mode while keeping the current track current.
    pub fn set_playback_mode(
        &mut self,
        mode: PlaybackMode,
    ) {
        // What: return early when the mode is already set.
        // Why:  a no-op must not reshuffle or move the cursor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (mode === this.mode) return;
        // ```
        if mode == self.mode {
            return;
        }
        // What: remember the current track, switch the mode and rebuild around it.
        // Why:  changing shuffle must not interrupt the current song.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const current = this.currentIndex(); this.mode = mode; this.rebuildScopeOrder(current);
        // ```
        let current = self.current_index();
        self.mode = mode;
        self.rebuild_scope_order(current);
    }

    /// Set the displayed page's scope from its load-order indices.
    pub fn set_page_scope(
        &mut self,
        indices: Vec<usize>,
    ) {
        // What: keep only positions inside the list and join neighbours into stretches.
        // Why:  the cost follows the size of the given page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.takePageScope(scopeOf(indices.filter((i) => i < this.pages.count())));
        // ```
        let count: usize = self.pages.count();
        self.take_page_scope(Scope::within(indices, count));
    }

    /// Take the page with this identity as the displayed one;
    /// an unknown identity changes nothing.
    pub fn set_page(
        &mut self,
        identity: &str,
    ) {
        // What: look the identity up, else leave the page scope as it is.
        // Why:  a stale tab message must not clear the scope.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = this.pages.pageWithIdentity(identity);
        // if (page === null) return;
        // this.takePageScope(this.pages.scopeOf(page));
        // ```
        let Some(page) = self.pages.page_with_identity(identity) else {
            return;
        };
        self.take_page_scope(self.pages.scope_of(page));
    }

    /// Replace the displayed page scope,
    /// rebuilding the order where it follows the page.
    fn take_page_scope(
        &mut self,
        valid: Scope,
    ) {
        // What: take the new scope unless it equals the current one.
        // Why:  redrawing the same page should not rebuild or drop a peek.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (valid.sameAs(this.pageScope)) return;
        // ```
        if valid.same_as(&self.page_scope) {
            return;
        }
        self.page_scope = valid;
        // What: in shuffle-page, drop a peek drawn from the old page and keep the history.
        // Why:  a prefetched pick from the old page must not play after the page changed,
        //       while the current track and what already played stay as they were.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.mode === 'shuffle_page') { this.dropPendingShuffle(); return; }
        // ```
        if self.mode == PlaybackMode::ShufflePage {
            self.drop_pending_shuffle();
            return;
        }
        // What: in shuffle-all the page does not shape the order, so leave it.
        // Why:  the scope is the whole list and the history is unaffected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.mode === 'shuffle_all') return;
        // ```
        if self.mode == PlaybackMode::ShuffleAll {
            return;
        }
        // What: in a sequential mode rebuild the scope around the current track.
        // Why:  In order and Repeat walk the new page while keeping the current track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const current = this.currentIndex(); this.rebuildScopeOrder(current);
        // ```
        let current = self.current_index();
        self.rebuild_scope_order(current);
    }

    /// Select a track as current,
    /// switching the playback scope when it is on another page.
    pub fn play_index(
        &mut self,
        track: usize,
    ) -> Option<usize> {
        // What: ignore an index outside the list.
        // Why:  a stale row message must not corrupt the cursor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (track >= this.pages.count()) return null;
        // ```
        if track >= self.pages.count() {
            return None;
        }
        // What: if the track is outside the displayed page, adopt its page.
        // Why:  clicking another page switches the playback scope to that page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pageScope.indexOf(track) < 0) this.pageScope = this.pages.scopeForPosition(track);
        // ```
        if self.page_scope.place_of(track).is_none() {
            self.page_scope = self.pages.scope_for_position(track);
        }
        // What: in a sequential mode move to the existing slot or rebuild; in shuffle rebuild at the track.
        // Why:  a sequential scope already holds every track of its page,
        //       while a shuffle history restarts from a clicked track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.mode === 'in_order' || this.mode === 'repeat') {
        //   const p = this.order.placeOf(track);
        //   if (p !== null) { this.dropPendingShuffle(); this.pos = p; } else this.rebuildScopeOrder(track);
        // } else this.rebuildScopeOrder(track);
        // ```
        if self.mode == PlaybackMode::InOrder || self.mode == PlaybackMode::Repeat {
            match self.order.place_of(track) {
                Some(position) => {
                    self.drop_pending_shuffle();
                    self.pos = Some(position);
                }
                None => self.rebuild_scope_order(Some(track)),
            }
        } else {
            self.rebuild_scope_order(Some(track));
        }
        return Some(track);
    }

    /// Restore a relocated selected track without replacing the displayed-page scope.
    pub fn restore_index_preserving_page(
        &mut self,
        track: usize,
    ) -> Option<usize> {
        // What: reject an index outside the list, else rebuild around it with the page kept.
        // Why:  a scan that renames or moves the selected file keeps the folder shown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (track >= this.pages.count()) return null;
        // this.rebuildScopeOrder(track); return track;
        // ```
        if track >= self.pages.count() {
            return None;
        }
        self.rebuild_scope_order(Some(track));
        return Some(track);
    }

    /// Put the cursor on a slot of the current play order when it exists.
    pub fn move_cursor_to(
        &mut self,
        slot: usize,
    ) -> Option<usize> {
        // What: refuse a slot past the end, else drop any peek and move the cursor there.
        // Why:  the cursor can step through existing history without redrawing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (slot >= this.order.length) return null;
        // this.dropPendingShuffle(); this.pos = slot; return this.order.at(slot);
        // ```
        if slot >= self.order.len() {
            return None;
        }
        self.drop_pending_shuffle();
        self.pos = Some(slot);
        return Some(self.order.at(slot));
    }
}

/// Lets `PlayQueue::default()` work and matches the seeded constructor.
impl Default for PlayQueue {
    /// Build an empty queue seeded from the clock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static default(): PlayQueue { return PlayQueue.new(); }
    /// ```
    fn default() -> PlayQueue {
        return PlayQueue::new();
    }
}

/// The scope and shuffle-order half of the queue.
#[path = "queue_order.rs"]
mod queue_order;

/// The cursor and transport half of the queue.
#[path = "queue_transport.rs"]
mod queue_transport;

/// What:
/// `#[cfg(test)] #[path = "play_queue_tests.rs"] mod tests;` declares the test-only sidecar module.
/// Why:
/// the queue behavior tests live beside the module without enlarging it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // play_queue.unit.test.ts
/// ```
#[cfg(test)]
#[path = "play_queue_tests.rs"]
mod tests;
