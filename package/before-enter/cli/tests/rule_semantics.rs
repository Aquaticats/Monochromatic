//! What:
//! Condition combinators,
//! named rules,
//! sequence and parallel groups,
//! rewrites and their mistakes.
//! Why:
//! These are the core semantics the design states for how rules combine and act.

use monochromatic_empty_home as _;

mod common;

/// What:
/// What came out of applying all rules to a line.
/// Why:
/// The tests compare the line,
/// the hold and the warnings that rules lead to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EvalResult } from '@monochromatic-dev/before-enter/applying_rules_to_a_line/what_a_rule_looks_at_and_changes.ts';
/// ```
use before_enter::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::EvalResult;

/// What:
/// One line that a person can choose to run,
/// with the rules behind it.
/// Why:
/// When rules clash,
/// the tests look at which rule stands behind which line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Offer } from '@monochromatic-dev/before-enter/applying_rules_to_a_line/what_a_rule_looks_at_and_changes.ts';
/// ```
use before_enter::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::Offer;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// Some tests look at the rules themselves,
/// before any line is checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from '@monochromatic-dev/before-enter/preparing_rules/rules_ready_to_run.ts';
/// ```
use before_enter::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// How rules work together does not depend on the shell,
/// so bash stands for all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

fn bash(
    line: &str,
    rules: &str,
) -> EvalResult {
    return common::evaluate_inline(&[("rules.jsonc", rules)], line, Shell::Bash, None);
}

/// Together with named rules they stand in for the look-around that the patterns do not have.
#[test]
fn condition_combinators_nest_all_any_not() {
    let rules = r#"{"rules":[{"name":"nested","when":{"all":["^echo",{"any":["foo","bar"]},{"not":"baz"}]},"rewrite":{"replace":"^echo","with":"say"}}]}"#;
    assert_eq!(bash("echo foo", rules).line, "say foo");
    assert_eq!(bash("echo bar", rules).line, "say bar");
    assert_eq!(bash("echo baz", rules).line, "echo baz");
    assert_eq!(bash("ls foo", rules).line, "ls foo");
}

/// A rule that only names a condition is how a long one gets reused.
#[test]
fn naming_a_rule_tests_its_when_without_needing_an_action() {
    let rules = r#"{"rules":[{"name":"gate","when":"^echo"},{"name":"uses","when":{"rule":"gate"},"rewrite":{"replace":"^echo","with":"say"}}]}"#;
    assert_eq!(bash("echo hi", rules).line, "say hi");
    assert_eq!(bash("ls hi", rules).line, "ls hi");
}

/// Small rules can then build on each other.
#[test]
fn sequence_lets_each_rule_see_the_previous_result() {
    let rules = r#"{"rules":[{"sequence":[{"name":"one","when":"^one","rewrite":{"replace":"^one","with":"two"}},{"name":"two","when":"^two","rewrite":{"replace":"^two","with":"three"}}]}]}"#;
    assert_eq!(bash("one x", rules).line, "three x");
}

/// Rules that have nothing to do with each other should not depend on their order.
#[test]
fn parallel_group_merges_disjoint_changes() {
    let rules = r#"{"rules":[{"parallel":[{"name":"alpha","when":"^echo","rewrite":{"replace":"foo","with":"alpha"}},{"name":"beta","when":"^echo","rewrite":{"replace":"bar","with":"beta"}}]}]}"#;
    let result = bash("echo foo bar", rules);
    assert_eq!(result.line, "echo alpha beta");
    assert!(!result.hold);
}

/// Only one of the values could win,
/// and the person would not know which.
#[test]
fn parallel_rules_setting_one_variable_differently_hold_and_warn_both() {
    let rules = r#"{"rules":[{"parallel":[{"name":"zero","when":"^printenv","env":{"COLUMNS":"0"}},{"name":"one","when":"^printenv","env":{"COLUMNS":"1"}}]}]}"#;
    let result = bash("printenv X", rules);
    assert!(result.hold);
    let warnings: String = result
        .warnings
        .iter()
        .filter_map(|warning| return warning.text.clone())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(warnings.contains("zero"), "{warnings}");
    assert!(warnings.contains("one"), "{warnings}");
    assert!(warnings.contains("changed the same text"), "{warnings}");
}

/// Rules that agree are no clash.
#[test]
fn parallel_rules_setting_one_variable_to_the_same_value_merge_once() {
    let rules = r#"{"rules":[{"parallel":[{"name":"zero-a","when":"^printenv","env":{"COLUMNS":"0"}},{"name":"zero-b","when":"^printenv","env":{"COLUMNS":"0"}}]}]}"#;
    let result = bash("printenv X", rules);
    assert_eq!(result.line, "COLUMNS=0 printenv X");
    assert!(!result.hold);
    assert!(result.warnings.is_empty());
}

/// Putting both into one line could make a command that neither rule meant.
#[test]
fn parallel_overlapping_rewrites_hold_and_warn_both() {
    let rules = r#"{"rules":[{"parallel":[{"name":"printf","when":"^echo","rewrite":{"replace":"^echo","with":"printf"}},{"name":"say","when":"^echo","rewrite":{"replace":"^echo","with":"say"}}]}]}"#;
    let result = bash("echo hi", rules);
    assert!(result.hold);
    let warnings: String = result
        .warnings
        .iter()
        .filter_map(|warning| return warning.text.clone())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(warnings.contains("printf"));
    assert!(warnings.contains("say"));
}

/// A rule that changed only the first match would leave a line that is half right.
#[test]
fn rewrite_replaces_every_match_and_expands_named_and_numbered_groups() {
    let rules = r#"{"rules":[{"name":"double","when":"^echo","rewrite":{"replace":"(?<digits>[0-9]+)","with":"${digits}-${match[1]}$$"}}]}"#;
    assert_eq!(bash("echo 1 2", rules).line, "echo 1-1$ 2-2$");
}

/// A warning about a change that did not happen would be false.
#[test]
fn rewrite_whose_replace_matches_nothing_changes_nothing_and_warns_nothing() {
    let rules = r#"{"rules":[{"name":"quiet","when":"^echo","rewrite":{"replace":"zzz","with":"yyy"},"warn":"should not print","hold":true}]}"#;
    let result = bash("echo hi", rules);
    assert_eq!(result.line, "echo hi");
    assert!(result.warnings.is_empty());
    assert!(!result.hold);
}

/// Writing the same pattern a second time as a condition would be needless.
#[test]
fn rewrite_without_when_acts_wherever_replace_matches() {
    let rules = r#"{"rules":[{"name":"yolo","rewrite":{"replace":"--yolo","with":"--dangerously-skip-permissions"}}]}"#;
    assert_eq!(
        bash("claude --yolo", rules).line,
        "claude --dangerously-skip-permissions"
    );
    assert_eq!(bash("claude --other", rules).line, "claude --other");
}

/// The inner command is seen by itself and again as a part of the outer one.
#[test]
fn one_piece_of_text_inside_a_nested_command_is_changed_once() {
    let rules =
        r#"{"rules":[{"name":"npm","when":"npm","rewrite":{"replace":"npm","with":"pnpm"}}]}"#;
    assert_eq!(bash("echo $(npm i)", rules).line, "echo $(pnpm i)");
}

/// The parts of one rule belong together.
#[test]
fn a_rule_with_rewrite_and_env_applies_both_when_replace_matches() {
    let rules = r#"{"rules":[{"name":"both","when":"^npm(?:\\s|$)","rewrite":{"replace":"^npm","with":"pnpm"},"env":{"X":"1"}}]}"#;
    assert_eq!(bash("npm i", rules).line, "X=1 pnpm i");
}

/// Half of a rule could do something its author never thought of.
#[test]
fn a_rewrite_rule_whose_replace_matches_nothing_does_not_apply_its_env() {
    let rules = r#"{"rules":[{"name":"both","when":"^npm(?:\\s|$)","rewrite":{"replace":"missing","with":"found"},"env":{"X":"1"}}]}"#;
    let result = bash("npm i", rules);
    assert_eq!(result.line, "npm i");
    assert!(!result.hold);
}

/// The two are written in different ways and have to stand in the right order.
#[test]
fn one_rule_sets_and_removes_several_variables() {
    let rules =
        r#"{"rules":[{"name":"both-ops","when":"^printenv(?:\\s|$)","env":{"A":"1","B":null}}]}"#;
    assert_eq!(
        bash("printenv A", rules).line,
        "A=1 env --unset=B printenv A"
    );
}

/// Such a rule exists to be named by others,
/// and it must stay silent by itself.
#[test]
fn a_condition_only_rule_reports_match_without_warning_or_holding() {
    let rules = r#"{"rules":[{"name":"predicate","when":"^echo"}]}"#;
    let result = bash("echo hi", rules);
    assert_eq!(result.line, "echo hi");
    assert!(result.warnings.is_empty());
    assert!(!result.hold);
    assert_eq!(result.reports.len(), 1);
    assert_eq!(result.reports[0].name, "predicate");
}

/// It would fail on every match,
/// so it is found before any line is typed.
#[test]
fn a_named_group_that_does_not_exist_turns_the_rule_off() {
    let rules = r#"{"rules":[{"name":"bad-group","when":"^echo","rewrite":{"replace":"(a)","with":"${match[2]}"}}]}"#;
    let (home, folder) = common::home_with_rules(&[("bad.jsonc", rules)]);
    let program: CompiledProgram = common::compile_rules(&folder);
    let joined: String = program
        .mistakes
        .iter()
        .map(|mistake| return mistake.message.clone())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(joined.contains("does not exist"), "{joined}");
    assert!(joined.contains("\"2\""), "{joined}");
    let result = bash("echo aa", rules);
    assert_eq!(result.line, "echo aa");
    drop(home);
}

/// Each piece can be right and the whole still wrong.
#[test]
fn a_joined_pattern_that_does_not_compile_is_reported_with_its_text() {
    let rules =
        r#"{"rules":[{"name":"bad-pattern","when":{"concat":["^a","[unclosed"]},"warn":"x"}]}"#;
    let (home, folder) = common::home_with_rules(&[("bad.jsonc", rules)]);
    let program: CompiledProgram = common::compile_rules(&folder);
    let joined: String = program
        .mistakes
        .iter()
        .map(|mistake| return mistake.message.clone())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(joined.contains("^a[unclosed"), "{joined}");
    assert!(joined.contains("does not compile"), "{joined}");
    drop(home);
}

/// Each of them is right about its own command.
#[test]
fn parallel_rules_for_different_commands_are_no_clash() {
    let rules = r#"{"rules":[{"parallel":[{"name":"npm","when":"^npm","rewrite":{"replace":"^npm","with":"pnpm"}},{"name":"lease","when":"^git","rewrite":{"replace":"-f$","with":"--force-with-lease"}}]}]}"#;
    let result = bash("npm install a && git push -f && npm install b", rules);
    assert_eq!(
        result.line,
        "pnpm install a && git push --force-with-lease && pnpm install b"
    );
    assert!(!result.hold);
}

/// Variables with different names do not get into each other's way,
/// and neither does a change of the command behind them.
#[test]
fn parallel_rules_can_write_several_variables_and_change_the_command() {
    let rules = r#"{"rules":[{"parallel":[{"name":"a","when":"^npm","env":{"A":"1"}},{"name":"b","when":"^npm","env":{"B":"2","A":"1"}},{"name":"c","when":"^npm","env":{"C":null}},{"name":"pnpm","when":"^npm","rewrite":{"replace":"^npm","with":"pnpm"}}]}]}"#;
    let result = bash("npm install", rules);
    assert_eq!(result.line, "A=1 B=2 env --unset=C pnpm install");
    assert!(!result.hold);
    assert!(result.warnings.is_empty());
}

/// Only the first and the last difference are known of what several rules did one after another,
/// so everything between them counts as theirs.
#[test]
fn a_sequence_inside_a_parallel_group_still_clashes_over_the_same_text() {
    let rules = r#"{"rules":[{"parallel":[{"sequence":[{"name":"one","when":"^echo","rewrite":{"replace":"a","with":"b"}},{"name":"two","when":"^echo","rewrite":{"replace":"c","with":"d"}}]},{"name":"three","when":"^echo","rewrite":{"replace":"c","with":"e"}}]}]}"#;
    let result = bash("echo a c", rules);
    assert_eq!(result.line, "echo a c");
    assert!(result.hold);
}

/// What:
/// The lines that a person could choose from.
/// Why:
/// Several tests compare only these.
fn offered(result: &EvalResult) -> Vec<&str> {
    return result
        .offers
        .iter()
        .map(|offer| return offer.line.as_str())
        .collect();
}

/// What:
/// The names of the rules behind one of these lines.
/// Why:
/// The question shows only the names.
fn names_behind(offer: &Offer) -> Vec<&str> {
    return offer
        .rules
        .iter()
        .map(|rule| return rule.name.as_str())
        .collect();
}

/// A rule that holds leaves the decision to the person,
/// and that includes the decision between two rules.
#[test]
fn parallel_rules_that_clash_and_hold_offer_each_result() {
    let rules = r#"{"rules":[{"parallel":[{"name":"lease","when":"^git","rewrite":{"replace":"--force","with":"--force-with-lease"},"hold":true},{"name":"dry","when":"^git","rewrite":{"replace":"--force","with":"--dry-run"},"hold":true}]}]}"#;
    let result = bash("git push --force", rules);
    assert!(result.hold);
    assert_eq!(
        offered(&result),
        ["git push --force-with-lease", "git push --dry-run"]
    );
    assert_eq!(names_behind(&result.offers[0]), ["lease"]);
    assert_eq!(names_behind(&result.offers[1]), ["dry"]);
    assert!(
        result.warnings.iter().all(|warning| return !warning
            .text
            .as_deref()
            .unwrap_or("")
            .contains("same text")),
        "{:?}",
        result.warnings
    );
}

/// Without a hold in each of them nobody has said that the person should be asked.
#[test]
fn one_clashing_rule_without_hold_makes_it_a_mistake() {
    let rules = r#"{"rules":[{"parallel":[{"name":"lease","when":"^git","rewrite":{"replace":"--force","with":"--force-with-lease"},"hold":true},{"name":"dry","when":"^git","rewrite":{"replace":"--force","with":"--dry-run"}}]}]}"#;
    let result = bash("git push --force", rules);
    assert!(result.hold);
    assert!(result.offers.is_empty());
    assert_eq!(result.line, "git push --force");
    let warnings: String = format!("{:?}", result.warnings);
    assert!(
        warnings.contains("lease") && warnings.contains("dry"),
        "{warnings}"
    );
}

/// A rule that gets on with both sides of a clash is no part of the choice,
/// and neither is one that comes later.
#[test]
fn every_offered_line_has_the_changes_that_nobody_disputes() {
    let rules = r#"{"rules":[{"parallel":[{"name":"lease","when":"^git","rewrite":{"replace":"--force","with":"--force-with-lease"},"hold":true},{"name":"npm","when":"^npm","rewrite":{"replace":"^npm","with":"pnpm"}},{"name":"dry","when":"^git","rewrite":{"replace":"--force","with":"--dry-run"},"hold":true}]},{"name":"main","when":"^git push","rewrite":{"replace":"master","with":"main"}}]}"#;
    let result = bash("npm ci && git push --force origin master", rules);
    assert_eq!(
        offered(&result),
        [
            "pnpm ci && git push --force-with-lease origin main",
            "pnpm ci && git push --dry-run origin main"
        ]
    );
    assert_eq!(names_behind(&result.offers[1]), ["npm", "dry", "main"]);
}

/// Only one of the lines runs,
/// and the text for afterwards has to be the one of its rule.
#[test]
fn each_offered_line_has_the_text_for_afterwards_of_its_own_rule() {
    let rules = r#"{"strings":{"undo":"undo it with reflog"},"rules":[{"parallel":[{"name":"lease","when":"^git","rewrite":{"replace":"--force","with":"--force-with-lease"},"hold":true,"afterwards":{"string":"undo"}},{"name":"dry","when":"^git","rewrite":{"replace":"--force","with":"--dry-run"},"hold":true}]}]}"#;
    let result = bash("git push --force", rules);
    assert_eq!(
        result.offers[0].rules[0].afterwards.as_deref(),
        Some("before-enter: rule \"lease\": undo it with reflog")
    );
    assert_eq!(result.offers[1].rules[0].afterwards, None);
}

/// Two clashes in one line are two decisions,
/// and every pair of answers is a line.
#[test]
fn two_clashes_offer_every_combination() {
    let rules = r#"{"rules":[{"parallel":[{"name":"a1","when":"^a","rewrite":{"replace":"^a","with":"a1"},"hold":true},{"name":"a2","when":"^a","rewrite":{"replace":"^a","with":"a2"},"hold":true},{"name":"b1","when":"^b","rewrite":{"replace":"^b","with":"b1"},"hold":true},{"name":"b2","when":"^b","rewrite":{"replace":"^b","with":"b2"},"hold":true}]}]}"#;
    let result = bash("a; b", rules);
    let mut lines: Vec<&str> = offered(&result);
    lines.sort_unstable();
    assert_eq!(lines, ["a1; b1", "a1; b2", "a2; b1", "a2; b2"]);
}
