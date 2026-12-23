//! What:
//!     Loading the takeover record only after its folder and file trust checks pass,
//!     and checking that its folders are the ones this PC controls.
//! Why:
//!     An ordinary user can create the data folder and a made-up record on a PC without wfwc,
//!     while a trusted unfinished record must not choose arbitrary program or data folders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function loadTakeoverRecord(dataFolder: string, recordPath: string): JournalLoad
//! ```

/// What:
///     `Path, PathBuf` name file and folder places as borrowed or owned paths.
/// Why:
///     The record loader checks and reads the data folder and journal file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path, PathBuf } from 'std::path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `TakeoverJournal, parse_journal` read the journal values from trusted JSON text.
/// Why:
///     The record is parsed only after its owner,
///     rights and links are trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverJournal, parse_journal } from 'crate::takeover_journal';
/// ```
use crate::takeover_journal::{
    TakeoverJournal,
    parse_journal,
};
/// What:
///     `check_takeover_record_trust` decides whether the record and folder may be trusted.
/// Why:
///     The same owner,
///     rights and link rules protect watches and the takeover record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { check_takeover_record_trust } from 'crate::takeover_trust';
/// ```
use crate::takeover_trust::check_takeover_record_trust;
/// What:
///     `is_reparse_point, check_data_folder_at, repair_data_folder_at` move an untrusted data folder aside and repair its rights.
/// Why:
///     Without an older version a made-up record and its folder must not block setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { is_reparse_point, check_data_folder_at, repair_data_folder_at } from 'crate::win::acl_data_folder';
/// ```
use crate::win::acl_data_folder::{
    check_data_folder_at,
    is_reparse_point,
    repair_data_folder_at,
};
/// What:
///     `detect_older_installation` says whether an older wfwc installation exists.
/// Why:
///     An untrusted record is refused with an older version and put aside without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detect_older_installation } from 'crate::win::older_service_check';
/// ```
use crate::win::older_service_check::detect_older_installation;
/// What:
///     `inspect_takeover_record_trust, read_trusted_record` inspect the record without following links and read it safely.
/// Why:
///     A made-up record made by an ordinary user must never be parsed or acted on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { inspect_takeover_record_trust, read_trusted_record } from 'crate::win::takeover_check';
/// ```
use crate::win::takeover_check::{
    inspect_takeover_record_trust,
    read_trusted_record,
};
/// What:
///     `configured_service, parse_service_program` read the installed service program folder.
/// Why:
///     A trusted record may name only the installed service folder or the standard program folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configured_service, parse_service_program } from 'crate::win::takeover_service';
/// ```
use crate::win::takeover_service::{
    configured_service,
    parse_service_program,
};
/// What:
///     `WindowsPath` compares Windows folder names without regard to letter case.
/// Why:
///     The service text and the record text may spell the same folder differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;

/// What:
///     `JournalLoad` says whether a trusted record exists and whether trust refused it.
/// Why:
///     Plan shows refusal reasons while apply and rollback stop before doing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JournalLoad = { kind: 'absent' } | { kind: 'refused'; problems: string[] }
///   | { kind: 'trusted'; journal: TakeoverJournal };
/// ```
pub(crate) enum JournalLoad {
    /// No trusted record exists.
    Absent,
    /// The data folder or record failed the owner,
    /// rights or link check.
    Refused {
        /// Why the record must not be read or believed.
        problems: Vec<String>,
    },
    /// The record passed trust and folder checks.
    Trusted {
        /// The trusted journal to resume or roll back.
        journal: Box<TakeoverJournal>,
    },
}

/// What:
///     `standard_program_folder` returns `%ProgramFiles%\wfwc`.
/// Why:
///     A trusted record may always name the standard install folder when no service names another one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standardProgramFolder(): string
/// ```
pub(crate) fn standard_program_folder() -> PathBuf {
    let base: PathBuf = std::env::var_os("ProgramFiles")
        .map(PathBuf::from)
        .unwrap_or_else(|| return PathBuf::from(r"C:\Program Files"));
    return base.join("wfwc");
}

/// What:
///     `record_program_folder_allowed` checks one record program folder against the service and standard folder.
/// Why:
///     A trusted record must not place programs in an arbitrary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordProgramFolderAllowed(folder: string): boolean
/// ```
fn record_program_folder_allowed(folder: &str) -> Result<(), String> {
    let record: WindowsPath = WindowsPath::new(folder);
    let standard: PathBuf = standard_program_folder();
    if record == WindowsPath::new(standard.to_string_lossy().as_ref()) {
        return Ok(());
    }
    let config = configured_service()
        .map_err(|error| return format!("cannot read the installed wfwc service: {error}"))?;
    if let Some(entry) = config {
        let program: String = parse_service_program(entry.binary_path.as_str());
        if !program.trim().is_empty()
            && let Some(parent) = Path::new(program.as_str()).parent()
            && record == WindowsPath::new(parent.to_string_lossy().as_ref())
        {
            return Ok(());
        }
    }
    return Err(format!(
        "the takeover record names program folder {folder}, which is not the installed service folder or {}",
        standard.display()
    ));
}

/// What:
///     `UntrustedRecordAction` says whether an untrusted record was refused or put aside.
/// Why:
///     With an older version setup stops with its reason;
///     without one setup goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UntrustedRecordAction = { kind: 'refused'; problems: string[] } | { kind: 'put_aside'; names: string[] };
/// ```
pub(crate) enum UntrustedRecordAction {
    /// An older version exists so the untrusted record is refused.
    Refused {
        /// Why the record failed trust and what the person can do.
        problems: Vec<String>,
    },
    /// No older version exists so the record and folder were put aside.
    PutAside {
        /// The new names of the items moved aside.
        names: Vec<String>,
    },
}

/// What:
///     `unique_sibling` builds a non-existing sibling path with the `.untrusted` suffix.
/// Why:
///     Putting an item aside must never overwrite an earlier kept item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uniqueSibling(path: string): string
/// ```
fn unique_sibling(path: &Path) -> Result<(PathBuf, String), String> {
    let parent: &Path = path.parent().unwrap_or_else(|| return Path::new("."));
    let base: String = path
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut target_name: String = format!("{base}.untrusted");
    let mut counter: u32 = 1;
    while parent.join(target_name.as_str()).exists() {
        target_name = format!("{base}.untrusted-{counter}");
        counter = counter.saturating_add(1);
    }
    return Ok((parent.join(target_name.as_str()), target_name));
}

/// What:
///     `put_untrusted_record_aside` renames the untrusted record or folder aside and leaves a clean folder.
/// Why:
///     An ordinary user's made-up record must not stop wfwc setup on a PC without an older version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putUntrustedRecordAside(dataFolder: string, recordPath: string): string[]
/// ```
pub(crate) fn put_untrusted_record_aside(
    data_folder: &Path,
    record_path: &Path,
) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = Vec::new();
    if is_reparse_point(data_folder)? {
        let (target, name) = unique_sibling(data_folder)?;
        std::fs::rename(data_folder, target.as_path())
            .map_err(|error| return format!("cannot move the data folder link aside: {error}"))?;
        names.push(name);
        repair_data_folder_at(data_folder, record_path)?;
        return Ok(names);
    }
    if !data_folder.exists() {
        if std::fs::symlink_metadata(record_path).is_ok() {
            let (target, name) = unique_sibling(record_path)?;
            std::fs::rename(record_path, target.as_path()).map_err(|error| {
                return format!("cannot move the takeover record aside: {error}");
            })?;
            names.push(name);
        }
        return Ok(names);
    }
    let report = repair_data_folder_at(data_folder, record_path)?;
    if report.repaired {
        names.extend(report.renamed);
        return Ok(names);
    }
    if std::fs::symlink_metadata(record_path).is_ok() {
        let (target, name) = unique_sibling(record_path)?;
        std::fs::rename(record_path, target.as_path())
            .map_err(|error| return format!("cannot move the takeover record aside: {error}"))?;
        names.push(name);
    }
    return Ok(names);
}

/// What:
///     `describe_untrusted_record_put_aside` lists the names a later put-aside would use without changing anything.
/// Why:
///     `takeover-plan` only looks and may run without permission to rename files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeUntrustedRecordPutAside(dataFolder: string, recordPath: string): string[]
/// ```
pub(crate) fn describe_untrusted_record_put_aside(
    data_folder: &Path,
    record_path: &Path,
) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    if let Ok(true) = is_reparse_point(data_folder) {
        if let Ok((_, name)) = unique_sibling(data_folder) {
            names.push(name);
        }
        return names;
    }
    if !data_folder.exists() {
        if std::fs::symlink_metadata(record_path).is_ok()
            && let Ok((_, name)) = unique_sibling(record_path)
        {
            names.push(name);
        }
        return names;
    }
    if check_data_folder_at(data_folder).is_err() {
        let mut used: Vec<String> = Vec::new();
        if let Ok(entries) = std::fs::read_dir(data_folder) {
            for item in entries {
                let Ok(entry) = item else {
                    continue;
                };
                let base: String = entry.file_name().to_string_lossy().into_owned();
                let mut target_name: String = format!("{base}.untrusted");
                let mut counter: u32 = 1;
                while data_folder.join(target_name.as_str()).exists()
                    || used.iter().any(|known| return *known == target_name)
                {
                    target_name = format!("{base}.untrusted-{counter}");
                    counter = counter.saturating_add(1);
                }
                used.push(target_name.clone());
                names.push(target_name);
            }
        }
        if names.is_empty()
            && let Ok((_, name)) = unique_sibling(record_path)
        {
            names.push(name);
        }
        return names;
    }
    if std::fs::symlink_metadata(record_path).is_ok()
        && let Ok((_, name)) = unique_sibling(record_path)
    {
        names.push(name);
    }
    return names;
}

/// What:
///     `plan_untrusted_record` says what a plan would put aside without changing files.
/// Why:
///     A plan must only look,
///     and setup can go on when no older version exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planUntrustedRecord(currentExe: string, dataFolder: string, recordPath: string, problems: string[]): UntrustedRecordAction
/// ```
pub(crate) fn plan_untrusted_record(
    current_exe: &Path,
    data_folder: &Path,
    record_path: &Path,
    mut problems: Vec<String>,
) -> Result<UntrustedRecordAction, String> {
    if detect_older_installation(current_exe)?.is_some() {
        problems.push(format!(
            "remove the untrusted takeover record and data folder {} by hand, or ask an administrator to, then try again",
            data_folder.display()
        ));
        return Ok(UntrustedRecordAction::Refused {
            problems,
        });
    }
    let names: Vec<String> = describe_untrusted_record_put_aside(data_folder, record_path);
    return Ok(UntrustedRecordAction::PutAside {
        names,
    });
}

/// What:
///     `put_untrusted_record_aside_if_needed` puts an untrusted record aside during administrator install.
/// Why:
///     Install repairs the folder and must also put a link or bad record in a trusted folder aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putUntrustedRecordAsideIfNeeded(dataFolder: string, recordPath: string): string[]
/// ```
pub(crate) fn put_untrusted_record_aside_if_needed(
    data_folder: &Path,
    record_path: &Path,
) -> Result<Vec<String>, String> {
    let Some(trust) = inspect_takeover_record_trust(data_folder, record_path)? else {
        return Ok(Vec::new());
    };
    if check_takeover_record_trust(&trust).is_empty() {
        return Ok(Vec::new());
    }
    return put_untrusted_record_aside(data_folder, record_path);
}

/// What:
///     `resolve_untrusted_record` refuses with an older version and puts the item aside without one.
/// Why:
///     The same rule protects every takeover command and the setup path behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveUntrustedRecord(currentExe: string, dataFolder: string, recordPath: string, problems: string[]): UntrustedRecordAction
/// ```
pub(crate) fn resolve_untrusted_record(
    current_exe: &Path,
    data_folder: &Path,
    record_path: &Path,
    mut problems: Vec<String>,
) -> Result<UntrustedRecordAction, String> {
    if detect_older_installation(current_exe)?.is_some() {
        problems.push(format!(
            "remove the untrusted takeover record and data folder {} by hand, or ask an administrator to, then try again",
            data_folder.display()
        ));
        return Ok(UntrustedRecordAction::Refused {
            problems,
        });
    }
    let names: Vec<String> = put_untrusted_record_aside(data_folder, record_path)?;
    return Ok(UntrustedRecordAction::PutAside {
        names,
    });
}

/// What:
///     `load_takeover_record` checks trust first,
///     then reads and validates the record's folder names.
/// Why:
///     No record text is parsed before trust,
///     and a trusted record cannot point the takeover at another folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadTakeoverRecord(dataFolder: string, recordPath: string): JournalLoad
/// ```
pub(crate) fn load_takeover_record(
    data_folder: &Path,
    record_path: &Path,
) -> Result<JournalLoad, String> {
    let Some(trust) = inspect_takeover_record_trust(data_folder, record_path)? else {
        return Ok(JournalLoad::Absent);
    };
    let problems: Vec<String> = check_takeover_record_trust(&trust);
    if !problems.is_empty() {
        return Ok(JournalLoad::Refused {
            problems,
        });
    }
    let metadata = match std::fs::symlink_metadata(record_path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(JournalLoad::Absent);
        }
        Err(error) => {
            return Err(format!(
                "cannot inspect the takeover record {}: {error}",
                record_path.display()
            ));
        }
    };
    if !metadata.file_type().is_file() {
        return Ok(JournalLoad::Refused {
            problems: vec!["the takeover record is not a regular file".to_string()],
        });
    }
    let text: String = read_trusted_record(record_path)?;
    let journal: TakeoverJournal = parse_journal(text.as_str())?;
    let actual_data: WindowsPath = WindowsPath::new(data_folder.to_string_lossy().as_ref());
    let recorded_data: WindowsPath = WindowsPath::new(journal.data_folder.as_str());
    if actual_data != recorded_data {
        return Err(format!(
            "the takeover record names data folder {}, not {}; nothing was changed",
            journal.data_folder,
            data_folder.display()
        ));
    }
    record_program_folder_allowed(journal.program_folder.as_str())?;
    return Ok(JournalLoad::Trusted {
        journal: Box::new(journal),
    });
}

/// What:
///     `mod tests` declares the Windows-only tests for putting records aside.
/// Why:
///     Moving an untrusted record and folder aside is a Windows file and ACL operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_record_tests.rs` beside `takeover_record.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_record_tests.rs"]
mod tests;
