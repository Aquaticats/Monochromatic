//! What:
//!  The staging folders a removal leaves under the account's cache,
//!  each with its owner,
//!  its mode,
//!  whether its name is one a removal derives and whether it is empty.
//! Why:
//!  A removal moves a clone to a staging folder under `~/.cache` and unmounts it from there,
//!  so a folder another account could write,
//!  one holding content,
//!  or one whose name no removal derives is a state a person must see
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "The staging target and who creates it";
//!  plan step 18,
//!  "the staging folder and its live bind's propagation").
//!  The account is trusted with its own cache by the accepted threat model,
//!  so these are reports rather than refusals,
//!  and the folder's own descriptor is not held across the listing:
//!  a folder an account makes while the listing runs costs the report one entry and never a mount.
//!  A cache that could not be listed leaves the check unable to say a staging folder is absent,
//!  so the cache's own look carries that answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const staging = theStagingFacts({ places, account, rows }); // { cache, account, folders: [{ name, state, derived, empty }] }
//! ```

/// The mount table read for this report and the paths covered in it.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use std::collections::{
    HashMap,
    HashSet,
};
/// The look at one path.
use super::one_look_at_a_path::{
    the_path_facts,
    the_path_state,
};
/// The places the account's cache is named by.
use super::the_route_places::TheRoutePlaces;
/// One path and what the look at it answered.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::{
    PathFacts,
    PathState,
};
/// One cache and the staging-shaped names under it.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_folder_checks::{
    StagedFolder,
    StagingFolderFacts,
    is_derived_folder_name,
};
/// The prefix every staging folder's name begins with.
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::{
    STAGING_FOLDER_PREFIX,
    TEMPORARY_SUFFIX,
    guid_of_record_name,
};

/// The folder a cache is reported under when the environment names no home,
/// which is the one name the design would have used.
const THE_CACHE_WITHOUT_A_HOME: &str = ".cache";

/// What:
///  The account's cache folder and every staging-shaped name under it.
/// Why:
///  One value carries the account,
///  the cache and the folders,
///  so a report cannot compare one account's folder with another's record,
///  and a machine whose environment names no home is told so rather than read
///  as if its cache were the file system's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theStagingFacts({ places, account, rows });
/// ```
pub(crate) fn the_staging_facts(
    places: &TheRoutePlaces,
    account: u32,
    rows: &[MountFacts],
) -> StagingFolderFacts {
    let cache: std::path::PathBuf = match places.the_cache_or_why() {
        Ok(held) => held,
        Err(why) => {
            // What:     `Unreadable` is the state a check reports as unknown with its reason, which is what a cache
            //           nobody named is.
            // Why:      A pass would say no staging folder stands under `.cache`, which nobody looked at.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { cache: { path: '.cache', state: { kind: 'unreadable', why } }, account, folders: [] };
            // ```
            return StagingFolderFacts {
                cache: PathFacts {
                    path: std::path::PathBuf::from(THE_CACHE_WITHOUT_A_HOME),
                    state: PathState::Unreadable {
                        why,
                    },
                },
                account,
                folders: Vec::new(),
            };
        }
    };
    let looked: PathFacts = the_path_facts(cache.as_path());
    let PathState::Directory {
        ..
    } = looked.state
    else {
        return StagingFolderFacts {
            cache: looked,
            account,
            folders: Vec::new(),
        };
    };
    let covered = covered_folders(cache.as_path(), rows);
    let folders: Vec<StagedFolder> = match the_staging_names(cache.as_path()) {
        Ok(names) => {
            let mut folders: Vec<StagedFolder> = Vec::new();
            for name in names {
                let path = cache.join(name.as_str());
                let hidden = if rows.is_empty() {
                    Some("no mount rows show whether a clone covers it")
                } else if covered.contains(path.as_path()) {
                    Some(
                        "the mount table does not establish that this path shows the staging folder itself",
                    )
                } else {
                    None
                };
                folders.push(the_staged_folder(path.as_path(), name, hidden));
            }
            folders
        }
        Err(why) => {
            return StagingFolderFacts {
                cache: PathFacts {
                    path: cache,
                    state: PathState::Unreadable {
                        why,
                    },
                },
                account,
                folders: Vec::new(),
            };
        }
    };
    return StagingFolderFacts {
        cache: looked,
        account,
        folders,
    };
}

/// What:
///  Every name under the cache that begins with the staging prefix.
/// Why:
///  A folder whose name carries no prefix is the account's own and none of the route's business,
///  and the prefix is the one word every writer of a staging folder uses.
///  A cache that is not there holds none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = theStagingNames('/home/someone/.cache'); // ['monochromatic-git-policy-cli-staging-1234']
/// ```
fn the_staging_names(cache: &std::path::Path) -> Result<Vec<String>, String> {
    let entries: std::fs::ReadDir = match std::fs::read_dir(cache) {
        Ok(listed) => listed,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "the cache folder in {} could not be listed ({error}), so no staging folder is proved absent",
                cache.display()
            ));
        }
    };
    let mut names: Vec<String> = Vec::new();
    for listed in entries {
        let one_entry: std::fs::DirEntry = match listed {
            Ok(entry) => entry,
            Err(error) => {
                return Err(format!(
                    "the cache folder in {} could not be listed ({error}), so no staging folder is proved absent",
                    cache.display()
                ));
            }
        };
        let name: String = one_entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with(STAGING_FOLDER_PREFIX) {
            continue;
        }
        // The handler's regular record and its temporary file share the folder's prefix.
        // A link, malformed name or directory still belongs in the report.
        let record = guid_of_record_name(&name).is_ok()
            || name
                .strip_suffix(TEMPORARY_SUFFIX)
                .is_some_and(is_derived_folder_name);
        if record {
            let kind = match one_entry.file_type() {
                Ok(kind) => kind,
                Err(error) => {
                    return Err(format!(
                        "the type of {} could not be read ({error}), so the staging folder list is uncertain",
                        one_entry.path().display()
                    ));
                }
            };
            if kind.is_file() {
                continue;
            }
        }
        names.push(name);
    }
    return Ok(names);
}

/// A self-bind exposes the same relative path on its parent's filesystem.
/// The last path component alone also matches a different folder bearing the same name.
/// Mount tables do not identify the folder by its inode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const same = relative(parent.root, row.root) === relative(parent.mountPoint, row.mountPoint);
/// ```
fn shows_the_same_folder(
    row: &MountFacts,
    parent: &MountFacts,
) -> bool {
    if row.source != parent.source || row.filesystem_type != parent.filesystem_type {
        return false;
    }
    let Ok(relative) = row.mount_point.strip_prefix(&parent.mount_point) else {
        return false;
    };
    return !relative.as_os_str().is_empty()
        && row.root.strip_prefix(&parent.root).ok() == Some(relative);
}

/// A clone mounted over a private bind hides the empty staging folder.
/// A mount of a filesystem root can also stand alone there.
/// Keep every covered path whichever row the kernel prints first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hidden = coveredFolders({ cache, rows }); // skip the clone when checking the folder
/// ```
fn covered_folders<'rows>(
    cache: &std::path::Path,
    rows: &'rows [MountFacts],
) -> HashSet<&'rows std::path::Path> {
    let mut by_id: HashMap<u64, &MountFacts> = HashMap::new();
    for row in rows {
        by_id.insert(row.mount_id, row);
    }
    let mut covered: HashSet<&std::path::Path> = HashSet::new();
    for row in rows {
        let path = row.mount_point.as_path();
        if path.parent() != Some(cache) {
            continue;
        }
        let same_folder: bool = match by_id.get(&row.parent_id) {
            Some(parent) => shows_the_same_folder(row, parent),
            None => false,
        };
        if !same_folder {
            covered.insert(path);
        }
    }
    return covered;
}

/// What:
///  One staging-shaped name with the four facts the check judges.
/// Why:
///  The name's derivation,
///  its look,
///  and whether it holds an entry are three separate readings,
///  and a folder that is gone between the listing and the look keeps a name
///  and answers absent rather than ending the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = theStagedFolder({ path, name, hidden }); // skip a covered folder
/// ```
fn the_staged_folder(
    path: &std::path::Path,
    name: String,
    hidden: Option<&str>,
) -> StagedFolder {
    let state = match hidden {
        Some(why) => PathState::Unreadable {
            why: String::from(why),
        },
        None => the_path_state(path),
    };
    let empty = matches!(state, PathState::Directory { .. }) && holds_no_entry(path);
    return StagedFolder {
        derived: is_derived_folder_name(name.as_str()),
        state,
        empty,
        name,
    };
}

/// What:
///  Whether a staging folder holds no entry,
///  as the folder's own listing answers.
/// Why:
///  The design calls a folder holding content the account's substitution,
///  which only a report can surface,
///  and a folder a look could not list is not an empty one,
///  so the answer is false where the listing refused and the folder's own look says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const empty = holdsNoEntry('/home/someone/.cache/monochromatic-git-policy-cli-staging-1234');
/// ```
fn holds_no_entry(path: &std::path::Path) -> bool {
    let listed: std::fs::ReadDir = match std::fs::read_dir(path) {
        Ok(entries) => entries,
        Err(_error) => return false,
    };
    return listed.into_iter().next().is_none();
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_staging_folders_read_tests.rs"]
mod tests;
