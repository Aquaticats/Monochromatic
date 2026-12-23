//! What:
//!  The ref storage backend,
//!  the commit a ref names at invocation,
//!  and the empty tree an unborn ref starts from.
//! Why:
//!  The preparation base is the target's commit read after the layout,
//!  so it is never older than the sequence the transaction records;
//!  an unborn target starts from the empty tree.
//!  The ref storage and the empty tree are read without a Git process when a fact already proves them:
//!  a configuration snapshot without `extensions.refStorage` proves `files`,
//!  and the empty tree is a constant per object format.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const base = await resolveRefCommit({ ref });
//! const format = snapshot?.provesFilesRefStorage() ? 'files' : await resolveRefFormat();
//! ```

/// The questions of this capture:
///  the decoded answer,
///  the answer a nonzero exit does not refuse,
///  and the answer whose failure is an error.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation_git_questions::{
    decoded_trimmed,
    probe,
    required,
};
/// The one configuration read the invocation's consumers share.
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::ConfigSnapshot;
/// The ref storage backend named by one Git report answer.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::git_report_answers::ref_format_of;
/// A reference name as the bytes Git printed it.
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName;
/// The empty tree's name per object format,
/// known without a Git process.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::empty_tree::empty_tree_name;
/// The transaction Git wrapper:
///  the context a question is asked in,
///  the failure its answer is reported as,
///  and the output it prints.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
    GitOutput,
};
/// Journal enums shared with the transaction record:
///  the base and the ref backend.
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::{
    Base,
    RefFormat,
};
/// `OsString` is owned operating-system text of raw bytes.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;
/// What:
///  Resolves a ref to its commit,
///  or to an unborn base when it names nothing.
/// Why:
///   The preparation base is the target's commit at invocation,
///  and an unborn target starts from the empty tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await resolveRefCommit({ gitPath, cwd, ref });
/// ```
pub fn resolve_ref_commit(
    context: &GitContext,
    cwd: &Path,
    reference: &RefName,
) -> Result<Base, GitFailure> {
    // The question is the one spelling the in-process readers answer, `<ref>^{commit}`, and both halves are bytes.
    let mut peeled: OsString = reference.as_os_str().to_os_string();
    peeled.push("^{commit}");
    let output: GitOutput = probe(
        context,
        cwd,
        &[
            OsString::from("rev-parse"),
            OsString::from("--verify"),
            OsString::from("--quiet"),
            peeled,
        ],
    )?;
    if output.code != Some(0) {
        return Ok(Base::Unborn);
    }
    return Ok(Base::Commit(decoded_trimmed(&output)?));
}

/// What:
///  Reads the ref storage backend,
/// from the configuration snapshot when it proves `files`.
/// Why:
///   `rev-parse --show-ref-format` prints `reftable` or `reftable://<payload>` only for a repository whose
///  configuration names `extensions.refStorage`,
/// so a snapshot read without global options that has no such key proves `files` without starting Git;
/// any other snapshot,
/// and a missing one,
/// asks Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// snapshot?.provesFilesRefStorage() ? 'files' : await resolveRefFormat({ gitPath, cwd });
/// ```
pub fn resolve_ref_format_with(
    context: &GitContext,
    cwd: &Path,
    snapshot: Option<&ConfigSnapshot>,
) -> Result<RefFormat, GitFailure> {
    if snapshot.is_some_and(ConfigSnapshot::proves_files_ref_storage) {
        return Ok(RefFormat::Files);
    }
    let output: GitOutput = probe(context, cwd, &["rev-parse", "--show-ref-format"])?;
    if output.code != Some(0) {
        return Ok(RefFormat::Files);
    }
    return Ok(ref_format_of(output.stdout.as_slice()));
}

/// What:
///  The empty tree's object name under the repository's object format.
/// Why:
///   The name is a constant per object format,
/// so a known format needs no Git process;
///  a format the table does not know is hashed by Git,
/// which stays the authority.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// emptyTreeName(objectFormat) ?? (await runTransactionGit({ args: ['hash-object', '-t', 'tree', '--stdin'] })).trim()
/// ```
pub(crate) fn resolve_empty_tree(
    context: &GitContext,
    cwd: &Path,
    object_format: &str,
) -> Result<String, GitFailure> {
    if let Some(known) = empty_tree_name(object_format) {
        return Ok(String::from(known));
    }
    let hashed: GitOutput = required(context, cwd, &["hash-object", "-t", "tree", "--stdin"])?;
    return decoded_trimmed(&hashed);
}
