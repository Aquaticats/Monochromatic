//! What:
//!  The index entries a landing's change list takes:
//! an entry is taken when a name of the list is its path,
//! or a directory above it.
//! Why:
//!  A landing's change list names one path for every file the commit changed,
//! and the index holds one entry for every file of the checkout,
//! so a question asked of every name about every entry grows with the entries times the names:
//! issue 6744 counted 8,398,848 questions for a landing of 4,097 staged paths.
//!  Every name's entries stand in one run of the index,
//! so each name is answered by searching the entries rather than by reading them:
//! the paths equal to the name,
//! and the paths from the name and a slash up to,
//! and not including,
//! the name and the byte after a slash,
//! which are exactly the paths below the name as a directory.
//!  A name is never dropped at the first path that stands after it,
//! which is the mistake this file was first written with,
//! and the reason is the index's own byte order:
//! the dot and the dash sort below the slash,
//! so `a.txt` stands before `a/x` in one index,
//! and the name `a` still has an entry to take after that file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const taken: Uint8Array[] = selectedPaths(entries, names); // the names in any order
//! ```

use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::FullEntry;

#[cfg(test)]
thread_local! {
    /// How many times one entry's path was compared against a key during a search,
    /// counted by the controls and never by the release executable.
    /// It is per thread,
    /// so a control that counts its own searches cannot be disturbed by another control's.
    static SELECTION_QUESTIONS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// What:
///   `selection_questions()` answers how many entries' paths this thread's searches have compared against a key so far.
/// Why:
///   A control reads it before and after one selection and asserts the count,
///  which is how "a name costs the logarithm of the entries" is shown rather than argued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectionQuestions(): number // comparisons asked so far
/// ```
#[cfg(test)]
pub(crate) fn selection_questions() -> u64 {
    return SELECTION_QUESTIONS.get();
}

/// What:
///  Counts one comparison of an entry's path against a key,
///  for the controls.
/// Why:
///  The release executable pays nothing for a count no reader of a landing's answer asks for,
///  and the number is what a control compares before and after the search it measures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteSelectionQuestion(): void
/// ```
#[cfg(test)]
fn note_selection_question() {
    // The count this thread had made before this question, which this question adds to.
    let before: u64 = selection_questions();
    // The count with this question added, kept for the next reader.
    SELECTION_QUESTIONS.set(before + 1);
}

/// What:
///  Does nothing:
///  the release executable counts no comparison a search makes.
/// Why:
///  `first_at` asks the counter on every comparison either way,
///  so a build without the controls pays one call and no count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteSelectionQuestion(): void {} // release build
/// ```
#[cfg(not(test))]
fn note_selection_question() {}

/// What:
///  The position of the first entry whose path is not before `path`,
///  which is where the run of entries a name takes begins in the index's byte order.
/// Why:
///   A name's entries are one run of the index,
///  so one search answers where that run starts rather than one read of the index for each name.
///  The entries arrive in the index file's own path order,
///  which every lookup in the reset relies on already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstAt(entries: FullEntry[], path: Uint8Array): number // the first index whose path is not before `path`
/// ```
pub(crate) fn first_at(
    entries: &[FullEntry],
    path: &[u8],
) -> usize {
    // The two ends of the stretch the search has not looked at yet, which each turn halves.
    let (mut low, mut high): (usize, usize) = (0, entries.len());
    while low < high {
        // The middle of the stretch, which is where the search asks.
        let middle: usize = low + (high - low) / 2;
        // One entry's path compared against the key, which the controls count.
        note_selection_question();
        if entries[middle].path.as_slice() < path {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    return low;
}

/// What:
///  The key the run of entries below a name begins at:
///  the name and the byte `last`.
/// Why:
///  The paths below a name as a directory are the paths from the name and a slash to,
///  and not including,
///  the name and the byte after a slash,
///  and both ends of that run are keys this builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyBelow = (name: Uint8Array, last: number): Uint8Array => Uint8Array.from([...name, last]);
/// ```
fn key_below(
    name: &[u8],
    last: u8,
) -> Vec<u8> {
    // The name's bytes and the one that closes its run, which is the first byte past everything below it.
    let mut key: Vec<u8> = Vec::with_capacity(name.len() + 1);
    key.extend_from_slice(name);
    key.push(last);
    return key;
}

/// What:
///  The paths of the entries of `entries` that a name of `names` takes,
///  in the order the entries stand in,
///  answered by searching the entries once for each distinct name rather than by reading them once for each name.
/// Why:
///  The entries are in path order,
///  so a name's entries are one run of them,
///  and each end of that run is a search:
///  the paths equal to the name,
///  and the paths from the name and a slash up to,
///  and not including,
///  the name and the byte after a slash.
///  A name therefore costs three searches over the entries and not the entries themselves,
///  and what it takes is copied once.
///  The names are put in one order and de-duplicated first:
///  a landing's change list arrives already sorted and without repeats,
///  so that step is one scan of it,
///  and a caller's list that is not in order pays names times the logarithm of names.
///  The rule reads the two ends of a run and never compares a whole path with a name to decide which stands first,
///  which is what keeps it right in the index's byte order:
///  the dot and the dash sort below the slash,
///  so a file whose name begins a directory's name stands between the name and its entries.
///  What bounds it:
///  a call asks at most three searches for each distinct name,
///  and a search over the entries asks at most the logarithm of the entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectedPaths(entries: FullEntry[], names: Uint8Array[]): Uint8Array[] {
///   const ordered = distinctSorted(names);
///   const taken: Uint8Array[] = [];
///   for (const name of ordered) {
///     for (let at = firstAt(entries, name); at < entries.length && entries[at].path.equals(name); at += 1) taken.push(entries[at].path);
///     const low = firstAt(entries, keyBelow(name, 0x2f));
///     const high = firstAt(entries, keyBelow(name, 0x30));
///     for (const entry of entries.slice(low, high)) taken.push(entry.path);
///   }
///   return taken;
/// }
/// ```
pub(crate) fn selected_paths(
    entries: &[FullEntry],
    names: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    // The names as borrowed slices, which the searches below read without copying a byte of them.
    let mut ordered: Vec<&[u8]> = Vec::with_capacity(names.len());
    for name in names {
        ordered.push(name.as_slice());
    }
    // Whether the names already stand in path order, which a caller's list need not and a landing's own does.
    if !ordered.is_sorted() {
        // An unsorted list pays one sort, which is the only step here that is not a search.
        ordered.sort_unstable();
    }
    // A name given twice takes one set of entries, so the list is read once for each distinct name.
    ordered.dedup();
    // The entries a name takes, in the order the entries stand in, which is the order the reset needs below.
    let mut taken: Vec<Vec<u8>> = Vec::new();
    for name in ordered {
        // The first entry whose path is not before the name, which is where the entries equal to it begin.
        let mut at: usize = first_at(entries, name);
        while let Some(entry) = entries.get(at) {
            if entry.path.as_slice() != name {
                break;
            }
            taken.push(entry.path.clone());
            at += 1;
        }
        // The entries below the name as a directory: the run from the name and a slash to the name and the byte after it.
        let below: Vec<u8> = key_below(name, b'/');
        let after: Vec<u8> = key_below(name, b'0');
        let low: usize = first_at(entries, below.as_slice());
        let high: usize = first_at(entries, after.as_slice());
        for entry in &entries[low..high] {
            taken.push(entry.path.clone());
        }
    }
    return taken;
}

#[cfg(test)]
#[path = "index_reset_selection_tests.rs"]
mod tests;
