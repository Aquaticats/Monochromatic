//! What:
//!  Controls for the lifecycle's candidates:
//!  prepared once,
//!  shared,
//!  failures remembered
//!       and coded by cause,
//!  and no read before preparation.
//! Why:
//!  A second preparation would double the Git work;
//!  a retried failure could report
//!      two different answers;
//!  a read before preparation must fail,
//!  never look clean.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(await content.version(lifecycle, facts)).toBe(await content.version(lifecycle, facts));
//! ```
#![cfg(unix)]

/// Import the module under test.
use super::{
    ContentState,
    Correction,
    LifecycleContent,
    candidate_failure,
    candidate_read_failure,
};
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::{
    CandidateError,
    CandidateFailure,
};
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::{
    Candidate,
    CandidateVersion,
};
use crate::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::the_forbidden_strings_scanner::CandidateScanner;
use crate::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::scanning_one_version::ScanRunError;
use crate::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::which_rules_files_the_scanner_loads::rules_source;
use crate::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::scanner_test_support::{
    needle,
    rules_file,
    run_isolated,
};
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
use crate::reading_what_a_commit_would_save::reading_what_a_commit_would_save::the_records_a_correction_install_hands_between_its_steps::direct_fix_install_records::InstallChange;
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    scripted_facts,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{fixture, remove};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use forbidden_strings::CandidateScan;
use std::ffi::OsString;
use std::path::Path;
use std::path::PathBuf;
use std::rc::Rc;

/// The candidates of a direct check over the whole worktree.
fn whole_worktree() -> LifecycleContent {
    return LifecycleContent::Requested(CandidateRequest::Direct(vec![OsString::from(":/")]));
}

/// The policy-incomplete outcome of a read made before preparation.
fn not_prepared() -> PolicyOutcome {
    return PolicyOutcome::Failed {
        code: EngineFailureCode::WhatMakesAPolicyCheckIncomplete,
        message: String::from(
            "monochromatic-git-policy-cli read candidate content before the candidates were prepared; this is a defect in monochromatic-git-policy-cli.",
        ),
        path: None,
    };
}

/// A lifecycle without candidates prepares nothing and asks nothing.
#[test]
fn no_candidates_prepare_nothing() {
    let mut facts: ScriptedFacts = scripted_facts();
    let mut content: ContentState = ContentState::default();
    assert!(
        content
            .prepare(&LifecycleContent::None, &mut facts)
            .expect("nothing to prepare")
            .is_none()
    );
    assert!(
        content
            .version(&LifecycleContent::None, &mut facts)
            .expect("nothing to read")
            .is_none()
    );
    assert_eq!(facts.asked, Vec::<String>::new());
}

/// Candidates are prepared once and the same version is shared;
///  bytes come through its store.
#[test]
fn candidates_are_prepared_once_and_shared() {
    let root: PathBuf = fixture("content-shared");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"bytes\n").expect("file");
    let mut facts: ScriptedFacts = scripted_facts();
    facts.candidates_repository = Some(repo.clone());
    let mut content: ContentState = ContentState::new();
    let first: Rc<CandidateVersion> = content
        .prepare(&whole_worktree(), &mut facts)
        .expect("prepared")
        .expect("candidates");
    let second: Rc<CandidateVersion> = content
        .version(&whole_worktree(), &mut facts)
        .expect("read")
        .expect("candidates");
    assert!(Rc::ptr_eq(&first, &second), "one version is shared");
    assert_eq!(facts.asked, vec![String::from("candidates")]);
    let candidate: Candidate = first.candidates()[0].clone();
    assert_eq!(&content.bytes(&candidate).expect("bytes")[..], b"bytes\n");
    // A blob that vanished from the object store is unreadable content.
    let object: String = candidate
        .object
        .clone()
        .expect("object")
        .as_str()
        .to_owned();
    std::fs::remove_file(
        repo.join(".git/objects")
            .join(&object[..2])
            .join(&object[2..]),
    )
    .expect("remove the loose object");
    let mut fresh: ContentState = ContentState::new();
    let mut fresh_facts: ScriptedFacts = scripted_facts();
    fresh_facts.candidates_repository = Some(repo.clone());
    let version: Rc<CandidateVersion> = fresh
        .version(&whole_worktree(), &mut fresh_facts)
        .expect("listing needs no blob")
        .expect("candidates");
    // The fresh projection hashed the file again, so remove that object too before reading.
    let again: String = version.candidates()[0]
        .object
        .clone()
        .expect("object")
        .as_str()
        .to_owned();
    assert_eq!(again, object, "the same bytes name the same object");
    std::fs::remove_file(
        repo.join(".git/objects")
            .join(&object[..2])
            .join(&object[2..]),
    )
    .expect("remove the rewritten loose object");
    match fresh.bytes(&version.candidates()[0]) {
        Err(PolicyOutcome::Failed {
            code,
            message,
            ..
        }) => {
            assert_eq!(code, EngineFailureCode::ContentUnavailable);
            assert!(!message.contains("a.txt"), "{message}");
        }
        other => panic!("expected unreadable content, got {other:?}"),
    }
    remove(root.as_path());
}

/// What:
///  A candidate larger than a check reads whole is a skipped check that names the file,
///  and every
///       other read failure stays a failed check.
/// Why:
///   The two answers differ for the person:
///  one names the file whose check did not run and lets
///       the command go on,
///  the other stops it because a file that could not be read was not checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(candidateReadFailure(c, tooLarge)).toEqual({ kind: 'skipped', path: 'big.bin' })
/// ```
#[test]
fn a_candidate_too_large_to_read_is_a_skipped_check_that_names_the_file() {
    let candidate: Candidate = Candidate {
        identity: crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::CandidateIdentity {
            generation: 0,
            index: 0,
        },
        path: b"big.bin".to_vec(),
        mode: crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode::Regular,
        change: crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateChange::Added,
        object: None,
    };
    let too_large: CandidateError =
        CandidateError::new(CandidateFailure::ObjectTooLarge, "it declares more bytes");
    assert_eq!(
        candidate_read_failure(&candidate, &too_large),
        PolicyOutcome::Skipped {
            message: String::from("it declares more bytes"),
            path: Some(crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath::from_git_bytes(
                b"big.bin"
            )),
        }
    );
    // A read the wrapper ended is a stopped check with its own hint, at the level of the listing and of one file.
    assert_eq!(
        candidate_read_failure(
            &candidate,
            &CandidateError::new(
                CandidateFailure::GitStopped,
                "git ls-files showed no sign of work"
            )
        ),
        PolicyOutcome::Stopped {
            message: String::from("git ls-files showed no sign of work"),
            path: Some(crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath::from_git_bytes(
                b"big.bin"
            )),
        }
    );
    assert_eq!(
        candidate_failure(&CandidateError::new(
            CandidateFailure::GitStopped,
            "git ls-files showed no sign of work"
        )),
        PolicyOutcome::Stopped {
            message: String::from("git ls-files showed no sign of work"),
            path: None,
        }
    );
    assert_eq!(
        candidate_read_failure(
            &candidate,
            &CandidateError::new(CandidateFailure::ObjectMissing, "no such object")
        ),
        PolicyOutcome::Failed {
            code: EngineFailureCode::ContentUnavailable,
            message: String::from("no such object"),
            path: None,
        }
    );
}

/// A failure to prepare is remembered:
///  reported the same way to every reader,
///  never retried.
#[test]
fn a_failed_preparation_is_remembered() {
    let mut facts: ScriptedFacts = scripted_facts();
    let mut content: ContentState = ContentState::new();
    let raw: CandidateError = content
        .prepare(&whole_worktree(), &mut facts)
        .expect_err("scripted facts prepare nothing");
    assert_eq!(raw.failure, CandidateFailure::GitNotStarted);
    let expected: PolicyOutcome = PolicyOutcome::Failed {
        code: EngineFailureCode::ContentUnavailable,
        message: String::from("the scripted facts prepare no candidates"),
        path: None,
    };
    for _attempt in 0..2 {
        assert_eq!(
            content
                .version(&whole_worktree(), &mut facts)
                .expect_err("remembered failure"),
            expected
        );
    }
    assert_eq!(facts.asked, vec![String::from("candidates")]);
    // Reading bytes after a failed preparation is a defect of the caller, not clean content.
    let version_less: Candidate = Candidate {
        identity: crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::CandidateIdentity {
            generation: 0,
            index: 0,
        },
        path: b"a.txt".to_vec(),
        mode: crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode::Regular,
        change: crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateChange::Added,
        object: None,
    };
    assert_eq!(content.bytes(&version_less), Err(not_prepared()));
    assert_eq!(
        ContentState::new().bytes(&version_less),
        Err(not_prepared())
    );
}

/// A candidate failure carries the code of its cause and the layer's own message.
#[test]
fn candidate_failures_carry_the_code_of_their_cause() {
    assert_eq!(
        candidate_failure(&CandidateError::new(CandidateFailure::GitFailed, "listing")),
        PolicyOutcome::Failed {
            code: EngineFailureCode::ContentUnavailable,
            message: String::from("listing"),
            path: None,
        }
    );
    assert_eq!(
        candidate_failure(&CandidateError::new(
            CandidateFailure::StaleCandidate,
            "stale"
        )),
        PolicyOutcome::Failed {
            code: EngineFailureCode::WhatMakesAPolicyCheckIncomplete,
            message: String::from("stale"),
            path: None,
        }
    );
}

/// A correction of `path` from `before` to `after`.
fn correction(
    path: &str,
    before: &[u8],
    after: &[u8],
) -> Correction {
    return Correction {
        path: path.as_bytes().to_vec(),
        mode: CandidateMode::Regular,
        before: Rc::from(before),
        after: Rc::from(after),
    };
}

/// The install change of `path` from `original` to `replacement`.
fn change(
    path: &str,
    original: &[u8],
    replacement: &[u8],
) -> InstallChange {
    return InstallChange {
        path: path.as_bytes().to_vec(),
        mode: CandidateMode::Regular,
        original: Rc::from(original),
        replacement: Rc::from(replacement),
    };
}

/// Corrections wait until taken,
///  apply in order over the first original,
///  disappear when
/// they restore it,
///  and are read by every later byte read and listed in byte order.
#[test]
fn corrections_overlay_the_prepared_bytes() {
    let root: PathBuf = fixture("content-corrections");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("b.txt"), b"b").expect("b");
    std::fs::write(repo.join("a.txt"), b"a").expect("a");
    let mut facts: ScriptedFacts = scripted_facts();
    facts.candidates_repository = Some(repo.clone());
    let mut content: ContentState = ContentState::new();
    assert_eq!(content.real_index(), None);
    let version: Rc<CandidateVersion> = content
        .version(&whole_worktree(), &mut facts)
        .expect("read")
        .expect("candidates");
    assert_eq!(
        content.real_index(),
        Some(repo.join(".git/index").as_path())
    );
    // Proposals are held until taken, and taken once.
    content.propose(correction("b.txt", b"b", b"b\n"));
    content.propose(correction("a.txt", b"a", b"a\n"));
    let proposals: Vec<Correction> = content.take_proposals();
    assert_eq!(proposals.len(), 2);
    assert_eq!(content.take_proposals(), Vec::<Correction>::new());
    assert_eq!(
        &content.bytes(&version.candidates()[0]).expect("a")[..],
        b"a"
    );
    content.apply(proposals);
    assert_eq!(
        &content.bytes(&version.candidates()[0]).expect("a")[..],
        b"a\n"
    );
    assert_eq!(
        &content.bytes(&version.candidates()[1]).expect("b")[..],
        b"b\n"
    );
    assert_eq!(
        content.install_changes(),
        vec![change("a.txt", b"a", b"a\n"), change("b.txt", b"b", b"b\n")]
    );
    // A second correction keeps the first original; one that restores it removes the file.
    content.apply(vec![
        correction("a.txt", b"a\n", b"a\n\n"),
        correction("b.txt", b"b\n", b"b"),
    ]);
    assert_eq!(
        content.install_changes(),
        vec![change("a.txt", b"a", b"a\n\n")]
    );
    assert_eq!(
        &content.bytes(&version.candidates()[1]).expect("b")[..],
        b"b"
    );
    let state = content.corrected_state();
    assert_eq!(state.len(), 1);
    assert_eq!(
        state.get(b"a.txt".as_slice()),
        Some(&change("a.txt", b"a", b"a\n\n"))
    );
    remove(root.as_path());
}

/// The scan reads corrected bytes:
///  a match that only a correction removes is not reported.
#[test]
fn the_scan_reads_corrected_bytes() {
    run_isolated(
        "running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::tests::the_scan_reads_corrected_bytes",
        "content-scan-overlay",
        scan_overlay,
    );
}

/// The body of `the_scan_reads_corrected_bytes`.
fn scan_overlay(work: &Path) {
    let repo: PathBuf = repository(work, "repo");
    std::fs::write(repo.join("a.txt"), format!("{}\n", needle())).expect("needle");
    let mut facts: ScriptedFacts = scripted_facts();
    facts.candidates_repository = Some(repo.clone());
    let mut content: ContentState = ContentState::new();
    let scanner: CandidateScanner = CandidateScanner::load(
        &rules_source(None, Some(rules_file(work).as_os_str()), &repo).expect("rules source"),
        false,
    )
    .expect("rules");
    assert!(matches!(
        content.scan(&scanner, &[]),
        Err(ScanRunError::Candidate(_))
    ));
    content
        .version(&whole_worktree(), &mut facts)
        .expect("read")
        .expect("candidates");
    let before: Vec<CandidateScan> = content.scan(&scanner, &[]).expect("scan");
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].findings.len(), 1);
    content.apply(vec![Correction {
        path: b"a.txt".to_vec(),
        mode: CandidateMode::Regular,
        before: Rc::from(format!("{}\n", needle()).as_bytes()),
        after: Rc::from(&b"clean\n"[..]),
    }]);
    let after: Vec<CandidateScan> = content.scan(&scanner, &[]).expect("scan");
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].findings, Vec::new());
}
