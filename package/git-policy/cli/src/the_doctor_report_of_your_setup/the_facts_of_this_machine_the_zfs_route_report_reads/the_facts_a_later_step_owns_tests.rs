//! What:
//!  The controls of the four facts plan steps 19 and 20 own:
//!  the covered entry and the boot setup are handed through as the caller read them,
//!  the cancel command answers its own word and usage line,
//!  and the coverage comparison is the one still stated as not read,
//!  naming the step that owns it.
//! Why:
//!  A report over these facts must not print a pass for a read nobody made,
//!  and the entry and the boot setup must be the values the gather answered rather than a second reading,
//!  so all four arms are shown from one call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [protection, setup, cancel, sanoid] = theFactsALaterStepOwns({ protection, bootSetup });
//! expect(sanoid.outcome.kind).toBe('unknown');
//! ```

/// One constructor a control reads,
/// and the value it is handed.
use super::{
    TheFactsALaterStepOwns,
    the_facts_a_later_step_owns,
};
/// The boot setup of a machine whose setup run wrote the plan,
/// and the covered entry of one whose entry carries the flag,
/// which this file hands in rather than reading.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_boot_and_sanoid::{
    healthy_boot_protection,
    healthy_boot_setup,
};
/// The checks these four facts answer,
/// and the states they answer.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::{
    boot_protection_checks::BootProtectionFacts,
    boot_protection_checks::check_boot_protection,
    boot_setup_checks::check_service_unit,
    boot_setup_facts::BootSetupFacts,
    cancel_command_checks::CancelCommandFacts,
    cancel_command_checks::check_cancel_command,
    check_outcome::CheckOutcome,
    sanoid_report::SanoidReport,
};

/// What:
///  The coverage comparison is the one fact still stated as not read,
///  and it names the plan step that owns it.
/// Why:
///  An empty comparison would pass a machine nobody compared,
///  and a finding would send a person to repair a file nobody looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(sanoid.outcome.kind).toBe('unknown');
/// ```
#[test]
fn the_coverage_comparison_is_the_one_fact_of_a_later_step() {
    let (_protection, _setup, _cancel, sanoid): (
        BootProtectionFacts,
        BootSetupFacts,
        CancelCommandFacts,
        SanoidReport,
    ) = the_facts_a_later_step_owns(TheFactsALaterStepOwns {
        protection: healthy_boot_protection(),
        boot_setup: healthy_boot_setup(),
    });
    let CheckOutcome::Unknown {
        reason: coverage,
    } = sanoid.outcome
    else {
        panic!("a comparison nobody made is unknown: {:?}", sanoid.outcome);
    };
    assert!(coverage.contains("plan step 20"), "{coverage}");
    assert!(sanoid.lines.is_empty());
}

/// What:
///  The covered entry this call is handed is the value its own check answers from,
///  word for word.
/// Why:
///  A second reading here would let the report print an entry nobody read,
///  and the line would no longer be the read the boot's own check judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [handed] = theFactsALaterStepOwns({ protection, bootSetup });
/// expect(handed).toEqual(protection);
/// ```
#[test]
fn the_covered_entry_handed_in_is_the_one_the_report_prints() {
    let protection: BootProtectionFacts = healthy_boot_protection();
    let (handed, _setup, _cancel, _sanoid) = the_facts_a_later_step_owns(TheFactsALaterStepOwns {
        protection: protection.clone(),
        boot_setup: healthy_boot_setup(),
    });
    assert_eq!(handed, protection);
    let answer: CheckOutcome = check_boot_protection(&handed);
    assert!(
        matches!(answer, CheckOutcome::Pass { .. }),
        "the entry the caller read is the one the check answers from: {answer:?}"
    );
}

/// What:
///  The cancel command answers the word the build carries and the first line of its own usage,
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
            protection: healthy_boot_protection(),
            boot_setup: healthy_boot_setup(),
        });
    assert_eq!(
        cancel.word,
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::CANCEL_COMMAND_WORD
    );
    let usage: String = crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::usage();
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
///  The boot setup this call is handed is the value its own check answers from,
///  word for word.
/// Why:
///  A second reading here would let the report print a setup nobody gathered,
///  and a plan the gather compared with one file could be judged against another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [, setup] = theFactsALaterStepOwns({ protection, bootSetup });
/// expect(setup).toBe(bootSetup);
/// ```
#[test]
fn the_boot_setup_handed_in_is_the_one_the_report_prints() {
    let setup: BootSetupFacts = healthy_boot_setup();
    let (_protection, handed, _cancel, _sanoid) =
        the_facts_a_later_step_owns(TheFactsALaterStepOwns {
            protection: healthy_boot_protection(),
            boot_setup: setup,
        });
    let answer: CheckOutcome = check_service_unit(&handed);
    assert!(
        matches!(answer, CheckOutcome::Pass { .. }),
        "the setup the caller read is the one the check answers from: {answer:?}"
    );
}
