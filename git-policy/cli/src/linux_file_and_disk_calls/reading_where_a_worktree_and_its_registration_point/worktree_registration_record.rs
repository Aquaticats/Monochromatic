//! Read a bounded registration record for Git or the wrapper.
//! Worktree creation,
//! cleanup and mount retirement must agree on unreadable records.

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
use std::path::Path;

/// The wrapper records the creation of a worktree beside its Git registration.
pub(crate) const ADDED_RECORD_NAME: &str = "monochromatic-git-policy-cli-worktree-added";

/// The longest path this system allows in bytes.
/// Why:
///  a registration pointer and an add's record both hold a path of this system's longest length.
const LONGEST_PATH_BYTES: u64 = 4096;

/// The bytes an add's start adds beside its path:
/// two separators,
/// two decimal numbers and a line feed.
/// Why:
///  the record carries seconds and nanoseconds beside the path,
///  and their widest decimal spelling fits here.
const START_FIELDS_BYTES: u64 = 64;

/// The most bytes one record of a registration may hold.
/// Why:
///  a pointer is one line,
/// `gitdir: <path>`,
///  and an add's record holds the path and its start,
///  so a longer file is not a record this program or Git wrote.
const RECORD_LIMIT: u64 = LONGEST_PATH_BYTES + START_FIELDS_BYTES;

/// What:
///  Why a directory is not one of this repository's registrations,
///  or why that could not be decided now.
/// Why:
///   The two answers are different work for the caller:
/// a directory that is no worktree of this repository is left exactly as it is and the work that named it is done,
/// while a proof that could not be read for a reason that may pass
/// (a permission,
/// an input-output error,
/// a descriptor table that is full) keeps the work queued to be tried again,
/// because nothing was decided about that directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RegistrationRefusal = { kind: 'not-this-repository'; reason: string } | { kind: 'undecided'; reason: string };
/// ```
#[derive(Debug)]
pub(crate) enum RegistrationRefusal {
    /// The directory is no worktree of this repository,
    /// whatever it holds.
    NotThisRepository(String),
    /// Nothing could be decided about the directory now.
    Undecided(String),
}

impl RegistrationRefusal {
    /// The words the person reads.
    pub(crate) fn into_words(self) -> String {
        return match self {
            RegistrationRefusal::NotThisRepository(reason) => reason,
            RegistrationRefusal::Undecided(reason) => reason,
        };
    }
}

/// What:
///  The bytes of one record of a registration,
///  read without waiting for a writer and without following a link to a record,
///  with the words naming `shown` rather than the path read.
/// Why:
///   A registration is a handful of small files Git writes,
/// and a name that holds a named pipe would wait inside `open(2)` for a writer that may never come.
/// A missing record and a record that is no regular file are this directory not being a registration Git wrote,
/// while a read that failed another way may pass.
/// A caller that holds a directory open reads through `/proc/self/fd/<descriptor>`,
/// which is nothing the person typed or could look for,
/// so the refusal names the path they know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = readRecord(path, shown, "the worktree's pointer"); // throws the refusal
/// ```
pub(crate) fn read_record(
    path: &Path,
    shown: &Path,
    what: &str,
) -> Result<Vec<u8>, RegistrationRefusal> {
    #[cfg(test)]
    if a_control_made_the_record_unreadable() {
        return Err(RegistrationRefusal::Undecided(format!(
            "{what} ({}) cannot be read now (a control's own answer)",
            shown.display()
        )));
    }
    return match read_regular_file(path, RECORD_LIMIT) {
        Ok(bytes) => Ok(bytes),
        Err(ReadRefusal::Missing) => Err(RegistrationRefusal::NotThisRepository(format!(
            "{what} ({}) does not exist",
            shown.display()
        ))),
        Err(ReadRefusal::NotRegular) => {
            return Err(RegistrationRefusal::NotThisRepository(format!(
                "{what} ({}) is no regular file, and Git writes no such record",
                shown.display()
            )));
        }
        Err(ReadRefusal::TooLarge) => {
            return Err(RegistrationRefusal::NotThisRepository(format!(
                "{what} ({}) holds more than {RECORD_LIMIT} bytes, and Git writes no such record",
                shown.display()
            )));
        }
        Err(ReadRefusal::Io(error)) => Err(RegistrationRefusal::Undecided(format!(
            "{what} ({}) cannot be read ({error})",
            shown.display()
        ))),
    };
}

/// What:
///  `read_record` for a record read at its own path,
///  which is also the path its words name.
/// Why:
///   A caller that reads by path has no second spelling to give,
/// and a named function stands where a closure that only forwarded its argument stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = readRecordHere(path, "the worktree's pointer");
/// ```
pub(crate) fn read_record_here(
    path: &Path,
    what: &str,
) -> Result<Vec<u8>, RegistrationRefusal> {
    return read_record(path, path, what);
}

/// Read a bounded,
/// regular creation record without accepting a link.
pub(crate) fn read_creation(admin: &Path) -> Option<Vec<u8>> {
    return read_record_here(
        &admin.join(ADDED_RECORD_NAME),
        "the record that says the wrapper made this worktree",
    )
    .ok();
}

#[cfg(test)]
thread_local! {
    /// A control makes the next record read answer that nothing could be decided now.
    pub(crate) static THE_RECORD_READ_ANSWERS_UNDECIDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What:
///  Whether a control has made the next record read answer that nothing could be decided now.
/// Why:
///   A read the system refuses (a permission,
/// an input-output error) is the shape of that answer,
///  and the gate runs this suite as root,
///  where no mode makes a file unreadable,
///  so the control makes the read answer instead and the product's own mapping of the answer is what it proves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theControlAnswersUndecided = () => theRecordReadAnswersUndecided;
/// ```
#[cfg(test)]
fn a_control_made_the_record_unreadable() -> bool {
    return THE_RECORD_READ_ANSWERS_UNDECIDED.with(std::cell::Cell::get);
}
