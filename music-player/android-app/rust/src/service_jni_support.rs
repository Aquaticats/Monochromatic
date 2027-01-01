//! Shared helpers for the true-peak service JNI entry points.
//!
//! The helpers turn JNI metadata into cache entries,
//!  adapt an Android file descriptor to the shared `ReadAt` trait,
//!  and resolve one track's gain through the encrypted cache.

/// Import the held file type.
/// What:
///     `HeldFile` is a file in memory that the engine reads ahead;
///     its sibling `HeldReader` has a place of its own in it.
/// Why:
///     A descriptor adapter keeps the held file of the same open file,
///     so its reads take the held bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HeldFile } from "monochromatic-file-read-ahead";
/// ```
use monochromatic_file_read_ahead::HeldFile;
/// Import `File` for the owned duplicate of a borrowed Android file descriptor.
use std::fs::File;
/// Import I/O result and error types,
/// the reading and seeking interfaces,
/// and where a seek counts from.
/// What:
///     `io::Result` is Rust's work-or-error answer;
///     `Read` hands bytes over,
///     `Seek` moves the place,
///     `SeekFrom` says from where.
///     Their siblings are `std::io::Error` and `BufRead`.
/// Why:
///     The descriptor adapter reads at offsets,
///     and a held reader is moved to an offset before a read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from "node:stream";
/// ```
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};
/// Import Unix raw and borrowed descriptor types for safe duplication.
use std::os::fd::{
    BorrowedFd,
    RawFd,
};
/// Import positional-read helpers for the owned descriptor.
use std::os::unix::fs::FileExt;

/// Import JNI helpers for reading Java strings through a borrowed environment.
use crate::jni_call::{
    ReadJavaString,
    run_with_env,
};
/// Import the service actor handle.
use crate::service::TruePeakService;
/// Import the Android decoder opener and shared true-peak resolvers.
use crate::{
    decode,
    truepeak,
};
/// Import the JNI environment wrapper used by the metadata reader.
use jni::EnvUnowned;
/// Import the JNI string wrapper used by the metadata reader.
use jni::objects::JString;
/// Import the JNI primitive types used by the metadata and content helpers.
use jni::sys::{
    jint,
    jlong,
};
/// Import shared policy,
///  content ID,
///  decision and unknown-level start gain types.
/// What:
///     `UNMEASURED_START_GAIN` is the -3 dB gain a song whose level is not known starts at;
///     its sibling `CEILING` is the measured target this file no longer answers on failure.
/// Why:
///     A failed lookup or measurement must leave the song at its unknown-level start level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UNMEASURED_START_GAIN, ContentFormat, DecisionKind } from "truepeak-core";
/// ```
use truepeak_core::{
    ContentFormat,
    DecisionKind,
    PrivacyCacheListed,
    ReadAt,
    TrackProvenance,
    UNMEASURED_START_GAIN,
    content_id,
    default_policy,
};

/// Build a `PrivacyCacheListed` entry from JNI metadata arguments.
pub(crate) fn listed_entry(
    folder: String,
    name: String,
    size: u64,
    mtime_ns: i128,
) -> PrivacyCacheListed {
    let folders = if folder.is_empty() {
        Vec::new()
    } else {
        vec![folder]
    };
    return PrivacyCacheListed {
        folder: folders,
        name,
        size,
        mtime_ns,
        btime_ns: None,
    };
}

/// `ReadAt` adapter duplicating an Android `content://` `RawFd` without closing the JVM's copy.
pub(crate) struct FdReadAt {
    /// Owned duplicate of the borrowed descriptor.
    file: File,
    /// Effective byte size reported to the content-ID hasher.
    size: u64,
    /// The engine's held file for the same unchanged open file,
    /// when it holds one.
    held: Option<HeldFile>,
}

/// Read a metadata record's byte length after the descriptor stat succeeds.
fn metadata_len(metadata: std::fs::Metadata) -> u64 {
    return metadata.len();
}

/// Build a descriptor adapter from a borrowed Android file descriptor.
impl FdReadAt {
    /// Duplicate `fd` into an owned `File` and read its byte size (or use `hint_size` if zero).
    pub(crate) fn from_borrowed_fd(
        fd: RawFd,
        hint_size: u64,
    ) -> io::Result<FdReadAt> {
        let owned = unsafe { BorrowedFd::borrow_raw(fd) }.try_clone_to_owned()?;
        let file = File::from(owned);
        let size = file.metadata().map(metadata_len).unwrap_or(hint_size);
        let effective = if size == 0 && hint_size > 0 {
            hint_size
        } else {
            size
        };
        // What:     `crate::read_ahead_held_file::joined_for_file(&file)` looks for the engine's
        //           held file of this same open file; `&file` lends the metadata source.
        // Why:      Reading the held bytes avoids asking the drive for the file a second time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = joinedForFile(file);
        // ```
        let held = crate::read_ahead_held_file::joined_for_file(&file);
        return Ok(FdReadAt {
            file,
            size: effective,
            held,
        });
    }

    /// The held file this descriptor found,
    /// or nothing when the engine holds none.
    fn held_file(&self) -> Option<HeldFile> {
        return self.held.clone();
    }
}

/// Expose the duplicated descriptor through the shared positional-read interface.
impl ReadAt for FdReadAt {
    /// Report the effective byte size of the track file.
    fn size(&self) -> u64 {
        return self.size;
    }

    /// Read exactly `buf` from `offset` without moving the shared descriptor cursor.
    fn read_at(
        &self,
        offset: u64,
        buf: &mut [u8],
    ) -> io::Result<()> {
        // What:     `if let Some(held) = self.held.as_ref()` runs only when the engine holds this
        //           file; `held.reader()` makes a reader with its own place.
        // Why:      The head and tail reads of the content identity then come from held bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (held !== undefined) { const r = held.reader(); r.seek(offset); r.readExact(buf); return; }
        // ```
        if let Some(held) = self.held.as_ref() {
            let mut reader = held.reader();
            reader.seek(SeekFrom::Start(offset))?;
            reader.read_exact(buf)?;
            return Ok(());
        }
        return self.file.read_exact_at(buf, offset);
    }
}

/// One track call's unit identity and metadata read from JNI strings.
pub(crate) struct ListedRequest {
    /// Unit view the track belongs to.
    pub(crate) unit: String,
    /// Cache metadata of the track.
    pub(crate) listed: PrivacyCacheListed,
}

/// Read `(unit, folder, name)` Java strings and build a metadata request.
pub(crate) fn read_listed<'local>(
    env: &mut EnvUnowned<'local>,
    label: &str,
    unit: &JString<'local>,
    folder: &JString<'local>,
    name: &JString<'local>,
    size: jlong,
    mtime_ns: jlong,
) -> Option<ListedRequest> {
    let unit_text = run_with_env(
        env,
        label,
        ReadJavaString {
            text: unit,
        },
    )?;
    let folder_text = run_with_env(
        env,
        label,
        ReadJavaString {
            text: folder,
        },
    )?;
    let name_text = run_with_env(
        env,
        label,
        ReadJavaString {
            text: name,
        },
    )?;
    let file_size = u64::try_from(size).unwrap_or(0);
    return Some(ListedRequest {
        unit: unit_text,
        listed: listed_entry(folder_text, name_text, file_size, i128::from(mtime_ns)),
    });
}

/// Compute a track's 128-bit content ID from a borrowed Android `fd`.
pub(crate) fn content_id_from_fd(
    fd: jint,
    name: &str,
    size: u64,
) -> Option<u128> {
    if fd < 0 {
        return None;
    }
    let reader = FdReadAt::from_borrowed_fd(fd as RawFd, size).ok()?;
    let format = ContentFormat::from_name(name);
    // The content identity reads parts of the file, so on a measuring thread it takes a turn.
    let _turn =
        crate::measuring_reads_take_turns::turns_of_this_thread().map(|turns| return turns.take());
    let pair = content_id(&reader, format).ok()?;
    return Some(pair.0);
}

/// Read the opened file through a duplicated descriptor and derive the shared probe inputs.
/// What:
///     Duplicates `fd`,
///     takes the engine's held bytes when it holds this same unchanged file,
///     else reads the file whole in bounded chunks,
///     and calls the shared probe-input parser with the shipped policy.
/// Why:
///     Android must feed the same provenance and bones inputs desktop reads from a path,
///     and any read failure degrades to the safe unknown provenance with no bones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeInputsFromFd(fd: number, size: bigint) {
///   try {
///     const reader = FdReadAt.fromBorrowedFd(fd, size);
///     return probeInputsFromReader(reader, reader.held, defaultPolicy());
///   } catch (e) { log.warn(e); return [TrackProvenance.unknown(), null]; }
/// }
/// ```
pub(crate) fn probe_inputs_from_fd(
    fd: RawFd,
    size: u64,
) -> (TrackProvenance, Option<Vec<usize>>) {
    // Duplicate the borrowed descriptor so reading cannot disturb the JVM's cursor.
    let reader = match FdReadAt::from_borrowed_fd(fd, size) {
        Ok(reader) => reader,
        Err(error) => {
            tracing::warn!(cause = %error, "could not duplicate fd for probe inputs; using bare bucket");
            return (TrackProvenance::unknown(), None);
        }
    };
    // What:     `reader.held_file()` takes a copy of the held file when the adapter found one.
    // Why:      Its presence picks the held-file path instead of reading the whole descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = reader.held;
    // ```
    let held = reader.held_file();
    // What:     `probe_inputs_from_reader(&reader, held.as_ref(), &default_policy())` passes the
    //           shared reader interface and a borrow of the optional held file.
    // Why:      The one helper owns both the held-prefix and the whole-file paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return probeInputsFromReader(reader, held, defaultPolicy());
    // ```
    return crate::read_ahead_held_file::probe_inputs_from_reader(
        &reader,
        held.as_ref(),
        &default_policy(),
    );
}

/// Resolve foreground or warming gain using the encrypted cache.
pub(crate) fn resolve_and_cache(
    service: &TruePeakService,
    fd: jint,
    unit: String,
    listed: PrivacyCacheListed,
    full: bool,
) -> f32 {
    // What:     Wait off the caller's thread until the cache is unlocked or the keystore settles locked.
    // Why:      A start during an unlock must find its saved gain in the cache as soon as the cache unlocks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unlocked = service.awaitUnlocked();
    // ```
    let cache_unlocked: bool = service.await_unlocked();
    if cache_unlocked
        && let Some(decision) = service.get(unit.clone(), listed.clone())
        && (!full
            || matches!(
                decision.kind,
                DecisionKind::ShortFullScan | DecisionKind::FullScanExact
            ))
    {
        return decision.gain;
    }
    if fd < 0 {
        tracing::debug!(fd, "negative fd; using unknown-level start gain");
        return UNMEASURED_START_GAIN;
    }
    let Some(cid) = content_id_from_fd(fd, &listed.name, listed.size) else {
        tracing::warn!(
            fd,
            "could not compute content id for fd; using unknown-level start gain"
        );
        return UNMEASURED_START_GAIN;
    };
    let source = match decode::open_borrowed_fd(fd as RawFd) {
        Ok(source) => source,
        Err(error) => {
            tracing::warn!(
                fd,
                cause = %error,
                "could not open fd for decode; using unknown-level start gain"
            );
            return UNMEASURED_START_GAIN;
        }
    };
    let resolved = if full {
        truepeak::resolve_full(source)
    } else {
        let (provenance, bones) = probe_inputs_from_fd(fd as RawFd, listed.size);
        truepeak::resolve_current_with_probe_inputs(source, provenance, bones.as_deref())
    };
    let decision = match resolved {
        Ok(decision) => decision,
        Err(error) => {
            tracing::warn!(cause = %error, "resolve failed; using unknown-level start gain");
            return UNMEASURED_START_GAIN;
        }
    };
    service.put(unit, listed, cid, decision, full);
    return decision.gain;
}
