//! What:
//!  The lines one intent is written as:
//!  `key=value` pairs,
//!  the plain text of a path beside its bytes in hexadecimal,
//!  the cleanup's two directories and its flag,
//!  and the word that stands for a request that named no deciding command.
//! Why:
//!  The file after this one reads these lines back,
//!  and a reader of the file prefers the line of bytes,
//!  so a path that is not text survives a record
//!  whose plain line stays only for an earlier release and for a person reading it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const text = intentText(intent);
//! ```

/// The record this text is written from,
/// and the word a silent field takes.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::{
    Intent,
    NO_HOLDER,
};
/// What:
///  The record's paths as plain text and as bytes.
/// Why:
///  A path need not be text,
///  so every path this file writes takes both forms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pathBytes from './path-bytes-in-records.ts';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as path_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::HEX_SUFFIX;
/// The cleanup one field of the intent names.
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::Cleanup;
/// `Path` is a borrowed filesystem path of raw bytes (owned sibling `PathBuf`).
use std::path::Path;

/// What:
///  The lines a path takes in an intent:
/// the plain text under `key` when one line can hold it,
/// and its bytes in hexadecimal under `key` followed by `HEX_SUFFIX` always.
/// Why:
///   A reader prefers the bytes,
/// so a path that is not text survives;
/// the plain line stays for the records of an earlier release and for a person reading the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathLines = (key, path) => [textInOneLine(path) && `${key}=${textInOneLine(path)}`, `${key}Hex=${pathBytesHex(path)}`].filter(Boolean)
/// ```
fn path_lines(
    key: &str,
    path: &Path,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if let Some(text) = path_bytes::text_in_one_line(path) {
        lines.push(format!("{key}={text}"));
    }
    lines.push(format!(
        "{key}{HEX_SUFFIX}={}",
        path_bytes::hex_of_path(path)
    ));
    return lines;
}

/// What:
///  The lines of an intent's cleanup:
/// the Git directory,
/// the scratch directory and the reftable flag,
/// as tab-separated items,
/// in both forms a path takes.
/// Why:
///   The cleanup is one field of the intent,
/// so its two paths are one line,
/// and a reader prefers the line that holds their bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cleanupLines = (cleanup) => cleanup ? [`cleanup=${gitDir}\t${scratch}\t${flag}`, `cleanupHex=${hex(gitDir)}\t${hex(scratch)}\t${flag}`] : []
/// ```
fn cleanup_lines(cleanup: Option<&Cleanup>) -> Vec<String> {
    let Some(found) = cleanup else {
        return Vec::new();
    };
    let mut lines: Vec<String> = Vec::new();
    if let (Some(git_dir), Some(scratch)) = (
        path_bytes::text_in_one_line(found.git_dir.as_path()),
        path_bytes::text_in_one_line(found.scratch.as_path()),
    ) {
        lines.push(format!(
            "cleanup={git_dir}\t{scratch}\t{}",
            u8::from(found.reftable)
        ));
    }
    lines.push(format!(
        "cleanup{HEX_SUFFIX}={}\t{}\t{}",
        path_bytes::hex_of_path(found.git_dir.as_path()),
        path_bytes::hex_of_path(found.scratch.as_path()),
        u8::from(found.reftable)
    ));
    return lines;
}

/// What:
///  The reference name of an intent,
///  as the one line a reader takes it from.
/// Why:
///   A recovery moves this branch,
/// so the plain `ref=` field is written only when text spells every byte of the name,
/// which is the field a release before this one reads,
///  and `refHex=` always holds the whole name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const referenceField = (name) => name.isText ? `ref=${name}\nrefHex=${name.hex}` : `refHex=${name.hex}`
/// ```
fn reference_field(
    reference: &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName
) -> String {
    return match reference.is_text() {
        true => format!("ref={reference}\nref{HEX_SUFFIX}={}", reference.hex()),
        false => format!("ref{HEX_SUFFIX}={}", reference.hex()),
    };
}

/// What:
///  The item one holder takes in an intent,
///  or [`NO_HOLDER`] when the request named none.
/// Why:
///   See [`NO_HOLDER`]:
/// an empty item would vanish and shift every later commit's command onto another commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holderText = (holder) => holder === '' ? '-' : holder;
/// ```
fn holder_text(holder: &str) -> String {
    return match holder.is_empty() {
        true => String::from(NO_HOLDER),
        false => holder.to_owned(),
    };
}

/// The text of an intent:
/// `key=value` lines,
/// tabs between list items.
pub fn intent_text(intent: &Intent) -> String {
    let mut lines: Vec<String> = vec![format!("seq={}", intent.seq)];
    lines.extend(path_lines("repository", intent.repository.as_path()));
    lines.extend(path_lines("common", intent.common_dir.as_path()));
    lines.extend([
        reference_field(&intent.reference),
        format!("old={}", intent.old),
        format!("new={}", intent.new),
        format!("ids={}", intent.ids.join("\t")),
        format!("commits={}", intent.commits.join("\t")),
        format!(
            "captures={}",
            intent
                .captures
                .iter()
                .map(u64::to_string)
                .collect::<Vec<String>>()
                .join("\t")
        ),
        format!(
            "holders={}",
            intent
                .holders
                .iter()
                .map(String::as_str)
                .map(holder_text)
                .collect::<Vec<String>>()
                .join("\t")
        ),
        // One item per commit, so a request whose command chose no transport keeps the later commits' items on their own
        //  commits (`NO_HOLDER`'s reason, one field over).
        format!("transports={}", {
            let mut written: Vec<String> = Vec::new();
            for set in &intent.transports {
                written.push(u8::from(*set).to_string());
            }
            written.join("\t")
        }),
        format!(
            "paths={}",
            intent
                .paths
                .iter()
                .map(Vec::as_slice)
                .map(String::from_utf8_lossy)
                .map(std::borrow::Cow::into_owned)
                .collect::<Vec<String>>()
                .join("\t")
        ),
        format!(
            "paths{HEX_SUFFIX}={}",
            intent
                .paths
                .iter()
                .map(Vec::as_slice)
                .map(path_bytes::hex_of_bytes)
                .collect::<Vec<String>>()
                .join("\t")
        ),
        format!("derived={}", u8::from(intent.derived)),
        format!(
            "corrections={}",
            path_bytes::hex_of_bytes(
                crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::correction_debts_json(intent.corrections.as_slice()).as_bytes()
            )
        ),
    ]);
    lines.extend(cleanup_lines(intent.cleanup.as_ref()));
    lines.extend(path_lines("index", intent.index.as_path()));
    lines.extend(path_lines("gitdir", intent.git_dir.as_path()));
    if let Some(staging) = intent.staging_index.as_deref() {
        lines.extend(path_lines("staging", staging));
    }
    return format!("{}\n", lines.join("\n"));
}
