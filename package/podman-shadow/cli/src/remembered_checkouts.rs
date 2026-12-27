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

/// Import the owned operating-system text type for a recorded path.
use std::ffi::OsString;
/// Import the file and directory calls.
use std::fs;
/// Import the I/O trait for writing the staged record file.
use std::io::Write;
/// Import the byte form of a Unix path for the file content.
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};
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

/// Import the mount table reader and the mount covering one path.
use crate::mountinfo::{
    MountEntry,
    covering_mount,
    parse_mountinfo,
};

/// The folder below the state folder that holds one file per remembered checkout.
pub const CHECKOUTS_FOLDER_NAME: &str = "checkouts";

/// Seconds in one day.
const TOUCH_INTERVAL_SECONDS: u64 = 86_400;

/// What:
/// `RECORD_HEADER` is the first line of every record of the current form.
/// Why:
/// It says the file is one of this program's records and which form of content it holds,
/// so a record of an older form is read as one to write again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORD_HEADER = Buffer.from('podman-shadow checkout 1\n');
/// ```
const RECORD_HEADER: &[u8] = b"podman-shadow checkout 1\n";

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
/// `fn hash_of(bytes: &[u8]) -> u64` is a stable hash of a checkout path.
/// Why:
/// A file name cannot hold a whole long path,
/// and one checkout must keep one file across calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hashOf(bytes: Uint8Array): bigint { let h = 0xcbf29ce484222325n; for (const b of bytes) { h ^= BigInt(b); h = BigInt.asUintN(64, h * 0x100000001b3n); } return h; }
/// ```
fn hash_of(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    return hash;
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
    let hash: u64 = hash_of(checkout.as_os_str().as_bytes());
    return state
        .join(CHECKOUTS_FOLDER_NAME)
        .join(format!("{hash:016x}"));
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
/// `pub fn mount_point_of(path: &Path) -> String` answers the mount point covering `path` in this process's mount
/// table.
/// Why:
/// A record names the mount the checkout stood on,
/// so a later pass can tell a removed folder from a disk that is not mounted now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPointOf(path: string): string {
///   try {
///     const entries = parseMountinfo(readFileSync('/proc/self/mountinfo', 'utf8'));
///     return coveringMount(entries, path)?.mountPoint ?? '';
///   } catch { return ''; }
/// }
/// ```
pub fn mount_point_of(path: &Path) -> String {
    let Ok(text) = fs::read_to_string("/proc/self/mountinfo") else {
        return String::new();
    };
    let entries: Vec<MountEntry> = parse_mountinfo(&text);
    let Some(path_text) = path.to_str() else {
        return String::new();
    };
    let Some(entry) = covering_mount(&entries, path_text) else {
        return String::new();
    };
    return entry.mount_point.clone();
}

/// What:
/// `pub fn encode_record(mount_point: &str, checkout: &Path) -> Vec<u8>` builds the bytes of one record.
/// Why:
/// The mount point and the checkout path both can hold any character but a zero byte,
/// so a zero byte separates them and the header line says which form this is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encodeRecord = (mountPoint: string, checkout: string): Uint8Array =>
///   Buffer.concat([RECORD_HEADER, Buffer.from(mountPoint), Buffer.from([0]), Buffer.from(checkout)]);
/// ```
pub fn encode_record(
    mount_point: &str,
    checkout: &Path,
) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(RECORD_HEADER);
    bytes.extend_from_slice(mount_point.as_bytes());
    bytes.push(0);
    bytes.extend_from_slice(checkout.as_os_str().as_bytes());
    return bytes;
}

/// What:
/// `pub fn decode_record(record: &Path, bytes: &[u8]) -> Option<(PathBuf, String)>` reads one record of the current
/// form.
/// Why:
/// A record whose name is not the hash of its checkout,
/// whose header is another form or missing,
/// or whose fields are malformed is no record this pass can use,
/// and this answers nothing instead of guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeRecord(record: string, bytes: Uint8Array): [string, string] | undefined {
///   if (!bytes.subarray(0, RECORD_HEADER.length).equals(RECORD_HEADER)) return undefined;
///   const rest = bytes.subarray(RECORD_HEADER.length);
///   const zero = rest.indexOf(0); if (zero < 0) return undefined;
///   const mountPoint = rest.subarray(0, zero).toString('utf8');
///   const checkoutBytes = rest.subarray(zero + 1); if (checkoutBytes.length === 0) return undefined;
///   const checkout = checkoutBytes.toString();
///   if (basename(record) !== hashOf(checkoutBytes).toString(16).padStart(16, '0')) return undefined;
///   return [checkout, mountPoint];
/// }
/// ```
pub fn decode_record(
    record: &Path,
    bytes: &[u8],
) -> Option<(PathBuf, String)> {
    let rest: &[u8] = bytes.strip_prefix(RECORD_HEADER)?;
    let zero: usize = rest.iter().position(|byte| return *byte == 0)?;
    let mount_point: &[u8] = &rest[..zero];
    let path_bytes: &[u8] = &rest[zero + 1..];
    if path_bytes.is_empty() {
        return None;
    }
    let name: &str = record.file_name().and_then(|found| return found.to_str())?;
    if name != format!("{:016x}", hash_of(path_bytes)) {
        return None;
    }
    let mount_text: String = String::from_utf8(mount_point.to_vec()).ok()?;
    let checkout: PathBuf = PathBuf::from(OsString::from_vec(path_bytes.to_vec()));
    return Some((checkout, mount_text));
}

/// What:
/// `pub fn record_is_older_than(record: &Path, now_seconds: i64, age_seconds: i64) -> bool` says whether the record
/// file was last written more than `age_seconds` before `now_seconds`.
/// Why:
/// A record of a disk that never comes back goes only once it was not touched for longer than the longest age the
/// pass judges by,
/// and an old staged or malformed leftover can be taken away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordIsOlderThan = (record: string, nowSeconds: number, ageSeconds: number): boolean => {
///   try { return nowSeconds - Math.floor(statSync(record).mtimeMs / 1000) > ageSeconds; } catch { return false; }
/// };
/// ```
pub fn record_is_older_than(
    record: &Path,
    now_seconds: i64,
    age_seconds: i64,
) -> bool {
    let Ok(metadata) = fs::metadata(record) else {
        return false;
    };
    let Ok(modified) = metadata.modified() else {
        return false;
    };
    let Ok(since_epoch) = modified.duration_since(UNIX_EPOCH) else {
        return false;
    };
    let Ok(modified_seconds) = i64::try_from(since_epoch.as_secs()) else {
        return false;
    };
    return now_seconds - modified_seconds > age_seconds;
}

/// What:
/// `pub fn touched_today(record: &Path, now: SystemTime) -> bool` says whether the record file was written within
/// the last day.
/// Why:
/// A record is touched at most once a day,
/// so repeated calls only read its date and write nothing,
/// and a call in a checkout remembered today asks the manager nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const touchedToday = (record: string, now: Date): boolean => { try { const age = now - statSync(record).mtime; return age >= 0 && age < 86400_000; } catch { return false; } };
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
    return age <= Duration::from_secs(TOUCH_INTERVAL_SECONDS);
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
    fs::create_dir_all(folder).map_err(|error| return format!("{}: {error}", folder.display()))?;
    let mount_point: String = mount_point_of(checkout);
    let content: Vec<u8> = encode_record(&mount_point, checkout);
    let mut staged: tempfile::NamedTempFile = tempfile::NamedTempFile::new_in(folder)
        .map_err(|error| return format!("{}: {error}", folder.display()))?;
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
        let file_type = entry
            .file_type()
            .map_err(|error| return format!("{}: {error}", record.display()))?;
        if !file_type.is_file() {
            return Err(format!("{} is not a record file", record.display()));
        }
        let bytes: Vec<u8> =
            fs::read(&record).map_err(|error| return format!("{}: {error}", record.display()))?;
        let Some((checkout, mount_point)) = decode_record(&record, &bytes) else {
            return Err(format!("{} is not a record", record.display()));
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
