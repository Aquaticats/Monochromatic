//! What:
//!     Controls that each removal screen names only decision kinds that exist,
//!     states each kind's true effect,
//!     and names the copy left until the next start only when one waits.
//! Why:
//!     The trial pictures showed warnings about kinds that were not there and about a running program nobody saw.

/// What:
///     `super::fixture_support::{ assert_wrapped_screen_matches_section, rendered_block }`
///     compare a screen's whole text with a further fixture section and render it plain.
/// Why:
///     Every new removal screen is checked word for word against its fixture section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertWrappedScreenMatchesSection, renderedBlock } from './fixture_support.ts';
/// ```
use super::fixture_support::{
    assert_wrapped_screen_matches_section,
    rendered_block,
};
/// What:
///     `super::uninstall_effects` holds the kind counts and the effect sentence builders.
/// Why:
///     The controls check each kind's sentence only when its count is present and its condition holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DecisionKinds, deletingEffectLines, endingEffectLines, removedEffectLines } from './uninstall_effects.ts';
/// ```
use super::uninstall_effects::{
    DecisionKinds,
    deleting_effect_lines,
    ending_effect_lines,
    removed_effect_lines,
};
/// What:
///     `super::uninstall_screens` holds the removal screen builders and their values.
/// Why:
///     Each fixture section is compared with the screen built from one plain value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UninstallDecisions, UninstallSummary, uninstallChoiceConfirmationScreen, uninstallDoneScreen, uninstallEndingOnlyQuestionScreen, uninstallQuestionScreen } from './uninstall_screens.ts';
/// ```
use super::uninstall_screens::{
    UninstallDecisions,
    UninstallSummary,
    uninstall_choice_confirmation_screen,
    uninstall_done_screen,
    uninstall_ending_only_question_screen,
    uninstall_question_screen,
};

/// Builds one removal decisions value from explicit counts.
fn decisions(
    total: usize,
    ending: usize,
    outbound_blocked: bool,
    kinds: DecisionKinds,
    ending_kinds: DecisionKinds,
) -> UninstallDecisions {
    return UninstallDecisions {
        total,
        ending,
        outbound_blocked,
        kinds,
        ending_kinds,
    };
}

/// What:
///     The question for two opened ports says deleting closes them again and nothing about programs.
/// Why:
///     The trial PC had no program decisions,
///     and the old question warned about allowed programs that were not there.
#[test]
fn uninstall_question_with_only_opened_ports_closes_them() {
    let counts: UninstallDecisions = decisions(
        2,
        0,
        true,
        DecisionKinds {
            opened_ports: 2,
            ..DecisionKinds::default()
        },
        DecisionKinds::default(),
    );
    assert_wrapped_screen_matches_section(
        &uninstall_question_screen(&counts),
        "wfwc uninstall question, two opened ports",
    );
}

/// What:
///     Allowed programs are shown cut off only where Windows blocks outgoing traffic by default.
/// Why:
///     Where Windows lets programs use the internet by default,
///     deleting an allow decision cuts nothing off.
#[test]
fn deleting_effects_name_allowed_programs_only_when_windows_blocks_outgoing() {
    let kinds: DecisionKinds = DecisionKinds {
        allowed_programs: 1,
        ..DecisionKinds::default()
    };
    let blocked: Vec<String> = deleting_effect_lines(&kinds, true);
    assert!(
        blocked
            .iter()
            .any(|line| return line.contains("cuts off the program you allowed")),
        "lines: {blocked:?}"
    );
    let allowed: Vec<String> = deleting_effect_lines(&kinds, false);
    assert!(allowed.is_empty(), "lines: {allowed:?}");

    let counts_blocked: UninstallDecisions = decisions(1, 0, true, kinds, DecisionKinds::default());
    assert_wrapped_screen_matches_section(
        &uninstall_question_screen(&counts_blocked),
        "wfwc uninstall question, allowed programs while Windows blocks outgoing",
    );
    let counts_allowed: UninstallDecisions =
        decisions(1, 0, false, kinds, DecisionKinds::default());
    assert_wrapped_screen_matches_section(
        &uninstall_question_screen(&counts_allowed),
        "wfwc uninstall question, allowed programs while Windows allows outgoing",
    );
}

/// What:
///     Blocked programs are shown let out only where Windows allows outgoing traffic by default.
/// Why:
///     Where Windows blocks outgoing traffic by default,
///     deleting a block decision changes nothing.
#[test]
fn deleting_effects_name_blocked_programs_only_when_windows_allows_outgoing() {
    let kinds: DecisionKinds = DecisionKinds {
        blocked_programs: 1,
        ..DecisionKinds::default()
    };
    let allowed: Vec<String> = deleting_effect_lines(&kinds, false);
    assert!(
        allowed
            .iter()
            .any(|line| return line.contains("use the internet again")),
        "lines: {allowed:?}"
    );
    let blocked: Vec<String> = deleting_effect_lines(&kinds, true);
    assert!(blocked.is_empty(), "lines: {blocked:?}");

    let counts_allowed: UninstallDecisions =
        decisions(1, 0, false, kinds, DecisionKinds::default());
    assert_wrapped_screen_matches_section(
        &uninstall_question_screen(&counts_allowed),
        "wfwc uninstall question, blocked programs while Windows allows outgoing",
    );
    let counts_blocked: UninstallDecisions = decisions(1, 0, true, kinds, DecisionKinds::default());
    assert_wrapped_screen_matches_section(
        &uninstall_question_screen(&counts_blocked),
        "wfwc uninstall question, blocked programs while Windows blocks outgoing",
    );
}

/// What:
///     Opened and blocked port sentences appear only when a count of that kind is present.
/// Why:
///     A sentence about ports must not appear for a PC with none of that kind.
#[test]
fn deleting_effects_name_ports_only_when_present() {
    let opened: DecisionKinds = DecisionKinds {
        opened_ports: 2,
        ..DecisionKinds::default()
    };
    let opened_lines: Vec<String> = deleting_effect_lines(&opened, true);
    assert_eq!(
        opened_lines,
        Vec::from(["Deleting closes the ports you opened.".to_string()])
    );
    let blocked: DecisionKinds = DecisionKinds {
        blocked_ports: 1,
        ..DecisionKinds::default()
    };
    let blocked_lines: Vec<String> = deleting_effect_lines(&blocked, true);
    assert_eq!(
        blocked_lines,
        Vec::from([
            "Deleting removes the rules that kept visitors out on the ports you blocked."
                .to_string(),
        ])
    );
    let none: DecisionKinds = DecisionKinds::default();
    assert!(deleting_effect_lines(&none, true).is_empty());
}

/// What:
///     An ending decision names its effect in the question while lasting ones keep their own effect.
/// Why:
///     A person with both kinds reads what happens to each separately.
#[test]
fn uninstall_question_names_ending_and_lasting_effects_apart() {
    let counts: UninstallDecisions = decisions(
        2,
        1,
        true,
        DecisionKinds {
            allowed_programs: 1,
            opened_ports: 1,
            ..DecisionKinds::default()
        },
        DecisionKinds {
            opened_ports: 1,
            ..DecisionKinds::default()
        },
    );
    assert_wrapped_screen_matches_section(
        &uninstall_question_screen(&counts),
        "wfwc uninstall question, one ending opened port and one lasting allowed program",
    );
}

/// What:
///     A program allowed for a while and one allowed for good are told apart in the question.
/// Why:
///     "The program you allowed" twice in one question means two programs,
///     and the person has to know which one goes in any case.
#[test]
fn uninstall_question_tells_two_allowed_programs_apart() {
    let one_program: DecisionKinds = DecisionKinds {
        allowed_programs: 1,
        ..DecisionKinds::default()
    };
    let ending: Vec<String> = ending_effect_lines(&one_program, true);
    let lasting: Vec<String> = deleting_effect_lines(&one_program, true);
    let removed: Vec<String> = removed_effect_lines(&one_program, true, true);
    assert!(ending[0].contains("the program you allowed for a while is cut off"));
    assert!(lasting[0].ends_with("the program you allowed."));
    assert!(removed[0].starts_with("The program you allowed for a while is cut off"));
}

/// What:
///     An ending opened port says in the ending-only question that closing it happens when it goes.
/// Why:
///     Every decision on that PC ends by itself,
///     and the person still learns the port closes.
#[test]
fn uninstall_ending_only_question_names_the_ending_port_effect() {
    let counts: UninstallDecisions = decisions(
        1,
        1,
        true,
        DecisionKinds {
            opened_ports: 1,
            ..DecisionKinds::default()
        },
        DecisionKinds {
            opened_ports: 1,
            ..DecisionKinds::default()
        },
    );
    assert_wrapped_screen_matches_section(
        &uninstall_ending_only_question_screen(&counts),
        "wfwc uninstall ending-only question, one opened port",
    );
}

/// What:
///     An ending allowed program says in the ending-only question that it is cut off when it goes.
/// Why:
///     The wording uses the singular and keeps the true condition for outgoing traffic.
#[test]
fn uninstall_ending_only_question_names_the_ending_program_effect() {
    let counts: UninstallDecisions = decisions(
        1,
        1,
        true,
        DecisionKinds {
            allowed_programs: 1,
            ..DecisionKinds::default()
        },
        DecisionKinds {
            allowed_programs: 1,
            ..DecisionKinds::default()
        },
    );
    assert_wrapped_screen_matches_section(
        &uninstall_ending_only_question_screen(&counts),
        "wfwc uninstall ending-only question, one allowed program while Windows blocks outgoing",
    );
}

/// What:
///     Ending a blocked program is named only when Windows allows outgoing traffic by default.
/// Why:
///     Where Windows blocks outgoing traffic,
///     ending a block decision lets nothing out.
#[test]
fn ending_effects_name_blocked_programs_only_when_windows_allows_outgoing() {
    let kinds: DecisionKinds = DecisionKinds {
        blocked_programs: 1,
        ..DecisionKinds::default()
    };
    let allowed: Vec<String> = ending_effect_lines(&kinds, false);
    assert!(
        allowed
            .iter()
            .any(|line| return line.contains("can use the internet again")),
        "lines: {allowed:?}"
    );
    let blocked: Vec<String> = ending_effect_lines(&kinds, true);
    assert!(blocked.is_empty(), "lines: {blocked:?}");
}

/// What:
///     Ending a blocked port names the rule that kept visitors out in singular and plural.
/// Why:
///     One port has one rule and several ports have several rules.
#[test]
fn ending_effects_word_blocked_ports_in_singular_and_plural() {
    let one: DecisionKinds = DecisionKinds {
        blocked_ports: 1,
        ..DecisionKinds::default()
    };
    let one_lines: Vec<String> = ending_effect_lines(&one, true);
    assert_eq!(
        one_lines,
        Vec::from([
            "When it goes, the rule that kept visitors out on the port you blocked for a while is gone."
                .to_string(),
        ])
    );
    let many: DecisionKinds = DecisionKinds {
        blocked_ports: 2,
        ..DecisionKinds::default()
    };
    let many_lines: Vec<String> = ending_effect_lines(&many, true);
    assert_eq!(
        many_lines,
        Vec::from([
            "When they go, the rules that kept visitors out on the ports you blocked for a while are gone."
                .to_string(),
        ])
    );
}

/// What:
///     The confirmation after `d` names both effects of the kinds it deletes.
/// Why:
///     The trial confirmation repeated the same wrong program warning for a PC with only ports.
#[test]
fn uninstall_confirmation_to_delete_names_effects_of_deleted_kinds() {
    let counts: UninstallDecisions = decisions(
        2,
        0,
        true,
        DecisionKinds {
            allowed_programs: 1,
            opened_ports: 1,
            ..DecisionKinds::default()
        },
        DecisionKinds::default(),
    );
    assert_wrapped_screen_matches_section(
        &uninstall_choice_confirmation_screen(&counts, false),
        "wfwc uninstall confirmation, delete with one allowed program and one opened port",
    );
}

/// What:
///     The confirmation after `k` names only the effect of ending decisions that go anyway.
/// Why:
///     Lasting decisions stay,
///     so deleting effects would be untrue for them.
#[test]
fn uninstall_confirmation_to_keep_names_the_ending_effect() {
    let counts: UninstallDecisions = decisions(
        2,
        1,
        true,
        DecisionKinds {
            blocked_programs: 1,
            opened_ports: 1,
            ..DecisionKinds::default()
        },
        DecisionKinds {
            opened_ports: 1,
            ..DecisionKinds::default()
        },
    );
    assert_wrapped_screen_matches_section(
        &uninstall_choice_confirmation_screen(&counts, true),
        "wfwc uninstall confirmation, keep with one ending opened port and one lasting blocked program",
    );
}

/// What:
///     The done screen reports the effects of deleted decisions in the past tense.
/// Why:
///     After removal the person reads what is now true for the decisions that went.
#[test]
fn uninstall_done_with_deleted_decisions_reports_their_effects() {
    let summary: UninstallSummary = UninstallSummary {
        deleted: 2,
        had_decisions: true,
        outbound_blocked: false,
        deleted_kinds: DecisionKinds {
            opened_ports: 1,
            blocked_programs: 1,
            ..DecisionKinds::default()
        },
        ..UninstallSummary::default()
    };
    assert_wrapped_screen_matches_section(
        &uninstall_done_screen(&summary),
        "wfwc uninstall done, deleted opened port and blocked program",
    );
}

/// What:
///     The done screen reports effects of ending decisions and names the copy left until the next start.
/// Why:
///     The trial screen spoke of a running program nobody saw;
///     the person needs the actual file and when Windows deletes it.
#[test]
fn uninstall_done_names_the_copy_left_until_the_next_start() {
    let summary: UninstallSummary = UninstallSummary {
        kept: 1,
        ending_removed: 1,
        had_decisions: true,
        outbound_blocked: true,
        restart_copy: Some("C:\\ProgramData\\wfwc-uninstall-123-456.exe".to_string()),
        ending_kinds: DecisionKinds {
            allowed_programs: 1,
            ..DecisionKinds::default()
        },
        ..UninstallSummary::default()
    };
    assert_wrapped_screen_matches_section(
        &uninstall_done_screen(&summary),
        "wfwc uninstall done, kept one decision and one ending allowed program with a copy until next start",
    );
}

/// What:
///     Without a moved running program the done screen names no copy.
/// Why:
///     Nothing remains until the next start,
///     so a sentence about a waiting file would be untrue.
#[test]
fn uninstall_done_without_a_copy_leaves_the_restart_sentence_out() {
    let summary: UninstallSummary = UninstallSummary {
        deleted: 1,
        had_decisions: true,
        outbound_blocked: true,
        deleted_kinds: DecisionKinds {
            opened_ports: 1,
            ..DecisionKinds::default()
        },
        ..UninstallSummary::default()
    };
    let screen = uninstall_done_screen(&summary);
    assert_wrapped_screen_matches_section(
        &screen,
        "wfwc uninstall done, deleted one opened port without a copy",
    );
    assert!(!rendered_block(&screen).contains("until the PC next starts"));
}

/// What:
///     A long waiting-copy path stays whole on its own line.
/// Why:
///     A path cut in the middle cannot tell the person where the file is.
#[test]
fn uninstall_done_keeps_the_restart_copy_path_whole() {
    let long_path: String = format!(
        "C:\\ProgramData\\{}\\wfwc-uninstall-123-456.exe",
        "a".repeat(100)
    );
    let summary: UninstallSummary = UninstallSummary {
        deleted: 1,
        had_decisions: true,
        restart_copy: Some(long_path.clone()),
        ..UninstallSummary::default()
    };
    let text: String = rendered_block(&uninstall_done_screen(&summary));
    assert!(
        text.split('\n')
            .any(|line| return line == format!("  {long_path}")),
        "text: {text}"
    );
}

/// What:
///     A single removed opened port uses the singular past-tense sentence.
/// Why:
///     One port reads "The port you opened is closed",
///     not "ports are".
#[test]
fn removed_effects_word_one_opened_port_in_singular() {
    let kinds: DecisionKinds = DecisionKinds {
        opened_ports: 1,
        ..DecisionKinds::default()
    };
    let lines: Vec<String> = removed_effect_lines(&kinds, true, false);
    assert_eq!(
        lines,
        Vec::from(["The port you opened is closed.".to_string()])
    );
}
