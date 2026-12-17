//! Owns the shell item-id lists (PIDLs) allocated for one outbound drag,
//! releasing every remaining list when the drag scope ends on any return path.

/// What:
///  `OwnedPidlList<P>` holds pointers of type `P` (the shell `*mut ITEMIDLIST`
///  in the Windows drag, or a plain `usize` in the unit test) and one `free`
///  function pointer; `P` is generic instead of fixed because the unit test
///  runs on Linux where `ITEMIDLIST` is absent. Its `Drop` implementation calls
///  `free` once for every pointer still in the vector.
/// Why:
///  `ILCreateFromPathW` allocates each PIDL through the shell allocator and
///  Microsoft's documented contract says to call `ILFree` when finished with
///  it; tying the free to a guard frees them even when `?` returns early from
///  the drag setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OwnedPidlList<P> {
///   #owned: P[] = [];
///   #free: (pidl: P) => void;
///   constructor(free: (pidl: P) => void) { this.#free = free; }
///   push(pidl: P): void { this.#owned.push(pidl); }
///   owned(): readonly P[] { return this.#owned; }
///   is_empty(): boolean { return this.#owned.length === 0; }
///   [Symbol.dispose](): void {
///     for (const pidl of this.#owned.splice(0)) this.#free(pidl);
///   }
/// }
/// ```
pub(crate) struct OwnedPidlList<P> {
    /// Pointers this guard owns and must free exactly once.
    owned: Vec<P>,
    /// Function that releases one owned pointer the way its allocator requires.
    free: fn(P),
}

/// What:
///  construction, insertion, and read access for the owned-pointer list.
/// Why:
///  the drag pushes each allocated PIDL as it creates it and reads the list
///  back to build the shell item array before the guard drops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods of OwnedPidlList shown above
/// ```
impl<P> OwnedPidlList<P> {
    /// What:
    ///  build an empty guard that releases each pushed pointer with `free`.
    /// Why:
    ///  the drag supplies `ILFree`-backed cleanup while the test supplies a
    ///  stand-in that records the calls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new OwnedPidlList(free);
    /// ```
    pub(crate) fn new(free: fn(P)) -> Self {
        return Self {
            owned: Vec::new(),
            free,
        };
    }

    /// What:
    ///  take ownership of one allocated pointer until the guard drops.
    /// Why:
    ///  every successful `ILCreateFromPathW` result must be reachable by the
    ///  cleanup even if a later shell call returns an error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// owned.push(pidl);
    /// ```
    pub(crate) fn push(
        &mut self,
        pidl: P,
    ) {
        self.owned.push(pidl);
    }

    /// What:
    ///  whether no pointer has been pushed yet.
    /// Why:
    ///  an empty path list skips the shell calls and returns success without
    ///  building a drag object.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// owned.is_empty();
    /// ```
    pub(crate) fn is_empty(&self) -> bool {
        return self.owned.is_empty();
    }

    /// What:
    ///  the owned pointers in push order, borrowed for the shell item-array
    ///  call.
    /// Why:
    ///  the shell call needs a slice of pointers while this guard retains
    ///  ownership for cleanup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// owned.owned();
    /// ```
    pub(crate) fn owned(&self) -> &[P] {
        return &self.owned;
    }
}

/// What:
///  release every pointer this guard still holds when it leaves scope.
/// Why:
///  Rust runs `Drop` on normal return, `?` early return, and panic unwind, so
///  the PIDLs are freed on every error path of the drag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void {
///   for (const pidl of this.#owned.splice(0)) this.#free(pidl);
/// }
/// ```
impl<P> Drop for OwnedPidlList<P> {
    /// What:
    ///  pop each owned pointer and pass it to the releasing function.
    /// Why:
    ///  `Drop` cannot move the vector out, so popping empties it while calling
    ///  the stored function once per pointer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// while (this.#owned.length > 0) this.#free(this.#owned.pop()!);
    /// ```
    fn drop(&mut self) {
        while let Some(pidl) = self.owned.pop() {
            (self.free)(pidl);
        }
    }
}

/// What:
///  unit tests for the owned PIDL guard.
/// Why:
///  compiled only under test and kept in an exempt `_tests.rs` sibling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tests live beside the module
/// ```
#[cfg(test)]
#[path = "owned_pidl_list_tests.rs"]
mod tests;
