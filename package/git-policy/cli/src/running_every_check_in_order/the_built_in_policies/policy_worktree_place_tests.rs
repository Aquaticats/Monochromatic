//! What:
//!  Controls for the worktree-place check over real paths and scripted facts:
//!  every add form,
//!  `-C`,
//!  a path through a link,
//!  `move`,
//!  a destination the wrapper cannot read,
//!  and the refusal words.
//! Why:
//!  The policy's promise covers every add and move through the wrapper,
//!  and a destination reached through a link or written after `-C` must be judged as Git would record it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(checkWorktreePlace(facts, options, ['worktree', 'add', '/outside/topic'], repo)).toMatchObject({ code: 'outside-the-place' });
//! ```
#![cfg(unix)]

use super::{
    WORKTREE_PLACE_CODE,
    WORKTREE_PLACE_UNREADABLE_CODE,
    check_worktree_place,
};
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    linked_worktree,
    main_worktree,
    scripted_facts,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::{
    PolicyConfig,
    WorktreePlaceOptions,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::ffi::OsString;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};

/// The place this repository configures.
const PLACE: &str = ".claude/worktrees";

/// Arguments as the check receives them.
fn words(values: &[&str]) -> Vec<OsString> {
    return values.iter().map(OsString::from).collect();
}

/// The check's outcome over a main checkout at `repo`,
///  started in `start`.
fn check_from(
    repo: &Path,
    start: &Path,
    values: &[&str],
) -> PolicyOutcome {
    let mut facts: ScriptedFacts = scripted_facts();
    facts.location = Ok(main_worktree(
        repo.to_str().expect("a UTF-8 fixture path"),
        "",
    ));
    let options: WorktreePlaceOptions = WorktreePlaceOptions {
        place: String::from(PLACE),
    };
    return check_worktree_place(&mut facts, &options, words(values).as_slice(), Some(start));
}

/// The check's outcome over a main checkout at `repo`,
///  started at its top level.
fn check(
    repo: &Path,
    values: &[&str],
) -> PolicyOutcome {
    return check_from(repo, repo, values);
}

/// The one finding of a refused outcome,
/// as its code and message.
fn refused(outcome: PolicyOutcome) -> (&'static str, String) {
    let PolicyOutcome::Findings(findings) = outcome else {
        panic!("the check must report findings, not a failure: {outcome:?}");
    };
    assert_eq!(findings.len(), 1, "{findings:?}");
    return (findings[0].code, findings[0].message.clone());
}

/// A command the check leaves clean.
fn clean(outcome: PolicyOutcome) {
    assert_eq!(
        outcome,
        PolicyOutcome::Findings(Vec::new()),
        "the command must pass"
    );
}

/// Plain adds outside the place are refused,
/// and the finding names the refused place,
/// the expected place,
/// the accepted command and the opt-out.
#[test]
fn an_add_outside_the_place_is_refused_with_the_three_names() {
    let root: PathBuf = fixture("worktree-place-outside");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let place: PathBuf = repo.join(PLACE);
    let outside: PathBuf = root.join("outside/topic");
    let (code, message): (&str, String) = refused(check(
        repo.as_path(),
        &["worktree", "add", outside.to_str().expect("path")],
    ));
    assert_eq!(code, WORKTREE_PLACE_CODE);
    assert!(
        message.contains(outside.display().to_string().as_str()),
        "{message}"
    );
    assert!(
        message.contains(place.display().to_string().as_str()),
        "{message}"
    );
    assert!(
        message.contains(format!("git worktree add {}", place.join("topic").display()).as_str()),
        "the accepted command: {message}"
    );
    assert!(message.contains("--no-enforce-worktree-place"), "{message}");
    assert!(
        message.contains("Nothing was created, no branch was made"),
        "{message}"
    );
    remove(root.as_path());
}

/// Every add form is judged:
/// with and without `-b` or `-B`,
/// `--orphan`,
/// `-f`,
/// `--detach`,
/// and options after the path.
#[test]
fn every_add_form_outside_the_place_is_refused() {
    let root: PathBuf = fixture("worktree-place-forms");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let outside: PathBuf = root.join("outside");
    let shown: String = outside.display().to_string();
    for values in [
        vec!["worktree", "add", shown.as_str()],
        vec!["worktree", "add", "-b", "topic", shown.as_str()],
        vec!["worktree", "add", "-B", "topic", shown.as_str()],
        vec!["worktree", "add", "--orphan", "-b", "topic", shown.as_str()],
        vec!["worktree", "add", "-f", shown.as_str()],
        vec!["worktree", "add", "--force", "-d", shown.as_str()],
        vec!["worktree", "add", "--detach", shown.as_str()],
        vec![
            "worktree",
            "add",
            "--no-checkout",
            "-b",
            "topic",
            shown.as_str(),
        ],
        vec!["worktree", "add", "-q", "--lock", shown.as_str()],
        vec!["worktree", "add", shown.as_str(), "-b", "topic"],
        vec!["worktree", "add", "--reason", "because", shown.as_str()],
        vec!["worktree", "add", "--", shown.as_str()],
    ] {
        let (code, _) = refused(check(repo.as_path(), values.as_slice()));
        assert_eq!(code, WORKTREE_PLACE_CODE, "{values:?}");
    }
    remove(root.as_path());
}

/// An add under the place passes,
/// including a destination whose parent folders do not exist yet.
#[test]
fn an_add_under_the_place_passes() {
    let root: PathBuf = fixture("worktree-place-inside");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let destination: PathBuf = repo.join(PLACE).join("topic");
    clean(check(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "-b",
            "topic",
            destination.to_str().expect("path"),
        ],
    ));
    remove(root.as_path());
}

/// `-C` moves the starting directory the destination is read against.
#[test]
fn a_directory_change_moves_the_destination_base() {
    let root: PathBuf = fixture("worktree-place-c");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let outside: PathBuf = root.join("outside/topic");
    let inside: PathBuf = repo.join(PLACE).join("topic");
    // Relative destination from the repository under -C.
    clean(check(
        repo.as_path(),
        &[
            "-C",
            repo.to_str().expect("path"),
            "worktree",
            "add",
            inside
                .strip_prefix(repo.as_path())
                .expect("relative")
                .to_str()
                .expect("path"),
        ],
    ));
    // A subfolder of the repository as the start, moved up by -C, with a relative destination inside the place.
    let sub: PathBuf = repo.join("sub");
    std::fs::create_dir(&sub).expect("subfolder");
    clean(check_from(
        repo.as_path(),
        sub.as_path(),
        &["-C", "..", "worktree", "add", ".claude/worktrees/topic"],
    ));
    // From the same subfolder with -C up, a relative destination outside the place.
    let (code, _) = refused(check_from(
        repo.as_path(),
        sub.as_path(),
        &["-C", "..", "worktree", "add", "../outside/topic"],
    ));
    assert_eq!(code, WORKTREE_PLACE_CODE);
    assert!(outside.starts_with(root.as_path()));
    remove(root.as_path());
}

/// A destination reached through a symbolic link resolves to the folder the link names:
/// a link outside the repository makes the destination outside,
/// and a link to the repository makes it inside.
#[test]
fn a_destination_through_a_link_is_judged_by_the_folder_git_records() {
    let root: PathBuf = fixture("worktree-place-link");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let outside: PathBuf = root.join("outside");
    std::fs::create_dir(&outside).expect("outside folder");
    symlink(outside.as_path(), repo.join("to-outside")).expect("link outside");
    symlink(repo.as_path(), root.join("to-repo")).expect("link to repo");
    // Parent link outside the place.
    let (outside_code, outside_message): (&str, String) = refused(check(
        repo.as_path(),
        &["worktree", "add", "to-outside/topic"],
    ));
    assert_eq!(outside_code, WORKTREE_PLACE_CODE);
    assert!(
        outside_message.contains(outside.join("topic").display().to_string().as_str()),
        "{outside_message}"
    );
    // Parent link to the repository, destination under the place.
    clean(check_from(
        repo.as_path(),
        root.as_path(),
        &[
            "-C",
            "to-repo",
            "worktree",
            "add",
            ".claude/worktrees/topic",
        ],
    ));
    // A -C through a link to the repository with a relative destination outside.
    let (relative_code, _) = refused(check_from(
        repo.as_path(),
        root.as_path(),
        &["-C", "to-repo", "worktree", "add", "../outside/topic"],
    ));
    assert_eq!(relative_code, WORKTREE_PLACE_CODE);
    // A final destination that is itself a symbolic link cannot be read.
    let place: PathBuf = repo.join(PLACE);
    std::fs::create_dir_all(place.as_path()).expect("place");
    symlink(outside.as_path(), place.join("linked-topic")).expect("destination link");
    let (link_code, link_message) = refused(check(
        repo.as_path(),
        &["worktree", "add", ".claude/worktrees/linked-topic"],
    ));
    assert_eq!(link_code, WORKTREE_PLACE_UNREADABLE_CODE);
    assert!(link_message.contains("symbolic link"), "{link_message}");
    remove(root.as_path());
}

/// A destination whose missing part carries `..`,
/// or a global option the wrapper does not read,
/// is refused as unreadable with its reason.
#[test]
fn an_unreadable_destination_is_refused_with_the_reason() {
    let root: PathBuf = fixture("worktree-place-unreadable");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let (dotdot_code, dotdot_message): (&str, String) = refused(check(
        repo.as_path(),
        &["worktree", "add", ".claude/worktrees/missing/../topic"],
    ));
    assert_eq!(dotdot_code, WORKTREE_PLACE_UNREADABLE_CODE);
    assert!(
        dotdot_message.contains("`..` component"),
        "{dotdot_message}"
    );
    let (global_code, global_message) = refused(check(
        repo.as_path(),
        &[
            "--unknown-global",
            "worktree",
            "add",
            ".claude/worktrees/topic",
        ],
    ));
    assert_eq!(global_code, WORKTREE_PLACE_UNREADABLE_CODE);
    assert!(global_message.contains("global option"), "{global_message}");
    let (unknown_code, unknown_message) = refused(check(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--unknown-option",
            ".claude/worktrees/topic",
        ],
    ));
    assert_eq!(unknown_code, WORKTREE_PLACE_UNREADABLE_CODE);
    assert!(
        unknown_message.contains("not a form this wrapper reads"),
        "{unknown_message}"
    );
    // A destination with no starting directory is unreadable too.
    let mut start_facts: ScriptedFacts = scripted_facts();
    start_facts.location = Ok(main_worktree(repo.to_str().expect("path"), ""));
    let options: WorktreePlaceOptions = WorktreePlaceOptions {
        place: String::from(PLACE),
    };
    let outcome: PolicyOutcome = check_worktree_place(
        &mut start_facts,
        &options,
        words(&["worktree", "add", ".claude/worktrees/topic"]).as_slice(),
        None,
    );
    let (start_code, start_message) = refused(outcome);
    assert_eq!(start_code, WORKTREE_PLACE_UNREADABLE_CODE);
    assert!(
        start_message.contains("started in could not be read"),
        "{start_message}"
    );
    remove(root.as_path());
}

/// `git worktree move` to a destination outside the place is refused,
/// and a move whose destination is under the place passes.
#[test]
fn a_move_is_judged_by_its_destination() {
    let root: PathBuf = fixture("worktree-place-move");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let old: PathBuf = root.join("old-place");
    let outside: PathBuf = root.join("outside/topic");
    let inside: PathBuf = repo.join(PLACE).join("topic");
    let (code, message): (&str, String) = refused(check(
        repo.as_path(),
        &[
            "worktree",
            "move",
            old.to_str().expect("path"),
            outside.to_str().expect("path"),
        ],
    ));
    assert_eq!(code, WORKTREE_PLACE_CODE);
    assert!(message.contains("Nothing was moved"), "{message}");
    assert!(
        message
            .contains(format!("git worktree move {} {}", old.display(), inside.display()).as_str()),
        "{message}"
    );
    assert!(message.contains("--no-enforce-worktree-place"), "{message}");
    clean(check(
        repo.as_path(),
        &[
            "worktree",
            "move",
            old.to_str().expect("path"),
            inside.to_str().expect("path"),
        ],
    ));
    // Moving a worktree that stands outside into the place is allowed.
    clean(check(
        repo.as_path(),
        &[
            "worktree",
            "move",
            "--force",
            outside.to_str().expect("path"),
            inside.to_str().expect("path"),
        ],
    ));
    remove(root.as_path());
}

/// A linked worktree reads its own settings,
/// while the place stays relative to the repository's main checkout.
#[test]
fn a_linked_worktree_measures_against_the_main_checkouts_place() {
    let root: PathBuf = fixture("worktree-place-linked");
    let main: PathBuf = repository(root.as_path(), "repo");
    let linked: PathBuf = root.join("linked");
    let mut facts: ScriptedFacts = scripted_facts();
    facts.location = Ok(linked_worktree(
        main.to_str().expect("path"),
        linked.to_str().expect("path"),
    ));
    facts.main_worktree = Ok(main.clone());
    let options: WorktreePlaceOptions = WorktreePlaceOptions {
        place: String::from(PLACE),
    };
    let inside: PathBuf = main.join(PLACE).join("topic");
    clean(check_worktree_place(
        &mut facts,
        &options,
        words(&["worktree", "add", inside.to_str().expect("path")]).as_slice(),
        Some(linked.as_path()),
    ));
    assert!(facts.asked.contains(&String::from("main-worktree")));
    // A worktree outside the main checkout's place is refused from the linked worktree too.
    let outside: PathBuf = root.join("outside");
    let mut outside_facts: ScriptedFacts = scripted_facts();
    outside_facts.location = Ok(linked_worktree(
        main.to_str().expect("path"),
        linked.to_str().expect("path"),
    ));
    outside_facts.main_worktree = Ok(main.clone());
    let (linked_code, _) = refused(check_worktree_place(
        &mut outside_facts,
        &options,
        words(&["worktree", "add", outside.to_str().expect("path")]).as_slice(),
        Some(linked.as_path()),
    ));
    assert_eq!(linked_code, WORKTREE_PLACE_CODE);
    remove(root.as_path());
}

/// An add inside the linked worktree the command runs in is refused even when that worktree lies under the
/// main checkout's place,
/// and its line names where worktrees belong,
/// the accepted command and the flag.
#[test]
fn an_add_inside_the_linked_worktree_is_refused_with_its_own_code() {
    let root: PathBuf = fixture("worktree-place-inside-linked");
    let main: PathBuf = repository(root.as_path(), "repo");
    let linked: PathBuf = main.join(PLACE).join("linked");
    std::fs::create_dir_all(linked.as_path()).expect("the linked worktree folder");
    let destination: PathBuf = linked.join(".claude/worktrees/nested");
    let mut facts: ScriptedFacts = scripted_facts();
    facts.location = Ok(linked_worktree(
        main.to_str().expect("path"),
        linked.to_str().expect("path"),
    ));
    facts.main_worktree = Ok(main.clone());
    let options: WorktreePlaceOptions = WorktreePlaceOptions {
        place: String::from(PLACE),
    };
    let (code, message) = refused(check_worktree_place(
        &mut facts,
        &options,
        words(&["worktree", "add", destination.to_str().expect("path")]).as_slice(),
        Some(linked.as_path()),
    ));
    assert_eq!(
        code,
        crate::running_every_check_in_order::the_built_in_policies::policy_worktree_place::WORKTREE_PLACE_INSIDE_LINKED_CODE
    );
    assert!(message.contains("worktrees belong under"), "{message}");
    assert!(message.contains("--no-enforce-worktree-place"), "{message}");
    assert!(message.contains("git worktree add"), "{message}");
    assert!(
        message.contains("Nothing was created, no branch was made"),
        "{message}"
    );
    remove(root.as_path());
}

/// A repository that does not list the policy keeps its unlisted severity,
/// and the registry accepts the policy's name and options.
#[test]
fn the_policy_is_optional_and_its_options_carry_the_place() {
    let defaults: PolicyConfig = PolicyConfig::defaults();
    assert_eq!(
        defaults.setting(PolicyId::WorktreePlace).severity,
        crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::Severity::Off
    );
    assert_eq!(defaults.worktree_place.place, PLACE);
}
