//! What:
//! The checkouts in which `podman` was called on the person's own storage,
//! remembered as one small file per main checkout below the state folder.
//! Why:
//! A pass without `--repository` reads every remembered checkout's sources,
//! and a hundred worktrees of one repository must make one entry.
//! The main checkout is found by reading `.git` and its `commondir` file and never by starting git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function rememberCheckout(state: string, folder: string): void
//! export function mainCheckoutOf(start: string): string | undefined
//! export function readRememberedCheckouts(state: string): { record: string; folder: string }[]
//! ```

/// Import the file and directory calls.
use std::fs;
/// Import the I/O trait for writing the staged record file.
use std::io::Write;
/// Import the byte form of a Unix path for the record file name.
use std::os::unix::ffi::OsStrExt;
/// Import the owned and borrowed path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the wall clock the one-day touch rule counts from.
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// Import the record content and mount point helpers and their age check.
use crate::remembered_checkout_record::{
    decode_record,
    encode_record,
    mount_point_of,
    record_is_older_than,
    record_name_of_bytes,
};

/// The folder below the state folder that holds one file per remembered checkout.
pub const CHECKOUTS_FOLDER_NAME: &str = "checkouts";

/// Seconds in one day.
const TOUCH_INTERVAL_SECONDS: i64 = 86_400;

/// What:
/// `STAGED_RECORD_PREFIX` begins the name of every staged file of `write_record`.
/// Why:
/// A staged file lives beside the records folder,
/// and the prefix tells the cleanup which files there are its leftovers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAGED_RECORD_PREFIX = '.staged-record-';
/// ```
const STAGED_RECORD_PREFIX: &str = ".staged-record-";

/// What:
/// `RememberedCheckout` is one record file and the checkout folder its content names.
/// Why:
/// A pass needs both to forget a removed record and to say which checkout it could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RememberedCheckout = { record: string; folder: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RememberedCheckout {
    /// The file below the state folder that holds this record.
    pub record: PathBuf,
    /// The main checkout folder the record names.
    pub folder: PathBuf,
    /// The mount point under which the checkout stood when the record was written,
    /// decoded from `/proc/self/mountinfo`,
    /// or empty when that mount could not be read then.
    pub mount_point: String,
}

/// What:
/// `pub fn record_file_of(state: &Path, checkout: &Path) -> PathBuf` is the file that remembers one main checkout.
/// Why:
/// Keeping the file name a hash of the path lets the pass find the record of a checkout in one directory listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const recordFileOf = (state: string, checkout: string): string => join(state, 'checkouts', hashOf(Buffer.from(checkout)).toString(16).padStart(16, '0'));
/// ```
pub fn record_file_of(
    state: &Path,
    checkout: &Path,
) -> PathBuf {
    return state
        .join(CHECKOUTS_FOLDER_NAME)
        .join(record_name_of_bytes(checkout.as_os_str().as_bytes()));
}

/// What:
/// `fn checkout_of_git_file(folder: &Path, dot_git: &Path) -> Option<PathBuf>` reads a `.git` file and answers
/// the checkout whose sources a pass reads.
/// Why:
/// A worktree's common folder is a main checkout's `.git` folder only when it is named `.git`;
/// a worktree of a bare repository has the repository itself as its common folder,
/// so its own folder is the checkout with the sources,
/// and a submodule has no `commondir` file at all,
/// so the folder holding its `.git` file is its checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutOfGitFile(folder: string, dotGit: string): string | undefined {
///   const gitdir = resolve(folder, readFileSync(dotGit, 'utf8').trim().slice('gitdir:'.length).trim());
///   let common; try { common = resolve(realpathSync(gitdir), readFileSync(join(gitdir, 'commondir'), 'utf8').trim()); } catch (e) { return e.code === 'ENOENT' ? folder : undefined; }
///   return basename(common) === '.git' ? dirname(common) : folder;
/// }
/// ```
fn checkout_of_git_file(
    folder: &Path,
    dot_git: &Path,
) -> Option<PathBuf> {
    let text: String = fs::read_to_string(dot_git).ok()?;
    let first: &str = text.lines().next()?;
    let rest: &str = first.strip_prefix("gitdir:")?.trim();
    let raw_gitdir: PathBuf = PathBuf::from(rest);
    let joined_gitdir: PathBuf = if raw_gitdir.is_absolute() {
        raw_gitdir
    } else {
        folder.join(raw_gitdir)
    };
    let gitdir: PathBuf = fs::canonicalize(&joined_gitdir).unwrap_or(joined_gitdir);
    let common_text: String = match fs::read_to_string(gitdir.join("commondir")) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Some(folder.to_path_buf());
        }
        Err(_) => return None,
    };
    let common_line: &str = common_text.lines().next()?.trim();
    let raw_common: PathBuf = PathBuf::from(common_line);
    let joined_common: PathBuf = if raw_common.is_absolute() {
        raw_common
    } else {
        gitdir.join(raw_common)
    };
    let common: PathBuf = fs::canonicalize(&joined_common).unwrap_or(joined_common);
    if common.file_name().is_some_and(|name| return name == ".git") {
        let main: &Path = common.parent()?;
        return Some(main.to_path_buf());
    }
    return Some(folder.to_path_buf());
}

/// What:
/// `pub fn main_checkout_of(start: &Path) -> Option<PathBuf>` walks upward to `.git` and follows a worktree's
/// common folder to the main checkout when that folder is a checkout's `.git` folder.
/// Why:
/// Worktrees come and go by the hour,
/// while the main checkout's sources are what a pass reads;
/// a bare repository and a submodule have no main checkout above their worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function mainCheckoutOf(start: string): string | undefined {
///   let current = realpathSync(start);
///   for (;;) {
///     const dotGit = join(current, '.git');
///     if (statSync(dotGit).isDirectory()) return current;
///     if (statSync(dotGit).isFile()) return checkoutOfGitFile(current, dotGit);
///     const parent = dirname(current); if (parent === current) return undefined; current = parent;
///   }
/// }
/// ```
pub fn main_checkout_of(start: &Path) -> Option<PathBuf> {
    let absolute: PathBuf = std::path::absolute(start).ok()?;
    let mut current: PathBuf = fs::canonicalize(&absolute).unwrap_or(absolute);
    loop {
        let dot_git: PathBuf = current.join(".git");
        if let Ok(metadata) = fs::metadata(&dot_git) {
            if metadata.is_dir() {
                return Some(current);
            }
            if metadata.is_file() {
                return checkout_of_git_file(&current, &dot_git);
            }
        }
        let parent: &Path = current.parent()?;
        if parent == current {
            return None;
        }
        current = parent.to_path_buf();
    }
}

/// What:
/// `fn record_name_is_possible(name: &str) -> bool` says whether `name` is a file name `record_file_of` can make.
/// Why:
/// Only those names can hold records,
/// so a staged file or any other leftover in the folder is not read as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordNameIsPossible = (name: string): boolean => /^[0-9a-f]{16}$/.test(name);
/// ```
fn record_name_is_possible(name: &str) -> bool {
    if name.len() != 16 {
        return false;
    }
    return name
        .bytes()
        .all(|byte| return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
}

/// What:
/// `fn now_seconds() -> i64` is this wall clock in seconds since 1970.
/// Why:
/// The age of a leftover is compared with the record's modification time in whole seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nowSeconds = (): number => Math.floor(Date.now() / 1000);
/// ```
fn now_seconds() -> i64 {
    return SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| return i64::try_from(since.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0);
}

/// What:
/// `fn remove_old_staged_records(state: &Path, now: i64)` removes files in the state folder left by a killed write
/// once they are old.
/// Why:
/// `write_record` stages beside the records folder,
/// so a process killed between staging and rename leaves a file there that nothing would ever use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeOldStagedRecords(state: string, now: number): void {
///   try { for (const name of readdirSync(state)) if (name.startsWith(STAGED_RECORD_PREFIX)) { const path = join(state, name); if (recordIsOlderThan(path, now, TOUCH_INTERVAL_SECONDS)) try { unlinkSync(path); } catch {} } } catch {}
/// }
/// ```
fn remove_old_staged_records(
    state: &Path,
    now: i64,
) {
    let Ok(entries) = fs::read_dir(state) else {
        return;
    };
    for found_entry in entries {
        let Ok(entry) = found_entry else {
            continue;
        };
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with(STAGED_RECORD_PREFIX) {
            continue;
        }
        let path: PathBuf = entry.path();
        if record_is_older_than(&path, now, TOUCH_INTERVAL_SECONDS) {
            let _ = fs::remove_file(&path);
        }
    }
}

/// What:
/// `pub fn touched_today(record: &Path, now: SystemTime) -> bool` says whether the record file was written within
/// the last day and holds a record of the current form.
/// Why:
/// A record is touched at most once a day,
/// so repeated calls only read its date and content and write nothing,
/// and a call in a checkout remembered today asks the manager nothing;
/// an empty or old-form record is one the next call writes anew.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const touchedToday = (record: string, now: Date): boolean => { try { const age = now - statSync(record).mtime; if (!(age >= 0 && age < 86400_000)) return false; return decodeRecord(record, readFileSync(record)) !== undefined; } catch { return false; } };
/// ```
pub fn touched_today(
    record: &Path,
    now: SystemTime,
) -> bool {
    let Ok(metadata) = fs::metadata(record) else {
        return false;
    };
    let Ok(modified) = metadata.modified() else {
        return false;
    };
    let Ok(age) = now.duration_since(modified) else {
        return false;
    };
    if age > Duration::from_secs(TOUCH_INTERVAL_SECONDS.unsigned_abs()) {
        return false;
    }
    let Ok(bytes) = fs::read(record) else {
        return false;
    };
    return decode_record(record, &bytes).is_some();
}

/// What:
/// `pub fn write_record(record: &Path, checkout: &Path) -> Result<(), String>` writes one record whole in one step.
/// Why:
/// A staged file in the same folder and a rename leaves no half-written record for a pass to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function writeRecord(record: string, checkout: string): void { mkdirSync(dirname(record), { recursive: true }); const temp = writeTemp(dirname(record), Buffer.from(checkout)); renameSync(temp, record); }
/// ```
pub fn write_record(
    record: &Path,
    checkout: &Path,
) -> Result<(), String> {
    let Some(folder) = record.parent() else {
        return Err(String::from("the record has no folder"));
    };
    let Some(staging_folder) = folder.parent() else {
        return Err(format!("{} has no folder beside it", folder.display()));
    };
    fs::create_dir_all(folder).map_err(|error| return format!("{}: {error}", folder.display()))?;
    let mount_point: String = mount_point_of(checkout);
    let content: Vec<u8> = encode_record(&mount_point, checkout);
    let mut staged = tempfile::Builder::new()
        .prefix(STAGED_RECORD_PREFIX)
        .tempfile_in(staging_folder)
        .map_err(|error| return format!("{}: {error}", staging_folder.display()))?;
    staged
        .write_all(&content)
        .map_err(|error| return format!("{}: {error}", record.display()))?;
    staged
        .persist(record)
        .map_err(|error| return format!("{}: {}", record.display(), error.error))?;
    return Ok(());
}

/// What:
/// `pub fn remember_checkout(state: &Path, folder: &Path) -> Result<(), String>` remembers the main checkout of
/// `folder`,
/// writing its record at most once a day.
/// Why:
/// The shadow calls it for a call that leaves something behind on the person's own storage,
/// and drops its answer so a failure never stops or delays the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rememberCheckout(state: string, folder: string): void {
///   const checkout = mainCheckoutOf(folder); if (checkout === undefined) return;
///   const record = recordFileOf(state, checkout);
///   if (touchedToday(record, new Date())) return;
///   writeRecord(record, checkout);
/// }
/// ```
pub fn remember_checkout(
    state: &Path,
    folder: &Path,
) -> Result<(), String> {
    let Some(checkout) = main_checkout_of(folder) else {
        return Err(format!("{} is not in a checkout", folder.display()));
    };
    let record: PathBuf = record_file_of(state, &checkout);
    if touched_today(&record, SystemTime::now()) {
        return Ok(());
    }
    write_record(&record, &checkout)?;
    return Ok(());
}

/// What:
/// `pub fn read_remembered_checkouts(state: &Path) -> Result<Vec<RememberedCheckout>, String>` reads every
/// record file below `state/checkouts`.
/// Why:
/// A pass without `--repository` reads all of them,
/// and a record that cannot be read keeps every named image and volume in that pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readRememberedCheckouts(state: string): RememberedCheckout[] { try { return readdirSync(join(state, 'checkouts')).map(...); } catch (e) { if (e.code === 'ENOENT') return []; throw e; } }
/// ```
pub fn read_remembered_checkouts(state: &Path) -> Result<Vec<RememberedCheckout>, String> {
    let now: i64 = now_seconds();
    remove_old_staged_records(state, now);
    let folder: PathBuf = state.join(CHECKOUTS_FOLDER_NAME);
    let entries = match fs::read_dir(&folder) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", folder.display())),
    };
    let mut records: Vec<RememberedCheckout> = Vec::new();
    for found_entry in entries {
        let entry = found_entry.map_err(|error| return format!("{}: {error}", folder.display()))?;
        let record: PathBuf = entry.path();
        let possible: bool = entry
            .file_name()
            .to_str()
            .is_some_and(|name| return record_name_is_possible(name));
        if !possible {
            if record_is_older_than(&record, now, TOUCH_INTERVAL_SECONDS) {
                let _ = fs::remove_file(&record);
            }
            continue;
        }
        let file_type = entry
            .file_type()
            .map_err(|error| return format!("{}: {error}", record.display()))?;
        if !file_type.is_file() {
            continue;
        }
        let bytes: Vec<u8> =
            fs::read(&record).map_err(|error| return format!("{}: {error}", record.display()))?;
        let Some((checkout, mount_point)) = decode_record(&record, &bytes) else {
            if record_is_older_than(&record, now, TOUCH_INTERVAL_SECONDS) {
                let _ = fs::remove_file(&record);
            }
            continue;
        };
        records.push(RememberedCheckout {
            record,
            folder: checkout,
            mount_point,
        });
    }
    records.sort_by(|left, right| return left.folder.cmp(&right.folder));
    return Ok(records);
}

/// What:
/// `pub fn forget_checkout(record: &Path) -> Result<(), String>` removes one record file whose checkout is
/// gone.
/// Why:
/// A removed checkout stops making a pass read or forget it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const forgetCheckout = (record: string): void => fs.rmSync(record);
/// ```
pub fn forget_checkout(record: &Path) -> Result<(), String> {
    return fs::remove_file(record)
        .map_err(|error| return format!("{}: {error}", record.display()));
}

/// The tests of remembering and reading checkouts.
#[cfg(test)]
#[path = "remembered_checkouts_tests.rs"]
mod remembered_checkouts_tests;

/// The tests of finding the main checkout of each Git repository layout.
#[cfg(test)]
#[path = "remembered_checkouts_git_layout_tests.rs"]
mod remembered_checkouts_git_layout_tests;
