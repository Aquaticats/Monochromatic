//! What:
//! Makes a condition ready to test:
//! names become positions,
//! and patterns are compiled.
//! Why:
//! A condition is tested on every command that is typed,
//! and by then nothing in it may be open or wrong.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function compileCondition(ast: WrittenCondition, names: KnownNames, findings: Findings): Condition | undefined;
//! ```

/// Import the lookup table.
/// What:
/// `HashMap` is the standard table of Rust that finds a value by its key.
/// Unlike a TS `Map` it forgets in which order things were added;
/// its sibling `BTreeMap` keeps the keys sorted.
/// Why:
/// A condition names a rule,
/// and the finished condition holds its position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const positions = new Map<string, number>();
/// ```
use std::collections::HashMap;

/// Conditions and rewrites accept the same capture names,
/// even when the rule does not refer to a capture.
use monochromatic_rewrite_template::validate_capture_names;

/// Import the pattern matching.
/// What:
/// `regex` is the usual pattern library for Rust,
/// kept by the Rust project itself.
/// It leaves out look-around and backreferences on purpose,
/// and in exchange no pattern can make it run away:
/// the time grows evenly with the length of the text.
/// `Regex` is one compiled pattern.
/// Why:
/// Each pattern is compiled here,
/// which is also how a wrong one is noticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const pattern = new RegExp('^npm', 'u');
/// ```
use regex::Regex;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// The mistakes of one rule are collected before they join those of all files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::Mistake;

/// What:
/// A rule or string and the file it is in.
/// Why:
/// Everything wrong in a condition is reported for the rule it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Part } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::Part;

/// What:
/// A function that makes a mistake out of a place and a text.
/// Why:
/// A wrong pattern and an unknown rule are reported where they were written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistakeIn } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::mistake_in;

/// What:
/// A condition as it was written.
/// Why:
/// This is what the person wrote,
/// and where this file starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WrittenCondition } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::WrittenCondition;

/// What:
/// A string as a rule may write it:
/// plain,
/// by name,
/// or joined from pieces.
/// Why:
/// A pattern can be written in every way a string can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WrittenText } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::WrittenText;

/// What:
/// A condition that is ready to test.
/// Why:
/// This is what can be tested,
/// and what this file gives back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Condition } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::Condition;

/// What:
/// A function that adds a mistake to a list unless it is there already.
/// Why:
/// Mistakes are only added through it,
/// so the list holds each of them once.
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
/// A pattern may use named strings,
/// which are looked up in here.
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
/// A pattern has to be one whole text before it can be compiled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { joinString } from './joining_named_strings.ts';
/// ```
use crate::preparing_rules::joining_named_strings::join_string;

/// What:
/// Everything a name in a rule can stand for.
/// Why:
/// Every step of making a rule ready may come across a name,
/// so the tables are lent to all of them together.
/// `'a` tells the compiler that they are only lent.
pub(crate) struct KnownNames<'a> {
    /// The rule that is being made ready.
    pub(crate) part: &'a Part,
    /// The named strings of all files.
    pub(crate) strings: &'a NamedStrings,
    /// The position of every rule,
    /// by its name.
    pub(crate) rules: &'a HashMap<String, usize>,
}

/// What:
/// What comes to light while one rule is made ready.
/// Why:
/// It is collected at any depth of a condition and needed only once the rule is done.
#[derive(Default)]
pub(crate) struct Findings {
    /// What is wrong in the rule.
    pub(crate) mistakes: Vec<Mistake>,
    /// Its patterns with all named strings joined in,
    /// for `explain`.
    pub(crate) patterns: Vec<String>,
    /// The positions of the rules it asks about.
    pub(crate) asked_rules: Vec<usize>,
}

/// What:
/// Makes a condition ready to test,
/// with everything inside it.
/// Why:
/// `None` means that something in it is wrong;
/// what it is stands in `findings`.
pub(crate) fn compile_condition(
    written: &WrittenCondition,
    names: &KnownNames<'_>,
    findings: &mut Findings,
) -> Option<Condition> {
    // What:
    // `match` picks the case for the kind of condition and takes out its fields.
    // Why:
    // Each kind is written in its own way and tested in its own way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof written === 'string') { /* ... */ } else if ('rule' in written) { /* ... */ }
    // ```
    match written {
        WrittenCondition::Pattern(text) => {
            // What:
            // The `?` ends this function with `None` when there is no pattern.
            // Why:
            // What is wrong with it was written down where it was noticed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const regex = compilePattern(text, names, findings);
            // if (regex === undefined) return undefined;
            // ```
            let regex: Regex = compile_pattern(text, names, findings)?;
            return Some(Condition::Pattern(regex));
        }
        WrittenCondition::Rule(name) => {
            let Some(target) = names.rules.get(name) else {
                push_unique(
                    &mut findings.mistakes,
                    mistake_in(names.part, format!("rule \"{name}\" is not defined")),
                );
                return None;
            };
            findings.asked_rules.push(*target);
            return Some(Condition::Rule(*target));
        }
        WrittenCondition::Env {
            name,
            matches,
        } => {
            // Without a pattern it is enough that the variable is there.
            let pattern: Option<Regex> = match matches {
                Some(text) => Some(compile_pattern(text, names, findings)?),
                None => None,
            };
            return Some(Condition::Env {
                name: name.clone(),
                pattern,
            });
        }
        WrittenCondition::All(items) => {
            return compile_each(items, names, findings).map(Condition::All);
        }
        WrittenCondition::Any(items) => {
            return compile_each(items, names, findings).map(Condition::Any);
        }
        WrittenCondition::Not(inner) => {
            // What:
            // `Box::new` puts the condition elsewhere in memory and keeps its address.
            // Why:
            // A condition that held another one directly would have no fixed size.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { not: compileCondition(inner, names, findings) };
            // ```
            let compiled: Condition = compile_condition(inner, names, findings)?;
            return Some(Condition::Not(Box::new(compiled)));
        }
    }
}

/// What:
/// Makes every condition of a list ready,
/// or gives `None` when one of them is wrong.
/// Why:
/// `all` and `any` hold the same kind of list.
fn compile_each(
    items: &[WrittenCondition],
    names: &KnownNames<'_>,
    findings: &mut Findings,
) -> Option<Vec<Condition>> {
    // What:
    // This makes a list of results first,
    // and the second `collect` turns it into a result with a list.
    // Why:
    // Going straight to the second would stop at the first wrong condition,
    // and the person should hear about all of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compiled = items.map((item) => compileCondition(item, names, findings));
    // return compiled.includes(undefined) ? undefined : compiled;
    // ```
    let compiled: Vec<Option<Condition>> = items
        .iter()
        .map(|item| return compile_condition(item, names, findings))
        .collect();
    return compiled.into_iter().collect();
}

/// What:
/// Joins the text of a pattern and compiles it.
/// Why:
/// A wrong pattern is reported with its joined text,
/// because the mistake may only show once the pieces are together.
pub(crate) fn compile_pattern(
    written: &WrittenText,
    names: &KnownNames<'_>,
    findings: &mut Findings,
) -> Option<Regex> {
    let text: String = join_string(written, names.part, names.strings, &mut findings.mistakes)?;
    // What:
    // `Regex::new` gives a success or a failure,
    // and `match` deals with both.
    // Why:
    // The library words the failure with a mark under the wrong character,
    // so its text is passed on as it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return new RegExp(text, 'u'); } catch (error) { /* ... */ return undefined; }
    // ```
    match Regex::new(&text) {
        Ok(regex) => {
            if let Err(message) = validate_capture_names(&regex) {
                push_unique(
                    &mut findings.mistakes,
                    mistake_in(names.part, format!("pattern \"{text}\": {message}")),
                );
                return None;
            }
            findings.patterns.push(text);
            return Some(regex);
        }
        Err(error) => {
            push_unique(
                &mut findings.mistakes,
                mistake_in(
                    names.part,
                    format!("pattern \"{text}\" does not compile: {error}"),
                ),
            );
            return None;
        }
    }
}
