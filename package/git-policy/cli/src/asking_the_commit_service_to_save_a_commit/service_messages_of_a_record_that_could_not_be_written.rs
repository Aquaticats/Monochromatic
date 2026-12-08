//! What:
//!  The words for a commit the service could not record,
//!  both when the commit was the service's to build
//!  and when a commit Git built for this command exists.
//! Why:
//!  Nothing lands without its record,
//!  so a record the service could not write refuses the commit;
//!  the record sits under the wrapper's state folder,
//!  which can be a file system of its own,
//!  so the words name the folder and the operating system's own answer there
//!  instead of sending the person to the log (issue 6289).
//!  The other failures of a commit through the service are worded in
//!  `service_messages.rs`,
//!  which asks this file for these two.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordNotWritten({ built, cause }) // string
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::messages_between_the_wrapper_and_the_commit_service::service_messages_what_a_failure_gives_a_person::{
    NOTHING_CHANGED,
    the_built_commit_stands,
};

/// What:
///  The words for a commit whose record the service could not write.
/// Why:
///  The cause names the folder and the operating system's answer,
///  so the person frees that disk or makes that folder writable and runs the same command;
///  a commit object that exists is named with the branch write that keeps it,
///  because the sentence that nothing changed would deny it (`service_messages.rs`,
///  issue 6290).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// built === undefined
///   ? `The commit service could not write its record of this commit, so it was not made. ${cause} ... ${NOTHING_CHANGED}`
///   : `The commit service could not write its record of this commit, so it did not land. ${theBuiltCommitStands(built)} ${cause} ...`;
/// ```
pub(crate) fn record_not_written(
    built: Option<&str>,
    cause: &str,
) -> String {
    // What: the remedy the two endings share, in the words a person acts on.
    // Why:  the record is a file of that one folder, whatever the refusal did to a commit object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remedy = 'Free space on the disk that holds that folder, or make that folder writable, then run the commit again.';
    // ```
    let remedy: &str = "Free space on the disk that holds that folder, or make that folder writable, then run the \
                         commit again.";
    return match built {
        // What: the ending for a commit Git built, whose object no branch names yet.
        // Why:  `Nothing in the repository changed.` is false of that object, and this ending names the value that keeps
        //       it instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `The commit service could not write its record of this commit, so it did not land. ${theBuiltCommitStands(built)} ${cause} ${remedy}`;
        // ```
        Some(name) => format!(
            "The commit service could not write its record of this commit, so it did not land. {} {cause} {remedy}",
            the_built_commit_stands(name)
        ),
        // What: the ending for a commit the service was to build itself, which built no object.
        // Why:  nothing of the person's changed, and the sentence says so in the words every such failure uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `The commit service could not write its record of this commit, so it was not made. ${cause} ${remedy} ${NOTHING_CHANGED}`;
        // ```
        None => format!(
            "The commit service could not write its record of this commit, so it was not made. {cause} {remedy} \
             {NOTHING_CHANGED}"
        ),
    };
}

/// The words of a record that could not be written are controlled in the test module.
#[cfg(test)]
#[path = "service_messages_of_a_record_that_could_not_be_written_tests.rs"]
mod tests;
