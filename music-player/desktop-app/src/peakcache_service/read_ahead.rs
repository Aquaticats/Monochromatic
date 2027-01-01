//! Read-ahead planning and execution for pages wider than one cache read.
//!
//! What:
//! Tracks the last visible row window of a page,
//! plans the rows two screens ahead and one screen behind when a page does not fit one read,
//! and resolves one planned row per actor turn.
//! Why:
//! the actor thread owns the page catalog and library,
//! so writes and lookups share one owner and the scheduling needs no lock;
//! resolving one row per turn lets the actor answer a newer screen lookup before the next row.

/// Import the double-ended queue that holds pending read-ahead rows.
/// What:
///     `std::collections::VecDeque` is a growable queue with O(1) push at the back and pop at the front.
///     Its siblings are `Vec` (whose front removal shifts every later element) and `BinaryHeap` (which orders by
///     priority rather than arrival).
/// Why:
///     The read-ahead plan is filled once and drained from the front in order;
///     a queue states that intent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: const queue: ReadAheadStep[] = []; queue.push(step); queue.shift();
/// ```
use std::collections::VecDeque;

/// Import the actor state the execution methods extend.
use super::actor::ActorState;

/// What:
///     `enum ScrollDirection { Up, Down }` names which way the visible list moved on its page.
/// Why:
///     The design reads two screens ahead in the scroll direction and one screen behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScrollDirection = "up" | "down";
/// ```
///
/// Gotcha:
///     Rust enums have no `undefined` variant;
///     every scroll direction is one of these two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScrollDirection {
    /// The visible window moved toward smaller page row indices.
    Up,
    /// The visible window moved toward larger page row indices.
    Down,
}

/// What:
///     `pub(super) struct ReadAheadStep { page_slot, row_index }` names one catalog page row to read ahead.
/// Why:
///     The actor resolves one row per turn so a queued screen lookup runs before the next read-ahead row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadAheadStep = { pageSlot: number; rowIndex: number };
/// ```
pub(super) struct ReadAheadStep {
    /// Catalog slot of the page the row belongs to.
    pub(super) page_slot: usize,
    /// Index of the row in that page's walk-order rows.
    pub(super) row_index: usize,
}

/// What:
///     `pub(super) fn screen_bounds(page_rows, page_slot) -> Option<(usize, usize)>` returns the first row index and
///     one-past-last row index that one screen lookup covers on a catalog page.
/// Why:
///     A screen lookup lists the visible rows;
///     their min and one-past-max row indices are that screen's span on the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const screenBounds = (pageRows: ([number, number] | null)[], pageSlot: number): [number, number] | null => { ... };
/// ```
///
/// Gotcha:
///     The slice holds one optional catalog position per requested row,
///     so rows from another page are skipped by the same filter.
pub(super) fn screen_bounds(
    page_rows: &[Option<(usize, usize)>],
    page_slot: usize,
) -> Option<(usize, usize)> {
    // What:     Start with an empty inclusive range that no valid row can match.
    // Why:      `usize::MAX` is larger than every possible row index, so the first row always lowers it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let start = Number.MAX_SAFE_INTEGER; let end = 0;
    // ```
    let mut start: usize = usize::MAX;
    // What:     Start the one-past-last bound at zero.
    // Why:      No row means the `start < end` check below reports no screen span.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let end = 0;
    // ```
    let mut end: usize = 0;
    // What:     Visit each catalog position and keep only rows on the requested page.
    // Why:      A lookup may group rows from more than one page while each page plans its own span.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of pageRows) { if (row && row[0] === pageSlot) { ... } }
    // ```
    for page_row in page_rows {
        if let Some((row_page, row_index)) = *page_row
            && row_page == page_slot
        {
            // What:     Lower the first bound to this row when it is earlier.
            // Why:      The lookup list keeps screen order, but min does not rely on that order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // start = Math.min(start, rowIndex);
            // ```
            start = start.min(row_index);
            // What:     Raise the one-past-last bound to one after this row when it is later.
            // Why:      The half-open end lets plan loops write `start..end` directly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // end = Math.max(end, rowIndex + 1);
            // ```
            end = end.max(row_index + 1);
        }
    }
    // What:     Return the half-open span when it holds a row, otherwise `None`. Tail expression avoided.
    // Why:      `None` tells the caller this page group had no catalog rows to plan around.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return start < end ? [start, end] : null;
    // ```
    if start < end {
        return Some((start, end));
    }
    return None;
}

/// What:
///     `pub(super) struct ReadAheadState` owns the pending row steps,
///     the last visible window and the test hold flag.
/// Why:
///     Only the peak-cache actor thread touches this state,
///     so scheduling read ahead needs no mutex or channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadAheadState = {
///   pending: ReadAheadStep[];
///   lastView: [number, number] | null;
///   lastDirection: ScrollDirection;
///   paused: boolean;
/// };
/// ```
pub(super) struct ReadAheadState {
    /// Row steps still waiting to be resolved,
    /// in the order they were planned.
    pending: VecDeque<ReadAheadStep>,
    /// Catalog page slot and first visible row of the last screen lookup.
    last_view: Option<(usize, usize)>,
    /// Direction used when a screen position repeats so a resize keeps the last scroll direction.
    last_direction: ScrollDirection,
    /// True while a test holds read ahead so it can inspect a pending plan before it runs.
    paused: bool,
}

/// Methods that schedule,
/// replace and take pending read-ahead steps.
impl ReadAheadState {
    /// What:
    ///     `pub(super) fn new() -> ReadAheadState` builds an empty unpaused read-ahead state.
    /// Why:
    ///     Every actor starts with no screen window and no pending read ahead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const newReadAheadState = (): ReadAheadState => ({ pending: [], lastView: null, lastDirection: "down", paused: false });
    /// ```
    pub(super) fn new() -> ReadAheadState {
        // What:     Build the empty queue, absent last view, downward default and hold off.
        // Why:      The actor can call every method safely before its first screen lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { pending: [], lastView: null, lastDirection: "down", paused: false };
        // ```
        return ReadAheadState {
            pending: VecDeque::new(),
            last_view: None,
            last_direction: ScrollDirection::Down,
            paused: false,
        };
    }

    /// What:
    ///     `pub(super) fn reset(&mut self)` forgets pending steps,
    ///     the last visible window and the direction.
    /// Why:
    ///     A new folder scan clears the page catalog,
    ///     so stored page slots and row indices no longer name its rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reset(): void { this.pending.clear(); this.lastView = null; this.lastDirection = "down"; }
    /// ```
    pub(super) fn reset(&mut self) {
        // What:     Drop every pending step.
        // Why:      The cleared catalog's slots must not be read later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pending.clear();
        // ```
        self.pending.clear();
        // What:     Forget the last window and restore the default direction.
        // Why:      The next scan is a fresh page with no previous scroll to compare.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.lastView = null; this.lastDirection = "down";
        // ```
        self.last_view = None;
        self.last_direction = ScrollDirection::Down;
    }

    /// What:
    ///     `pub(super) fn clear_pending(&mut self)` drops every pending step without touching the last window.
    /// Why:
    ///     A newer screen lookup replaces an unstarted read ahead even when its own lookup returns early.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearPending(): void { this.pending.clear(); }
    /// ```
    pub(super) fn clear_pending(&mut self) {
        self.pending.clear();
    }

    /// What:
    ///     `pub(super) fn set_pending(&mut self, steps: Vec<ReadAheadStep>)` replaces pending steps with a new plan.
    /// Why:
    ///     Installing a newer plan replaces the unstarted remainder of an older wide page's read ahead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setPending(steps: ReadAheadStep[]): void { this.pending = new ReadAheadStepQueue(steps); }
    /// ```
    pub(super) fn set_pending(
        &mut self,
        steps: Vec<ReadAheadStep>,
    ) {
        // What:     Replace the queue with the new steps in their order.
        // Why:      Any old pending row not yet taken is discarded with the old plan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pending = steps.slice();
        // ```
        self.pending = VecDeque::from(steps);
    }

    /// What:
    ///     `pub(super) fn wants_work(&self) -> bool` reports whether the actor has an unheld pending step.
    /// Why:
    ///     The actor loop asks before it blocks so read ahead runs only between queued reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wantsWork(): boolean { return !this.paused && this.pending.length > 0; }
    /// ```
    pub(super) fn wants_work(&self) -> bool {
        // What:     Return true only when not held and at least one step remains.
        // Why:      A held plan stays unstarted for the ordering test; an empty plan needs no turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return !this.paused && this.pending.length > 0;
        // ```
        return !self.paused && !self.pending.is_empty();
    }

    /// What:
    ///     `pub(super) fn pending_len(&self) -> usize` returns how many row steps are waiting.
    /// Why:
    ///     The ordering test checks a newer screen lookup replaced the whole older plan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pendingLen(): number { return this.pending.length; }
    /// ```
    #[cfg(test)]
    pub(super) fn pending_len(&self) -> usize {
        // What:     Return the queue's length. Tail expression is avoided by an explicit return.
        // Why:      A count is all the test needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.pending.length;
        // ```
        return self.pending.len();
    }

    /// What:
    ///     `pub(super) fn set_paused(&mut self, paused: bool)` holds or releases the actor's read ahead for tests.
    /// Why:
    ///     A test can observe the screen answer before read ahead begins and replace an unstarted plan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setPaused(paused: boolean): void { this.paused = paused; }
    /// ```
    #[cfg(test)]
    pub(super) fn set_paused(
        &mut self,
        paused: bool,
    ) {
        self.paused = paused;
    }

    /// What:
    ///     `pub(super) fn take_next_step(&mut self) -> Option<ReadAheadStep>` removes and returns the next row step.
    /// Why:
    ///     Each actor turn resolves one row so a newer screen lookup arriving between rows is served first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeNextStep(): ReadAheadStep | null { return this.pending.shift() ?? null; }
    /// ```
    pub(super) fn take_next_step(&mut self) -> Option<ReadAheadStep> {
        // What:     Pop the oldest pending step, or `None` when the plan is exhausted.
        // Why:      `None` ends one read-ahead plan without an error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.pending.shift() ?? null;
        // ```
        return self.pending.pop_front();
    }

    /// What:
    ///     `pub(super) fn plan_visible(...) -> Vec<ReadAheadStep>` records one screen window and plans the rows two
    ///     screens ahead in the scroll direction and one screen behind when the page did not fit one read.
    /// Why:
    ///     The screen rows were answered first;
    ///     the returned steps name the neighboring folders to read next.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// planVisible(pageSlot, start, end, pageLen, wholePage): ReadAheadStep[] {
    ///   const direction = this.directionFor(pageSlot, start);
    ///   if (wholePage || end <= start || pageLen === 0) return [];
    ///   const len = end - start;
    ///   const rows: number[] = [];
    ///   if (direction === "down") {
    ///     for (let r = end; r < Math.min(pageLen, end + 2 * len); r++) rows.push(r);
    ///     for (let r = Math.max(0, start - len); r < start; r++) rows.push(r);
    ///   } else {
    ///     for (let r = start - 1; r >= Math.max(0, start - 2 * len); r--) rows.push(r);
    ///     for (let r = end; r < Math.min(pageLen, end + len); r++) rows.push(r);
    ///   }
    ///   return rows.map((rowIndex) => ({ pageSlot, rowIndex }));
    /// }
    /// ```
    pub(super) fn plan_visible(
        &mut self,
        page_slot: usize,
        screen_start: usize,
        screen_end: usize,
        page_len: usize,
        whole_page: bool,
    ) -> Vec<ReadAheadStep> {
        // What:     Derive this window's scroll direction and remember the window.
        // Why:      The two-screens-ahead side follows the direction the list moved, even on a fitting page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const direction = this.directionFor(pageSlot, screenStart);
        // ```
        let direction: ScrollDirection = self.direction_for(page_slot, screen_start);
        // What:     Plan nothing when the page fit one read or the window names no rows.
        // Why:      A fitting page is already cached whole, so reading further would do nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (wholePage || screenEnd <= screenStart || pageLen === 0) return [];
        // ```
        if whole_page || screen_end <= screen_start || page_len == 0 {
            return Vec::new();
        }
        // What:     Measure one screen by the page rows this visible window spans.
        // Why:      The window reports the rows it built, so its page-row span is that screen's size on the page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const screenLen = screenEnd - screenStart;
        // ```
        let screen_len: usize = screen_end - screen_start;
        // What:     Collect the planned row steps in the order the actor will resolve them.
        // Why:      Nearest-ahead rows come first so a short scroll lands on warm chunks soonest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const steps: ReadAheadStep[] = [];
        // ```
        let mut steps: Vec<ReadAheadStep> = Vec::new();
        // What:     Choose the two-ahead and one-behind sides for the derived direction.
        // Why:      Down reads after the window then before it; Up reads before the window then after it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (direction === "down") { ... } else { ... }
        // ```
        match direction {
            ScrollDirection::Down => {
                // What:     Clip two screens below the window to the page's row count.
                // Why:      Reading past the page's last row has no catalog row to resolve.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const aheadEnd = Math.min(pageLen, screenEnd + 2 * screenLen);
                // ```
                let ahead_end: usize = (screen_end + screen_len.saturating_mul(2)).min(page_len);
                // What:     Push the two ahead screens from the nearest row onward.
                // Why:      A short downward scroll needs the rows just below the screen first.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let row = screenEnd; row < aheadEnd; row++) steps.push({ pageSlot, rowIndex: row });
                // ```
                for row_index in screen_end..ahead_end {
                    steps.push(ReadAheadStep {
                        page_slot,
                        row_index,
                    });
                }
                // What:     Clip one screen above the window at the page's first row.
                // Why:      Scrolling one screen back reads the one screen before this window.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const behindStart = Math.max(0, screenStart - screenLen);
                // ```
                let behind_start: usize = screen_start.saturating_sub(screen_len);
                // What:     Push the one behind screen in page order.
                // Why:      Scrolling back one screen lands on these rows.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let row = behindStart; row < screenStart; row++) steps.push({ pageSlot, rowIndex: row });
                // ```
                for row_index in behind_start..screen_start {
                    steps.push(ReadAheadStep {
                        page_slot,
                        row_index,
                    });
                }
            }
            ScrollDirection::Up => {
                // What:     Clip two screens above the window at the page's first row.
                // Why:      Upward scrolling reads the two screens before this window.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const aheadStart = Math.max(0, screenStart - 2 * screenLen);
                // ```
                let ahead_start: usize = screen_start.saturating_sub(screen_len.saturating_mul(2));
                // What:     Push the two ahead screens from the nearest row above downward.
                // Why:      A short upward scroll needs the rows just above the screen first.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let row = screenStart - 1; row >= aheadStart; row--) steps.push({ pageSlot, rowIndex: row });
                // ```
                for row_index in (ahead_start..screen_start).rev() {
                    steps.push(ReadAheadStep {
                        page_slot,
                        row_index,
                    });
                }
                // What:     Clip one screen below the window at the page's last row.
                // Why:      Scrolling one screen forward after an upward scroll lands on these rows.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const behindEnd = Math.min(pageLen, screenEnd + screenLen);
                // ```
                let behind_end: usize = (screen_end + screen_len).min(page_len);
                // What:     Push the one behind screen in page order.
                // Why:      These rows complete the one-behind side of the window.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let row = screenEnd; row < behindEnd; row++) steps.push({ pageSlot, rowIndex: row });
                // ```
                for row_index in screen_end..behind_end {
                    steps.push(ReadAheadStep {
                        page_slot,
                        row_index,
                    });
                }
            }
        }
        // What:     Return the planned row steps. Tail expression is avoided by an explicit return.
        // Why:      The caller installs them as the pending plan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return steps;
        // ```
        return steps;
    }

    /// What:
    ///     `fn direction_for(&mut self, page_slot, screen_start) -> ScrollDirection` compares this window with the
    ///     last one on the same page and records it.
    /// Why:
    ///     A first window on a page and a repeated position default to downward,
    ///     while a changed start gives the scroll direction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// directionFor(pageSlot: number, start: number): ScrollDirection {
    ///   let direction: ScrollDirection = "down";
    ///   if (this.lastView && this.lastView[0] === pageSlot) {
    ///     if (start > this.lastView[1]) direction = "down";
    ///     else if (start < this.lastView[1]) direction = "up";
    ///     else direction = this.lastDirection;
    ///   }
    ///   this.lastView = [pageSlot, start];
    ///   this.lastDirection = direction;
    ///   return direction;
    /// }
    /// ```
    fn direction_for(
        &mut self,
        page_slot: usize,
        screen_start: usize,
    ) -> ScrollDirection {
        // What:     Start at downward for a new page or no previous window.
        // Why:      A fresh page opens at its top and reads downward once the user scrolls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let direction: ScrollDirection = "down";
        // ```
        let mut direction: ScrollDirection = ScrollDirection::Down;
        // What:     Compare with the last window when it was on this same page.
        // Why:      Comparing across pages would treat a page switch as a scroll up or down.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.lastView && this.lastView[0] === pageSlot) { ... }
        // ```
        if let Some((last_page, last_start)) = self.last_view
            && last_page == page_slot
        {
            // What:     Larger start means downward, smaller means upward, equal keeps the last direction.
            // Why:      A repeated window is a resize or redraw, not a scroll in either direction.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (screenStart > lastStart) direction = "down";
            // else if (screenStart < lastStart) direction = "up";
            // else direction = this.lastDirection;
            // ```
            if screen_start > last_start {
                direction = ScrollDirection::Down;
            } else if screen_start < last_start {
                direction = ScrollDirection::Up;
            } else {
                direction = self.last_direction;
            }
        }
        // What:     Remember this window's page and start row.
        // Why:      The next visible lookup uses it to derive its direction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.lastView = [pageSlot, screenStart];
        // ```
        self.last_view = Some((page_slot, screen_start));
        // What:     Remember the derived direction for a repeated window.
        // Why:      A redraw at the same start reuses the last scroll direction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.lastDirection = direction;
        // ```
        self.last_direction = direction;
        // What:     Return the derived direction. Tail expression is avoided by an explicit return.
        // Why:      The caller plans the two ahead screens on this side.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return direction;
        // ```
        return direction;
    }
}

/// Actor operations that schedule and resolve read-ahead rows.
impl ActorState {
    /// What:
    ///     `pub(super) fn read_ahead_wants_work(&self) -> bool` reports whether one pending row can run now.
    /// Why:
    ///     The actor loop asks before waiting so held or empty read ahead never spins.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readAheadWantsWork(): boolean { return this.readAhead.wantsWork(); }
    /// ```
    pub(super) fn read_ahead_wants_work(&self) -> bool {
        // What:     Delegate to the owned read-ahead state.
        // Why:      The actor exposes only the scheduling question to the loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.readAhead.wantsWork();
        // ```
        return self.read_ahead.wants_work();
    }

    /// What:
    ///     `pub(super) fn read_ahead_pending_len(&self) -> usize` returns how many read-ahead rows are waiting.
    /// Why:
    ///     The ordering test checks the newer screen lookup replaced the older pending rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readAheadPendingLen(): number { return this.readAhead.pendingLen(); }
    /// ```
    #[cfg(test)]
    pub(super) fn read_ahead_pending_len(&self) -> usize {
        // What:     Delegate to the owned state's pending count.
        // Why:      The stats reply carries this count to the test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.readAhead.pendingLen();
        // ```
        return self.read_ahead.pending_len();
    }

    /// What:
    ///     `pub(super) fn set_read_ahead_paused(&mut self, paused: bool)` holds or releases pending read ahead.
    /// Why:
    ///     The ordering test fixes the pending plan in place until it finishes checking the screen lookup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setReadAheadPaused(paused: boolean): void { this.readAhead.setPaused(paused); }
    /// ```
    #[cfg(test)]
    pub(super) fn set_read_ahead_paused(
        &mut self,
        paused: bool,
    ) {
        // What:     Delegate to the owned state's hold flag.
        // Why:      The actor loop checks that flag before running a pending row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.readAhead.setPaused(paused);
        // ```
        self.read_ahead.set_paused(paused);
        // What:     Hold the idle gain fill and preload beside read ahead while a page-read test measures.
        // Why:      Background slices would otherwise warm the cache between the test's read-count snapshots.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.setGainFillPausedForTest(paused);
        // ```
        self.set_gain_fill_paused_for_test(paused);
    }

    /// What:
    ///     `pub(super) fn run_read_ahead_step(&mut self) -> bool` resolves one pending row and reports whether a row
    ///     was taken.
    /// Why:
    ///     The actor loop and the drain call share one row-resolving path and one read path through the library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runReadAheadStep(): boolean {
    ///   const step = this.readAhead.takeNextStep();
    ///   if (!step) return false;
    ///   this.resolveReadAheadRow(step);
    ///   return true;
    /// }
    /// ```
    pub(super) fn run_read_ahead_step(&mut self) -> bool {
        // What:     Take the next pending row or return false when none remains.
        // Why:      Each call is one bounded unit between queued screen reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const step = this.readAhead.takeNextStep();
        // if (!step) return false;
        // ```
        let Some(step) = self.read_ahead.take_next_step() else {
            return false;
        };
        // What:     Skip resolving when the library is closed, locked or lacks the row's cluster.
        // Why:      A degraded actor has no store to warm, and a missing cluster has no record range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked || !this.library) return true;
        // const page = this.pages.page(step.pageSlot);
        // if (!page.clustersComputed || step.rowIndex >= page.rows.length) return true;
        // ```
        if !self.unlocked || self.library.is_none() {
            return true;
        }
        // What:     Check that the page exists and its clusters are computed.
        // Why:      A catalog reset between planning and running must not index a cleared page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = this.pages.page(step.pageSlot);
        // if (!page.clustersComputed) return true;
        // ```
        if !self.pages.has_page(step.page_slot) {
            return true;
        }
        // What:     Read the row's listing and cluster, returning when the row is gone or unclustered.
        // Why:      The library lookup needs both values together for the row's stat record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = page.rows[step.rowIndex];
        // const cluster = page.clusters[step.rowIndex];
        // if (!row || cluster === undefined) return true;
        // ```
        let page = self.pages.page(step.page_slot);
        if !page.clusters_computed || step.row_index >= page.rows.len() {
            return true;
        }
        // What:     Clone the row's listing and copy its cluster key before borrowing the library.
        // Why:      The catalog and library are two fields of the actor state, so both cannot be borrowed mutably
        //           at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = row.listed;
        // const cluster = page.clusters[step.rowIndex];
        // ```
        let listed = page.rows[step.row_index].listed.clone();
        // What:     Copy the cluster key for this row.
        // Why:      The lookup view and its cluster slice match by position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cluster = page.clusters[step.rowIndex];
        // ```
        let cluster: u64 = page.clusters[step.row_index];
        // What:     Borrow the opened library for the lookup.
        // Why:      Only an unlocked library can prefetch stat chunks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lib = this.library;
        // ```
        let Some(library) = self.library.as_mut() else {
            return true;
        };
        // What:     Look the row up so its folder range or record chunks are loaded in one pass.
        // Why:      A later screen lookup of that row then hits the chunk cache with no store read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = lib.lookupWithFit([listed], [cluster]);
        // if (outcome.error) console.warn(outcome.error);
        // ```
        if let Err(error) = library.lookup_with_fit(
            std::slice::from_ref(&listed),
            std::slice::from_ref(&cluster),
        ) {
            tracing::warn!(%error, "peak cache read-ahead row lookup failed");
        }
        // What:     Report that a row was taken. Tail expression is avoided by an explicit return.
        // Why:      The drain loop continues until this returns false.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }

    /// What:
    ///     `pub(super) fn drain_read_ahead(&mut self)` resolves every pending read-ahead row now.
    /// Why:
    ///     The read-count test needs a stable point after the screen lookup and its read ahead finish.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drainReadAhead(): void { while (this.runReadAheadStep()) {} }
    /// ```
    #[cfg(test)]
    pub(super) fn drain_read_ahead(&mut self) {
        // What:     Resolve rows until the pending plan is empty.
        // Why:      Every planned row is read before the test measures scrolling into them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (this.runReadAheadStep()) {}
        // ```
        while self.run_read_ahead_step() {}
    }
}
