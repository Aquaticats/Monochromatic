//! What:
//!     Writes and completes the provider record of a run's machine:
//!     builds the record's fields,
//!     serializes today's exact JSON text,
//!     writes it atomically under an exclusive claim or as a replacement,
//!     and names the owner process of this program.
//! Why:
//!     A run records the machine it is making before a provider is asked for it,
//!     replaces the record when the provider answers,
//!     and leaves the machine findable after a crash.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/provider-record-construction.ts, provider-record-types.ts,
//! // provider-record-io.ts, provider-records.ts and run-owned-machines.ts
//! ```

/// Import the filesystem calls that write the record through a temporary file.
use std::fs;
/// Import the write trait that writes the record's text into the new file.
use std::io::Write as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import today's refusal sentence for a name that cannot name a record file.
use crate::files_and_records_of_this_computer::machine_name_rule::gcloud_name_error;
/// Import the one record type,
/// its text,
/// its state and owner words,
/// and the version a written record carries,
/// shared with the record reader.
use crate::files_and_records_of_this_computer::provider_record::{
    ProviderRecord,
    RECORD_VERSION,
    RecordState,
    RunOwned,
    record_text,
};
/// Import the removal of one machine's leftover temporary files,
/// shared with the record removal.
use crate::files_and_records_of_this_computer::provider_record_removal::remove_temporary_files;
/// Import this computer's mark,
/// shared with the record reader.
use crate::files_and_records_of_this_computer::reading_provider_records::computer_mark;

/// Import the Linux identity spelling the recorded start tick is stored bare of.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::LINUX_IDENTITY_PREFIX;
/// Import the reader of one living process's birth identity.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;

//region Constants

/// Prefix of a temporary file a crash before its rename may leave,
/// copied from `TEMP_PREFIX` in `package/mvm/cli/src/backend/provider-records.ts:48`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEMP_PREFIX = '.';
/// ```
const TEMP_FILE_PREFIX: char = '.';

/// Suffix of a temporary record file,
/// copied from `TEMP_SUFFIX` in `package/mvm/cli/src/backend/provider-records.ts:53`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEMP_SUFFIX = '.tmp';
/// ```
const TEMP_FILE_SUFFIX: &str = ".tmp";

/// Ending of one record file's name,
/// copied from the path join in `package/mvm/cli/src/backend/provider-record-types.ts:443`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(dir, `${name}.json`);
/// ```
const RECORD_FILE_SUFFIX: &str = ".json";

//endregion Constants

//region Record

/// Identity of the process a record names as its owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordOwnerIdentity = { readonly pid: number; readonly processStart: string; readonly processNamespace?: string; readonly computer?: string };
/// ```
#[derive(Clone)]
pub(crate) struct RecordOwnerIdentity {
    /// Process number of the owner.
    pub(crate) pid: i64,
    /// Start field of the owner process,
    /// empty when the platform has none.
    pub(crate) process_start: String,
    /// PID namespace link of the owner,
    /// or nothing when none was read.
    pub(crate) process_namespace: Option<String>,
    /// Mark of this computer,
    /// or nothing when none was read.
    pub(crate) computer: Option<String>,
}

/// The fields a fresh creating record is built from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// providerRecordOf({ attempt, createdAt, host?, identity, name, note?, owner?, project?, provider, providerName?, rental?, state, worktree?, zone? })
/// ```
pub(crate) struct NewRecord {
    /// Random identifier of this create attempt.
    pub(crate) attempt: String,
    /// ISO 8601 timestamp with offset when the record is written.
    pub(crate) created_at: String,
    /// SSH alias of the host computer,
    /// when a host backend.
    pub(crate) host: Option<String>,
    /// Machine name without mvm's prefix.
    pub(crate) name: String,
    /// Sentence written for the owner.
    pub(crate) note: Option<String>,
    /// Whether a run made the machine for itself.
    pub(crate) run_owned: bool,
    /// Compute Engine project,
    /// when known.
    pub(crate) project: Option<String>,
    /// Provider that was asked for the machine.
    pub(crate) provider: String,
    /// Provider's own name for the machine.
    pub(crate) provider_name: Option<String>,
    /// Whether the machine was rented as spot or on-demand.
    pub(crate) rental: Option<String>,
    /// Record state to write.
    pub(crate) state: RecordState,
    /// Words naming the worktree,
    /// when a run made the machine.
    pub(crate) worktree: Option<String>,
    /// Compute Engine zone,
    /// when known.
    pub(crate) zone: Option<String>,
}

/// What the provider answered,
/// added to the creating record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readyProviderRecordOf({ creating, note?, project?, providerName?, rental?, zone? })
/// ```
pub(crate) struct ReadyChanges {
    /// Sentence written for the owner.
    pub(crate) note: Option<String>,
    /// Compute Engine project,
    /// when known.
    pub(crate) project: Option<String>,
    /// Provider's own name for the machine.
    pub(crate) provider_name: Option<String>,
    /// Whether the machine was rented as spot or on-demand.
    pub(crate) rental: Option<String>,
    /// Compute Engine zone,
    /// when known.
    pub(crate) zone: Option<String>,
}

/// Build a fresh creating record for one attempt.
/// What:
///     `pub(crate) fn provider_record_of` fills every field today's `providerRecordOf` fills,
///     keeping absent optional fields absent and dropping an empty process namespace.
/// Why:
///     The run's record and one created to end with a process must agree on every field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function providerRecordOf({ attempt, createdAt, host, identity, name, note, owner, project, provider, providerName, rental, state, worktree, zone }) { return { attempt, ...(identity.computer === undefined ? {} : { computer: identity.computer }), createdAt, ...(host === undefined ? {} : { host }), ...(identity.processNamespace === undefined || identity.processNamespace === '' ? {} : { processNamespace: identity.processNamespace }), ... }; }
/// ```
pub(crate) fn provider_record_of(
    identity: &RecordOwnerIdentity,
    fields: NewRecord,
) -> ProviderRecord {
    // What: the owner's namespace, kept only when non-empty as today's construction does.
    // Why:  Node's identity reads an empty link where procfs is absent, and that is no namespace.
    let process_namespace: Option<String> = match identity.process_namespace.clone() {
        Some(text) if !text.is_empty() => Some(text),
        _ => None,
    };
    return ProviderRecord {
        name: fields.name,
        provider: fields.provider,
        state: fields.state,
        attempt: fields.attempt,
        created_at: fields.created_at,
        pid: identity.pid,
        process_start: identity.process_start.clone(),
        owner: fields.run_owned.then_some(RunOwned::Run),
        version: RECORD_VERSION,
        rental: fields.rental,
        computer: identity.computer.clone(),
        worktree: fields.worktree,
        process_namespace,
        zone: fields.zone,
        project: fields.project,
        provider_name: fields.provider_name,
        host: fields.host,
        note: fields.note,
    };
}

/// Build a ready record from a creating one,
/// keeping its owner and attempt.
/// What:
///     `pub(crate) fn ready_provider_record_of` overrides only the fields the provider answered
///     and marks the record ready.
/// Why:
///     The machine's record must keep the attempt it was claimed under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readyProviderRecordOf({ creating, note, project, providerName, rental, zone }) { return { ...creating, ...(note === undefined ? {} : { note }), ..., state: 'ready', ...(zone === undefined ? {} : { zone }) }; }
/// ```
pub(crate) fn ready_provider_record_of(
    creating: &ProviderRecord,
    changes: ReadyChanges,
) -> ProviderRecord {
    let mut ready: ProviderRecord = creating.clone();
    ready.state = RecordState::Ready;
    if changes.note.is_some() {
        ready.note = changes.note;
    }
    if changes.project.is_some() {
        ready.project = changes.project;
    }
    if changes.provider_name.is_some() {
        ready.provider_name = changes.provider_name;
    }
    if changes.rental.is_some() {
        ready.rental = changes.rental;
    }
    if changes.zone.is_some() {
        ready.zone = changes.zone;
    }
    return ready;
}

/// Read the owner identity of this process.
/// What:
///     `pub(crate) fn record_owner_identity` answers this process's number,
///     its Linux start tick (empty where the platform keeps none),
///     its PID namespace link (absent where procfs has none),
///     and this computer's mark.
///     Its sibling is today's `records.identity()` for this process.
/// Why:
///     A record written by a run names the process a later sweep checks before ending the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function identity() { return { computer: await computerMark(), pid: process.pid, processNamespace: await readProcessNamespace(pid), processStart: (await readProcessStart(pid)).start ?? '' }; }
/// ```
pub(crate) fn record_owner_identity() -> RecordOwnerIdentity {
    // What: this process's number, as a JavaScript number is a signed integer here.
    // Why:  the record and the sweep compare process numbers.
    let pid: i64 = i64::from(std::process::id());
    // What: the bare Linux start tick, or empty text where no Linux identity was read.
    // Why:  today's record stores the bare tick and `''` where procfs is absent.
    let process_start: String = match process_birth_identity(pid) {
        Ok(Some(identity)) => match identity.strip_prefix(LINUX_IDENTITY_PREFIX) {
            Some(tick) => tick.to_owned(),
            None => String::new(),
        },
        Ok(None) | Err(_) => String::new(),
    };
    // What: the PID namespace link of this process, when procfs exposes one.
    // Why:  today's identity reads the same link and an absent link is no namespace.
    let link_text: Option<String> = fs::read_link(format!("/proc/{pid}/ns/pid"))
        .ok()
        .map(link_target_text);
    let process_namespace: Option<String> = match link_text {
        Some(text) if !text.is_empty() => Some(text),
        _ => None,
    };
    return RecordOwnerIdentity {
        pid,
        process_start,
        process_namespace,
        computer: computer_mark(),
    };
}

//endregion Record

//region Writing

/// What writing one record answered when it did not succeed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProviderRecordExistsError extends Error {}
/// ```
#[derive(Debug)]
pub(crate) enum WriteRecordError {
    /// Another create already claimed a record of the same name.
    RecordExists {
        /// Machine name whose record already stands.
        name: String,
    },
    /// The name is not one a record file may be named after.
    NameRefused {
        /// Sentence naming why the name is refused.
        message: String,
    },
    /// A filesystem call failed.
    Io {
        /// The failure the operating system reported.
        error: std::io::Error,
    },
}

/// What:
///     `impl std::fmt::Display for WriteRecordError` prints a write failure's words.
/// Why:
///     A caller formats the refusal or filesystem failure as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error.message holds the refusal sentence.
/// ```
impl std::fmt::Display for WriteRecordError {
    /// What:
    ///     `fn fmt` writes the record-exists sentence,
    ///     the refused-name sentence or the filesystem error's text.
    /// Why:
    ///     `to_string()` and printed errors use these words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function messageOf(error) { return error.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            WriteRecordError::RecordExists {
                name,
            } => write!(
                formatter,
                "a provider record already stands for {name}; another create may be making that machine now"
            ),
            WriteRecordError::NameRefused {
                message,
            } => write!(formatter, "{message}"),
            WriteRecordError::Io {
                error,
            } => write!(formatter, "{error}"),
        };
    }
}

/// Create one file exclusively,
/// write its text,
/// and flush it best effort.
/// What:
///     `fn write_exclusive` opens with exclusive create,
/// writes all bytes,
///     and ignores a refused fsync as today's program does.
/// Why:
///     A temporary file and a claim must never overwrite what stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handle = await open(path, 'wx'); await handle.writeFile(data, 'utf8'); try { await handle.sync(); } catch {}
/// ```
fn write_exclusive(
    path: &Path,
    data: &str,
) -> std::io::Result<()> {
    // What: the newly created file, opened exclusively.
    // Why:  a file that already stands is an error rather than an overwrite.
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(data.as_bytes())?;
    // What: the flush of the new file's bytes, ignored when refused.
    // Why:  a power loss after the rename must not leave a torn record, yet a refused fsync still leaves the write standing.
    let _ = file.sync_all();
    return Ok(());
}

/// Turn one PID namespace link target into its text.
/// What:
///     `fn link_target_text` decodes a link path with lossy UTF-8 and owns the text.
/// Why:
///     The record stores the namespace link as plain text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linkText = (target) => target.toString();
/// ```
fn link_target_text(target: PathBuf) -> String {
    return target.to_string_lossy().into_owned();
}

/// Flush a folder so a rename into it is durable,
/// best effort.
/// What:
///     `fn flush_directory` opens the folder and syncs it,
/// ignoring every error.
/// Why:
///     Some filesystems refuse a directory sync and the rename still stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handle = await open(path, 'r'); try { await handle.sync(); } catch {}
/// ```
fn flush_directory(path: &Path) {
    // What: the folder opened for reading, when the platform allows it.
    // Why:  a refused open leaves the renamed file in place.
    if let Ok(folder) = fs::File::open(path) {
        let _ = folder.sync_all();
    }
}

/// Write the record text to its temporary file,
/// rename it over the record and flush the folder.
/// What:
///     `fn write_temp_and_rename` does the three steps after the claim,
///     reporting the first failure.
/// Why:
///     The caller cleans up either path on any failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeTemp(tempPath, recordText(record));
/// await rename(tempPath, path);
/// await flushDir(dir);
/// ```
fn write_temp_and_rename(
    temp_path: &Path,
    path: &Path,
    dir: &Path,
    record: &ProviderRecord,
) -> std::io::Result<()> {
    write_exclusive(temp_path, record_text(record).as_str())?;
    fs::rename(temp_path, path)?;
    flush_directory(dir);
    return Ok(());
}

/// Write one record through a temporary file and an atomic rename.
/// What:
///     `fn write_atomic` creates the folder,
///     claims the final path exclusively when asked,
///     removes stale temporary files,
///     writes the text to a temporary file,
///     renames it over the final path,
///     flushes the folder,
///     and on failure removes the temporary file and the claim and reports the failure.
/// Why:
///     A crash between write and rename leaves the earlier record whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeAtomic({ claim, record }) { await mkdir(dir, { recursive: true }); const path = providerRecordPath({ dir, name: record.name }); if (claim) await openExclusive(path, ''); await removeTemps(record.name); try { await writeTemp(tempPath, recordText(record)); await rename(tempPath, path); await flushDir(dir); } catch (error) { try { await unlink(tempPath); } catch {} if (claimed) try { await unlink(path); } catch {} throw error; } }
/// ```
fn write_atomic(
    dir: &Path,
    record: &ProviderRecord,
    claim: bool,
) -> Result<(), WriteRecordError> {
    // What: the folder created when absent, as today's mkdir recursive does.
    // Why:  every record write runs on a fresh home.
    if let Err(error) = fs::create_dir_all(dir) {
        return Err(WriteRecordError::Io {
            error,
        });
    }
    // What: today's refusal of a name that would escape the folder or break the name rule.
    // Why:  the record path is built from the name, so the name is checked first.
    if let Some(message) = gcloud_name_error(record.name.as_str()) {
        return Err(WriteRecordError::NameRefused {
            message,
        });
    }
    // What: path of the final record file.
    // Why:  the rename lands here and the claim is created here.
    let path: PathBuf = dir.join(format!("{}{RECORD_FILE_SUFFIX}", record.name));
    // What: whether this write created a claim placeholder at the final path.
    // Why:  a failed write removes only a claim it made itself.
    let mut claimed: bool = false;
    if claim {
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path.as_path())
        {
            Ok(_) => claimed = true,
            Err(_) => {
                return Err(WriteRecordError::RecordExists {
                    name: record.name.clone(),
                });
            }
        }
    }
    if let Err(error) = remove_temporary_files(dir, record.name.as_str()) {
        return Err(WriteRecordError::Io {
            error,
        });
    }
    // What: path of the temporary file this attempt writes.
    // Why:  the temporary file sits beside the record so the rename stays in one folder.
    let temp_path: PathBuf = dir.join(format!(
        "{TEMP_FILE_PREFIX}{}.{}{TEMP_FILE_SUFFIX}",
        record.name, record.attempt
    ));
    // What: the write, rename and flush, or the failure to report.
    // Why:  a failure after the temporary file exists must clean it up.
    let outcome: std::io::Result<()> =
        write_temp_and_rename(temp_path.as_path(), path.as_path(), dir, record);
    if let Err(error) = outcome {
        // What: removal of the temporary file, its failure ignored.
        // Why:  the write failure is the one to report, as today's catch does.
        let _ = fs::remove_file(temp_path.as_path());
        if claimed {
            let _ = fs::remove_file(path.as_path());
        }
        return Err(WriteRecordError::Io {
            error,
        });
    }
    return Ok(());
}

/// Write the record of a machine a run is about to ask a provider for.
/// What:
///     `pub(crate) fn write_creating` claims the name exclusively and writes the record atomically.
/// Why:
///     A record already standing for the name means another create may be making that machine now,
///     which the exclusive claim refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await records.writeCreating(creating);
/// ```
pub(crate) fn write_creating(
    dir: &Path,
    record: &ProviderRecord,
) -> Result<(), WriteRecordError> {
    return write_atomic(dir, record, true);
}

/// Replace the record of a machine with the record the provider answered.
/// What:
///     `pub(crate) fn write_replacing` writes the record atomically without a claim.
/// Why:
///     The creating record written before the provider call is replaced by the ready one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await records.writeReplacing(ready);
/// ```
pub(crate) fn write_replacing(
    dir: &Path,
    record: &ProviderRecord,
) -> Result<(), WriteRecordError> {
    return write_atomic(dir, record, false);
}

//endregion Writing

/// Controls for the record a run writes before asking for its machine.
#[cfg(test)]
#[path = "writing_provider_records_tests.rs"]
mod tests;
