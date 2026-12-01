//! What:
//!  The index entries a landing's change list takes:
//! an entry is taken when a name of the list is its path,
//! or a directory above it.
//! Why:
//!  A landing's change list names one path for every file the commit changed,
//! and the index holds one entry for every file of the checkout,
//! so a question asked of every name about every entry grows with the entries times the names:
//! issue 6744 counted 8,398,848 questions for a landing of 4,097 staged paths.
//!  This module owns that question,
//! so one function answers the reset's scan and a control can count it and compare its answer with the rule the
//! selection replaces.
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
///  the rule asks the counter on every question either way,
///  so a build without the controls pays one call and no count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteSelectionQuestion(): void {} // release build
/// ```
#[cfg(not(test))]
fn note_selection_question() {}

/// What:
///  Whether the path is one a literal pathspec `name` selects:
///  the name itself or anything below it.
/// Why:
///  This is the rule a landing's literal pathspecs follow,
///  and it is what the controls below compare the selection against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectedOneName(path: Uint8Array, name: Uint8Array): boolean
/// ```
fn selected_one_name(
    path: &[u8],
    name: &[u8],
) -> bool {
    // One name asked about this entry's path, which the controls count.
    note_selection_question();
    return path == name
        || (path.starts_with(name) && path.get(name.len()) == Some(&b'/'));
}

/// What:
///  Whether the path is one some name of `names` selects.
/// Why:
///  The scan answers every entry of the index from the whole change list,
///  and it is the shape this round measures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taken = (path: Uint8Array, names: Uint8Array[]) => names.some((name) => selectedOneName(path, name));
/// ```
fn selected(
    path: &[u8],
    names: &[Vec<u8>],
) -> bool {
    for name in names {
        if selected_one_name(path, name.as_slice()) {
            return true;
        }
    }
    return false;
}

/// What:
///  The paths of the entries of `entries` that a name of `names` takes,
///  in the order the entries stand in.
/// Why:
///  The reset above needs exactly those paths,
///  and one function owns the question so a control can count the scan and compare its answer with the rule it
///  replaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectedPaths(entries: FullEntry[], names: Uint8Array[]): Uint8Array[]
/// ```
pub(crate) fn selected_paths(
    entries: &[FullEntry],
    names: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    // The entries one name of the change list takes, in path order, which is the order the reset needs below.
    let mut taken: Vec<Vec<u8>> = Vec::new();
    for entry in entries {
        if selected(entry.path.as_slice(), names) {
            taken.push(entry.path.clone());
        }
    }
    return taken;
}

#[cfg(test)]
#[path = "index_reset_selection_tests.rs"]
mod tests;
