//! What:
//!  The controls of the facts plan steps 19 and 20 own:
//!  the covered entry and the coverage comparison answer unknown with the step
//!  named,
//!  the cancel command answers its own word and usage line,
//!  and the boot setup is handed through as the caller read it.
//! Why:
//!  A report over these facts must not print a pass for a read nobody made,
//!  and the boot setup must be the value the gather answered rather than a
//!  second reading,
//!  so all four arms are shown from one call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [, setup, cancel] = theFactsALaterStepOwns({ account: 1000, bootSetup });
//! expect(checkCancelCommand(cancel).kind).toBe('pass');
//! ```

/// One constructor a control reads,
/// and the value it is handed.
use super::{
    TheFactsALaterStepOwns,
    the_facts_a_later_step_owns,
};
/// The boot setup of a machine whose setup run wrote the plan,
/// which this file hands in rather than reading.
use crate::doctor_zfs_route::route_test_facts::healthy_boot_setup;
/// The checks these four facts answer,
/// and the states they answer.
use crate::doctor_zfs_route::{
    BootProtectionFacts,
    BootSetupFacts,
    CancelCommandFacts,
    CheckOutcome,
    SanoidReport,
    check_boot_protection,
    check_cancel_command,
    check_service_unit,
};

/// The account a control states.
const AN_ACCOUNT: u32 = 1000;

/// What:
///  The covered entry and the coverage comparison answer unknown,
///  each naming the plan step that owns it.
/// Why:
///  A pass on an entry nobody read would tell a person a checkout is protected
///  when nothing proved it.
///  A finding would send them to repair a file nobody looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(checkBootProtection(protection).kind).toBe('unknown');
/// ```
#[test]
fn the_two_facts_of_later_steps_answer_unknown() {
    let (protection, _setup, _cancel, sanoid): (
        BootProtectionFacts,
        BootSetupFacts,
        CancelCommandFacts,
        SanoidReport,
    ) = the_facts_a_later_step_owns(TheFactsALaterStepOwns {
        account: AN_ACCOUNT,
        boot_setup: healthy_boot_setup(),
    });
    let entry: CheckOutcome = check_boot_protection(&protection);
    let CheckOutcome::Unknown {
        reason,
    } = entry
    else {
        panic!("an entry nobody read is unknown: {entry:?}");
    };
    assert!(reason.contains("plan step 19"), "{reason}");
    let CheckOutcome::Unknown {
        reason: coverage,
    } = sanoid.outcome
    else {
        panic!("a comparison nobody made is unknown: {:?}", sanoid.outcome);
    };
    assert!(coverage.contains("plan step 20"), "{coverage}");
    assert!(sanoid.lines.is_empty());
    assert_eq!(protection.wanted_owner, AN_ACCOUNT);
}

/// What:
///  The cancel command answers the word the build carries and the first line
///  of its own usage,
///  so its check passes on a build that has the command.
/// Why:
///  The line's only fact is the built command,
///  and a value that stated another word would report a command nobody ships.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(checkCancelCommand(cancel).kind).toBe('pass');
/// ```
#[test]
fn the_cancel_command_answers_its_own_grammar() {
    let (_protection, _setup, cancel, _sanoid) =
        the_facts_a_later_step_owns(TheFactsALaterStepOwns {
            account: AN_ACCOUNT,
            boot_setup: healthy_boot_setup(),
        });
    assert_eq!(
        cancel.word,
        crate::worktree_clone_removal_cancel::cancel_arguments::CANCEL_COMMAND_WORD
    );
    let usage: String = crate::worktree_clone_removal_cancel::cancel_arguments::usage();
    assert_eq!(
        cancel.usage_line,
        usage.lines().next().expect("the usage has a line")
    );
    let answer: CheckOutcome = check_cancel_command(&cancel);
    assert!(
        matches!(answer, CheckOutcome::Pass { .. }),
        "a build that carries the command passes: {answer:?}"
    );
}

/// What:
///  The boot setup this call is handed is the value its own check answers
///  from,
///  word for word.
/// Why:
///  A second reading here would let the report print a setup nobody gathered,
///  and a plan the gather compared with one file could be judged against
///  another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [, setup] = theFactsALaterStepOwns({ account, bootSetup });
/// expect(setup).toBe(bootSetup);
/// ```
#[test]
fn the_boot_setup_handed_in_is_the_one_the_report_prints() {
    let setup: BootSetupFacts = healthy_boot_setup();
    let (_protection, handed, _cancel, _sanoid) =
        the_facts_a_later_step_owns(TheFactsALaterStepOwns {
            account: AN_ACCOUNT,
            boot_setup: setup,
        });
    let answer: CheckOutcome = check_service_unit(&handed);
    assert!(
        matches!(answer, CheckOutcome::Pass { .. }),
        "the setup the caller read is the one the check answers from: {answer:?}"
    );
}
