//! What:
//!  The control for the words of a start the service manager did not finish:
//!  each clause a person can read there avoids the implementation words:
//!  the ones a message may never carry.
//! Why:
//!  `did_not_start` and `work_not_handed_over` print inside the message of a failure,
//!  whose words `service_messages::DENYLIST` guards,
//!  and they live in a file of their own only because the rendering of every failure
//!  is at the line bound the repository linter enforces;
//!  the guard has to follow the words to the file they live in,
//!  or a clause that names how the service works reaches a person unread.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const clause of allClauses()) expect(denylistHit(clause)).toBeUndefined();
//! ```

use super::*;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::messages_between_the_wrapper_and_the_commit_service::service_messages_the_failures_a_person_can_meet::ManagerLastWords;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::messages_between_the_wrapper_and_the_commit_service::service_messages_the_failures_a_person_can_meet::RequestedStart;

/// The unit every control here asked the manager about.
const UNIT: &str = "monochromatic-git-policy-cli@0123456789abcdef0123456789abcdef.service";

/// What:
///  Every clause avoids the implementation words a person is never told
///  (`service_messages::DENYLIST`).
/// Why:
///  The clause is printed inside the message of a failure,
///  which the denylist guards,
///  and a word that names how the service works is what the rules forbid there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const clause of allClauses()) expect(denylistHit(clause)).toBeUndefined();
/// ```
#[test]
fn no_clause_names_how_the_service_works() {
    let mut clauses: Vec<String> = Vec::new();
    for answer in [
        ManagerLastWords::State(String::from("activating")),
        ManagerLastWords::State(String::from("inactive")),
        ManagerLastWords::NotHeld,
        ManagerLastWords::Silent,
    ] {
        for asked in [
            RequestedStart::Nothing,
            RequestedStart::Start,
            RequestedStart::ResetAndStart,
            RequestedStart::Restart,
        ] {
            clauses.push(did_not_start(Some(UNIT), &answer, asked));
        }
    }
    clauses.push(did_not_start(
        None,
        &ManagerLastWords::Silent,
        RequestedStart::Nothing,
    ));
    for clause in clauses {
        for forbidden in crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::messages_between_the_wrapper_and_the_commit_service::service_messages_what_a_failure_gives_a_person::DENYLIST {
            assert!(
                !clause.to_lowercase().contains(forbidden),
                "{forbidden:?} is a word the person is never told: {clause}"
            );
        }
    }
}
