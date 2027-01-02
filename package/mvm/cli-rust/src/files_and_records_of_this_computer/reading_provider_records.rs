//! What:
//!     Reads the provider records in the folder mvm keeps for this account,
//!     decides whether a record's owner process still lives,
//!     and reads the mark of this computer.
//! Why:
//!     Commands answer without starting Node while the records show no sweep line waiting,
//!     no recorded owner that ended,
//!     and no folder or record outside the plain case this reader knows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/provider-records.ts, provider-record-types.ts, process-owner.ts and computer-mark.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's program trims the record-folder override and the machine mark with JavaScript's trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the reader of this process's PID namespace number.
/// What:
///     `current_pid_scope` answers the digits inside `/proc/self/ns/pid` once.
///     Its sibling `read_link` reads the whole link text.
/// Why:
///     Today's owner check compares the record's PID namespace link with this process's link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const currentNamespace = readlinkSync('/proc/self/ns/pid');
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_pid_scope;

/// Import the one spelling of a Linux process birth identity.
/// What:
///     `LINUX_IDENTITY_PREFIX` is the `linux:` text before the kernel's start tick.
///     Its sibling is the raw tick today's record carries in `processStart`.
/// Why:
///     The shared reader answers `linux:<tick>` while today's record stores the bare tick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINUX_IDENTITY_PREFIX = 'linux:';
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::LINUX_IDENTITY_PREFIX;

/// Import the reader of one process's birth identity.
/// What:
///     `process_birth_identity` answers the Linux start tick of a living process,
///     or nothing when the kernel reports no such process or an exited state.
///     Its sibling `signal_probe` asks whether a process number names any process.
/// Why:
///     A record's start tick tells a reused process number from the owner it named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const start = await readProcessStart(pid);
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;

/// Import the kind that reports a failure to read a path.
/// What:
///     `ErrorKind::NotFound` names a missing path and `ErrorKind::NotADirectory` a path whose parent is no folder.
///     Their siblings are permission and I/O failure kinds,
/// which today's program does not read as absence.
/// Why:
///     Today's `isAbsentPathError` treats only those two kinds as "nothing here".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAbsent = (error) => error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// ```
use std::io::ErrorKind;

/// Import the probe that asks whether a process number names a process.
/// What:
///     `signal_probe` sends signal zero and answers `Ok(false)` only on `ESRCH`.
///     Its sibling `process_birth_identity` reads the process's stat record.
/// Why:
///     Today's owner check stops at an absent process before reading its start tick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const alive = processNumberIsAlive(pid);
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::signal_probe;

/// Import the JSON value type a record file parses into.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which would refuse every unknown shape with its own error.
/// Why:
///     Today's `isProviderRecord` checks each field by hand and ignores extra fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the JSONC parser that keeps escaped lone surrogates.
/// What:
///     `parse_jsonc` parses JSON and JSON with comments into the crate's own value model,
///     keeping escaped unpaired UTF-16 surrogates that `serde_json` refuses.
///     Its sibling `parse_jsonc_as` reads the document straight into a serde type.
/// Why:
///     Today's `JSON.parse` accepts a record holding a lone surrogate while `serde_json` refuses it,
///     so the reader hands that valid record over instead of skipping it as corrupt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text) accepts "\uD800" inside a string.
/// ```
use monochromatic_jsonc_edit::parse_jsonc;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     The provider-record folder is found from the caller's environment and home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the filesystem calls that read paths and folders.
/// What:
///     `std::fs` reads files and lists folders.
///     Its sibling `std::path` joins and names paths.
/// Why:
///     Records,
/// pending lines,
/// the machine mark and process records all come from files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, readdir } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The record folder path is built from the home folder and borrowed by readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Environment variable moving the provider-record folder,
/// copied from `PROVIDER_RECORDS_DIR_ENV` in `package/mvm/cli/src/backend/provider-record-types.ts:19`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROVIDER_RECORDS_DIR_ENV = 'MVM_PROVIDER_RECORDS_DIR';
/// ```
const PROVIDER_RECORDS_DIR_ENV: &str = "MVM_PROVIDER_RECORDS_DIR";

/// Name of the folder holding provider records under the account's mvm data folder,
/// copied from `PROVIDER_RECORDS_FOLDER_NAME` in `package/mvm/cli/src/backend/provider-record-types.ts:29`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROVIDER_RECORDS_FOLDER_NAME = 'provider-records';
/// ```
const PROVIDER_RECORDS_FOLDER_NAME: &str = "provider-records";

/// Path parts of the account's mvm data folder under HOME,
/// copied from `DATA_DIR` in `package/mvm/cli/src/config.ts:25`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DATA_FOLDER_PARTS = ['.local', 'share', 'mvm'];
/// ```
const MVM_DATA_FOLDER_PARTS: [&str; 3] = [".local", "share", "mvm"];

/// Name of the folder holding lines for the next command,
/// copied from `RUN_SWEEP_MESSAGE_DIRECTORY_NAME` in `package/mvm/cli/src/backend/run-owned-machines.ts:161`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_SWEEP_MESSAGE_DIRECTORY_NAME = 'run-sweep-messages';
/// ```
const RUN_SWEEP_MESSAGE_DIRECTORY_NAME: &str = "run-sweep-messages";

/// Ending of one pending line's file name,
/// copied from the check in `package/mvm/cli/src/backend/background-process.ts:258`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entry.endsWith('.txt');
/// ```
const SWEEP_MESSAGE_SUFFIX: &str = ".txt";

/// Prefix of a temporary record file that readers ignore,
/// copied from `TEMP_PREFIX` in `package/mvm/cli/src/backend/provider-records.ts:48`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEMP_PREFIX = '.';
/// ```
const TEMP_FILE_PREFIX: char = '.';

/// Ending of one record file's name,
/// copied from the check in `package/mvm/cli/src/backend/provider-records.ts:239`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entry.endsWith('.json');
/// ```
const RECORD_FILE_SUFFIX: &str = ".json";

/// PID namespace number of a Linux computer's first namespace,
/// copied from `INITIAL_PID_NAMESPACE_LINK` in `package/mvm/cli/src/backend/process-owner.ts:31`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INITIAL_PID_NAMESPACE_NUMBER = '4026531836';
/// ```
const INITIAL_PID_NAMESPACE_NUMBER: &str = "4026531836";

/// Path of this computer's stable machine id file,
/// copied from `computerMark` in `package/mvm/cli/src/backend/computer-mark.ts:29`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFile('/etc/machine-id');
/// ```
const COMPUTER_MARK_FILE: &str = "/etc/machine-id";

/// Path of the Linux kernel's host name today's `os.hostname` reads,
/// used when no machine id is readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hostname();
/// ```
const HOSTNAME_FILE: &str = "/proc/sys/kernel/hostname";

/// Import the record type and reading shared with this folder's callers.
/// What:
///     `ProviderRecord` is one machine's record,
///     `RecordReading` says whether a value is a plain record or not,
///     and `record_of_value` validates one parsed value as today's check does.
///     Their sibling is the record writer in the same folder.
/// Why:
///     Destroy and listing code imports them through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { isProviderRecord, type ProviderRecord } from './provider-record-types.ts';
/// ```
pub(crate) use crate::files_and_records_of_this_computer::provider_record::{
    ProviderRecord,
    RecordReading,
    record_of_value,
};

/// Find the provider-record folder today's program reads.
/// What:
///     `pub(crate) fn provider_records_dir() -> Option<PathBuf>` answers the trimmed
///     `MVM_PROVIDER_RECORDS_DIR` override,
///     else `~/.local/share/mvm/provider-records`,
///     and nothing when HOME is unset or empty.
///     Its sibling is today's `providerRecordsDir`.
/// Why:
///     Every command reader starts from this same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function providerRecordsDir(): string { const override = (process.env.MVM_PROVIDER_RECORDS_DIR ?? '').trim(); return override !== '' ? override : join(DATA_DIR, 'provider-records'); }
/// ```
pub(crate) fn provider_records_dir() -> Option<PathBuf> {
    return provider_records_dir_for(&WhoAsked::of_this_process());
}

/// Find the provider-record folder of who asked.
/// What:
///     `provider_records_dir_for` answers the trimmed override or the folder under the caller's home.
///     Its sibling `provider_records_dir` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server read records from their own override and home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function providerRecordsDirFor(who) { ... }
/// ```
pub(crate) fn provider_records_dir_for(who: &WhoAsked) -> Option<PathBuf> {
    // What: the override variable's trimmed value.
    // Why:  a non-empty override replaces the folder under HOME.
    let override_text: &str = who
        .environment_text(PROVIDER_RECORDS_DIR_ENV)
        .unwrap_or_default();
    let trimmed: &str = trim_javascript(override_text);
    if !trimmed.is_empty() {
        return Some(PathBuf::from(trimmed));
    }
    // What: the home folder's text value.
    // Why:  today's data folder stands under it.
    let home_path: &Path = who.home()?;
    let home: &str = home_path.to_str()?;
    if home.is_empty() {
        return None;
    }
    let mut path: PathBuf = PathBuf::from(home);
    for part in MVM_DATA_FOLDER_PARTS {
        path.push(part);
    }
    path.push(PROVIDER_RECORDS_FOLDER_NAME);
    return Some(path);
}

/// Whether a filesystem error says nothing stands at the path.
/// What:
///     `fn path_is_absent(error: &std::io::Error) -> bool` answers true for `ENOENT` and `ENOTDIR`.
///     Its sibling is a permission or I/O failure,
/// which today's program does not treat as absence.
/// Why:
///     Today's `isAbsentPathError` lets a missing record folder read as empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathIsAbsent = (error) => error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// ```
fn path_is_absent(error: &std::io::Error) -> bool {
    return error.kind() == ErrorKind::NotFound || error.kind() == ErrorKind::NotADirectory;
}

/// Read the pending sweep line check for one provider.
/// What:
///     `pub(crate) fn sweep_line_waits_for(records_dir: &Path, provider: &str) -> Option<bool>`
///     answers true when a `run-sweep-messages` entry starts with `<provider>.` and ends with `.txt`,
///     false when the messages folder is absent or holds no such entry,
///     and nothing when the folder cannot be read plainly.
///     Its sibling is today's `printBackgroundMessages`.
/// Why:
///     Today's program prints such a line and claims it,
/// so this program hands the call over instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sweepLineWaitsFor(recordsDir, key) { const entries = await readdir(join(recordsDir, 'run-sweep-messages')).catch(isAbsent ? [] : throw); return entries.some((e) => e.startsWith(`${key}.`) && e.endsWith('.txt')); }
/// ```
pub(crate) fn sweep_line_waits_for(
    records_dir: &Path,
    provider: &str,
) -> Option<bool> {
    // What: the folder lines for the next command live in.
    // Why:  only entries of this folder can be printed by today's sweep.
    let messages_dir: PathBuf = records_dir.join(RUN_SWEEP_MESSAGE_DIRECTORY_NAME);
    let entries = match fs::read_dir(messages_dir.as_path()) {
        Ok(found) => found,
        Err(error) if path_is_absent(&error) => return Some(false),
        Err(_) => return None,
    };
    // What: the file name prefix one line of this provider carries.
    // Why:  lines of another provider are left for that provider's command.
    let prefix: String = format!("{provider}.");
    for entry in entries {
        let Ok(item) = entry else {
            return None;
        };
        let file_name = item.file_name();
        let text = file_name.to_string_lossy();
        if text.starts_with(prefix.as_str()) && text.ends_with(SWEEP_MESSAGE_SUFFIX) {
            return Some(true);
        }
    }
    return Some(false);
}

/// Read every plain provider record in one folder.
/// What:
///     `pub(crate) fn records_in(records_dir: &Path) -> Option<Vec<ProviderRecord>>`
///     skips dot files and files not ending `.json`,
///     skips a file that vanished or is no record,
///     and answers nothing when the folder or a record file cannot be read plainly
///     or a valid record has a shape this reader will not judge.
///     Its sibling is today's `createProviderRecordStore().list`.
/// Why:
///     A listing reads worktrees and a sweep checks owners from the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function recordsIn(dir) { const entries = await readdir(dir).catch(isAbsent ? [] : throw); const records = []; for (const entry of entries) { if (entry.startsWith('.') || !entry.endsWith('.json')) continue; try { const parsed = JSON.parse(await readFile(join(dir, entry), 'utf8')); if (isProviderRecord(parsed)) records.push(recordOf(parsed)); } catch (e) { if (e.code !== 'ENOENT') throw e; } } return records; }
/// ```
pub(crate) fn records_in(records_dir: &Path) -> Option<Vec<ProviderRecord>> {
    let entries = match fs::read_dir(records_dir) {
        Ok(found) => found,
        Err(error) if path_is_absent(&error) => return Some(Vec::new()),
        Err(_) => return None,
    };
    let mut records: Vec<ProviderRecord> = Vec::new();
    for entry in entries {
        let Ok(item) = entry else {
            return None;
        };
        let file_name = item.file_name();
        let text = file_name.to_string_lossy();
        if text.starts_with(TEMP_FILE_PREFIX) || !text.ends_with(RECORD_FILE_SUFFIX) {
            continue;
        }
        let contents: String = match fs::read_to_string(item.path()) {
            Ok(found) => found,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(_) => return None,
        };
        let Ok(value) = serde_json::from_str::<Value>(contents.as_str()) else {
            // What: whether today's parser can read text this parser refused.
            // Why:  a record with an escaped lone surrogate is valid to today's program and must be handed over.
            if parse_jsonc(contents.as_str()).is_ok() {
                return None;
            }
            continue;
        };
        match record_of_value(&value) {
            RecordReading::Plain {
                record,
            } => records.push(*record),
            RecordReading::NotARecord => {}
            RecordReading::Uncertain => return None,
        }
    }
    return Some(records);
}

/// Read this computer's stable mark.
/// What:
///     `pub(crate) fn computer_mark() -> Option<String>` answers the trimmed text of
///     `/etc/machine-id` when readable and non-empty,
///     else the trimmed Linux host name,
///     and nothing when neither names one.
///     Its sibling is today's `computerMark`.
/// Why:
///     A run-owned record copied from another computer names another mark and must be skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function computerMark() { try { const id = (await readFile('/etc/machine-id', 'utf8')).trim(); if (id !== '') return id; } catch {} return hostname(); }
/// ```
pub(crate) fn computer_mark() -> Option<String> {
    if let Ok(bytes) = fs::read(COMPUTER_MARK_FILE) {
        let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
        let trimmed: &str = trim_javascript(text.as_str());
        if !trimmed.is_empty() {
            return Some(trimmed.to_owned());
        }
    }
    let bytes: Vec<u8> = fs::read(HOSTNAME_FILE).ok()?;
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    let trimmed: &str = trim_javascript(text.as_str());
    if trimmed.is_empty() {
        return None;
    }
    return Some(trimmed.to_owned());
}

/// Whether a record's owner process still lives,
/// as today's `ownerProcessIsAlive` decides.
/// What:
///     `pub(crate) fn owner_is_alive(record: &ProviderRecord) -> Option<bool>` checks the PID namespace,
///     the signal-zero probe,
///     and the recorded start tick against the living process.
///     Its sibling is today's `ownerProcessIsAlive`.
/// Why:
///     A record whose owner ended starts a sweep worker in today's program,
/// so this call hands over.
/// Gotcha:
///     The shared reader answers nothing for a process in an exited state such as a zombie,
///     where today's reader still finds its start tick;
/// this function hands that record over instead of guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ownerIsAlive(record) { ...see ownerProcessIsAlive... }
/// ```
pub(crate) fn owner_is_alive(record: &ProviderRecord) -> Option<bool> {
    return process_of_an_owner_is_alive(
        record.pid,
        record.process_start.as_str(),
        record.process_namespace.as_deref(),
    );
}

/// Whether one process still lives,
/// told by its number,
/// its start and its namespace.
/// What:
///     `pub(crate) fn process_of_an_owner_is_alive(pid, process_start, process_namespace) -> Option<bool>`
///     makes the three checks `owner_is_alive` names.
/// Why:
///     A run-commit lock names its owner with these three fields and is no provider record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ownerProcessIsAlive({ pid, processStart, processNamespace }): Promise<boolean> { ... }
/// ```
pub(crate) fn process_of_an_owner_is_alive(
    pid: i64,
    process_start: &str,
    process_namespace: Option<&str>,
) -> Option<bool> {
    let current_scope: &str = current_pid_scope()?;
    let current_link: String = format!("pid:[{current_scope}]");
    match process_namespace {
        Some(namespace) if !namespace.is_empty() => {
            if namespace != current_link.as_str() {
                return Some(true);
            }
        }
        _ => {
            if current_scope != INITIAL_PID_NAMESPACE_NUMBER {
                return Some(true);
            }
        }
    }
    if let Ok(false) = signal_probe(pid) {
        return Some(false);
    }
    match process_birth_identity(pid) {
        Ok(Some(identity)) => {
            // What: the bare start tick, or nothing from this function when the spelling is not Linux's.
            // Why:  the call hands over on any identity spelling this reader cannot compare.
            let tick: &str = identity.strip_prefix(LINUX_IDENTITY_PREFIX)?;
            if process_start.is_empty() {
                return Some(true);
            }
            return Some(tick == process_start);
        }
        Ok(None) => return None,
        Err(_) => return Some(true),
    }
}
