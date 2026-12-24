//! A table that finds a place in a list by the hash of the key held at that place.
//!
//! The table holds four bytes a cell and no key:
//!  the caller keeps each key once,
//!  in its own list,
//!  and answers whether a place holds the key looked for.

/// What:
///     `const EMPTY: u32 = u32::MAX;` is the largest 32-bit unsigned number,
///     used to say that a cell holds no place.
/// Why:
///     A plain `u32` cell is four bytes,
///     and its sibling `Option<u32>` would be eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY = 0xffffffff;
/// ```
const EMPTY: u32 = u32::MAX;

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
    ///     `find` walks the cells from the one the hash names until `matches` accepts a place or a cell is empty.
    ///     `impl FnMut(u32) -> bool` is a callback that may change what it captured,
    ///     and `Option<u32>` is a place or nothing.
    /// Why:
    ///     Only the caller knows the key at a place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// find(hash: bigint, matches: (place: number) => boolean): number | undefined
    /// ```
    pub(super) fn find(
        &self,
        hash: u64,
        mut matches: impl FnMut(u32) -> bool,
    ) -> Option<u32> {
        // An empty table has no cell to start at.
        if self.cells.is_empty() {
            return None;
        }
        // What:     `len() - 1` of a power of two is all ones below it, so `&` wraps a number into the table.
        //           `as usize` converts the 64-bit hash to the index type.
        // Why:      Wrapping without a division.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mask = cells.length - 1; let at = hash & mask;
        // ```
        let mask: usize = self.cells.len() - 1;
        let mut at: usize = hash as usize & mask;
        // The table is never full, so an empty cell ends every walk.
        while self.cells[at] != EMPTY {
            if matches(self.cells[at]) {
                // What:     `Some(...)` is the "found" case of `Option`.
                // Why:      Hand back the place.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return cells[at];
                // ```
                return Some(self.cells[at]);
            }
            at = (at + 1) & mask;
        }
        // Nothing holds the key.
        return None;
    }

    /// Adds a place whose key the table does not hold yet.
    /// `hash_of` gives the hash of the key at a place,
    /// for the cells that move when the table grows.
    pub(super) fn insert(
        &mut self,
        place: u32,
        hash: u64,
        hash_of: impl Fn(u32) -> u64,
    ) {
        // Grow before more than three of four cells are taken, so walks stay short.
        if (self.held + 1) * 4 > self.cells.len() * 3 {
            let wanted: usize = (self.cells.len() * 2).max(FIRST_CELLS);
            // What:     `std::mem::replace` puts a new list in the field and hands back the old one.
            //           `vec![EMPTY; wanted]` is a list of `wanted` copies of `EMPTY`.
            //           `&mut self.cells` lends the field for writing.
            // Why:      The old cells are read while the new ones are filled.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const old = this.cells; this.cells = new Uint32Array(wanted).fill(EMPTY);
            // ```
            let old: Vec<u32> = std::mem::replace(&mut self.cells, vec![EMPTY; wanted]);
            for moved in old {
                if moved != EMPTY {
                    self.put(moved, hash_of(moved));
                }
            }
        }
        self.put(place, hash);
        self.held += 1;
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

    /// Takes a place out and moves later cells of the same walk back,
    /// so no walk ends early at the hole.
    pub(super) fn remove(
        &mut self,
        place: u32,
        hash: u64,
        hash_of: impl Fn(u32) -> u64,
    ) {
        let mut hole: usize = self.cell_of(place, hash);
        let mask: usize = self.cells.len() - 1;
        let mut at: usize = (hole + 1) & mask;
        while self.cells[at] != EMPTY {
            let home: usize = hash_of(self.cells[at]) as usize & mask;
            // What:     `wrapping_sub` subtracts around the end of the number range instead of failing below zero.
            // Why:      A cell may move back only when the hole lies between its home and where it is now.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (((at - home) & mask) >= ((at - hole) & mask)) { cells[hole] = cells[at]; hole = at; }
            // ```
            if at.wrapping_sub(home) & mask >= at.wrapping_sub(hole) & mask {
                self.cells[hole] = self.cells[at];
                hole = at;
            }
            at = (at + 1) & mask;
        }
        self.cells[hole] = EMPTY;
        self.held -= 1;
    }
}
