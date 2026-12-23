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
///     The record is parsed only after its owner, rights and links are trusted.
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
///     The same owner, rights and link rules protect watches and the takeover record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { check_takeover_record_trust } from 'crate::takeover_trust';
/// ```
use crate::takeover_trust::check_takeover_record_trust;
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
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(JournalLoad::Absent),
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
    let actual_data: WindowsPath =
        WindowsPath::new(data_folder.to_string_lossy().as_ref());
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
