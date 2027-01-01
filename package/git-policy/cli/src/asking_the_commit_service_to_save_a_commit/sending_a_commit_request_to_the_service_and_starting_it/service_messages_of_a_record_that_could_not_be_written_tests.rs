//! What:
//!  The words a person reads for a commit whose record the service could not write:
//!  the cause the service stated,
//!  the remedy,
//!  and what stands of a commit Git built.
//! Why:
//!  Issue 6289:
//!  the refusal used to send the person to the service's log for a cause the service knew,
//!  and this control holds the sentence to naming that cause and what to do about it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(recordNotWritten(undefined, cause)).toContain(cause);
//! expect(recordNotWritten(undefined, cause)).toContain('Free space on the disk that holds that folder');
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::ControlHome;
use super::record_not_written;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::{
    DENYLIST,
    NOTHING_CHANGED,
};

/// The folder a person's state folder holds the record in,
/// as the sentence names it.
const THE_FOLDER: &ControlHome = &ControlHome::named(
    "a",
    ".local/state/monochromatic-git-policy-cli/service/0123456789abcdef/busy",
);

/// What:
///  The cause the service states for a full disk under its state folder,
///  built by the service's own composer from the answer the system gives for a full disk.
/// Why:
///  The control's subject is the sentence around that cause,
///  so the cause is the producer's own text rather than a string this file made up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cause = theRecordThatCouldNotBeWritten(THE_FOLDER, new Error('No space left on device', { cause: 28 }));
/// ```
fn the_cause() -> String {
    return crate::the_background_commit_helper::landing_commits::service_busy::the_record_that_could_not_be_written(
        std::path::Path::new(THE_FOLDER),
        &std::io::Error::from_raw_os_error(libc::ENOSPC),
    );
}

/// What:
///  A commit the service was to build,
///  whose record could not be written.
/// Why:
///  Nothing of the person's changed,
///  so the sentence says so and names the folder and the system's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = recordNotWritten(undefined, cause);
/// ```
#[test]
fn a_record_that_could_not_be_written_names_the_cause_and_the_remedy() {
    let cause: String = the_cause();
    let words: String = record_not_written(None, cause.as_str());
    println!("the sentence: {words}");
    assert!(
        words.contains(cause.as_str()),
        "the sentence names the cause the service stated: {words}"
    );
    assert!(
        words.contains(THE_FOLDER.text()),
        "the cause names the folder the record was to be written in: {words}"
    );
    assert!(
        words.contains("No space left on device"),
        "the cause names the operating system's own answer: {words}"
    );
    assert!(
        words.contains(
            "Free space on the disk that holds that folder, or make that folder writable"
        ),
        "the sentence says what to do about it: {words}"
    );
    assert!(
        words.contains(NOTHING_CHANGED),
        "the sentence says nothing changed: {words}"
    );
    assert!(
        !words.contains("service's log"),
        "it does not send the person to the log for what it can say itself: {words}"
    );
    for banned in DENYLIST {
        assert!(
            !words.to_lowercase().contains(banned),
            "the sentence holds {banned:?}, which no failure shows a person: {words}"
        );
    }
}

/// What:
///  A commit Git built before the request,
///  whose record could not be written.
/// Why:
///  The commit object exists,
///  so the ending must name it and the branch write that keeps it,
///  and must never say that nothing in the repository changed (issue 6290).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = recordNotWritten('7c1ed35', cause);
/// ```
#[test]
fn a_record_that_could_not_be_written_names_the_commit_git_built() {
    let cause: String = the_cause();
    let words: String = record_not_written(Some("7c1ed35"), cause.as_str());
    println!("the sentence: {words}");
    assert!(
        words.contains("7c1ed35"),
        "the ending names the commit Git built: {words}"
    );
    assert!(
        words.contains("git update-ref"),
        "and the command that gives it a branch: {words}"
    );
    assert!(
        !words.contains(NOTHING_CHANGED),
        "a commit object exists, so nothing-changed is false: {words}"
    );
    assert!(
        words.contains(cause.as_str()),
        "the cause the service stated stands in this ending too: {words}"
    );
}
