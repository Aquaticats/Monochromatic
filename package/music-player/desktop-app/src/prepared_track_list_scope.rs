//! Stretches of list positions and the builder that collects them into a scope.

/// What:
///     `Range<usize>` is the standard library's "from this number up to but not including that one",
///     written `a..b`.
/// Why:
///     a page of a list in walk order is one such stretch,
///     however many tracks it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Range = { start: number; end: number };
/// ```
use std::ops::Range;
/// What:
///     `Arc<T>` is a shared pointer that counts its owners,
///     safe to pass between threads.
///     Its sibling `Rc<T>` counts too but must stay on one thread.
/// Why:
///     the controller,
///     the window and the threads that walk read one list without copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;

/// How many of `runs` (each a stretch and the number of places before it) have at most `at` places before them.
/// `&[..]` borrows the array;
/// the search halves it,
/// so it costs a few steps.
fn runs_starting_by(
    runs: &[(Range<usize>, usize)],
    at: usize,
) -> usize {
    // What: `low` and `high` close in on the first stretch that begins after `at`.
    // Why:  the stretches are sorted by the places before them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return upperBound(runs, at);
    // ```
    let mut low: usize = 0;
    let mut high: usize = runs.len();
    while low < high {
        let middle: usize = low + (high - low) / 2;
        if runs[middle].1 <= at {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    return low;
}

/// Positions of a list,
/// as stretches in the order they are walked.
/// Copying one copies two pointers and a number (`#[derive(Clone)]` writes that copy method),
/// so it costs the same for a page of ten tracks and a list of a million.
#[derive(Clone, Debug, Default)]
pub(crate) struct Scope {
    /// Each stretch with the number of positions before it.
    /// `Arc<Vec<..>>` shares the growable array between copies of the scope.
    pub(super) runs: Arc<Vec<(Range<usize>, usize)>>,
    /// How many positions the stretches hold together.
    len: usize,
}

/// Making and reading scopes.
impl Scope {
    /// The positions `0` to `len`,
    /// the whole of a list of that length.
    pub(crate) fn whole(len: usize) -> Scope {
        if len == 0 {
            // What: `Scope::default()` is the empty value `derive(Default)` wrote. Why: an empty list has no stretch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return emptyScope();
            // ```
            return Scope::default();
        }
        // What: `Arc::new(vec![(0..len, 0)])` shares a one-element array holding the stretch and "nothing before it".
        // Why:  one stretch says every position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { runs: [[{ start: 0, end: len }, 0]], len };
        // ```
        return Scope {
            runs: Arc::new(vec![(0..len, 0)]),
            len,
        };
    }

    /// The positions given one by one,
    /// in the order given;
    /// neighbours that follow each other join into one stretch.
    pub(crate) fn within(
        positions: impl IntoIterator<Item = usize>,
        count: usize,
    ) -> Scope {
        // What: `impl IntoIterator<Item = usize>` accepts anything a `for` loop can walk that yields numbers.
        // Why:  callers hand over a `Vec` or one position after another without building a second array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // function scopeWithin(positions: Iterable<number>): Scope
        // ```
        let mut builder: Builder = Builder::default();
        for position in positions {
            // A position outside the list of `count` tracks is left out.
            if position < count {
                builder.push(position);
            }
        }
        return builder.finish();
    }

    /// How many positions the scope holds.
    pub(crate) fn len(&self) -> usize {
        return self.len;
    }

    /// Whether the scope holds nothing.
    pub(crate) fn is_empty(&self) -> bool {
        return self.len == 0;
    }

    /// The position at place `at` of the scope;
    /// `at` must be below `len`.
    pub(crate) fn at(
        &self,
        at: usize,
    ) -> usize {
        // What: `partition_point` is a binary search for the first element for which the test turns false;
        //       `|run| run.1 <= at` is an arrow function, and `.1` is the second part of the pair.
        // Why:  find the stretch that holds place `at`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = upperBound(runs, (run) => run[1] <= at);
        // ```
        let next: usize = runs_starting_by(&self.runs, at);
        // What: `&self.runs[next - 1]` borrows that stretch. Why: its start plus the distance into it is the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [range, before] = runs[next - 1];
        // ```
        let (range, before) = &self.runs[next - 1];
        return range.start + (at - before);
    }

    /// The first position,
    /// or `None` for an empty scope.
    pub(crate) fn first(&self) -> Option<usize> {
        // What: `Option<usize>` is "a number or nothing"; `.first()?` leaves with `None` when there is no stretch,
        //       and `Some(x)` wraps the number that is there.
        // Why:  an empty scope has no first track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return runs[0]?.[0].start ?? null;
        // ```
        let (range, _before) = self.runs.first()?;
        return Some(range.start);
    }

    /// The place of `position` in the scope,
    /// or `None` when the scope does not hold it.
    pub(crate) fn place_of(
        &self,
        position: usize,
    ) -> Option<usize> {
        // What: `self.runs.iter()` walks the stretches by reference. A list in walk order has one stretch for a page.
        // Why:  the number of stretches, not of tracks, is what this costs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [range, before] of runs) if (position >= range.start && position < range.end) return before + position - range.start;
        // ```
        for (range, before) in self.runs.iter() {
            // `contains(&position)` lends the number to the range's test.
            if range.contains(&position) {
                return Some(before + (position - range.start));
            }
        }
        return None;
    }

    /// Every position in order.
    #[cfg(test)]
    pub(crate) fn to_vec(&self) -> Vec<usize> {
        return (0..self.len).map(|at| return self.at(at)).collect();
    }

    /// Whether two scopes hold the same positions in the same order.
    pub(crate) fn same_as(
        &self,
        other: &Scope,
    ) -> bool {
        // What: `==` on two arrays compares them element by element. Why: equal stretches are equal scopes,
        //       because neighbours are always joined.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return deepEqual(this.runs, other.runs);
        // ```
        return self.runs == other.runs;
    }
}

/// Collects positions into stretches.
#[derive(Default)]
pub(super) struct Builder {
    /// The stretches so far,
    /// each with the number of positions before it.
    runs: Vec<(Range<usize>, usize)>,
    /// How many positions they hold.
    len: usize,
}

/// Filling a builder.
impl Builder {
    /// Add one position after the ones already there.
    pub(super) fn push(
        &mut self,
        position: usize,
    ) {
        // What: `if let Some(x) = ...` runs only when there is a last stretch; `last_mut` lends it for changing.
        // Why:  a position that follows on lengthens it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = runs.at(-1); if (last && last[0].end === position) { last[0].end += 1; len += 1; return; }
        // ```
        if let Some(last) = self.runs.last_mut()
            && last.0.end == position
        {
            last.0.end += 1;
            self.len += 1;
            return;
        }
        self.runs.push((position..position + 1, self.len));
        self.len += 1;
    }

    /// The finished scope.
    pub(super) fn finish(self) -> Scope {
        return Scope {
            runs: Arc::new(self.runs),
            len: self.len,
        };
    }
}
