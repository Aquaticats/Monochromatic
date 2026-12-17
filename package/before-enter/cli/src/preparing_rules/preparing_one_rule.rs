//! What:
//! Makes one rule ready to run.
//! Why:
//! Whatever is wrong in a rule turns off that rule,
//! and all of it is reported at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function compileRule(ast: RuleInFile, names: KnownNames, findings: Findings): CompiledRule;
//! ```

/// What:
/// A function that makes a mistake out of a place and a text.
/// Why:
/// A rewrite that names a group its pattern does not have is reported here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistakeIn } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::mistake_in;

/// What:
/// A `rewrite` as it was written.
/// Why:
/// The rewrite as written may still use named strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WrittenRewrite } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::WrittenRewrite;

/// What:
/// A text as a rule may write it.
/// Why:
/// The values of variables are such texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WrittenText } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::WrittenText;

/// What:
/// A rule as it was written.
/// Why:
/// This is the rule as the person wrote it,
/// and where this file starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleInFile } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::RuleInFile;

/// What:
/// A rule as it was written.
/// Why:
/// Every part of it is made ready here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WrittenRule } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::WrittenRule;

/// What:
/// A function that checks the groups a rewrite names.
/// Why:
/// A wrong group would fail on every match,
/// so the rule is refused before any line is typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateTemplate } from './filling_matched_text_into_a_rewrite.ts';
/// ```
use crate::preparing_rules::filling_matched_text_into_a_rewrite::validate_template;

/// What:
/// One variable to set or take away,
/// with its final value.
/// Why:
/// Holds a variable change once its value is one finished text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledEnvOp } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledEnvOp;

/// What:
/// A rewrite with its pattern compiled.
/// Why:
/// Holds the rewrite once its pattern is compiled and its text is checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRewrite } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRewrite;

/// What:
/// One rule that is ready to run.
/// Why:
/// This is the result,
/// given even when the rule has to be off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRule } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRule;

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
/// A function that gives the finished text of a string,
/// however it is written.
/// Why:
/// Every text of the rule goes through it,
/// so named strings work in all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { joinString } from './joining_named_strings.ts';
/// ```
use crate::preparing_rules::joining_named_strings::join_string;

/// What:
/// What comes to light while one rule is made ready.
/// Why:
/// What is wrong in the rule is collected here from all of its parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Findings } from './preparing_a_condition.ts';
/// ```
use crate::preparing_rules::preparing_a_condition::Findings;

/// What:
/// The strings and rules that a name can stand for.
/// Why:
/// Every part of the rule may use a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KnownNames } from './preparing_a_condition.ts';
/// ```
use crate::preparing_rules::preparing_a_condition::KnownNames;

/// What:
/// A function that makes a condition ready to test.
/// Why:
/// Makes `when` ready,
/// which can nest and so has a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compileCondition } from './preparing_a_condition.ts';
/// ```
use crate::preparing_rules::preparing_a_condition::compile_condition;

/// What:
/// A function that compiles one pattern or reports why it cannot.
/// Why:
/// A wrong pattern in `rewrite` is reported the same way as one in a condition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compilePattern } from './preparing_a_condition.ts';
/// ```
use crate::preparing_rules::preparing_a_condition::compile_pattern;

/// What:
/// A function that makes a rule that does nothing and keeps its place.
/// Why:
/// It already has the name and the place of the rule,
/// so only the parts have to be filled in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleThatIsOff } from './giving_each_name_to_one_rule.ts';
/// ```
use crate::preparing_rules::giving_each_name_to_one_rule::rule_that_is_off;

/// What:
/// Makes every part of a rule ready,
/// and turns the rule on when nothing in it is wrong.
/// Why:
/// The parts are made ready one after another even when one of them fails,
/// so the person hears about all mistakes at once.
pub(crate) fn compile_rule(
    rule: &RuleInFile,
    written: &WrittenRule,
    names: &KnownNames<'_>,
    findings: &mut Findings,
) -> CompiledRule {
    // What:
    // `as_ref()` lends what is inside,
    // and `map` works on it when there is something.
    // The result is `None` when there was no `when`,
    // and `Some(None)` when it was there and is wrong.
    // Why:
    // A part that was left out is fine,
    // and one that is wrong turns the rule off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const when = written.when && { value: compileCondition(written.when, names, findings) };
    // ```
    let when = written
        .when
        .as_ref()
        .map(|condition| return compile_condition(condition, names, findings));
    let warn = written
        .warn
        .as_ref()
        .map(|text| {
            return join_string(text, names.part, names.strings, &mut findings.mistakes);
        });
    let rewrite = written
        .rewrite
        .as_ref()
        .map(|rewrite| return compile_rewrite(rewrite, names, findings));
    let env: Option<Vec<CompiledEnvOp>> = compile_env(&written.env.pairs, names, findings);
    // What:
    // `matches!` is true when the value has the shape on the right.
    // Why:
    // The rule may run only when every part that was written is usable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isWrong = (part) => part !== undefined && part.value === undefined;
    // ```
    let something_is_wrong: bool = matches!(when, Some(None))
        || matches!(warn, Some(None))
        || matches!(rewrite, Some(None))
        || env.is_none();
    // What:
    // `flatten` makes one `None` out of both kinds,
    // `unwrap_or_default` gives an empty list for `None`,
    // and `..` takes all other fields from the rule behind it.
    // Why:
    // From here on it no longer matters why a part is missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...ruleThatIsOff(rule), when: when?.value, env: env ?? [], enabled: !somethingIsWrong };
    // ```
    return CompiledRule {
        when: when.flatten(),
        on: written.on,
        warn: warn.flatten(),
        rewrite: rewrite.flatten(),
        env: env.unwrap_or_default(),
        hold: written.hold,
        notify: written.notify,
        enabled: !something_is_wrong,
        report_patterns: std::mem::take(&mut findings.patterns),
        ..rule_that_is_off(rule)
    };
}

/// What:
/// Compiles the pattern of a rewrite and checks the text to put in.
/// Why:
/// The text can only be checked against a pattern that compiles.
fn compile_rewrite(
    written: &WrittenRewrite,
    names: &KnownNames<'_>,
    findings: &mut Findings,
) -> Option<CompiledRewrite> {
    // Both parts are read before the first `?`,
    // so a mistake in one does not hide a mistake in the other.
    let pattern = compile_pattern(&written.replace, names, findings);
    let template: Option<String> = join_string(
        &written.with,
        names.part,
        names.strings,
        &mut findings.mistakes,
    );
    let replace = pattern?;
    let with_template: String = template?;
    // What:
    // `if let Err(message)` runs the block only for a failure and names its text.
    // Why:
    // A success has nothing to say here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { validateTemplate(withTemplate, replace); } catch (error) { /* ... */ return undefined; }
    // ```
    if let Err(message) = validate_template(&with_template, &replace) {
        push_unique(
            &mut findings.mistakes,
            mistake_in(names.part, format!("rewrite.with: {message}")),
        );
        return None;
    }
    return Some(CompiledRewrite {
        // A compiled pattern still knows the text it was made from.
        replace_text: replace.as_str().to_string(),
        replace,
        with_template,
    });
}

/// What:
/// Joins the value of every variable that a rule sets.
/// Why:
/// `None` means that one of them cannot be had,
/// and then none is changed:
/// a command with half of its variables could do anything.
fn compile_env(
    variables: &[(String, Option<WrittenText>)],
    names: &KnownNames<'_>,
    findings: &mut Findings,
) -> Option<Vec<CompiledEnvOp>> {
    let mut compiled: Vec<Option<CompiledEnvOp>> = Vec::with_capacity(variables.len());
    for (name, written) in variables {
        // What:
        // `match` tells a text from `None`,
        // which is what `null` in the file became.
        // Why:
        // `null` takes the variable away.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // compiled.push(written === null ? { remove: name } : { set: name, value: joinString(written) });
        // ```
        compiled.push(match written {
            Some(text) => join_string(text, names.part, names.strings, &mut findings.mistakes).map(
                |value| {
                    return CompiledEnvOp::Set {
                        name: name.clone(),
                        value,
                    };
                },
            ),
            None => Some(CompiledEnvOp::Remove {
                name: name.clone(),
            }),
        });
    }
    // What:
    // `collect` can turn a list of results into a result with a list,
    // which is `None` as soon as one entry is.
    // Why:
    // It comes after the loop,
    // so every value was looked at by then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return compiled.includes(undefined) ? undefined : compiled;
    // ```
    return compiled.into_iter().collect();
}
