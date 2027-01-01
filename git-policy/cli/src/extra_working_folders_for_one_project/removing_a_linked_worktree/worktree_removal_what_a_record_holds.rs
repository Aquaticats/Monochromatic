//! What:
//!  The pieces every reading of a worktree's own records stands on:
//!  the bound one record is read under,
//!  the words a refused read is said in,
//!  the shape an object name has,
//!  the read of one record that may not be there at all,
//!  and the object names one record's text holds.
//! Why:
//!  Four readings of the proof a removal makes read records of a worktree being removed
//!  (`worktree_removal_keeps_git_work.rs`,
//!  `worktree_removal_detached_head.rs`,
//!  `worktree_removal_a_notes_merge_that_stopped.rs` and the words the proof prints),
//!  and each of them asks these questions the same way.
//!  This file asks no question about a worktree of its own:
//!  it holds the pieces such a question is built from,
//!  so a file that two others use keeps them from using each other,
//!  which the folder's own lint refuses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const NAME_RECORD_LIMIT = 8 * 1024 * 1024;
//! const isAnObjectName = (word) => (word.length === 40 || word.length === 64) && /^[0-9a-f]+$/.test(word);
//! ```

/// What:
///  The first of the two lengths an object name has,
///  which is the one a SHA-1 repository writes.
/// Why:
///  A name read out of a record is matched by its shape alone,
///  so the lengths are stated once here rather than typed at each reading.
///  The sibling is `SHA256_DIGITS`,
///  the other length Git writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHA1_DIGITS = 40;
/// ```
pub(super) const SHA1_DIGITS: usize = 40;

/// What:
///  The second of the two lengths an object name has,
///  which is the one a SHA-256 repository writes.
/// Why:
///  A repository may keep its objects under either hash,
///  and a record of either shape names an object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHA256_DIGITS = 64;
/// ```
pub(super) const SHA256_DIGITS: usize = 64;

/// What:
///  How many bytes of one log or record a reading takes before it treats the file as one it cannot read.
/// Why:
///  A reflog of a busy worktree is hundreds of kilobytes and a `git-rebase-todo` a few,
///  so this bound holds every record Git writes while keeping a runaway file out of memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_RECORD_LIMIT = 8 * 1024 * 1024;
/// ```
pub(super) const NAME_RECORD_LIMIT: u64 = 8 << 20;

/// What:
///  What a read that refused means to a person,
///  for a log or a record of a worktree being removed.
/// Why:
///  The sentences of this question say why nothing was proven,
///  and a refusal that names its cause is what lets the person fix it:
///  a name that is no plain file is a planted pipe or link,
///  while an input-output error is the file system's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalWords(refusal): string;
/// ```
pub(crate) fn refusal_words(
    refusal: &crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal
) -> String {
    return match refusal {
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::Missing => {
            String::from("nothing exists at that name")
        }
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::NotRegular => {
            String::from("it is not a plain file (a named pipe, a device or a directory)")
        }
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::TooLarge => {
            format!("it holds more than {NAME_RECORD_LIMIT} bytes")
        }
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::Io(error) => {
            format!("the file system refused the read ({error})")
        }
    };
}

/// What:
///  An object name written the way Git writes every name it prints,
///  for every comparison a reading makes.
/// Why:
///  Git prints object names in small hexadecimal letters,
///  while a record Git wrote may hold the same name in capitals,
///  and Git itself reads both as the same object:
///  a text comparison dropped such a commit,
///  the removal went ahead,
///  and a collection took it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asGitPrintsAnObjectName = (name) => name.toLowerCase();
/// ```
pub(super) fn as_git_prints_an_object_name(name: &str) -> String {
    return name.to_ascii_lowercase();
}

/// What:
///  Whether `word` has the shape of an object name in this kind of repository.
/// Why:
///  Git writes SHA-1 names of forty digits and SHA-256 names of sixty-four,
///  and any other word in a record is text a person wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAnObjectName = (word) => (word.length === 40 || word.length === 64) && /^[0-9a-f]+$/.test(word);
/// ```
pub(crate) fn is_an_object_name(word: &str) -> bool {
    let digits: usize = word.len();
    if digits != SHA1_DIGITS && digits != SHA256_DIGITS {
        return false;
    }
    for byte in word.bytes() {
        if !byte.is_ascii_hexdigit() {
            return false;
        }
    }
    return true;
}

/// What:
///  The bytes of one record of an operation that may be in progress,
///  or nothing when the record is not there,
///  and the reason nothing may be removed when it is there and cannot be read.
/// Why:
///  A record that cannot be read may hold the only surviving name of a commit,
///  and answering "no record" for it would delete that name with the worktree.
///  Only a name that is not there is no name:
///  every other refusal,
///  from a permission to a named pipe,
///  is the reason the removal stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readARecordOrNothing(path, holder): Uint8Array; // empty when missing; throws otherwise
/// ```
pub(super) fn read_a_record_or_nothing(
    path: &std::path::Path,
    holder: &str,
) -> Result<Vec<u8>, String> {
    return match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file(
        path,
        NAME_RECORD_LIMIT,
    ) {
        // What:     the record's bytes, which every reader of them takes as they are.
        // Why:      the record is there and plain, so its bytes are what Git wrote there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bytes;
        // ```
        Ok(text) => Ok(text),
        // What:     a record that is not there, which names nothing at all.
        // Why:      a worktree that never met this operation holds no such record, and that is no reason to refuse.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (refusal.kind === 'missing') return new Uint8Array();
        // ```
        Err(
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::Missing,
        ) => Ok(Vec::new()),
        // What:     every other refusal, said as the reason the removal keeps the worktree.
        // Why:      a permission, a named pipe or a size beyond the bound may hide the one name of a commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`${holder} cannot be read (${refusalWords(refusal)}), so nothing proves which commit it holds`);
        // ```
        Err(refusal) => Err(format!(
            "{holder} cannot be read ({}), so nothing proves which commit it holds",
            refusal_words(&refusal)
        )),
    };
}

/// What:
///  Every object name in a record's text,
///  with `holder` as what names it.
/// Why:
///  A record's text is a word beside a commit at most,
///  so the names in it are read by shape alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushObjectNames(held, text, holder): void;
/// ```
pub(super) fn push_object_names(
    held: &mut Vec<(String, String)>,
    text: &[u8],
    holder: String,
) {
    for word in String::from_utf8_lossy(text).split_ascii_whitespace() {
        // What:     a word of the shape an object name has and not the all-zero name Git writes for "none".
        // Why:      any other word is text a person wrote, and the all-zero name is no object at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isAnObjectName(word) && /[^0]/.test(word)) held.push([asGitPrintsAnObjectName(word), holder]);
        // ```
        let mut has_nonzero: bool = false;
        for byte in word.bytes() {
            if byte != b'0' {
                has_nonzero = true;
                break;
            }
        }
        if is_an_object_name(word) && has_nonzero {
            held.push((as_git_prints_an_object_name(word), holder.clone()));
        }
    }
}
