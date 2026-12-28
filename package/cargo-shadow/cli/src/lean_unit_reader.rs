//! What:
//! The reader of a Cargo profile directory's units:
//! for each unit the compiler that built it (the `rustc` field of its fingerprint),
//! the time it was last invoked,
//! the two times that tell when a build last read it,
//! and every path that belongs to it,
//! in both layouts Cargo writes today.
//! Why:
//! The sweep and the size caps decide from these facts.
//! The owner allowed this one reader to parse Cargo's internal fingerprint files
//! (`doc/decision/cargo-build-dir-host-cache.md`,
//! amendment of 2026-11-07T22:19:43-05:00),
//! on the condition that a directory it does not recognise is left untouched and reported.
//! Nothing here may wait without end:
//! every name it reads is one in a build tree,
//! which is a directory other commands write,
//! so the open never waits on a pipe and what it opened must be a regular file;
//! and the walk obeys the run's deadline like every other walk,
//! and a read the deadline cut says so instead of answering a list it did not finish.
//! Old layout:
//! `.fingerprint/<package>-<hash>/`,
//! `deps/<name>-<hash>.*`,
//! `build/<package>-<hash>/`.
//! New layout:
//! `build/<package>/<hash>/` with its `fingerprint/` inside.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readProfile(profile: string): { known: ProfileUnits } | { unknown: string }
//! ```

/// The instant the read must be over by.
use crate::lean_identity::Deadline;
/// The three times of a file,
/// read from the file system or stated by a control.
use crate::lean_identity::stated_or_real_times;
/// Named reads of paths and text.
use crate::lean_text::{
    all_hex,
    extension_is,
    read_small_bytes,
};
/// Directory reading and metadata.
use std::{
    collections::HashMap,
    fs,
    os::unix::fs::MetadataExt,
    path::{
        Path,
        PathBuf,
    },
};

/// How many bytes of a fingerprint file hold the `rustc` field (it is the first field Cargo writes).
pub const FINGERPRINT_HEAD_BYTES: usize = 512;

/// The length of the hexadecimal hash Cargo puts after a unit's name.
const HASH_LENGTH: usize = 16;

/// The file whose modification time is the time of the unit's last invocation.
pub const INVOKED_FILE: &str = "invoked.timestamp";

/// One unit of Cargo's work in a profile directory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unit {
    /// A name for reports:
    /// `<package>-<hash>`.
    pub label: String,
    /// The compiler the fingerprint records.
    pub compiler: u64,
    /// The last invocation in seconds from the epoch,
    /// or the file's status-change time when that is later.
    pub invoked: i64,
    /// Every path of the unit,
    /// removed together or not at all.
    pub paths: Vec<PathBuf>,
    /// The two times of the file a build reads when it reuses this unit,
    /// or nothing when the unit holds no such file,
    /// so no reuse of it can be seen and nothing may judge its age.
    pub last_use: Option<LastUse>,
}

/// What:
/// `pub struct LastUse` is the file of a unit that a build reads whenever it reuses the unit,
/// with the two times that file records a read in:
/// when it was last read,
/// and when it last changed.
/// Why:
/// The age rule weighs these two times and nothing else,
/// so it says which file it judged,
/// and a unit with no such file is kept rather than guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LastUse = { path: string; accessed: number; changed: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LastUse {
    /// The file of the unit that a reusing build reads.
    pub path: PathBuf,
    /// When something last read that file,
    /// in seconds from the epoch.
    pub accessed: i64,
    /// When that file last changed,
    /// in seconds from the epoch.
    pub changed: i64,
}

/// What:
/// `struct FingerprintRead` is what one unit's fingerprint directory answered:
/// its compiler,
/// the time of its last invocation,
/// and the file a reuse of it reads.
/// Why:
/// The three travel from one read of the directory to the unit they describe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FingerprintRead = { compiler: bigint; invoked: number; lastUse: LastUse | undefined };
/// ```
struct FingerprintRead {
    /// The compiler the fingerprint records.
    compiler: u64,
    /// The time of the last invocation,
    /// floored by the file's status-change time.
    invoked: i64,
    /// The file a reuse of the unit reads.
    last_use: Option<LastUse>,
}

/// An incremental-compilation directory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IncrementalDirectory {
    /// Where it is.
    pub path: PathBuf,
    /// Its last modification in seconds from the epoch.
    pub modified: i64,
}

/// What a profile directory holds.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProfileUnits {
    /// The units with a readable compiler.
    pub units: Vec<Unit>,
    /// Fingerprint directories whose compiler could not be read,
    /// reported and never removed.
    pub unreadable: Vec<String>,
    /// The same unreadable fingerprint directories with the metadata key each had,
    /// so a pass can tell that none of them changed.
    pub unreadable_dirs: Vec<(PathBuf, String)>,
    /// The incremental directories.
    pub incremental: Vec<IncrementalDirectory>,
}

/// What a read found.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProfileRead {
    /// A directory in a layout this reader knows.
    Known(
        /// The units of the directory.
        ProfileUnits,
    ),
    /// Not a layout this reader knows:
    /// left alone.
    Unknown(
        /// Why the layout is not known.
        String,
    ),
    /// The deadline passed before the walk finished,
    /// so no list of it is a list of what the directory holds and nothing in it may be judged.
    Cut,
}

/// What:
/// `pub fn compiler_of(head: &str) -> Option<u64>` reads the `rustc` number at the start of a fingerprint's JSON.
/// Why:
/// Cargo writes `{"rustc":<number>,...` first,
/// so the number is read without a JSON parser and without the rest of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const compilerOf = (head: string): bigint | undefined => /^\{"rustc":(\d+)/.exec(head)?.[1] ? BigInt(m[1]) : undefined;
/// ```
pub fn compiler_of(head: &str) -> Option<u64> {
    let rest: &str = head.trim_start().strip_prefix("{\"rustc\":")?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    return digits.parse::<u64>().ok();
}

/// What:
/// `fn read_head(path: &Path) -> Option<String>` reads the first bytes of a file as text.
/// Why:
/// Only the `rustc` field is needed.
/// The name is one in a build tree,
/// which is a directory other commands write:
/// a pipe at it holds a plain read until a writer arrives,
/// and a device never reaches its end,
/// so the open never waits and the entry it opened must be a regular file.
/// A name that cannot be read that way is no compiler here,
/// and the unit it belongs to is reported as unreadable and never removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readHead = (path: string): string | undefined => { try { return readRegularSync(path).subarray(0, 512).toString(); } catch { return undefined; } };
/// ```
fn read_head(path: &Path) -> Option<String> {
    let head: Vec<u8> = read_small_bytes(path, FINGERPRINT_HEAD_BYTES).ok()?;
    return Some(String::from_utf8_lossy(&head).to_string());
}

/// What:
/// `fn last_use_beside(fingerprint_json: &Path) -> Option<LastUse>` is the file a build reads when it reuses the unit whose fingerprint
/// is that JSON,
/// with its access and status-change times.
/// Why:
/// Cargo names that file after the fingerprint without an extension
/// (`lib-zerovec` beside `lib-zerovec.json`),
/// and a build that finds the unit fresh reads it to compare its recorded hash
/// (measured with real cargo on 2026-11-29:
/// `package/cargo-shadow/cli/doc/a-cleanup-removes-a-unit-whole-when-nothing-read-it-for-a-day.md`).
/// The units pass reads the `*.json` file and never this one,
/// so the read that a reuse leaves is the only read of it and the pass cannot refresh it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lastUseBeside = (fingerprintJson: string): LastUse | undefined => { const path = fingerprintJson.replace(/\.json$/, ''); const t = statedOrRealTimes(path); return t ? { path, accessed: t.accessed, changed: t.changed } : undefined; };
/// ```
fn last_use_beside(fingerprint_json: &Path) -> Option<LastUse> {
    // What: `fingerprint_json.with_extension("")` is the same path with a last extension removed.
    // Why: the file Cargo writes beside the fingerprint is the fingerprint's name without `.json`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hashFile = fingerprintJson.slice(0, -'.json'.length);
    // ```
    let hash_file: PathBuf = fingerprint_json.with_extension("");
    let times = stated_or_real_times(&hash_file)?;
    return Some(LastUse {
        path: hash_file,
        accessed: times.accessed,
        changed: times.changed,
    });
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
/// `fn compiler_in(fingerprint_directory: &Path) -> Option<FingerprintRead>` is the compiler,
/// the last invocation time and the file a reuse reads,
/// of one fingerprint directory.
/// Why:
/// The compiler comes from the first `*.json` file (sorted by name),
/// and the time from `invoked.timestamp` (that JSON when the file is absent),
/// floored by the status-change time of the same file,
/// so a tree copied with `cp --archive` or a clone counts as fresh for a day after the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compilerIn(dir: string): FingerprintRead | undefined
/// ```
fn compiler_in(fingerprint_directory: &Path) -> Option<FingerprintRead> {
    let mut json_files: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(fingerprint_directory).ok()?.flatten() {
        if extension_is(&entry.path(), "json") {
            json_files.push(entry.path());
        }
    }
    json_files.sort();
    let first: &PathBuf = json_files.first()?;
    let compiler: u64 = compiler_of(&read_head(first)?)?;
    // What: `invoked_path` is `invoked.timestamp` where Cargo wrote one, and the fingerprint JSON where it did not.
    // Why: an older Cargo dates a unit with the file it wrote first, and this one dates it with the JSON it wrote last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const invokedPath = existsSync(join(dir, INVOKED_FILE)) ? join(dir, INVOKED_FILE) : first;
    // ```
    let invoked_file: PathBuf = fingerprint_directory.join(INVOKED_FILE);
    let invoked_path: &PathBuf = if invoked_file.exists() {
        &invoked_file
    } else {
        first
    };
    let times = stated_or_real_times(invoked_path)?;
    // What: `invoked` is the later of that file's modification time and its status-change time.
    // Why: a copy keeps the origin's modification time and moves the status-change time to the copy,
    // so the later of the two is the one that says how long nothing has been done to this file here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const invoked = Math.max(times.modified, times.changed);
    // ```
    let invoked: i64 = times.modified.max(times.changed);
    return Some(FingerprintRead {
        compiler,
        invoked,
        last_use: last_use_beside(first),
    });
}

/// What:
/// `fn unit_hash_of_file_name(name: &str) -> Option<&str>` is the 16-digit hash a `deps/` file name ends its stem with.
/// Why:
/// `libfoo-0123456789abcdef.rlib`,
/// `foo-0123456789abcdef.d` and the extensionless executable `foo-0123456789abcdef` all belong to the unit with that hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const unitHashOfFileName = (name: string): string | undefined => /-([0-9a-f]{16})$/.exec(name.split('.')[0])?.[1];
/// ```
pub fn unit_hash_of_file_name(name: &str) -> Option<&str> {
    let stem: &str = name.split('.').next()?;
    if stem.len() <= HASH_LENGTH + 1 {
        return None;
    }
    let (front, hash) = stem.split_at(stem.len() - HASH_LENGTH);
    if !front.ends_with('-') || !all_hex(hash) {
        return None;
    }
    return Some(hash);
}

/// What:
/// `fn deps_by_hash(deps: &Path, deadline: &Deadline) -> Option<HashMap<String, Vec<PathBuf>>>` groups the files of a `deps/`
/// directory by unit hash,
/// and answers nothing when the deadline passed before the listing finished.
/// Why:
/// One read of the directory serves every unit of the old layout,
/// and a `deps/` directory holds a file per unit,
/// so this is one of the walks a large profile directory spends its time in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function depsByHash(deps: string, deadline: Deadline): Map<string, string[]> | undefined
/// ```
fn deps_by_hash(
    deps: &Path,
    deadline: &Deadline,
) -> Option<HashMap<String, Vec<PathBuf>>> {
    let mut groups: HashMap<String, Vec<PathBuf>> = HashMap::new();
    let Ok(entries) = fs::read_dir(deps) else {
        return Some(groups);
    };
    for entry in entries.flatten() {
        // What: `deadline.passed()` stops the walk and answers nothing at all.
        // Why: a partial list of the files of a unit is not the unit, and a unit removed from part of its paths is half a unit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (deadline.passed()) return undefined;
        // ```
        if deadline.passed() {
            return None;
        }
        let name: String = entry.file_name().to_string_lossy().to_string();
        if let Some(hash) = unit_hash_of_file_name(&name) {
            groups
                .entry(hash.to_string())
                .or_default()
                .push(entry.path());
        }
    }
    return Some(groups);
}

/// What:
/// `fn read_old_layout(profile: &Path, found: &mut ProfileUnits, deadline: &Deadline) -> bool` reads
/// `.fingerprint/<package>-<hash>/`,
/// and answers whether it finished before the deadline.
/// Why:
/// Each fingerprint directory is a unit whose artifacts are the `deps/` files and the `build/<package>-<hash>` directory with
/// the same hash.
/// One unit costs a handful of system calls and a profile directory holds thousands of them,
/// so this is the loop the deadline has to reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOldLayout(profile: string, found: ProfileUnits, deadline: Deadline): boolean
/// ```
fn read_old_layout(
    profile: &Path,
    found: &mut ProfileUnits,
    deadline: &Deadline,
) -> bool {
    let Some(deps) = deps_by_hash(&profile.join("deps"), deadline) else {
        return false;
    };
    let Ok(entries) = fs::read_dir(profile.join(".fingerprint")) else {
        return true;
    };
    for entry in entries.flatten() {
        if deadline.passed() {
            return false;
        }
        let label: String = entry.file_name().to_string_lossy().to_string();
        let Some((_, hash)) = label.rsplit_once('-') else {
            continue;
        };
        if hash.len() != HASH_LENGTH {
            found
                .unreadable_dirs
                .push((entry.path(), unreadable_key(&entry.path())));
            found.unreadable.push(label);
            continue;
        }
        let Some(read) = compiler_in(&entry.path()) else {
            found
                .unreadable_dirs
                .push((entry.path(), unreadable_key(&entry.path())));
            found.unreadable.push(label);
            continue;
        };
        let mut paths: Vec<PathBuf> = vec![entry.path()];
        let build: PathBuf = profile.join("build").join(&label);
        if build.is_dir() {
            paths.push(build);
        }
        if let Some(artifacts) = deps.get(hash) {
            paths.extend(artifacts.iter().cloned());
        }
        found.units.push(Unit {
            label,
            compiler: read.compiler,
            invoked: read.invoked,
            paths,
            last_use: read.last_use,
        });
    }
    return true;
}

/// What:
/// `fn read_new_layout(profile: &Path, found: &mut ProfileUnits, deadline: &Deadline) -> bool` reads
/// `build/<package>/<hash>/fingerprint/`,
/// and answers whether it finished before the deadline.
/// Why:
/// In the new layout one directory is the whole unit,
/// so the walk of two levels is the loop the deadline has to reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readNewLayout(profile: string, found: ProfileUnits, deadline: Deadline): boolean
/// ```
fn read_new_layout(
    profile: &Path,
    found: &mut ProfileUnits,
    deadline: &Deadline,
) -> bool {
    let Ok(packages) = fs::read_dir(profile.join("build")) else {
        return true;
    };
    for package in packages.flatten() {
        if deadline.passed() {
            return false;
        }
        // An old-layout unit (`build/<package>-<hash>`) has a fingerprint directory of the same name: it is read there.
        if profile
            .join(".fingerprint")
            .join(package.file_name())
            .exists()
        {
            continue;
        }
        let Ok(hashes) = fs::read_dir(package.path()) else {
            continue;
        };
        for unit in hashes.flatten() {
            if deadline.passed() {
                return false;
            }
            let fingerprint: PathBuf = unit.path().join("fingerprint");
            if !fingerprint.is_dir() {
                continue;
            }
            let label: String = format!(
                "{}-{}",
                package.file_name().to_string_lossy(),
                unit.file_name().to_string_lossy()
            );
            match compiler_in(&fingerprint) {
                Some(read) => found.units.push(Unit {
                    label,
                    compiler: read.compiler,
                    invoked: read.invoked,
                    paths: vec![unit.path()],
                    last_use: read.last_use,
                }),
                None => {
                    found
                        .unreadable_dirs
                        .push((fingerprint.clone(), unreadable_key(&fingerprint)));
                    found.unreadable.push(label);
                }
            }
        }
    }
    return true;
}

/// What:
/// `pub fn read_profile(profile: &Path, deadline: &Deadline) -> ProfileRead` reads one profile directory.
/// Why:
/// A directory with neither layout's marker is `Unknown`,
/// and nothing in it is touched.
/// A walk the deadline stopped is `Cut`:
/// a list it did not finish is not the list of what the directory holds,
/// and the sweep must not judge a removal from part of a unit's paths.
/// The deadline reaches inside the walk and not only between two profile directories,
/// because the walk's cost is set by the profile directory's size alone:
/// measured on this machine on 2026-11-12,
/// two thousand old-layout units took 98 ms to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readProfile(profile: string, deadline: Deadline): ProfileRead
/// ```
pub fn read_profile(
    profile: &Path,
    deadline: &Deadline,
) -> ProfileRead {
    let old: bool = profile.join(".fingerprint").is_dir();
    let new: bool = profile.join("build").is_dir();
    if !old && !new {
        return ProfileRead::Unknown(String::from(
            "neither `.fingerprint` nor `build` exists, so the layout is not one this reader knows",
        ));
    }
    if deadline.passed() {
        return ProfileRead::Cut;
    }
    let mut found: ProfileUnits = ProfileUnits::default();
    if old && !read_old_layout(profile, &mut found, deadline) {
        return ProfileRead::Cut;
    }
    if new && !read_new_layout(profile, &mut found, deadline) {
        return ProfileRead::Cut;
    }
    if let Ok(entries) = fs::read_dir(profile.join("incremental")) {
        for entry in entries.flatten() {
            if deadline.passed() {
                return ProfileRead::Cut;
            }
            if let Ok(metadata) = entry.metadata() {
                found.incremental.push(IncrementalDirectory {
                    path: entry.path(),
                    modified: metadata.mtime(),
                });
            }
        }
    }
    return ProfileRead::Known(found);
}
