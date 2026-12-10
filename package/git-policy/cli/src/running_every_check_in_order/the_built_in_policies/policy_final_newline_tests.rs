//! What:
//!  Controls for the final-newline rule,
//!  its preserved paths and its check over real
//!       candidates.
//! Why:
//!  The rule decides which bytes a fix writes;
//!  a wrong normalization would rewrite
//!      binary or fixture files,
//!  and a missed candidate kind would let a file through.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(normalizeFinalNewline(bytes('a'))).toEqual({ kind: 'changed', bytes: bytes('a\n') });
//! ```
#![cfg(unix)]

/// Import the module under test.
use super::{
    FINAL_NEWLINE_CODE,
    FINAL_NEWLINE_MESSAGE,
    check_final_newline,
    is_final_newline_excluded,
    normalized_final_newline,
};
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath;
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::Correction;
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    LifecycleContent,
};
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyOutcome,
};
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    scripted_facts,
};
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{fixture, remove};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::ffi::OsString;
use std::path::PathBuf;
use std::rc::Rc;

/// Missing and extra final LF bytes are corrected;
///  empty,
///  NUL-holding,
///  non-UTF-8 and
/// canonical bytes are left alone;
///  interior bytes are never touched.
#[test]
fn the_rule_requires_exactly_one_final_line_feed() {
    let unchanged: [&[u8]; 7] = [
        b"",
        b"a\n",
        b"\n",
        b"nul\0inside",
        b"\xff not utf-8",
        b"crlf\r\n",
        b"crlf twice\r\n\r\n",
    ];
    for bytes in unchanged {
        assert_eq!(normalized_final_newline(bytes), None, "{bytes:?}");
    }
    let changed: [(&[u8], &[u8]); 7] = [
        (b"a", b"a\n"),
        (b"a\n\n\n", b"a\n"),
        (b"\n\n", b"\n"),
        (b"a\nb\n\n", b"a\nb\n"),
        (b"carriage\n\r", b"carriage\n\r\n"),
        (
            "multibyte \u{e9}".as_bytes(),
            "multibyte \u{e9}\n".as_bytes(),
        ),
        (b"x", b"x\n"),
    ];
    for (bytes, expected) in changed {
        assert_eq!(
            normalized_final_newline(bytes),
            Some(expected.to_vec()),
            "{bytes:?}"
        );
    }
}

/// The preserved path families,
///  each with its depth condition and a near miss.
#[test]
fn preserved_paths_keep_their_bytes() {
    for path in [
        "dist/final/node/index.mjs",
        "pkg/dist/final/node/index.mjs",
        "pkg/dist/final/node/deeper/chunk.mjs",
        "bundle/node/index.mjs",
        "pkg/bundle/node/index.mjs",
    ] {
        assert!(is_final_newline_excluded(path.as_bytes()), "{path}");
    }
    for path in [
        // Seed and fixture directories are exempt through their `-text` attribute,
        //  never through their path, so no package path is excluded here.
        "package/forbidden-strings/cli.fuzz/seed/case",
        "package/forbidden-strings/core.fuzz/seed/case",
        "package/test-fixture/toml-edit/src/case.toml",
        "package/jsonc-edit/core-rust.fuzz/seed/fuzz_depth_envelope/boundary-512",
        "dist/final/node",
        "pkg/dist/final/node",
        "dist/final/nodes/index.mjs",
        "dist/finals/node/index.mjs",
        "dists/final/node/index.mjs",
        "bundle/node",
        "pkg/bundle/nodes/index.mjs",
        "bundles/node/index.mjs",
        "plain.txt",
    ] {
        assert!(!is_final_newline_excluded(path.as_bytes()), "{path}");
    }
}

/// The finding of `lifecycle` about the file at `path`,
///  offering a fix or not,
///  whose answer about a commit is the one `lifecycle` gives.
fn finding_with(
    lifecycle: &LifecycleContent,
    path: &str,
    fix_available: bool,
) -> PolicyFinding {
    return PolicyFinding {
        code: FINAL_NEWLINE_CODE,
        message: String::from(FINAL_NEWLINE_MESSAGE),
        path: Some(EventPath::from_git_bytes(path.as_bytes())),
        location: None,
        fix_available,
        commit_correction: Some(super::commit_correction(lifecycle)),
    };
}

/// The finding of `lifecycle` about the file at `path` of a lifecycle that does not correct.
fn finding(
    lifecycle: &LifecycleContent,
    path: &str,
) -> PolicyFinding {
    return finding_with(lifecycle, path, false);
}

/// The correction of the file at `path` from `before` to `after`.
fn correction(
    path: &str,
    mode: CandidateMode,
    before: &[u8],
    after: &[u8],
) -> Correction {
    return Correction {
        path: path.as_bytes().to_vec(),
        mode,
        before: Rc::from(before),
        after: Rc::from(after),
    };
}

/// What:
///  A path whose name holds a newline and a quote is judged and corrected like any other,
///  and the finding names it by the name's own text.
/// Why:
///  The pass reads bytes by object name and names files by pathname,
///  so a name holding a quote or a newline must reach neither the request stream nor another file's finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const quoted = 'quote"name.txt'; const broken = 'new\nline.txt'; expect(finding.path.text).toBe(quoted);
/// ```
#[test]
fn a_path_whose_name_holds_a_newline_and_a_quote_is_judged_and_corrected() {
    let root: PathBuf = fixture("final-newline-odd-names");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let canonical: &str = "canonical.txt";
    let quoted: &str = "quote\"name.txt";
    let broken: &str = "new\nline.txt";
    std::fs::write(repo.join(canonical), b"fine\n").expect("canonical");
    std::fs::write(repo.join(quoted), b"no newline").expect("quoted name");
    std::fs::write(repo.join(broken), b"no newline").expect("newline in the name");
    let mut facts: ScriptedFacts = scripted_facts();
    facts.candidates_repository = Some(repo.clone());
    let lifecycle: LifecycleContent =
        LifecycleContent::Requested(CandidateRequest::Add(vec![OsString::from("--all")]));
    let mut content: ContentState = ContentState::new();
    // Git's byte order puts `new\nline.txt` before `quote"name.txt`.
    assert_eq!(
        check_final_newline(
            &mut content,
            &lifecycle,
            &mut facts,
            Trigger::DirectFix,
            false
        ),
        PolicyOutcome::Findings(vec![
            finding_with(&lifecycle, broken, true),
            finding_with(&lifecycle, quoted, true),
        ])
    );
    assert_eq!(
        content.take_proposals(),
        vec![
            correction(
                broken,
                CandidateMode::Regular,
                b"no newline",
                b"no newline\n"
            ),
            correction(
                quoted,
                CandidateMode::Regular,
                b"no newline",
                b"no newline\n"
            ),
        ]
    );
    // Each finding names its own file by that file's own text: a quote or a newline in a name is no separator.
    let quoted_event: String = String::from(
        finding_with(&lifecycle, quoted, true)
            .path
            .expect("a pathname")
            .text(),
    );
    assert_eq!(quoted_event, quoted);
    let broken_event: String = String::from(
        finding_with(&lifecycle, broken, true)
            .path
            .expect("a pathname")
            .text(),
    );
    assert_eq!(broken_event, broken);
    remove(root.as_path());
}

/// The check reports every regular or executable candidate whose bytes are not canonical,
/// in candidate order,
///  and nothing else.
#[test]
fn the_check_reports_each_noncanonical_text_file() {
    let root: PathBuf = fixture("final-newline-check");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("deleted.txt"), b"committed\n").expect("committed");
    git(repo.as_path(), &["add", "deleted.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    std::fs::remove_file(repo.join("deleted.txt")).expect("delete");
    std::fs::write(repo.join("b-missing.txt"), b"missing").expect("missing");
    std::fs::write(repo.join("a-extra.txt"), b"extra\n\n").expect("extra");
    std::fs::write(repo.join("canonical.txt"), b"fine\n").expect("canonical");
    std::fs::write(repo.join("empty.txt"), b"").expect("empty");
    std::fs::write(repo.join("binary.bin"), b"\0binary").expect("binary");
    std::os::unix::fs::symlink("no-newline-target", repo.join("link")).expect("link");
    std::fs::create_dir_all(repo.join("pkg/dist/final/node")).expect("bundle directory");
    std::fs::write(repo.join("pkg/dist/final/node/index.mjs"), b"bundle").expect("bundle");
    let script: PathBuf = repo.join("script.sh");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(script.as_path(), b"#!/bin/sh");
    let mut facts: ScriptedFacts = scripted_facts();
    facts.candidates_repository = Some(repo.clone());
    let lifecycle: LifecycleContent =
        LifecycleContent::Requested(CandidateRequest::Add(vec![OsString::from("--all")]));
    let mut content: ContentState = ContentState::new();
    assert_eq!(
        check_final_newline(
            &mut content,
            &lifecycle,
            &mut facts,
            Trigger::PreForward,
            false
        ),
        PolicyOutcome::Findings(vec![
            finding(&lifecycle, "a-extra.txt"),
            finding(&lifecycle, "b-missing.txt"),
            finding(&lifecycle, "script.sh"),
        ])
    );
    // A check proposes nothing; only a direct fix offers and proposes each correction.
    assert_eq!(
        check_final_newline(
            &mut content,
            &lifecycle,
            &mut facts,
            Trigger::DirectCheck,
            false
        ),
        PolicyOutcome::Findings(vec![
            finding(&lifecycle, "a-extra.txt"),
            finding(&lifecycle, "b-missing.txt"),
            finding(&lifecycle, "script.sh"),
        ])
    );
    assert_eq!(content.take_proposals(), Vec::<Correction>::new());
    assert_eq!(
        check_final_newline(
            &mut content,
            &lifecycle,
            &mut facts,
            Trigger::DirectFix,
            false
        ),
        PolicyOutcome::Findings(vec![
            finding_with(&lifecycle, "a-extra.txt", true),
            finding_with(&lifecycle, "b-missing.txt", true),
            finding_with(&lifecycle, "script.sh", true),
        ])
    );
    assert_eq!(
        content.take_proposals(),
        vec![
            correction(
                "a-extra.txt",
                CandidateMode::Regular,
                b"extra\n\n",
                b"extra\n"
            ),
            correction(
                "b-missing.txt",
                CandidateMode::Regular,
                b"missing",
                b"missing\n"
            ),
            correction(
                "script.sh",
                CandidateMode::Executable,
                b"#!/bin/sh",
                b"#!/bin/sh\n"
            ),
        ]
    );
    // Without candidates there is nothing to report and nothing is prepared.
    let mut idle: ScriptedFacts = scripted_facts();
    assert_eq!(
        check_final_newline(
            &mut ContentState::new(),
            &LifecycleContent::None,
            &mut idle,
            Trigger::DirectFix,
            false
        ),
        PolicyOutcome::Findings(Vec::new())
    );
    assert_eq!(idle.asked, Vec::<String>::new());
    // Candidates that cannot be prepared fail the policy.
    assert_eq!(
        check_final_newline(
            &mut ContentState::new(),
            &lifecycle,
            &mut scripted_facts(),
            Trigger::DirectCheck,
            false
        ),
        PolicyOutcome::Failed {
            code: EngineFailureCode::ContentUnavailable,
            message: String::from("the scripted facts prepare no candidates"),
            path: None,
        }
    );
    // A candidate whose bytes vanished fails the policy instead of being skipped.
    let mut unreadable_facts: ScriptedFacts = scripted_facts();
    unreadable_facts.candidates_repository = Some(repo.clone());
    let only: LifecycleContent =
        LifecycleContent::Requested(CandidateRequest::Add(vec![OsString::from("b-missing.txt")]));
    let mut unreadable: ContentState = ContentState::new();
    let listed: std::rc::Rc<crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::CandidateVersion> = unreadable
        .version(&only, &mut unreadable_facts)
        .expect("listed")
        .expect("candidates");
    let object: String = listed.candidates()[0]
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
    match check_final_newline(
        &mut unreadable,
        &only,
        &mut unreadable_facts,
        Trigger::PreForward,
        false,
    ) {
        PolicyOutcome::Failed {
            code,
            ..
        } => {
            assert_eq!(code, EngineFailureCode::ContentUnavailable);
        }
        other => panic!("expected a failure, got {other:?}"),
    }
    remove(root.as_path());
}
