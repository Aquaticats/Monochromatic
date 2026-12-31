//! The scope and the play order of the queue:
//! which tracks a playback mode walks and in what order.
//!
//! What:
//!  `impl PlayQueue` methods that compute the scope of an anchor track,
//!  draw the next shuffle pick without replacement,
//!  and rebuild the order of the scope when the mode,
//!  the page or the tracks change.
//! Why:
//!  They are the part of the queue that the shuffle history rests on,
//!  and they are split off the cursor and transport methods in `play_queue.rs` so that neither file grows past the line limit.
//!  The module is a child of `play_queue`,
//! so it reaches the private fields of `PlayQueue` without widening them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class PlayQueue { scopeIndices(anchor) {} drawNextShuffle(current) {} rebuildScopeOrder(anchor) {} }
//! ```

/// What:
///     `Scope` is a set of list positions held as stretches.
/// Why:
///     the scope and the play order are held as scopes,
///     not as one number for each track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Scope } from './scope';
/// ```
use crate::scope::Scope;

/// What:
/// `place_in_scope` gives the place one history track holds in a scope,
/// when it holds it.
/// Why:
/// collecting the played places with `.filter_map(place_in_scope)` has no closure,
/// and no push loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placeInScope = ([track, scope]) => scope.placeOf(track);
/// ```
fn place_in_scope(pair: (&usize, &Scope)) -> Option<usize> {
    return pair.1.place_of(*pair.0);
}

/// The order of play:
/// either a scope in its own order,
/// perhaps with one track from outside it first,
/// or the history of a shuffle.
#[derive(Debug, Default)]
pub(super) struct PlayOrder {
    /// The current track from outside the scope,
    /// shown first.
    /// `Option` is "a number or nothing".
    prelude: Option<usize>,
    /// The tracks in load order,
    /// when not shuffled.
    scope: Scope,
    /// The tracks in the order they were drawn,
    /// when shuffled;
    /// then the other two are empty.
    history: Vec<usize>,
}

/// Reading and changing the order of play.
impl PlayOrder {
    /// A scope walked in order,
    /// after `prelude` if there is one.
    fn of_scope(
        prelude: Option<usize>,
        scope: Scope,
    ) -> PlayOrder {
        // `Vec::new()` is an empty growable array.
        return PlayOrder {
            prelude,
            scope,
            history: Vec::new(),
        };
    }

    /// A shuffle history that starts with `first`.
    fn of_history(first: usize) -> PlayOrder {
        // `vec![first]` is the array of one element.
        return PlayOrder {
            prelude: None,
            scope: Scope::default(),
            history: vec![first],
        };
    }

    /// How many slots the order has.
    pub(super) fn len(&self) -> usize {
        // `usize::from(bool)` is one for true and zero for false.
        return self.history.len() + usize::from(self.prelude.is_some()) + self.scope.len();
    }

    /// Whether there is nothing to play.
    pub(super) fn is_empty(&self) -> bool {
        return self.len() == 0;
    }

    /// The track in slot `slot`,
    /// which must be below `len`.
    pub(super) fn at(
        &self,
        slot: usize,
    ) -> usize {
        // `!self.history.is_empty()` says a shuffle is under way.
        if !self.history.is_empty() {
            return self.history[slot];
        }
        // What:     `match self.prelude` handles "there is a track before the scope" apart from "there is none".
        // Why:      the prelude takes slot zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (prelude === null) return scope.at(slot); return slot === 0 ? prelude : scope.at(slot - 1);
        // ```
        return match self.prelude {
            Some(first) if slot == 0 => first,
            Some(_) => self.scope.at(slot - 1),
            None => self.scope.at(slot),
        };
    }

    /// Append a shuffle pick.
    pub(super) fn push(
        &mut self,
        track: usize,
    ) {
        self.history.push(track);
    }

    /// Take the track from outside the scope away.
    pub(super) fn drop_prelude(&mut self) {
        // `None` is "nothing".
        self.prelude = None;
    }

    /// The first slot that holds `track`.
    pub(super) fn place_of(
        &self,
        track: usize,
    ) -> Option<usize> {
        if !self.history.is_empty() {
            // `position` is the standard library's `indexOf`; `*held` reads the number behind the reference.
            for (slot, held) in self.history.iter().enumerate() {
                // `*held` reads the number behind the reference.
                if *held == track {
                    return Some(slot);
                }
            }
            return None;
        }
        if self.prelude == Some(track) {
            return Some(0);
        }
        // `?` leaves with nothing when the scope does not hold the track.
        let at: usize = self.scope.place_of(track)?;
        return Some(at + usize::from(self.prelude.is_some()));
    }
}

/// Imports everything the queue module declares,
/// whose `PlayQueue` this module extends.
use super::*;

/// What:
///      `impl PlayQueue { ... }`.
///  The scope and order half of the queue (a SECOND inherent `impl` block for `PlayQueue`,
///  whose first half is in `play_queue.rs`).
/// Why:
///       Keep the shuffle history apart from the cursor methods without one huge file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlayQueue { /* scope_indices, draw_next_shuffle, rebuild_scope_order */ }
/// ```
impl PlayQueue {
    /// What:
    ///      `fn scope_indices(&self, anchor: usize) -> Vec<usize>` returns the
    ///           load-order indices that make up the playback scope around the `anchor` track,
    ///  in ascending load order.
    ///  Private helper.
    /// Why:
    ///       `All` scopes the whole queue;
    ///  `Off`/`WithinPage` scope the anchor's page
    ///           (its top-level folder / letter bucket),
    ///  so playback stays inside one folder
    ///           unless shuffling everything.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private scopeIndices(anchor: number): number[] {
    ///   if (this.shuffle === "all") return [...Array(this.tracks.length).keys()];
    ///   const pages = paginate(this.displayPaths());
    ///   const p = pageOfIndex(pages, anchor);
    ///   return p === null
    ///     ? [...Array(this.tracks.length).keys()]
    ///     : pages[p].entries.map(e => e.index);
    /// }
    /// ```
    pub(super) fn scope_indices(
        &self,
        anchor: usize,
    ) -> Scope {
        // What:     `Scope::whole(n)` is every position of the list as one stretch.
        // Why:      shuffling everything walks the whole list, whatever page the anchor is on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.shuffle === "all") return wholeScope(this.pages.count());
        // ```
        if self.mode == PlaybackMode::ShuffleAll {
            return Scope::whole(self.pages.count());
        }
        if !self.page_scope.is_empty() {
            // `clone()` copies two pointers and a number, however large the page.
            return self.page_scope.clone();
        }
        return self.pages.scope_for_position(anchor);
    }

    /// What:
    ///      `fn draw_next_shuffle(&mut self, current: usize) -> usize`.
    ///  Choose the next shuffle track JUST IN TIME and WITHOUT REPLACEMENT:
    ///  a uniformly random scope track not yet played this cycle;
    ///  when the cycle is exhausted,
    ///  start a fresh one
    ///           (avoiding an immediate repeat of `current` unless the scope has one track).
    ///  It keeps the pick as a pending peek until `take_shuffle_pick` commits it.
    /// Why:
    ///       Replaces the precomputed shuffled permutation with one pick at a time,
    ///  so live queue changes need no order bookkeeping;
    ///  keeping the pick out of the history means reading ahead does not change the published playback order before the track changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private drawNextShuffle(current: number): number {
    ///   const scope = this.scopeIndices(current);
    ///   const played = new Set(this.order.slice(this.cycleStart));
    ///   let remaining = scope.filter((i) => !played.has(i));
    ///   if (remaining.length === 0) {
    ///     this.cycleStart = this.order.length;
    ///     remaining = scope.filter((i) => i !== current);
    ///     if (remaining.length === 0) remaining = scope;
    ///   }
    ///   return remaining[Number(this.nextRand() % BigInt(remaining.length))];
    /// }
    /// ```
    pub(super) fn draw_next_shuffle(
        &mut self,
        current: usize,
    ) -> usize {
        // What:     `let scope = self.scope_indices(current);`. The scope's load-order indices
        //           (the page for `WithinPage`, the whole queue for `All`).
        // Why:      The pool to pick from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scope = this.scopeIndices(current);
        // ```
        let scope: Scope = self.scope_indices(current);
        // What:     `self.order.history[self.cycle_start..]` is the part of the history from this cycle on. Each played
        //           track that the scope holds is turned into its place in the scope, then the places are sorted
        //           and repeats removed (`sort_unstable`, `dedup`).
        // Why:      the pick is made among the places not listed here, so its cost grows with what was played,
        //           not with the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let played = [...new Set(history.slice(cycleStart).map((t) => scope.placeOf(t)).filter(isPlace))].sort();
        // ```
        let mut played: Vec<usize> = self.order.history[self.cycle_start..]
            .iter()
            .zip(std::iter::repeat(&scope))
            .filter_map(place_in_scope)
            .collect();
        played.sort_unstable();
        played.dedup();
        // What: `let mut starts_cycle = false;` records whether this draw begins a new cycle.
        // Why:  the cycle boundary must move only when the pick is committed to the history.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let startsCycle = false;
        // ```
        let mut starts_cycle: bool = false;
        if played.len() == scope.len() {
            // What:     `starts_cycle = true;` marks the fresh cycle.
            // Why:      every track of the scope has played once; only the current one is left out of the next draw.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // startsCycle = true; played = [scope.placeOf(current)];
            // ```
            starts_cycle = true;
            // `into_iter().collect()` turns "a place or nothing" into a list of zero or one.
            played = scope.place_of(current).into_iter().collect();
            if played.len() == scope.len() {
                // A scope of the current track alone plays it again.
                played.clear();
            }
        }
        // What:     `next_rand() % count` is a number below the count of places not played.
        // Why:      each of them is as likely as the others.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let place = Number(this.nextRand() % BigInt(scope.length - played.length));
        // ```
        let mut place: usize = (self.next_rand() % (scope.len() - played.len()) as u64) as usize;
        // What:     walk the played places in rising order and step over each one at or before the pick.
        // Why:      this turns "the j-th place not played" into a place of the scope.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const skip of played) if (skip <= place) place += 1; else break;
        // ```
        for skip in played {
            if skip > place {
                break;
            }
            place += 1;
        }
        // What: `let pick = scope.at(place);` turns the unplayed place into its track index.
        // Why:  the caller stores the track index, not a place in a scope that may change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pick = scope.at(place);
        // ```
        let pick: usize = scope.at(place);
        // What: remember the drawn pick and whether it starts a new cycle.
        // Why:  a repeated peek returns the same track and a cursor move can drop it cleanly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingShuffle = pick; this.pendingStartsCycle = startsCycle;
        // ```
        self.pending_shuffle = Some(pick);
        self.pending_starts_cycle = starts_cycle;
        return pick;
    }

    /// The next shuffle pick for a peek:
    /// draw it once and keep it until `advance` takes it.
    pub(super) fn prefetch_next_shuffle(
        &mut self,
        current: usize,
    ) -> usize {
        // What: `if let Some(pick) = self.pending_shuffle` returns a pick already drawn.
        // Why:  reading ahead repeatedly must not consume another random number or change the next track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pendingShuffle !== null) return this.pendingShuffle;
        // ```
        if let Some(pick) = self.pending_shuffle {
            return pick;
        }
        // What: `let before = self.rng_state;` remembers the random state before the draw.
        // Why:  dropping the peek later restores it so peeking stays an observation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = this.rngState;
        // ```
        let before: u64 = self.rng_state;
        // What: draw the pick and record the state it came from.
        // Why:  an uncommitted peek must not change the next pick after a cursor move.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pick = this.drawNextShuffle(current); this.pendingRngBefore = before; return pick;
        // ```
        let pick: usize = self.draw_next_shuffle(current);
        self.pending_rng_before = before;
        return pick;
    }

    /// Take the pending shuffle pick and move the cycle boundary when it starts a new cycle.
    pub(super) fn take_shuffle_pick(
        &mut self,
        current: usize,
    ) -> usize {
        // What: use the pending pick when there is one, else draw it now.
        // Why:  every advance consumes exactly one pick.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pick = this.pendingShuffle ?? this.drawNextShuffle(current);
        // ```
        let pick: usize = match self.pending_shuffle {
            Some(pending) => pending,
            None => self.draw_next_shuffle(current),
        };
        // What: clear the pending flags once the pick is taken.
        // Why:  the pick is about to enter the history.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingShuffle = null;
        // ```
        self.pending_shuffle = None;
        // What: if the pick starts a cycle, move the boundary to the history end before it is appended.
        // Why:  a peek that was dropped before this point must leave the cycle boundary where it was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pendingStartsCycle) { this.cycleStart = this.order.length; }
        // ```
        if self.pending_starts_cycle {
            self.cycle_start = self.order.len();
        }
        // What: clear the start-of-cycle flag.
        // Why:  it belongs to the picked track now committed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingStartsCycle = false;
        // ```
        self.pending_starts_cycle = false;
        return pick;
    }

    /// Forget an uncommitted peek so the next draw reflects the current scope and history.
    pub(super) fn drop_pending_shuffle(&mut self) {
        // What: restore the random state when a drawn pick was still waiting.
        // Why:  a page change or cursor move invalidates the prefetched track,
        //       and a peek that is thrown away must not shift the next random draw.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pendingShuffle !== null) this.rngState = this.pendingRngBefore;
        // ```
        if self.pending_shuffle.is_some() {
            self.rng_state = self.pending_rng_before;
        }
        // What: clear both pending fields.
        // Why:  the prefetched track is gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingShuffle = null; this.pendingStartsCycle = false;
        // ```
        self.pending_shuffle = None;
        self.pending_starts_cycle = false;
    }

    /// What:
    ///      `fn rebuild_scope_order(&mut self, anchor: Option<usize>)`.
    ///  Recompute the scope `order` (and the cursor `pos`) so that the `anchor` track stays current.
    ///  Private helper used whenever the scope might change (set_tracks,
    ///           set_playback_mode,
    ///  play_index to another page).
    /// Why:
    ///       Centralise the "what plays next,
    ///  in what order" rebuild.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private rebuildScopeOrder(anchor: number | null): void {
    ///   if (this.tracks.length === 0) { this.order = []; this.pos = null; return; }
    ///   const a = Math.min(anchor ?? 0, this.tracks.length - 1);
    ///   let scope = this.scopeIndices(a);
    ///   if (this.shuffle !== "off") this.shuffleSlice(scope);
    ///   const p = scope.indexOf(a);
    ///   this.order = scope;
    ///   this.pos = p < 0 ? 0 : p;
    /// }
    /// ```
    pub(super) fn rebuild_scope_order(
        &mut self,
        anchor: Option<usize>,
    ) {
        // What:     `self.drop_pending_shuffle();` forgets an uncommitted peek before the order is rebuilt.
        // Why:      a peek is observation only, and a rebuild changes what it was drawn from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.dropPendingShuffle();
        // ```
        self.drop_pending_shuffle();
        self.note_order_changed();
        // What:     `if self.pages.count() == 0 { self.order = Vec::new(); self.pos = None; return; }`.
        //           Empty queue: no order, no cursor.
        // Why:      Nothing to play; guard the index math below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.tracks.length) { this.order = []; this.pos = null; return; }
        // ```
        if self.pages.count() == 0 {
            self.order = PlayOrder::default();
            self.pos = None;
            self.sequential_start = 0;
            return;
        }
        // What:     `let anchor_index = match anchor { Some(a) => a, None => { ...; return; } };`.
        //           Turn the `Option<usize>` parameter into a plain `usize`, but treat a
        //           `None` anchor as "NO current track": clear the order and cursor and RETURN
        //           early (handled in the `None` arm below). `Some(a) => a` keeps a real index.
        //           (The unwrapped index gets its own name; it never shadows the parameter.)
        // Why:      `set_tracks` anchors `Some(0)`, but `clear_selection` (and toggling shuffle
        //           while nothing is selected) passes `None` to DESELECT, so a freshly opened
        //           library highlights and loads nothing until the user picks a track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (anchor === null) { this.order = []; this.pos = null; return; }
        // const a0 = anchor;
        // ```
        let anchor_index = match anchor {
            // What:     `Some(a) => a`. Unwrap a present anchor to its `usize` index.
            // Why:      We have a real track to centre the scope on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const a0 = anchor;
            // ```
            Some(a) => a,
            // What:     `None => { self.order = Vec::new(); self.pos = None; return; }`. No
            //           anchor: `Vec::new()` builds a fresh empty owned vector for `order`,
            //           `self.pos = None` nulls the cursor, and `return` exits the function.
            // Why:      Express "nothing selected" for a loaded (non-empty) queue; a later
            //           `play_index` rebuilds a real scope when the user taps a track.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.order = []; this.pos = null; return;
            // ```
            None => {
                self.order = PlayOrder::default();
                self.pos = None;
                self.sequential_start = 0;
                return;
            }
        };
        // What:     `let clamped_anchor = anchor_index.min(self.tracks.len() - 1);`. Clamp the
        //           anchor into range. `.min(x)` returns the smaller of the two. (The clamped
        //           value gets its own name too.)
        // Why:      Defensive: a stale index must not point past the tracks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const a = Math.min(a0, this.tracks.length - 1);
        // ```
        let clamped_anchor = anchor_index.min(self.pages.count() - 1);
        // What:     `if self.mode == PlaybackMode::InOrder || self.mode == PlaybackMode::Repeat { ... } else { ... }`. Off builds the
        //           full sequential scope order; the shuffle modes start a fresh play history.
        // Why:      Off is a deterministic in-order walk of the scope, while shuffle picks just
        //           in time, so its `order` begins as only the anchor and grows on `advance`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.shuffle === "off") { /* full sequential scope */ } else { /* [anchor] */ }
        // ```
        if self.mode == PlaybackMode::InOrder || self.mode == PlaybackMode::Repeat {
            // What:     `let scope = self.scope_indices(clamped_anchor);`. The scope's indices
            //           in ascending load order.
            // Why:      Off plays the scope in load order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const scope = this.scopeIndices(anchor);
            // ```
            let scope = self.scope_indices(clamped_anchor);
            // What:     The loop below sets `pos` to the position of the clamped anchor in the scope, or leaves it
            //           `None` when the scope does not hold it.
            // Why:      The cursor must point at the anchor after the rebuild.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const p = scope.indexOf(anchor);
            // ```
            // `scope.place_of` finds the anchor without listing the scope.
            let pos: Option<usize> = scope.place_of(clamped_anchor);
            if let Some(position) = pos {
                self.order = PlayOrder::of_scope(None, scope);
                self.pos = Some(position);
                self.sequential_start = 0;
            } else {
                self.order = PlayOrder::of_scope(Some(clamped_anchor), scope);
                self.pos = Some(0);
                self.sequential_start = 1;
            }
        } else {
            // What:     `self.order = vec![clamped_anchor]; self.pos = Some(0); self.cycle_start = 0;`.
            //           Begin the play history with just the anchor and open a fresh cycle.
            // Why:      Shuffle does not precompute a permutation; `advance` appends each
            //           just-in-time pick to `order`, and the anchor is the first track played.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.order = [anchor]; this.pos = 0; this.cycleStart = 0;
            // ```
            self.order = PlayOrder::of_history(clamped_anchor);
            self.pos = Some(0);
            self.cycle_start = 0;
            self.sequential_start = 0;
        }
    }
}
