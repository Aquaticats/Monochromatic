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
/// Import the error kind that treats an absent file as nothing to do.
use std::io::ErrorKind;
/// Import the write trait that writes the record's text into the new file.
use std::io::Write as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the JSON value type whose compact text quotes each string as `JSON.stringify` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify(text).
/// ```

/// Import today's refusal sentence for a name that cannot name a record file.
use crate::destroy_checks::gcloud_name_error;
/// Import the UUID formatter today's `randomUUID` gives an attempt id.
use crate::gcloud_https_write_requests::new_request_id;
/// Import this computer's mark,
/// shared with the record reader.
use crate::provider_record_text::record_text;
/// Import this computer's mark,
/// shared with the record reader.
use crate::reading_provider_records::computer_mark;

/// Import the Linux identity spelling the recorded start tick is stored bare of.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::LINUX_IDENTITY_PREFIX;
/// Import the reader of one living process's birth identity.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;

//region Constants

/// Record format version written into every record,
/// copied from `PROVIDER_RECORD_VERSION` in `package/mvm/cli/src/backend/provider-record-types.ts:24`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROVIDER_RECORD_VERSION = 1;
/// ```
pub(crate) const PROVIDER_RECORD_VERSION: u32 = 1;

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

/// What a record says about the machine it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProviderRecordState = 'creating' | 'ready' | 'refused';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RecordState {
    /// A create is in progress or left a record behind.
    Creating,
    /// The provider answered and the machine stands.
    Ready,
    /// A create was refused and the note says why.
    Refused,
}

impl RecordState {
    /// The word the record text and today's program carry for this state.
    pub(crate) fn as_str(self) -> &'static str {
        return match self {
            RecordState::Creating => "creating",
            RecordState::Ready => "ready",
            RecordState::Refused => "refused",
        };
    }
}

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

/// One machine's provider record with every field today's program writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProviderRecord = { readonly version: number; readonly name: string; readonly provider: RecordProviderName; readonly rental?: RentalKind; readonly owner?: 'run'; readonly computer?: string; readonly worktree?: string; readonly state: ProviderRecordState; readonly attempt: string; readonly createdAt: string; readonly pid: number; readonly processStart: string; readonly processNamespace?: string; readonly zone?: string; readonly project?: string; readonly providerName?: string; readonly host?: string; readonly note?: string };
/// ```
#[derive(Clone)]
pub(crate) struct ProviderRecord {
    /// Machine name without mvm's prefix.
    pub(crate) name: String,
    /// Provider holding the machine.
    pub(crate) provider: String,
    /// Whether a create is in progress,
    /// finished,
    /// or refused.
    pub(crate) state: RecordState,
    /// Random identifier of one create attempt.
    pub(crate) attempt: String,
    /// ISO 8601 timestamp with offset when this record was written.
    pub(crate) created_at: String,
    /// Process that owns this record.
    pub(crate) pid: i64,
    /// Start time of the owner process.
    pub(crate) process_start: String,
    /// Whether a run made the machine for itself.
    pub(crate) run_owned: bool,
    /// Whether the machine was rented as spot or on-demand.
    pub(crate) rental: Option<String>,
    /// Computer the record was written on.
    pub(crate) computer: Option<String>,
    /// Worktree words that named the machine.
    pub(crate) worktree: Option<String>,
    /// Process namespace of the owner.
    pub(crate) process_namespace: Option<String>,
    /// Compute Engine zone of a Google Cloud machine.
    pub(crate) zone: Option<String>,
    /// Compute Engine project of a Google Cloud machine.
    pub(crate) project: Option<String>,
    /// Provider's own name for the machine.
    pub(crate) provider_name: Option<String>,
    /// SSH alias of the host computer a host backend made the machine on.
    pub(crate) host: Option<String>,
    /// Sentence written for the owner.
    pub(crate) note: Option<String>,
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
    let process_namespace: Option<String> = identity
        .process_namespace
        .clone()
        .filter(|text| !text.is_empty());
    return ProviderRecord {
        name: fields.name,
        provider: fields.provider,
        state: fields.state,
        attempt: fields.attempt,
        created_at: fields.created_at,
        pid: identity.pid,
        process_start: identity.process_start.clone(),
        run_owned: fields.run_owned,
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
    return ProviderRecord {
        name: creating.name.clone(),
        provider: creating.provider.clone(),
        state: RecordState::Ready,
        attempt: creating.attempt.clone(),
        created_at: creating.created_at.clone(),
        pid: creating.pid,
        process_start: creating.process_start.clone(),
        run_owned: creating.run_owned,
        rental: changes.rental.or_else(|| creating.rental.clone()),
        computer: creating.computer.clone(),
        worktree: creating.worktree.clone(),
        process_namespace: creating.process_namespace.clone(),
        zone: changes.zone.or_else(|| creating.zone.clone()),
        project: changes.project.or_else(|| creating.project.clone()),
        provider_name: changes
            .provider_name
            .or_else(|| creating.provider_name.clone()),
        host: creating.host.clone(),
        note: changes.note.or_else(|| creating.note.clone()),
    };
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
    let process_namespace: Option<String> = fs::read_link(format!("/proc/{pid}/ns/pid"))
        .ok()
        .map(|target| target.to_string_lossy().into_owned())
        .filter(|text| !text.is_empty());
    return RecordOwnerIdentity {
        pid,
        process_start,
        process_namespace,
        computer: computer_mark(),
    };
}

/// Make one fresh attempt id for a create.
/// What:
///     `pub(crate) fn new_attempt_id` answers a version 4 UUID text,
///     the formatter `gcloud_https_write_requests` already writes request ids with.
///     Its sibling is today's `randomUUID()`.
/// Why:
///     Every create attempt names itself so a sweep tells one attempt's record from another's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempt = randomUUID();
/// ```
pub(crate) fn new_attempt_id() -> String {
    return new_request_id();
}

//endregion Record

// The record text lives in provider_record_text.rs.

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

impl std::fmt::Display for WriteRecordError {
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

/// Remove dot temporary files one machine name may have left.
/// What:
///     `fn remove_old_temp_files` unlinks every `.name.*.tmp` entry,
///     treating an absent folder or file as nothing to do,
///     and reporting any other read or unlink failure.
/// Why:
///     A crash before a rename leaves a temporary file the next write clears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of await readdir(dir)) if (entry.startsWith(`.${name}.`) && entry.endsWith('.tmp')) await unlink(join(dir, entry));
/// ```
fn remove_old_temp_files(
    dir: &Path,
    name: &str,
) -> std::io::Result<()> {
    // What: the folder's entries, or nothing to do when it is absent.
    // Why:  today's reader ignores an absent folder here.
    let entries = match fs::read_dir(dir) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    // What: the start of a temporary file this machine may have left.
    // Why:  only this machine's temporary files are removed.
    let prefix: String = format!("{TEMP_FILE_PREFIX}{name}.");
    for entry in entries {
        let item = entry?;
        // What: the entry's file name as text.
        // Why:  the prefix and suffix patterns are text.
        let file_name = item.file_name();
        let text = file_name.to_string_lossy();
        if !text.starts_with(prefix.as_str()) || !text.ends_with(TEMP_FILE_SUFFIX) {
            continue;
        }
        match fs::remove_file(item.path()) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        }
    }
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
    if let Err(error) = remove_old_temp_files(dir, record.name.as_str()) {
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
    let outcome: std::io::Result<()> = (|| {
        write_exclusive(temp_path.as_path(), record_text(record).as_str())?;
        fs::rename(temp_path.as_path(), path.as_path())?;
        flush_directory(dir);
        return Ok(());
    })();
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
mod tests {
    use super::{
        NewRecord,
        ProviderRecord,
        ReadyChanges,
        RecordOwnerIdentity,
        RecordState,
        provider_record_of,
        ready_provider_record_of,
        write_creating,
        write_replacing,
    };
    use crate::provider_record_text::record_text;
    use std::fs;

    /// One identity with fixed words,
    /// so both programs write the same record.
    fn fixed_identity() -> RecordOwnerIdentity {
        return RecordOwnerIdentity {
            pid: 4242,
            process_start: String::from("start-1"),
            process_namespace: Some(String::from("pid:[4026531836]")),
            computer: Some(String::from("this-computer")),
        };
    }

    /// One creating record with fixed words.
    fn creating() -> ProviderRecord {
        return provider_record_of(
            &fixed_identity(),
            NewRecord {
                attempt: String::from("attempt-1"),
                created_at: String::from("2026-12-19T18:00:00-05:00"),
                host: None,
                name: String::from("dev-01"),
                note: None,
                run_owned: true,
                project: None,
                provider: String::from("beam"),
                provider_name: Some(String::from("mvm-dev-01")),
                rental: Some(String::from("spot")),
                state: RecordState::Creating,
                worktree: Some(String::from("worktree words")),
                zone: None,
            },
        );
    }

    /// The record text carries today's keys in today's order.
    #[test]
    fn record_text_matches_todays_key_order() {
        let text: String = record_text(&creating());
        assert!(text.starts_with("{\n  \"attempt\": \"attempt-1\",\n  \"createdAt\": \"2026-12-19T18:00:00-05:00\",\n  \"name\": \"dev-01\",\n  \"pid\": 4242,\n  \"processStart\": \"start-1\",\n  \"provider\": \"beam\",\n  \"state\": \"creating\",\n  \"version\": 1,\n"));
        assert!(text.contains("\"owner\": \"run\""));
        assert!(text.ends_with("}\n"));
    }

    /// A ready record keeps the creating record's attempt and marks it ready.
    #[test]
    fn a_ready_record_keeps_the_attempt() {
        let ready: ProviderRecord = ready_provider_record_of(
            &creating(),
            ReadyChanges {
                note: None,
                project: None,
                provider_name: None,
                rental: None,
                zone: Some(String::from("zone-a")),
            },
        );
        assert_eq!(ready.attempt, "attempt-1");
        assert_eq!(ready.state, RecordState::Ready);
        assert_eq!(ready.zone.as_deref(), Some("zone-a"));
        assert_eq!(ready.provider_name.as_deref(), Some("mvm-dev-01"));
    }

    /// A second creating claim for one name is refused and the first stands.
    #[test]
    fn a_second_creating_claim_is_refused() {
        let folder = tempfile::tempdir().expect("a disposable folder");
        let dir = folder.path();
        write_creating(dir, &creating()).expect("the first claim writes");
        let refused = write_creating(dir, &creating());
        assert_eq!(
            refused.unwrap_err().to_string(),
            "a provider record already stands for dev-01; another create may be making that machine now"
        );
        let on_disk: String =
            fs::read_to_string(dir.join("dev-01.json")).expect("the record stands");
        assert_eq!(on_disk, record_text(&creating()));
        let ready: ProviderRecord = ready_provider_record_of(
            &creating(),
            ReadyChanges {
                note: None,
                project: None,
                provider_name: None,
                rental: None,
                zone: None,
            },
        );
        write_replacing(dir, &ready).expect("the owning run replaces its record");
    }
}
