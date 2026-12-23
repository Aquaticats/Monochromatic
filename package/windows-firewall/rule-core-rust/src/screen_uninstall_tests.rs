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
///     `super::fixture_support::rendered_block` renders one screen at the default width.
/// Why:
///     The controls compare whole screen text.
use super::fixture_support::rendered_block;
/// What:
///     `super::uninstall_screens::{ ... }` are the removal screens under control.
/// Why:
///     Each control builds one screen and compares its words.
use super::uninstall_screens::{
    UninstallDecisions,
    UninstallSummary,
    uninstall_choice_confirmation_screen,
    uninstall_done_screen,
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
    };
    let text: String = rendered_block(&uninstall_question_screen(&counts));
    assert!(text.contains("You have 3 decisions in Windows Firewall."));
    assert!(
        text.contains(
            "1 of them ends by itself. It goes in any case, because without wfwc nothing ends it."
        ),
        "text: {text}"
    );
    assert!(text.contains("blocks programs from going out by default here"));
    assert!(text.contains(
        "Type k to keep them, d to delete them too, or press Enter to leave wfwc installed:"
    ));

    let many: UninstallDecisions = UninstallDecisions {
        total: 4,
        ending: 3,
        outbound_blocked: false,
    };
    let many_text: String = rendered_block(&uninstall_question_screen(&many));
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
    };
    let text: String = rendered_block(&uninstall_question_screen(&counts));
    assert!(text.contains("You have 1 decision in Windows Firewall."));
    assert!(!text.contains("cuts those programs off"));
    assert!(!text.contains("end by themselves"));
}

/// What:
///     The kept done screen says the decisions work on and nobody covers new programs in a folder.
/// Why:
///     That is the one sentence point 2 of the brief asks for.
#[test]
fn uninstall_done_with_kept_decisions_names_the_lost_folder_watch() {
    let summary: UninstallSummary = UninstallSummary {
        kept: 2,
        kept_folders: 1,
        deleted: 0,
        ending_removed: 1,
        had_decisions: true,
        restart_pending: true,
        leftovers: Vec::from(["An older wfwc rule stays in Windows Firewall.".to_string()]),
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
    assert!(text.contains("The running wfwc program goes when the PC next starts."));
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
        kept: 0,
        kept_folders: 0,
        deleted: 2,
        ending_removed: 0,
        had_decisions: true,
        restart_pending: false,
        leftovers: Vec::new(),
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
        kept_folders: 0,
        deleted: 0,
        ending_removed: 3,
        had_decisions: true,
        restart_pending: false,
        leftovers: Vec::new(),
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
        kept_folders: 0,
        deleted: 0,
        ending_removed: 0,
        had_decisions: true,
        restart_pending: false,
        leftovers: Vec::new(),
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
    };
    let text: String = rendered_block(&uninstall_choice_confirmation_screen(&counts, false));
    assert!(text.contains("Your 2 decisions will be deleted from Windows Firewall too."));
    assert!(text.contains("cuts those programs off"));
    let kept: String = rendered_block(&uninstall_choice_confirmation_screen(&counts, true));
    assert!(kept.contains("Your 2 decisions stay in Windows Firewall."));
    assert!(!kept.contains("cuts those programs off"));
}
