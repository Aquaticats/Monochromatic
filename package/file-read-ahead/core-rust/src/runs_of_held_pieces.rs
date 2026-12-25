//! Which pieces of one file are held,
//! as runs of neighbours,
//! so the first piece that is not held is found without walking the held ones.
//!
//! A run is kept as its first piece and the piece just after its last.
//! Runs that touch are joined,
//! so the piece just after a run is never held,
//! and one look-up answers.
//! A file read from front to back is one run however long it is,
//! and there are never more runs than held pieces.

/// Import a map that keeps its keys in order.
/// What:
///     `BTreeMap` is a `Map` sorted by key (its sibling `HashMap` has no order).
/// Why:
///     The run around a piece is the one that starts last at or before it,
///     which only a sorted map can be asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map, plus a sorted array of its keys to search
/// ```
use std::collections::BTreeMap;

/// What:
///     `struct` is a record type;
///     `u64` is an unsigned 64-bit number (its siblings are `u32` and `usize`).
/// Why:
///     Pieces are numbered in `u64` everywhere in this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunsOfHeldPieces = { ends: Map<number, number> };
/// ```
pub(super) struct RunsOfHeldPieces {
    /// The first piece of each run to the piece just after its last.
    ends: BTreeMap<u64, u64>,
}

/// Asking and changing the runs.
impl RunsOfHeldPieces {
    /// Nothing held.
    pub(super) fn new() -> Self {
        // `BTreeMap::new()` is an empty map; no trailing `;` returns it too, but `return` says so.
        return RunsOfHeldPieces {
            ends: BTreeMap::new(),
        };
    }

    /// The run that `index` is in,
    /// as its first piece and the piece just after its last.
    fn run_around(
        &self,
        index: u64,
    ) -> Option<(u64, u64)> {
        // What:     `&self` borrows the record to look at it.
        //           `.range(..=index)` walks the entries whose key is at most `index`,
        //           and `.next_back()` takes the last of them.
        //           `?` leaves with `None`, "nothing", when there is no such entry.
        // Why:      Only the run that starts last at or before the piece can hold it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = lastEntryWithKeyAtMost(this.ends, index); if (!entry) return undefined;
        // ```
        let (&start, &end) = self.ends.range(..=index).next_back()?;
        if end <= index {
            return None;
        }
        // `Some(...)` is the "there is one" answer, here a pair like a TS tuple.
        return Some((start, end));
    }

    /// The first piece at or after `from` that is not held.
    /// It can be past the file's last piece;
    /// the caller sets the bound.
    pub(super) fn first_not_held(
        &self,
        from: u64,
    ) -> u64 {
        // `map_or` answers `from` for "nothing", else applies the short function to the pair.
        // `|(_, end)| ...` is an arrow function; `_` is the unused first half.
        return self.run_around(from).map_or(from, |(_, end)| return end);
    }

    /// Takes note that `index` is held.
    pub(super) fn add(
        &mut self,
        index: u64,
    ) {
        // `&mut self` borrows the record to change it.
        if self.run_around(index).is_some() {
            return;
        }
        // A run that ends just before this piece grows by it; else a run starts here.
        // What:     `checked_sub(1)` answers "nothing" instead of going below 0, and `and_then` goes on
        //           only when there is a number; `map_or` takes `index` when there is no run before.
        // Why:      Piece 0 has nothing before it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = (index > 0 ? this.runAround(index - 1)?.[0] : undefined) ?? index;
        // ```
        let start = index
            .checked_sub(1)
            .and_then(|before| return self.run_around(before))
            .map_or(index, |(start, _)| return start);
        // A run that starts just after this piece is joined on: `remove` takes it out and answers its end.
        let end = self.ends.remove(&(index + 1)).unwrap_or(index + 1);
        self.ends.insert(start, end);
    }

    /// Takes note that `index` is no longer held.
    pub(super) fn remove(
        &mut self,
        index: u64,
    ) {
        // `let ... else` leaves early when there is no value.
        let Some((start, end)) = self.run_around(index) else {
            return;
        };
        // What is left of the run before the piece and after it.
        if start < index {
            self.ends.insert(start, index);
        } else {
            self.ends.remove(&start);
        }
        if index + 1 < end {
            self.ends.insert(index + 1, end);
        }
    }
}
