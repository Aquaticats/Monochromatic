//! What:
//!  Which end of a commit's scratch tree a submitted request leaves it to.
//! Why:
//!  A tree a landing may still read is removed by that landing or by the age sweep,
//!  and a tree the service confirmed it never took is the command's own to remove.
//!  The decision has to reach the removal,
//!  not only the classifier.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(theServiceNeverTook(withdrawalUnconfirmed)).toBe(false);
//! ```

/// The decision under control.
use super::the_service_never_took;
/// Why a submission failed.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
/// A tree the command made and the place it is made in.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_prepare_ready_shapes::Scratch;
/// What a submission came to.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_a_request_came_to::Submitted;
/// Its own disposable directory.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::PathBuf;

/// What:
///  A submission the service never answered counts as taken,
///  whatever it said,
///  and only a definite answer that the service never took the request gives the tree back.
/// Why:
///  A branch write that is still running reads the private index and the conclusion copies in that tree,
///  so a client that removed it would take them from under a landing that then reads nothing.
///  The cases that are no answer at all come first.
#[test]
fn an_unanswered_submission_keeps_the_tree_and_a_definite_refusal_does_not() {
    let landed: Result<Submitted, ClientFailure> = Ok(Submitted::Landed {
        commit: String::from("abc"),
        already: false,
    });
    let moved: Result<Submitted, ClientFailure> = Ok(Submitted::Moved);
    assert!(
        !the_service_never_took(&landed),
        "a landed commit is the service's tree to remove"
    );
    assert!(
        !the_service_never_took(&moved),
        "a moved branch was answered by the service"
    );
    for unanswered in [
        ClientFailure::WithdrawalUnconfirmed {
            blocker: None,
        },
        ClientFailure::ServiceSilent,
        ClientFailure::MayNotHaveLanded,
        ClientFailure::IndexInUse(String::from("Another program")),
        ClientFailure::Unavailable {
            built: None,
            cause: None,
        },
        ClientFailure::StepTooSlow,
    ] {
        assert!(
            !the_service_never_took(&Err(unanswered.clone())),
            "no definite answer, so the tree stays: {unanswered:?}"
        );
    }
    for refused in [
        ClientFailure::StillWithService {
            minutes: 20,
            blocker: None,
        },
        ClientFailure::Refused,
        ClientFailure::DidNotStart {
            unit: None,
            answer: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ManagerLastWords::Silent,
            asked: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::RequestedStart::Nothing,
        },
        // What: the platform whose remedy applies on a machine with no user service manager, named here as one of the
        //       enums the `service_messages` module itself publishes.
        // Why:  the control's subject is which failures keep a scratch tree, and a `NoActivation` is one whatever the
        //       platform is; the platform is a fixture and not the subject.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ClientFailure.noActivation('linux-without-user-services')
        // ```
        ClientFailure::NoActivation(
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::Platform::LinuxWithoutUserServices,
        ),
        // The manager was never answered, so the request was never sent and no landing can read this tree.
        ClientFailure::ManagerDidNotAnswer {
            waited: std::time::Duration::from_secs(20),
        },
        // The request never reached the service as one line, and a line the service may have is never answered whole:
        //  measured in a fixture whose service stopped with `SIGSTOP` in the write of a 652,332-byte request.
        ClientFailure::ServiceNotReading {
            took_nothing: true,
        },
        ClientFailure::ServiceNotReading {
            took_nothing: false,
        },
        // Nothing answered at the service's address, so the request was never sent at all.
        ClientFailure::NothingAnswered {
            address: String::from("/run/user/1000/x.sock"),
            waited: std::time::Duration::from_secs(10),
        },
    ] {
        assert!(
            the_service_never_took(&Err(refused.clone())),
            "the service never took the request: {refused:?}"
        );
    }
}

/// What:
///  The tree of an unanswered submission is still there when the command ends,
///  and the tree of a request the service confirmed it dropped is removed by the command.
/// Why:
///  The decision has to reach the removal,
///  not only the classifier:
///  the first tree is the one a running branch write reads,
///  and the second is one no landing will ever read.
#[test]
fn a_tree_a_landing_may_still_read_is_left_to_the_service_and_one_it_never_took_is_not() {
    let root: PathBuf = fixture("service-commit-tree-ownership");
    let common: PathBuf = root.join("repo/.git");
    std::fs::create_dir_all(&common).expect("common directory");
    let name: &str = "monochromatic-git-policy-cli-service-0a1b2c3d";
    let mut unanswered: Scratch =
        Scratch::make(common.as_path(), common.as_path(), name).expect("the scratch tree");
    let tree: PathBuf = unanswered.0.clone();
    let answered: Result<Submitted, ClientFailure> = Err(ClientFailure::WithdrawalUnconfirmed {
        blocker: None,
    });
    unanswered.held_by_the_service(!the_service_never_took(&answered));
    drop(unanswered);
    assert!(
        tree.exists(),
        "the tree a write may still read is left to the service: {}",
        tree.display()
    );
    let mut refused: Scratch =
        Scratch::make(common.as_path(), common.as_path(), name).expect("the scratch tree again");
    let dropped: Result<Submitted, ClientFailure> = Err(ClientFailure::StillWithService {
        minutes: 20,
        blocker: None,
    });
    refused.held_by_the_service(!the_service_never_took(&dropped));
    drop(refused);
    assert!(
        !tree.exists(),
        "a request the service confirmed it dropped leaves the tree to the command: {}",
        tree.display()
    );
    remove(root.as_path());
}
