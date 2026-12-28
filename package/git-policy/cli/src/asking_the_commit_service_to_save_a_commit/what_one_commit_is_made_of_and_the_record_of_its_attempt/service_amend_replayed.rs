//! What:
//!  The commit an amend makes when the branch moved while the amend was prepared:
//!  its own author,
//! committer,
//! message and signature,
//!  written on the tree the replay settled,
//! with the branch as it is now as its only parent.
//! Why:
//!  The owner chose exactly this (verbatim,
//! 2026-11-09):
//! "A:
//! land as a new commit (Recommended)",
//! rejecting both the refusal and a rewrite of the commit another session landed.
//! The amended tree is replayed onto the new tip by the same rule as an ordinary commit
//!  (`service_replay.rs`),
//! and the commit is written here,
//! because `git commit --amend` would replace the commit the branch moved past.
//! An unsigned commit is written whole,
//! so every header line it carried (another encoding,
//!  a merge tag) survives;
//! a signed one is signed again by `git commit-tree -S`,
//! which cannot keep those headers,
//! and the person is told.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const amended = await amendedCommit({ made }); // or storedCommitFields(raw)
//! const oid = await amended.rebuiltOnto({ context, cwd, scratch, signing }, tree, parent);
//! ```

use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_index_listings::write_private_tree;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::{
    CommitInvocation,
    TransactionStop,
    failed,
};
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_commit_input_notes_and_embedded_commit::Embedded;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_prepare_ready_shapes::{
    NativeInputs,
    Ready,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_pruned::reach_service_phase;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::CommitRequest;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git_checked;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase;

/// What:
///  The request for a commit that Git built in the shadow,
/// or that the wrapper wrote whole:
/// the built commit is named whole and the service lands it.
/// Why:
///  The service moves the branch to a commit it did not make,
/// so the request carries no changes and no message,
/// and `amend` says whether the commit replaces the branch's last commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const requestForGitBuilt = (ready, inputs, id, builtCommit, amend, drawn) => ({ id, ...identity(ready, inputs), changes: [], commit: builtCommit, amend, cleanup: ready.cleanup, shadow: drawn });
/// ```
pub(crate) fn request_for_git_built(
    ready: &Ready,
    native_inputs: &NativeInputs,
    id: &str,
    built_commit: String,
    amend: bool,
    drawn: Option<std::path::PathBuf>,
) -> CommitRequest {
    crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::write_correction_debts(ready.scratch.0.as_path(), ready.worktree_records.as_slice(), crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::from_name(native_inputs.capture.layout.object_format.as_str()));
    return CommitRequest {
        id: id.to_string(),
        repository: ready.repository.clone(),
        common_dir: ready.common_dir.clone(),
        git_dir: native_inputs.capture.layout.git_dir.clone(),
        reference: ready.reference.clone(),
        base: ready.base.clone(),
        // The service names the index entries from the commit itself, so no list of changes travels.
        changes: Vec::new(),
        named_paths: ready
            .named_paths
            .iter()
            .map(|path| {
                std::path::PathBuf::from(
                    crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(path),
                )
            })
            .collect(),
        // The commit is Git's whole: message, identities and tree are in it.
        message: String::new(),
        author: None,
        committer: String::new(),
        amend,
        tree: None,
        commit: Some(built_commit),
        cleanup: ready.cleanup.clone(),
        index: native_inputs.capture.layout.real_index_path.clone(),
        scratch: ready.scratch.0.clone(),
        shadow: drawn,
        captured: ready.captured_at,
        // The command that will run this commit's post-commit gate, named so the push record the service holds for the commit
        //  can be settled by a later command when this one is gone (`transaction_owner.rs`).
        holder: crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::this_command(),
        programs: None,
        // The private index the shadow's `git commit` staged this commit through, which the landing carries its stat data from
        //  (`index_reset_worktree_stat_carried.rs`).
        staging: Some(native_inputs.commit_index.clone()),
    };
}
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_amend_replayed_the_commit_made_again::AmendedCommit;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_amend_replayed_the_commit_made_again::BuildSite;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_amend_replayed_the_commit_made_again::rebuilt_onto;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_amend_replayed_the_commit_made_again::signing_option;

/// The header line that starts a signature,
/// which is dropped and made again.
const SIGNATURE_HEADERS: &[&str] = &["gpgsig ", "gpgsig-sha256 "];

/// The commit an amend replaces,
/// when the service built the amend itself.
/// Why:
///   The service-built amend kept the replaced commit in its fields,
/// and a command line the service did not build carries none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = embedded?.source;
/// ```
fn source_of<'a>(
    embedded: Option<&'a Embedded>
) -> Option<&'a crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_amend::AmendSource>{
    let made: &'a Embedded = embedded?;
    return made.source.as_ref();
}

/// The amend the service built,
/// when it replaced a commit.
/// Why:
///   Only such an amend has fields a moved branch can carry into a new commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = embedded?.source ? embedded : undefined;
/// ```
fn embedded_with_a_source<'a>(embedded: Option<&'a Embedded>) -> Option<&'a Embedded> {
    let source: &crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_amend::AmendSource = source_of(embedded)?;
    let _: &crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_amend::AmendSource = source;
    return embedded;
}

/// Whether a header line starts a signature,
/// which is dropped and made again.
/// Why:
///   The spellings a signature may use are named once,
/// and a reader of the stored object asks this question of each header line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// SIGNATURE_HEADERS.some((prefix) => line.startsWith(prefix))
/// ```
fn begins_with_a_signature(line: &str) -> bool {
    for prefix in SIGNATURE_HEADERS {
        if line.starts_with(prefix) {
            return true;
        }
    }
    return false;
}

/// Header lines an amended commit does not carry into the new one:
/// the tree and the parents are the replay's,
/// the identities and the signature are made again.
fn is_replaced_header(line: &str) -> bool {
    return line.starts_with("tree ")
        || line.starts_with("parent ")
        || line.starts_with("author ")
        || line.starts_with("committer ");
}

/// What:
///  The amended commit of a command line the service built itself.
/// Why:
///   Such a commit never carries a signature
/// (`commit.gpgsign` and `-S` make Git build the commit instead),
/// and has no header line beyond the ones the amend makes again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// amendedFromEmbedded({ author, committer, message, quiet })
/// ```
pub(crate) fn amended_from_embedded(made: &Embedded) -> AmendedCommit {
    return AmendedCommit {
        author: made.author.clone(),
        committer: made.committer.clone(),
        message: with_final_line_break(made.message.as_bytes()),
        extra_headers: Vec::new(),
        signed: false,
        quiet: made.quiet,
    };
}

/// What:
///  The message with exactly one line break at its end,
/// nothing added when it already ends with one.
/// Why:
///   A commit's message ends with a line break whatever the command line gave,
/// and a rebuild without one would store a message Git never writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bytes.at(-1) === 0x0a ? bytes : Buffer.concat([bytes, Buffer.from('\n')])
/// ```
fn with_final_line_break(bytes: &[u8]) -> Vec<u8> {
    if bytes.ends_with(b"\n") {
        return bytes.to_vec();
    }
    // `mut` appends the one line break the message lacks.
    let mut made: Vec<u8> = bytes.to_vec();
    made.push(b'\n');
    return made;
}

/// What:
///  Where the blank line that ends a commit's header block starts,
/// nothing when the bytes hold none.
/// Why:
///   The header block ends there,
/// and the message is every byte after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// raw.indexOf('\n\n')
/// ```
fn blank_line_at(raw: &[u8]) -> Option<usize> {
    for (at, window) in raw.windows(2).enumerate() {
        if window == b"\n\n" {
            return Some(at);
        }
    }
    return None;
}

/// What:
///  The amended commit of a commit Git built,
/// read from the object it wrote.
/// Why:
///   That object holds the authorship,
/// the committer,
/// the message and any header line the commit carries,
///  and it is the one record of what the amend was to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// storedCommitFields(rawCommitText) // undefined when the text is not a commit
/// ```
pub(crate) fn stored_commit_fields(raw: &[u8]) -> Option<AmendedCommit> {
    let split: usize = blank_line_at(raw)?;
    let header: &str = std::str::from_utf8(raw.get(..split)?).ok()?;
    let message: Vec<u8> = raw.get(split + 2..)?.to_vec();
    // `mut` collects the parts the header block names.
    let mut author: Option<String> = None;
    let mut committer: Option<String> = None;
    let mut extra_headers: Vec<String> = Vec::new();
    let mut signed: bool = false;
    // A signature's own lines begin with a space and belong to the signature's header.
    let mut in_signature: bool = false;
    for line in header.lines() {
        if in_signature && line.starts_with(' ') {
            continue;
        }
        in_signature = false;
        if is_replaced_header(line) {
            if let Some(found) = line.strip_prefix("author ") {
                author = Some(found.to_string());
            }
            if let Some(found) = line.strip_prefix("committer ") {
                committer = Some(found.to_string());
            }
            continue;
        }
        let signature: bool = begins_with_a_signature(line);
        if signature {
            signed = true;
            in_signature = true;
            continue;
        }
        // A merge tag's own lines begin with a space and are carried as they are.
        extra_headers.push(line.to_string());
    }
    return Some(AmendedCommit {
        author: author?,
        committer: committer?,
        message,
        extra_headers,
        signed,
        quiet: false,
    });
}

/// What the tree of an amend's commit is.
/// Why:
///   An amend the service builds carries the tree of its private index,
/// one that leaves the replaced commit as it was is Git's to refuse,
/// and a commit the service does not build as an amend carries no tree of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AmendsTree = { kind: 'tree'; tree: string } | { kind: 'empty-against-the-parent' } | { kind: 'nothing' };
/// ```
pub(crate) enum AmendsTree {
    /// The commit's tree is the one the private index holds.
    Tree(String),
    /// The amended tree equals the replaced commit's parent tree,
    /// which Git refuses as an empty amend itself.
    EmptyAgainstTheParent,
    /// No tree to write.
    Nothing,
}

/// What:
///  The tree an amend's commit records,
///  and nothing when the amend is carried by the service as it always was.
/// Why:
///   An amend the service builds is made from the commit `HEAD` named when the message was read;
/// when the branch left it,
/// the amend becomes a new commit on the branch as it is now,
///  whose tree is the replay the preparation already settled in the private index.
/// A tree equal to the replaced commit's parent tree is an amend Git refuses as empty against its first parent
/// (a merge excepted) unless `--allow-empty` says it is meant,
/// and Git then says so itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = theAmendsTree(ready, inputs, embedded, landsAsNew); // undefined when the amendment is an amend
/// ```
///
/// # Errors
///
/// `TransactionStop` when the private index cannot be written.
pub(crate) fn the_amends_tree(
    ready: &Ready,
    invocation: &CommitInvocation<'_>,
    native_inputs: &NativeInputs,
    embedded: Option<&Embedded>,
    lands_as_new: bool,
) -> Result<AmendsTree, TransactionStop> {
    if lands_as_new || ready.needs_native {
        return Ok(AmendsTree::Nothing);
    }
    let Some(source) = source_of(embedded) else {
        return Ok(AmendsTree::Nothing);
    };
    // A test removes the private index here, between the preparation's own presence question and this tree read.
    reach_service_phase(Phase::ServiceTreeRead)?;
    let written_tree: String = write_private_tree(
        invocation.context,
        invocation.cwd,
        native_inputs.commit_index.as_path(),
        native_inputs.capture.layout.object_directory.as_path(),
    )?;
    let against: &str = source
        .parent_tree
        .as_deref()
        .unwrap_or(native_inputs.capture.layout.empty_tree_oid.as_str());
    if source.parents.len() < 2 && !invocation.region.allow_empty && written_tree == against {
        return Ok(AmendsTree::EmptyAgainstTheParent);
    }
    return Ok(AmendsTree::Tree(written_tree));
}

/// What:
///  What the amend of a request carries into the commit a moved branch makes of it.
/// Why:
///   A command line the service built the amend from kept the fields already,
/// and one Git built the amend for wrote them into the commit object,
/// which is read back here instead of being guessed from the configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = amended?.source ? amendedFromEmbedded(amended) : storedCommitFields(await git(['cat-file', 'commit', sent.commit]));
/// ```
///
/// # Errors
///
/// `TransactionStop` when the prepared commit cannot be read back.
pub(crate) fn amended_fields(
    invocation: &CommitInvocation<'_>,
    sent: &CommitRequest,
    embedded: Option<&Embedded>,
) -> Result<AmendedCommit, TransactionStop> {
    if let Some(made) = embedded_with_a_source(embedded) {
        return Ok(amended_from_embedded(made));
    }
    let Some(commit) = sent.commit.as_deref() else {
        return Err(failed(String::from(
            "the amend prepared no commit whose message and authorship a later tip could keep",
        )));
    };
    let read = run_git_checked(
        invocation.context,
        &GitRequest::new(invocation.cwd, &["cat-file", "commit", commit]),
    )?;
    return match stored_commit_fields(read.stdout.as_slice()) {
        Some(fields) => Ok(fields),
        None => Err(failed(String::from(
            "the commit this amend prepared could not be read back, so it cannot be made on the branch as it is now",
        ))),
    };
}

/// What:
///  The commit an amend makes when the branch moved,
///  as the request that lands it,
///  its first parent,
///  and the subject the summary line names.
/// Why:
///   `git commit --amend` would replace the commit the branch moved past,
/// so the commit is written from the amended commit's own fields on the tree the replay settled
/// (`rebuilt_onto`),
/// and the request lands it as a commit Git built,
/// which no longer replaces anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { sent, firstParent, subject } = theAmendmentLandsAsNew(...);
/// ```
///
/// # Errors
///
/// `TransactionStop` when the replayed tree cannot be written or the commit cannot be made.
pub(crate) fn the_amendment_lands_as_new(
    fields: &AmendedCommit,
    ready: &Ready,
    invocation: &CommitInvocation<'_>,
    native_inputs: &NativeInputs,
    id: &str,
    arguments: &[std::ffi::OsString],
) -> Result<(CommitRequest, String, String, Vec<String>), TransactionStop> {
    let settled: String = crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_replay_the_captured_change::captured_tree(
        invocation.context,
        invocation.cwd,
        native_inputs.commit_index.as_path(),
        native_inputs.capture.layout.object_directory.as_path(),
    )?;
    let site: BuildSite<'_> = BuildSite {
        context: invocation.context,
        cwd: invocation.cwd,
        scratch: ready.scratch.0.as_path(),
        signing: signing_option(arguments),
    };
    let made: String = rebuilt_onto(fields, &site, settled.as_str(), ready.base.as_str())?;
    let subject: String = fields.subject();
    let warnings: Vec<String> = crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::rule_commit_message_closing_keyword::closing_keyword_warning_sentences(
        fields.message.as_slice(),
    );
    let sent: CommitRequest = // The amendment is built from the replay of this command's own change, never in a shadow the service drew, so it names
    //  no drawn tree.
    request_for_git_built(ready, native_inputs, id, made, false, None);
    return Ok((sent, ready.base.clone(), subject, warnings));
}

/// Controls for the commit an amend makes stay out of the release executable.
#[cfg(test)]
#[path = "service_amend_replayed_tests.rs"]
mod tests;
