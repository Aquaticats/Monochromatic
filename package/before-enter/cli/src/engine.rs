//! What:
//! Applies compiled rules to one typed line,
//! in sequence or in parallel,
//! and reports what happened.
//! Why:
//! A rule takes one turn per submitted line and sees the text the previous rule left in a sequence;
//! a parallel group gives every member the same base line and merges their changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function evaluate(program: CompiledProgram, line: string, shell: Shell, floor?: number): EvalResult;
//! ```

/// Imports a dependency this module uses.
use crate::environment::CommandEnvironment;
/// Imports a dependency this module uses.
use crate::rule_ast::On;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledGroup;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledMember;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledProgram;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledRule;
/// Imports a dependency this module uses.
use crate::shell::Shell;
/// Imports a dependency this module uses.
use crate::shell_grammar::CommandOccurrence;

/// What:
/// One message to print or send as a system notification.
/// Why:
/// A rule with `notify` asks for the same warning to appear even when a full-screen program hides the print.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Warning {
    /// What the `text` field holds.
    pub text: Option<String>,
    /// What the `notify` field holds.
    pub notify: Option<(String, String)>,
}

/// What:
/// What one matched rule did,
/// for `explain`.
/// Why:
/// Explain prints which rules matched,
/// their joined patterns and each action.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleReport {
    /// What the `name` field holds.
    pub name: String,
    /// What the `on` field holds.
    pub on: On,
    /// What the `patterns` field holds.
    pub patterns: Vec<String>,
    /// What the `actions` field holds.
    pub actions: Vec<String>,
    /// What the `line_after` field holds.
    pub line_after: String,
    /// What the `held` field holds.
    pub held: bool,
}

/// What:
/// The result of applying all rules to one line.
/// Why:
/// The hook uses the line and the hold flag;
/// warnings and reports feed stderr and `explain`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvalResult {
    /// What the `line` field holds.
    pub line: String,
    /// What the `hold` field holds.
    pub hold: bool,
    /// What the `warnings` field holds.
    pub warnings: Vec<Warning>,
    /// What the `reports` field holds.
    pub reports: Vec<RuleReport>,
}

/// What:
/// The shell and editable range for one evaluation.
/// Why:
/// An unfinished bash or zsh line can only change its new line.
#[derive(Clone, Copy)]
pub(crate) struct EvalContext {
    /// What the `shell` field holds.
    pub(crate) shell: Shell,
    /// What the `edit_floor` field holds.
    pub(crate) edit_floor: Option<usize>,
}

/// What:
/// One text range replacement.
/// Why:
/// Rewrites and environment prefixes are collected before the line is rebuilt once.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TextEdit {
    /// What the `start` field holds.
    pub(crate) start: usize,
    /// What the `end` field holds.
    pub(crate) end: usize,
    /// What the `replacement` field holds.
    pub(crate) replacement: String,
}

/// What:
/// One text unit a rule looks at:
/// a command or the whole line.
/// Why:
/// Every unit has its own text and environment view.
pub(crate) struct Unit {
    /// What the `start` field holds.
    pub(crate) start: usize,
    /// What the `text` field holds.
    pub(crate) text: String,
    /// What the `env` field holds.
    pub(crate) env: CommandEnvironment,
    /// What the `occurrence` field holds.
    pub(crate) occurrence: Option<CommandOccurrence>,
}

/// What:
/// The working result of a group or a rule.
/// Why:
/// Parallel merging uses the final line and the names of rules that changed text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Outcome {
    /// What the `line` field holds.
    pub(crate) line: String,
    /// What the `hold` field holds.
    pub(crate) hold: bool,
    /// What the `warnings` field holds.
    pub(crate) warnings: Vec<Warning>,
    /// What the `reports` field holds.
    pub(crate) reports: Vec<RuleReport>,
    /// What the `changed_names` field holds.
    pub(crate) changed_names: Vec<String>,
}

/// Methods for this type.
impl Outcome {
    /// What `empty` does.
    pub(crate) fn empty(line: &str) -> Outcome {
        return Outcome {
            line: line.to_string(),
            hold: false,
            warnings: Vec::new(),
            reports: Vec::new(),
            changed_names: Vec::new(),
        };
    }
}

/// What:
/// One member's changed range in a parallel group,
/// in base-line bytes.
/// Why:
/// Overlapping ranges from different members are the clash the design holds the line for.
#[derive(Clone, Debug)]
pub(crate) struct MemberChange {
    /// What the `member_index` field holds.
    pub(crate) member_index: usize,
    /// What the `start` field holds.
    pub(crate) start: usize,
    /// What the `end` field holds.
    pub(crate) end: usize,
    /// What the `replacement` field holds.
    pub(crate) replacement: String,
    /// What the `authors` field holds.
    pub(crate) authors: Vec<String>,
}

/// What:
/// Evaluates the whole program against one line.
/// Why:
/// The one entry point used by `check` and `explain`.
pub fn evaluate(
    program: &CompiledProgram,
    line: &str,
    shell: Shell,
    edit_floor: Option<usize>,
) -> EvalResult {
    if std::env::var("BEFORE_ENTER").ok().as_deref() == Some("off") {
        return EvalResult {
            line: line.to_string(),
            hold: false,
            warnings: Vec::new(),
            reports: Vec::new(),
        };
    }
    let context: EvalContext = EvalContext {
        shell,
        edit_floor,
    };
    let outcome: Outcome = evaluate_group(&program.root, program, line, &context);
    return EvalResult {
        line: outcome.line,
        hold: outcome.hold,
        warnings: outcome.warnings,
        reports: outcome.reports,
    };
}

/// What:
/// Evaluates one sequence or parallel group against its starting line.
/// Why:
/// A sequence passes each member's result to the next;
/// a parallel group merges independent results.
fn evaluate_group(
    group: &CompiledGroup,
    program: &CompiledProgram,
    base: &str,
    context: &EvalContext,
) -> Outcome {
    if !group.parallel {
        let mut total: Outcome = Outcome::empty(base);
        for member in &group.members {
            let result: Outcome = evaluate_member(member, program, &total.line, context);
            total.line = result.line;
            total.hold = total.hold || result.hold;
            total.warnings.extend(result.warnings);
            total.reports.extend(result.reports);
            total.changed_names.extend(result.changed_names);
        }
        return total;
    }
    let mut member_outcomes: Vec<Outcome> = Vec::with_capacity(group.members.len());
    for member in &group.members {
        member_outcomes.push(evaluate_member(member, program, base, context));
    }
    let mut merged: Outcome = Outcome::empty(base);
    let mut changes: Vec<MemberChange> = Vec::new();
    for (member_index, result) in member_outcomes.into_iter().enumerate() {
        merged.hold = merged.hold || result.hold;
        merged.warnings.extend(result.warnings);
        let authors_from_reports: Vec<String> = result
            .reports
            .iter()
            .map(|report| return report.name.clone())
            .collect();
        merged.reports.extend(result.reports);
        if result.line != base {
            let authors: Vec<String> = if result.changed_names.is_empty() {
                authors_from_reports
            } else {
                result.changed_names
            };
            changes.push(crate::engine_parallel::diff_change(
                member_index,
                base,
                &result.line,
                authors,
            ));
        }
    }
    let conflicts: Vec<(usize, usize)> = crate::engine_parallel::find_conflicts(&changes);
    if conflicts.is_empty() {
        merged.changed_names = changes
            .iter()
            .flat_map(|change| return change.authors.clone())
            .collect();
        merged.line = crate::engine_parallel::apply_changes(base, &changes);
        return merged;
    }
    merged.hold = true;
    for (left, right) in conflicts {
        let left_names: String = changes[left].authors.join("\", \"");
        let right_names: String = changes[right].authors.join("\", \"");
        let names: Vec<String> = if left_names.is_empty() && right_names.is_empty() {
            Vec::new()
        } else {
            vec![left_names, right_names]
        };
        let message: String = if names.len() == 2 {
            format!(
                "before-enter: rules \"{}\" and \"{}\" changed the same text; the line is held",
                names[0], names[1]
            )
        } else {
            String::from("before-enter: two parallel rules changed the same text; the line is held")
        };
        merged.warnings.push(Warning {
            text: Some(message),
            notify: None,
        });
    }
    merged.line = base.to_string();
    return merged;
}

/// What:
/// Evaluates one group member.
/// Why:
/// A rule index or a nested group is handled in one place.
fn evaluate_member(
    member: &CompiledMember,
    program: &CompiledProgram,
    line: &str,
    context: &EvalContext,
) -> Outcome {
    return match member {
        CompiledMember::Rule(index) => {
            let rule: &CompiledRule = &program.rules[*index];
            if !rule.enabled {
                return Outcome::empty(line);
            }
            crate::engine_rules::evaluate_rule(rule, program, line, context)
        }
        CompiledMember::Group(group) => evaluate_group(group, program, line, context),
    };
}
