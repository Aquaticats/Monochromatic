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

/// Import the lookup table.
/// What:
/// `HashMap` is the standard table of Rust that finds a value by its key.
/// Unlike a TS `Map` it forgets in which order things were added;
/// its sibling `BTreeMap` keeps the keys sorted.
/// Why:
/// Strings and rules are both found by name,
/// with one table for each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const positions = new Map<string, number>();
/// ```
use std::collections::HashMap;

/// What:
/// A file,
/// a line and a column.
/// Why:
/// Which rule names which other,
/// and where,
/// is collected while rules are made ready.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Place } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Place;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// Every step adds to one list,
/// which starts with the mistakes found while reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// One named string as it was written.
/// Why:
/// The list of strings changes here,
/// when a circle turns some of them off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StringDefAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::StringDefAst;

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
/// A group that is ready to run.
/// Why:
/// Holds the outer sequence until the result is put together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledGroup } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledGroup;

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
/// The finished text of every named string.
/// Why:
/// The finished strings are lent to each rule instead of copied for each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StringTables } from './joining_named_strings.ts';
/// ```
use crate::preparing_rules::joining_named_strings::StringTables;

/// What:
/// How far the joining of one named string has come.
/// Why:
/// A string can use one that comes later,
/// so each keeps track of whether it is done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ResolveStatus } from './joining_named_strings.ts';
/// ```
use crate::preparing_rules::joining_named_strings::ResolveStatus;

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
/// A function that joins one named string.
/// Why:
/// Every string is joined once here,
/// and rules then only look it up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveDef } from './joining_named_strings.ts';
/// ```
use crate::preparing_rules::joining_named_strings::resolve_def;

/// What:
/// A function that finds strings whose names lead back to themselves.
/// Why:
/// Runs before strings are joined,
/// because a string in a circle has no text to join.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { markStringCycles } from './finding_names_that_lead_back_to_themselves.ts';
/// ```
use crate::preparing_rules::finding_names_that_lead_back_to_themselves::mark_string_cycles;

/// What:
/// A function that finds rules whose names lead back to themselves.
/// Why:
/// Runs after all rules are ready,
/// because only then is it known which rule names which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { markRuleCycles } from './finding_names_that_lead_back_to_themselves.ts';
/// ```
use crate::preparing_rules::finding_names_that_lead_back_to_themselves::mark_rule_cycles;

/// What:
/// A function that turns off rules that name a rule that is off.
/// Why:
/// Runs after the circles are found,
/// so a rule that names one of those goes off too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { disableDependents } from './finding_names_that_lead_back_to_themselves.ts';
/// ```
use crate::preparing_rules::finding_names_that_lead_back_to_themselves::disable_dependents;

/// What:
/// A function that makes one rule ready to run.
/// Why:
/// Every rule that kept its name is made ready with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compileRule } from './preparing_one_rule.ts';
/// ```
use crate::preparing_rules::preparing_one_rule::compile_rule;

/// What:
/// A function that gives each rule name to one rule.
/// Why:
/// Runs before any rule is made ready,
/// so a rule can name one that comes later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { registerRules } from './giving_each_name_to_one_rule.ts';
/// ```
use crate::preparing_rules::giving_each_name_to_one_rule::register_rules;

/// What:
/// A function that makes an empty rule that is off.
/// Why:
/// Fills the position of a rule that could not be read or lost its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { disabledRule } from './giving_each_name_to_one_rule.ts';
/// ```
use crate::preparing_rules::giving_each_name_to_one_rule::disabled_rule;

/// What:
/// A function that makes a group ready to run.
/// Why:
/// Runs last,
/// because it leaves out every rule the other steps turned off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compileGroup } from './preparing_groups_of_rules.ts';
/// ```
use crate::preparing_rules::preparing_groups_of_rules::compile_group;

/// What:
/// Compiles parsed files into the runtime program.
/// Why:
/// This is the one place where pattern errors,
/// duplicate names and circles are decided.
pub fn compile(parsed: ParsedFiles) -> CompiledProgram {
    let mut mistakes: Vec<Mistake> = parsed.mistakes.clone();
    let (mut defs, def_map): (Vec<StringDefAst>, HashMap<String, usize>) =
        register_strings(parsed.strings, &mut mistakes);
    mark_string_cycles(&mut defs, &def_map, &mut mistakes);
    let mut results: Vec<Option<String>> = vec![None; defs.len()];
    let mut status: Vec<ResolveStatus> = vec![ResolveStatus::Unknown; defs.len()];
    for index in 0..defs.len() {
        if !defs[index].disabled && status[index] == ResolveStatus::Unknown {
            let _ = resolve_def(
                index,
                &defs,
                &def_map,
                &mut results,
                &mut status,
                &mut mistakes,
            );
        }
    }
    let tables: StringTables<'_> = StringTables {
        def_map: &def_map,
        results: &results,
    };
    let mut rule_map: HashMap<String, usize> = HashMap::new();
    let mut initially_disabled: Vec<bool> = vec![false; parsed.rules.len()];
    register_rules(
        &parsed.rules,
        &mut rule_map,
        &mut initially_disabled,
        &mut mistakes,
    );
    let mut compiled_rules: Vec<CompiledRule> = Vec::with_capacity(parsed.rules.len());
    let mut rule_refs: Vec<Vec<(usize, Place)>> = vec![Vec::new(); parsed.rules.len()];
    for (position, ast) in parsed.rules.iter().enumerate() {
        let name: String = ast
            .name
            .as_ref()
            .map(|(text, _)| return text.clone())
            .unwrap_or_else(|| return String::from("<unnamed>"));
        if initially_disabled[position] {
            compiled_rules.push(disabled_rule(position, name));
            continue;
        }
        let compiled = compile_rule(
            position,
            ast,
            &tables,
            &rule_map,
            &mut mistakes,
            &mut rule_refs[position],
        );
        compiled_rules.push(compiled);
    }
    mark_rule_cycles(&mut compiled_rules, &rule_refs, &mut mistakes);
    disable_dependents(&mut compiled_rules, &rule_refs);
    let root: CompiledGroup = compile_group(&parsed.root, &compiled_rules);
    return CompiledProgram {
        metas: parsed.metas,
        mistakes: dedupe_mistakes(mistakes),
        rules: compiled_rules,
        root,
    };
}
