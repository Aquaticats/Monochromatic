//! What:
//!     Reads and removes what this computer keeps of one AWS machine:
//!     its AWS machine record,
//!     its provider record and its host folder.
//! Why:
//!     Today's destroy reads the record for the machine's region and schedule,
//!     then removes the machine record,
//!     the provider record and the host folder in that order,
//!     leaving a folder that holds a local machine's records alone with a refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/{kept-on-this-computer,destroy}.ts, backend/provider-records.ts,
//! // backend/cloud-machine-folder.ts and vm-folder.ts
//! ```

/// Import the filesystem calls that read and remove the records and folder.
/// What:
///     `std::fs` reads files and folders and removes entries.
///     Its sibling `std::path` joins and names paths.
/// Why:
///     The records and the host folder are ordinary files and folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, readdir, rm, unlink } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the error kind that reports an absent path.
/// What:
///     `ErrorKind::NotFound` names a missing path and `NotADirectory` a parent that is a file.
///     Their sibling `ErrorKind::PermissionDenied` is a path the process may not touch.
/// Why:
///     Today's file checks treat only those two kinds as absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAbsent = (error) => error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// ```
use std::io::ErrorKind;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     Record paths and the host folder are joined and borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the JSON value type machine records parse into.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling a typed struct deriving `Deserialize` refuses every unknown shape.
/// Why:
///     Today's record check reads each field by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// home,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     The shared-folder notice is written to who asked's standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import today's provider-record path check.
/// What:
///     `gcloud_name_error` words the name rule `providerRecordPath` checks before it builds a path.
///     Its sibling is `validateName`,
///     which accepts a leading digit.
/// Why:
///     Today's `store.remove` refuses a name such as `1dev` after the machine ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateGcloudName } from './backend/machine-name-rules.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::gcloud_name_error;

/// Import the AWS destroy sentences.
/// What:
///     `local_machine_sentence` names a folder holding a local machine's records,
///     and `wrong_record_sentence` names a machine record file of the wrong shape.
///     Their sibling is the AWS destroy answer that prints them.
/// Why:
///     Both refusals must keep today's exact words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeCloudMachineFolder } from '../cloud-machine-folder.ts';
/// ```
use crate::aws::aws_destroy_answer::aws_destroy_text::{
    local_machine_sentence,
    say_info,
    wrong_record_sentence,
};

/// File names whose presence makes a folder a local machine's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACHINE_RECORD_FILES = ['disk.qcow2', 'domain.xml', 'image', 'meta.json'];
/// ```
const MACHINE_RECORD_FILES: [&str; 4] = ["disk.qcow2", "domain.xml", "image", "meta.json"];

/// What reading one machine's AWS record answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordRead = { kind: 'absent' } | { kind: 'present'; record: AwsMachineRecord } | { kind: 'refused'; message: string } | { kind: 'hand-over' };
/// ```
pub(crate) enum RecordRead {
    /// No record file stood there.
    Absent,
    /// One plain record.
    Present {
        /// The fields destroy reads from the record.
        record: AwsMachineRecord,
    },
    /// The file holds no machine record and today's program refuses it by name.
    Refused {
        /// Today's refusal sentence naming the record path.
        message: String,
    },
    /// A read or parse this program leaves to today's program.
    HandOver,
}

/// What this computer keeps about one AWS machine that destroy reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AwsMachineRecord = { region: string; scheduleName?: string };
/// ```
pub(crate) struct AwsMachineRecord {
    /// Region the record names.
    pub(crate) region: String,
    /// Schedule name the record names,
    /// when it names one.
    pub(crate) schedule_name: Option<String>,
}

/// What stands under one machine's name on this host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderState = 'absent' | 'local-machine' | 'left-over';
/// ```
#[derive(Clone, Copy)]
enum FolderState {
    /// Nothing stands at the path.
    Absent,
    /// A folder holding a local machine's records stands there.
    LocalMachine,
    /// A folder that is no local machine's stands there.
    LeftOver,
}

/// Whether a path exists as today's `pathExists` reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pathExists(path) { try { await access(path); return true; } catch (e) { if (e.code === 'ENOENT' || e.code === 'ENOTDIR') return false; throw e; } }
/// ```
fn path_exists(path: &Path) -> Result<bool, String> {
    return match fs::metadata(path) {
        Ok(_) => Ok(true),
        Err(error)
            if error.kind() == ErrorKind::NotFound || error.kind() == ErrorKind::NotADirectory =>
        {
            Ok(false)
        }
        Err(error) => Err(format!("{error}")),
    };
}

/// Whether a folder holds any of a local machine's record files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function folderHoldsMachineRecords({ folder }) { try { return (await readdir(folder)).some((entry) => MACHINE_RECORD_FILES.includes(entry)); } catch (e) { if (isAbsentPathError(e)) return false; throw e; } }
/// ```
fn folder_holds_records(folder: &Path) -> Result<bool, String> {
    let entries = match fs::read_dir(folder) {
        Ok(found) => found,
        Err(error)
            if error.kind() == ErrorKind::NotFound || error.kind() == ErrorKind::NotADirectory =>
        {
            return Ok(false);
        }
        Err(error) => return Err(format!("{error}")),
    };
    for entry in entries {
        let item = match entry {
            Ok(found) => found,
            Err(error) => return Err(format!("{error}")),
        };
        let file_name = item.file_name();
        let text = file_name.to_string_lossy();
        if MACHINE_RECORD_FILES.contains(&text.as_ref()) {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What stands under one machine's name,
/// or nothing when the probe cannot tell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function folderState({ name }) { const folder = machineFolder({ name }); if (!(await pathExists(folder))) return 'absent'; return (await folderHoldsMachineRecords({ folder })) ? 'local-machine' : 'left-over'; }
/// ```
fn folder_state(folder: &Path) -> Option<FolderState> {
    return match path_exists(folder) {
        Err(_) => None,
        Ok(false) => Some(FolderState::Absent),
        Ok(true) => match folder_holds_records(folder) {
            Err(_) => None,
            Ok(true) => Some(FolderState::LocalMachine),
            Ok(false) => Some(FolderState::LeftOver),
        },
    };
}

/// Whether the host folder can be probed before any request goes out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readable = await folderState(...) !== undefined;
/// ```
pub(crate) fn folder_readable(folder: &Path) -> bool {
    return folder_state(folder).is_some();
}

/// Read one machine's AWS record file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readAwsRecord(name) { try { const parsed = JSON.parse(await readFile(recordPath(name), 'utf8')); if (!isMachineRecord(parsed)) throw new Error(`${recordPath(name)} holds no record of a machine; remove it by hand`); return parsed; } catch (e) { if (isAbsent(e)) return NO_AWS_RECORD; throw e; } }
/// ```
pub(crate) fn read_machine_record(
    data_dir: &Path,
    name: &str,
) -> RecordRead {
    // What: the record file's path under the AWS data folder.
    // Why:  today's program reads every machine record from this one place.
    let folder: PathBuf = data_dir.join("machines");
    let path: PathBuf = folder.join(format!("{name}.json"));
    let bytes: Vec<u8> = match fs::read(path.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return RecordRead::Absent,
        Err(_) => return RecordRead::HandOver,
    };
    // What: the parsed JSON value,
    // or a hand-over when the text is not JSON.
    // Why:  Node's parse refusal words differ from ours, and no request went out yet.
    let Ok(value) = serde_json::from_slice::<Value>(bytes.as_slice()) else {
        return RecordRead::HandOver;
    };
    let Some(object) = value.as_object() else {
        return RecordRead::Refused {
            message: wrong_record_sentence(path.display().to_string().as_str()),
        };
    };
    // What: whether the three required fields are all text.
    // Why:  today's `isMachineRecord` checks exactly these.
    let plain: bool = object.get("name").map(Value::is_string).unwrap_or(false)
        && object.get("region").map(Value::is_string).unwrap_or(false)
        && object.get("endsAt").map(Value::is_string).unwrap_or(false);
    if !plain {
        return RecordRead::Refused {
            message: wrong_record_sentence(path.display().to_string().as_str()),
        };
    }
    // What: the region the record names.
    // Why:  destroy asks that region first for the machine.
    let region: String = match object.get("region").and_then(Value::as_str) {
        Some(found) => found.to_owned(),
        None => {
            return RecordRead::Refused {
                message: wrong_record_sentence(path.display().to_string().as_str()),
            };
        }
    };
    // What: the schedule name the record carries,
    // or nothing when it carries none.
    // Why:  a record with a schedule tells delete to skip listing schedules and templates.
    let schedule_name: Option<String> = match object.get("scheduleName") {
        None => None,
        Some(Value::String(found)) => Some(found.clone()),
        Some(_) => return RecordRead::HandOver,
    };
    return RecordRead::Present {
        record: AwsMachineRecord {
            region,
            schedule_name,
        },
    };
}

/// Forget one machine's AWS machine record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(recordPath(name), { force: true });
/// ```
pub(crate) fn remove_machine_record(
    data_dir: &Path,
    name: &str,
) -> Result<(), String> {
    // What: the record file's path.
    // Why:  the destroy removes exactly this file.
    let path: PathBuf = data_dir.join("machines").join(format!("{name}.json"));
    return match fs::remove_file(path.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("{error}")),
    };
}

/// Remove one machine's provider record and its temporary files as today's store does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeProviderRecord(name) { const path = providerRecordPath({ dir, name }); try { await unlink(path); } catch (e) { if (e.code === 'ENOENT') return; throw e; } await removeTemps(name); }
/// ```
pub(crate) fn remove_provider_record(
    records_dir: &Path,
    name: &str,
) -> Result<(), String> {
    // What: the refusal today's path check throws for a name it refuses.
    // Why:  today's `providerRecordPath` validates before it unlinks,
    // even when no record stands.
    if let Some(message) = gcloud_name_error(name) {
        return Err(message);
    }
    // What: the record file's path.
    // Why:  the store removes this file first.
    let path: PathBuf = records_dir.join(format!("{name}.json"));
    match fs::remove_file(path.as_path()) {
        Ok(()) => {}
        // An absent record ends today's remove before its temporary files are looked for.
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("{error}")),
    }
    // What: the record folder's entries.
    // Why:  a crash before a rename may have left temporary files to remove.
    let entries = match fs::read_dir(records_dir) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("{error}")),
    };
    // What: the prefix and suffix of one temporary file of this name.
    // Why:  only this machine's temporary files are removed.
    let prefix: String = format!(".{name}.");
    for entry in entries {
        let item = match entry {
            Ok(found) => found,
            Err(error) => return Err(format!("{error}")),
        };
        let file_name = item.file_name();
        let text = file_name.to_string_lossy();
        if text.starts_with(prefix.as_str()) && text.ends_with(".tmp") {
            match fs::remove_file(item.path()) {
                Ok(()) => {}
                // A vanished temporary file ends the loop as today's catch ignores it.
                Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
                Err(error) => return Err(format!("{error}")),
            }
        }
    }
    return Ok(());
}

/// Count regular files under one machine's shared folder at any depth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sharedFolderFileCount(folder) { try { return (await readdir(join(folder, 'shared'), { recursive: true, withFileTypes: true })).filter((e) => e.isFile()).length; } catch (e) { if (isAbsentPathError(e)) return 0; throw e; } }
/// ```
fn count_shared_files(shared: &Path) -> Result<usize, String> {
    // What: folders still to read.
    // Why:  an explicit stack walks any depth without recursion.
    let mut pending: Vec<PathBuf> = vec![shared.to_path_buf()];
    let mut count: usize = 0;
    while let Some(folder) = pending.pop() {
        let entries = match fs::read_dir(folder.as_path()) {
            Ok(found) => found,
            Err(error)
                if error.kind() == ErrorKind::NotFound
                    || error.kind() == ErrorKind::NotADirectory =>
            {
                continue;
            }
            Err(error) => return Err(format!("{error}")),
        };
        for entry in entries {
            let item = match entry {
                Ok(found) => found,
                Err(error) => return Err(format!("{error}")),
            };
            let kind = match item.file_type() {
                Ok(found) => found,
                Err(error) => return Err(format!("{error}")),
            };
            if kind.is_dir() {
                pending.push(item.path());
            } else if kind.is_file() {
                count += 1;
            }
        }
    }
    return Ok(count);
}

/// Remove the host folder this computer kept under one AWS machine's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeCloudMachineFolder({ kind, name, rl }) { const state = await folderState({ name }); if (state === 'absent') return false; if (state === 'local-machine') throw new Error(...); await removeMachineFolder({ name, rl }); return true; }
/// ```
pub(crate) fn remove_cloud_machine_folder(
    who: &WhoAsked,
    folder: &Path,
    name: &str,
) -> Result<bool, String> {
    // What: what this host keeps under the machine's name.
    // Why:  the folder goes only when it is there and is no local machine's.
    let state: FolderState = match folder_state(folder) {
        Some(found) => found,
        None => {
            return Err(format!(
                "{}: the folder could not be read",
                folder.display()
            ));
        }
    };
    if let FolderState::Absent = state {
        return Ok(false);
    }
    if let FolderState::LocalMachine = state {
        return Err(local_machine_sentence(
            folder.display().to_string().as_str(),
            name,
        ));
    }
    // What: files the shared folder holds before the folder goes.
    // Why:  the destroy reports them so a person can pull one out first.
    let shared: PathBuf = folder.join("shared");
    let shared_files: usize = count_shared_files(shared.as_path())?;
    if shared_files > 0 {
        // What: the word for one or several files.
        // Why:  today's sentence says `file` for one and `files` for more.
        let word: &str = if shared_files == 1 { "file" } else { "files" };
        say_info(
            who,
            format!(
                "the shared folder of {name} held {shared_files} {word}, which a destroy takes with the machine; pull a file you want to keep before destroying"
            ),
        );
    }
    // What: the folder's own kind before removal.
    // Why:  a folder is removed recursively and another path is removed as one file.
    match fs::symlink_metadata(folder) {
        Ok(metadata) => {
            if metadata.is_dir() {
                if let Err(error) = fs::remove_dir_all(folder) {
                    return Err(format!("{error}"));
                }
            } else if let Err(error) = fs::remove_file(folder) {
                return Err(format!("{error}"));
            }
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{error}")),
    }
    return Ok(true);
}
