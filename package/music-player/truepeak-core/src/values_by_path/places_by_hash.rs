//! A table that finds a place in a list by the hash of the key held at that place.
//!
//! The table holds four bytes a cell and no key:
//!  the caller keeps each key once,
//!  in its own list,
//!  and answers whether a place holds the key looked for.

/// What:
///     `pub(super) const EMPTY: u32 = u32::MAX;` is the largest 32-bit unsigned number,
///     used to say that a cell holds no place.
/// Why:
///     A plain `u32` cell is four bytes,
///     and its sibling `Option<u32>` would be eight.
///     The callers of the table read it to skip empty old cells after a growth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY = 0xffffffff;
/// ```
pub(super) const EMPTY: u32 = u32::MAX;

/// The cells a table starts with once it holds anything.
const FIRST_CELLS: usize = 8;

/// What:
///     `struct PlacesByHash` is an open-addressing hash table:
///     one list of cells,
///     and a key that finds its cell taken goes to the next one.
///     `Vec<u32>` is a growable list of 32-bit unsigned numbers (not `usize`,
///     which is eight bytes here).
/// Why:
///     The standard `HashMap` keeps each key inside its own cell and cannot compare with a key kept elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlacesByHash { cells: Uint32Array; held: number; }
/// ```
#[derive(Clone, Default)]
pub(super) struct PlacesByHash {
    /// Each cell holds one place or `EMPTY`,
    /// and their count is zero or a power of two.
    cells: Vec<u32>,
    /// How many cells hold a place.
    held: usize,
}

/// What:
///     `pub(super) struct PlacesFromHash<'a>` walks the cells a hash names,
///     from the cell the hash picks toward the first empty one.
///     `'a` is how long it lends the table's cells.
/// Why:
///     The caller compares each place's key itself in a loop,
///     so finding needs no callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlacesFromHash { constructor(private cells: Uint32Array, private at: number) {} }
/// ```
pub(super) struct PlacesFromHash<'a> {
    /// The table's cells,
    /// lent for reading.
    cells: &'a [u32],
    /// The cell the next call reads.
    at: usize,
}

/// What:
///     `impl Iterator for PlacesFromHash<'_>` makes the walk usable in a `for` loop.
/// Why:
///     Each step gives the place in the current cell until a cell is empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements the iterator protocol
/// ```
impl Iterator for PlacesFromHash<'_> {
    /// What:
    ///     `u32` is a 32-bit unsigned number,
    ///     the sibling of `usize`,
    ///     which is four bytes here.
    /// Why:
    ///     A cell stores a place in four bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Item = number;
    /// ```
    type Item = u32;

    /// What:
    ///     Gives the place at the current cell and moves one cell on,
    ///     or nothing when the table is empty or that cell is empty.
    /// Why:
    ///     An empty cell ends every walk of the table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// next(): number | undefined
    /// ```
    fn next(&mut self) -> Option<u32> {
        // An empty table has no cell to read.
        if self.cells.is_empty() {
            return None;
        }
        let place: u32 = self.cells[self.at];
        if place == EMPTY {
            return None;
        }
        // `len() - 1` of a power of two is all ones below it, so `&` wraps around the table.
        let mask: usize = self.cells.len() - 1;
        self.at = (self.at + 1) & mask;
        // `Some(...)` is the "found" case of `Option`.
        return Some(place);
    }
}

/// What:
///     `pub(super) struct HoleClosing<'a>` walks the cells after a removed place's cell,
///     moving each one whose walk needs it into the hole.
///     `'a` is how long it lends the table.
/// Why:
///     The caller gives each cell's hash as a value in a loop,
///     since only it knows the key and the table keeps no hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HoleClosing { constructor(private table: PlacesByHash, private hole: number, private at: number) {} }
/// ```
pub(super) struct HoleClosing<'a> {
    /// The table whose hole is being closed.
    table: &'a mut PlacesByHash,
    /// The cell that holds no place now.
    hole: usize,
    /// The cell looked at next.
    at: usize,
}

/// What:
///     `impl HoleClosing<'_>` holds the steps that close a hole.
/// Why:
///     The table's probing rule stays here while the caller supplies each hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods of class HoleClosing
/// ```
impl HoleClosing<'_> {
    /// What:
    ///     `place` gives the place at the cell looked at next,
    ///     or nothing when that cell is empty.
    /// Why:
    ///     The caller computes that place's hash before the walk moves on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// peek(): number | undefined
    /// ```
    pub(super) fn place(&self) -> Option<u32> {
        let place: u32 = self.table.cells[self.at];
        if place == EMPTY {
            return None;
        }
        return Some(place);
    }

    /// What:
    ///     Moves the current cell into the hole when its home and the hole leave no gap a walk must cross,
    ///     then steps to the next cell.
    /// Why:
    ///     A cell stays reachable from its hash's home only when the hole does not lie between them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// settle(hash: bigint): void
    /// ```
    pub(super) fn settle(
        &mut self,
        hash: u64,
    ) {
        let mask: usize = self.table.cells.len() - 1;
        let home: usize = hash as usize & mask;
        // What:     `wrapping_sub` subtracts around the end of the number range instead of failing below zero.
        // Why:      A cell may move back only when the hole lies between its home and where it is now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (((at - home) & mask) >= ((at - hole) & mask)) { cells[hole] = cells[at]; hole = at; }
        // ```
        if self.at.wrapping_sub(home) & mask >= self.at.wrapping_sub(self.hole) & mask {
            self.table.cells[self.hole] = self.table.cells[self.at];
            self.hole = self.at;
        }
        self.at = (self.at + 1) & mask;
    }

    /// What:
    ///     Writes `EMPTY` into the hole and counts the removed place out of the table.
    /// Why:
    ///     The walk has moved every cell that needed moving,
    ///     so the table is one place smaller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { this.table.cells[this.hole] = EMPTY; this.table.held -= 1; }
    /// ```
    pub(super) fn close(self) {
        self.table.cells[self.hole] = EMPTY;
        self.table.held -= 1;
    }
}

/// What:
///     `impl PlacesByHash` holds the table's operations.
/// Why:
///     Finding,
///     adding,
///     taking out,
///     and renaming a place share one probing rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods of class PlacesByHash
/// ```
impl PlacesByHash {
    /// What:
    ///     `walk` gives the cells from the cell `hash` names until an empty one.
    ///     `hash` picks the cell where a place's walk starts.
    /// Why:
    ///     The caller compares each place's key itself in a loop,
    ///     so finding needs no callback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk(hash: bigint): PlacesFromHash
    /// ```
    pub(super) fn walk(
        &self,
        hash: u64,
    ) -> PlacesFromHash<'_> {
        // An empty table has no cell to start at; the walk ends before reading one.
        let mask: usize = if self.cells.is_empty() { 0 } else { self.cells.len() - 1 };
        return PlacesFromHash { cells: &self.cells, at: hash as usize & mask };
    }

    /// What:
    ///     `grown_if_due` grows the table when one more place would fill more than three of four cells,
    ///     and hands back the old cells so the caller places them again with the hash of each place.
    ///     `Option<Vec<u32>>` is the old cells,
    ///     or nothing when there was room.
    /// Why:
    ///     The caller knows the key at each old place,
    ///     so growing needs no callback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// growIfDue(): Uint32Array | undefined
    /// ```
    pub(super) fn grown_if_due(&mut self) -> Option<Vec<u32>> {
        // Grow before more than three of four cells are taken, so walks stay short.
        if (self.held + 1) * 4 <= self.cells.len() * 3 {
            return None;
        }
        let wanted: usize = (self.cells.len() * 2).max(FIRST_CELLS);
        // What:     `std::mem::replace` puts a new list in the field and hands back the old one.
        //           `vec![EMPTY; wanted]` is a list of `wanted` copies of `EMPTY`.
        //           `&mut self.cells` lends the field for writing.
        // Why:      The old cells are read while the new ones are filled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const old = this.cells; this.cells = new Uint32Array(wanted).fill(EMPTY);
        //              return old;
        // ```
        let old: Vec<u32> = std::mem::replace(&mut self.cells, vec![EMPTY; wanted]);
        return Some(old);
    }

    /// What:
    ///     `put_held` writes a place the table already counts into the first empty cell of its walk,
    ///     with the hash of the key at that place.
    /// Why:
    ///     The caller places the old cells after a growth with the hashes it computes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// putHeld(place: number, hash: bigint): void { this.put(place, hash); }
    /// ```
    pub(super) fn put_held(
        &mut self,
        place: u32,
        hash: u64,
    ) {
        self.put(place, hash);
    }

    /// What:
    ///     `insert` adds a place whose key the table does not hold yet and counts it in.
    /// Why:
    ///     `grown_if_due` has been called before it,
    ///     so the cells have room.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// insert(place: number, hash: bigint): void { this.put(place, hash); this.held += 1; }
    /// ```
    pub(super) fn insert(
        &mut self,
        place: u32,
        hash: u64,
    ) {
        self.put(place, hash);
        self.held += 1;
    }

    /// What:
    ///     `removing` finds the cell that holds `place` and hands back the walk that closes the hole it leaves.
    ///     `hash` is the hash of the key at `place`.
    /// Why:
    ///     The caller supplies the hash of each cell the walk moves,
    ///     so taking out needs no callback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// removing(place: number, hash: bigint): HoleClosing
    /// ```
    pub(super) fn removing(
        &mut self,
        place: u32,
        hash: u64,
    ) -> HoleClosing<'_> {
        let hole: usize = self.cell_of(place, hash);
        let at: usize = (hole + 1) & (self.cells.len() - 1);
        return HoleClosing { table: self, hole, at };
    }

    /// Writes a place into the first empty cell of its walk.
    fn put(
        &mut self,
        place: u32,
        hash: u64,
    ) {
        let mask: usize = self.cells.len() - 1;
        let mut at: usize = hash as usize & mask;
        while self.cells[at] != EMPTY {
            at = (at + 1) & mask;
        }
        self.cells[at] = place;
    }

    /// Finds the cell that holds exactly this place,
    /// walking from the cell its hash names.
    fn cell_of(
        &self,
        place: u32,
        hash: u64,
    ) -> usize {
        let mask: usize = self.cells.len() - 1;
        let mut at: usize = hash as usize & mask;
        while self.cells[at] != place {
            // What:     `assert!` stops the program when the condition is false.
            // Why:      A place that was never added would otherwise walk forever.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (cells[at] === EMPTY) throw new Error("the table does not hold the place");
            // ```
            assert!(self.cells[at] != EMPTY, "the table does not hold the place");
            at = (at + 1) & mask;
        }
        return at;
    }

    /// Writes `to` where `from` was,
    /// when the list moved a key to another place.
    pub(super) fn rename(
        &mut self,
        from: u32,
        to: u32,
        hash: u64,
    ) {
        let at: usize = self.cell_of(from, hash);
        self.cells[at] = to;
    }
}
