//! What:
//!     Controls for the screens that removing wfwc shows.
//! Why:
//!     Every word of the removal is compared as whole rendered text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Screens are rendered through the shared test helper.
//! ```

/// What:
///     `super::fixture_support::rendered_block` renders one screen plain at the widest width
///     and drops the final newline.
/// Why:
///     The controls compare each removal screen's whole rendered text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderedBlock } from './fixture_support.ts';
/// ```
use super::fixture_support::rendered_block;
/// What:
///     `super::uninstall_screens` holds the removal screen builders and their count values:
///     `uninstall_question_screen`,
///     `uninstall_done_screen` and `UninstallDecisions`.
/// Why:
///     Each control builds one removal screen from a count or summary
///     and compares its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UninstallDecisions, UninstallSummary, uninstallChoiceConfirmationScreen,
///   uninstallDoneScreen, uninstallEndingOnlyQuestionScreen, uninstallQuestionScreen } from './uninstall_screens.ts';
/// ```
use super::uninstall_effects::DecisionKinds;
use super::uninstall_screens::{
    UninstallDecisions,
    UninstallSummary,
    uninstall_choice_confirmation_screen,
    uninstall_done_screen,
    uninstall_ending_only_question_screen,
    uninstall_question_screen,
};

/// What:
///     The question names the count,
///     the ending answers,
///     the blocked-outbound warning and all three answers.
/// Why:
///     A person must see what deleting their decisions does before typing an answer.
#[test]
fn uninstall_question_shows_count_warning_and_answers() {
    let counts: UninstallDecisions = UninstallDecisions {
        total: 3,
        ending: 1,
        outbound_blocked: true,
        kinds: DecisionKinds {
            allowed_programs: 2,
            opened_ports: 1,
            ..DecisionKinds::default()
        },
        ending_kinds: DecisionKinds {
            opened_ports: 1,
            ..DecisionKinds::default()
        },
    };
    // `&uninstall_question_screen(&counts)` borrows the built screen read-only for `rendered_block`.
    let text: String = rendered_block(&uninstall_question_screen(&counts));
    assert!(text.contains("You have 3 decisions in Windows Firewall."));
    assert!(
        text.contains(
            "1 of them ends by itself. It goes in any case, because without wfwc nothing ends it."
        ),
        "text: {text}"
    );
    let joined_words: String = text.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(
        joined_words.contains("Windows stops every program here that nobody allowed"),
        "text: {text}"
    );
    assert!(text.contains(
        "Type k to keep them, d to delete them too, or press Enter to leave wfwc installed:"
    ));

    let many: UninstallDecisions = UninstallDecisions {
        total: 4,
        ending: 3,
        outbound_blocked: false,
        kinds: DecisionKinds {
            blocked_programs: 1,
            opened_ports: 3,
            ..DecisionKinds::default()
        },
        ending_kinds: DecisionKinds {
            opened_ports: 3,
            ..DecisionKinds::default()
        },
    };
    let many_text: String = rendered_block(&uninstall_question_screen(&many));
    // What: `.split_whitespace()` yields the words without line breaks,
    //       `.collect::<Vec<&str>>()` gathers them into an owned list of borrowed words,
    //       and `.join(" ")` puts them back on one line.
    // Why: A wrapped sentence is compared without depending on where the screen wrapped it.
    let many_joined: String = many_text
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    assert!(many_joined.contains(
        "3 of them end by themselves. They go in any case, because without wfwc nothing ends them."
    ), "text: {many_text}");
}

/// What:
///     Without blocked outgoing traffic the question leaves that sentence out.
/// Why:
///     A warning that is not true would mislead the person.
#[test]
fn uninstall_question_is_short_when_outbound_is_allowed() {
    let counts: UninstallDecisions = UninstallDecisions {
        total: 1,
        ending: 0,
        outbound_blocked: false,
        kinds: DecisionKinds {
            allowed_programs: 1,
            ..DecisionKinds::default()
        },
        ..UninstallDecisions::default()
    };
    let text: String = rendered_block(&uninstall_question_screen(&counts));
    assert!(text.contains("You have 1 decision in Windows Firewall."));
    assert!(!text.contains("cuts off the programs you allowed"));
    assert!(!text.contains("end by themselves"));
}

/// What:
///     The kept done screen says the decisions work on and nobody covers new programs in a folder.
/// Why:
///     A person who keeps decisions must know that folder cover ends with wfwc,
///     while their program and port decisions stay in Windows Firewall.
#[test]
fn uninstall_done_with_kept_decisions_names_the_lost_folder_watch() {
    let summary: UninstallSummary = UninstallSummary {
        kept: 2,
        kept_folders: 1,
        deleted: 0,
        ending_removed: 1,
        had_decisions: true,
        restart_copy: Some("C:\\ProgramData\\wfwc-uninstall-123-456.exe".to_string()),
        ending_kinds: DecisionKinds {
            opened_ports: 1,
            ..DecisionKinds::default()
        },
        leftovers: Vec::from(["An older wfwc rule stays in Windows Firewall.".to_string()]),
        ..UninstallSummary::default()
    };
    let text: String = rendered_block(&uninstall_done_screen(&summary));
    let joined: String = text.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(text.contains("Done."));
    assert!(text.contains("wfwc is removed."));
    assert!(joined.contains(
        "Your 2 decisions stay in Windows Firewall and work on without wfwc, but nobody covers new programs in a folder any more."
    ), "text: {text}");
    assert!(joined.contains(
        "1 decision that would have ended by itself was removed too, because without wfwc nothing ends it."
    ));
    assert!(text.contains("An older wfwc rule stays in Windows Firewall."));
    assert!(
        joined.contains(
            "A copy of the wfwc program stays until the PC next starts, then Windows deletes it:"
        ),
        "text: {text}"
    );
    assert!(text.contains("C:\\ProgramData\\wfwc-uninstall-123-456.exe"));
    assert!(!text.contains("The running wfwc program goes"));
    assert!(
        joined.contains(
            "Your kept decisions are stored for a later setup in the Windows registry under HKEY_LOCAL_MACHINE\\SOFTWARE\\wfwc."
        ),
        "text: {text}"
    );
}

/// What:
///     The deleted done screen says the decisions were deleted and not that any stay.
/// Why:
///     The outcome must follow the person's answer.
#[test]
fn uninstall_done_with_deleted_decisions_words_it_as_deleted() {
    let summary: UninstallSummary = UninstallSummary {
        deleted: 2,
        had_decisions: true,
        ..UninstallSummary::default()
    };
    let text: String = rendered_block(&uninstall_done_screen(&summary));
    assert!(text.contains("Your 2 decisions were deleted from Windows Firewall."));
    assert!(!text.contains("nobody covers new programs"));
    assert!(!text.contains("next starts"));
}

/// What:
///     The done line keeps one space between `Done.` and the sentence after it.
/// Why:
///     Every other screen leaves one space between words,
///     and the removal screen must match them.
#[test]
fn uninstall_done_line_has_one_space_after_done() {
    // `..UninstallSummary::default()` fills every other field from the default value.
    let summary: UninstallSummary = UninstallSummary {
        deleted: 1,
        ..UninstallSummary::default()
    };
    let text: String = rendered_block(&uninstall_done_screen(&summary));
    assert!(text.contains("Done. wfwc is removed."), "text: {text}");
    assert!(!text.contains("Done.  wfwc"));
}

/// What:
///     The done screen words plural ending decisions as decisions and says without wfwc nothing ends them.
/// Why:
///     One and them do not fit,
///     and an ending answer is removed before it ends.
#[test]
fn uninstall_done_with_many_ending_decisions_words_it_as_decisions() {
    let summary: UninstallSummary = UninstallSummary {
        kept: 1,
        ending_removed: 3,
        had_decisions: true,
        ..UninstallSummary::default()
    };
    let text: String = rendered_block(&uninstall_done_screen(&summary));
    let joined: String = text.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(joined.contains(
        "3 decisions that would have ended by themselves were removed too, because without wfwc nothing ends them."
    ), "text: {text}");
    assert!(!text.contains("ended by itself was removed"));
}

/// What:
///     Kept decisions that name no folder do not mention folder cover in the last screen.
/// Why:
///     Saying nobody covers a folder warns about a folder only when one of them was kept.
#[test]
fn uninstall_done_with_kept_file_decisions_leaves_out_folder_watch() {
    let summary: UninstallSummary = UninstallSummary {
        kept: 2,
        had_decisions: true,
        ..UninstallSummary::default()
    };
    let text: String = rendered_block(&uninstall_done_screen(&summary));
    let joined: String = text.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(
        joined.contains("Your 2 decisions stay in Windows Firewall and work on without wfwc."),
        "text: {text}"
    );
    assert!(
        joined.contains(
            "Your kept decisions are stored for a later setup in the Windows registry under HKEY_LOCAL_MACHINE\\SOFTWARE\\wfwc."
        ),
        "text: {text}"
    );
    assert!(!text.contains("nobody covers new programs in a folder any more"));
}

/// What:
///     The confirmation for a set choice shows the same warning when deleting.
/// Why:
///     A terminal run with --decisions delete still tells the person what is cut off.
#[test]
fn uninstall_choice_confirmation_warns_before_deleting() {
    let counts: UninstallDecisions = UninstallDecisions {
        total: 2,
        ending: 0,
        outbound_blocked: true,
        kinds: DecisionKinds {
            allowed_programs: 2,
            ..DecisionKinds::default()
        },
        ..UninstallDecisions::default()
    };
    let text: String = rendered_block(&uninstall_choice_confirmation_screen(&counts, false));
    let words: String = text.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(text.contains("Your 2 decisions will be deleted from Windows Firewall too."));
    assert!(
        words.contains("cuts off the programs you allowed"),
        "text: {text}"
    );
    let kept: String = rendered_block(&uninstall_choice_confirmation_screen(&counts, true));
    assert!(kept.contains("Your 2 decisions stay in Windows Firewall."));
    assert!(!kept.contains("cuts off the programs you allowed"));
}

/// What:
///     One decision is spoken of as one in the question and in the confirmation.
/// Why:
///     A person with a single decision reads "it",
///     not "them".
#[test]
fn uninstall_with_one_decision_words_it_as_one() {
    let counts: UninstallDecisions = UninstallDecisions {
        total: 1,
        ending: 0,
        outbound_blocked: false,
        ..UninstallDecisions::default()
    };
    let question: String = rendered_block(&uninstall_question_screen(&counts));
    let question_words: String = question.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(
        question_words.contains(
            "Type k to keep it, d to delete it too, or press Enter to leave wfwc installed:"
        ),
        "text: {question}"
    );
    let kept: String = rendered_block(&uninstall_choice_confirmation_screen(&counts, true));
    assert!(
        kept.contains("Your 1 decision stays in Windows Firewall."),
        "text: {kept}"
    );
}

/// What:
///     When every decision ends by itself,
///     nothing offers to keep one.
/// Why:
///     Keeping would have no effect,
///     and the person still reads that allowed programs are cut off.
#[test]
fn uninstall_with_only_ending_decisions_offers_no_keeping() {
    let counts: UninstallDecisions = UninstallDecisions {
        total: 2,
        ending: 2,
        outbound_blocked: true,
        kinds: DecisionKinds {
            allowed_programs: 2,
            ..DecisionKinds::default()
        },
        ending_kinds: DecisionKinds {
            allowed_programs: 2,
            ..DecisionKinds::default()
        },
    };
    let sentence: &str = "Your 2 decisions in Windows Firewall end by themselves and go together with wfwc, because without wfwc nothing ends them.";
    let question: String = rendered_block(&uninstall_ending_only_question_screen(&counts));
    let question_words: String = question.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(question_words.contains(sentence), "text: {question}");
    assert!(
        question_words.contains("the programs you allowed for a while are cut off"),
        "text: {question}"
    );
    assert!(!question_words.contains("to keep"), "text: {question}");
    let kept: String = rendered_block(&uninstall_choice_confirmation_screen(&counts, true));
    let kept_words: String = kept.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(kept_words.contains(sentence), "text: {kept}");
    assert!(
        !kept_words.contains("stay in Windows Firewall"),
        "text: {kept}"
    );
}

/// What:
///     The confirmation counts the decisions that stay apart from the ones that end by themselves.
/// Why:
///     "3 stay" followed by "1 of them goes" would contradict itself,
///     and with everything deleted the ones that end are nothing special.
#[test]
fn uninstall_choice_confirmation_counts_staying_decisions_apart() {
    let counts: UninstallDecisions = UninstallDecisions {
        total: 3,
        ending: 1,
        outbound_blocked: false,
        kinds: DecisionKinds {
            blocked_programs: 1,
            opened_ports: 2,
            ..DecisionKinds::default()
        },
        ending_kinds: DecisionKinds {
            opened_ports: 1,
            ..DecisionKinds::default()
        },
    };
    let kept: String = rendered_block(&uninstall_choice_confirmation_screen(&counts, true));
    let kept_words: String = kept.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(
        kept_words.contains(
            "Your 2 decisions stay in Windows Firewall. 1 more ends by itself and goes in any case"
        ),
        "text: {kept}"
    );
    let deleted: String = rendered_block(&uninstall_choice_confirmation_screen(&counts, false));
    assert!(
        deleted.contains("Your 3 decisions will be deleted from Windows Firewall too."),
        "text: {deleted}"
    );
    assert!(!deleted.contains("by itself"), "text: {deleted}");
}
