//! What:
//! Whether two paths name one folder when one of them is reached through a symbolic link or a bind mount,
//! and every folder a path stands at or above under the spelling it was given and under the spelling its links lead to.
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
//! A folder is one thing and its place in the tree is another:
//! a link to a folder below a mount point names the folder the link leads to,
//! and the mount point stands above that folder rather than above the link,
//! so the folders a path is asked about are taken under both spellings
//! (H-2 of the second-pass read of `0.1.5-alpha.29`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function sameFolder(left: string, right: string): boolean
//! export function resolved(path: string): string | undefined
//! export function ancestorsUnderEverySpelling(path: string): string[]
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
/// `pub(super) fn same_folder(left: &Path, right: &Path) -> bool` says whether two paths name one folder.
/// Why:
/// A mount point's line and the path a pass asks about are compared by this question everywhere,
/// so a spelling can be followed in one place instead of at every answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sameFolder = (left: string, right: string): boolean => left === right || (resolved(left) !== undefined && resolved(left) === resolved(right));
/// ```
pub(super) fn same_folder(
    left: &Path,
    right: &Path,
) -> bool {
    if left == right {
        return true;
    }
    let Some(found) = resolved(left) else {
        return false;
    };
    return resolved(right).as_deref() == Some(found.as_path());
}

/// What:
/// `pub(super) fn ancestors_under_every_spelling(path: &Path) -> Vec<PathBuf>` is every folder at or above `path`,
/// deepest first,
/// once as the path spells it
/// and then once each as the links along it resolve.
/// Why:
/// A mount point stands above the folder a link leads to,
/// and the folders above that folder are on another branch of the tree than the folders the path itself spells:
/// a link that stands beside the mount point and leads to a folder below it
/// (what a build leaves behind in a bare mount point while the file system is away)
/// put the mount point in neither the spelled part of the path nor the folder a link was matched by,
/// so the absence below it read as gone (H-2 of the second-pass read of `0.1.5-alpha.29`).
/// The resolved spelling is asked once for the whole path and kept for the process,
/// and the folders above it are not resolved again:
/// a spelling that resolves ends at the folders the kernel writes into the mount table,
/// so asking the file system again about each of them would buy nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ancestorsUnderEverySpelling = (path: string): string[] => { const folders: string[] = []; for (const above of ancestorsOf(path)) pushOnce(folders, above); const found = resolved(path); if (found !== undefined) for (const above of ancestorsOf(found)) pushOnce(folders, above); return folders; };
/// ```
pub(super) fn ancestors_under_every_spelling(path: &Path) -> Vec<PathBuf> {
    // What: `folders` collects the folders to ask about, each at most once, deepest first.
    // Why: a test's own record names one folder, and the same folder reached twice would be asked about twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders: string[] = [];
    // ```
    let mut folders: Vec<PathBuf> = Vec::new();
    for above in path.ancestors() {
        push_once(&mut folders, above);
    }
    // What: `resolved(path)` is the file system's own spelling of the folder the path reaches, following every link along it.
    // Why: the folders above a link's target are the ones a mount point the path never spells stands among.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = resolved(path);
    // ```
    if let Some(found) = resolved(path) {
        for above in found.ancestors() {
            push_once(&mut folders, above);
        }
    }
    // What: the list itself, which is the answer: a vector of owned paths, borrowed here by the caller.
    // Why: the caller walks it several times and cannot be handed an iterator of borrowed parts of a temporary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folders;
    // ```
    return folders;
}

/// What:
/// `fn push_once(folders: &mut Vec<PathBuf>, folder: &Path)` adds one folder to a list
/// when the list does not hold it yet.
/// Why:
/// The spelled path and the resolved one meet at the root and often at the folders above it,
/// and asking the three readings about the same folder twice costs a scan of the record each time.
/// `&mut Vec<PathBuf>` lends the list so it can be appended in place,
/// where passing it by value would move it away from the caller
/// (`&[PathBuf]` would lend it for reading only and could not be appended to),
/// and `&Path` lends the folder,
/// which the list copies rather than keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pushOnce = (folders: string[], folder: string): void => { if (folders.includes(folder)) return; folders.push(folder); };
/// ```
fn push_once(
    folders: &mut Vec<PathBuf>,
    folder: &Path,
) {
    // What: `folders.iter().any(|kept| kept == folder)` asks whether any folder already in the list names this one, byte for byte.
    // Why: the two spellings of one folder are one question, and asking it twice is wasted work.
    // Gotcha: this compares the spellings and does not follow a link; it only drops the repeats the two lists share.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (folders.some((kept) => kept === folder)) return;
    // ```
    if folders.iter().any(|kept| {
        return kept == folder;
    }) {
        return;
    }
    folders.push(folder.to_path_buf());
}

/// The tests of the two questions.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so the module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "one_folder_in_two_spellings_tests.rs"]
mod one_folder_in_two_spellings_tests;
