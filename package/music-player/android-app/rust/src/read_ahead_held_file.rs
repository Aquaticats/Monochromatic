//! The bytes a held file already has,
//! found again from a second open of the same file,
//! and the probe inputs an estimate reads from them.
//!
//! The playing file and the track that follows are held in memory.
//! An estimate or a measuring thread opens the same file again through its own descriptor.
//! This module matches that descriptor with the held file by device,
//! inode,
//! size and modification time,
//! so the second reader takes the held bytes instead of asking the drive for them again.
//! A changed file has another size or time and is not matched.

/// Import the open file type whose metadata names its identity.
/// What:
///     `File` is an open handle to a file;
///     its sibling `Path` names a file without opening it.
/// Why:
///     The service and the engine both hold an open file,
///     and the operating system's own metadata tells whether they are the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::fs::File;
/// Import the device and inode accessors of a file's metadata:
/// What:
///     `MetadataExt` adds Unix's `dev()` and `ino()` to `std::fs::Metadata`;
///     its sibling `std::os::windows::fs::MetadataExt` carries the Windows fields.
/// Why:
///     A path can be renamed or a provider can hand out another descriptor,
///     and device plus inode names the open file itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: stats.dev and stats.ino from fs.stat
/// ```
use std::os::unix::fs::MetadataExt;
/// Import the read,
/// seek and seek-origin interfaces.
/// What:
///     `Read` hands bytes over,
///     `Seek` moves the place in a file,
///     and `SeekFrom` says from where;
///     their siblings are `BufRead` and `std::io::Cursor`.
/// Why:
///     Reading a held file uses the reader the crate gives,
///     and the probe prefix re-seeks to the four bytes behind an ID3 tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from "node:stream";
/// ```
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// Import the lock and its poison answer.
/// What:
///     `Mutex<T>` lets one thread at a time look at a `T`,
///     and `PoisonError` is the value a lock returns after a thread died holding it;
///     their siblings are `RwLock` and `Cell`.
/// Why:
///     The list of held files is shared by the engine and the service's threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, so no lock is written
/// ```
use std::sync::{
    Mutex,
    PoisonError,
};
/// Import the held file,
/// its reader,
/// its size-and-time stamp and its non-owning pointer.
/// What:
///     `HeldFile` is the file in memory,
///     `HeldReader` has a place of its own in it,
///     `Stamp` is its size and modification time,
///     and `WeakHeldFile` points at it without keeping it alive;
///     siblings are `Arc`,
/// `Vec` and the held crate's own `Drive`.
/// Why:
///     The list must not be the reason a file stays held,
///     and the estimate reads the file's bytes through a reader of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HeldFile, HeldReader, Stamp, WeakHeldFile } from "monochromatic-file-read-ahead";
/// ```
use monochromatic_file_read_ahead::{
    HeldFile,
    HeldReader,
    Stamp,
    WeakHeldFile,
};
/// Import the shared probe inputs and the reader interface.
/// What:
///     `probe_inputs_from_bytes` turns whole bytes into provenance and bones,
///     `ReadAt` is a file read at chosen offsets,
///     `Policy` holds the shipped seed count,
///     and `TrackProvenance` names the probe bucket;
///     siblings are `probe_inputs_from_file` and `std::io::Read`.
/// Why:
///     A file that is not held is still read whole as before,
///     and a held file gives the same provenance from its first pieces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { probeInputsFromBytes, type Policy, type ReadAt, TrackProvenance } from "truepeak-core";
/// ```
use truepeak_core::{
    Policy,
    ReadAt,
    TrackProvenance,
    probe_inputs_from_bytes,
};

/// The identity of one open file:
/// its device,
/// its inode,
/// and the size and modification time it had when it was opened.
/// What:
///     A record with three fields;
///     `u64` is the unsigned whole number the system gives for device and inode
///     (its siblings `u32` and `i32` can be too narrow for an inode);
///     `Stamp` carries the size and time the held crate already uses.
/// Why:
///     Matching all four means the second descriptor names the same unchanged file,
///     so a replaced or edited file cannot give a level under the wrong song.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileIdentity = { device: bigint; inode: bigint; stamp: { size: bigint; modifiedNanos: bigint } };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FileIdentity {
    /// The device number of the file.
    device: u64,
    /// The inode number of the file on that device.
    inode: u64,
    /// The size and modification time the file had.
    stamp: Stamp,
}

/// Reading an identity from an open file.
impl FileIdentity {
    /// The identity of `file`,
    /// or nothing when the system does not give its metadata.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function ofFile(file: FileHandle): FileIdentity | undefined {
    ///   try { const m = statSync(file); return { device: m.dev, inode: m.ino, stamp: stampOf(m) }; }
    ///   catch { return undefined; }
    /// }
    /// ```
    pub(crate) fn of_file(file: &File) -> Option<Self> {
        // What:     `file.metadata().ok()?` asks the system about the open file and leaves with
        //           `None` when it cannot answer.
        // Why:      A descriptor whose metadata cannot be read cannot name an unchanged file.
        // Gotcha:   The helper's `?` returns `None` from `of_file`, not from the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const metadata = tryMetadata(file); if (metadata === undefined) return undefined;
        // ```
        let metadata = file.metadata().ok()?;
        // What:     `Some(Self { ... })` builds the identity and wraps it as "there is one";
        //           `Stamp::of(&metadata)` takes the size and time from the metadata.
        // Why:      The caller can compare this identity with the one listed for a held file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { device: metadata.dev, inode: metadata.ino, stamp: Stamp.of(metadata) };
        // ```
        return Some(Self {
            device: metadata.dev(),
            inode: metadata.ino(),
            stamp: Stamp::of(&metadata),
        });
    }
}

/// One held file listed under the identity of the descriptor it was opened from.
struct ListedHeld {
    /// The file's device,
    /// inode,
    /// size and time.
    identity: FileIdentity,
    /// The held file itself,
    /// weak so the list keeps nothing alive.
    file: WeakHeldFile,
}

/// Whether the held file of `entry` is still held by somebody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryIsStillHeld(entry: ListedHeld): boolean { return entry.file.deref() !== undefined; }
/// ```
fn entry_is_still_held(entry: &ListedHeld) -> bool {
    // What:     `entry.file.upgrade().is_some()` is true when the weak pointer still finds the file.
    // Why:      A dropped held file must not stay listed and later match another file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return entry.file.deref() !== undefined;
    // ```
    return entry.file.upgrade().is_some();
}

/// The held files this process has started,
/// shared by the engine and the service's threads.
static LISTED: Mutex<Vec<ListedHeld>> = Mutex::new(Vec::new());

/// Lists `file` under `identity`,
/// forgetting entries nobody holds any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function register(identity: FileIdentity | undefined, file: HeldFile): void {
///   if (identity === undefined) return;
///   listed = listed.filter((entry) => entry.file.upgrade() !== undefined);
///   listed.push({ identity, file: new WeakRef(file) });
/// }
/// ```
pub(crate) fn register(
    identity: Option<FileIdentity>,
    file: &HeldFile,
) {
    // What:     `let Some(found_identity) = identity else { return; };` names the present identity
    //           and returns early when there is none.
    // Why:      A test drive or a fake drive has no open file to identify.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (identity === undefined) return;
    // ```
    let Some(found_identity) = identity else {
        return;
    };
    // What:     `LISTED.lock()` takes the list for this thread alone;
    //           `.unwrap_or_else(PoisonError::into_inner)` takes it anyway when an earlier
    //           holder died.
    // Why:      Several threads look up and register held files at the same time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = listedLock.take();
    // ```
    let mut listed = LISTED.lock().unwrap_or_else(PoisonError::into_inner);
    // What:     `listed.retain(entry_is_still_held)` keeps the entries whose weak pointer still
    //           finds a file.
    // Why:      A dropped held file must not stay listed and later match another file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // listed = listed.filter(entryIsStillHeld);
    // ```
    listed.retain(entry_is_still_held);
    // What:     `listed.push(ListedHeld { ... })` adds the pair of identity and
    //           `file.downgrade()` (a non-owning pointer to the held file).
    // Why:      A later reader of the same open file can find these held bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // listed.push({ identity, file: new WeakRef(file) });
    // ```
    listed.push(ListedHeld {
        identity: found_identity,
        file: file.downgrade(),
    });
}

/// The held file of the same unchanged open file as `file`,
/// when one is still held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinedForFile(file: FileHandle): HeldFile | undefined {
///   const identity = FileIdentity.ofFile(file); if (!identity) return undefined;
///   for (const entry of listed.toReversed()) {
///     if (equal(entry.identity, identity)) {
///       const held = entry.file.deref();
///       if (held && !held.isSpent() && held.stamp() === identity.stamp) return held;
///     }
///   }
///   return undefined;
/// }
/// ```
pub(crate) fn joined_for_file(file: &File) -> Option<HeldFile> {
    // What:     `FileIdentity::of_file(file)?` gets the identity and leaves with `None` when the
    //           system gives no metadata.
    // Why:      There is nothing to match without device, inode, size and time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identity = FileIdentity.ofFile(file); if (identity === undefined) return undefined;
    // ```
    let identity = FileIdentity::of_file(file)?;
    // What:     `LISTED.lock()` borrows the shared list for this lookup.
    // Why:      Another thread may register or prune entries at the same time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = listedLock.take();
    // ```
    let listed = LISTED.lock().unwrap_or_else(PoisonError::into_inner);
    // What:     `for entry in listed.iter().rev()` walks the newest entry first.
    // Why:      If two held copies of one file exist, the newest is the one the engine started last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of listed.toReversed()) {
    // ```
    for entry in listed.iter().rev() {
        if entry.identity != identity {
            continue;
        }
        // What:     `let Some(held) = entry.file.upgrade() else { continue; };` gets a strong
        //           pointer to the held file or moves to the next entry.
        // Why:      A weak pointer whose file was dropped cannot give bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = entry.file.deref(); if (held === undefined) continue;
        // ```
        let Some(held) = entry.file.upgrade() else {
            continue;
        };
        if held.is_spent() {
            continue;
        }
        // What:     `if let Some(stamp) = held.stamp() && stamp != identity.stamp { continue; }`
        //           rejects a held file that was opened with another size or time;
        //           a held file not yet opened has no stamp and still matches its descriptor.
        // Why:      A file changed between the two opens must not give the old held bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stamp = held.stamp(); if (stamp !== undefined && !equal(stamp, identity.stamp)) continue;
        // ```
        if let Some(stamp) = held.stamp()
            && stamp != identity.stamp
        {
            continue;
        }
        // What:     `Some(held)` is the present answer of `Option<HeldFile>`.
        // Why:      The caller can read these held bytes instead of the drive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return held;
        // ```
        return Some(held);
    }
    // What:     `None` is the empty answer of `Option<HeldFile>`.
    // Why:      No held file matches this open file, so the caller reads its descriptor as before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// The probe inputs of a file's bytes:
/// from `held` when the engine holds the file,
/// else read whole through `reader` as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeInputsFromReader(reader: ReadAt, held: HeldFile | undefined, policy: Policy) {
///   if (held !== undefined) return probeInputsFromHeld(held, policy);
///   return probeInputsFromWholeReader(reader, policy);
/// }
/// ```
pub(crate) fn probe_inputs_from_reader(
    reader: &dyn ReadAt,
    held: Option<&HeldFile>,
    policy: &Policy,
) -> (TrackProvenance, Option<Vec<usize>>) {
    // What:     `if let Some(held_file) = held` runs the held-file branch only when the engine holds
    //           this file.
    // Why:      The estimate then reads the bytes the engine already has or is reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (held !== undefined) return probeInputsFromHeld(held, policy);
    // ```
    if let Some(held_file) = held {
        return probe_inputs_from_held(held_file, policy);
    }
    // What:     `usize::try_from(reader.size())` converts the file size to the memory-size type,
    //           which the sibling `u64` does not fit into a vector on every target.
    // Why:      A whole buffer of the file's bytes is allocated for the fallback read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = Number(reader.size());
    // ```
    let length = match usize::try_from(reader.size()) {
        Ok(length) => length,
        Err(_) => {
            tracing::warn!("file too large for probe inputs; using bare bucket");
            // What:     `(TrackProvenance::unknown(), None)` is the bare bucket with no bones.
            // Why:      The degradation contract turns a failure into the safest bucket.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [TrackProvenance.unknown(), undefined];
            // ```
            return (TrackProvenance::unknown(), None);
        }
    };
    // What:     `vec![0_u8; length]` allocates a zeroed growable byte array of the file's length.
    // Why:      The whole file is read into it, as the path reader does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new Uint8Array(length);
    // ```
    let mut bytes: Vec<u8> = vec![0_u8; length];
    let mut offset: usize = 0;
    while offset < length {
        // What:     `(length - offset).min(64 * 1024)` takes the smaller of the remaining bytes and
        //           one 64 KiB chunk.
        // Why:      A single read stays small for the descriptor and the provider.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chunk = Math.min(length - offset, 65536);
        // ```
        let chunk = (length - offset).min(64 * 1024);
        // What:     `reader.read_at(offset as u64, &mut bytes[offset..offset + chunk])` reads that
        //           chunk into the slice; `&mut bytes[..]` lends the array for writing.
        // Why:      The content-ID reader fills the buffer one bounded chunk at a time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // reader.readAt(offset, bytes.subarray(offset, offset + chunk));
        // ```
        if let Err(error) = reader.read_at(offset as u64, &mut bytes[offset..offset + chunk]) {
            tracing::warn!(cause = %error, "could not read fd for probe inputs; using bare bucket");
            return (TrackProvenance::unknown(), None);
        }
        offset += chunk;
    }
    // What:     `probe_inputs_from_bytes(&bytes, policy)` sniffs and walks the whole bytes through
    //           the shared parser; `&bytes` lends them read-only.
    // Why:      A file the engine does not hold keeps the exact inputs it gave before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return probeInputsFromBytes(bytes, policy);
    // ```
    return probe_inputs_from_bytes(&bytes, policy);
}

/// The probe inputs of a held file,
/// read from its first pieces and never waiting for the whole file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeInputsFromHeld(held: HeldFile, policy: Policy) {
///   const reader = held.reader();
///   const total = reader.size();
///   ...
/// }
/// ```
fn probe_inputs_from_held(
    held: &HeldFile,
    policy: &Policy,
) -> (TrackProvenance, Option<Vec<usize>>) {
    // What:     `held.reader()` makes a reader with its own place,
    //           not the leading one the decoder reads through.
    // Why:      The estimate's place must not move the playing decoder's place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = held.reader();
    // ```
    let mut reader: HeldReader = held.reader();
    // What:     `reader.size()` answers the file's length once its reading thread opened it,
    //           waiting only for the open and not for the bytes.
    // Why:      The sniff needs the length to know whether 4 or 14 bytes and an ID3 offset exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const total = reader.size();
    // ```
    let total = match reader.size() {
        Ok(total) => total,
        Err(error) => {
            tracing::warn!(cause = %error, "could not ask the held file its size; using the bare bucket");
            return (TrackProvenance::unknown(), None);
        }
    };
    // What:     `if total < 4` checks for fewer bytes than the magic the sniffer looks at.
    // Why:      A shorter file cannot start with `fLaC` or `ID3` to the sniffer's rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (total < 4n) return [TrackProvenance.unknown(), undefined];
    // ```
    if total < 4 {
        return (TrackProvenance::unknown(), None);
    }
    // What:     `let mut start = [0_u8; 4]` is a fixed four-byte array on the stack,
    //           and `read_exact(&mut start)` fills all four through a mutable borrow.
    // Why:      Four bytes are enough to recognise `fLaC` and to see an `ID3` tag's first three.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = new Uint8Array(4); reader.readExact(start);
    // ```
    let mut start = [0_u8; 4];
    if let Err(error) = reader.read_exact(&mut start) {
        tracing::warn!(cause = %error, "could not read the held file's start; using the bare bucket");
        return (TrackProvenance::unknown(), None);
    }
    // What:     `if &start == b"fLaC"` compares the borrowed four bytes with the FLAC magic;
    //           `&start` lends the array, and `b"fLaC"` is a four-byte literal.
    // Why:      A FLAC file at its start is lossless.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytesEqual(start, new Uint8Array([102, 76, 97, 67]))) return flacInputs(held, reader, policy);
    // ```
    if &start == b"fLaC" {
        return flac_inputs(held, reader, policy);
    }
    // What:     `if &start[..3] != b"ID3"` compares the first three borrowed bytes with an ID3 tag's
    //           magic and returns the uninformed inputs when they differ.
    // Why:      MP3 and Opus files are not FLAC and need no more than these four bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!bytesEqual(start.subarray(0, 3), new Uint8Array([73, 68, 51]))) {
    //   return [TrackProvenance.unknown(), undefined];
    // }
    // ```
    if &start[..3] != b"ID3" {
        return (TrackProvenance::unknown(), None);
    }
    // What:     `if total < 14` mirrors the whole-bytes sniffer, which enters its ID3 branch only
    //           when at least 14 bytes exist.
    // Why:      A shorter tag cannot be checked the way the whole-file result checks it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (total < 14n) return [TrackProvenance.unknown(), undefined];
    // ```
    if total < 14 {
        return (TrackProvenance::unknown(), None);
    }
    // What:     `let mut header_rest = [0_u8; 6]` holds bytes 4 to 9 of the ID3 header,
    //           and `read_exact` fills all six.
    // Why:      The footer flag is byte 5 and the syncsafe tag size is bytes 6 to 9.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const headerRest = new Uint8Array(6); reader.readExact(headerRest);
    // ```
    let mut header_rest = [0_u8; 6];
    if let Err(error) = reader.read_exact(&mut header_rest) {
        tracing::warn!(cause = %error, "could not read the held file's ID3 header; using the bare bucket");
        return (TrackProvenance::unknown(), None);
    }
    // What:     `if header_rest[1] & 0x10 != 0 { 10_u64 } else { 0_u64 }` is a conditional
    //           expression choosing the ten-byte footer length when its flag is set;
    //           `0x10` is the footer-present bit of the ID3 header's flags byte.
    // Why:      The bytes after the tag start past any footer the tag says it has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const footer = (headerRest[1] & 0x10) !== 0 ? 10n : 0n;
    // ```
    let footer: u64 = if header_rest[1] & 0x10 != 0 {
        10
    } else {
        0
    };
    // What:     `tag_size` is four syncsafe seven-bit bytes shifted and OR-ed together;
    //           `u64::from` widens each byte, `<<` shifts, and `|` joins bits.
    // Why:      The ID3 tag's length says where the bytes after it start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tagSize = (BigInt(headerRest[2] & 0x7f) << 21n) | (BigInt(headerRest[3] & 0x7f) << 14n)
    //   | (BigInt(headerRest[4] & 0x7f) << 7n) | BigInt(headerRest[5] & 0x7f);
    // ```
    let tag_size: u64 = (u64::from(header_rest[2] & 0x7f) << 21)
        | (u64::from(header_rest[3] & 0x7f) << 14)
        | (u64::from(header_rest[4] & 0x7f) << 7)
        | u64::from(header_rest[5] & 0x7f);
    // What:     `offset` is ten header bytes plus the tag's bytes plus its footer's bytes.
    // Why:      That is where the whole-bytes sniffer looks for the FLAC magic behind an ID3 tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const offset = 10n + tagSize + footer;
    // ```
    let offset: u64 = 10 + tag_size + footer;
    // What:     `if total < offset + 4` checks that four bytes exist at that place.
    // Why:      A shorter file has no magic there, as the whole-bytes sniffer answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (total < offset + 4n) return [TrackProvenance.unknown(), undefined];
    // ```
    if total < offset + 4 {
        return (TrackProvenance::unknown(), None);
    }
    // What:     `reader.seek(SeekFrom::Start(offset))` moves this reader's place to `offset`.
    // Why:      Only the four bytes after the tag are needed, not the tag's body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reader.seek(offset);
    // ```
    if let Err(error) = reader.seek(SeekFrom::Start(offset)) {
        tracing::warn!(cause = %error, "could not seek past the held file's ID3 tag; using the bare bucket");
        return (TrackProvenance::unknown(), None);
    }
    // What:     `let mut magic = [0_u8; 4]` holds the four bytes at the offset and `read_exact`
    //           fills them.
    // Why:      They say whether an ID3-prefixed file is FLAC.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const magic = new Uint8Array(4); reader.readExact(magic);
    // ```
    let mut magic = [0_u8; 4];
    if let Err(error) = reader.read_exact(&mut magic) {
        tracing::warn!(cause = %error, "could not read behind the held file's ID3 tag; using the bare bucket");
        return (TrackProvenance::unknown(), None);
    }
    if &magic == b"fLaC" {
        return flac_inputs(held, reader, policy);
    }
    return (TrackProvenance::unknown(), None);
}

/// The probe inputs of a held file that starts with `fLaC`:
/// everything it holds when the whole file is already in memory,
/// else the lossless bucket without bones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flacInputs(held: HeldFile, reader: HeldReader, policy: Policy) {
///   if (!held.isWhole()) return [losslessWithoutBones(), undefined];
///   reader.seek(0); const bytes = reader.readToEnd();
///   return probeInputsFromBytes(bytes, policy);
/// }
/// ```
fn flac_inputs(
    held: &HeldFile,
    mut reader: HeldReader,
    policy: &Policy,
) -> (TrackProvenance, Option<Vec<usize>>) {
    // What:     `if held.is_whole()` asks whether every byte of the held file is in memory now.
    // Why:      Walking bones over whole bytes from memory takes no drive wait and keeps the
    //           whole-file numbers; a file still being read uses the plain lossless bucket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!held.isWhole()) {
    //   return [{ lossless: true, storeTagged: false, youTubeTagged: false }, undefined];
    // }
    // ```
    if !held.is_whole() {
        tracing::debug!("held FLAC is not whole yet; its estimate uses the plain lossless dial without bones");
        return lossless_without_bones();
    }
    // What:     `reader.seek(SeekFrom::Start(0))` moves the reader back to the file's first byte.
    // Why:      The whole-bytes parser expects the file from its start, also after an ID3 seek.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reader.seek(0);
    // ```
    if let Err(error) = reader.seek(SeekFrom::Start(0)) {
        tracing::warn!(cause = %error, "could not rewind the held FLAC; using the plain lossless dial");
        return lossless_without_bones();
    }
    // What:     `let mut bytes = Vec::new()` is an empty growable byte array,
    //           and `reader.read_to_end(&mut bytes).map(drop)` reads all remaining bytes into it
    //           and forgets the count.
    // Why:      The parser takes one slice of the whole file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: number[] = []; reader.readToEnd(bytes);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    if let Err(error) = reader.read_to_end(&mut bytes).map(drop) {
        tracing::warn!(cause = %error, "could not read the whole held FLAC; using the plain lossless dial");
        return lossless_without_bones();
    }
    // What:     `probe_inputs_from_bytes(&bytes, policy)` returns the shared parser's provenance
    //           and bones; `&bytes` lends the array read-only.
    // Why:      A whole held file gives exactly the numbers a whole file read from the drive does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return probeInputsFromBytes(bytes, policy);
    // ```
    return probe_inputs_from_bytes(&bytes, policy);
}

/// The lossless provenance with no bones seeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function losslessWithoutBones(): [TrackProvenance, undefined] {
///   return [{ lossless: true, storeTagged: false, youTubeTagged: false }, undefined];
/// }
/// ```
fn lossless_without_bones() -> (TrackProvenance, Option<Vec<usize>>) {
    // What:     `TrackProvenance { lossless: true, ..TrackProvenance::unknown() }` builds the
    //           record with `lossless` true and every other field from the unknown value;
    //           `..` is Rust's struct-update syntax.
    // Why:      A FLAC file is lossless even when its bones profile was not walked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [{ ...TrackProvenance.unknown(), lossless: true }, undefined];
    // ```
    return (
        TrackProvenance {
            lossless: true,
            ..TrackProvenance::unknown()
        },
        None,
    );
}

/// Tests of finding a held file and the probe inputs it gives.
#[cfg(test)]
#[path = "read_ahead_held_file_tests.rs"]
mod tests;
