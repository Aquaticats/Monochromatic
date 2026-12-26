//! The rows a walk that is still running has shown,
//! kept in the batches they arrived in,
//! so that a press can hand all of them to another thread without copying one path.

/// Import the owned file path type.
/// What:
///     `PathBuf` is the standard library's owned,
///     growable file path.
///     Its sibling `&Path` is a borrowed view that owns nothing.
/// Why:
///     The rows are kept after the message that brought them is gone,
///     so they are owned here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: const path: string = "/music/a.flac";
/// ```
use std::path::PathBuf;
/// Import the atomically counted shared pointer.
/// What:
///     `Arc<T>` gives one value several owners,
///     on several threads.
///     Its siblings are `Rc<T>`,
///     which one thread only may hold,
///     and `Box<T>`,
///     which has one owner.
/// Why:
///     A batch of paths is read here and by the thread that makes a list,
///     so neither copies it first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a second variable holding the same array.
/// ```
use std::sync::Arc;

/// The rows shown so far,
/// in walk order.
/// A clone copies one pointer for each batch,
/// never a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WalkedRows = { first: number; paths: readonly string[] }[];
/// ```
// What:     `#[derive(Clone, Default)]` makes the compiler write `.clone()` and an empty starting value.
// Why:      A press clones the batches' pointers, and the controller starts with no rows.
//
// In TS you'd write (pseudocode):
// ```ts
// const empty: WalkedRows = []; const copy: WalkedRows = [...rows];
// ```
#[derive(Clone, Default)]
pub(crate) struct WalkedRows {
    /// Each batch with the row its first path lies at.
    /// `usize` (not `u32` or `i64`) is the type a list is counted in.
    batches: Vec<(usize, Arc<Vec<PathBuf>>)>,
}

/// The methods of the rows shown so far.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WalkedRows { len(): number; note(first: number, paths: string[]): void; get(row: number): string | undefined }
/// ```
impl WalkedRows {
    /// How many rows were shown.
    pub(crate) fn len(&self) -> usize {
        // What:     `match` takes apart the `Option` that `.last()` gives: `Some(..)` holds the last batch,
        //           `None` means there is none. The value of the arm taken is returned.
        // Why:      The last batch knows where the rows end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = batches.at(-1); return last ? last.first + last.paths.length : 0;
        // ```
        return match self.batches.last() {
            Some((first, paths)) => first + paths.len(),
            None => 0,
        };
    }

    /// Take the rows from `first_index` on,
    /// replacing any that lay there or later.
    pub(crate) fn note(
        &mut self,
        first_index: usize,
        paths: Vec<PathBuf>,
    ) {
        // What:     `while let ... && ...` goes on as long as there is a last batch and it starts too late.
        // Why:      A walk that starts over sends the same rows again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (batches.length && batches.at(-1)!.first >= firstIndex) batches.pop();
        // ```
        while let Some((first, _)) = self.batches.last()
            && *first >= first_index
        {
            // `let _replaced` takes the popped batch and lets it go at the end of this pass.
            let _replaced = self.batches.pop();
        }
        // What:     `.last_mut()` lends the last batch for changing.
        // Why:      A batch may reach past the row the new one starts at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (last && last.first + last.paths.length > firstIndex) last.paths.length = firstIndex - last.first;
        // ```
        if let Some((first, kept)) = self.batches.last_mut()
            && *first + kept.len() > first_index
        {
            // What:     `Arc::make_mut` gives a changeable list, copying it first when another owner holds it.
            // Why:      A list being made from these rows must not see them change.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // last.paths = last.paths.slice(0, firstIndex - last.first);
            // ```
            Arc::make_mut(kept).truncate(first_index - *first);
        }
        // `Arc::new` puts the batch behind a shared pointer without copying a path.
        self.batches.push((first_index, Arc::new(paths)));
    }

    /// The path at a row.
    /// There is a batch for some thousands of rows,
    /// so the search over batches is short.
    pub(crate) fn get(
        &self,
        row: usize,
    ) -> Option<&PathBuf> {
        // What:     `&self.batches` lends the list to the loop, `.iter().rev()` walks it from the end.
        // Why:      The first batch met that starts at or before the row is the one that may hold it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return batches.findLast((batch) => batch.first <= row)?.paths[row - first];
        // ```
        for (first, paths) in self.batches.iter().rev() {
            if *first <= row {
                // `.get` answers `None` past the end instead of stopping the program.
                return paths.get(row - *first);
            }
        }
        // `None` is "no such row".
        return None;
    }

    /// Every row's path in a list of its own.
    /// It copies each path,
    /// so it is for a thread that nothing waits for.
    pub(crate) fn to_paths(&self) -> Vec<PathBuf> {
        // What:     `Vec::with_capacity` makes an empty growable list with room for all rows at once.
        //           `Vec<PathBuf>` owns its paths; a slice `&[PathBuf]` would only borrow them.
        // Why:      The caller keeps the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const all: string[] = [];
        // ```
        let mut all: Vec<PathBuf> = Vec::with_capacity(self.len());
        for (_, paths) in &self.batches {
            // `.extend_from_slice` appends a copy of each path of the batch.
            all.extend_from_slice(paths);
        }
        return all;
    }
}
