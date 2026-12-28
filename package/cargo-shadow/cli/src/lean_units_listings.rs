//! What:
//! The remembered walks of build trees and checkout target directories:
//! the directories each walk visited with the key each had before it was read,
//! the profile directories the walk found,
//! and for a checkout target its own key and the time its answer is trusted until.
//! Why:
//! The units pass walks the same trees on every pass,
//! and an unchanged tree is known unchanged from one stat per visited directory.
//! A checkout target holds build output beside its profile directories,
//! so its own key alone answers that its remembered profile list still holds,
//! and the answer is made again after six hours at the latest.
//! The keys are taken before a directory is read,
//! so a change during the walk leaves an older key than the answer and makes the next pass walk again.

/// Files,
/// metadata and paths.
use std::{
    collections::{
        HashMap,
        HashSet,
    },
    fs,
    os::unix::fs::MetadataExt,
    path::{
        Path,
        PathBuf,
    },
};

/// The file times,
/// real or stated by a control.
use crate::lean_identity::stated_or_real_times;
/// The staged write the other state records use.
use crate::lean_progress::save_staged;
/// The bounded read the other state records use.
use crate::lean_text::read_unlinked_small_text;
/// The path field escaping of the units memory record.
use crate::lean_units_memory::{
    escape,
    unescape,
};

/// The name of the record under the state directory.
pub const LISTINGS_FILE_NAME: &str = "lean-units-listings";

/// The first line of the record.
pub const LISTINGS_HEADER: &str = "cargo-shadow lean units listings 2";

/// The first line of the version this change follows,
/// which is still read because its lines all still mean what they say.
const LISTINGS_HEADER_ONE: &str = "cargo-shadow lean units listings 1";

/// How long a checkout target's remembered profile list stays trusted:
/// six hours.
/// Why:
/// A profile directory added below an existing subfolder does not move the target's own key,
/// so the walk is made again at least this often and finds it.
pub const TARGET_RETRY_SECONDS: i64 = 6 * 3_600;

/// The most bytes of the record that are read.
const LISTINGS_READ_LIMIT: usize = 32 * 1024 * 1024;

/// What:
/// `pub struct Listing` is the directories one walk of a tree or target visited,
/// with the metadata key each had before it was read,
/// and the profile directories it found.
/// Why:
/// A later pass stats those directories only;
/// when every key matches,
/// the profile list is the same and no directory is read.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Listing {
    /// The visited directories with the metadata key each had before it was read.
    pub dirs: Vec<(PathBuf, String)>,
    /// The profile directories found below the root.
    pub profiles: Vec<PathBuf>,
}

/// What:
/// `pub struct TargetListing` is what one walk of a checkout target found:
/// the second its answer was made,
/// the target's own metadata key taken before the walk,
/// and the profile directories found.
/// Why:
/// The target folder holds build output that changes all day beside its profile directories,
/// so only the target's own key and the age of the answer decide whether it is walked again.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TargetListing {
    /// The wall-clock second the walk ran.
    pub searched_at: i64,
    /// The metadata key of the target folder taken before the walk read it.
    pub key: String,
    /// The profile directories found below the target.
    pub profiles: Vec<PathBuf>,
}

/// What:
/// `pub struct ListingsMemory` is the record of every remembered tree and target walk.
/// Why:
/// It is kept in a file of its own so a quiet pass reads the main units memory once and writes neither.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ListingsMemory {
    /// What was remembered of each walked tree directory.
    pub listings: HashMap<PathBuf, Listing>,
    /// What was remembered of each walked checkout target.
    pub targets: HashMap<PathBuf, TargetListing>,
}

/// What:
/// `pub fn dir_key(path: &Path) -> String` is the metadata key of one visited directory.
/// Why:
/// A directory's inode and status-change time move when its entries change,
/// so an equal key says the walk below it is unchanged.
pub fn dir_key(path: &Path) -> String {
    return match fs::symlink_metadata(path) {
        Ok(metadata) => format!(
            "{}:{}:{}:{}:{}:{}",
            metadata.dev(),
            metadata.ino(),
            metadata.mtime(),
            metadata.mtime_nsec(),
            metadata.ctime(),
            metadata.ctime_nsec(),
        ),
        Err(_) => String::from("-"),
    };
}

/// How long an unreadable fingerprint directory must already have been quiet when it is read before its refusal is remembered:
/// one minute.
/// Why:
/// A build creates the JSON file first and writes its content afterwards,
/// so a directory changed within this window may still be in the middle of that write,
/// and its refusal is read again in the next pass.
pub const UNREADABLE_QUIET_SECONDS: i64 = 60;

/// What:
/// `pub fn unreadable_is_quiet(directory: &Path, now: i64) -> bool` says whether an unreadable fingerprint directory was already quiet for a while at the read.
/// Why:
/// Only a quiet directory's refusal can be trusted not to be a fingerprint still being written.
pub fn unreadable_is_quiet(
    directory: &Path,
    now: i64,
) -> bool {
    let Some(times) = stated_or_real_times(directory) else {
        return false;
    };
    return now.saturating_sub(times.modified.max(times.changed)) >= UNREADABLE_QUIET_SECONDS;
}

/// What:
/// `pub fn unreadable_key(directory: &Path) -> String` is the metadata key of one unreadable fingerprint directory.
/// Why:
/// A build that fills in a missing fingerprint file moves this directory's status-change time,
/// and a pass can then retry it.
pub fn unreadable_key(directory: &Path) -> String {
    return match fs::symlink_metadata(directory) {
        Ok(metadata) => format!(
            "{}:{}:{}:{}:{}:{}",
            metadata.dev(),
            metadata.ino(),
            metadata.mtime(),
            metadata.mtime_nsec(),
            metadata.ctime(),
            metadata.ctime_nsec(),
        ),
        Err(_) => String::from("-"),
    };
}

/// What:
/// `pub fn listing_still_holds(memory: &ListingsMemory, root: &Path) -> Option<Vec<PathBuf>>` answers the remembered profile list when every visited directory kept its key.
/// Why:
/// An unchanged target then needs only one stat per visited directory and no directory read.
pub fn listing_still_holds(
    memory: &ListingsMemory,
    root: &Path,
) -> Option<Vec<PathBuf>> {
    let listing: &Listing = memory.listings.get(root)?;
    for (directory, key) in &listing.dirs {
        if &dir_key(directory) != key {
            return None;
        }
    }
    return Some(listing.profiles.clone());
}

/// What:
/// `pub fn target_listing_still_holds(memory, root, now) -> Option<Vec<PathBuf>>` answers a checkout target's remembered profile list
/// when its own key still holds and the answer is younger than six hours.
/// Why:
/// An unchanged target then costs one stat of the target itself and nothing below it;
/// a changed key or an answer that reached its age walks the target again.
pub fn target_listing_still_holds(
    memory: &ListingsMemory,
    root: &Path,
    now: i64,
) -> Option<Vec<PathBuf>> {
    let remembered: &TargetListing = memory.targets.get(root)?;
    if now < remembered.searched_at {
        return None;
    }
    if now.saturating_sub(remembered.searched_at) >= TARGET_RETRY_SECONDS {
        return None;
    }
    if dir_key(root) != remembered.key {
        return None;
    }
    return Some(remembered.profiles.clone());
}

/// What:
/// `pub fn remember_target_listing(memory, root, profiles, key, searched_at)` stores a checkout target walk's answer
/// with the target's own key taken before the walk and the second the walk ran.
/// Why:
/// The next pass trusts the profile list while the target keeps its key and six hours have not passed.
pub fn remember_target_listing(
    memory: &mut ListingsMemory,
    root: &Path,
    profiles: Vec<PathBuf>,
    key: String,
    searched_at: i64,
) {
    memory.targets.insert(
        root.to_path_buf(),
        TargetListing {
            searched_at,
            key,
            profiles,
        },
    );
}

/// What:
/// `pub fn remember_listing(memory, root, profiles, visited)` stores a walk's answer with the keys its directories had before they were read.
/// Why:
/// The next pass can trust the profile list while all those keys still hold,
/// and a change during the walk is seen because its key is newer than the stored one.
pub fn remember_listing(
    memory: &mut ListingsMemory,
    root: &Path,
    profiles: Vec<PathBuf>,
    visited: Vec<(PathBuf, String)>,
) {
    let mut dirs: Vec<(PathBuf, String)> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for (directory, key) in visited {
        if seen.insert(directory.clone()) {
            dirs.push((directory, key));
        }
    }
    memory.listings.insert(
        root.to_path_buf(),
        Listing {
            dirs,
            profiles,
        },
    );
}

/// What:
/// `pub fn prune_listings(memory, roots)` drops every remembered walk whose root a complete listing no longer names and returns whether it changed.
/// Why:
/// Build trees come and go all day,
/// and a record that kept every root ever seen would grow without end.
pub fn prune_listings(
    memory: &mut ListingsMemory,
    roots: &HashSet<PathBuf>,
) -> bool {
    let before: usize = memory.listings.len() + memory.targets.len();
    memory
        .listings
        .retain(|root, _| return roots.contains(root));
    memory.targets.retain(|root, _| return roots.contains(root));
    return memory.listings.len() + memory.targets.len() != before;
}

/// What:
/// `pub fn listings_text(memory: &ListingsMemory) -> String` renders the record.
/// Why:
/// Saving and the size control share one renderer.
pub fn listings_text(memory: &ListingsMemory) -> String {
    let mut lines: Vec<String> = vec![String::from(LISTINGS_HEADER)];
    let mut listings: Vec<(&PathBuf, &Listing)> = memory.listings.iter().collect();
    listings.sort_by(|left, right| return left.0.cmp(right.0));
    for (root, listing) in listings {
        let mut fields: Vec<String> = vec![
            String::from("listing"),
            listing.profiles.len().to_string(),
            listing.dirs.len().to_string(),
            escape(&root.to_string_lossy()),
        ];
        for profile in &listing.profiles {
            fields.push(escape(&profile.to_string_lossy()));
        }
        for (visited_directory, key) in &listing.dirs {
            fields.push(escape(&visited_directory.to_string_lossy()));
            fields.push(key.clone());
        }
        lines.push(fields.join(" "));
    }
    let mut targets: Vec<(&PathBuf, &TargetListing)> = memory.targets.iter().collect();
    targets.sort_by(|left, right| return left.0.cmp(right.0));
    for (root, target) in targets {
        let mut fields: Vec<String> = vec![
            String::from("target"),
            target.searched_at.to_string(),
            target.profiles.len().to_string(),
            escape(&root.to_string_lossy()),
            target.key.clone(),
        ];
        for profile in &target.profiles {
            fields.push(escape(&profile.to_string_lossy()));
        }
        lines.push(fields.join(" "));
    }
    return lines.join("\n") + "\n";
}

/// What:
/// `pub fn read_listings(directory: &Path) -> (ListingsMemory, Vec<String>)` reads the listings record and one note when it could not be used.
/// Why:
/// A missing or damaged record only means every tree is walked again.
pub fn read_listings(directory: &Path) -> (ListingsMemory, Vec<String>) {
    let path: PathBuf = directory.join(LISTINGS_FILE_NAME);
    let text: String = match read_unlinked_small_text(&path, LISTINGS_READ_LIMIT) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (ListingsMemory::default(), Vec::new());
        }
        Err(error) => {
            return (
                ListingsMemory::default(),
                vec![format!(
                    "units listings: {} could not be read: {error}; every tree is walked again",
                    path.display()
                )],
            );
        }
    };
    let mut lines = text.lines();
    let header: Option<&str> = lines.next();
    if header != Some(LISTINGS_HEADER) && header != Some(LISTINGS_HEADER_ONE) {
        return (
            ListingsMemory::default(),
            vec![format!(
                "units listings: {} is not a record this version reads; every tree is walked again",
                path.display()
            )],
        );
    }
    let mut memory: ListingsMemory = ListingsMemory::default();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split(' ').collect();
        match parts.first().copied() {
            Some("listing") if parts.len() >= 6 => {
                let profile_count: usize = match parts[1].parse() {
                    Ok(found) => found,
                    Err(_) => return damaged(&path),
                };
                let dir_count: usize = match parts[2].parse() {
                    Ok(found) => found,
                    Err(_) => return damaged(&path),
                };
                if parts.len() != 4 + profile_count + dir_count * 2 {
                    return damaged(&path);
                }
                let root: PathBuf = PathBuf::from(unescape(parts[3]));
                let mut profiles: Vec<PathBuf> = Vec::new();
                for index in 0..profile_count {
                    profiles.push(PathBuf::from(unescape(parts[4 + index])));
                }
                let mut dirs: Vec<(PathBuf, String)> = Vec::new();
                let base: usize = 4 + profile_count;
                for index in 0..dir_count {
                    dirs.push((
                        PathBuf::from(unescape(parts[base + index * 2])),
                        parts[base + index * 2 + 1].to_string(),
                    ));
                }
                memory.listings.insert(
                    root,
                    Listing {
                        dirs,
                        profiles,
                    },
                );
            }
            Some("target") if header == Some(LISTINGS_HEADER) && parts.len() >= 6 => {
                let searched_at: i64 = match parts[1].parse() {
                    Ok(found) => found,
                    Err(_) => return damaged(&path),
                };
                let profile_count: usize = match parts[2].parse() {
                    Ok(found) => found,
                    Err(_) => return damaged(&path),
                };
                if parts.len() != 5 + profile_count {
                    return damaged(&path);
                }
                let root: PathBuf = PathBuf::from(unescape(parts[3]));
                let key: String = parts[4].to_string();
                let mut profiles: Vec<PathBuf> = Vec::new();
                for index in 0..profile_count {
                    profiles.push(PathBuf::from(unescape(parts[5 + index])));
                }
                memory.targets.insert(
                    root,
                    TargetListing {
                        searched_at,
                        key,
                        profiles,
                    },
                );
            }
            _ => return damaged(&path),
        }
    }
    return (memory, Vec::new());
}

/// What:
/// `fn damaged(path: &Path) -> (ListingsMemory, Vec<String>)` is the empty record and its note.
/// Why:
/// Every malformed line has the same answer.
fn damaged(path: &Path) -> (ListingsMemory, Vec<String>) {
    return (
        ListingsMemory::default(),
        vec![format!(
            "units listings: {} is damaged; every tree is walked again",
            path.display()
        )],
    );
}

/// What:
/// `pub fn save_listings(directory: &Path, memory: &ListingsMemory) -> Result<(), String>` writes the record through the staged rename.
/// Why:
/// A pass killed while writing leaves the old record or the new one,
/// and a damaged record only means walking every tree again.
pub fn save_listings(
    directory: &Path,
    memory: &ListingsMemory,
) -> Result<(), String> {
    return save_staged(directory, LISTINGS_FILE_NAME, &listings_text(memory));
}

/// The controls of the remembered listings.
#[cfg(test)]
#[path = "lean_units_listings_tests.rs"]
mod lean_units_listings_tests;
