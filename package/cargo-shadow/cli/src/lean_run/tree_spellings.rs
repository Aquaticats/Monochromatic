//! What:
//! Whether two spellings name the same tree.
//! Why:
//! A person names a tree the way the shell completed it,
//! and `--why-tree` has to answer for the tree the pass judged whatever spelling it is given:
//! a link,
//! a trailing slash,
//! a `..`,
//! or the real path behind a base reached through a link.
//! A tree a real pass removed is gone,
//! so the comparison resolves every component against what is there rather than the path as a whole
//! (Low 7 of the second-pass read of `0.1.5-alpha.22`).
//! It sits in a file of its own because `src/lean_run_trees.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const sameTree = (left: string, right: string): boolean => ...
//! ```

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types a spelling is made of.
/// Why:
/// Both are paths taken from a command line or from an outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `pub(crate) fn same_tree(left: &Path, right: &Path) -> bool` says whether two spellings name the same path.
/// Why:
/// A person names a tree the way the shell completed it:
/// `../real-base/ab/00000000000002`,
/// a path through a symbolic link,
/// or one with a trailing slash.
/// Each is the tree the pass judged,
/// and each was answered "it is not one of the trees of this base" (Low 5 of the alpha.21 read).
/// A tree a real pass removed is gone,
/// so `canonicalize` fails for both spellings,
/// and a comparison that then only took `..` out of the text answered "not a tree of this base" for a base reached through a link
/// (Low 7 of the alpha.22 read).
/// Every component is therefore resolved against what is there:
/// the longest existing prefix is canonicalized and the rest is kept as it is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sameTree = (left: string, right: string): boolean => left === right || resolved(left) === resolved(right);
/// ```
pub(crate) fn same_tree(
    left: &Path,
    right: &Path,
) -> bool {
    if left == right {
        return true;
    }
    return resolved(left) == resolved(right);
}

/// What:
/// `fn resolved(path: &Path) -> Option<PathBuf>` is a path with every component that exists resolved to its real name,
/// and every component that does not exist kept as it is written.
/// Why:
/// A removed tree cannot be resolved whole,
/// and the directory that holds it can:
/// resolving each component against the one before it turns a base reached through a link into the base itself,
/// which is what makes a `..` spelling of a removed tree name the tree the pass judged.
/// A `..` pops the part already resolved,
/// so `link/..` is the parent of the link's target and not of the link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolved = (path: string): string | undefined => { let at = '/' as string; for (const part of resolve(path).split('/')) { if (part === '' || part === '.') continue; if (part === '..') { at = dirname(at); continue; } const next = join(at, part); at = realpathSync(next, { throwIfNoEntry: false }) ?? next; } return at; };
/// ```
fn resolved(path: &Path) -> Option<PathBuf> {
    let absolute: PathBuf = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(path)
    };
    let mut at: PathBuf = PathBuf::from("/");
    for component in absolute.components() {
        match component {
            std::path::Component::RootDir => at = PathBuf::from("/"),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                at.pop();
            }
            std::path::Component::Normal(part) => {
                let next: PathBuf = at.join(part);
                at = std::fs::canonicalize(&next).unwrap_or(next);
            }
            std::path::Component::Prefix(_) => return None,
        }
    }
    return Some(at);
}
