//! Which paths lie at or below a place that gave no answer,
//! so that what was listed there is kept.

/// Imports the set type of the standard library.
/// What:
///     `HashSet` holds each value once and says at once whether it holds one.
///     Its sibling `BTreeSet` keeps an order too,
///     which nothing here needs.
/// Why:
///     The found entries and the silent places are both asked once for every listed entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Set`.
/// ```
use std::collections::HashSet;

/// Imports the standard library's borrowed and owned file path types.
/// What:
///     `Path` is a borrowed view of a file path;
///     its sibling `PathBuf` is the owned one.
/// Why:
///     The functions here only read paths lent to them,
///     and the merge keeps owned ones in a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Whether `path` is one of `places` or lies below one.
/// It asks the set once per folder level,
/// however many places there are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const liesAtOrBelow = (path: string, places: Set<string>) => ancestorsAndSelf(path).some((p) => places.has(p));
/// ```
pub fn lies_at_or_below(
    path: &Path,
    places: &HashSet<PathBuf>,
) -> bool {
    // `path.ancestors()` gives the path itself, then the folder it is in, and so on up to the top.
    for above in path.ancestors() {
        if places.contains(above) {
            return true;
        }
    }
    return false;
}

/// What:
///     `struct SilentPlaces<'a>(HashSet<&'a Path>)` holds the paths that gave no answer as a set of borrowed views.
///     `'a` says that it lives no longer than the list it borrows from.
///     A set over a `Vec`,
///     because it is asked once for every listed entry.
/// Why:
///     A drive that is pulled out in the middle of a large walk leaves a silent path for each folder it still had
///     to list.
///     Going through all of them for every track would take the square of the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SilentPlaces = ReadonlySet<string>;
/// ```
pub struct SilentPlaces<'a>(
    /// The paths themselves,
    /// a file or a folder that stands for all below it.
    HashSet<&'a Path>,
);

/// How the silent places are gathered and asked.
impl SilentPlaces<'_> {
    /// Gathers the paths that gave no answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const among = (unanswered: string[]): SilentPlaces => new Set(unanswered);
    /// ```
    pub fn among(unanswered: &[PathBuf]) -> SilentPlaces<'_> {
        // `.map(PathBuf::as_path)` lends each owned path as a view, and `.collect()` gathers the views into the set.
        return SilentPlaces(unanswered.iter().map(PathBuf::as_path).collect());
    }

    /// Whether `path` is,
    /// or lies below,
    /// a path that gave no answer,
    /// so that nothing is known about it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const cover = (silent: SilentPlaces, path: string) => ancestorsAndSelf(path).some((above) => silent.has(above));
    /// ```
    pub fn cover(
        &self,
        path: &Path,
    ) -> bool {
        // Nearly every walk is answered everywhere, and then no path is taken apart.
        if self.0.is_empty() {
            return false;
        }
        // What:     `path.ancestors()` gives the path itself, then the folder it is in, and so on up to the top.
        // Why:      The set is asked as often as the path is deep, however many places are silent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const above of ancestorsAndSelf(path)) if (silent.has(above)) return true;
        // ```
        for above in path.ancestors() {
            if self.0.contains(above) {
                return true;
            }
        }
        return false;
    }
}

/// Puts back into a walk's result every listed entry that the walk could not ask about.
/// When the walk left something unasked,
/// the result is then handed to `sort`,
/// which puts it in the caller's order.
///
/// What:
///     `sort: impl FnOnce(&Path, &mut Vec<PathBuf>)` is a function the caller hands in,
///     run at most once,
///     that gets the root and the list lent for changing.
/// Why:
///     The order of a walk belongs to the program that walks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepWhatGaveNoAnswer(root: string, listed: string[], found: string[], unanswered: string[], sort: (root: string, paths: string[]) => void): void
/// ```
pub fn keep_what_gave_no_answer(
    root: &Path,
    listed: &[PathBuf],
    found: &mut Vec<PathBuf>,
    unanswered: &[PathBuf],
    sort: impl FnOnce(&Path, &mut Vec<PathBuf>),
) {
    // A walk that was answered everywhere is taken as it is, with no work.
    if unanswered.is_empty() {
        return;
    }
    // What:     `let present: HashSet<&Path> = found.iter().map(PathBuf::as_path).collect();` builds
    //           a set of borrowed views of the found paths. `.iter()` lends each, `.map(PathBuf::as_path)` turns
    //           each owned path into its borrowed view and `.collect()` gathers them into the set named by the type.
    //           `HashSet` over `Vec` because it is asked "is this one in it" once per listed entry.
    // Why:      An entry the walk did find must not be added twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const present = new Set(found);
    // ```
    let present: HashSet<&Path> = found.iter().map(PathBuf::as_path).collect();
    let silent: SilentPlaces<'_> = SilentPlaces::among(unanswered);
    let mut kept: Vec<PathBuf> = Vec::new();
    for path in listed {
        if !present.contains(path.as_path()) && silent.cover(path) {
            // `.clone()` copies the listed path, because the result owns its paths.
            kept.push(path.clone());
        }
    }
    // `.extend(kept)` moves every kept path to the end of the result.
    found.extend(kept);
    sort(root, found);
}

/// The tests of the silent places and of what is kept.
#[cfg(test)]
#[path = "places_that_gave_no_answer_tests.rs"]
mod tests;
