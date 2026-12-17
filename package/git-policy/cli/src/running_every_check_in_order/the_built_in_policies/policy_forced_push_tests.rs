//! What:
//!  Controls for the forced-push check over scripted facts,
//!  probes and notices:
//!  only a push that forces `main` is refused,
//!  a push with no force starts no probe,
//!  and a probe that cannot tell runs the push with one notice.
//! Why:
//!  Rule `BKU` lets an unknown push run;
//!  every other outcome is the owner's refusal or a push that touches another ref.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(checkForcedPushWithProbe(facts, 'push', ['-f', 'origin', 'main'], probe)).toMatchObject({ code: 'forces-main' });
//! ```

use super::{
    FORCED_PUSH_CODE,
    PushProbeResult,
    check_forced_push,
    check_forced_push_with_probe,
    push_directory,
};
use crate::running_every_check_in_order::the_built_in_policies::forced_push_probe_answer::{
    ProbedRefs,
    PushProbeFailure,
};
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    scripted_facts,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// Arguments as the check receives them.
fn words(values: &[&str]) -> Vec<OsString> {
    return values.iter().map(OsString::from).collect();
}

/// The outcome "nothing found".
fn clean() -> PolicyOutcome {
    return PolicyOutcome::Findings(Vec::new());
}

/// A probed push that targeted the given refs.
fn probed(targets: &[&str]) -> PushProbeResult {
    return PushProbeResult::Refs(ProbedRefs {
        targets: targets
            .iter()
            .map(|target| return String::from(*target))
            .collect(),
        deletions: Vec::new(),
    });
}

/// A probed push that would delete the given refs.
fn deleting(deletions: &[&str]) -> PushProbeResult {
    return PushProbeResult::Refs(ProbedRefs {
        targets: deletions
            .iter()
            .map(|target| return String::from(*target))
            .collect(),
        deletions: deletions
            .iter()
            .map(|target| return String::from(*target))
            .collect(),
    });
}

/// Run the check with a probe that records its calls and answers with `answer`.
fn run(
    effective_word: &[u8],
    values: &[&str],
    mut facts: ScriptedFacts,
    answer: PushProbeResult,
) -> (PolicyOutcome, Vec<String>, usize) {
    let mut notices: Vec<String> = Vec::new();
    let mut calls: usize = 0;
    let outcome: PolicyOutcome = check_forced_push_with_probe(
        &mut facts,
        effective_word,
        words(values).as_slice(),
        &[],
        None,
        &mut notices,
        &mut |_git: &PushGit, _prefix: &[OsString], _region: &[OsString]| {
            calls += 1;
            return answer.clone();
        },
    );
    return (outcome, notices, calls);
}

/// A command that is not a push,
/// or a push without force,
/// asks nothing and starts no probe.
#[test]
fn only_a_force_spelling_starts_the_probe() {
    for (word, values) in [
        (&b"status"[..], vec!["origin", "main"]),
        (&b"push"[..], vec!["origin", "main"]),
        (&b"push"[..], vec!["-n", "-f", "origin", "main"]),
        (&b"push"[..], vec!["-f", "--no-force", "origin", "main"]),
        (&b"push"[..], vec!["--tags"]),
    ] {
        let mut facts: ScriptedFacts = scripted_facts();
        facts.location = Err(String::from("must not be asked"));
        let (outcome, notices, calls) =
            run(word, values.as_slice(), facts, probed(&["refs/heads/main"]));
        assert_eq!(outcome, clean(), "{values:?}");
        assert!(notices.is_empty(), "{values:?}");
        assert_eq!(calls, 0, "{values:?}");
    }
}

/// A force push whose probe targets `main` is refused with the code and every remedy.
#[test]
fn a_force_push_targeting_main_is_refused() {
    let (outcome, notices, calls) = run(
        b"push",
        &["-f", "origin", "main"],
        scripted_facts(),
        probed(&["refs/heads/main"]),
    );
    assert!(notices.is_empty(), "{notices:?}");
    assert_eq!(calls, 1);
    let PolicyOutcome::Findings(findings) = outcome else {
        panic!("the check must report findings: {outcome:?}");
    };
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].code, FORCED_PUSH_CODE);
    let message: &str = findings[0].message.as_str();
    assert!(message.contains("refs/heads/main"), "{message}");
    assert!(message.contains("--no-enforce-forced-push"), "{message}");
    assert!(message.contains("`git push`"), "{message}");
    assert!(message.contains("/usr/bin/git"), "{message}");
    assert!(message.contains("Nothing was pushed"), "{message}");
}

/// A force push to another branch or a tag passes.
#[test]
fn a_force_push_to_another_ref_passes() {
    for targets in [
        vec!["refs/heads/other"],
        vec!["refs/heads/maintenance"],
        vec!["refs/heads/fix/main"],
        vec!["refs/tags/v1"],
    ] {
        let (outcome, notices, calls) = run(
            b"push",
            &["-f", "origin", "other"],
            scripted_facts(),
            probed(targets.as_slice()),
        );
        assert_eq!(outcome, clean(), "{targets:?}");
        assert!(notices.is_empty(), "{targets:?}");
        assert_eq!(calls, 1, "{targets:?}");
    }
}

/// A deletion of `main` is refused when the probe reports it would delete that ref,
/// and a plain `--prune` that only touches another ref passes.
#[test]
fn a_deletion_of_main_is_refused_by_the_deleted_target() {
    let (outcome, notices, calls) = run(
        b"push",
        &["--delete", "origin", "main"],
        scripted_facts(),
        deleting(&["refs/heads/main"]),
    );
    assert_eq!(calls, 1);
    assert!(notices.is_empty(), "{notices:?}");
    let PolicyOutcome::Findings(findings) = outcome else {
        panic!("the check must report findings: {outcome:?}");
    };
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].code, FORCED_PUSH_CODE);
    let (prune_outcome, prune_notices, _) = run(
        b"push",
        &["--prune", "origin"],
        scripted_facts(),
        probed(&["refs/heads/other"]),
    );
    assert_eq!(prune_outcome, clean());
    assert!(prune_notices.is_empty(), "{prune_notices:?}");
}

/// A probe failure Git itself explained lets Git refuse the real push silently.
#[test]
fn a_git_refusal_runs_the_push_unchanged_silently() {
    let (outcome, notices, calls) = run(
        b"push",
        &["-f"],
        scripted_facts(),
        PushProbeResult::Failed(PushProbeFailure::GitRefused),
    );
    assert_eq!(outcome, clean());
    assert!(notices.is_empty(), "{notices:?}");
    assert_eq!(calls, 1);
}

/// A probe the wrapper could not read lets the push run with one notice naming the reason.
#[test]
fn an_unreadable_probe_runs_the_push_with_a_notice() {
    let (outcome, notices, calls) = run(
        b"push",
        &["-f", "origin", "main"],
        scripted_facts(),
        PushProbeResult::Failed(PushProbeFailure::Unreadable(String::from(
            "remote did not answer",
        ))),
    );
    assert_eq!(outcome, clean());
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(notices[0].contains("could not check"), "{}", notices[0]);
    assert!(notices[0].contains("runs unchanged"), "{}", notices[0]);
    assert!(
        notices[0].contains("remote did not answer"),
        "{}",
        notices[0]
    );
    assert_eq!(calls, 1);
}

/// A command whose lifecycle passed no probe runs unchanged with one notice.
#[test]
fn a_missing_probe_runs_the_push_with_a_notice() {
    let mut facts: ScriptedFacts = scripted_facts();
    let mut notices: Vec<String> = Vec::new();
    let outcome: PolicyOutcome = check_forced_push(
        &mut facts,
        b"push",
        words(&["-f", "origin", "main"]).as_slice(),
        &[],
        None,
        &mut notices,
        None,
    );
    assert_eq!(outcome, clean());
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(
        notices[0].contains("manual-push probe was not passed"),
        "{}",
        notices[0]
    );
    assert!(notices[0].contains("runs unchanged"), "{}", notices[0]);
}

/// A bare repository probes from its common directory,
/// and no worktree falls back to the directory the caller started in.
#[test]
fn push_directory_reads_the_identity_and_its_fallback() {
    let bare: WorktreeIdentity = WorktreeIdentity::BareRepository {
        common_dir: PathBuf::from("/bare/repo.git"),
        git_dir: PathBuf::from("/bare/repo.git"),
    };
    assert_eq!(
        push_directory(&bare, Some(Path::new("/elsewhere"))),
        Ok(PathBuf::from("/bare/repo.git"))
    );
    assert_eq!(
        push_directory(
            &WorktreeIdentity::OutsideWorktree,
            Some(Path::new("/elsewhere"))
        ),
        Ok(PathBuf::from("/elsewhere"))
    );
    let error: String = push_directory(&WorktreeIdentity::OutsideWorktree, None)
        .expect_err("no working directory is readable");
    assert!(error.contains("working directory"), "{error}");
}

/// A location the wrapper cannot read lets the push run with the unchecked notice.
#[test]
fn an_unreadable_location_runs_the_push_with_a_notice() {
    let mut facts: ScriptedFacts = scripted_facts();
    facts.location = Err(String::from("git could not be asked"));
    let (outcome, notices, calls) = run(
        b"push",
        &["-f", "origin", "main"],
        facts,
        probed(&["refs/heads/main"]),
    );
    assert_eq!(outcome, clean());
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(notices[0].contains("runs unchanged"), "{}", notices[0]);
    assert!(
        notices[0].contains("git could not be asked"),
        "{}",
        notices[0]
    );
    assert_eq!(calls, 0);
}
