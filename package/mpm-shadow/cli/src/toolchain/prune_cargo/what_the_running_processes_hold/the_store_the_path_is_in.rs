//! What:
//! One store,
//! in the two spellings a path inside it can have:
//! the one this account's scope builds,
//! and the one the kernel reports.
//! Why:
//! The kernel resolves every path a process's record names,
//! and the scope builds the store's path out of the data home as the environment spells it,
//! which is not resolved:
//! on a machine whose home or data home is a symbolic link the two spellings share no prefix,
//! so a version a running program is using would be kept by no rule and deleted under it.
//! One store is read once for the whole pass,
//! so every path a process names is compared against one answer.
//! A store this run cannot resolve keeps every version it would judge and says one line about it,
//! because a path nobody can place is no evidence that a process is not using it.
//! A caller imports from `what_the_running_processes_hold` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-store-the-path-is-in.ts
//! type TheStoreThePathIsIn = { asTheAccountSpellsIt: string; asTheKernelReportsIt: string };
//! function theStoreResolved(store: string): TheStoreResolved;
//! function theLineAboutAStoreThisRunCannotResolve(store: string, why: string): string;
//! ```

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
/// Why:
/// The one line this module says names a folder,
/// and a folder whose name holds a newline or a control character would otherwise be printed as two lines or as
/// text a person cannot read back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shownInASentence } from '../../a-path-in-a-printed-line.ts';
/// ```
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// Imports `fs` from `std`,
/// whose one call here turns the store's path into the spelling the kernel reports.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// which tells a store that is not there apart from one this run may not resolve.
use std::io::ErrorKind;
/// Imports what this file uses from `std::path`:
/// the borrowed store a question names,
/// and the owned paths the two spellings are held in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The store the version directories live in,
/// in the two spellings one path inside it can have:
/// the one this account's scope builds,
/// and the one the kernel reports.
/// Why:
/// The kernel resolves every path a process's record names,
/// and the scope builds the store's path out of the data home as the environment spells it,
/// which is not resolved:
/// on a machine whose home or data home is a symbolic link the two spellings share no prefix,
/// so a version a running program is using would be found by neither and deleted under it.
/// One store is read once for the whole pass,
/// so every path a process names is compared against one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheStoreThePathIsIn = { asTheAccountSpellsIt: string; asTheKernelReportsIt: string };
/// ```
pub(super) struct TheStoreThePathIsIn {
    /// The store's path as this account's scope builds it,
    /// which is the spelling every version directory and every printed line uses.
    pub(super) as_the_account_spells_it: PathBuf,
    /// The store's path as the kernel reports it,
    /// which is the spelling every process's record comes in.
    pub(super) as_the_kernel_reports_it: PathBuf,
}

/// The methods of `TheStoreThePathIsIn`.
impl TheStoreThePathIsIn {
    /// What:
    /// The path `named` lies inside this store:
    /// the same path spelled the way this account spells the store,
    /// or nothing when it lies outside it.
    /// Why:
    /// A path outside the store cannot be inside a version directory of it,
    /// and a path inside it has to come back in the scope's own spelling,
    /// because that is what the deletion sites and the printed lines name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// aPathOfThisStore(named: string): string | undefined {
    ///   if (!named.startsWith(this.asTheKernelReportsIt + '/')) return undefined;
    ///   return this.asTheAccountSpellsIt + named.slice(this.asTheKernelReportsIt.length);
    /// }
    /// ```
    pub(super) fn a_path_of_this_store(
        &self,
        named: &Path,
    ) -> Option<PathBuf> {
        // What: the part of `named` below the store, or nothing when the kernel's spelling of the store is not a
        //  prefix of it at all.
        // Why: that one comparison is what tells a path inside the store from every other path the machine hands
        //  this read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const below = named.slice(this.asTheKernelReportsIt.length + 1);
        // ```
        let below_the_store: &Path = match named.strip_prefix(&self.as_the_kernel_reports_it) {
            Ok(found) => found,
            Err(_) => return None,
        };
        // What: that part joined onto the spelling this account uses, which is the path every caller of this
        //  answer asked about.
        // Why: `keeps` is handed a version directory built from the scope's own store path, and a path in the
        //  kernel's spelling would share no prefix with it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return pathJoin(this.asTheAccountSpellsIt, below);
        // ```
        return Some(self.as_the_account_spells_it.join(below_the_store));
    }
}

/// What:
/// What this run could read about the store's path in the form the kernel reports paths in.
/// Why:
/// The three answers lead to three different rules:
/// a store this run can place is compared in the kernel's spelling,
/// a store that is not there holds no version to keep,
/// and a store this run cannot place keeps every version it would judge,
/// because a path this run cannot resolve is no evidence that a running process is not using it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheStoreResolved = { at: string } | 'not-there' | { unreadable: string };
/// ```
pub(super) enum TheStoreResolved {
    /// The store is there,
    /// and this is its path in the form the kernel reports paths in.
    At {
        /// The store's own resolved path,
        /// which is the spelling every process's record comes in.
        resolved: PathBuf,
    },
    /// The store is not there,
    /// so nothing is installed under it and nothing can be held there.
    NotThere,
    /// The store's path could not be resolved,
    /// in the file system's own words.
    Unreadable {
        /// What the file system said,
        /// which a person reads to tell a link this account cannot follow from a folder that is gone.
        why: String,
    },
}

/// What:
/// The store's path in the form the kernel reports paths in,
/// read once for the whole pass.
/// Why:
/// Every path a process's record names is resolved by the kernel,
/// so the one path this read compares them against has to be resolved as well;
/// reading it once keeps every process of the pass compared against one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStoreResolved(store: string): TheStoreResolved
/// ```
pub(super) fn the_store_resolved(toolchain_root: &Path) -> TheStoreResolved {
    return match fs::canonicalize(toolchain_root) {
        // What: the store's own resolved path, which is the spelling the kernel hands this read.
        // Why: every comparison below is between two paths the kernel resolved.
        Ok(resolved) => TheStoreResolved::At {
            resolved,
        },
        // What: the store is not there, which is the state of a machine whose first install has not run.
        // Why: a folder that does not exist holds no version, so there is nothing under it to keep.
        Err(error) if error.kind() == ErrorKind::NotFound => TheStoreResolved::NotThere,
        // What: the store's path could not be resolved for another reason, in the file system's own words.
        // Why: the caller keeps every version and says so, because a path this run cannot place is no evidence
        //  about what a process is using.
        Err(error) => TheStoreResolved::Unreadable {
            why: error.to_string(),
        },
    };
}

/// What:
/// The one line this read says when it cannot resolve the store's path,
/// and so keeps every version it would have judged.
/// Why:
/// A pass that keeps everything in silence is a pass nobody can tell apart from one that found nothing to keep,
/// and the line names the folder and the file system's own words,
/// so a person can tell a link this account cannot follow from a folder that is gone.
/// The line changes no decision:
/// every version is kept whether or not it is printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineAboutAStoreThisRunCannotResolve(store: string, why: string): string
/// ```
pub(super) fn the_line_about_a_store_this_run_cannot_resolve(
    toolchain_root: &Path,
    why: &str,
) -> String {
    return format!(
        "mpm-shadow: kept every version under {}: this run could not resolve that folder's path ({why}), so \
         it cannot tell which versions a running process is using, and every version it would judge stays; a \
         later pass judges them again",
        shown_in_a_sentence(toolchain_root)
    );
}
