//! Keeps each library's last written length and last record in the app folder.
//!
//! What:
//! the deterministic state-file name per library and own cache file,
//! its on-disk layout of a big-endian length and the last record,
//! and the verdict whether an own cache file still matches what this installation wrote.
//! Why:
//! these records live in the app folder rather than in the library,
//! so a copy or sync of the library carries no record of this installation's last write.

/// Imports the filesystem functions that read a state file and create the app folder.
use std::fs;
/// Imports the error type and kind that every fallible operation in this module returns.
use std::io;
/// Imports the borrowed path type that callers pass in.
use std::path::Path;
/// Imports the owned path type this module returns.
use std::path::PathBuf;
/// Imports the atomic replacement writer that the session file already uses for small app-folder records.
use crate::session::replace_file;

/// What:
/// `OWN_WRITE_FILE_PREFIX` starts every per-library last-write record name in the app folder.
/// Why:
/// these records sit in the same folder as the number locks and need a name no lock parser takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWN_WRITE_FILE_PREFIX = "own-write-";
/// ```
const OWN_WRITE_FILE_PREFIX: &str = "own-write-";

/// What:
/// `OWN_WRITE_FILE_SUFFIX` ends every per-library last-write record name.
/// Why:
/// the suffix says the file is this module's small binary state record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWN_WRITE_FILE_SUFFIX = ".bin";
/// ```
const OWN_WRITE_FILE_SUFFIX: &str = ".bin";

/// What:
/// `OWN_WRITE_LENGTH_BYTES` is the size of the big-endian file length at the start of a state record.
/// Why:
/// writing and reading the record use the same width,
/// so the length field cannot drift from the bytes after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWN_WRITE_LENGTH_BYTES = 8;
/// ```
const OWN_WRITE_LENGTH_BYTES: usize = 8;

/// What:
/// `FNV_OFFSET_BASIS` is the starting value of the 64-bit FNV-1a hash that names a library's state file.
/// Why:
/// FNV-1a needs no dependency and gives the same name on every run and platform for one library path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_OFFSET_BASIS = 0xcbf29ce484222325n;
/// ```
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

/// What:
/// `FNV_PRIME` is the multiplier of the 64-bit FNV-1a hash.
/// Why:
/// the standard FNV-1a prime spreads similar path names over the file-name space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_PRIME = 0x100000001b3n;
/// ```
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// What:
/// `OwnWritePosition` is the length and last record of one own cache file at its last write.
/// Why:
/// before the first write the caller compares the file on disk with this record,
/// so a changed file is treated as another device's and gets a new writer number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnWritePosition = { length: bigint; lastRecord: Uint8Array };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnWritePosition {
    /// What:
    /// `length: u64` is the file length in bytes at the last write
    /// (siblings:
    /// `usize`,
    /// which varies by platform,
    /// and `i64`,
    /// which cannot hold a huge length unsigned).
    /// Why:
    /// the comparison uses the exact byte length the file had.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// length: bigint;
    /// ```
    pub length: u64,
    /// What:
    /// `last_record: Vec<u8>` is the owned byte buffer of the last record written
    /// (siblings:
    /// `&[u8]`,
    /// a borrowed view,
    /// and `[u8; N]`,
    /// a fixed-size array).
    /// Why:
    /// the record format is not fixed by this module,
    /// so it stores any bytes the caller wrote.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lastRecord: Uint8Array;
    /// ```
    pub last_record: Vec<u8>,
}

/// What:
/// `OwnFileVerdict` says whether the own cache file still belongs to this running number.
/// Why:
/// the caller keeps its number only when the file matches what it wrote last;
/// otherwise it takes a new number and leaves the old file as another device's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnFileVerdict = "still-mine" | "take-new-number";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnFileVerdict {
    /// What:
    /// `StillMine` means the recorded length and last record match the file on disk.
    /// Why:
    /// the file is this installation's own and may be appended to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "still-mine"
    /// ```
    StillMine,
    /// What:
    /// `TakeNewNumber` means the file differs from what this installation last wrote,
    /// or exists without a recorded write.
    /// Why:
    /// appending here would mix two writers' records under one number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "take-new-number"
    /// ```
    TakeNewNumber,
}

/// What:
/// `fn fnv1a(bytes: &[u8]) -> u64` hashes bytes with the standard 64-bit FNV-1a function.
/// `&[u8]` borrows one byte slice read-only (siblings:
/// `Vec<u8>`,
/// an owned growable buffer,
/// and `[u8; N]`,
/// a fixed array).
/// Why:
/// a library path and a file name become short,
/// stable file names in the app folder without a new dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fnv1a(bytes: Uint8Array): bigint {
///   let hash = FNV_OFFSET_BASIS;
///   for (const b of bytes) { hash ^= BigInt(b); hash = (hash * FNV_PRIME) & 0xffffffffffffffffn; }
///   return hash;
/// }
/// ```
fn fnv1a(bytes: &[u8]) -> u64 {
    // What:     `let mut hash = FNV_OFFSET_BASIS;` starts the mutable 64-bit hash at the FNV basis.
    // Why:      FNV-1a mixes every byte into this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hash = FNV_OFFSET_BASIS;
    // ```
    let mut hash = FNV_OFFSET_BASIS;
    // What:     `for byte in bytes { ... }` visits each byte of the borrowed slice.
    // Why:      every byte of the path or file name must affect the key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const byte of bytes) { ... }
    // ```
    for byte in bytes {
        // What:     `hash ^= u64::from(*byte);` XORs the dereferenced byte (`*byte`, reading the borrowed value) widened to 64 bits into the hash.
        // Why:      XOR is the first half of FNV-1a's per-byte mix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hash ^= BigInt(byte);
        // ```
        hash ^= u64::from(*byte);
        // What:     `hash = hash.wrapping_mul(FNV_PRIME);` multiplies modulo 2^64, wrapping overflow instead of panicking.
        // Why:      the wrap is part of FNV-1a's definition and keeps the hash a fixed width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hash = BigInt.asUintN(64, hash * FNV_PRIME);
        // ```
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    // What:     `return hash;` returns the completed 64-bit hash.
    // Why:      the caller formats it as sixteen hex digits in a file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hash;
    // ```
    return hash;
}

/// What:
/// `pub fn own_write_state_path(app_folder: &Path, library_root: &Path, own_file_name: &str) -> PathBuf`
/// names the app-folder file that keeps one library's last written length and last record.
/// `library_root` borrows the library folder;
/// `own_file_name` borrows the name of the app's own cache file in that library
/// (siblings:
/// `String`,
/// an owned name,
/// and `&Path`,
/// a path with separators).
/// Why:
/// the record must live in the app folder,
/// not in the library a sync or copy can carry to another computer,
/// and each library and each of its own files needs its own record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownWriteStatePath(appFolder: string, libraryRoot: string, ownFileName: string): string {
///   return join(appFolder, `own-write-${fnv1a(libraryRoot)}-${fnv1a(ownFileName)}.bin`);
/// }
/// ```
pub fn own_write_state_path(
    app_folder: &Path,
    library_root: &Path,
    own_file_name: &str,
) -> PathBuf {
    // What:     `match fs::canonicalize(library_root)` takes the real library path when it exists,
    //           and the given path as it is when canonicalization fails.
    // Why:      a relative and an absolute spelling of one library must share one state file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = existsSync(libraryRoot) ? realpathSync(libraryRoot) : libraryRoot;
    // ```
    let resolved = match fs::canonicalize(library_root) {
        Ok(real_path) => real_path,
        Err(_) => library_root.to_path_buf(),
    };
    // What:     `let library_key = fnv1a(resolved.as_os_str().as_encoded_bytes());` hashes the library path's bytes.
    // `.as_encoded_bytes()` gives a consistent byte view of an OS path string (siblings: `.to_str()`, which drops non-UTF-8, and `.display()`, which is for people).
    // Why:      the path becomes a short file-name component that keeps any non-UTF-8 name distinct.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const libraryKey = fnv1a(encodePath(resolved));
    // ```
    let library_key = fnv1a(resolved.as_os_str().as_encoded_bytes());
    // What:     `let file_key = fnv1a(own_file_name.as_bytes());` hashes the own cache file's name.
    // Why:      the facts file and the listening-state file of one library need separate last-write records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileKey = fnv1a(new TextEncoder().encode(ownFileName));
    // ```
    let file_key = fnv1a(own_file_name.as_bytes());
    // What:     `return app_folder.join(format!("..."));` builds `<app-folder>/own-write-<library>-<file>.bin`.
    // Why:      the exact deterministic name lets the caller find the record without listing the app folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(appFolder, `own-write-${libraryKey}-${fileKey}.bin`);
    // ```
    return app_folder.join(format!(
        "{OWN_WRITE_FILE_PREFIX}{library_key:016x}-{file_key:016x}{OWN_WRITE_FILE_SUFFIX}"
    ));
}

/// What:
/// `pub fn load_own_write_position(app_folder: &Path, library_root: &Path, own_file_name: &str) -> io::Result<Option<OwnWritePosition>>`
/// reads the recorded length and last record,
/// or `None` when the installation never recorded one.
/// Why:
/// the caller compares these two values with its own cache file before the first write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadOwnWritePosition(appFolder: string, libraryRoot: string, ownFileName: string): OwnWritePosition | null {
///   const bytes = readFileMaybe(ownWriteStatePath(appFolder, libraryRoot, ownFileName));
///   if (!bytes) return null;
///   return { length: readBigUint64BE(bytes, 0), lastRecord: bytes.subarray(8) };
/// }
/// ```
pub fn load_own_write_position(
    app_folder: &Path,
    library_root: &Path,
    own_file_name: &str,
) -> io::Result<Option<OwnWritePosition>> {
    // What:     `let path = own_write_state_path(...);` names the library's state file in the app folder.
    // Why:      reading uses the same deterministic place storing did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = ownWriteStatePath(appFolder, libraryRoot, ownFileName);
    // ```
    let path = own_write_state_path(app_folder, library_root, own_file_name);
    // What:     `let bytes = match fs::read(&path) { ... }` reads the whole record, answering `Ok(None)` when absent and returning other read errors.
    // Why:      an installation that has not written this file yet has no recorded position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes;
    // try { bytes = readFileSync(path); } catch (e) { if (e.code === "ENOENT") return null; throw e; }
    // ```
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    // What:     `if bytes.len() < OWN_WRITE_LENGTH_BYTES { return Err(...); }` refuses a truncated state record with an invalid-data error.
    // Why:      a state file too short to hold its length field cannot answer the comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length < OWN_WRITE_LENGTH_BYTES) throw new Error("state file is too short");
    // ```
    if bytes.len() < OWN_WRITE_LENGTH_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "the recorded write file {} is shorter than its length field",
                path.display()
            ),
        ));
    }
    // What:     `let mut length_bytes = [0u8; OWN_WRITE_LENGTH_BYTES];` makes a stack array of eight zero bytes to hold the length field.
    // Why:      `u64::from_be_bytes` takes a fixed `[u8; 8]` array rather than a slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lengthBytes = new Uint8Array(8);
    // ```
    let mut length_bytes = [0u8; OWN_WRITE_LENGTH_BYTES];
    // What:     `length_bytes.copy_from_slice(&bytes[..OWN_WRITE_LENGTH_BYTES]);` copies the first eight bytes into that array.
    // Why:      those are the big-endian length the store wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lengthBytes.set(bytes.subarray(0, 8));
    // ```
    length_bytes.copy_from_slice(&bytes[..OWN_WRITE_LENGTH_BYTES]);
    // What:     `let length = u64::from_be_bytes(length_bytes);` decodes the eight bytes as an unsigned 64-bit length.
    // Why:      the comparison uses the exact byte count as written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = readBigUint64BE(lengthBytes, 0);
    // ```
    let length = u64::from_be_bytes(length_bytes);
    // What:     `let last_record = bytes[OWN_WRITE_LENGTH_BYTES..].to_vec();` copies every byte after the length into an owned vector.
    // Why:      the stored last record can be any length the caller wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastRecord = bytes.subarray(8);
    // ```
    let last_record = bytes[OWN_WRITE_LENGTH_BYTES..].to_vec();
    // What:     `return Ok(Some(OwnWritePosition { length, last_record }));` returns the present recorded position.
    // Why:      the caller can compare it with its file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { length, lastRecord };
    // ```
    return Ok(Some(OwnWritePosition {
        length,
        last_record,
    }));
}

/// What:
/// `pub fn store_own_write_position(app_folder: &Path, library_root: &Path, own_file_name: &str, position: &OwnWritePosition) -> io::Result<()>`
/// writes the recorded length and last record atomically into the library's state file in the app folder.
/// Why:
/// after each write the caller records what it wrote so the next first write can notice a different file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storeOwnWritePosition(appFolder: string, libraryRoot: string, ownFileName: string, position: OwnWritePosition): void {
///   const path = ownWriteStatePath(appFolder, libraryRoot, ownFileName);
///   mkdirSync(dirname(path), { recursive: true });
///   writeFileAtomic(path, concat(bigUint64BE(position.length), position.lastRecord));
/// }
/// ```
pub fn store_own_write_position(
    app_folder: &Path,
    library_root: &Path,
    own_file_name: &str,
    position: &OwnWritePosition,
) -> io::Result<()> {
    // What:     `let path = own_write_state_path(...);` names the state file for this library and own cache file.
    // Why:      storing writes the same place loading reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = ownWriteStatePath(appFolder, libraryRoot, ownFileName);
    // ```
    let path = own_write_state_path(app_folder, library_root, own_file_name);
    // What:     `if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }` makes the app folder when absent.
    // Why:      the first save may run before the folder was made for any other reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(dirname(path), { recursive: true });
    // ```
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    // What:     `let mut bytes = Vec::with_capacity(OWN_WRITE_LENGTH_BYTES + position.last_record.len());` reserves the record bytes in one owned buffer.
    // Why:      the length field and last record are written together as one complete new file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new Uint8Array(8 + position.lastRecord.length);
    // ```
    let mut bytes = Vec::with_capacity(OWN_WRITE_LENGTH_BYTES + position.last_record.len());
    // What:     `bytes.extend_from_slice(&position.length.to_be_bytes());` appends the length's eight big-endian bytes.
    // Why:      the loader decodes exactly these bytes as the length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes.set(bigUint64ToBytesBE(position.length), 0);
    // ```
    bytes.extend_from_slice(&position.length.to_be_bytes());
    // What:     `bytes.extend_from_slice(&position.last_record);` appends the last record's raw bytes after the length.
    // Why:      the loader returns these bytes unchanged for the comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes.set(position.lastRecord, 8);
    // ```
    bytes.extend_from_slice(&position.last_record);
    // What:     `return replace_file(&path, &bytes);` replaces the state file whole through the existing atomic writer.
    // Why:      a killed save leaves either the old or the new record, never a half record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileAtomic(path, bytes);
    // ```
    return replace_file(&path, &bytes);
}

/// What:
/// `pub fn own_file_verdict(recorded: Option<&OwnWritePosition>, file_length: u64, last_record: &[u8]) -> OwnFileVerdict`
/// says `StillMine` when the file's length and last record match what this installation recorded,
/// else `TakeNewNumber`.
/// Why:
/// this is the decision before the first write that catches a copied or synced file changed by another writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownFileVerdict(recorded: OwnWritePosition | null, fileLength: bigint, lastRecord: Uint8Array): OwnFileVerdict {
///   if (recorded) return recorded.length === fileLength && bytesEqual(recorded.lastRecord, lastRecord) ? "still-mine" : "take-new-number";
///   return fileLength === 0 && lastRecord.length === 0 ? "still-mine" : "take-new-number";
/// }
/// ```
pub fn own_file_verdict(
    recorded: Option<&OwnWritePosition>,
    file_length: u64,
    last_record: &[u8],
) -> OwnFileVerdict {
    // What:     `return match recorded { ... };` compares the optional recorded position with the observed file:
    //           a matching recorded position is still mine,
    //           any other recorded position differs and takes a new number,
    //           no record with an empty file is a first write,
    //           and no record with a nonempty file belongs to someone else.
    // Why:      both the length and the last record must match,
    //           and a fresh installation's absent cache file may be created under its first number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (recorded) return recorded.length === fileLength && equalBytes(recorded.lastRecord, lastRecord) ? StillMine : TakeNewNumber;
    // return fileLength === 0 && lastRecord.length === 0 ? StillMine : TakeNewNumber;
    // ```
    return match recorded {
        Some(position)
            if position.length == file_length && position.last_record.as_slice() == last_record =>
        {
            OwnFileVerdict::StillMine
        }
        Some(_) => OwnFileVerdict::TakeNewNumber,
        None if file_length == 0 && last_record.is_empty() => OwnFileVerdict::StillMine,
        None => OwnFileVerdict::TakeNewNumber,
    };
}
