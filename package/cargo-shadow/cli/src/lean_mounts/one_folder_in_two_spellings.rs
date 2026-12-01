//! What:
//! Whether two paths name one folder when one of them is reached through a symbolic link or a bind mount.
//! Why:
//! The mount table,
//! the register and this tool's own record keep the spelling the kernel gave them,
//! and a person reaches the same folder through a link they made,
//! through a link a checkout left,
//! or under a bind mount written another way.
//! A rule that compared the bytes of the two spellings matched no line of any of the three,
//! so a path under a mount point a pass had seen a file system mounted at read as a path under a plain folder,
//! and the tree that held it went at the seven-day bar while its file system was away
//! (Low 3 of the second-pass read of `0.1.5-alpha.27`,
//! which left it because under an empty mount point the direction is keep,
//! and the third reader's Medium 3,
//! where the mount point holds strays and the direction is removal).
//! The bytes are compared first and the file system is asked only when they differ,
//! so a machine whose paths are spelled as the table spells them asks nothing new.
//! A reading prepares the two shapes of its own lines once,
//! when it is read,
//! and a folder is then a lookup in them rather than a comparison with every line:
//! the question used to be asked once for every line of every reading,
//! for every folder above every path,
//! which cost 43 µs a question at the record this account holds and 1.55 ms at a record of 4,000,
//! against 15 µs and 0.02 µs for a comparison with the bytes alone
//! (`doc/the-cost-of-the-mount-match-measured-2026-12-01.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Spellings = { asWritten: Set<string>; resolved: Set<string> }
//! export const spellingsOf = (points: string[]): Spellings
//! export const names = (s: Spellings, folder: string): boolean
//! export function resolved(path: string): string | undefined
//! ```

/// What:
/// `use std::cell::RefCell;` imports the cell one thread's answers to the file system are kept in.
/// Why:
/// A pass asks the same question about thousands of paths and about the same few dozen mount points,
/// and the answers may be kept without a lock because a process judges one folder at a time on one thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answers = new Map<string, string | undefined>()
/// ```
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string
/// ```
use std::{
    cell::RefCell,
    collections::BTreeMap,
    collections::BTreeSet,
    ffi::OsString,
    path::{
        Path,
        PathBuf,
    },
};

thread_local! {
    /// Every path this thread has already resolved,
    /// so the same mount point is asked about once and not once per path,
    /// and every path the file system answered nothing for is kept too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ANSWERS: Map<string, string | undefined> = new Map()
    /// ```
    static ANSWERS: RefCell<BTreeMap<PathBuf, Option<PathBuf>>> = const { RefCell::new(BTreeMap::new()) };
}

/// What:
/// `pub(super) fn resolved(path: &Path) -> Option<PathBuf>` is the path with every symbolic link in its existing part followed,
/// and the part that is not there kept as it was written.
/// Why:
/// A mount point the record names is a folder that exists,
/// so its spelling can be followed whole,
/// while the path a pass asks about is usually missing below that folder:
/// `realpath` answers nothing for a path that is not there,
/// and the missing part carries no link to follow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolved = (path: string): string | undefined => { const below: string[] = []; for (const above of ancestorsOf(path)) { const found = realpathSync(above); if (found !== undefined) return below.reverse().reduce((whole, part) => join(whole, part), found); below.push(basename(above)); } return undefined; };
/// ```
pub(super) fn resolved(path: &Path) -> Option<PathBuf> {
    // What: `kept` is the answer this thread already has for this path, and `asked` is the file system's answer below.
    // Why: a pass asks about one mount point from thousands of paths, and every one of them would otherwise walk the path again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = ANSWERS.get(path); if (kept !== undefined) return kept;
    // ```
    if let Some(kept) = ANSWERS.with(|slot| {
        return slot.borrow().get(path).cloned();
    }) {
        return kept;
    }
    // What: `below` collects the path's own last components while the folders above it do not exist, deepest first.
    // Why: the components below the deepest folder that is there were never followed by the kernel, so they are kept as written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const below: string[] = [];
    // ```
    let mut below: Vec<OsString> = Vec::new();
    for above in path.ancestors() {
        // What: `std::fs::canonicalize(above)` follows every link of a folder that is there and answers its one spelling.
        // Why: that is the spelling the kernel writes into the mount table, so this is the comparison the three readings need.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = tryRealpath(above);
        // ```
        if let Ok(found) = std::fs::canonicalize(above) {
            let mut whole: PathBuf = found;
            for part in below.iter().rev() {
                whole.push(part);
            }
            ANSWERS.with(|slot| {
                slot.borrow_mut().insert(path.to_path_buf(), Some(whole.clone()));
            });
            return Some(whole);
        }
        let Some(name) = above.file_name() else {
            ANSWERS.with(|slot| {
                slot.borrow_mut().insert(path.to_path_buf(), None);
            });
            return None;
        };
        below.push(name.to_os_string());
    }
    ANSWERS.with(|slot| {
        slot.borrow_mut().insert(path.to_path_buf(), None);
    });
    return None;
}

/// What:
/// `pub(super) struct Spellings` is one reading's mount points prepared for the question whether a folder is one of them:
/// the paths as the reading spells them,
/// and the one spelling each of them resolves to,
/// each in a sorted set so a lookup is logarithmic rather than a look at every line.
/// Why:
/// The rule used to ask a folder against every line of every reading,
/// which is ancestors times names,
/// and it asked the file system about the two spellings of every pair whose bytes differed,
/// so a record of 40 mount points cost 43 µs a question on this machine and one of 4,000 cost 1.55 ms
/// (measured 2026-12-01, `doc/the-cost-of-the-mount-match-measured-2026-12-01.md`).
/// The resolved spelling is the half that repeats:
/// the same few dozen mount points are asked about from thousands of paths,
/// and a path's spelling follows every symbolic link in the part of it that is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Spellings = { asWritten: Set<string>; resolved: Map<string, string> }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Spellings {
    // What: `as_written` is every mount point of this reading exactly as the reading spells it.
    // Why: a path spelled the way the reading spells it is answered without asking the file system anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // asWritten: Set<string>
    // ```
    as_written: BTreeSet<PathBuf>,
    // What: `resolved` goes from the spelling a mount point resolves to to the spelling the reading itself wrote for it.
    // Why: the sentence a person reads names the folder of the line they have to find and remove,
    // which is the reading's own spelling and not the link a pass walked through,
    // and a path reached through a link is matched by the folder it names.
    // Building this once per reading takes both halves out of the walk over a path's ancestors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resolved: Map<string, string>
    // ```
    resolved: BTreeMap<PathBuf, PathBuf>,
}

/// What:
/// `impl Spellings` reads a reading's mount points once and answers whether a folder is one of them.
/// Why:
/// The walk over a path's ancestors asks three readings about every ancestor,
/// so the question has to be a lookup and never a scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const of = (points: PathBuf[]): Spellings => ({ asWritten: new Set(points), resolved: new Set(points.map((p) => resolved(p)).filter(defined)) });
/// ```
/// What:
/// `pub static NONE: Spellings` is a reading that names no folder,
/// which is what a file that could not be read answers.
/// Why:
/// The walk asks three readings about every folder above a path,
/// and a file that could not be read is one empty set rather than an `Option` unwrapped at each ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NONE: Spellings = { asWritten: new Set(), resolved: new Map() }
/// ```
pub static NONE: Spellings = Spellings {
    as_written: BTreeSet::new(),
    resolved: BTreeMap::new(),
};

impl Spellings {
    /// What:
    /// `pub(super) fn of(points: &[PathBuf]) -> Spellings` is one reading's mount points,
    /// with the spelling each of them resolves to.
    /// Why:
    /// It is built once when the reading is read,
    /// so no question of a pass pays for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const of = (points: string[]): Spellings => { const asWritten = new Set(points); const resolvedSet = new Set<string>(); for (const point of points) { const found = resolved(point); if (found !== undefined) resolvedSet.add(found); } return { asWritten, resolved: resolvedSet }; };
    /// ```
    pub fn of(points: &[PathBuf]) -> Spellings {
        // What: `as_written` is the points themselves, and the sorted set drops a line an older record wrote twice.
        // Why: a lookup answers the same either way, and a record with a duplicate line would otherwise be prepared twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const asWritten = new Set<PathBuf>(points)
        // ```
        let as_written: BTreeSet<PathBuf> = points.iter().cloned().collect();
        // What: `resolved_points` holds one entry per point the file system answered for, from the spelling it resolved to to the
        // line the reading wrote.
        // Why: a point that no longer exists resolves to nothing, and a map from a spelling to nothing has nothing to look up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const resolvedPoints = new Map<string, string>()
        // ```
        let mut resolved_points: BTreeMap<PathBuf, PathBuf> = BTreeMap::new();
        for point in &as_written {
            // What: `resolved(point)` is the point with every link in its existing part followed, and nothing when no part of it is there.
            // Why: this is the spelling half of the question, taken once instead of once per question.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = resolved(point)
            // ```
            let found: Option<PathBuf> = resolved(point);
            if let Some(reached) = found {
                resolved_points.insert(reached, point.clone());
            }
        }
        return Spellings {
            as_written,
            resolved: resolved_points,
        };
    }

    /// What:
    /// `pub fn named_point(&self, folder: &Path) -> Option<&Path>` is the line of this reading that names the folder,
    /// under the spelling the reading wrote or under the one the folder resolves to.
    /// Why:
    /// A person's sentence names the folder of the line they have to find and remove,
    /// so the answer is the reading's own spelling and not the link a pass walked through,
    /// and the walk over a path's ancestors asks this once a folder rather than once a line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const namedPoint = (s: Spellings, folder: string): string | undefined => { const written = s.asWritten.get(folder); if (written !== undefined) return written; const found = resolved(folder); return found === undefined ? undefined : s.resolved.get(found); };
    /// ```
    pub fn named_point(
        &self,
        folder: &Path,
    ) -> Option<&Path> {
        if let Some(written) = self.as_written.get(folder) {
            return Some(written.as_path());
        }
        if self.resolved.is_empty() {
            return None;
        }
        // What: `found` is the folder's own spelling with the links of its existing part followed, kept per thread.
        // Why: two lines that are the same folder reached under two spellings are this half of the question, and a path whose bytes
        // match no line pays for it once rather than once for each line of the reading.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = resolved(folder)
        // ```
        let found: Option<PathBuf> = resolved(folder);
        let Some(reached) = found else {
            return None;
        };
        // What: `written` is the line the reading wrote whose own spelling resolves to this one.
        // Why: the sentence a person reads names the folder to find and remove, and the line is how they find it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const written = s.resolved.get(reached)
        // ```
        let written: Option<&PathBuf> = self.resolved.get(&reached);
        return written.map(|point| {
            return point.as_path();
        });
    }

    /// What:
    /// `pub fn names(&self, folder: &Path) -> bool` says whether this reading names the folder,
    /// which is the question `named_point` answers, asked without the line.
    /// Why:
    /// An arm that only keeps or passes over a folder needs no spelling,
    /// and one name for one question keeps the two callers in step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const names = (s: Spellings, folder: string): boolean => namedPoint(s, folder) !== undefined;
    /// ```
    pub fn names(
        &self,
        folder: &Path,
    ) -> bool {
        return self.named_point(folder).is_some();
    }
}

/// The tests of the two questions.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so the module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "one_folder_in_two_spellings_tests.rs"]
mod one_folder_in_two_spellings_tests;
