//! What:
//! The content and age of one remembered checkout record file:
//! its header,
//! the mount point and checkout path it holds,
//! and the hash that names it.
//! Why:
//! Keeping the format beside the mount lookup lets the reader and the pass compare a record's fields
//! without knowing how its file is written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function encodeRecord(mountPoint: string, checkout: string): Uint8Array
//! export function decodeRecord(record: string, bytes: Uint8Array): [string, string] | undefined
//! ```

/// Import the owned operating-system text type for a recorded path.
use std::ffi::OsString;
/// Import the file calls that read the mount table and the record's time.
use std::fs;
/// Import the byte form of a Unix path for the record content.
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the wall clock the age of a record is counted with.
use std::time::UNIX_EPOCH;

/// Import the mount table reader and the mount covering one path.
use crate::mountinfo::{
    MountEntry,
    covering_mount,
    parse_mountinfo,
};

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
/// `pub fn record_name_of_bytes(bytes: &[u8]) -> String` is the sixteen lowercase hexadecimal digits a checkout
/// path's record file is named by.
/// Why:
/// `record_file_of` and `decode_record` must spell the same name,
/// so a record whose content belongs to another checkout is not read as this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const recordNameOfBytes = (bytes: Uint8Array): string => hashOf(bytes).toString(16).padStart(16, '0');
/// ```
pub fn record_name_of_bytes(bytes: &[u8]) -> String {
    return format!("{:016x}", hash_of(bytes));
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
    if name != record_name_of_bytes(path_bytes) {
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
