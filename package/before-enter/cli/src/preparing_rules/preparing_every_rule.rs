//! What:
//! Turns everything the rule files say into rules that are ready to run.
//! Why:
//! The steps depend on each other,
//! so their order is written down in this one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function compile(parsed: ParsedFiles): CompiledProgram;
//! ```

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// Every step adds to one list,
/// which starts with the mistakes found while reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::Mistake;

/// What:
/// Everything the rule files say,
/// before names are looked up.
/// Why:
/// This is where this step starts:
/// everything the files say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ParsedFiles } from '../reading_rule_files/reading_the_rule_folder.ts';
/// ```
use crate::reading_rule_files::reading_the_rule_folder::ParsedFiles;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// This is the result,
/// and all that applying rules needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// One rule that is ready to run.
/// Why:
/// Every rule ends up in one list of these,
/// also when it is off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRule } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRule;

/// What:
/// A function that removes repeated mistakes from a list.
/// Why:
/// Mistakes from reading were added without looking for repeats,
/// so the list is cleaned at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dedupeMistakes } from './listing_mistakes_once.ts';
/// ```
use crate::preparing_rules::listing_mistakes_once::dedupe_mistakes;

/// What:
/// A function that adds a mistake to a list unless it is there already.
/// Why:
/// What is wrong in one rule joins the mistakes of all files,
/// each listed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushUnique } from './listing_mistakes_once.ts';
/// ```
use crate::preparing_rules::listing_mistakes_once::push_unique;

/// What:
/// Every named string,
/// with a table to find one by its name.
/// Why:
/// The strings are lent to every rule instead of copied for each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NamedStrings } from './joining_named_strings.ts';
/// ```
use crate::preparing_rules::joining_named_strings::NamedStrings;

/// What:
/// A function that gives the finished text of a string,
/// however it is written.
/// Why:
/// A string that no rule uses is joined here once,
/// so a mistake in it is not missed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { joinString } from './joining_named_strings.ts';
/// ```
use crate::preparing_rules::joining_named_strings::join_string;

/// What:
/// A function that gives each string name to one string.
/// Why:
/// Strings that share a name would make every use of it unclear,
/// so this is settled first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { registerStrings } from './joining_named_strings.ts';
/// ```
use crate::preparing_rules::joining_named_strings::register_strings;

/// What:
/// A function that turns off rules that name a rule that is off.
/// Why:
/// Runs after the circles are found,
/// so a rule that asks about one of those goes off too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { disableDependents } from './finding_names_that_lead_back_to_themselves.ts';
/// ```
use crate::preparing_rules::finding_names_that_lead_back_to_themselves::disable_dependents;

/// What:
/// A function that finds rules whose names lead back to themselves.
/// Why:
/// Runs after all rules are ready,
/// because only then is it known which rule asks about which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { markRuleCycles } from './finding_names_that_lead_back_to_themselves.ts';
/// ```
use crate::preparing_rules::finding_names_that_lead_back_to_themselves::mark_rule_cycles;

/// What:
/// A function that finds strings whose names lead back to themselves.
/// Why:
/// Runs before any string is joined,
/// because following a circle would never end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { markStringCycles } from './finding_names_that_lead_back_to_themselves.ts';
/// ```
use crate::preparing_rules::finding_names_that_lead_back_to_themselves::mark_string_cycles;

/// What:
/// What comes to light while one rule is made ready.
/// Why:
/// Each rule gets an empty one,
/// so its mistakes and questions stay apart from those of others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Findings } from './preparing_a_condition.ts';
/// ```
use crate::preparing_rules::preparing_a_condition::Findings;

/// What:
/// The strings and rules that a name can stand for.
/// Why:
/// The strings and the rule names are settled by then and are lent to every rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KnownNames } from './preparing_a_condition.ts';
/// ```
use crate::preparing_rules::preparing_a_condition::KnownNames;

/// What:
/// A function that says whether a rule is the one its name stands for.
/// Why:
/// A rule that lost its name to another is not made ready.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keepsItsName } from './giving_each_name_to_one_rule.ts';
/// ```
use crate::preparing_rules::giving_each_name_to_one_rule::keeps_its_name;

/// What:
/// A function that gives each rule name to the first rule that has it.
/// Why:
/// Runs before any rule is made ready,
/// so a rule can ask about one that comes later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { registerRules } from './giving_each_name_to_one_rule.ts';
/// ```
use crate::preparing_rules::giving_each_name_to_one_rule::register_rules;

/// What:
/// A function that makes a rule that does nothing and keeps its place.
/// Why:
/// Holds the position of a rule that cannot be used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleThatIsOff } from './giving_each_name_to_one_rule.ts';
/// ```
use crate::preparing_rules::giving_each_name_to_one_rule::rule_that_is_off;

/// What:
/// A function that makes one rule ready to run.
/// Why:
/// Does the work for every rule that kept its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compileRule } from './preparing_one_rule.ts';
/// ```
use crate::preparing_rules::preparing_one_rule::compile_rule;

/// What:
/// A function that makes a group ready to run.
/// Why:
/// Runs last,
/// because it leaves out every rule that the other steps turned off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compileGroup } from './preparing_groups_of_rules.ts';
/// ```
use crate::preparing_rules::preparing_groups_of_rules::compile_group;

/// What:
/// Takes everything the rule files say through all steps.
/// Why:
/// This is the one place that knows the order of the steps,
/// and a mistake in one of them never stops the next.
pub fn compile(parsed: ParsedFiles) -> CompiledProgram {
    let mut mistakes: Vec<Mistake> = parsed.mistakes;
    let mut strings: NamedStrings = register_strings(parsed.strings, &mut mistakes);
    mark_string_cycles(&mut strings.list, &strings.positions, &mut mistakes);
    for definition in &strings.list {
        // Only the mistakes matter here;
        // the text is joined again for each rule that uses it.
        if let Some(text) = &definition.text {
            join_string(text, &definition.part, &strings, &mut mistakes);
        }
    }
    let positions = register_rules(&parsed.rules, &mut mistakes);
    let mut rules: Vec<CompiledRule> = Vec::with_capacity(parsed.rules.len());
    let mut asked_rules: Vec<Vec<usize>> = Vec::with_capacity(parsed.rules.len());
    for (position, rule) in parsed.rules.iter().enumerate() {
        // What:
        // `Findings::default()` is one in which every list is empty.
        // Why:
        // Nothing was found out about this rule yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const findings: Findings = { mistakes: [], patterns: [], askedRules: [] };
        // ```
        let mut findings: Findings = Findings::default();
        let names: KnownNames<'_> = KnownNames {
            part: &rule.part,
            strings: &strings,
            rules: &positions,
        };
        // What:
        // `match` can ask for more with `if`:
        // the first case counts only for a rule that also kept its name.
        // Why:
        // A rule that is wrong or came too late for its name is off.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const usable = rule.written && keepsItsName(rule, position, positions);
        // rules.push(usable ? compileRule(rule, rule.written, names, findings) : ruleThatIsOff(rule));
        // ```
        rules.push(match &rule.written {
            Some(written) if keeps_its_name(rule, position, &positions) => {
                compile_rule(rule, written, &names, &mut findings)
            }
            _ => rule_that_is_off(rule),
        });
        for mistake in findings.mistakes {
            push_unique(&mut mistakes, mistake);
        }
        asked_rules.push(findings.asked_rules);
    }
    mark_rule_cycles(&mut rules, &asked_rules, &mut mistakes);
    disable_dependents(&mut rules, &asked_rules);
    return CompiledProgram {
        metas: parsed.metas,
        mistakes: dedupe_mistakes(mistakes),
        root: compile_group(&parsed.root, &rules),
        rules,
    };
}
