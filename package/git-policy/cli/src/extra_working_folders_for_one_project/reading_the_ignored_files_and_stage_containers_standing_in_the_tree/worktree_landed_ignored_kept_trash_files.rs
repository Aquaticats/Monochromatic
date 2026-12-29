//! What:
//!  The files a worktree add moved into its trash because somebody wrote them during the fill,
//!  read from the trash's own manifest.
//! Why:
//!   The trash parent is ignored,
//!  so Git's list of ignored entries names the whole `.claude/` directory
//!  and the landed sweep would call the worktree clean and delete the only copy of those files.
//!  Each trash's own manifest says which of its entries are old trash the add took from its source
//!  (`inherited`),
//!  which trailing entries a writer made (`written`),
//!  and a manifest from before the writer count existed keeps every entry past its inherited prefix.
//!  Reading only the manifest costs one small file per trash,
//!  and one failed lookup when the worktree has no trash parent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const names = writtenTrashFiles(worktree); // ['.claude/cli-git-trash/<hex>/d2']
//! const why = whyWrittenTrashFilesKeep(worktree); // string | undefined
//! ```

/// Import where the trashes of a worktree live.
/// What:
///  `TRASH_PARENT` is the worktree-relative path `.claude/cli-git-trash`.
/// Why:
///  The scan looks at exactly the folder the add writes its trashes under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRASH_PARENT = '.claude/cli-git-trash';
/// ```
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
/// Import the manifest type and the names it records.
/// What:
///  `TrashManifest` is the decoded `.manifest` of one trash,
///  `entry_name` names its `index`th entry (`d0`,
/// `d1`, ...),
///  and `is_trash_name` accepts forty lowercase hexadecimal digits.
/// Why:
///  The scan reads each manifest's entries and names the ones that are a writer's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type TrashManifest, entryName, isTrashName } from './worktree_trash_manifest';
/// ```
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::{
    TrashManifest,
    entry_name,
    is_trash_name,
};
/// Import the reader of a trash's own manifest.
/// What:
///  `worktree_trash_own_manifest::read` opens one trash without following a link
///  and decodes `.manifest` only when its trash identity is that directory's own.
/// Why:
///  A directory that cannot prove it is the wrapper's trash is the person's own and is never counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { read as readTrashManifest } from './worktree_trash_own_manifest';
/// ```
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_own_manifest;
/// Import the two path types the scan walks with.
/// What:
///  `Path` is a borrowed path and `PathBuf` its owned sibling.
/// Why:
///  The worktree is lent to the scan,
/// while each listed trash entry needs a path of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // strings in TS; Rust separates a borrowed &Path from an owned PathBuf
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// How many written entry names a typed refusal shows before it counts the rest.
const SHOWN_WRITTEN_NAMES: usize = 3;

/// What:
///  The indices of the manifest's entries that may be a writer's file.
/// Why:
///   A manifest that records `written` names its last `written` entries,
///  while one from before that count cannot tell a writer's entry from the add's own,
///  so every entry past `inherited` is kept and the worktree errs toward keeping the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const start = manifest.written === undefined ? manifest.inherited : manifest.entries.length - manifest.written;
/// return Array.from({ length: manifest.entries.length - start }, (_, i) => start + i);
/// ```
fn written_entry_indices(manifest: &TrashManifest) -> Vec<usize> {
    let count: usize = manifest.entries.len();
    // What: `min` clamps the recorded inherited count to the entries the manifest actually lists.
    // Why:  a damaged manifest must not read past its entries.
    let inherited: usize = manifest.inherited.min(count);
    let start: usize = match manifest.written {
        Some(written) => {
            // What: the trailing entries the count names, clamped to the entries past `inherited`.
            // Why:  a manifest cannot make a writer entry out of one the source carried as inherited trash.
            let kept: usize = written.min(count.saturating_sub(inherited));
            count.saturating_sub(kept)
        }
        None => inherited,
    };
    return (start..count).collect();
}

/// What:
///  The entries under `worktree`'s trash parent that stand there now,
///  are not counted as inherited,
///  and are a writer's file or an entry of a manifest from before the writer count.
/// Why:
///   A removed entry is no work left in the worktree,
///  so an entry the person already took away is not named and does not keep it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writtenTrashFiles = async (worktree: string): Promise<string[]> => {
///   const names = [];
///   for (const name of await readdir(join(worktree, TRASH_PARENT)).catch(() => [])) {
///     if (!isTrashName(name)) continue;
///     const manifest = readTrashManifest(worktree, name);
///     if (!manifest) continue;
///     for (const index of writtenEntryIndices(manifest)) {
///       if (exists(join(worktree, TRASH_PARENT, name, entryName(index)))) names.push(`${TRASH_PARENT}/${name}/${entryName(index)}`);
///     }
///   }
///   return names;
/// };
/// ```
pub(crate) fn written_trash_files(worktree: &Path) -> Result<Vec<String>, String> {
    let parent: PathBuf = worktree.join(TRASH_PARENT);
    // What: the trash parent's listing, or an empty answer when the worktree has none.
    // Why:  an ordinary worktree has no trash, and one failed lookup is its whole cost.
    let listing: std::fs::ReadDir = match std::fs::read_dir(parent.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "the trash place {} cannot be listed ({error})",
                parent.display()
            ));
        }
    };
    let mut names: Vec<String> = Vec::new();
    for listed in listing {
        // What: each directory entry, with a listing error kept as the reason to keep the worktree.
        // Why:  an unreadable directory is no proof that nothing inside is the person's.
        let entry: std::fs::DirEntry = match listed {
            Ok(found) => found,
            Err(error) => {
                return Err(format!(
                    "the trash place {} cannot be listed ({error})",
                    parent.display()
                ));
            }
        };
        // What: the entry's name as text, skipping names that cannot be a trash name.
        // Why:  only forty lowercase hexadecimal digits name a trash the wrapper made.
        let name: String = match entry.file_name().into_string() {
            Ok(found) => found,
            Err(_not_text) => continue,
        };
        if !is_trash_name(name.as_str()) {
            continue;
        }
        // What: the trash's own manifest, or nothing when nothing proves the wrapper made the directory.
        // Why:  a manifestless directory is the person's own and is not read for entries.
        let Some(manifest): Option<TrashManifest> =
            worktree_trash_own_manifest::read(worktree, name.as_str())
        else {
            continue;
        };
        for index in written_entry_indices(&manifest) {
            let name_in_trash: String = entry_name(index);
            let entry_path: PathBuf = entry.path().join(name_in_trash.as_str());
            // What: whether the entry still stands, with an unreadable entry kept as the reason to keep the worktree.
            // Why:  an entry the person took away is no work left to lose.
            match std::fs::symlink_metadata(entry_path.as_path()) {
                Ok(_stands) => {
                    names.push(format!("{TRASH_PARENT}/{name}/{name_in_trash}"));
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!(
                        "the trash entry {} cannot be examined ({error})",
                        entry_path.display()
                    ));
                }
            }
        }
    }
    return Ok(names);
}

/// What:
///  Why the files a worktree add set aside in its trash keep the worktree,
///  or nothing when none stands.
/// Why:
///  A typed removal and the sweep both refuse on the same sentence,
///  naming the entry so a person learns where the only copy stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const why = whyWrittenTrashFilesKeep(worktree); // 'it holds files a worktree add set aside ...'
/// ```
pub(crate) fn why_written_trash_files_keep(worktree: &Path) -> Option<String> {
    let names: Vec<String> = match written_trash_files(worktree) {
        Ok(found) => found,
        Err(reason) => {
            return Some(format!(
                "nothing proves the files a worktree add set aside in its trash are not yours, so nothing is removed: {reason}"
            ));
        }
    };
    if names.is_empty() {
        return None;
    }
    let mut parts: Vec<String> = names.iter().take(SHOWN_WRITTEN_NAMES).cloned().collect();
    let rest: usize = names.len() - parts.len();
    if rest == 1 {
        parts.push(String::from("1 more"));
    } else if rest > 1 {
        parts.push(format!("{rest} more"));
    }
    return Some(format!(
        "it holds files a worktree add set aside because somebody wrote them while the worktree was being made ({}), and nothing proves they are not yours",
        parts.join(", ")
    ));
}
