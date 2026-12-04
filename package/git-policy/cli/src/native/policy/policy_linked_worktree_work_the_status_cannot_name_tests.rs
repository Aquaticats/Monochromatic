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
//! // expect(refuseWorkTheStatusCannotName({ facts, command: 'ResetHard', region: ['--hard', 'topic'] })).toBeDefined();
//! ```

/// The refusal under test.
use super::{
    WorkTheStatusCannotName,
    refuse_work_the_status_cannot_name,
};
/// The scripted provider and the location its answers use.
/// The engine's outcome,
///  which says whether a finding was given.
use crate::policy_engine::PolicyOutcome;
/// The scripted provider of repository facts.
use crate::policy_test_support::{
    ScriptedFacts,
    main_worktree,
    scripted_facts,
};
/// The guarded forms,
///  and the code every refusal of this policy carries.
use crate::rule_linked_worktree::{
    GuardedCommand,
    LINKED_WORKTREE_REQUIRED_CODE,
};
/// The two shapes the answers take.
use crate::the_facts_a_repository_reads::{
    HiddenChanges,
    SubmoduleWork,
};
use std::ffi::OsString;

/// The region of a hard reset of `topic`.
fn a_hard_reset() -> Vec<OsString> {
    return vec![OsString::from("--hard"), OsString::from("topic")];
}

/// What:
///  Whether an outcome is the policy's rejection,
///  which is the one code every refusal of this policy carries.
/// Why:
///  The sentence, the code and the audit line are what make this the same refusal a person meets for every
///  other form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rejected = (outcome) => outcome.findings.some((one) => one.code === LINKED_WORKTREE_REQUIRED_CODE);
/// ```
fn is_a_rejection(outcome: &PolicyOutcome) -> bool {
    let PolicyOutcome::Findings(findings) = outcome else {
        return false;
    };
    return findings
        .iter()
        .any(|one| one.code == LINKED_WORKTREE_REQUIRED_CODE);
}

/// What:
///  Whether an outcome is the policy's answer to a question Git did not answer.
/// Why:
///  Such an answer stops the command without a finding,
///  and it is never the rejection a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unavailable = (outcome) => outcome.kind === 'failed';
/// ```
fn is_a_failure(outcome: &PolicyOutcome) -> bool {
    return matches!(outcome, PolicyOutcome::Failed { .. });
}

/// What:
///  A change behind a mark is refused,
///  the same form with nothing behind a mark is not,
///  and the question is asked only for the marks the form writes over.
/// Why:
///  The status the policy measured lists nothing in this state,
///  so without this question the form would run and the bytes would be gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(refuseWorkTheStatusCannotName(request)).toBeDefined();
/// ```
#[test]
fn a_change_behind_a_mark_is_refused_and_a_free_path_is_not() {
    let location = main_worktree("/r", "");
    let mut facts: ScriptedFacts = scripted_facts();
    facts.behind_a_mark = Ok(HiddenChanges {
        assume_unchanged: vec![String::from("f.txt")],
        skip_worktree: Vec::<String>::new(),
    });
    let region: Vec<OsString> = a_hard_reset();
    let outcome: Option<PolicyOutcome> =
        refuse_work_the_status_cannot_name(WorkTheStatusCannotName {
            facts: &mut facts,
            command: GuardedCommand::ResetHard,
            region: region.as_slice(),
            location: &location,
            seen: &[],
        });
    let Some(given) = outcome else {
        panic!("a change behind a mark is refused");
    };
    assert!(is_a_rejection(&given), "the policy's own code: {given:?}");
    assert!(
        facts
            .asked
            .iter()
            .any(|one| one.starts_with("behind-a-mark:")),
        "the question was asked: {:?}",
        facts.asked
    );
    // Nothing behind a mark leaves the form to the questions that follow.
    let mut free: ScriptedFacts = scripted_facts();
    let outcome: Option<PolicyOutcome> =
        refuse_work_the_status_cannot_name(WorkTheStatusCannotName {
            facts: &mut free,
            command: GuardedCommand::ResetHard,
            region: region.as_slice(),
            location: &location,
            seen: &[],
        });
    assert!(outcome.is_none(), "a free path is no finding");
    // A clean that deletes untracked files writes over no marked entry, so it asks nothing about them.
    let mut clean: ScriptedFacts = scripted_facts();
    let outcome: Option<PolicyOutcome> =
        refuse_work_the_status_cannot_name(WorkTheStatusCannotName {
            facts: &mut clean,
            command: GuardedCommand::Clean,
            region: region.as_slice(),
            location: &location,
            seen: &[],
        });
    assert!(outcome.is_none());
    assert!(
        clean
            .asked
            .iter()
            .all(|one| !one.starts_with("behind-a-mark:")),
        "a form that writes no marked entry asks nothing: {:?}",
        clean.asked
    );
}

/// What:
///  A submodule whose own worktree holds a tracked change is refused when the region asks for the recursion,
///  when the configuration turns it on,
///  and never when the region turned it off or the form cannot reach a submodule.
/// Why:
///  The outer status is quiet in this state,
///  and the refusal must name the submodule and the work inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(refuseWorkTheStatusCannotName(request)).toBeDefined();
/// ```
#[test]
fn a_submodules_change_is_refused_only_for_a_form_that_recurses() {
    let location = main_worktree("/r", "");
    let holding: Vec<SubmoduleWork> = vec![SubmoduleWork {
        path: String::from("sub"),
        changes: vec![String::from("s.txt")],
    }];
    for (region, configured, refused) in [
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
        facts.submodule_work = Ok(holding.clone());
        facts.submodule_recursion = Ok(configured);
        let words: Vec<OsString> = region.iter().map(OsString::from).collect();
        let outcome: Option<PolicyOutcome> =
            refuse_work_the_status_cannot_name(WorkTheStatusCannotName {
                facts: &mut facts,
                command: GuardedCommand::ResetHard,
                region: words.as_slice(),
                location: &location,
                seen: &[],
            });
        assert_eq!(
            outcome.is_some(),
            refused,
            "{region:?} configured={configured}"
        );
        if refused {
            let given: PolicyOutcome = outcome.expect("a refusal");
            assert!(is_a_rejection(&given), "{given:?}");
            assert!(
                facts.asked.iter().any(|one| one == "submodule-work"),
                "the submodules were asked: {:?}",
                facts.asked
            );
        }
    }
    // A form that reaches no submodule asks nothing about one, whatever its region says.
    let mut detached: ScriptedFacts = scripted_facts();
    detached.submodule_work = Ok(holding);
    let words: Vec<OsString> = vec![OsString::from("--force"), OsString::from("--all")];
    let outcome: Option<PolicyOutcome> =
        refuse_work_the_status_cannot_name(WorkTheStatusCannotName {
            facts: &mut detached,
            command: GuardedCommand::Remove,
            region: words.as_slice(),
            location: &location,
            seen: &[],
        });
    assert!(outcome.is_none());
    assert!(
        detached.asked.iter().all(|one| one != "submodule-work"),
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
/// expect(refuseWorkTheStatusCannotName(request)?.kind).toBe('fact-unavailable');
/// ```
#[test]
fn a_question_git_did_not_answer_is_the_policys_own_failure() {
    let location = main_worktree("/r", "");
    let region: Vec<OsString> = a_hard_reset();
    let mut unread: ScriptedFacts = scripted_facts();
    unread.behind_a_mark = Err(String::from(
        "Git could not read the entries the index marks hide",
    ));
    let outcome: Option<PolicyOutcome> =
        refuse_work_the_status_cannot_name(WorkTheStatusCannotName {
            facts: &mut unread,
            command: GuardedCommand::ResetHard,
            region: region.as_slice(),
            location: &location,
            seen: &[],
        });
    let Some(given) = outcome else {
        panic!("a failed question stops the form");
    };
    assert!(
        is_a_failure(&given),
        "a failed question is its own answer: {given:?}"
    );
    // The recursion the configuration would decide is read only through the same rule.
    let mut unanswered: ScriptedFacts = scripted_facts();
    unanswered.submodule_recursion = Err(String::from(
        "Git could not read the submodule recursion of the configuration",
    ));
    let words: Vec<OsString> = a_hard_reset();
    let outcome: Option<PolicyOutcome> =
        refuse_work_the_status_cannot_name(WorkTheStatusCannotName {
            facts: &mut unanswered,
            command: GuardedCommand::ResetHard,
            region: words.as_slice(),
            location: &location,
            seen: &[],
        });
    let Some(given) = outcome else {
        panic!("a configuration Git did not answer stops the form");
    };
    assert!(is_a_failure(&given), "{given:?}");
}
