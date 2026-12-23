//! What:
//!     Finding rules of Windows and other programs by typed words,
//!     and finding a block rule that still refuses an allowed program.
//! Why:
//!     `wfwc rules <words>` searches every other rule on the PC,
//!     and an allow that a named block overrides must not claim success.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function matchingOtherRules(rules: OtherRule[], words: string): OtherRule[]
//! export function blockingRuleFor(rules: OtherRule[], program: ProgramMatch): OtherRule | null
//! ```

/// What:
///     `crate::rule_shapes::is_windows_builtin_other` says which rules Windows shipped.
/// Why:
///     A rule search sorts Windows' rules after other programs' rules by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWindowsBuiltinOther } from './rule_shapes.ts';
/// ```
use crate::rule_shapes::is_windows_builtin_other;
/// What:
///     `crate::uninstall_plan::rule_is_wfwc_own` says whether a Windows rule belongs to wfwc's own answers.
/// Why:
///     Allowing a program deletes other programs' rules,
///     while wfwc's own answers change through stored answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleIsWfwcOwn } from './uninstall_plan.ts';
/// ```
use crate::uninstall_plan::rule_is_wfwc_own;
/// What:
///     `wfwc_rule_core::ProgramMatch` is one program file found by lookup.
/// Why:
///     A blocking rule is matched against the program's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::ProgramMatch;
/// What:
///     `wfwc_rule_core::{ Action, Direction, WindowsPath }` are a rule's action,
///     direction and Windows path text,
///     and `wfwc_rule_core::screen::BlockingRule` is one blocking rule with whether Windows shipped it.
/// Why:
///     Only an enabled outgoing block rule can still refuse an allowed program,
///     and folder summaries name blocking rules with their origin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, WindowsPath, BlockingRule } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    WindowsPath,
    screen::BlockingRule,
};
/// What:
///     `wfwc_service_messages::OtherRule` is the serializable shape of one rule of Windows or
///     another program:
///     its name,
///     action,
///     direction,
///     networks,
///     ports and program path.
/// Why:
///     Search reads the name and description,
///     and blocking detection reads the action,
///     direction and program path from these plain properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::OtherRule;

/// What:
///     `compare_matched_other_rules` orders matched rules with name matches first,
///     then other programs' rules before Windows' own and by lower-case name and description.
/// Why:
///     A rule whose own name fits the words is listed before one found only by its program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareMatchedOtherRules(left: [OtherRule, boolean],
///   right: [OtherRule, boolean]): number
/// ```
fn compare_matched_other_rules(
    left: &(OtherRule, bool),
    right: &(OtherRule, bool),
) -> std::cmp::Ordering {
    // `left_key` puts name matches first, then other programs before Windows and lower-case names.
    let left_key: (bool, bool, String, String) = (
        !left.1,
        is_windows_builtin_other(&left.0),
        left.0.name.to_lowercase(),
        left.0.description.to_lowercase(),
    );
    // `right_key` uses the same keys for the other matched rule.
    let right_key: (bool, bool, String, String) = (
        !right.1,
        is_windows_builtin_other(&right.0),
        right.0.name.to_lowercase(),
        right.0.description.to_lowercase(),
    );
    return left_key.cmp(&right_key);
}

/// What:
///     `matching_other_rules` returns every other rule whose name or program path contains every typed word.
/// Why:
///     `wfwc rules file sharing` finds rules by their Windows display name
///     and `wfwc rules winprog` finds a rule of Windows by the program it is about;
///     words in any order all have to appear and name matches come first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchingOtherRules(rules: OtherRule[], words: string): OtherRule[] {
///   const needles = words.toLowerCase().split(/\s+/).filter(Boolean);
///   return rules
///     .map((r) => ({ r, byName: needles.every((n) => r.name.toLowerCase().includes(n)) }))
///     .filter(({ r, byName }) => byName || needles.every((n) => r.application_name.toLowerCase().includes(n)))
///     .sort((a, b) => Number(b.byName) - Number(a.byName) || compareNames(a.r, b.r))
///     .map(({ r }) => r);
/// }
/// ```
pub fn matching_other_rules(
    rules: &[OtherRule],
    words: &str,
) -> Vec<OtherRule> {
    // `Vec::new()` starts the needles list empty.
    let mut needles: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        needles.push(word.to_lowercase());
    }
    // Each entry pairs a matching rule with whether its own name fits every word.
    let mut matches: Vec<(OtherRule, bool)> = Vec::new();
    for rule in rules {
        let name: String = rule.name.to_lowercase();
        let program: String = rule.application_name.to_lowercase();
        let mut name_fits: bool = true;
        for needle in &needles {
            if !name.contains(needle.as_str()) {
                name_fits = false;
                break;
            }
        }
        let mut program_fits: bool = true;
        for needle in &needles {
            if !program.contains(needle.as_str()) {
                program_fits = false;
                break;
            }
        }
        if name_fits || program_fits {
            matches.push((rule.clone(), name_fits));
        }
    }
    // `sort_by` orders the borrowed pairs in place with the key function below.
    matches.sort_by(compare_matched_other_rules);
    // `Vec::new()` starts the returned rules list empty.
    let mut found: Vec<OtherRule> = Vec::new();
    for (rule, _) in matches {
        found.push(rule);
    }
    return found;
}

/// What:
///     `blocking_rule_for` finds an enabled outgoing block rule that still refuses one program.
/// Why:
///     Windows lets a block win over an allow,
///     so after an allow the command names a rule that still refuses the program.
///     A rule for one port or address does not refuse the program,
///     so it is not named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockingRuleFor(rules: OtherRule[], program: ProgramMatch): OtherRule | null {
///   return rules.find((r) => r.enabled && r.action === 'block' && r.direction === 'outgoing'
///     && r.application_name.toLowerCase() === program.path.toLowerCase()) ?? null;
/// }
/// ```
pub fn blocking_rule_for(
    rules: &[OtherRule],
    program: &ProgramMatch,
) -> Option<OtherRule> {
    for rule in rules {
        if rule.action != Action::Block
            || !crate::other_rule_decisions::decides_whether_its_program_gets_out(rule)
        {
            continue;
        }
        if rule
            .application_name
            .eq_ignore_ascii_case(program.path.as_str())
        {
            // `Some(rule.clone())` returns the exact blocking rule that wins over the allow.
            return Some(rule.clone());
        }
    }
    return None;
}

/// What:
///     `blocking_incoming_rule_on_port` finds an enabled incoming block rule that turns visitors on a port away.
/// Why:
///     `wfwc open <port>` says which rule it deletes before opening the port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockingIncomingRuleOnPort(rules: OtherRule[], port: number): OtherRule | null
/// ```
pub fn blocking_incoming_rule_on_port(
    rules: &[OtherRule],
    port: u16,
) -> Option<OtherRule> {
    let port_text: String = port.to_string();
    for rule in rules {
        if !rule.enabled || rule.action != Action::Block || rule.direction != Direction::Incoming {
            continue;
        }
        if rule.local_ports.trim() == port_text {
            // `Some(rule.clone())` returns the blocking rule that turns visitors away.
            return Some(rule.clone());
        }
    }
    return None;
}

/// What:
///     `rule_names_program` says whether one rule names a program by the path as found or by its real path.
/// Why:
///     Windows firewall rules name a program's real path,
///     while `mise` and `scoop` run programs through link paths the person typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleNamesProgram(rule: OtherRule, found: WindowsPath, real: WindowsPath): boolean
/// ```
fn rule_names_program(
    rule: &OtherRule,
    found: &WindowsPath,
    real: &WindowsPath,
) -> bool {
    let name: &str = rule.application_name.as_str();
    return name.eq_ignore_ascii_case(found.as_str()) || name.eq_ignore_ascii_case(real.as_str());
}

/// What:
///     `whole_program_blocking_rules` lists every rule of Windows or another program
///     that keeps one program off the internet as a whole,
///     matching its found path or its real path.
/// Why:
///     Allowing a program deletes these rules with undo,
///     and a rule limited to a port,
///     address or service is left in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeProgramBlockingRules(rules: OtherRule[], program: ProgramMatch,
///   realPath: WindowsPath): OtherRule[]
/// ```
pub fn whole_program_blocking_rules(
    rules: &[OtherRule],
    program: &ProgramMatch,
    real_path: &WindowsPath,
) -> Vec<OtherRule> {
    // What: `Vec::new()` starts the empty owned list of matching whole-program block rules.
    // Why: The confirmation and the combined change send every one of them.
    let mut found: Vec<OtherRule> = Vec::new();
    for rule in rules {
        if rule.action != Action::Block
            || !crate::other_rule_decisions::decides_whether_its_program_gets_out(rule)
            || rule_is_wfwc_own(rule.grouping.as_str())
        {
            continue;
        }
        if rule_names_program(rule, &program.path, real_path) {
            found.push(rule.clone());
        }
    }
    return found;
}

/// What:
///     `remaining_blocking_rule_for` finds any enabled outgoing block rule that still matches one program,
///     including one limited to a port,
///     address,
///     service or adapter,
///     matching its found path or its real path.
/// Why:
///     A limited rule is not deleted by allowing the whole program,
///     and it is named after the change when it still stops something.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remainingBlockingRuleFor(rules: OtherRule[], program: ProgramMatch,
///   realPath: WindowsPath): OtherRule | null
/// ```
pub fn remaining_blocking_rule_for(
    rules: &[OtherRule],
    program: &ProgramMatch,
    real_path: &WindowsPath,
) -> Option<OtherRule> {
    for rule in rules {
        if !rule.enabled || rule.action != Action::Block || rule.direction != Direction::Outgoing {
            continue;
        }
        if rule_is_wfwc_own(rule.grouping.as_str()) {
            continue;
        }
        if rule_names_program(rule, &program.path, real_path) {
            // `Some(rule.clone())` returns the first remaining rule that can still stop the program.
            return Some(rule.clone());
        }
    }
    return None;
}

/// What:
///     `FolderBlockingSummary` holds what allowing a folder says about programs other rules keep blocked:
///     the count,
///     up to three rules with whether Windows made them,
///     whether every matching rule came with Windows,
///     and one example program path.
/// Why:
///     The folder screen needs counts and provenance to say one true sentence
///     and must not claim every blocking rule came with Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderBlockingSummary = { programs: number; rules: BlockingRule[];
///   allCameWithWindows: boolean; exampleProgram: WindowsPath | null };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FolderBlockingSummary {
    /// How many distinct programs in the folder a whole-program block rule keeps off the internet.
    pub programs: usize,
    /// Up to three distinct blocking rules that keep programs in the folder off the internet.
    pub rules: Vec<BlockingRule>,
    /// How many more distinct blocking rules match programs in the folder beyond the three named.
    pub more_rules: usize,
    /// Whether every matching blocking rule came with Windows.
    pub all_came_with_windows: bool,
    /// One blocked program path in stable order for a follow-up command.
    pub example_program: Option<WindowsPath>,
}

/// What:
///     `lowercase_path_key` gives the lower-case text of one path for stable sorting.
/// Why:
///     Folder summaries choose their example program in one path order
///     without a closure the lint flags as unnecessary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lowercasePathKey(path: WindowsPath): string { return path.toString().toLowerCase(); }
/// ```
fn lowercase_path_key(path: &WindowsPath) -> String {
    return path.as_str().to_lowercase();
}

/// What:
///     `folder_blocking_summary` counts distinct programs present in a folder that whole-program block rules keep off,
///     names up to three distinct rules,
///     and picks one blocked program path for a follow-up command.
/// Why:
///     Allowing a folder deletes none of those rules,
///     a rule may outlive its program,
///     and rules name real paths behind folder links,
///     so only programs found in the folder now are counted by found or real path,
///     which says how many stay blocked and how to go on for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderBlockingSummary(rules: OtherRule[], programsNow: FolderProgram[]): FolderBlockingSummary
/// ```
pub fn folder_blocking_summary(
    rules: &[OtherRule],
    programs_now: &[crate::environment::FolderProgram],
) -> FolderBlockingSummary {
    // What: `Vec::new()` starts the empty owned lists of distinct program paths and blocking rules.
    // Why: One rule may block many programs, and one program may have several blocking rules.
    let mut programs: Vec<WindowsPath> = Vec::new();
    let mut blocking_rules: Vec<BlockingRule> = Vec::new();
    // What: `all_came_with_windows` starts true and turns false on any rule another program made.
    // Why: The screen says a rule of Windows only when Windows shipped every matching rule.
    let mut all_came_with_windows: bool = true;
    for rule in rules {
        if rule.action != Action::Block
            || !crate::other_rule_decisions::decides_whether_its_program_gets_out(rule)
            || rule_is_wfwc_own(rule.grouping.as_str())
        {
            continue;
        }
        if rule.application_name.trim().is_empty() {
            continue;
        }
        let program: WindowsPath = WindowsPath::new(rule.application_name.as_str());
        // What: `present` is the folder program this rule names when the program is still there.
        // Why: A rule outlives a deleted program and must not count or name that gone program,
        // and a rule may name the real path of a program found through a folder link.
        let present: Option<&crate::environment::FolderProgram> = programs_now
            .iter()
            .find(|found| return found.path == program || found.real_path == program);
        let Some(found) = present else {
            continue;
        };
        if !programs.contains(&found.path) {
            programs.push(found.path.clone());
        }
        let came_with_windows: bool = is_windows_builtin_other(rule);
        if !came_with_windows {
            all_came_with_windows = false;
        }
        // What: `already_named` records whether an earlier matching rule already has this name.
        // Why: The screen names distinct rules once and counts how many more exist.
        let mut already_named: bool = false;
        for named in &blocking_rules {
            if named.name.eq_ignore_ascii_case(rule.name.as_str()) {
                already_named = true;
                break;
            }
        }
        if !already_named {
            blocking_rules.push(BlockingRule {
                name: rule.name.clone(),
                came_with_windows,
            });
        }
    }
    // What: `more_rules` counts distinct rules beyond the three the screen names.
    // Why: The screen says how many more there are instead of ending silently at three.
    let more_rules: usize = blocking_rules.len().saturating_sub(3);
    blocking_rules.truncate(3);
    // `.sort_by_key` puts the example program in one stable path order.
    programs.sort_by_key(lowercase_path_key);
    let example: Option<WindowsPath> = programs.first().cloned();
    return FolderBlockingSummary {
        programs: programs.len(),
        rules: blocking_rules,
        more_rules,
        all_came_with_windows,
        example_program: example,
    };
}
