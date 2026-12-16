//! What:
//!  Each shipped policy's outcome from scripted facts,
//!  and which facts it asked for.
//! Why:
//!  A check that asks Git for nothing must start no process;
//!  a check whose fact could not be read must fail,
//!  not pass;
//!  and a content policy must never look clean where candidates exist but cannot be read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(await checks.check('require-root', 'pre-forward')).toEqual({ kind: 'findings', findings: [] });
//! ```

/// The adapter under test,
///  the engine types it returns and the scripted facts.
use super::{
    ShippedChecks,
    shipped_checks,
};
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
use crate::running_the_real_git_program::what_clean_deletes_and_which_config_file_is_read_or_written::command_clean::UNREADABLE_CLEAN_DELETION;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::os_arguments;
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::StagedSelection;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rejection_texts_of_the_linked_worktree_rule::{exemption_notice, main_worktree_message, outside_worktree_message, repository_stash_message};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_dirty_refusal::dirty_worktree_message;
/// Whether a command writes the remote settings every worktree shares,
///  and the text its refusal prints.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_shared_remote::{
    SHARED_REMOTE_SETTINGS_CODE,
    SharedRemoteWrite,
};
/// The two rules that say which forms ask the work no status names:
///  the marks a form writes over,
///  and the recursion into submodules.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_submodules_a_form_recurses_into::{
    RecursionIntoSubmodules,
    recursion_into_submodules,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_worktree_the_marks_the_index_hides::marks_the_form_writes_over;
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::{
    ToolCacheDirectory,
    default_allowed_worktree_dirs,
};
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyChecks,
    PolicyFinding,
    PolicyOutcome,
};
use crate::running_every_check_in_order::the_built_in_policies::policy_linked_worktree_the_places_it_judged::dirty_worktree;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    linked_worktree,
    main_worktree,
    outside_worktree,
    scripted_facts,
};
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;

/// What:
///  The dirty refusal of one scripted location,
///  built the way the check builds it.
/// Why:
///  The text names the Git directory and the worktree the refusal judged,
///  so an expectation written with fixed paths would stop agreeing with the location a row scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dirtyRefusalAt = (command, location) => dirtyWorktreeMessage(dirtyWorktree(command, location));
/// ```
fn dirty_refusal_at(
    command: GuardedCommand,
    location: &RepositoryLocation,
) -> String {
    return dirty_worktree_message(
        dirty_worktree(command, location).expect("a scripted worktree names both of its places"),
    );
}
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_shared_remote_messages::shared_remote_settings_message;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The shipped checks over a command,
///  the given facts and no candidates.
fn checks(
    values: &[&str],
    facts: ScriptedFacts,
) -> ShippedChecks<ScriptedFacts> {
    return shipped_checks(
        facts,
        os_arguments(values),
        LifecycleContent::None,
        Vec::<ToolCacheDirectory>::new(),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
}

/// Run one pre-forward check and return its outcome with the facts it asked for.
fn pre_forward(
    policy: PolicyId,
    values: &[&str],
    facts: ScriptedFacts,
) -> (PolicyOutcome, Vec<String>) {
    let mut shipped: ShippedChecks<ScriptedFacts> = checks(values, facts);
    let outcome: PolicyOutcome = shipped.check(policy, Trigger::PreForward);
    return (outcome, shipped.facts.asked);
}

/// The outcome "nothing found".
fn clean() -> PolicyOutcome {
    return PolicyOutcome::Findings(Vec::<PolicyFinding>::new());
}

/// The outcome "one finding with this code and message".
fn one(
    code: &'static str,
    message: &str,
) -> PolicyOutcome {
    return PolicyOutcome::Findings(vec![PolicyFinding {
        code,
        message: String::from(message),
        path: None,
        location: None,
        fix_available: false,
        commit_correction: None,
    }]);
}

/// Facts whose location is the given one.
fn located(
    location: crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation
) -> ScriptedFacts {
    let mut facts: ScriptedFacts = scripted_facts();
    facts.location = Ok(location);
    return facts;
}

/// Facts whose location could not be read.
fn unlocatable() -> ScriptedFacts {
    let mut facts: ScriptedFacts = scripted_facts();
    facts.location = Err(String::from("git could not be asked"));
    return facts;
}

/// The location is asked for once.
fn location_only() -> Vec<String> {
    return vec![String::from("location")];
}

/// The facts asked for,
/// in order.
fn asked(names: &[&str]) -> Vec<String> {
    return names
        .iter()
        .map(|name| {
            return String::from(*name);
        })
        .collect();
}

/// Facts that answer the dirtiness question as given,
/// in the given location.
fn dirty_in(
    location: crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation,
    dirty: bool,
) -> ScriptedFacts {
    let mut facts: ScriptedFacts = located(location);
    facts.dirty = Ok(dirty);
    return facts;
}

/// require-root:
///  exempt commands ask nothing;
///  other commands pass at the top level and outside a worktree.
#[test]
fn require_root_passes_exempt_commands_and_the_top_level() {
    for values in [
        vec![],
        vec!["--version"],
        vec!["help"],
        vec!["init"],
        vec!["clone", "url"],
        vec!["config", "--global", "user.name", "x"],
        vec!["config", "list"],
    ] {
        assert_eq!(
            pre_forward(PolicyId::RequireRoot, values.as_slice(), unlocatable()),
            (clean(), Vec::<String>::new()),
            "{values:?}"
        );
    }
    for location in [
        main_worktree("/r", ""),
        linked_worktree("/r", "/w"),
        outside_worktree(),
    ] {
        assert_eq!(
            pre_forward(PolicyId::RequireRoot, &["status"], located(location)),
            (clean(), location_only())
        );
    }
}

/// require-root:
///  below the top level the finding names the root and the directory Git reported.
#[test]
fn require_root_rejects_a_directory_below_the_top_level() {
    assert_eq!(
        pre_forward(
            PolicyId::RequireRoot,
            &["status"],
            located(main_worktree("/r", "sub/dir/"))
        ),
        (
            one(
                "not-at-root",
                "monochromatic-git-policy-cli: not at the root of the git repository. Repo root is /r but effective cwd \
                 is /r/sub/dir. This rule exists because agents and humans frequently forget which directory they are in. Tip: cd to /r or pass -C /r before the subcommand."
            ),
            location_only()
        )
    );
    // A repository-local `git config` is not exempt.
    let (outcome, _) = pre_forward(
        PolicyId::RequireRoot,
        &["config", "user.name", "x"],
        located(main_worktree("/r", "a/")),
    );
    assert!(matches!(outcome, PolicyOutcome::Findings(found) if found.len() == 1));
    assert_eq!(
        pre_forward(PolicyId::RequireRoot, &["status"], unlocatable()),
        (
            PolicyOutcome::Failed {
                code: EngineFailureCode::ContentUnavailable,
                message: String::from("git could not be asked"),
                path: None,
            },
            location_only()
        )
    );
}

/// require-root as a direct check has no command to exempt:
///  it always measures.
#[test]
fn require_root_direct_check_always_measures() {
    for values in [vec![], vec!["-C", "dir"]] {
        let mut at_root: ShippedChecks<ScriptedFacts> =
            checks(values.as_slice(), located(main_worktree("/r", "")));
        assert_eq!(
            at_root.check(PolicyId::RequireRoot, Trigger::DirectCheck),
            clean()
        );
        assert_eq!(at_root.facts.asked, location_only());
        let mut below: ShippedChecks<ScriptedFacts> =
            checks(values.as_slice(), located(main_worktree("/r", "sub/")));
        assert!(matches!(
            below.check(PolicyId::RequireRoot, Trigger::DirectCheck),
            PolicyOutcome::Findings(found) if found.len() == 1 && found[0].code == "not-at-root"
        ));
    }
}

/// linked-worktree-only:
///  harmless commands ask nothing;
///  guarded ones are judged by the worktree kind.
#[test]
fn linked_worktree_judges_guarded_commands_by_worktree_kind() {
    for values in [
        vec!["status"],
        vec!["clean", "-n"],
        vec!["reset", "--soft"],
        vec!["stash", "list"],
        vec!["stash", "show"],
        vec!["restore", "--help"],
        vec!["rm", "a.txt"],
        vec!["checkout", "-b", "topic"],
        vec!["merge", "topic"],
    ] {
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                values.as_slice(),
                unlocatable()
            ),
            (clean(), Vec::<String>::new()),
            "{values:?}"
        );
    }
    assert_eq!(
        pre_forward(
            PolicyId::LinkedWorktreeOnly,
            &["reset", "--hard"],
            located(main_worktree("/r", ""))
        ),
        (
            one(
                "linked-worktree-required",
                &main_worktree_message(GuardedCommand::ResetHard)
            ),
            location_only()
        )
    );
    assert_eq!(
        pre_forward(
            PolicyId::LinkedWorktreeOnly,
            &["stash"],
            located(outside_worktree())
        ),
        (
            one(
                "linked-worktree-required",
                &outside_worktree_message(GuardedCommand::Stash)
            ),
            location_only()
        )
    );
    assert_eq!(
        pre_forward(
            PolicyId::LinkedWorktreeOnly,
            &["clean", "-fd"],
            located(linked_worktree("/r", "/w"))
        ),
        (clean(), asked(&["location", "dirty:TrackedAndUntracked"]))
    );
    assert_eq!(
        pre_forward(
            PolicyId::LinkedWorktreeOnly,
            &["clean", "-fd"],
            unlocatable()
        ),
        (
            PolicyOutcome::Failed {
                code: EngineFailureCode::ContentUnavailable,
                message: String::from("git could not be asked"),
                path: None,
            },
            location_only()
        )
    );
}

/// linked-worktree-only:
///  a main worktree whose Git directory lies under an exempt tool cache passes.
#[test]
fn linked_worktree_exempts_an_allowed_tool_cache() {
    let root: PathBuf = fixture("checks-tool-cache");
    let cache: PathBuf = root.join("cache");
    let clone: PathBuf = cache.join("clone");
    std::fs::create_dir_all(clone.join(".git")).expect("cache clone");
    let mut facts: ScriptedFacts = scripted_facts();
    facts.location = Ok(crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation {
        identity: WorktreeIdentity::MainWorktree {
            common_dir: clone.join(".git"),
            git_dir: clone.join(".git"),
            worktree_root: clone,
        },
        prefix: Vec::<u8>::new(),
        common_directory_outside_a_worktree: None,
    });
    let mut exempt: ShippedChecks<ScriptedFacts> = checks(&["reset", "--hard"], facts.clone());
    exempt.allowed_worktree_dirs = vec![ToolCacheDirectory {
        path: cache,
        named_by: "MISE_DATA_DIR",
    }];
    assert_eq!(
        exempt.check(PolicyId::LinkedWorktreeOnly, Trigger::PreForward),
        clean()
    );
    // The same repository without the exemption is an ordinary main worktree.
    let mut guarded: ShippedChecks<ScriptedFacts> = checks(&["reset", "--hard"], facts);
    assert_eq!(
        guarded.check(PolicyId::LinkedWorktreeOnly, Trigger::PreForward),
        one(
            "linked-worktree-required",
            &main_worktree_message(GuardedCommand::ResetHard)
        )
    );
    remove(root.as_path());
}

/// linked-worktree-only:
///  a checkout in a clone a build script made in its own output directory runs,
/// and the same clone anywhere else keeps its guard.
/// Why:
///  Cargo sets `OUT_DIR` for every build script and passes it to what it starts,
/// and a crate that vendors another project clones it there,
///  so the clone is the build step's work and the exemption names that one directory.
#[test]
fn linked_worktree_exempts_a_cargo_build_script_output_directory() {
    let root: PathBuf = fixture("checks-cargo-out-dir");
    let out_dir: PathBuf =
        root.join("cargo-build/aa/0123456789abcd/debug/build/libghostty-vt-sys-1/out");
    let clone: PathBuf = out_dir.join("ghostty-src");
    std::fs::create_dir_all(clone.join(".git")).expect("vendored clone");
    let worktree: &str = clone.to_str().expect("fixture paths are UTF-8");
    let facts: ScriptedFacts = dirty_in(main_worktree(worktree, ""), true);
    let allowed: Vec<ToolCacheDirectory> = default_allowed_worktree_dirs(
        &[(OsString::from("OUT_DIR"), out_dir.as_os_str().to_owned())],
        None,
    );
    let mut exempt: ShippedChecks<ScriptedFacts> = shipped_checks(
        facts.clone(),
        os_arguments(&["checkout", "bebca846"]),
        LifecycleContent::None,
        allowed.clone(),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    assert_eq!(
        exempt.check(PolicyId::LinkedWorktreeOnly, Trigger::PreForward),
        clean()
    );
    assert_eq!(
        exempt.facts.asked,
        location_only(),
        "an exempt repository needs no status"
    );
    // A form that also writes files reaches the exemption's own branch, which names the variable that chose it.
    let mut writing: ShippedChecks<ScriptedFacts> = shipped_checks(
        facts.clone(),
        os_arguments(&["reset", "--hard"]),
        LifecycleContent::None,
        allowed,
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    assert_eq!(
        writing.check(PolicyId::LinkedWorktreeOnly, Trigger::PreForward),
        clean()
    );
    assert_eq!(
        writing.notices,
        vec![exemption_notice("OUT_DIR", out_dir.as_path())]
    );
    // The same clone outside the build script's directory is still refused while it holds changes.
    let mut guarded: ShippedChecks<ScriptedFacts> = checks(&["checkout", "bebca846"], facts);
    assert_eq!(
        guarded.check(PolicyId::LinkedWorktreeOnly, Trigger::PreForward),
        one(
            "linked-worktree-required",
            &dirty_refusal_at(GuardedCommand::CheckoutMove, &main_worktree(worktree, ""))
        )
    );
    remove(root.as_path());
}

/// linked-worktree-only:
///  a repository under the invocation's Cargo build directory is exempt,
/// and the same repository keeps its guard when the variable is unset or names a directory beside it.
/// Why:
///  The owner's answer of 2026-11-11 exempts the Cargo build directory,
///  where a crate that vendors another project keeps that clone (`#3024`),
///  so the exemption covers the build step's tree and nothing a person works in.
#[test]
fn linked_worktree_exempts_a_cargo_build_directory() {
    let root: PathBuf = fixture("checks-cargo-build-dir");
    let build_dir: PathBuf = root.join("cargo-build/aa/0123456789abcd");
    let clone: PathBuf = build_dir.join("debug/build/libghostty-vt-sys-1/out/ghostty-src");
    std::fs::create_dir_all(clone.join(".git")).expect("vendored clone");
    let worktree: &str = clone.to_str().expect("fixture paths are UTF-8");
    let facts: ScriptedFacts = dirty_in(main_worktree(worktree, ""), true);
    // The variable names the build directory: the discard runs, and the notice names the variable that chose it.
    let mut exempt: ShippedChecks<ScriptedFacts> = shipped_checks(
        facts.clone(),
        os_arguments(&["reset", "--hard"]),
        LifecycleContent::None,
        default_allowed_worktree_dirs(
            &[(
                OsString::from("CARGO_TARGET_DIR"),
                build_dir.as_os_str().to_owned(),
            )],
            None,
        ),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    assert_eq!(
        exempt.check(PolicyId::LinkedWorktreeOnly, Trigger::PreForward),
        clean()
    );
    assert_eq!(
        exempt.notices,
        vec![exemption_notice("CARGO_TARGET_DIR", build_dir.as_path())]
    );
    // An unset variable exempts nothing: the same clone is refused while it holds changes.
    let mut unset: ShippedChecks<ScriptedFacts> = shipped_checks(
        facts.clone(),
        os_arguments(&["checkout", "bebca846"]),
        LifecycleContent::None,
        default_allowed_worktree_dirs(&[], None),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    assert_eq!(
        unset.check(PolicyId::LinkedWorktreeOnly, Trigger::PreForward),
        one(
            "linked-worktree-required",
            &dirty_refusal_at(GuardedCommand::CheckoutMove, &main_worktree(worktree, ""))
        )
    );
    // A directory beside the build directory is not exempt.
    let mut beside: ShippedChecks<ScriptedFacts> = shipped_checks(
        facts.clone(),
        os_arguments(&["checkout", "bebca846"]),
        LifecycleContent::None,
        default_allowed_worktree_dirs(
            &[(
                OsString::from("CARGO_TARGET_DIR"),
                root.join("another-build").into_os_string(),
            )],
            None,
        ),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    assert_eq!(
        beside.check(PolicyId::LinkedWorktreeOnly, Trigger::PreForward),
        one(
            "linked-worktree-required",
            &dirty_refusal_at(GuardedCommand::CheckoutMove, &main_worktree(worktree, ""))
        )
    );
    remove(root.as_path());
}

/// branch-worktree-only:
///  explicit creation is rejected without a query;
///  a bare name asks once.
#[test]
fn branch_worktree_rejects_creation_and_guessed_creation() {
    assert_eq!(
        pre_forward(PolicyId::BranchWorktreeOnly, &["status"], scripted_facts()),
        (clean(), Vec::<String>::new())
    );
    assert_eq!(
        pre_forward(
            PolicyId::BranchWorktreeOnly,
            &["switch", "-c", "topic"],
            scripted_facts()
        ),
        (
            one(
                "branch-creation-requires-worktree",
                "monochromatic-git-policy-cli: git switch branch creation is rejected in the current worktree. Use \
                 `git worktree add -b <branch> <path> [<start-point>]` so new branch work starts \
                 in its own checkout, or pass --no-enforce-worktree-branch to bypass for this \
                 invocation."
            ),
            Vec::<String>::new()
        )
    );
    let asked: Vec<String> = vec![String::from("remote-guess:topic")];
    assert_eq!(
        pre_forward(
            PolicyId::BranchWorktreeOnly,
            &["switch", "topic"],
            scripted_facts()
        ),
        (clean(), asked.clone())
    );
    let mut guessing: ScriptedFacts = scripted_facts();
    guessing.remote_guess = Ok(true);
    assert_eq!(
        pre_forward(
            PolicyId::BranchWorktreeOnly,
            &["checkout", "topic"],
            guessing
        ),
        (
            one(
                "branch-creation-requires-worktree",
                "monochromatic-git-policy-cli: git checkout for topic branch creation is rejected in the current \
                 worktree. Use `git worktree add -b <branch> <path> [<start-point>]` so new \
                 branch work starts in its own checkout, or pass --no-enforce-worktree-branch to \
                 bypass for this invocation."
            ),
            asked.clone()
        )
    );
    let mut failing: ScriptedFacts = scripted_facts();
    failing.remote_guess = Err(String::from("no git"));
    assert_eq!(
        pre_forward(PolicyId::BranchWorktreeOnly, &["switch", "topic"], failing),
        (
            PolicyOutcome::Failed {
                code: EngineFailureCode::ContentUnavailable,
                message: String::from("no git"),
                path: None,
            },
            asked
        )
    );
    let commit_asked: Vec<String> = vec![String::from("no-reaching-branch-or-tag:abc123")];
    let mut stranded: ScriptedFacts = scripted_facts();
    stranded.no_reaching_branch_or_tag = Ok(true);
    assert_eq!(
        pre_forward(
            PolicyId::BranchWorktreeOnly,
            &["branch", "--", "saved", "abc123"],
            stranded
        ),
        (clean(), commit_asked.clone())
    );
    let mut reachable: ScriptedFacts = scripted_facts();
    reachable.no_reaching_branch_or_tag = Ok(false);
    assert_eq!(
        pre_forward(
            PolicyId::BranchWorktreeOnly,
            &["branch", "--", "saved", "abc123"],
            reachable
        ),
        (
            one(
                "branch-creation-requires-worktree",
                "monochromatic-git-policy-cli: git branch branch creation is rejected in the current worktree. Use \
                 `git worktree add -b <branch> <path> [<start-point>]` so new branch work starts in its own \
                 checkout, or pass --no-enforce-worktree-branch to bypass for this invocation."
            ),
            commit_asked.clone()
        )
    );
    let mut unreadable: ScriptedFacts = scripted_facts();
    unreadable.no_reaching_branch_or_tag = Err(String::from("no git"));
    assert_eq!(
        pre_forward(
            PolicyId::BranchWorktreeOnly,
            &["branch", "--", "saved", "abc123"],
            unreadable
        ),
        (
            PolicyOutcome::Failed {
                code: EngineFailureCode::ContentUnavailable,
                message: String::from("no git"),
                path: None,
            },
            commit_asked
        )
    );
}

/// add-explicit:
///  an ordinary name and a bulk flag are decided from the arguments alone,
/// and a pathspec is judged by what Git says it selects.
#[test]
fn add_explicit_asks_for_a_selection_only_for_a_pathspec() {
    assert_eq!(
        pre_forward(PolicyId::AddExplicit, &["add", "file"], unlocatable()),
        (clean(), Vec::<String>::new())
    );
    let (outcome, asked) = pre_forward(PolicyId::AddExplicit, &["add", "-A"], unlocatable());
    assert!(matches!(
        outcome,
        PolicyOutcome::Findings(found)
            if found.len() == 1 && found[0].code == "bulk-add-rejected" && found[0].message.contains("(-A)")
    ));
    assert_eq!(asked, Vec::<String>::new());
    // The measurement is the one fact a pathspec needs, and it is logged with the caller's spelling.
    let (measured, measured_asked) = pre_forward(PolicyId::AddExplicit, &["add", "."], sweeping(4));
    assert!(matches!(
        measured,
        PolicyOutcome::Findings(ref found)
            if found.len() == 1 && found[0].code == "bulk-add-rejected" && found[0].message.contains("(.)")
    ));
    assert_eq!(measured_asked, vec![String::from("selection:.")]);
    let (magic, magic_asked) = pre_forward(PolicyId::AddExplicit, &["add", ":(top)"], sweeping(4));
    assert!(matches!(
        magic,
        PolicyOutcome::Findings(ref found)
            if found.len() == 1 && found[0].message.contains("It selects all 4 paths of this repository.")
    ));
    assert_eq!(magic_asked, vec![String::from("selection::(top)")]);
    // A selection that leaves a path out is no bulk staging.
    assert_eq!(
        pre_forward(PolicyId::AddExplicit, &["add", "."], selecting(3, 4)),
        (clean(), vec![String::from("selection:.")])
    );
}

/// Facts whose pathspec measurement found every path of a repository holding `count` paths.
fn sweeping(count: usize) -> ScriptedFacts {
    return selecting(count, count);
}

/// Facts whose pathspec measurement found `selected` of a repository holding `count` paths.
fn selecting(
    selected: usize,
    count: usize,
) -> ScriptedFacts {
    let mut facts: ScriptedFacts = scripted_facts();
    facts.selection = Ok(StagedSelection {
        selected,
        repository: count,
        directory: count,
    });
    return facts;
}

/// A measurement that cannot be made lets the add through and says so once,
///  because a guard may never stop a command it could not judge.
#[test]
fn a_failed_selection_measurement_lets_the_add_through_with_one_notice() {
    let mut failing: ScriptedFacts = scripted_facts();
    failing.selection = Err(String::from("the listing did not answer"));
    let mut shipped: ShippedChecks<ScriptedFacts> = checks(&["add", "."], failing);
    assert_eq!(
        shipped.check(PolicyId::AddExplicit, Trigger::PreForward),
        clean()
    );
    assert_eq!(
        shipped.notices,
        vec![String::from(
            "monochromatic-git-policy-cli: could not check whether this git add stages the whole repository, \
             so the command runs unchanged: the listing did not answer\n"
        )]
    );
    // A bulk flag needs no measurement, so it is still refused and no line is said.
    let mut flag_facts: ScriptedFacts = scripted_facts();
    flag_facts.selection = Err(String::from("the listing did not answer"));
    let mut flag_checks: ShippedChecks<ScriptedFacts> = checks(&["add", "-A"], flag_facts);
    assert!(matches!(
        flag_checks.check(PolicyId::AddExplicit, Trigger::PreForward),
        PolicyOutcome::Findings(found) if found.len() == 1
    ));
    assert!(flag_checks.notices.is_empty());
}

/// The candidates of `git add file`.
fn add_candidates() -> LifecycleContent {
    return LifecycleContent::Requested(CandidateRequest::Add(os_arguments(&["file"])));
}

/// The content-unavailable failure of candidates these scripted facts cannot prepare.
fn unprepared() -> PolicyOutcome {
    return PolicyOutcome::Failed {
        code: EngineFailureCode::ContentUnavailable,
        message: String::from("the scripted facts prepare no candidates"),
        path: None,
    };
}

/// Content policies report nothing without candidates;
///  with candidates the ported ones read them and the unported one refuses without reading.
///  The dependent-version policy reads nothing for `git add`,
///  the one forwarded command with candidates,
///  as the installed wrapper's policy plans only for a forwarded `commit`.
#[test]
fn content_policies_follow_the_lifecycle_content() {
    for policy in [
        PolicyId::FinalNewline,
        PolicyId::MarkdownAutofix,
        PolicyId::ForbiddenRootContext,
        PolicyId::DependentVersionBump,
        PolicyId::ForbiddenStrings,
    ] {
        for trigger in [
            Trigger::PreForward,
            Trigger::DirectCheck,
            Trigger::DirectFix,
        ] {
            let mut without: ShippedChecks<ScriptedFacts> = checks(&["status"], unlocatable());
            assert_eq!(without.check(policy, trigger), clean(), "{policy:?}");
            assert_eq!(without.facts.asked, Vec::<String>::new());
        }
    }
    let mut with: ShippedChecks<ScriptedFacts> = checks(&["add", "file"], unlocatable());
    with.candidates = add_candidates();
    assert_eq!(
        with.check(PolicyId::DependentVersionBump, Trigger::PreForward),
        clean()
    );
    assert_eq!(with.facts.asked, Vec::<String>::new());
    for policy in [
        PolicyId::FinalNewline,
        PolicyId::MarkdownAutofix,
        PolicyId::ForbiddenRootContext,
        PolicyId::ForbiddenStrings,
        PolicyId::DependentVersionBump,
    ] {
        for trigger in [
            Trigger::PreForward,
            Trigger::DirectCheck,
            Trigger::DirectFix,
        ] {
            if policy == PolicyId::DependentVersionBump && trigger == Trigger::PreForward {
                continue;
            }
            let mut read: ShippedChecks<ScriptedFacts> = checks(&["add", "file"], unlocatable());
            read.candidates = add_candidates();
            assert_eq!(read.check(policy, trigger), unprepared(), "{policy:?}");
            // A second content policy shares the one failed attempt and does not retry it.
            assert_eq!(read.check(policy, trigger), unprepared(), "{policy:?}");
            assert_eq!(read.facts.asked, vec![String::from("candidates")]);
        }
    }
    // A command policy is not a content policy: the lifecycle content does not touch it.
    let mut command: ShippedChecks<ScriptedFacts> = checks(&["add", "file"], scripted_facts());
    command.candidates = add_candidates();
    assert_eq!(
        command.check(PolicyId::AddExplicit, Trigger::PreForward),
        clean()
    );
    assert_eq!(command.facts.asked, Vec::<String>::new());
}

/// linked-worktree-only:
///  a form that overwrites is rejected in the main worktree without asking for the status,
/// and in a linked worktree only when the status shows uncommitted state.
///  The one exception is a `git checkout` that overwrites,
///  which asks the widest status first,
///  and has its own control
///  (`a_checkout_that_overwrites_runs_in_a_main_worktree_that_lists_nothing`).
#[test]
fn overwriting_forms_are_rejected_in_main_always_and_in_linked_when_dirty() {
    for (values, command, scope, tree) in [
        (
            vec!["restore", "--staged", "a.txt"],
            GuardedCommand::RestoreStaged,
            Some("Tracked"),
            None,
        ),
        (
            vec!["switch", "--discard-changes", "topic"],
            GuardedCommand::SwitchForce,
            Some("Tracked"),
            Some("topic"),
        ),
        (
            vec!["reset"],
            GuardedCommand::ResetMixed,
            Some("Tracked"),
            None,
        ),
        (
            vec!["rm", "-rf", "dir"],
            GuardedCommand::Remove,
            Some("Tracked"),
            None,
        ),
        // The five abort forms are not judged by the status: the operation they undo is read instead, which is what
        //  `an_abort_in_a_linked_worktree_is_judged_by_the_operation_it_undoes` controls.
        (
            vec!["clean", "-fd"],
            GuardedCommand::Clean,
            Some("TrackedAndUntracked"),
            None,
        ),
        (
            vec!["clean", "-fdx"],
            GuardedCommand::CleanIgnored,
            Some("TrackedAndUntracked"),
            None,
        ),
        // `-X` deletes ignored files only, so a linked worktree holds nothing this policy protects and it asks
        //  nothing; the main worktree still refuses it.
        (
            vec!["clean", "-fdX"],
            GuardedCommand::CleanIgnoredOnly,
            None,
            None,
        ),
        (
            vec!["stash", "push"],
            GuardedCommand::Stash,
            Some("Tracked"),
            None,
        ),
    ] {
        let dirty_scope: Option<String> = scope.map(|name| {
            return format!("dirty:{name}");
        });
        // A form that writes a tree asks which tree once the tracked state is clean, and asks nothing while it is dirty;
        //  it then asks whether an entry Git did not put there stands at one of that tree's paths.
        let tree_question = match tree {
            Some(revision) => format!("ignored-and-tracked:{revision}"),
            None => String::new(),
        };
        let entries_question = match tree {
            Some(revision) => format!("untracked-at-the-tree:{revision}"),
            None => String::new(),
        };
        for dirty in [false, true] {
            assert_eq!(
                pre_forward(
                    PolicyId::LinkedWorktreeOnly,
                    values.as_slice(),
                    dirty_in(main_worktree("/r", ""), dirty)
                ),
                (
                    one("linked-worktree-required", &main_worktree_message(command)),
                    location_only()
                ),
                "{values:?} main dirty={dirty}"
            );
        }
        // A form with no question of its own runs in a linked worktree whatever it holds, and leaves one line.
        let Some(scope_asked) = dirty_scope else {
            for dirty in [false, true] {
                assert_eq!(
                    pre_forward(
                        PolicyId::LinkedWorktreeOnly,
                        values.as_slice(),
                        dirty_in(linked_worktree("/r", "/w"), dirty)
                    ),
                    (clean(), asked(&["location"])),
                    "{values:?} linked dirty={dirty}"
                );
            }
            continue;
        };
        let mut clean_questions: Vec<&str> = vec!["location", scope_asked.as_str()];
        // A form that writes a marked entry or can move a submodule asks the work no status names once the
        //  tracked state is clean, before the tree it writes and the entries in its way are asked for.
        let region: Vec<std::ffi::OsString> =
            values[1..].iter().map(std::ffi::OsString::from).collect();
        let marks = marks_the_form_writes_over(command, region.as_slice());
        let recursion = recursion_into_submodules(command, region.as_slice());
        let asks_hidden_work: bool = marks.assume_unchanged
            || marks.skip_worktree
            || !matches!(
                recursion,
                RecursionIntoSubmodules::NotThisForm | RecursionIntoSubmodules::Offered
            );
        if asks_hidden_work {
            clean_questions.push("no-status-names");
        }
        if !tree_question.is_empty() {
            clean_questions.push(tree_question.as_str());
        }
        if !entries_question.is_empty() {
            clean_questions.push(entries_question.as_str());
        }
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                values.as_slice(),
                dirty_in(linked_worktree("/r", "/w"), false)
            ),
            (clean(), asked(clean_questions.as_slice())),
            "{values:?} linked clean"
        );
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                values.as_slice(),
                dirty_in(linked_worktree("/r", "/w"), true)
            ),
            (
                one(
                    "linked-worktree-required",
                    &dirty_refusal_at(command, &linked_worktree("/r", "/w"))
                ),
                asked(&["location", scope_asked.as_str()])
            ),
            "{values:?} linked dirty"
        );
    }
}

/// linked-worktree-only:
///  a `git checkout` that overwrites runs in the main worktree while the tree's status lists nothing,
///  and the refusal stands there with today's words as soon as that status lists anything:
///  a tracked change,
///  an untracked file or an ignored file
///  (`binary_discard_tests` measures the three with real Git).
/// Why:
///  The owner decided on 2026-12-02 that a forced or path checkout in a main worktree asks Git for the tree's
///  status with untracked and ignored files listed,
///  and runs when that lists nothing (issue 6790).
/// What it asks:
///  where the worktree is,
///  that one question,
///  and then the work no status names,
///  which a checkout that overwrites writes over:
///  a tree that lists nothing is let through on those answers alone,
///  and no tracked-only status and no tree reading is asked after them.
#[test]
fn a_checkout_that_overwrites_runs_in_a_main_worktree_that_lists_nothing() {
    let command: GuardedCommand = GuardedCommand::CheckoutPaths;
    let whole_status: &str = "dirty:TrackedUntrackedAndIgnored";
    // A checkout writes the entries the index marks assume-unchanged,
    //  and its region names no recursion,
    //  so the one listing of the index is asked for both questions at once.
    let hidden_work: &str = "no-status-names";
    for values in [
        vec!["checkout", "--", "a.txt"],
        vec!["checkout", "--force", "tracks"],
        vec!["checkout", "--patch"],
        vec!["checkout", "--ours", "--", "a.txt"],
        vec!["checkout", "--theirs", "--", "a.txt"],
    ] {
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                values.as_slice(),
                dirty_in(main_worktree("/r", ""), false)
            ),
            (clean(), asked(&["location", whole_status, hidden_work])),
            "{values:?} in a main worktree that lists nothing"
        );
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                values.as_slice(),
                dirty_in(main_worktree("/r", ""), true)
            ),
            (
                one("linked-worktree-required", &main_worktree_message(command)),
                asked(&["location", whole_status])
            ),
            "{values:?} in a main worktree that lists something"
        );
    }
    // A question Git never answered stops the command: `dirty_from_output` reads a failed status as an error,
    //  and an error is never "lists nothing".
    let mut unreadable: ScriptedFacts = located(main_worktree("/r", ""));
    unreadable.dirty = Err(String::from("Git could not read the worktree status: x"));
    assert_eq!(
        pre_forward(
            PolicyId::LinkedWorktreeOnly,
            &["checkout", "--force", "tracks"],
            unreadable
        ),
        (
            PolicyOutcome::Failed {
                code: EngineFailureCode::ContentUnavailable,
                message: String::from("Git could not read the worktree status: x"),
                path: None,
            },
            asked(&["location", whole_status])
        )
    );
    // Every other form that overwrites keeps the refusal the main worktree always gave, and asks nothing.
    for (values, other) in [
        (
            vec!["switch", "--discard-changes", "tracks"],
            GuardedCommand::SwitchForce,
        ),
        (vec!["reset", "--hard"], GuardedCommand::ResetHard),
        (
            vec!["restore", "--", "a.txt"],
            GuardedCommand::RestoreWorktree,
        ),
    ] {
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                values.as_slice(),
                dirty_in(main_worktree("/r", ""), false)
            ),
            (
                one("linked-worktree-required", &main_worktree_message(other)),
                location_only()
            ),
            "{values:?} keeps the refusal without a question"
        );
    }
}

/// linked-worktree-only:
///  an abort form is judged by the operation it undoes,
/// in the main worktree and in a linked one alike,
/// so the status is never asked and a dirty worktree answers as a clean one does.
/// Why:
///   An operation that stopped with conflicts makes `git status` report its own state,
/// so the rule above refused every abort form for exactly as long as it was the command a person needed;
/// the work it would discard decides the abort instead,
/// and the owner decided on 2026-11-13 that the rule is the same in the main worktree
/// ("Same rule everywhere"),
/// which ends the older rule that every abort there is refused.
///  `SPEC.md` records it under "The abort and skip forms while their operation waits".
/// What it asks:
///  where the worktree is,
/// and which operation waits,
///  and nothing else.
#[test]
fn an_abort_is_judged_by_the_operation_it_undoes_wherever_it_runs() {
    for (values, command) in [
        (vec!["merge", "--abort"], GuardedCommand::AbortMerge),
        (vec!["rebase", "--abort"], GuardedCommand::AbortRebase),
        (vec!["cherry-pick", "--abort"], GuardedCommand::AbortPick),
        (vec!["revert", "--abort"], GuardedCommand::AbortPick),
        (vec!["am", "--abort"], GuardedCommand::AbortAm),
    ] {
        let abort_question: String = format!("abort-discard:{command:?}");
        for (where_it_runs, facts) in [
            ("main", main_worktree("/r", "")),
            ("linked", linked_worktree("/r", "/w")),
            ("outside", outside_worktree()),
        ] {
            for dirty in [false, true] {
                assert_eq!(
                    pre_forward(
                        PolicyId::LinkedWorktreeOnly,
                        values.as_slice(),
                        dirty_in(facts.clone(), dirty)
                    ),
                    (clean(), asked(&["location", abort_question.as_str()])),
                    "{values:?} {where_it_runs} dirty={dirty}"
                );
            }
        }
    }
}

/// linked-worktree-only:
///  `git stash drop` and `git stash clear` are rejected in a linked worktree while the repository holds a stash entry,
/// because the entry belongs to the repository and not to the worktree the command runs in.
#[test]
fn a_stash_drop_asks_the_repository_not_the_worktree() {
    let command: GuardedCommand = GuardedCommand::StashDrop;
    for values in [vec!["stash", "drop"], vec!["stash", "clear"]] {
        // The worktree's own status is never asked, whatever it would say.
        let mut clean_worktree: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
        clean_worktree.stash = Ok(true);
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                values.as_slice(),
                clean_worktree
            ),
            (
                one(
                    "linked-worktree-required",
                    &repository_stash_message(command)
                ),
                asked(&["location", "stash"])
            ),
            "{values:?} with a stash"
        );
        let mut no_stash: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), true);
        no_stash.stash = Ok(false);
        assert_eq!(
            pre_forward(PolicyId::LinkedWorktreeOnly, values.as_slice(), no_stash),
            (clean(), asked(&["location", "stash"])),
            "{values:?} without a stash"
        );
        // The main worktree is refused before either question.
        let mut main: ScriptedFacts = dirty_in(main_worktree("/r", ""), false);
        main.stash = Ok(false);
        assert_eq!(
            pre_forward(PolicyId::LinkedWorktreeOnly, values.as_slice(), main),
            (
                one("linked-worktree-required", &main_worktree_message(command)),
                location_only()
            ),
            "{values:?} in the main worktree"
        );
        // A question Git cannot answer stops the command instead of reading as "no stash".
        let mut unreadable: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
        unreadable.stash = Err(String::from(
            "Git could not read the repository stash: fatal",
        ));
        assert_eq!(
            pre_forward(PolicyId::LinkedWorktreeOnly, values.as_slice(), unreadable),
            (
                PolicyOutcome::Failed {
                    code: EngineFailureCode::ContentUnavailable,
                    message: String::from("Git could not read the repository stash: fatal"),
                    path: None,
                },
                asked(&["location", "stash"])
            ),
            "{values:?} unreadable"
        );
    }
}

/// linked-worktree-only:
///  a form that only moves `HEAD` is rejected in any worktree only while the status shows uncommitted state,
/// and never outside a worktree.
#[test]
fn head_moves_are_rejected_only_while_dirty() {
    for values in [vec!["checkout", "topic"], vec!["switch", "topic"]] {
        let command: GuardedCommand = if values[0] == "checkout" {
            GuardedCommand::CheckoutMove
        } else {
            GuardedCommand::SwitchMove
        };
        for location in [main_worktree("/r", ""), linked_worktree("/r", "/w")] {
            assert_eq!(
                pre_forward(
                    PolicyId::LinkedWorktreeOnly,
                    values.as_slice(),
                    dirty_in(location.clone(), false)
                ),
                (clean(), asked(&["location", "dirty:Tracked"])),
                "{values:?} clean"
            );
            let refusal: String = dirty_refusal_at(command, &location);
            assert_eq!(
                pre_forward(
                    PolicyId::LinkedWorktreeOnly,
                    values.as_slice(),
                    dirty_in(location, true)
                ),
                (
                    one("linked-worktree-required", &refusal),
                    asked(&["location", "dirty:Tracked"])
                ),
                "{values:?} dirty"
            );
        }
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                values.as_slice(),
                dirty_in(outside_worktree(), true)
            ),
            (clean(), location_only()),
            "{values:?} outside"
        );
    }
}

/// linked-worktree-only:
///  a status that cannot be read stops the command instead of reading as clean.
#[test]
fn an_unreadable_status_is_reported() {
    let mut facts: ScriptedFacts = located(linked_worktree("/r", "/w"));
    facts.dirty = Err(String::from("Git could not read the worktree status: x"));
    assert_eq!(
        pre_forward(PolicyId::LinkedWorktreeOnly, &["restore", "a.txt"], facts),
        (
            PolicyOutcome::Failed {
                code: EngineFailureCode::ContentUnavailable,
                message: String::from("Git could not read the worktree status: x"),
                path: None,
            },
            asked(&["location", "dirty:Tracked"])
        )
    );
}

/// linked-worktree-only:
///  a forced `checkout`,
///  a forced `switch` and a hard `reset` are rejected in a clean linked worktree
///  while the worktree ignores a path the tree they write also tracks,
///  and the line names the path it saw.
#[test]
fn a_tree_that_tracks_an_ignored_path_is_rejected_in_a_clean_linked_worktree() {
    for (values, revision) in [
        (vec!["checkout", "--force", "tracks"], "tracks"),
        (vec!["switch", "--force", "tracks"], "tracks"),
        (vec!["reset", "--hard", "tracks"], "tracks"),
        (vec!["reset", "--hard"], "HEAD"),
    ] {
        let mut shared: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
        shared.ignored_and_tracked = Ok(vec![String::from(".env")]);
        let (outcome, questions): (PolicyOutcome, Vec<String>) =
            pre_forward(PolicyId::LinkedWorktreeOnly, values.as_slice(), shared);
        let PolicyOutcome::Findings(findings) = outcome else {
            panic!("{values:?} was not rejected")
        };
        assert_eq!(findings.len(), 1, "{values:?}");
        assert_eq!(findings[0].code, "linked-worktree-required", "{values:?}");
        assert!(
            findings[0].message.contains("ignores .env"),
            "{values:?}: {}",
            findings[0].message
        );
        assert!(
            findings[0]
                .message
                .contains(format!("the tree of {revision}").as_str()),
            "{values:?}: {}",
            findings[0].message
        );
        assert_eq!(
            questions,
            asked(&[
                "location",
                "dirty:Tracked",
                "no-status-names",
                format!("ignored-and-tracked:{revision}").as_str()
            ]),
            "{values:?}"
        );
        // A tree Git cannot read is a failure, never a clean answer.
        let mut unreadable: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
        unreadable.ignored_and_tracked = Err(String::from(
            "Git could not read the tree of a revision: fatal",
        ));
        assert!(
            matches!(
                pre_forward(PolicyId::LinkedWorktreeOnly, values.as_slice(), unreadable).0,
                PolicyOutcome::Failed {
                    code: EngineFailureCode::ContentUnavailable,
                    ..
                }
            ),
            "{values:?} unreadable"
        );
        // The same form with nothing shared runs, and the questions it asked are the whole cost.
        let mut nothing: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
        nothing.ignored_and_tracked = Ok(Vec::<String>::new());
        assert_eq!(
            pre_forward(PolicyId::LinkedWorktreeOnly, values.as_slice(), nothing).0,
            clean(),
            "{values:?} nothing shared"
        );
        // A form that writes no tree asks nothing about one: a forced `rm` deletes paths its own command line
        //  names and never writes a tree's content into the worktree.
        let mut unasked: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
        unasked.ignored_and_tracked = Err(String::from("this form writes no tree"));
        unasked.untracked_at_the_tree = Err(String::from("this form writes no tree"));
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                &["rm", "--force", "a.txt"],
                unasked
            )
            .0,
            clean(),
            "a forced rm asks nothing about a tree"
        );
    }
}

/// linked-worktree-only:
///  a clean that carries its own exclusion patterns is measured by Git's own dry runs of that clean,
///  because the status cannot see those patterns,
///  and only a path the patterns alone call ignored is refused:
///  an ignored file the worktree itself has is not a reason to refuse the clean in a linked worktree.
#[test]
fn a_clean_with_an_exclusion_asks_git_what_it_would_delete() {
    let command: GuardedCommand = GuardedCommand::CleanIgnoredOnly;
    for values in [
        vec!["clean", "-fdX", "--exclude=notes.txt"],
        vec!["clean", "--force", "-X", "-e", "notes.txt"],
    ] {
        // A path only the typed clean names is one the patterns call ignored, so it is refused.
        let mut deleting: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
        deleting.clean_deletes = Ok(vec![b"Would remove notes.txt".to_vec()]);
        deleting.clean_deletes_without_exclusions = Ok(Vec::<Vec<u8>>::new());
        let (outcome, questions): (PolicyOutcome, Vec<String>) =
            pre_forward(PolicyId::LinkedWorktreeOnly, values.as_slice(), deleting);
        assert_eq!(
            outcome,
            one(
                "linked-worktree-required",
                &dirty_refusal_at(command, &linked_worktree("/r", "/w"))
            ),
            "{values:?}"
        );
        let question: &String = questions.last().expect("a last question");
        assert!(
            question.starts_with("clean-would-delete:"),
            "{values:?}: {question}"
        );
        assert!(question.contains("-X"), "{values:?}: {question}");
        assert!(
            !question.contains("notes.txt"),
            "{values:?} the second dry run carries no pattern: {question}"
        );
        // A path both dry runs name is one the worktree itself ignores, which is no reason to refuse.
        let mut both: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
        let ignored: Vec<Vec<u8>> = vec![b"Would remove .env".to_vec()];
        both.clean_deletes = Ok(ignored.clone());
        both.clean_deletes_without_exclusions = Ok(ignored);
        assert_eq!(
            pre_forward(PolicyId::LinkedWorktreeOnly, values.as_slice(), both).0,
            clean(),
            "{values:?} an ignored file"
        );
        // A dry run Git cannot answer is a failure, never "nothing to delete".
        let mut unreadable: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
        unreadable.clean_deletes = Err(String::from(
            "Git could not read what the clean would delete: fatal",
        ));
        assert!(
            matches!(
                pre_forward(PolicyId::LinkedWorktreeOnly, values.as_slice(), unreadable).0,
                PolicyOutcome::Failed {
                    code: EngineFailureCode::ContentUnavailable,
                    ..
                }
            ),
            "{values:?} unreadable"
        );
        // The second dry run Git cannot answer is a failure too.
        let mut second: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
        second.clean_deletes = Ok(vec![b"Would remove notes.txt".to_vec()]);
        second.clean_deletes_without_exclusions = Err(String::from(
            "Git could not read what the clean would delete: fatal",
        ));
        assert!(
            matches!(
                pre_forward(PolicyId::LinkedWorktreeOnly, values.as_slice(), second).0,
                PolicyOutcome::Failed {
                    code: EngineFailureCode::ContentUnavailable,
                    ..
                }
            ),
            "{values:?} second unreadable"
        );
        // A clean that would delete nothing runs, and asks the second question nowhere.
        let empty: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
        let (nothing_outcome, nothing_questions): (PolicyOutcome, Vec<String>) =
            pre_forward(PolicyId::LinkedWorktreeOnly, values.as_slice(), empty);
        assert_eq!(nothing_outcome, clean(), "{values:?} nothing to delete");
        assert_eq!(
            nothing_questions
                .iter()
                .filter(|asked_for| {
                    return asked_for.starts_with("clean-would-delete:");
                })
                .count(),
            1,
            "{values:?}: {nothing_questions:?}"
        );
    }
}

/// What:
///  linked-worktree-only:
///  a clean with a second force asks Git what it would delete,
///  stops when that reading never answered,
///  and asks nothing for one force or for an interactive clean.
/// Why:
///   A reading that never answered could hide a repository the clean would delete,
///  so the clean stops rather than running on a guess;
///  one force is Git's own protection of every nested repository,
///  and an interactive clean is answered after Git starts,
///  so its repositories are kept out of that menu by the fixed transform instead of being moved before it.
#[test]
fn a_clean_with_a_second_force_asks_what_git_would_delete() {
    let two_forces: Vec<&str> = vec!["clean", "-f", "-f", "-d", "-X"];
    // Git refuses one region itself and nothing else, so only that region's failure is Git's own answer to the
    //  person. Measured with Git 2.56.1 in a throwaway repository: `git clean -n -f -f -d -x -X` prints
    //  `fatal: options '-x' and '-X' cannot be used together` and exits 128, while `git clean -n -f -f -d -X` exits 0.
    let refused_region: Vec<&str> = vec!["clean", "-f", "-f", "-d", "-x", "-X"];
    let mut refused: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
    refused.clean_deletes = Err(format!(
        "{UNREADABLE_CLEAN_DELETION} fatal: options '-x' and '-X' cannot be used together"
    ));
    let (refused_outcome, refused_questions): (PolicyOutcome, Vec<String>) = pre_forward(
        PolicyId::LinkedWorktreeOnly,
        refused_region.as_slice(),
        refused,
    );
    assert_eq!(refused_outcome, clean(), "{refused_questions:?}");
    // A reading that never answered is not a refusal: the clean stops rather than deleting a repository it could not see.
    let unanswered_text: &str = "Git never answered what the clean would delete: the read ended without an exit status, so the clean was not judged";
    let mut unanswered: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
    unanswered.clean_deletes = Err(String::from(unanswered_text));
    let (unanswered_outcome, unanswered_questions): (PolicyOutcome, Vec<String>) = pre_forward(
        PolicyId::LinkedWorktreeOnly,
        two_forces.as_slice(),
        unanswered,
    );
    assert_eq!(
        unanswered_outcome,
        one("linked-worktree-required", unanswered_text),
        "{unanswered_questions:?}"
    );
    // One force is Git's own protection of every nested repository, so the wrapper asks nothing.
    let one_force: Vec<&str> = vec!["clean", "-f", "-d", "-X"];
    let (one_outcome, one_questions): (PolicyOutcome, Vec<String>) = pre_forward(
        PolicyId::LinkedWorktreeOnly,
        one_force.as_slice(),
        dirty_in(linked_worktree("/r", "/w"), false),
    );
    assert_eq!(one_outcome, clean(), "{one_questions:?}");
    assert!(
        one_questions.iter().all(|question| {
            return !question.starts_with("clean-would-delete:");
        }),
        "{one_questions:?}"
    );
    // A menu is answered after Git starts: the repositories are kept out of it by the transform, never moved first.
    let interactive: Vec<&str> = vec!["clean", "-i", "-f", "-f", "-d", "-X"];
    let (interactive_outcome, interactive_questions): (PolicyOutcome, Vec<String>) = pre_forward(
        PolicyId::LinkedWorktreeOnly,
        interactive.as_slice(),
        dirty_in(linked_worktree("/r", "/w"), false),
    );
    assert_eq!(interactive_outcome, clean(), "{interactive_questions:?}");
    assert!(
        interactive_questions.iter().all(|question| {
            return !question.starts_with("clean-would-delete:");
        }),
        "{interactive_questions:?}"
    );
    // The main checkout refuses the same clean before any of this is asked.
    let (main_outcome, main_questions): (PolicyOutcome, Vec<String>) = pre_forward(
        PolicyId::LinkedWorktreeOnly,
        two_forces.as_slice(),
        dirty_in(main_worktree("/r", ""), false),
    );
    assert!(
        matches!(main_outcome, PolicyOutcome::Findings(_)),
        "{main_questions:?}"
    );
    assert!(
        main_questions.iter().all(|question| {
            return !question.starts_with("clean-would-delete:");
        }),
        "{main_questions:?}"
    );
}

/// linked-worktree-only:
///  a command that changes the remote settings every worktree shares is refused in a linked worktree,
///  names the main checkout and the file the worktrees share,
///  and runs as before everywhere else.
#[test]
fn linked_worktree_refuses_the_shared_remote_settings_only_in_a_linked_worktree() {
    // The scripted repository's linked worktree is `/w` of the main checkout `/r`, whose shared file is `/r/.git/config`.
    let shared_file: &Path = Path::new("/r/.git/config");
    let main_checkout: &Path = Path::new("/r");
    for (values, written) in [
        (
            vec![
                "remote",
                "set-url",
                "origin",
                "https://example.invalid/two.git",
            ],
            SharedRemoteWrite::RemoteSubcommand("set-url"),
        ),
        (
            vec!["config", "--add", "remote.origin.pushurl", "DISABLED"],
            SharedRemoteWrite::Key(String::from("remote.origin.pushurl")),
        ),
        (
            vec!["config", "remove-section", "remote.origin"],
            SharedRemoteWrite::Section(String::from("remote.origin")),
        ),
        // A `--file` write that names the shared file is the same write, and an editor session
        //  names no key and can change any of them.
        (
            vec![
                "config",
                "--file",
                "/r/.git/config",
                "remote.origin.url",
                "https://example.invalid/two.git",
            ],
            SharedRemoteWrite::Key(String::from("remote.origin.url")),
        ),
        (
            vec![
                "config",
                "--file",
                "/r/.git/config",
                "--remove-section",
                "remote.origin",
            ],
            SharedRemoteWrite::Section(String::from("remote.origin")),
        ),
        (vec!["config", "--edit"], SharedRemoteWrite::Edit),
        (vec!["config", "edit"], SharedRemoteWrite::Edit),
    ] {
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                values.as_slice(),
                located(linked_worktree("/r", "/w"))
            ),
            (
                one(
                    SHARED_REMOTE_SETTINGS_CODE,
                    &shared_remote_settings_message(&written, shared_file, main_checkout)
                ),
                asked(&["location", "main-worktree"])
            ),
            "{values:?}"
        );
    }
    // The main checkout owns the file, and a place outside a worktree shares it with nothing.
    for location in [main_worktree("/r", ""), outside_worktree()] {
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                &[
                    "remote",
                    "set-url",
                    "origin",
                    "https://example.invalid/two.git"
                ],
                located(location)
            ),
            (clean(), location_only())
        );
    }
    // A read and a per-worktree write are not the shared settings, so not even the location is asked.
    for values in [
        vec!["remote", "-v"],
        vec!["remote", "get-url", "origin"],
        vec!["config", "--get", "remote.origin.url"],
        vec!["config", "--worktree", "remote.origin.url", "own"],
        vec!["config", "--global", "--edit"],
        vec!["config", "--system", "--edit"],
        vec!["config", "edit", "user.name"],
    ] {
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                values.as_slice(),
                unlocatable()
            ),
            (clean(), Vec::<String>::new()),
            "{values:?}"
        );
    }
    // A `--file` write that names a file of its own is no write to the settings every worktree shares:
    //  the location decides that, and nothing else is asked.
    for values in [
        vec![
            "config",
            "--file",
            "/elsewhere/other.config",
            "remote.origin.url",
            "https://example.invalid/two.git",
        ],
        vec!["config", "--file", "/elsewhere/other.config", "--edit"],
    ] {
        assert_eq!(
            pre_forward(
                PolicyId::LinkedWorktreeOnly,
                values.as_slice(),
                located(linked_worktree("/r", "/w"))
            ),
            (clean(), location_only()),
            "{values:?}"
        );
    }
}

/// What:
///  linked-worktree-only:
///  a clean with a second force whose own dry run failed for a reason that is not Git's refusal of that region stops,
///  and is never run as though Git had refused the clean.
/// Why:
///   Git refuses exactly one clean region itself,
///  `-x` written with `-X`
///  (measured with Git 2.56.1:
///  `fatal: options '-x' and '-X' cannot be used together`,
///  exit 128),
///  and every other failed dry run is a read that answered nothing:
///  a nested repository can stand behind it,
///  and Git then deletes that repository whole.
///  `git clean -n -f -f -d -X` on the same machine exits 0 and names what it would remove,
///  which is the region this control fails the reading of.
#[test]
fn a_clean_whose_dry_run_failed_is_refused_rather_than_run_as_git_refusal() {
    let failed_text: String =
        format!("{UNREADABLE_CLEAN_DELETION} fatal: unable to read current working directory");
    let mut failed: ScriptedFacts = dirty_in(linked_worktree("/r", "/w"), false);
    failed.clean_deletes = Err(failed_text.clone());
    let (outcome, questions): (PolicyOutcome, Vec<String>) = pre_forward(
        PolicyId::LinkedWorktreeOnly,
        &["clean", "-f", "-f", "-d", "-X"],
        failed,
    );
    assert_eq!(
        outcome,
        one("linked-worktree-required", &failed_text),
        "{questions:?}"
    );
}
