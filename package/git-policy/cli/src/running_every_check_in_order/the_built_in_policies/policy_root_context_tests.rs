//! What:
//!  Controls for the root-context check over real candidates.
//! Why:
//!  Only a top-level `CONTEXT.md` that enters the index is forbidden;
//!  a nested one and a removal must pass,
//!  and unreadable candidates must fail rather than pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(await check(['CONTEXT.md'])).toEqual([{ code: 'root-context-forbidden', path: 'CONTEXT.md' }]);
//! ```
#![cfg(unix)]

/// Import the module under test.
use super::{
    ROOT_CONTEXT_CODE,
    ROOT_CONTEXT_MESSAGE,
    check_root_context,
};
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
/// The event form of a pathname.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    LifecycleContent,
};
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyOutcome,
};
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    scripted_facts,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The check's outcome for `git add` with these arguments in `repo`.
fn add_outcome(
    repo: &Path,
    values: &[&str],
) -> PolicyOutcome {
    let mut facts: ScriptedFacts = scripted_facts();
    facts.candidates_repository = Some(repo.to_path_buf());
    let mut region: Vec<OsString> = Vec::new();
    for value in values {
        region.push(OsString::from(value));
    }
    return check_root_context(
        &mut ContentState::new(),
        &LifecycleContent::Requested(CandidateRequest::Add(region)),
        &mut facts,
    );
}

/// A top-level `CONTEXT.md` that is added or changed is one finding;
///  a nested one,
///  a removal and other files are not.
#[test]
fn only_a_top_level_context_file_entering_the_index_is_forbidden() {
    let root: PathBuf = fixture("root-context");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let forbidden: PolicyOutcome = PolicyOutcome::Findings(vec![PolicyFinding {
        code: ROOT_CONTEXT_CODE,
        message: String::from(ROOT_CONTEXT_MESSAGE),
        path: Some(EventPath::from_git_bytes("CONTEXT.md".as_bytes())),
        location: None,
        fix_available: false,
        commit_correction: None,
    }]);
    let nothing: PolicyOutcome = PolicyOutcome::Findings(Vec::new());
    std::fs::write(repo.join("CONTEXT.md"), b"context\n").expect("context");
    std::fs::create_dir(repo.join("nested")).expect("nested");
    std::fs::write(repo.join("nested/CONTEXT.md"), b"nested\n").expect("nested context");
    std::fs::write(repo.join("other.md"), b"other\n").expect("other");
    assert_eq!(add_outcome(repo.as_path(), &["CONTEXT.md"]), forbidden);
    assert_eq!(
        add_outcome(repo.as_path(), &["other.md", "CONTEXT.md"]),
        forbidden
    );
    assert_eq!(add_outcome(repo.as_path(), &["nested/CONTEXT.md"]), nothing);
    assert_eq!(add_outcome(repo.as_path(), &["other.md"]), nothing);
    // Committed, then changed: still forbidden. Removed: allowed.
    git(repo.as_path(), &["add", "CONTEXT.md"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=context"]);
    std::fs::write(repo.join("CONTEXT.md"), b"changed\n").expect("change");
    assert_eq!(add_outcome(repo.as_path(), &["CONTEXT.md"]), forbidden);
    std::fs::remove_file(repo.join("CONTEXT.md")).expect("remove");
    assert_eq!(add_outcome(repo.as_path(), &["CONTEXT.md"]), nothing);
    // Without candidates nothing is prepared; unpreparable candidates fail the policy.
    let mut idle: ScriptedFacts = scripted_facts();
    assert_eq!(
        check_root_context(&mut ContentState::new(), &LifecycleContent::None, &mut idle),
        nothing
    );
    assert_eq!(idle.asked, Vec::<String>::new());
    assert_eq!(
        check_root_context(
            &mut ContentState::new(),
            &LifecycleContent::Requested(CandidateRequest::Add(Vec::new())),
            &mut scripted_facts()
        ),
        PolicyOutcome::Failed {
            code: EngineFailureCode::ContentUnavailable,
            message: String::from("the scripted facts prepare no candidates"),
            path: None,
        }
    );
    remove(root.as_path());
}
