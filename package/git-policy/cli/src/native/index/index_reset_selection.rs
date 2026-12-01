//! What:
//!  The index entries a landing's change list takes:
//! an entry is taken when a name of the list is its path,
//! or a directory above it.
//! Why:
//!  A landing's change list names one path for every file the commit changed,
//! and the index holds one entry for every file of the checkout,
//! so a question asked of every name about every entry grows with the entries times the names:
//! issue 6744 counted 8,398,848 questions for a landing of 4,097 staged paths.
//!  Both lists are sorted by path,
//! so they can be read once:
//! the entries stand in the index file's own path order,
//! and this module puts the names in that order itself,
//! so a name that is behind an entry and not above it is behind every later entry too,
//! and is dropped once for the whole scan.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const taken: Uint8Array[] = selectedPaths(entries, names); // the names in any order
//! ```

use crate::index_full::FullEntry;

#[cfg(test)]
thread_local! {
    /// How many times one name of a change list was asked about one entry's path,
    /// counted by the controls and never by the release executable.
    /// It is per thread,
    /// so a control that counts its own selection cannot be disturbed by another control's.
    static SELECTION_QUESTIONS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// What:
///   `selection_questions()` answers how many times this thread's selections have asked one name about one entry's path
///  so far.
/// Why:
///   A control reads it before and after one selection and asserts the count,
///  which is how "the selection is one pass over the entries and the names" is shown rather than argued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectionQuestions(): number // questions asked so far
/// ```
#[cfg(test)]
pub(crate) fn selection_questions() -> u64 {
    return SELECTION_QUESTIONS.get();
}

/// What:
///  Counts one question a name was asked about an entry's path,
///  for the controls.
/// Why:
///  The release executable pays nothing for a count no reader of a landing's answer asks for,
///  and the number is what a control compares before and after the scan it measures.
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
///  the release executable counts no question a selection asks.
/// Why:
///  `place_of` asks the counter on every question either way,
///  so a build without the controls pays one call and no count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteSelectionQuestion(): void {} // release build
/// ```
#[cfg(not(test))]
fn note_selection_question() {}

/// What:
///  How one name of a change list stands against one entry's path,
///  as one of three named answers.
///  The other ways to carry the three answers are a pair of booleans and an `Option<bool>`,
///  and both can hold a state this question cannot:
///  a pair of booleans can say "behind it" and "after it" at once,
///  and an `Option<bool>` cannot name which of the two "not taken" means.
/// Why:
///  The scan must tell a name it may drop for good from a name a later entry may take,
///  and naming the three answers keeps that difference in the type rather than in a comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Placement = "takes" | "behind" | "after";
/// ```
enum Placement {
    /// The name is the path itself or a directory above it,
    /// so it takes this entry.
    Takes,
    /// The name is behind the path and above nothing below it,
    /// so it is behind every later entry of the index as well.
    Behind,
    /// The name is after the path,
    /// so it may take a later entry and takes nothing here.
    After,
}

/// What:
///  How one name of the change list stands against one entry's path,
///  asked as the one question the scan counts:
///  the name is the path itself,
///  a directory above it,
///  behind it and above nothing below it,
///  or after it.
/// Why:
///  A literal pathspec takes its own entry and everything below it as a directory,
///  and never a path that merely begins with the name,
///  which is Git's rule for the plain names a landing resets.
///  The three answers are what lets one pass over both lists know when a name is spent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeOf(name: Uint8Array, path: Uint8Array): Placement
/// ```
fn place_of(
    name: &[u8],
    path: &[u8],
) -> Placement {
    // One name asked about this entry's path, which the controls count.
    note_selection_question();
    if path == name {
        return Placement::Takes;
    }
    if path.starts_with(name) && path.get(name.len()) == Some(&b'/') {
        return Placement::Takes;
    }
    if name < path {
        return Placement::Behind;
    }
    return Placement::After;
}

/// What:
///  The paths of the entries of `entries` that a name of `names` takes,
///  in the order the entries stand in,
///  read in one pass over the two lists.
///  `entries` arrives in the index file's path order,
///  and `names` may be in any order:
///  it is put in that order here.
/// Why:
///  The reset above needs exactly those paths,
///  and one function owns the question so a control can count the scan and compare its answer with the rule it
///  replaces.
///  What bounds the pass:
///  each turn of the inner loop either drops one name for good,
///  which happens at most once for each name,
///  or ends the entry's turn,
///  which happens at most once for each entry,
///  so the whole call asks at most one question per entry plus one per name however long the two lists are,
///  and it holds one borrowed slice per name rather than a copy of any list,
///  so the stack is constant and no list is rebuilt.
///  An entry's path is copied only when it is taken.
///  The order check before the pass reads the names once,
///  and the sort it may ask for costs names times the logarithm of names at worst:
///  a landing's own change list arrives already sorted,
///  because the walk that makes it sorts and drops the repeats,
///  so the landing's scan pays the check and no sort.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectedPaths(entries: FullEntry[], names: Uint8Array[]): Uint8Array[] {
///   const ordered = [...names].sort(byBytes);
///   const taken: Uint8Array[] = [];
///   let at = 0;
///   for (const entry of entries) {
///     while (at < ordered.length) {
///       const place = placeOf(ordered[at], entry.path);
///       if (place === "behind") { at += 1; continue; }
///       if (place === "takes") { taken.push(entry.path); }
///       break;
///     }
///   }
///   return taken;
/// }
/// ```
pub(crate) fn selected_paths(
    entries: &[FullEntry],
    names: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    // The names as borrowed slices, which the pass below reads in one order without copying a byte of them.
    let mut ordered: Vec<&[u8]> = Vec::with_capacity(names.len());
    for name in names {
        ordered.push(name.as_slice());
    }
    // Whether the names already stand in path order, which a caller's list need not and a landing's own does.
    if !ordered.is_sorted() {
        // An unsorted list pays one sort, which is what lets the pass below read both lists once.
        ordered.sort_unstable();
    }
    // The position of the first name that may still take an entry from here on, which only moves forward.
    let mut at: usize = 0;
    // The entries a name takes, in the order the entries stand in, which is the order the reset needs below.
    let mut taken: Vec<Vec<u8>> = Vec::new();
    for entry in entries {
        // The path this entry's turn asks the current name about.
        let path: &[u8] = entry.path.as_slice();
        // The name at `at` is asked about this path,
        // and a name behind the path is dropped once for the whole scan:
        // a later entry stands after this path, so a name behind this path is behind it too,
        // unless the name is a directory above it, which `place_of` answers as taking it.
        while at < ordered.len() {
            match place_of(ordered[at], path) {
                Placement::Behind => at += 1,
                Placement::Takes => {
                    taken.push(entry.path.clone());
                    break;
                }
                Placement::After => break,
            }
        }
    }
    return taken;
}

#[cfg(test)]
#[path = "index_reset_selection_tests.rs"]
mod tests;
