//! What:
//!  The refusal of a form that would write over work no status names,
//!  driven by a scripted provider:
//!  a change behind a mark,
//!  a submodule's own tracked changes,
//!  a region that turned the recursion off,
//!  a configured recursion,
//!  and each question Git did not answer.
//! Why:
//!  The decision has to refuse with the code and the audit line every other refusal of this policy leaves,
//!  and a failed question must never become a clean answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(refusedByScriptedFacts({ command: 'ResetHard', region: ['--hard', 'topic'] })).toBeDefined();
//! ```

/// The refusal under test.
use super::{
    WorkTheStatusCannotName,
    refuse_work_the_status_cannot_name,
};
/// The guarded forms,
///  and the code every refusal of this policy carries.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_only::LINKED_WORKTREE_REQUIRED_CODE;
/// The engine's outcome,
///  its finding,
///  and the failure a question Git did not answer becomes.
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyOutcome,
};
/// The scripted provider of repository facts.
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    main_worktree,
    scripted_facts,
};
/// The two shapes the answers take.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::{
    HiddenChanges,
    SubmoduleWork,
    WorkNoStatusNames,
};
use std::ffi::OsString;

/// The region of a hard reset of `topic`.
fn a_hard_reset() -> Vec<OsString> {
    return vec![OsString::from("--hard"), OsString::from("topic")];
}

/// What:
///  One form's refusal,
///  asked of a scripted provider in the main worktree.
///  `&mut ScriptedFacts` lends the script so its answers and its question log can be read afterwards.
/// Why:
///  Every arm asks the same question with a different script,
///  and one helper keeps each arm to its own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = refusedByScriptedFacts({ facts, command: 'ResetHard', region: ['--hard', 'topic'] });
/// ```
fn refused_by_scripted_facts(
    facts: &mut ScriptedFacts,
    command: GuardedCommand,
    region: &[OsString],
) -> Option<PolicyOutcome> {
    let location = main_worktree("/r", "");
    return refuse_work_the_status_cannot_name(WorkTheStatusCannotName {
        facts,
        command,
        region,
        location: &location,
        seen: &[],
    });
}

/// What:
///  Whether one finding carries the code every refusal of this policy uses.
/// Why:
///  The sentence,
///  the code and the audit line are what make this the same refusal a person meets for every other form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheRefusal = (finding: PolicyFinding) => finding.code === LINKED_WORKTREE_REQUIRED_CODE;
/// ```
fn is_the_refusal(finding: &PolicyFinding) -> bool {
    return finding.code == LINKED_WORKTREE_REQUIRED_CODE;
}

/// What:
///  Whether an outcome is the policy's rejection.
/// Why:
///  A rejection carries the one finding with the policy's own code,
///  and a failure carries none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rejected = (outcome: PolicyOutcome) => outcome.kind === 'findings' && outcome.findings.some(isTheRefusal);
/// ```
fn is_a_rejection(outcome: &PolicyOutcome) -> bool {
    let PolicyOutcome::Findings(findings) = outcome else {
        return false;
    };
    return findings.iter().any(is_the_refusal);
}

/// What:
///  Whether an outcome is the policy's answer to a question Git did not answer.
/// Why:
///  Such an answer stops the command without a finding,
///  and it is never the rejection a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unavailable = (outcome: PolicyOutcome) => outcome.kind === 'failed';
/// ```
fn is_a_failure(outcome: &PolicyOutcome) -> bool {
    return matches!(outcome, PolicyOutcome::Failed { .. });
}

/// What:
///  Whether the scripted provider was asked one question,
///  named by the prefix its log records.
/// Why:
///  A form that writes no marked entry and reaches no submodule must ask nothing,
///  and a refusal must have asked the question it rests on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = (facts: ScriptedFacts, prefix: string) => facts.asked.some((one) => one.startsWith(prefix));
/// ```
fn asked(
    facts: &ScriptedFacts,
    prefix: &str,
) -> bool {
    for one in &facts.asked {
        if one.starts_with(prefix) {
            return true;
        }
    }
    return false;
}

/// What:
///  A change behind a mark is refused,
///  the same form with nothing behind a mark is not,
///  and the question is asked only for the forms that write a marked entry.
/// Why:
///  The status the policy measured lists nothing in this state,
///  so without this question the form would run and the bytes would be gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(refusedByScriptedFacts({ facts, command: 'ResetHard', region: ['--hard', 'topic'] })).toBeDefined();
/// ```
#[test]
fn a_change_behind_a_mark_is_refused_and_a_free_path_is_not() {
    let region: Vec<OsString> = a_hard_reset();
    let mut marked: ScriptedFacts = scripted_facts();
    marked.no_status_names = Ok(WorkNoStatusNames {
        hidden: HiddenChanges {
            assume_unchanged: vec![String::from("f.txt")],
            skip_worktree: Vec::<String>::new(),
        },
        submodules: Vec::<String>::new(),
    });
    let behind_a_mark: Option<PolicyOutcome> =
        refused_by_scripted_facts(&mut marked, GuardedCommand::ResetHard, region.as_slice());
    let Some(hidden_outcome) = behind_a_mark else {
        panic!("a change behind a mark is refused");
    };
    assert!(
        is_a_rejection(&hidden_outcome),
        "the policy's own code: {hidden_outcome:?}"
    );
    assert!(
        asked(&marked, "no-status-names"),
        "the question was asked: {:?}",
        marked.asked
    );
    // Nothing behind a mark leaves the form to the questions that follow.
    let mut free: ScriptedFacts = scripted_facts();
    let free_outcome: Option<PolicyOutcome> =
        refused_by_scripted_facts(&mut free, GuardedCommand::ResetHard, region.as_slice());
    assert!(free_outcome.is_none(), "a free path is no finding");
    // A clean deletes untracked files and writes over no marked entry, so it asks nothing about them.
    let mut clean: ScriptedFacts = scripted_facts();
    let clean_outcome: Option<PolicyOutcome> =
        refused_by_scripted_facts(&mut clean, GuardedCommand::Clean, region.as_slice());
    assert!(clean_outcome.is_none());
    assert!(
        !asked(&clean, "no-status-names"),
        "a form that writes no marked entry asks nothing: {:?}",
        clean.asked
    );
}

/// What:
///  A submodule whose own worktree holds a tracked change is refused when the region asks for the recursion
///  and when the configuration turns it on,
///  and never when the region turned it off or the form cannot reach a submodule.
/// Why:
///  The outer status is quiet in this state,
///  and the refusal must name the submodule and the work inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(refusedByScriptedFacts({ facts, command: 'ResetHard', region: ['--hard', '--recurse-submodules', 'topic'] })).toBeDefined();
/// ```
#[test]
fn a_submodules_change_is_refused_only_for_a_form_that_recurses() {
    let holding: Vec<SubmoduleWork> = vec![SubmoduleWork {
        path: String::from("sub"),
        changes: vec![String::from("s.txt")],
    }];
    let recorded: Vec<String> = vec![String::from("sub")];
    for (words, configured, refused) in [
        (vec!["--hard", "--recurse-submodules", "topic"], false, true),
        (vec!["--hard", "topic"], true, true),
        (vec!["--hard", "topic"], false, false),
        (
            vec!["--hard", "--no-recurse-submodules", "topic"],
            true,
            false,
        ),
    ] {
        let mut facts: ScriptedFacts = scripted_facts();
        facts.no_status_names = Ok(WorkNoStatusNames {
            hidden: HiddenChanges {
                assume_unchanged: Vec::<String>::new(),
                skip_worktree: Vec::<String>::new(),
            },
            submodules: recorded.clone(),
        });
        facts.submodule_work = Ok(holding.clone());
        facts.submodule_recursion = Ok(configured);
        let region: Vec<OsString> = words.iter().map(OsString::from).collect();
        let outcome: Option<PolicyOutcome> =
            refused_by_scripted_facts(&mut facts, GuardedCommand::ResetHard, region.as_slice());
        assert_eq!(
            outcome.is_some(),
            refused,
            "{words:?} configured={configured}"
        );
        if let Some(given) = outcome {
            assert!(is_a_rejection(&given), "{given:?}");
            assert!(
                asked(&facts, "submodule-work:"),
                "the submodules were asked: {:?}",
                facts.asked
            );
        }
    }
    // A form that reaches no submodule asks nothing about one, whatever its region says.
    let mut detached: ScriptedFacts = scripted_facts();
    detached.no_status_names = Ok(WorkNoStatusNames {
        hidden: HiddenChanges {
            assume_unchanged: Vec::<String>::new(),
            skip_worktree: Vec::<String>::new(),
        },
        submodules: recorded,
    });
    detached.submodule_work = Ok(holding);
    let region: Vec<OsString> = vec![OsString::from("--force"), OsString::from("--all")];
    let detached_outcome: Option<PolicyOutcome> =
        refused_by_scripted_facts(&mut detached, GuardedCommand::Remove, region.as_slice());
    assert!(detached_outcome.is_none());
    assert!(
        !asked(&detached, "submodule-work:"),
        "a form that reaches no submodule asks nothing: {:?}",
        detached.asked
    );
}

/// What:
///  A question Git did not answer is the policy's own failure,
///  never a clean answer that lets the form run.
/// Why:
///  The two states are exactly the ones whose work the status hides,
///  so an unreadable question leaves the guard with no evidence at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(refusedByScriptedFacts({ facts, command: 'ResetHard', region: ['--hard', 'topic'] })?.kind).toBe('failed');
/// ```
#[test]
fn a_question_git_did_not_answer_is_the_policys_own_failure() {
    let region: Vec<OsString> = a_hard_reset();
    let mut unread: ScriptedFacts = scripted_facts();
    unread.no_status_names = Err(String::from(
        "Git could not read the entries the index marks hide",
    ));
    let unread_outcome: Option<PolicyOutcome> =
        refused_by_scripted_facts(&mut unread, GuardedCommand::ResetHard, region.as_slice());
    let Some(unread_answer) = unread_outcome else {
        panic!("a failed question stops the form");
    };
    assert!(
        is_a_failure(&unread_answer),
        "a failed question is its own answer: {unread_answer:?}"
    );
    // A configuration Git did not answer stops the form the same way,
    //  once the repository records a submodule the form could move.
    let mut unanswered: ScriptedFacts = scripted_facts();
    unanswered.no_status_names = Ok(WorkNoStatusNames {
        hidden: HiddenChanges {
            assume_unchanged: Vec::<String>::new(),
            skip_worktree: Vec::<String>::new(),
        },
        submodules: vec![String::from("sub")],
    });
    unanswered.submodule_recursion = Err(String::from(
        "Git could not read the submodule recursion of the configuration",
    ));
    let unanswered_outcome: Option<PolicyOutcome> = refused_by_scripted_facts(
        &mut unanswered,
        GuardedCommand::ResetHard,
        region.as_slice(),
    );
    let Some(unanswered_answer) = unanswered_outcome else {
        panic!("a configuration Git did not answer stops the form");
    };
    assert!(is_a_failure(&unanswered_answer), "{unanswered_answer:?}");
}
