//! What:
//!  Controls of a wake's answer:
//!  which answers hold the work and what every other answer says.
//! Why:
//!   A command that hands work over reads `holds_the_work` to decide whether it must do the work itself,
//!  and a reason a person reads must name the state instead of a constant.

use super::Woken;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode;

/// What:
///  Only `Taken` holds the work,
///  and every other answer says why nothing took it.
/// Why:
///   A caller may skip its own work only on the one answer that names the service read the line;
///  the other four are states a person can act on and each names itself.
#[test]
fn only_taken_holds_the_work_and_every_other_answer_says_why() {
    let answers: [(Woken, bool, &str); 6] = [
        (Woken::Taken, true, "the commit service read the wake"),
        (
            Woken::Refused {
                code: FailureCode::Rejected,
            },
            false,
            "another instance of this repository",
        ),
        (Woken::NothingTaken, false, "took no byte of the wake"),
        (Woken::PartTaken, false, "took part of the wake"),
        (Woken::Buffered, false, "stands in the connection unread"),
        (Woken::Broken, false, "connection ended in an error"),
    ];
    for (answer, holds, words) in answers {
        assert_eq!(
            answer.holds_the_work(),
            holds,
            "{answer:?} holds the work wrongly"
        );
        assert!(
            answer.why_nothing_took_it().contains(words),
            "{answer:?} does not say why nothing took it: {}",
            answer.why_nothing_took_it()
        );
    }
    assert!(
        Woken::Refused {
            code: FailureCode::Unavailable,
        }
        .why_nothing_took_it()
        .contains("could not tell whether this repository is the one it serves")
    );
    assert!(
        Woken::Refused {
            code: FailureCode::IndexInUse,
        }
        .why_nothing_took_it()
        .contains(FailureCode::IndexInUse.word())
    );
}
