//! What:
//!  The exact JSON encoding of one destination's linked-worktree copy journal,
//! and the strict reading and validation of every field recovery will act on.
//! Why:
//!  A crash can happen after any step,
//! so the journal must say which phase the copy reached and which paths it may have touched,
//! and recovery must never act on a journal it cannot prove is its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const text = encodeJournal(journal);
//! const journal = parseJournal(text, path, journalRoot); // throws when any field is not what the encoder writes
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::{
    HEX_SUFFIX,
    field_fragment,
    hex_of_path,
    list_fragment,
    read_field,
    read_path_field,
    read_path_list,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    failure_with_cause,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_entry::InstalledPath;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_names_and_shapes::Journal;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_names_and_shapes::Phase;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::assert_safe_repository_path;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_stage_prefix::STAGE_PREFIX;
use std::path::Path;

/// What:
///  One root of a journal as the two fields that hold it:
/// the path's text when text spells every byte of it,
/// and its bytes in hexadecimal always.
/// Why:
///   The text field is what the release installed before the bytes field reads,
/// so it is written only when it names the same directory;
/// a path that is not text has no such spelling,
/// and leaving the field out makes that release refuse the record instead of acting on the replacement characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = path.toString(); return [...(Buffer.from(text).equals(Buffer.from(path)) ? [`"${key}":${JSON.stringify(text)}`] : []), `"${key}Hex":${JSON.stringify(hexOfPath(path))}`];
/// ```
fn root_fields(
    key: &str,
    path: &Path,
) -> Vec<String> {
    let mut fields: Vec<String> = Vec::new();
    if let Some(text) = path.to_str() {
        fields.push(format!("\"{key}\":{}", quote(text)));
    }
    fields.push(format!(
        "\"{key}{HEX_SUFFIX}\":{}",
        quote(hex_of_path(path).as_str())
    ));
    return fields;
}

/// What:
///  The JSON text of one journal,
/// with the incumbent's key order and a final line feed.
/// Why:
///   The incumbent reads these bytes,
/// so the order and spelling must match its `JSON.stringify` output.
/// Each root keeps its text field where it was,
/// and its bytes field follows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${JSON.stringify(serializedRecord)}\n`
/// ```
pub fn encode_journal(journal: &Journal) -> String {
    let created: Vec<String> = journal
        .created_entries
        .iter()
        .map(encode_installed_entry)
        .collect();
    let mut fields: Vec<String> = Vec::with_capacity(13);
    fields.push(format!("\"createdEntries\":[{}]", created.join(",")));
    fields.push(list_fragment(
        "intendedEntries",
        journal.intended_entries.as_slice(),
    ));
    fields.extend(root_fields(
        "destinationRoot",
        journal.destination_root.as_path(),
    ));
    fields.push(format!("\"phase\":{}", quote(journal.phase.as_str())));
    fields.push(list_fragment(
        "selectedRoots",
        journal.selected_roots.as_slice(),
    ));
    fields.extend(root_fields("sourceRoot", journal.source_root.as_path()));
    fields.extend(root_fields(
        "stageContainer",
        journal.stage_container.as_path(),
    ));
    fields.extend(root_fields("stageRoot", journal.stage_root.as_path()));
    fields.push(String::from("\"version\":1"));
    return format!("{{{}}}\n", fields.join(","));
}

/// What:
///  One created entry as its JSON object,
/// with the incumbent's key order.
/// Why:
///   The install log and the journal share this spelling,
/// so both wrappers read either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ device, inode, relativePath, selected })
/// ```
pub fn encode_installed_entry(entry: &InstalledPath) -> String {
    return format!(
        "{{\"device\":\"{}\",\"inode\":\"{}\",{},\"selected\":{}}}",
        entry.device,
        entry.inode,
        field_fragment("relativePath", entry.relative_path.as_slice()),
        entry.selected
    );
}

/// What:
///  Whether a byte is an ASCII decimal digit.
/// Why:
///   Device and inode numbers are digits only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[0-9]/.test(char)
/// ```
fn is_digit_byte(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// What:
///  Whether a path is absolute and already in lexical canonical form.
/// Why:
///   A journal path that is not canonical could name a different file than the one validated.
/// The check reads the path's bytes,
/// because text loses a byte that is not UTF-8 and could then pass a check the path fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAbsolute(value) && resolve(value) === value
/// ```
pub fn is_canonical_absolute(path: &Path) -> bool {
    let Some(rest) = path_bytes_of(path).strip_prefix(b"/") else {
        return false;
    };
    if rest.is_empty() {
        return true;
    }
    return rest.split(is_separator_byte).all(is_plain_component);
}

/// What:
///  Whether a byte separates the components of a path.
/// Why:
///  The canonical check splits the path's bytes on it,
/// so a name that holds other bytes stays whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// byte === 0x2f
/// ```
fn is_separator_byte(byte: &u8) -> bool {
    return *byte == b'/';
}

/// What:
///  Whether a path component is a plain name:
/// not empty,
/// not `.` and not `..`.
/// Why:
///   A journal path that is not in canonical form could name a different file than the one validated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// component.length > 0 && component !== '.' && component !== '..'
/// ```
fn is_plain_component(component: &[u8]) -> bool {
    return !component.is_empty() && component != b"." && component != b"..";
}

/// What:
///  Whether a text is a canonical decimal identity:
/// digits only,
/// no leading zero.
/// Why:
///   Device and inode numbers are compared as text,
/// so only one spelling of each may exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDecimalIdentity(value: unknown): value is string;
/// ```
pub fn decimal_identity(value: &serde_json::Value) -> Option<u64> {
    let text: &str = value.as_str()?;
    if text.is_empty() || (text.len() > 1 && text.starts_with('0')) {
        return None;
    }
    if !text.bytes().all(is_digit_byte) {
        return None;
    }
    return text.parse::<u64>().ok();
}

/// What:
///  One created-entry object,
/// read strictly.
/// Why:
///   An identity with any wrong type is not an identity monochromatic-git-policy-cli wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isInstalledEntry(value: unknown): value is InstalledWorktreePath;
/// ```
pub fn installed_entry(value: &serde_json::Value) -> Option<InstalledPath> {
    let object = value.as_object()?;
    return Some(InstalledPath {
        device: decimal_identity(object.get("device")?)?,
        inode: decimal_identity(object.get("inode")?)?,
        relative_path: read_path_field(value, "relativePath")?,
        selected: object.get("selected")?.as_bool()?,
    });
}

/// What:
///  The record's fields read strictly,
/// before any path is checked.
/// Why:
///   The shape check refuses every record that a later check would have to guess about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!(isRecord(value) && value.version === 1 && ...)) throw new WorktreeCopyError('... is corrupt ...');
/// ```
fn read_shape(value: &serde_json::Value) -> Option<Journal> {
    let object = value.as_object()?;
    if object.get("version")?.as_f64()? != 1.0 {
        return None;
    }
    let phase: Phase = match object.get("phase")?.as_str()? {
        "staged" => Phase::Staged,
        "installing" => Phase::Installing,
        "complete" => Phase::Complete,
        _ => return None,
    };
    let created_entries: Vec<InstalledPath> = object
        .get("createdEntries")?
        .as_array()?
        .iter()
        .map(installed_entry)
        .collect::<Option<Vec<InstalledPath>>>()?;
    return Some(Journal {
        created_entries,
        intended_entries: read_path_list(value, "intendedEntries")?,
        destination_root: read_field(value, "destinationRoot").ok()?,
        phase,
        selected_roots: read_path_list(value, "selectedRoots")?,
        source_root: read_field(value, "sourceRoot").ok()?,
        stage_container: read_field(value, "stageContainer").ok()?,
        stage_root: read_field(value, "stageRoot").ok()?,
    });
}

/// What:
///  Parses and validates one journal's text,
/// refusing every shape recovery cannot trust.
/// Why:
///   Recovery turns journal paths into deletions,
/// so every relation between the paths is checked first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// validateJournalValue({ value: JSON.parse(text), path, journalRoot });
/// ```
pub fn parse_journal(
    text: &str,
    path: &Path,
    journal_root: &Path,
) -> Result<Journal, WorktreeCopyError> {
    return match parse_journal_reading(text, path, journal_root) {
        Ok(journal) => Ok(journal),
        Err(refusal) => Err(refusal.into_error(path)),
    };
}

/// What:
///  Why a journal's text is not one this release reads.
/// Why:
///   The two kinds end differently:
/// a record whose bytes are not the record this release writes is what an interrupted write leaves,
/// so the command that finds it moves it aside and goes on,
/// while paths that relate the way no writer writes them are refused and kept,
/// because damage cannot produce them and recovery may not act on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JournalRefusal = { kind: 'not-json'; cause: Error } | { kind: 'not-the-shape' } | { kind: 'unsafe'; error: WorktreeCopyError };
/// ```
pub enum JournalRefusal {
    /// The bytes are not JSON at all:
    /// what a write cut short by a crash leaves.
    NotJson(String),
    /// The JSON is not the record this release writes.
    NotTheShape,
    /// The record's own paths name relations no writer writes,
    /// so recovery may not act on it.
    Unsafe(WorktreeCopyError),
}

impl JournalRefusal {
    /// What:
    ///  What one line says about why the record does not read.
    /// Why:
    ///   The notice names the cause in the person's words,
    /// and the refusal a caller reports is built from the same text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refusal.reason()
    /// ```
    pub fn reason(&self) -> String {
        return match self {
            JournalRefusal::NotJson(cause) => {
                format!("its bytes are not the JSON a copy writes ({cause})")
            }
            JournalRefusal::NotTheShape => String::from("it is not a record this release writes"),
            JournalRefusal::Unsafe(error) => error.0.clone(),
        };
    }

    /// What:
    ///  The failure a caller reports when it refuses the record instead of settling it.
    /// Why:
    ///   The sentences a strict reader printed before this classification exist are the ones its controls pin,
    /// so both kinds keep their own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refusal.intoError(path)
    /// ```
    fn into_error(
        self,
        path: &Path,
    ) -> WorktreeCopyError {
        return match self {
            JournalRefusal::NotJson(cause) => {
                let message: String = format!(
                    "monochromatic-git-policy-cli: could not read worktree-copy journal {}.",
                    quote(path.to_string_lossy().as_ref())
                );
                failure_with_cause(message.as_str(), Some(&std::io::Error::other(cause)))
            }
            JournalRefusal::NotTheShape => corrupt(path),
            JournalRefusal::Unsafe(error) => error,
        };
    }
}

/// What:
///  `parse_journal` that says whether a refusal is damage a crash leaves or a record recovery must not act on.
/// Why:
///   The caller decides:
/// damage is settled by the command that found it,
/// and a path relation no writer writes is refused and kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseJournalReading(text, path, root): Journal | JournalRefusal;
/// ```
pub fn parse_journal_reading(
    text: &str,
    path: &Path,
    journal_root: &Path,
) -> Result<Journal, JournalRefusal> {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(parsed) => parsed,
        Err(error) => return Err(JournalRefusal::NotJson(error.to_string())),
    };
    let Some(journal) = read_shape(&value) else {
        return Err(JournalRefusal::NotTheShape);
    };
    return parse_journal_relations(journal, path, journal_root);
}

/// What:
///  The checks on a journal this release parsed but whose paths must relate the way a writer writes them.
/// Why:
///   Recovery turns journal paths into deletions,
/// so every relation between them is checked before any of them is used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseJournalRelations(journal, path, root): Journal;
/// ```
fn parse_journal_relations(
    journal: Journal,
    path: &Path,
    journal_root: &Path,
) -> Result<Journal, JournalRefusal> {
    fn refused(message: String) -> Result<Journal, JournalRefusal> {
        return Err(JournalRefusal::Unsafe(failure_with_cause(
            message.as_str(),
            None,
        )));
    }
    if path.parent() != Some(journal_root) {
        return refused(format!(
            "monochromatic-git-policy-cli: worktree-copy journal escaped private root: {}.",
            quote(path.to_string_lossy().as_ref())
        ));
    }
    for (field, field_value) in [
        ("destinationRoot", journal.destination_root.as_path()),
        ("sourceRoot", journal.source_root.as_path()),
        ("stageContainer", journal.stage_container.as_path()),
        ("stageRoot", journal.stage_root.as_path()),
    ] {
        if !is_canonical_absolute(field_value) {
            return refused(format!(
                "monochromatic-git-policy-cli: worktree-copy journal has unsafe {field}: {}.",
                quote(field_value.to_string_lossy().as_ref())
            ));
        }
    }
    let stage_named: bool = match journal.stage_container.file_name() {
        Some(name) => path_bytes_of(Path::new(name)).starts_with(STAGE_PREFIX.as_bytes()),
        None => false,
    };
    let stage_relation: bool = journal.stage_container.parent()
        == journal.destination_root.parent()
        && stage_named
        && journal.stage_root == journal.stage_container.join("payload");
    if !stage_relation {
        return refused(format!(
            "monochromatic-git-policy-cli: worktree-copy journal has unsafe private stage relation: {}.",
            quote(path.to_string_lossy().as_ref())
        ));
    }
    for selected in &journal.selected_roots {
        // A repository path the selection may not hold is a record no writer writes, not a tear: a cut cannot make a
        // complete JSON object whose paths relate otherwise.
        if let Err(error) = assert_safe_repository_path(selected.as_slice()) {
            return Err(JournalRefusal::Unsafe(error));
        }
    }
    for intended in &journal.intended_entries {
        if let Err(error) = assert_safe_repository_path(intended.as_slice()) {
            return Err(JournalRefusal::Unsafe(error));
        }
    }
    for created in &journal.created_entries {
        if let Err(error) = assert_safe_repository_path(created.relative_path.as_slice()) {
            return Err(JournalRefusal::Unsafe(error));
        }
    }
    let mut created_paths: Vec<&[u8]> = Vec::new();
    for entry in &journal.created_entries {
        created_paths.push(entry.relative_path.as_slice());
    }
    let duplicated: bool = has_duplicates(journal.selected_roots.as_slice())
        || has_duplicates(journal.intended_entries.as_slice())
        || has_duplicates(created_paths.as_slice());
    if duplicated {
        return refused(format!(
            "monochromatic-git-policy-cli: worktree-copy journal contains duplicate repository paths: {}.",
            quote(path.to_string_lossy().as_ref())
        ));
    }
    return Ok(journal);
}

/// What:
///  Whether a list holds the same entry twice.
/// Why:
///   Duplicate claims would make rollback ownership ambiguous.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Set(items).size !== items.length
/// ```
fn has_duplicates<T: AsRef<[u8]>>(items: &[T]) -> bool {
    let mut seen: std::collections::BTreeSet<&[u8]> = std::collections::BTreeSet::new();
    // The loop stops at the first repeated item, as `any` did.
    for item in items {
        if !seen.insert(item.as_ref()) {
            return true;
        }
    }
    return false;
}

/// What:
///  The corruption failure naming one journal.
/// Why:
///   The user learns which file to inspect;
/// the file itself is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new WorktreeCopyError(`monochromatic-git-policy-cli: worktree-copy journal is corrupt: ${JSON.stringify(path)}.`)
/// ```
fn corrupt(path: &Path) -> WorktreeCopyError {
    return failure_with_cause(
        format!(
            "monochromatic-git-policy-cli: worktree-copy journal is corrupt: {}.",
            quote(path.to_string_lossy().as_ref())
        )
        .as_str(),
        None,
    );
}
