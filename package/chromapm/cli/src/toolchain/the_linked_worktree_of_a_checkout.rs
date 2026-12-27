//! What:
//! Finds the main checkout of a linked Git worktree from the worktree's `.git` file,
//! using the back pointer that proves the file belongs to this worktree.
//! Why:
//! A worktree's `.git` is a small text file,
//! and a downloaded folder can write the same line to borrow an allowed checkout's folders.
//! Reading the file and its back pointer starts no program,
//! and the back pointer must name this worktree's own `.git` before the worktree is trusted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-linked-worktree-of-a-checkout.ts
//! export function linkedWorktreeOf(checkout: string): { mainCheckout: string } | undefined
//! ```

/// Imports the file-system module the `.git` file and the back pointer are read through.
use std::fs;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Where a linked worktree's main checkout stands.
/// Why:
/// Rules 3 and 4 of the folder-list rules need the main checkout's physical path
/// to read its folders list and its allowed copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinkedWorktree = { mainCheckout: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LinkedWorktree {
    /// The main checkout the worktree's gitdir names.
    pub main_checkout: PathBuf,
}

/// What:
/// Removes one trailing line break,
/// a CRLF pair or a lone LF or CR,
/// from a text git wrote.
/// Why:
/// Git ends the `.git` file and the back pointer with a line break,
/// and the value compared or used as a path is the text before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutOneLineEnd(text: string): string {
///   let value = text;
///   if (value.endsWith('\n')) value = value.slice(0, -1);
///   if (value.endsWith('\r')) value = value.slice(0, -1);
///   return value;
/// }
/// ```
fn without_one_line_end(text: &str) -> &str {
    // What: the text cut at most once at its last LF and then at most once at its last CR.
    // Why: a CRLF pair and a lone LF both name the same value, and a CR inside the path stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let value = text;
    // if (value.endsWith('\n')) value = value.slice(0, -1);
    // if (value.endsWith('\r')) value = value.slice(0, -1);
    // ```
    let mut value: &str = text;
    if let Some(stripped) = value.strip_suffix('\n') {
        value = stripped;
    }
    if let Some(stripped) = value.strip_suffix('\r') {
        value = stripped;
    }
    return value;
}

/// What:
/// Answers whether a path's segments climb with `..` or hold an empty segment.
/// Why:
/// A `.git` file must not reach a worktree registry through a path that resolves to another place
/// than the one its text spells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPlainAbsolutePath(path: string): boolean {
///   if (!path.startsWith('/')) return false;
///   const parts = path.split('/').slice(1);
///   return parts.every((part) => part !== '' && part !== '.' && part !== '..');
/// }
/// ```
fn is_plain_absolute_path(path: &str) -> bool {
    if !path.starts_with('/') {
        return false;
    }
    for part in path.split('/').skip(1) {
        if part.is_empty() || part == "." || part == ".." {
            return false;
        }
    }
    return true;
}

/// What:
/// Reads the linked worktree's main checkout from `checkout`'s `.git` file,
/// or answers nothing when the folder is not a linked worktree.
/// Why:
/// A submodule's `.git` points at `.git/modules/`,
/// and a downloaded folder may claim another worktree's gitdir;
/// only a gitdir under `.git/worktrees/` whose own back pointer names this worktree's `.git` proves it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function linkedWorktreeOf(checkout: string): LinkedWorktree | undefined {
///   const gitFile = join(checkout, '.git');
///   if (!statSync(gitFile).isFile()) return undefined;
///   const line = withoutOneLineEnd(readFileSync(gitFile, 'utf8')).replace(/^gitdir: /, '');
///   if (!isPlainAbsolutePath(line)) return undefined;
///   const marker = '/.git/worktrees/';
///   const at = line.lastIndexOf(marker);
///   if (at <= 0) return undefined;
///   const main = line.slice(0, at);
///   const name = line.slice(at + marker.length);
///   if (name === '' || name.includes('/') || name === '.' || name === '..') return undefined;
///   const back = PathBuf.from(withoutOneLineEnd(readFileSync(join(line, 'gitdir'), 'utf8')));
///   const physical = realpathSync(checkout);
///   if (back !== join(physical, '.git') && back !== join(checkout, '.git')) return undefined;
///   return { mainCheckout: main };
/// }
/// ```
pub fn linked_worktree_of(checkout: &Path) -> Option<LinkedWorktree> {
    // What: the checkout's `.git` entry, which must be a regular file for a linked worktree.
    // Why: a normal checkout's `.git` is a folder, and a folder has no gitdir line to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitFile = join(checkout, '.git');
    // if (!statSync(gitFile).isFile()) return undefined;
    // ```
    let git_file: PathBuf = checkout.join(".git");
    // What: `.ok()?` turns the metadata result into an `Option` and `?` returns `None` from the function on a missing entry.
    // Why: a folder without a readable `.git` is not a linked worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // `?.` on a nullable filesystem call and an early `return undefined`.
    // ```
    if !fs::metadata(&git_file).ok()?.is_file() {
        return None;
    }
    // What: the `.git` file's text, or nothing when it is not UTF-8 or holds a NUL byte.
    // Why: a path with a NUL cannot be a folder name, and text this file is not cannot prove a gitdir.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(gitFile, 'utf8');
    // if (text.includes('\0')) return undefined;
    // ```
    // What: a second `?` from the file read and a third from UTF-8 decoding both return `None` on failure.
    // Why: a `.git` file that cannot be read as text cannot name a gitdir.
    let text: String = String::from_utf8(fs::read(&git_file).ok()?).ok()?;
    if text.contains('\0') {
        return None;
    }
    // What: the gitdir value after the `gitdir: ` prefix and one trailing line end.
    // Why: git writes one line, and a relative path or another prefix is not a linked worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = withoutOneLineEnd(text);
    // if (!line.startsWith('gitdir: ')) return undefined;
    // const gitdir = line.slice('gitdir: '.length);
    // ```
    let line: &str = without_one_line_end(&text);
    // What: `strip_prefix` answers an `Option`, and `?` returns `None` when the prefix is absent.
    // Why: any other first line is not the file git writes for a linked worktree.
    let gitdir_text: &str = line.strip_prefix("gitdir: ")?;
    if !is_plain_absolute_path(gitdir_text) {
        return None;
    }
    // What: the main checkout before `.git/worktrees/` and the worktree's registration name after it.
    // Why: a submodule's `.git/modules/` path and a folder pointing elsewhere must not pass this step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = '/.git/worktrees/';
    // const at = gitdir.indexOf(marker);
    // if (at <= 0) return undefined;
    // const main = gitdir.slice(0, at);
    // const name = gitdir.slice(at + marker.length);
    // if (name === '' || name.includes('/') || name === '.' || name === '..') return undefined;
    // ```
    let marker: &str = "/.git/worktrees/";
    // What: `rfind` answers an `Option<usize>`, and `?` returns `None` when the marker is absent.
    // Why: a gitdir whose path has no `.git/worktrees/` part is a submodule or something else.
    let at: usize = gitdir_text.rfind(marker)?;
    if at == 0 {
        return None;
    }
    let main_text: &str = &gitdir_text[..at];
    let name: &str = &gitdir_text[at + marker.len()..];
    if name.is_empty() || name.contains('/') || name == "." || name == ".." {
        return None;
    }
    // What: the back pointer file under the gitdir that names this worktree's `.git`.
    // Why: an allowed checkout's real worktree registry names that worktree,
    // and a downloaded folder writing its `.git` line cannot change the back pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backText = readFileSync(join(gitdir, 'gitdir'), 'utf8');
    // if (backText.includes('\0')) return undefined;
    // const back = PathBuf.from(withoutOneLineEnd(backText));
    // ```
    let gitdir: PathBuf = PathBuf::from(gitdir_text);
    let back_file: PathBuf = gitdir.join("gitdir");
    // What: `?` returns `None` when the back pointer file cannot be read or is not a file.
    // Why: the back pointer is the proof the worktree's `.git` file is not a false claim.
    if !fs::metadata(&back_file).ok()?.is_file() {
        return None;
    }
    // What: `?` returns `None` when the back pointer cannot be read as UTF-8 text.
    // Why: a back pointer that is not text cannot name this worktree's `.git`.
    let back_text: String = String::from_utf8(fs::read(&back_file).ok()?).ok()?;
    if back_text.contains('\0') {
        return None;
    }
    let back: PathBuf = PathBuf::from(without_one_line_end(&back_text));
    // What: the paths that prove the back pointer names this checkout's own `.git`.
    // Why: both the physical path and the folder's spelling are accepted,
    // while any other folder is refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const physicalGit = join(realpathSync(checkout), '.git');
    // const spelledGit = join(resolve(checkout), '.git');
    // if (back !== physicalGit && back !== spelledGit) return undefined;
    // ```
    // What: `?` returns `None` when the checkout's physical path cannot be resolved.
    // Why: without it the back pointer cannot be compared to the real `.git` path.
    let physical_checkout: PathBuf = fs::canonicalize(checkout).ok()?;
    let physical_git: PathBuf = physical_checkout.join(".git");
    let spelled_git: PathBuf = checkout.join(".git");
    if back != physical_git && back != spelled_git {
        return None;
    }
    // What: the main checkout's path, which rules 3 and 4 read allowed lists from.
    // Why: git wrote the main checkout before `.git/worktrees/` in the `.git` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { mainCheckout: main };
    // ```
    return Some(LinkedWorktree {
        main_checkout: PathBuf::from(main_text),
    });
}
