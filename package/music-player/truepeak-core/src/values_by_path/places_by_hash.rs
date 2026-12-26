//! A table that finds a place in a list by the hash of the key held at that place.
//!
//! The table holds four bytes a cell and no key:
//!  the caller keeps each key once,
//!  in its own list,
//!  and lends a way to hash the key at a place when the table moves it.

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

/// Gives the hash of the key at a place,
/// which only the owner of the keys knows.
/// What:
///     `trait HashOfPlace` is a Rust interface with one method,
///     `hash_of_place(&self, place: u32) -> u64`,
///     which reads the key at a place and hashes it.
///     Its siblings are a closure or a function pointer passed to each operation;
///     a trait implemented by a small struct that lends the owner's fields needs no closure.
/// Why:
///     The table keeps places only,
///     and growing it or closing a hole needs the hash of the key at every old place it moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface HashOfPlace { hashOfPlace(place: number): bigint; }
/// ```
pub(super) trait HashOfPlace {
    /// The hash of the key at `place`.
    fn hash_of_place(
        &self,
        place: u32,
    ) -> u64;
}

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
///     Its sibling in Rust is an iterator over indices that computes the same probing step.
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
    ///     `Option<u32>` being a place or nothing,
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
        let mask: usize = if self.cells.is_empty() {
            0
        } else {
            self.cells.len() - 1
        };
        return PlacesFromHash {
            cells: &self.cells,
            at: hash as usize & mask,
        };
    }

    /// What:
    ///     `insert` grows the table when one more place would fill more than three of four cells,
    ///     places the old cells again at the first empty cell of their walks,
    ///     writes the new place at the first empty cell of its walk,
    ///     and counts it in;
    ///     `keys` gives the hash of the key at each old place,
    ///     and `hash` is the hash of the key at `place`.
    /// Why:
    ///     Growing keeps walks short,
    ///     and the table keeps no keys,
    ///     so its owner lends the hashes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// insert(place: number, hash: bigint, keys: HashOfPlace): void
    /// ```
    pub(super) fn insert(
        &mut self,
        place: u32,
        hash: u64,
        keys: &impl HashOfPlace,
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
                    self.put(moved, keys.hash_of_place(moved));
                }
            }
        }
        self.put(place, hash);
        self.held += 1;
    }

    /// What:
    ///     `remove` takes `place` out of its cell and moves later cells of the same walk back into the hole,
    ///     so no walk ends early,
    ///     and counts the place out;
    ///     `hash` is the hash of the key at `place`,
    ///     and `keys` gives the hash of the key at each cell the walk visits.
    /// Why:
    ///     The table keeps no keys,
    ///     and a cell may move back only when its own hash says the hole lies between its home and it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remove(place: number, hash: bigint, keys: HashOfPlace): void
    /// ```
    pub(super) fn remove(
        &mut self,
        place: u32,
        hash: u64,
        keys: &impl HashOfPlace,
    ) {
        let mut hole: usize = self.cell_of(place, hash);
        let mask: usize = self.cells.len() - 1;
        let mut at: usize = (hole + 1) & mask;
        while self.cells[at] != EMPTY {
            let home: usize = keys.hash_of_place(self.cells[at]) as usize & mask;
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
