//! What:
//!  The append-only install log inside one transaction's private stage:
//!  one synced JSON line per batch of intents and one per batch of proven creations.
//! Why:
//!  The journal header changes only with the phase,
//! so the per-batch records live here;
//!  bytes written then grow with the entry count instead of with the square of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await using opened = await openInstallLog(stageContainer);
//! await opened.log.appendIntents(paths);
//! ```

// What:
//  Whether a byte is a line feed.
// Why:
//   A line of the log counts only once its line feed was written.
//
// The answer is the shared one: `is_line_feed_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte;

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::{
    list_fragment,
    read_path_list,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    failure_with_cause,
    raw_failure_of,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_entry::InstalledPath;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_encoding_and_validation::{
    encode_installed_entry,
    installed_entry,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_private_path::{
    Role,
    assert_private_path,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::assert_safe_repository_path;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The install-log file name inside a stage container.
/// Why:
///   Recovery finds the log by this name,
/// so both wrappers must agree on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INSTALL_LOG_NAME = 'install-log.jsonl';
/// ```
pub const INSTALL_LOG_NAME: &str = "install-log.jsonl";

/// What:
///  The records an existing log holds.
/// Why:
///   An interrupted installation resumes from exactly these claims and creations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstallLogRecords = { intendedEntries: string[]; createdEntries: InstalledWorktreePath[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct InstallLogRecords {
    /// Selected paths claimed before destination mutation,
    /// in claim order.
    pub intended: Vec<Vec<u8>>,
    /// Paths proven created,
    /// in creation order.
    pub created: Vec<InstalledPath>,
}

/// What:
///  The append handle of one log.
/// Why:
///   Each append is synced before the caller mutates the destination,
/// so a crash leaves the claim on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstallLog = { appendIntents(paths): Promise<void>; appendCreations(entries): Promise<void> };
/// ```
#[derive(Debug)]
pub struct InstallLog {
    /// The log file,
    /// opened for appending without following links.
    file: std::fs::File,
    /// The log's path,
    /// named in every diagnostic.
    path: PathBuf,
}

/// What:
///  An open log together with what it already held.
/// Why:
///   The caller seeds its claim and creation sets from the recorded part before it installs anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { log: InstallLog; recorded: InstallLogRecords }
/// ```
#[derive(Debug)]
pub struct OpenedLog {
    /// The append handle.
    pub log: InstallLog,
    /// The records already in the log.
    pub recorded: InstallLogRecords,
}

/// What:
///  The error for an install log with a line that is not what the writer wrote.
/// Why:
///   A log that cannot be read in full cannot say which paths the install touched,
/// so recovery refuses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Error(`monochromatic-git-policy-cli: worktree-copy install log is corrupt: ${quote(path)}.`)
/// ```
fn corrupt_install_log(path: &Path) -> WorktreeCopyError {
    return failure_with_cause(
        format!(
            "monochromatic-git-policy-cli: worktree-copy install log is corrupt: {}.",
            quote(path.to_string_lossy().as_ref())
        )
        .as_str(),
        None,
    );
}

/// What:
///  One line's records.
/// Why:
///   A line carries either intents or creations,
/// never both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseLine({ line, path }): InstallLogRecords;
/// ```
fn parse_line(
    line: &str,
    path: &Path,
) -> Result<InstallLogRecords, WorktreeCopyError> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
        return Err(corrupt_install_log(path));
    };
    let Some(object) = value.as_object() else {
        return Err(corrupt_install_log(path));
    };
    if object.contains_key("intended") || object.contains_key("intendedHex") {
        let Some(names) = read_path_list(&value, "intended") else {
            return Err(corrupt_install_log(path));
        };
        for name in &names {
            assert_safe_repository_path(name.as_slice())?;
        }
        return Ok(InstallLogRecords {
            intended: names,
            created: Vec::new(),
        });
    }
    if let Some(created) = object.get("created").and_then(serde_json::Value::as_array) {
        let Some(entries) = created
            .iter()
            .map(installed_entry)
            .collect::<Option<Vec<InstalledPath>>>()
        else {
            return Err(corrupt_install_log(path));
        };
        for entry in &entries {
            assert_safe_repository_path(entry.relative_path.as_slice())?;
        }
        return Ok(InstallLogRecords {
            intended: Vec::new(),
            created: entries,
        });
    }
    return Err(corrupt_install_log(path));
}

/// What:
///  The records of every complete line,
/// and the byte length those lines span.
/// Why:
///   A trailing fragment without its line feed is an append the owner never finished;
/// it is not a record.
/// The log is read through the plain-file reader,
/// which waits for no writer and follows no link,
/// so a
///  name some other process of this user left as a named pipe in the stage is refused at once instead of
///  holding every later command of the copy on an open that waits for a writer that may never come
///  ("nothing should ever wait forever or indefinitely");
/// the read has no length limit because the log grows
///  with the entries one install recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readCompleteRecords(path): Promise<{ records; completeLength; totalLength }>;
/// ```
fn read_complete_records(path: &Path) -> Result<(InstallLogRecords, u64, u64), WorktreeCopyError> {
    assert_private_path(path, Role::JournalFile)?;
    let mut opened: std::fs::File =
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file(path).map_err(raw_failure_of)?;
    let mut content: Vec<u8> = Vec::new();
    std::io::Read::read_to_end(&mut opened, &mut content).map_err(raw_failure_of)?;
    let complete_length: usize = match content.iter().rposition(is_line_feed_byte) {
        Some(index) => index + 1,
        None => 0,
    };
    // Every complete line is text this wrapper wrote; a byte that is not text is damage, not a path with a replacement.
    let Ok(text) = String::from_utf8(content[..complete_length].to_vec()) else {
        return Err(corrupt_install_log(path));
    };
    let mut records: InstallLogRecords = InstallLogRecords::default();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: InstallLogRecords = parse_line(line, path)?;
        records.intended.extend(parsed.intended);
        records.created.extend(parsed.created);
    }
    return Ok((records, complete_length as u64, content.len() as u64));
}

/// What:
///  Opens the log of one stage,
/// returning what it already records and truncating any unfinished append.
/// Why:
///   Resumption must see every claim and creation,
/// and new records must start on a fresh line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using opened = await openInstallLog(stageContainer);
/// ```
pub fn open_install_log(stage_container: &Path) -> Result<OpenedLog, WorktreeCopyError> {
    let path: PathBuf = stage_container.join(INSTALL_LOG_NAME);
    let existed: bool = std::fs::symlink_metadata(path.as_path()).is_ok();
    let (recorded, complete_length, total_length) = if existed {
        read_complete_records(path.as_path())?
    } else {
        (InstallLogRecords::default(), 0, 0)
    };
    let opened: std::io::Result<std::fs::File> = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        // `O_NONBLOCK` keeps an append from waiting for a reader of a name that is no file at all, and `O_NOFOLLOW`
        //  keeps the append off a link some other process of this user left in the stage.
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .mode(0o600)
        .open(path.as_path());
    let file: std::fs::File = match opened {
        Ok(file) => file,
        Err(error) => {
            let message: String = format!(
                "monochromatic-git-policy-cli: could not open worktree-copy install log {}.",
                quote(path.to_string_lossy().as_ref())
            );
            return Err(failure_with_cause(message.as_str(), Some(&error)));
        }
    };
    if complete_length < total_length {
        file.set_len(complete_length).map_err(raw_failure_of)?;
    }
    return Ok(OpenedLog {
        log: InstallLog {
            file,
            path,
        },
        recorded,
    });
}

impl InstallLog {
    /// Appends one line,
    /// published to every other process and flushed by nobody;
    /// an empty batch writes nothing.
    /// The line names what the copy is about to create,
    /// which a power cut can lose without losing a byte of a person's:
    /// the source keeps every entry,
    /// and the record of an unfilled worktree names the worktree
    /// (`SPEC.md`,
    /// "The records an add writes for itself").
    fn append_line(
        &mut self,
        line: &str,
    ) -> Result<(), WorktreeCopyError> {
        let written: std::io::Result<()> = self.file.write_all(line.as_bytes());
        if let Err(error) = written {
            let message: String = format!(
                "monochromatic-git-policy-cli: could not persist worktree-copy install log {}.",
                quote(self.path.to_string_lossy().as_ref())
            );
            return Err(failure_with_cause(message.as_str(), Some(&error)));
        }
        return Ok(());
    }

    /// Durably appends the selected paths one batch is about to create.
    pub fn append_intents(
        &mut self,
        relative_paths: &[Vec<u8>],
    ) -> Result<(), WorktreeCopyError> {
        if relative_paths.is_empty() {
            return Ok(());
        }
        let line: String = format!("{{{}}}\n", list_fragment("intended", relative_paths));
        return self.append_line(line.as_str());
    }

    /// Durably appends the identities of the paths one batch created.
    pub fn append_creations(
        &mut self,
        entries: &[InstalledPath],
    ) -> Result<(), WorktreeCopyError> {
        if entries.is_empty() {
            return Ok(());
        }
        let encoded: Vec<String> = entries.iter().map(encode_installed_entry).collect();
        let line: String = format!("{{\"created\":[{}]}}\n", encoded.join(","));
        return self.append_line(line.as_str());
    }
}

/// Install-log controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_install_log_tests.rs"]
mod tests;
