//! What:
//! Builds the runtime group tree and formats or deduplicates reported mistakes.
//! Why:
//! Evaluation walks only enabled rules,
//! and mistake lines name their file,
//! line and column.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function compileGroup(group: GroupAst): CompiledGroup;
//! ```

/// Imports a dependency this module uses.
use crate::rule_ast::GroupAst;
/// Imports a dependency this module uses.
use crate::rule_ast::GroupMemberAst;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledGroup;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledMember;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledProgram;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledRule;
/// Imports a dependency this module uses.
use crate::rule_source::Mistake;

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
    for member in &group.members {
        match member {
            GroupMemberAst::Rule(index) => {
                if *index < rules.len() && rules[*index].enabled {
                    members.push(CompiledMember::Rule(*index));
                }
            }
            GroupMemberAst::Group(nested) => {
                let compiled: CompiledGroup = compile_group(nested, rules);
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

/// What:
/// Adds a mistake unless the exact same place and message already has one.
/// Why:
/// The same string or pattern can be reached through more than one resolution path.
pub(crate) fn push_unique(
    mistakes: &mut Vec<Mistake>,
    mistake: Mistake,
) {
    if !mistakes.contains(&mistake) {
        mistakes.push(mistake);
    }
}

/// What:
/// Removes duplicate mistakes while keeping first-seen order.
/// Why:
/// Parse and compile phases may both see the same mistake in a shared file.
pub(crate) fn dedupe_mistakes(mistakes: Vec<Mistake>) -> Vec<Mistake> {
    let mut unique: Vec<Mistake> = Vec::new();
    for mistake in mistakes {
        if !unique.contains(&mistake) {
            unique.push(mistake);
        }
    }
    return unique;
}

/// What:
/// Formats a mistake with its file path,
/// line and column.
/// Why:
/// The design requires every mistake reported with its file and line.
pub fn format_mistake(
    program: &CompiledProgram,
    mistake: &Mistake,
) -> String {
    let path: String = program
        .metas
        .get(mistake.place.file)
        .map(|meta| return meta.path.display().to_string())
        .unwrap_or_else(|| return String::from("<unknown file>"));
    return format!(
        "{path}:{}:{}: {}",
        mistake.place.line, mistake.place.column, mistake.message
    );
}
