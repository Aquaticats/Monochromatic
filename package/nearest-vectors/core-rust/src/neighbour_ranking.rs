//! What:
//!     The answer record and the ordering types of the nearest-neighbour search.
//!     `Neighbour` is one public answer,
//!     `Ranked` is a candidate with the worse-first order the heap keeps,
//!     and `QueryList` names the chosen queries or every stored vector.
//! Why:
//!     Keeping these types beside the search would push that file past the repository's 300-code-line limit,
//!     and they depend on no search code,
//!     so they sit in a sibling module listed before it.

/// What:
///     `std::cmp::Ordering` is Rust's three-way answer for comparing two values:
///     `Less`,
///     `Equal` or `Greater`.
/// Why:
///     The nearest-answer order needs a total order over similarities and indices,
///     and `Ordering` is what the ordering traits return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ordering = -1 | 0 | 1;
/// ```
use std::cmp::Ordering;
/// What:
///     `Neighbour` is one answer:
///     the stored vector's index and its cosine similarity to the query.
///     `usize` is the whole number type for list positions (siblings:
///     `u32`,
///     `u64`);
///     `f32` is the 32-bit floating number type (sibling:
///     `f64`,
///     which would double the answer's size).
/// Why:
///     The caller needs the index to name the passage and the similarity to rank or threshold the pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Neighbour = { index: number; similarity: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Neighbour {
    /// What:
    ///     `index: usize` is the stored vector's position in the collection.
    /// Why:
    ///     The caller names its passage or row by this position.
    pub index: usize,
    /// What:
    ///     `similarity: f32` is the cosine similarity of the two quantized vectors.
    /// Why:
    ///     The caller ranks and thresholds candidate pairs by it.
    pub similarity: f32,
}

/// What:
///     `Ranked` is one candidate's similarity and index with an order that puts the worse candidate first.
///     `similarity` is a 32-bit floating number and `index` a list position.
/// Why:
///     `BinaryHeap` puts its greatest item on top,
///     so making the worse candidate greatest lets the heap keep the best `k` candidates and drop the worst.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ranked = { similarity: number; index: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ranked {
    /// The candidate's cosine similarity.
    pub(crate) similarity: f32,
    /// The candidate's stored index.
    pub(crate) index: usize,
}

/// What:
///     `impl PartialEq for Ranked` compares two candidates by their heap order.
/// Why:
///     `Ord` requires `PartialEq` and the same answer,
///     so equality means neither candidate is better than the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function equals(a: Ranked, b: Ranked): boolean { return compare(a, b) === 0; }
/// ```
impl PartialEq for Ranked {
    /// What:
    ///     `fn eq(&self, other: &Self) -> bool` returns whether the two candidates have the same similarity and index.
    /// Why:
    ///     Two different indices never compare equal,
    ///     and the total order agrees with this equality.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// equals(other: Ranked): boolean { return compare(this, other) === 0; }
    /// ```
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        // What:     `self.cmp(other) == Ordering::Equal` checks whether the total order finds them equal.
        // Why:      Using the same total order as `Ord` keeps equality and ordering consistent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return compare(this, other) === 0;
        // ```
        return self.cmp(other) == Ordering::Equal;
    }
}

/// What:
///     `impl Eq for Ranked {}` promises that equality is reflexive,
///     symmetric and transitive.
/// Why:
///     `BinaryHeap` asks for `Ord`,
///     which needs `Eq`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: TS equality is structural by default.
/// ```
impl Eq for Ranked {}

/// What:
///     `impl PartialOrd for Ranked` gives the partial comparison used by sorting and some generic code.
/// Why:
///     `Ord` requires it and this order is total,
///     so it always answers `Some(...)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compare(a: Ranked, b: Ranked): number { return compareOrd(a, b); }
/// ```
impl PartialOrd for Ranked {
    /// What:
    ///     `fn partial_cmp(&self, other: &Self) -> Option<Ordering>` wraps the total order in `Some(...)`.
    /// Why:
    ///     Every pair of candidates is comparable,
    ///     so the answer is always present.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// partialCmp(other: Ranked): Ordering | undefined { return this.cmp(other); }
    /// ```
    fn partial_cmp(
        &self,
        other: &Self,
    ) -> Option<Ordering> {
        // What:     `Some(self.cmp(other))` builds the present variant of `Option` around the total order.
        // Why:      The order is total, so a comparison always exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.cmp(other);
        // ```
        return Some(self.cmp(other));
    }
}

/// What:
///     `impl Ord for Ranked` defines the worse-first total order:
///     lower similarity is greater (worse),
///     and on equal similarity a higher index is greater (worse).
/// Why:
///     `BinaryHeap`'s top is its greatest item,
///     so the worst kept candidate is at the top,
///     and sorting ascending gives highest similarity first with equal similarities ordered by index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compare(a: Ranked, b: Ranked): number {
///   if (a.similarity !== b.similarity) return a.similarity < b.similarity ? 1 : -1;
///   return a.index < b.index ? -1 : a.index > b.index ? 1 : 0;
/// }
/// ```
impl Ord for Ranked {
    /// What:
    ///     `fn cmp(&self, other: &Self) -> Ordering` compares the two candidates in worse-first order.
    ///     `f32::total_cmp` compares floating numbers by every bit,
    ///     which never calls them equal for `NaN` and never panics.
    ///     `.reverse()` swaps `Less` and `Greater` so the smaller similarity is the greater (worse) candidate.
    /// Why:
    ///     This one order decides the heap's top,
    ///     the final answer's order and the tie rule in one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function compare(a: Ranked, b: Ranked): Ordering {
    ///   const bySimilarity = compareNumbers(a.similarity, b.similarity);
    ///   if (bySimilarity !== 0) return -bySimilarity;
    ///   return compareNumbers(a.index, b.index);
    /// }
    /// ```
    fn cmp(
        &self,
        other: &Self,
    ) -> Ordering {
        // What:     `let by_similarity: Ordering = self.similarity.total_cmp(&other.similarity).reverse();` compares the similarities and flips the answer to worse-first.
        // Why:      The larger similarity should be the better (smaller) candidate, so its comparison is reversed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bySimilarity = compareNumbers(a.similarity, b.similarity);
        // if (bySimilarity !== 0) return -bySimilarity;
        // ```
        let by_similarity: Ordering = self.similarity.total_cmp(&other.similarity).reverse();
        // What:     `if by_similarity != Ordering::Equal` checks whether the similarities differ.
        // Why:      A differing similarity decides the order before the index tie rule is needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bySimilarity !== 0) return -bySimilarity;
        // ```
        if by_similarity != Ordering::Equal {
            // What:     Returns the similarity order.
            // Why:      The higher similarity is the better candidate.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return -bySimilarity;
            // ```
            return by_similarity;
        }
        // What:     `self.index.cmp(&other.index)` orders equal similarities by index ascending (lower index is better/smaller).
        // Why:      The brief orders equal similarities by index so the answer is the same on every run and with any number of threads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return compareNumbers(a.index, b.index);
        // ```
        return self.index.cmp(&other.index);
    }
}

/// What:
///     `QueryList<'a>` names the queries of one search:
///     `Chosen { indices: &'a [usize] }` borrows the caller's list of chosen indices,
///     and `All { count: usize }` stands for every index from zero up to the collection's count.
///     `'a` is a lifetime:
///     the borrowed list lives at least as long as this value.
/// Why:
///     Both search methods share one worker loop,
///     and searching all vectors does not need a copied list of every index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QueryList = { kind: 'chosen'; indices: number[] } | { kind: 'all'; count: number };
/// ```
#[derive(Clone, Copy)]
pub(crate) enum QueryList<'a> {
    /// What:
    ///     The caller chose these query indices.
    /// Why:
    ///     Chosen search reads the caller's borrowed list without copying it.
    Chosen {
        /// The borrowed chosen query indices.
        indices: &'a [usize],
    },
    /// What:
    ///     Every index below the stored count is a query.
    /// Why:
    ///     Searching all vectors needs only the count,
    ///     not a list of every index.
    All {
        /// The number of stored vectors.
        count: usize,
    },
}

/// What:
///     `impl QueryList<'_>` holds the two small readers of a query list.
/// Why:
///     The search asks each list for its length and for the query at one position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The helpers below are methods on the QueryList union.
/// ```
impl QueryList<'_> {
    /// What:
    ///     `fn len(&self) -> usize` returns how many queries this list names.
    /// Why:
    ///     The search preallocates one answer slot per query.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// len(): number { return this.kind === 'chosen' ? this.indices.length : this.count; }
    /// ```
    pub(crate) fn len(&self) -> usize {
        // What:     `match self` chooses the borrowed list's length or the all-vectors count.
        // Why:      The two shapes store the count in different places.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.kind === 'chosen' ? this.indices.length : this.count;
        // ```
        return match self {
            // `indices` borrows the slice inside the `Chosen` variant.
            QueryList::Chosen {
                indices,
            } => indices.len(),
            QueryList::All {
                count,
            } => *count,
        };
    }

    /// What:
    ///     `fn at(&self, position: usize) -> usize` returns the query index at one position in the list.
    /// Why:
    ///     Workers read their query by position without copying the list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// at(position: number): number { return this.kind === 'chosen' ? this.indices[position] : position; }
    /// ```
    pub(crate) fn at(
        &self,
        position: usize,
    ) -> usize {
        // What:     `match self` borrows the chosen list or reads the position itself as the index for all vectors.
        // Why:      Searching all vectors maps each position one-to-one to its index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.kind === 'chosen' ? this.indices[position] : position;
        // ```
        return match self {
            QueryList::Chosen {
                indices,
            } => indices[position],
            QueryList::All {
                count: _count,
            } => position,
        };
    }
}
