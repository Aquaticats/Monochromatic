//! What:
//!  The rejection texts for a form that would write over work this worktree holds and no `git status` names:
//!  a tracked entry whose bytes differ behind an index mark,
//!  and a submodule's own tracked changes that a recursive form would replace.
//! Why:
//!   The tracked state the usual text describes is clean in both states,
//!  so the sentence has to say which mark hid the work,
//!  or which submodule holds it,
//!  and it keeps the alternatives every text of this policy names.
//!  The two sit beside their siblings so that file stays within its line bound
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // changesBehindAMarkMessage({ command, marks, paths: ['f.txt'] })
//! ```

/// The sentence every text ends with,
///  and how a text names the guarded form,
///  what it can destroy and the alternative that fits it.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rejection_texts_of_the_linked_worktree_rule::{
    HATCH_ADVICE,
    describe,
    named_paths,
};
/// Which index marks the form writes over,
///  which is how the sentence names the mark it found.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_worktree_the_marks_the_index_hides::MarksTheFormWritesOver;
/// The guarded forms,
///  and the shape of one submodule's own changes.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::SubmoduleWork;

/// What:
///  How a text names the mark or marks the form writes over.
///  `MarksTheFormWritesOver` is the form's own answer.
/// Why:
///   The mark is the reason `git status` listed nothing,
///  so a person who reads the sentence learns what to look at:
///  `git ls-files -v` prints each entry's mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markNames(marks: MarksTheFormWritesOver): string;
/// ```
fn mark_names(marks: MarksTheFormWritesOver) -> &'static str {
    return match (marks.assume_unchanged, marks.skip_worktree) {
        (true, true) => "assume-unchanged or skip-worktree",
        (true, false) => "assume-unchanged",
        (false, true) => "skip-worktree",
        (false, false) => "unmarked",
    };
}

/// What:
///  The rejection text for a form that writes over an entry whose bytes differ behind an index mark.
///  `&[String]` borrows the paths whose bytes differ;
///  `MarksTheFormWritesOver` says which mark the form writes over.
/// Why:
///   The tracked state of the worktree is clean as `git status` reads it,
///  so the usual text would say nothing is there;
///  this one names the paths,
///  says which mark hid them from the status,
///  and says that nothing else holds their bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changesBehindAMarkMessage({ command, marks, paths }): string;
/// ```
pub(crate) fn changes_behind_a_mark_message(
    command: GuardedCommand,
    marks: MarksTheFormWritesOver,
    paths: &[String],
) -> String {
    let (name, risk, instead): (&str, &str, &str) = describe(command);
    let them: &str = if paths.len() == 1 { "it" } else { "them" };
    let their: &str = if paths.len() == 1 { "its" } else { "their" };
    return format!(
        "monochromatic-git-policy-cli: {name} is rejected because this worktree holds {}, which the index marks \
         {mark}: git status does not compare the worktree copy of such an entry, so the status lists nothing about \
         {them}, and this command writes that path anyway: {risk}. Nothing else holds {their} bytes, and git ls-files -v \
         prints the mark of each entry. {instead} {HATCH_ADVICE}",
        named_paths(paths),
        mark = mark_names(marks),
    );
}

/// What:
///  The rejection text for a recursive form that would replace a submodule's own tracked changes.
///  `&[SubmoduleWork]` borrows each submodule and the paths its own status listed.
/// Why:
///   The outer status is clean because the repository's own settings hide the submodule,
///  and a recursive form writes each submodule's worktree to the commit the target tree records,
///  so the sentence names each submodule and the work inside it that goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function submoduleWorkMessage({ command, holding }): string;
/// ```
pub(crate) fn submodule_work_message(
    command: GuardedCommand,
    holding: &[SubmoduleWork],
) -> String {
    let (name, _risk, instead): (&str, &str, &str) = describe(command);
    let mut places: Vec<String> = Vec::<String>::with_capacity(holding.len());
    for held in holding {
        places.push(format!(
            "the submodule `{}` holds changes to {}",
            held.path,
            named_paths(held.changes.as_slice())
        ));
    }
    return format!(
        "monochromatic-git-policy-cli: {name} is rejected because it moves the worktree of every submodule this \
         repository records, and {}: a recursive command writes each submodule to the commit the target tree records, \
         and nothing else holds those edits. The status of this worktree lists nothing about them, because a \
         repository that sets `submodule.<name>.ignore` hides a submodule's work from it. {instead} {HATCH_ADVICE}",
        places.join("; "),
    );
}
