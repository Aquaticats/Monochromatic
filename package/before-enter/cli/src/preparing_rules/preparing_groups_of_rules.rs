//! What:
//! Makes groups ready to run by leaving out rules that are off.
//! Why:
//! Applying rules then never meets an empty group.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function compileGroup(group: GroupAst, rules: CompiledRule[]): CompiledGroup;
//! ```

/// What:
/// One entry of a group as it was written:
/// a rule or another group.
/// Why:
/// An entry is a rule or a group,
/// and only a rule can be off by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GroupMemberAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::GroupMemberAst;

/// What:
/// A `sequence` or `parallel` as it was written.
/// Why:
/// The group as written still lists rules that turned out to be off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GroupAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::GroupAst;

/// What:
/// A group that is ready to run.
/// Why:
/// This is the result,
/// without rules that are off and without groups that have none left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledGroup } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledGroup;

/// What:
/// One entry of such a group:
/// a rule or another group.
/// Why:
/// An entry that stays becomes one of these,
/// in the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledMember } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledMember;

/// What:
/// One rule that is ready to run.
/// Why:
/// The rule itself knows whether it is on,
/// which decides if its entry stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRule } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRule;

/// What:
/// Builds the runtime group tree,
/// leaving out disabled rules.
/// Why:
/// Evaluation walks only what can act,
/// while named rules remain available by index.
pub(crate) fn compile_group(
    group: &GroupAst,
    rules: &[CompiledRule],
) -> CompiledGroup {
    let mut members: Vec<CompiledMember> = Vec::new();
    // What:
    // `&group.members` lends the entries,
    // so the group as written stays whole.
    // Why:
    // Every entry is looked at in the order it was written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const member of group.members) {
    // ```
    for member in &group.members {
        // A rule can be off;
        // a group only when nothing in it is left.
        match member {
            GroupMemberAst::Rule(index) => {
                // What:
                // `*index` is the number behind the loan.
                // Why:
                // All steps that can turn a rule off are done by now,
                // so this answer is final.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (rules[index].enabled) members.push({ rule: index });
                // ```
                if rules[*index].enabled {
                    members.push(CompiledMember::Rule(*index));
                }
            }
            GroupMemberAst::Group(nested) => {
                let compiled: CompiledGroup = compile_group(nested, rules);
                // An empty group would only be gone through for nothing.
                if !compiled.members.is_empty() {
                    members.push(CompiledMember::Group(compiled));
                }
            }
        }
    }
    return CompiledGroup {
        parallel: group.parallel,
        members,
    };
}
