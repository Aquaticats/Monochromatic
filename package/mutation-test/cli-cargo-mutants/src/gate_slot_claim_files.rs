//! What:
//!  File operations of one numbered claim series for the gate slots.
//! Why:
//!  A claim record is written whole into a private file and published with one exclusive hard link,
//!  so a claim file is never seen half written and exactly one command creates a generation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { publishNew, readClaimRecord, rewriteAsReleased, removeGenerations } from './claim-files.ts';
//! ```

/// Import the shared claim record text and decoding functions.
use crate::claim_identity_record::{
    ClaimPathInput,
    ClaimRecord,
    ClaimRecordLookup,
    claim_path,
    decode_claim_record,
    encode_claim_record,
    list_generations as list_record_generations,
    ListGenerationsInput,
};
/// Import the typed failure and system error mapper.
use crate::gate_slot_errors::GateSlotError;
/// Import the claim file read limit.
use crate::gate_slot_constants::CLAIM_READ_LIMIT;
/// Import filesystem and I/O calls.
use std::fs::File;
/// Import reading and writing trait methods.
use std::io::{
    Read,
    Write,
};
/// Import path types.
use std::path::Path;
/// Import the disposable private-file creator.
use tempfile::{
    Builder,
    NamedTempFile,
};
/// Import rustix file opening flags and mode type.
use rustix::fs::{
    Mode,
    OFlags,
    open,
};

/// What:
///  Opens one path without following a symbolic link and without waiting for a writer.
///  `path` is borrowed `&str` (sibling `String`).
/// Why:
///  Claim and legacy lock files must not be read through a link or block on a named pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// open(path, O_RDONLY | O_NONBLOCK | O_NOFOLLOW);
/// ```
pub fn open_no_follow(path: &str) -> Result<File, std::io::Error> {
    // What: Call rustix open with read-only,
    //       non-blocking and no-follow flags.
    // Why: The standard library cannot set O_NOFOLLOW through `OpenOptions` without libc constants.
    let opened = open(
        path,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW,
        Mode::empty(),
    );
    return match opened {
        Ok(owned) => Ok(File::from(owned)),
        Err(error) => Err(std::io::Error::from(error)),
    };
}

/// What:
///  Opens or creates one path without following a symbolic link.
/// Why:
///  Keeping the earlier release's lock file creates a plain file when a slot has none yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// open(path, O_RDONLY | O_NONBLOCK | O_NOFOLLOW | O_CREAT, 0o666);
/// ```
pub fn open_create_no_follow(
    path: &str,
    mode: u32,
) -> Result<File, std::io::Error> {
    // What: Add O_CREAT to the open flags and pass the requested file mode.
    // Why: A missing legacy slot file is created with the usual permission mask.
    let opened = open(
        path,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW | OFlags::CREATE,
        Mode::from_raw_mode(mode),
    );
    return match opened {
        Ok(owned) => Ok(File::from(owned)),
        Err(error) => Err(std::io::Error::from(error)),
    };
}

/// What:
///  Makes a directory entry durable.
/// Why:
///  Publishing or releasing a claim must not disappear before a crash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// syncWrittenPath({ path: directory });
/// ```
pub fn sync_directory(directory: &str) -> Result<(), GateSlotError> {
    // What: Open the directory and flush its metadata.
    // Why: The entry added by link or rename is synced this way on Linux.
    let opened: Result<File, std::io::Error> = File::open(directory);
    let file: File = match opened {
        Ok(found) => found,
        Err(error) => {
            return Err(GateSlotError::tooling(format!(
                "Cannot sync {directory}: {error}"
            )));
        }
    };
    return match file.sync_all() {
        Ok(()) => Ok(()),
        Err(error) => Err(GateSlotError::tooling(format!(
            "Cannot sync {directory}: {error}"
        ))),
    };
}

/// What:
///  Writes one claim record into a private temporary file in the directory.
/// Why:
///  The record is complete and synced before it is linked under a generation name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writePrivate({ directory, record });
/// ```
pub fn write_private(
    directory: &str,
    record: &ClaimRecord,
) -> Result<NamedTempFile, GateSlotError> {
    // What: Build a unique private-file prefix carrying this process id.
    // Why: The temporary name must not fall inside any claim series.
    let prefix: String = format!(".owner-claim.tmp.{}.", std::process::id());
    let created = Builder::new()
        .prefix(prefix.as_str())
        .tempfile_in(Path::new(directory));
    let mut temporary: NamedTempFile = match created {
        Ok(found) => found,
        Err(error) => return Err(GateSlotError::from_io(error)),
    };
    // What: Write the encoded record into the private file.
    // Why: The complete text must be on disk before the exclusive link.
    let text: String = encode_claim_record(record);
    let written = temporary.as_file_mut().write_all(text.as_bytes());
    if let Err(error) = written {
        return Err(GateSlotError::from_io(error));
    }
    // What: Flush the private file before publication.
    // Why: A published generation must hold its complete record.
    let synced = temporary.as_file().sync_all();
    if let Err(error) = synced {
        let path_text: String = temporary.path().to_string_lossy().into_owned();
        return Err(GateSlotError::tooling(format!(
            "Cannot sync {path_text} with file sync: {error}"
        )));
    }
    return Ok(temporary);
}

/// What:
///  Publishes a record as one generation without replacing an existing one.
/// Why:
///  The kernel's exclusive hard link lets exactly one command create a given generation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// publishNew({ directory, target, record });
/// ```
pub fn publish_new(
    directory: &str,
    target: &str,
    record: &ClaimRecord,
) -> Result<bool, GateSlotError> {
    // What: Write the private file first.
    // Why: Linking a complete file never exposes a torn claim record.
    let temporary: NamedTempFile = write_private(directory, record)?;
    // What: Link the private file under the target generation name.
    // Why: link fails with EEXIST when another process already published that generation.
    let linked: Result<(), std::io::Error> = std::fs::hard_link(temporary.path(), Path::new(target));
    match linked {
        Ok(()) => {}
        Err(error) => {
            // What: Treat an existing target as the normal lost race.
            // Why: The caller then retries with a later generation.
            if error.raw_os_error() == Some(17) {
                return Ok(false);
            }
            return Err(GateSlotError::from_io(error));
        }
    }
    // What: Drop the private file after linking and sync the directory entry.
    // Why: The generation file remains while the temporary name disappears.
    drop(temporary);
    sync_directory(directory)?;
    return Ok(true);
}

/// What:
///  Rewrites a claim file atomically as released.
/// Why:
///  Giving a slot back marks its newest generation as no longer owned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rewriteAsReleased({ directory, path });
/// ```
pub fn rewrite_as_released(
    directory: &str,
    path: &str,
) -> Result<(), GateSlotError> {
    // What: Write a released record into a private file first.
    // Why: Renaming it over the claim replaces the record in one step.
    let temporary: NamedTempFile = write_private(directory, &ClaimRecord::Released)?;
    let persisted: Result<File, tempfile::PersistError> =
        temporary.persist(Path::new(path));
    match persisted {
        Ok(_file) => {}
        Err(error) => return Err(GateSlotError::from_io(error.error)),
    }
    sync_directory(directory)?;
    return Ok(());
}

/// What:
///  Reads a claim file's record,
///  or reports that the file vanished.
/// Why:
///  A vanished newest generation makes the caller list generations again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readClaimRecord(path);
/// ```
pub fn read_claim_record(path: &str) -> Result<Option<ClaimRecord>, GateSlotError> {
    // What: Open the claim path without following links or blocking.
    // Why: Only a plain file written by this command is a claim.
    let opened: Result<File, std::io::Error> = open_no_follow(path);
    let mut file: File = match opened {
        Ok(found) => found,
        Err(error) => {
            let mapped: GateSlotError = GateSlotError::from_io(error);
            if mapped.is_missing() {
                return Ok(None);
            }
            return Err(GateSlotError::tooling(format!(
                "The claim file {path} cannot be read ({}), so it cannot tell whether another command is working here; nothing was changed.",
                mapped.js_string()
            )));
        }
    };
    // What: Check whether the opened descriptor is a plain file.
    // Why: A directory or named pipe is no claim and reads as empty text.
    let metadata = match file.metadata() {
        Ok(found) => found,
        Err(error) => {
            return Err(GateSlotError::tooling(format!(
                "The claim file {path} cannot be read ({}), so it cannot tell whether another command is working here; nothing was changed.",
                GateSlotError::from_io(error).js_string()
            )));
        }
    };
    let mut buffer: Vec<u8> = vec![0; CLAIM_READ_LIMIT];
    let mut text: String = String::new();
    if metadata.is_file() {
        let read = file.read(buffer.as_mut_slice());
        match read {
            Ok(count) => {
                text = String::from_utf8_lossy(&buffer[..count]).into_owned();
            }
            Err(error) => {
                return Err(GateSlotError::tooling(format!(
                    "The claim file {path} cannot be read ({}), so it cannot tell whether another command is working here; nothing was changed.",
                    GateSlotError::from_io(error).js_string()
                )));
            }
        }
    }
    // What: Decode the text into a claim record.
    // Why: Foreign or torn text must stop the caller rather than look like a free slot.
    return match decode_claim_record(text.as_str()) {
        ClaimRecordLookup::Record {
            record,
        } => Ok(Some(record)),
        ClaimRecordLookup::NotAClaim => Err(GateSlotError::tooling(format!(
            "{path} is not a claim file this command wrote, so it cannot tell whether another command is working here; nothing was changed. Look at the file: if no command of this package is running on this item, remove it and run the command again."
        ))),
    };
}

/// What:
///  Lists the ascending generation numbers of one claim series.
/// Why:
///  The newest generation names the current claim and older ones are removed after takeover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listGenerations({ directory, prefix });
/// ```
pub fn list_generations(
    directory: &str,
    prefix: &str,
) -> Result<Vec<u64>, GateSlotError> {
    let input: ListGenerationsInput<'_> = ListGenerationsInput {
        directory,
        prefix,
    };
    return match list_record_generations(&input) {
        Ok(found) => Ok(found),
        Err(error) => Err(GateSlotError::system(error)),
    };
}

/// What:
///  Removes older claim generations after a newer one is held.
/// Why:
///  Old generation files would otherwise accumulate in the shared lock directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeGenerations({ directory, prefix, older });
/// ```
pub fn remove_generations(
    directory: &str,
    prefix: &str,
    older: &[u64],
) -> Result<(), GateSlotError> {
    for generation in older {
        // What: Build the claim path of one older generation.
        // Why: Only files inside this claim series are removed.
        let path: String = claim_path(&ClaimPathInput {
            directory,
            prefix,
            generation: *generation,
        });
        // What: Remove the older claim file.
        // Why: A missing file was already removed by another claimant and is harmless.
        let removed = std::fs::remove_file(Path::new(path.as_str()));
        if let Err(error) = removed
            && error.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!(
                tag = "gateSlotClaim",
                message = format!("An older claim file cannot be removed: {error}").as_str(),
            );
        }
    }
    return Ok(());
}
