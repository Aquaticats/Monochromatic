//! What:
//!  The names in a merge record folder that are records,
//!  separate from the claim siblings beside them.
//! Why:
//!  Every reader of the folder asks the same question,
//!  and a claim or its private clearing name must never be settled or reported as a merge record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const isMergeRecordName = (name: string) => name.endsWith('.json') && !name.startsWith('.') && !name.includes('.claim');
//! ```

/// What:
///  Whether a name in the merge record folder is a record and not a claim or its private aside.
/// Why:
///  `<record>.claim` and `.claim-clearing-*` are siblings of a record,
///  never records a reader settles or lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMergeRecordName = (name) => name.endsWith('.json') && !name.startsWith('.') && !name.includes('.claim');
/// ```
pub(crate) fn is_merge_record_name(name: &str) -> bool {
    return name.ends_with(".json") && !name.starts_with('.') && !name.contains(".claim");
}

/// What:
///  The merge records in this Git directory's folder,
///  sorted by path.
/// Why:
///  Every reader of the folder lists them the same way,
///  ignoring claims and temporary names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listMergeIntents(gitDir: string): Result<string[], RecoveryError>;
/// ```
pub(crate) fn list_merge_intents(
    git_dir: &std::path::Path,
) -> Result<Vec<std::path::PathBuf>, crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError>{
    let directory: std::path::PathBuf = git_dir.join(
        crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::MERGE_INTENT_FOLDER.current,
    );
    let listing: std::fs::ReadDir = match std::fs::read_dir(directory.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(
                crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::io_failure(
                    "listing",
                    directory.as_path(),
                    &error,
                ),
            );
        }
    };
    let mut records: Vec<std::path::PathBuf> = Vec::new();
    for item in listing {
        let entry = match item {
            Ok(entry) => entry,
            Err(error) => {
                return Err(
                    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::io_failure(
                        "listing",
                        directory.as_path(),
                        &error,
                    ),
                );
            }
        };
        if is_merge_record_name(&entry.file_name().to_string_lossy()) {
            records.push(entry.path());
        }
    }
    records.sort();
    return Ok(records);
}
