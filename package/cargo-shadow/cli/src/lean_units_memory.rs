//! What:
//! The record of which profile directories the units pass has judged,
//! the cheap key of each one,
//! and when its answer can next differ by age.
//! Why:
//! The units pass reads thousands of profile directories on every service pass,
//! and when nothing changed the answer is the same.
//! A key built from the times and inodes of the folders Cargo writes into changes when units come or go;
//! a lost or damaged record only means every profile directory is read again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Remembered = { key: string; nextDue: number };
//! type UnitsMemory = { lastFull: number | undefined; pinsDigest: string | undefined; entries: Map<string, Remembered> };
//! export function profileKey(profile: string): string
//! export function readUnitsMemory(directory: string): [UnitsMemory, string[]]
//! export function saveUnitsMemory(directory: string, memory: UnitsMemory): void
//! ```

/// Files,
/// metadata and paths.
use std::{
    collections::HashMap,
    fs,
    os::unix::fs::MetadataExt,
    path::{
        Path,
        PathBuf,
    },
};

/// The age standing the pass line names.
use crate::lean_age_plan::AgeStanding;
/// The staged write the other state records use.
use crate::lean_progress::save_staged;
/// The bounded read the other state records use.
use crate::lean_text::read_unlinked_small_text;

/// The name of the record under the state directory.
pub const UNITS_MEMORY_FILE_NAME: &str = "lean-units-memory";

/// The first line of the record.
pub const UNITS_MEMORY_HEADER: &str = "cargo-shadow lean units memory 2";

/// The first line of the version this change follows,
/// which is still read because its lines all still mean what they say.
const UNITS_MEMORY_HEADER_ONE: &str = "cargo-shadow lean units memory 1";

/// How long a key may stand without a full read of every profile directory:
/// six hours,
/// so the deep part runs several times a day even where a key missed an in-place rewrite.
pub const FULL_PASS_INTERVAL_SECONDS: i64 = 6 * 3_600;

/// The most bytes of the record that are read.
const MEMORY_READ_LIMIT: usize = 32 * 1024 * 1024;

/// What the record remembers about one profile directory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Remembered {
    /// The cheap key the directory had after it was judged.
    pub key: String,
    /// The first second at which a judgement of it may differ by age,
    /// or `i64::MAX` when no age can change its answer.
    pub next_due: i64,
}

/// What:
/// `pub struct Listing` is the directories one walk of a tree or target visited,
/// with their metadata keys,
/// and the profile directories it found.
/// Why:
/// A later pass stats those directories only;
/// when every key matches,
/// the profile list is the same and no directory is read.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Listing {
    /// The visited directories with the metadata key each had.
    pub dirs: Vec<(PathBuf, String)>,
    /// The profile directories found below the root.
    pub profiles: Vec<PathBuf>,
}

/// What a read of the record found.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UnitsMemory {
    /// When every profile directory was last read,
    /// whatever its key said.
    pub last_full: Option<i64>,
    /// The digest of the pinned toolchain names of that full read.
    pub pins_digest: Option<String>,
    /// What was remembered of each profile directory.
    pub entries: HashMap<PathBuf, Remembered>,
    /// What was remembered of each walked tree or target directory.
    pub listings: HashMap<PathBuf, Listing>,
    /// The unreadable fingerprint directories remembered for each profile directory.
    pub unreadable: HashMap<PathBuf, Vec<(PathBuf, String)>>,
}

/// What:
/// `fn escape(text: &str) -> String` writes a path as one field without spaces.
/// Why:
/// A path may hold a space,
/// a backslash or a newline,
/// and a record line has one field for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const escape = (text: string): string => text.replaceAll('\\', '\\\\').replaceAll(' ', '\\s').replaceAll('\n', '\\n');
/// ```
fn escape(text: &str) -> String {
    return text
        .replace('\\', "\\\\")
        .replace(' ', "\\s")
        .replace('\n', "\\n");
}

/// What:
/// `fn unescape(text: &str) -> String` reverses `escape`.
/// Why:
/// Only the three sequences `escape` writes are undone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unescape = (text: string): string => text.replaceAll(/\\(\\|s|n)/g, (_all, one: string) => one === 's' ? ' ' : one === 'n' ? '\n' : '\\');
/// ```
fn unescape(text: &str) -> String {
    let mut out: String = String::with_capacity(text.len());
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        if character != '\\' {
            out.push(character);
            continue;
        }
        match characters.next() {
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    return out;
}

/// What:
/// `pub fn profile_key(profile: &Path) -> String` is a cheap key of one profile directory that changes when units come or go.
/// Why:
/// Cargo creates a unit in `.fingerprint`,
/// `deps`,
/// `build` or `incremental`,
/// so the times and inodes of those directories and of the profile directory itself move.
/// It reads metadata only and opens nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const profileKey = (profile: string): string => ['', '.fingerprint', 'deps', 'build', 'incremental'].map((rel) => { try { const s = lstatSync(join(profile, rel)); return `${s.dev}:${s.ino}:${s.mtimeNs}:${s.ctimeNs}`; } catch { return '-'; } }).join(';');
/// ```
pub fn profile_key(profile: &Path) -> String {
    let mut parts: Vec<String> = Vec::new();
    for relative in ["", ".fingerprint", "deps", "build", "incremental"] {
        let path: PathBuf = if relative.is_empty() {
            profile.to_path_buf()
        } else {
            profile.join(relative)
        };
        parts.push(match fs::symlink_metadata(&path) {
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
        });
    }
    return parts.join(";");
}

/// What:
/// `pub fn judge_pins_digest(names: &std::collections::HashSet<String>) -> String` is a stable digest of the pinned toolchain names.
/// Why:
/// A change in the pinned compilers can change which compiler is newest or due to retire,
/// so the memory is read whole when it changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const judgePinsDigest = (names: Set<string>): string => { const list = [...names].sort(); return sha256(list.join('\n')).toString('hex'); };
/// ```
pub fn judge_pins_digest(names: &std::collections::HashSet<String>) -> String {
    /// The digest types of the pinned-name hash.
    use sha2::{
        Digest,
        Sha256,
    };
    let mut sorted: Vec<&String> = names.iter().collect();
    sorted.sort();
    let mut digest = Sha256::new();
    for name in sorted {
        digest.update(name.as_bytes());
        digest.update(b"\n");
    }
    return crate::verify::hex(&digest.finalize());
}

/// What:
/// `pub fn unreadable_holds(directory: &Path, key: &str) -> bool` says whether an unreadable fingerprint directory still has its remembered metadata key.
/// Why:
/// A directory whose key did not move is still the same unreadable directory,
/// so its profile need not be read again.
pub fn unreadable_holds(
    directory: &Path,
    key: &str,
) -> bool {
    return crate::lean_unit_reader::unreadable_key(directory) == key;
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

/// What:
/// `pub fn listing_still_holds(memory: &UnitsMemory, root: &Path) -> Option<Vec<PathBuf>>` answers the remembered profile list when every visited directory kept its key.
/// Why:
/// An unchanged target then needs only one stat per visited directory and no directory read.
pub fn listing_still_holds(
    memory: &UnitsMemory,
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
/// `pub fn remember_listing(memory: &mut UnitsMemory, root: &Path, profiles: Vec<PathBuf>, visited: &[PathBuf])` stores a walk's answer with the keys its visited directories had.
/// Why:
/// The next pass can trust the profile list while all those keys still hold.
pub fn remember_listing(
    memory: &mut UnitsMemory,
    root: &Path,
    profiles: Vec<PathBuf>,
    visited: &[PathBuf],
) {
    let mut dirs: Vec<(PathBuf, String)> = Vec::new();
    let mut seen: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
    for directory in visited {
        if seen.insert(directory.clone()) {
            dirs.push((directory.clone(), dir_key(directory)));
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
/// `pub fn read_memory(directory: &Path) -> (UnitsMemory, Vec<String>)` reads the record,
/// and one note when it is there and could not be used.
/// Why:
/// A missing record is the ordinary first run;
/// a damaged one is read as an empty memory,
/// which only means every profile directory is read again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const readMemory = (directory: string): [UnitsMemory, string[]] => { ... };
/// ```
pub fn read_memory(directory: &Path) -> (UnitsMemory, Vec<String>) {
    let path: PathBuf = directory.join(UNITS_MEMORY_FILE_NAME);
    let text: String = match read_unlinked_small_text(&path, MEMORY_READ_LIMIT) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (UnitsMemory::default(), Vec::new());
        }
        Err(error) => {
            return (
                UnitsMemory::default(),
                vec![format!(
                    "units memory: {} could not be read: {error}; every profile directory is read again",
                    path.display()
                )],
            );
        }
    };
    let mut lines = text.lines();
    let header: Option<&str> = lines.next();
    if header != Some(UNITS_MEMORY_HEADER) && header != Some(UNITS_MEMORY_HEADER_ONE) {
        return (
            UnitsMemory::default(),
            vec![format!(
                "units memory: {} is not a record this version reads; every profile directory is read again",
                path.display()
            )],
        );
    }
    let mut memory: UnitsMemory = UnitsMemory::default();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split(' ').collect();
        match parts.first().copied() {
            Some("full") if parts.len() == 3 => {
                let last: i64 = match parts[1].parse() {
                    Ok(found) => found,
                    Err(_) => return damaged(&path),
                };
                memory.last_full = Some(last);
                memory.pins_digest = if parts[2] == "-" {
                    None
                } else {
                    Some(parts[2].to_string())
                };
            }
            Some("profile") if parts.len() == 4 => {
                let next_due: i64 = match parts[3].parse() {
                    Ok(found) => found,
                    Err(_) => return damaged(&path),
                };
                memory.entries.insert(
                    PathBuf::from(unescape(parts[1])),
                    Remembered {
                        key: parts[2].to_string(),
                        next_due,
                    },
                );
            }
            Some("unreadable") if parts.len() == 4 => {
                memory
                    .unreadable
                    .entry(PathBuf::from(unescape(parts[1])))
                    .or_default()
                    .push((
                        PathBuf::from(unescape(parts[2])),
                        parts[3].to_string(),
                    ));
            }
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
            _ => return damaged(&path),
        }
    }
    return (memory, Vec::new());
}

/// What:
/// `fn damaged(path: &Path) -> (UnitsMemory, Vec<String>)` is the empty memory and its note.
/// Why:
/// Every malformed line has the same answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const damaged = (path: string): [UnitsMemory, string[]] => [{ entries: new Map() }, [`units memory: ${path} is damaged; every profile directory is read again`]];
/// ```
fn damaged(path: &Path) -> (UnitsMemory, Vec<String>) {
    return (
        UnitsMemory::default(),
        vec![format!(
            "units memory: {} is damaged; every profile directory is read again",
            path.display()
        )],
    );
}

/// What:
/// `pub fn save_memory(directory: &Path, memory: &UnitsMemory) -> Result<(), String>` writes the record through the staged rename.
/// Why:
/// A pass killed while writing leaves the old record or the new one,
/// and a damaged record only means reading again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const saveMemory = (directory: string, memory: UnitsMemory): void => saveStaged(directory, UNITS_MEMORY_FILE_NAME, textOf(memory));
/// ```
pub fn save_memory(
    directory: &Path,
    memory: &UnitsMemory,
) -> Result<(), String> {
    let mut lines: Vec<String> = vec![String::from(UNITS_MEMORY_HEADER)];
    lines.push(format!(
        "full {} {}",
        memory.last_full.unwrap_or(-1),
        memory.pins_digest.as_deref().unwrap_or("-")
    ));
    let mut entries: Vec<(&PathBuf, &Remembered)> = memory.entries.iter().collect();
    entries.sort_by(by_profile_path);
    for (profile, remembered) in entries {
        lines.push(format!(
            "profile {} {} {}",
            escape(&profile.to_string_lossy()),
            remembered.key,
            remembered.next_due
        ));
    }
    let mut unreadable: Vec<(&PathBuf, &Vec<(PathBuf, String)>)> =
        memory.unreadable.iter().collect();
    unreadable.sort_by(|left, right| return left.0.cmp(right.0));
    for (profile, directories) in unreadable {
        let mut sorted: Vec<&(PathBuf, String)> = directories.iter().collect();
        sorted.sort_by(|left, right| return left.0.cmp(&right.0));
        for (directory, key) in sorted {
            lines.push(format!(
                "unreadable {} {} {}",
                escape(&profile.to_string_lossy()),
                escape(&directory.to_string_lossy()),
                key
            ));
        }
    }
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
        for (directory, key) in &listing.dirs {
            fields.push(escape(&directory.to_string_lossy()));
            fields.push(key.clone());
        }
        lines.push(fields.join(" "));
    }
    return save_staged(
        directory,
        UNITS_MEMORY_FILE_NAME,
        &(lines.join("\n") + "\n"),
    );
}

/// What:
/// `fn by_profile_path(left, right) -> Ordering` orders the saved entries by profile path.
/// Why:
/// The record's lines stay in one order whatever order the map iterates in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const byProfilePath = (left: [string, Remembered], right: [string, Remembered]): number => left[0].localeCompare(right[0]);
/// ```
fn by_profile_path(
    left: &(&PathBuf, &Remembered),
    right: &(&PathBuf, &Remembered),
) -> std::cmp::Ordering {
    return left.0.cmp(right.0);
}

/// What:
/// `pub struct UnitsTriggers` is what can make the pass read every profile directory at once.
/// Why:
/// A changed pinned compiler,
/// a full drive,
/// or the long interval can change an answer a key does not show.
#[derive(Clone, Debug, Default)]
pub struct UnitsTriggers {
    /// The digest of the pinned toolchain names,
    /// or nothing when the caller does not name it.
    pub pins_digest: Option<String>,
    /// Whether free room on the build drive is below its bound.
    pub room_short: bool,
}

/// What:
/// `pub struct UnitsPass` is what one pass over the profile directories did.
/// Why:
/// The processed count is where the next run continues,
/// and the lines are what the run reports.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UnitsPass {
    /// The lines the pass reports.
    pub lines: Vec<String>,
    /// How many of the profile directories it was given were processed before the deadline stopped it.
    pub judged: usize,
    /// How many of those were actually read.
    pub read: usize,
    /// How many were skipped because the memory said they were unchanged.
    pub remembered: usize,
}

/// What:
/// `pub fn standing_text(standing: Option<AgeStanding>) -> String` is whether the age rule could judge anything.
/// Why:
/// A quiet pass and a silent mount cannot read alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standingText = (s?: AgeStanding): string => ...
/// ```
pub fn standing_text(standing: Option<AgeStanding>) -> String {
    return match standing {
        Some(AgeStanding::Ready) => String::from(
            "every unit was judged by the newer of its access time and its status-change time",
        ),
        Some(AgeStanding::Waiting {
            seconds_left,
        }) => format!(
            "nothing was judged by age yet, because the bar has {} left to run since this tool first saw reads recorded here",
            crate::lean_age_plan::days(seconds_left)
        ),
        Some(AgeStanding::NeverRecorded) => String::from(
            "nothing was judged by age, because the mount records no read at all and an old access time there proves nothing",
        ),
        None => String::from("no shared build folder was found, so nothing was judged by age"),
    };
}

/// What:
/// `pub fn room_is_short(base: Option<&Path>, fallback: &Path) -> bool` says whether free room is below the drive's bound.
/// Why:
/// A full drive makes the units pass read every profile directory at once,
/// whatever the memory says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const roomIsShort = (base: string | undefined, fallback: string): boolean => { const p = base ?? fallback; const free = freeBytes(p); const total = totalBytes(p); return free !== undefined && total !== undefined && free < freeRoomBound(total); };
/// ```
pub fn room_is_short(
    base: Option<&Path>,
    fallback: &Path,
) -> bool {
    let path: &Path = base.unwrap_or(fallback);
    let free: Option<u64> = crate::lean_run_report::free_bytes(path);
    let total: Option<u64> = crate::lean_run_report::total_bytes(path);
    let (Some(available), Some(size)) = (free, total) else {
        return false;
    };
    return available < monochromatic_old_leftover_removal::free_room::free_room_bound(size);
}

/// The tests of the units pass memory and of the adaptive pause.
#[cfg(test)]
#[path = "lean_units_memory_tests.rs"]
mod lean_units_memory_tests;

/// The read cost controls of the units pass memory.
#[cfg(test)]
#[path = "lean_units_memory_read_cost_tests.rs"]
mod lean_units_memory_read_cost_tests;
