//! Shared helpers for the true-peak service JNI entry points.
//!
//! The helpers turn JNI metadata into cache entries,
//!  adapt an Android file descriptor to the shared `ReadAt` trait,
//!  and resolve one track's gain through the encrypted cache.

/// Import `File` for the owned duplicate of a borrowed Android file descriptor.
use std::fs::File;
/// Import I/O result and error types for the descriptor adapter.
use std::io;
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
/// Import the JNI string wrapper used by the metadata reader.
use jni::objects::JString;
/// Import the JNI primitive types used by the metadata and content helpers.
use jni::sys::{
    jint,
    jlong,
};
/// Import the JNI environment wrapper used by the metadata reader.
use jni::EnvUnowned;
/// Import shared policy,
///  content ID and decision types.
use truepeak_core::{
    CEILING,
    ContentFormat,
    DecisionKind,
    PrivacyCacheListed,
    ReadAt,
    TrackProvenance,
    content_id,
    default_policy,
    probe_inputs_from_bytes,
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
        let size = file
            .metadata()
            .map(metadata_len)
            .unwrap_or(hint_size);
        let effective = if size == 0 && hint_size > 0 {
            hint_size
        } else {
            size
        };
        return Ok(FdReadAt {
            file,
            size: effective,
        });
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
    // The content identity reads parts of the file, so on a thread of the charging job it takes a turn.
    // What:     `match` asks whether this thread has turns, and takes one when it does.
    // Why:      The turn is held until the end of the function, so the read waits behind what is heard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const turn = turnsOfThisThread()?.take();
    // ```
    let _turn: Option<crate::measuring_reads_take_turns::Turn> =
        match crate::measuring_reads_take_turns::turns_of_this_thread() {
            Some(turns) => Some(turns.take()),
            None => None,
        };
    let pair = content_id(&reader, format).ok()?;
    return Some(pair.0);
}

/// Read the opened file through a duplicated descriptor and derive the shared probe inputs.
/// What:
///     Duplicates `fd`,
/// reads its bytes in bounded chunks,
///     and calls `probe_inputs_from_bytes` with the shipped policy.
/// Why:
///     Android must feed the same provenance and bones inputs desktop reads from a path,
///     and any read failure degrades to the safe unknown provenance with no bones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeInputsFromFd(fd: number, size: bigint) {
///   try {
///     const reader = FdReadAt.fromBorrowedFd(fd, size);
///     const bytes = reader.readAll();
///     return probeInputsFromBytes(bytes, defaultPolicy());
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
    // The whole file is read as desktop's `probe_inputs_from_file` reads a path.
    let length = match usize::try_from(reader.size()) {
        Ok(length) => length,
        Err(_) => {
            tracing::warn!("file too large for probe inputs; using bare bucket");
            return (TrackProvenance::unknown(), None);
        }
    };
    let mut bytes: Vec<u8> = vec![0_u8; length];
    let mut offset: usize = 0;
    while offset < length {
        let chunk = (length - offset).min(64 * 1024);
        if let Err(error) = reader.read_at(offset as u64, &mut bytes[offset..offset + chunk]) {
            tracing::warn!(cause = %error, "could not read fd for probe inputs; using bare bucket");
            return (TrackProvenance::unknown(), None);
        }
        offset += chunk;
    }
    // Sniff provenance and bones through the one shared parser.
    return probe_inputs_from_bytes(&bytes, &default_policy());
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
        tracing::debug!(fd, "negative fd; using ceiling gain");
        return CEILING;
    }
    let Some(cid) = content_id_from_fd(fd, &listed.name, listed.size) else {
        tracing::warn!(fd, "could not compute content id for fd; using ceiling gain");
        return CEILING;
    };
    let source = match decode::open_borrowed_fd(fd as RawFd) {
        Ok(source) => source,
        Err(error) => {
            tracing::warn!(fd, cause = %error, "could not open fd for decode; using ceiling gain");
            return CEILING;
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
            tracing::warn!(cause = %error, "resolve failed; using ceiling gain");
            return CEILING;
        }
    };
    service.put(unit, listed, cid, decision, full);
    return decision.gain;
}
