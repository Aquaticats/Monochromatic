//! What:
//!  The slot refusals read one command line whatever global options stand
//!  before its words:
//!  `-c`,
//!  `--no-optional-locks`,
//!  `--git-dir`,
//!  `-C <the Git directory>` and `-C <the repository>`,
//!  and a removal or a move behind a global option this build does not read is
//!  refused in a repository that holds slot records.
//! Why:
//!  `SPEC.md` promises that every spelling Git accepts is read for the worktree
//!  a `git worktree remove` or `git worktree move` names,
//!  `-f -f` included,
//!  and a global option that changes nothing about where the operand lies must not hide it from the refusal.
//!  Every control here starts at a command line,
//!  goes through the planning the executable runs and the served run it ends in,
//!  and ends at the report a person reads,
//!  so no control can pass while the planner and the run disagree about which worktree the command named.
//!  A control selects its fixture repository with `-C`,
//!  because this crate's controls never change their own process's directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const line of spelling) expect(refused(planInvocation(line))).toContain('a whole managed clone is bound');
//! ```
#![cfg(unix)]

/// Import the decision under test and the fixtures the controls share.
use super::plan_invocation;
/// The root rule's own decision and the code its finding carries.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_require_root::{
    NOT_AT_ROOT_CODE,
    RequireRootFacts,
    RequireRootVerdict,
    resolve_require_root,
};
/// The settings file name a control writes to turn the root rule down.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::CONFIG_FILE_NAME;
/// The private mode the wrapper gives every file it creates alone and the routine that sets a mode outright,
///  which is the mode the crate's own rule states for a binding record.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::{PRIVATE_FILE_MODE, protect_path};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::Action;
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::invocation_overlay;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::{
    MAX_ALIAS_EXPANSIONS,
    ResolvedCommand,
};
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::ResolutionInputs;
/// The rule's own finding and the renderer that prints the engine's events.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::{FindingEvent, PolicyEvent};
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::events_of_a_policy_pass::render_policy_events;
/// The identities and severity of the policy a control turns down.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::{
    PolicyId,
    Severity,
};
/// The lifecycle point a forwarded command's policies run at.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    CLONE_DATASET,
    RegisteredSlot,
    a_registered_slot,
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_table::{
    ScriptedMountTable,
    row,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
/// The control that runs one body in a child started under a chosen file creation mask.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::umask_child_test_support::run_the_body_under_umask;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
/// The record's own name for a slot,
///  which every sentence that names one reads.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::slot_of;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::IntentReading;
/// The move's refusal,
/// which a control builds for the slot it means.
use crate::extra_working_folders_for_one_project::refusing_a_worktree_move_that_would_rename_a_clone::managed_move_refusal::refuse_move_of_a_bound_slot;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::reading_the_live_state_of_one_clone_slot::slot_state_live_read::{
    CloneIntentReads,
    SlotReadingSources,
};
/// The way forward the unreadable record's sentence prints,
///  which the control below asserts rather than spelling its words again.
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::a_bound_slots_removal_sentences::THE_WAY_FORWARD_FOR_A_RECORD_THAT_CANNOT_BE_READ;
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward::{TheRunsOwnSteps, run_forwarded_git, run_forwarded_git_with_its_own_steps};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone::the_removal_with;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone_types::{
    RemovalReads,
    TheRemovalsReadings,
    TheSlotRemoval,
};
use std::ffi::OsString;
/// The permission bits a file's own record holds,
///  which `permissions().mode()` answers and `& 0o7777` keeps to the twelve a person sets.
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
/// The finished child each real Git fixture run below is.
use std::process::Output;

/// What:
///  The inputs selecting the image's real Git with a fixture file standing in
///  for this wrapper.
/// Why:
///  The planning asks the resolver for real Git,
///  and the fixture directory stands in for the executable the wrapper is,
///  so no control reads the runner's own process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inputs = { realGit: '/usr/bin/git', currentDirectory: root, ownExecutable: root + '/own-wrapper' };
/// ```
fn inputs(root: &Path) -> ResolutionInputs {
    let own: PathBuf = root.join("own-wrapper");
    executable(own.as_path(), b"\x7fELF fixture wrapper");
    return ResolutionInputs {
        platform: crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::Platform::Unix,
        path: OsString::from("/usr/bin"),
        path_extensions: OsString::new(),
        current_directory: root.to_path_buf(),
        common_paths: Vec::<PathBuf>::new(),
        own_executable: own,
        record_folder: None,
    };
}

/// Build owned arguments from text.
fn text(values: &[&str]) -> Vec<OsString> {
    let mut result: Vec<OsString> = Vec::<OsString>::new();
    for value in values {
        result.push(OsString::from(value));
    }
    return result;
}

/// One command line started in a fixture repository:
/// `-C <repository>` and then the words,
/// which is how a control points a command at its own repository without changing this process's directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = startedIn(repository, ['worktree', 'remove', '-f', '-f', 'one']);
/// ```
fn started_in(
    repository: &Path,
    rest: &[&str],
) -> Vec<OsString> {
    let mut words: Vec<OsString> =
        vec![OsString::from("-C"), repository.as_os_str().to_os_string()];
    words.extend(text(rest));
    return words;
}

/// The facts a settled forward carries,
/// or a failure naming what the planning answered instead.
fn settled_facts(action: Action) -> CopyFacts {
    return match action {
        Action::ForwardSettled {
            copy: Some(copy),
            ..
        } => *copy,
        other => panic!("expected a settled forward, got {other:?}"),
    };
}

/// What:
///  The `-c` words of one chain of `links` plain aliases,
///  each naming the next,
///  whose last names `command`,
///  then the first alias's name and the caller's own words after it.
/// Why:
///  A chain is read one link at a time,
///  so both ends of the count the reading keeps have to be shown:
///  a chain as long as the count reaches the command Git runs,
///  and one link more is no command at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // ['-c', 'alias.fixturechain0=fixturechain1', ..., 'fixturechain0', '-f', '-f', 'one']
/// const words = aChainOfAliases(MAX_ALIAS_EXPANSIONS, 'worktree remove', ['-f', '-f', 'one']);
/// ```
fn a_chain_of_aliases(
    links: usize,
    command: &str,
    then: &[&str],
) -> Vec<OsString> {
    let mut words: Vec<OsString> = Vec::new();
    for index in 0..links {
        let target: String = if index + 1 < links {
            format!("fixturechain{}", index + 1)
        } else {
            String::from(command)
        };
        words.push(OsString::from("-c"));
        words.push(OsString::from(format!(
            "alias.fixturechain{index}={target}"
        )));
    }
    words.push(OsString::from("fixturechain0"));
    words.extend(text(then));
    return words;
}

/// The end of a stop action,
/// with the report a person reads.
fn stopped(action: Action) -> (i32, String) {
    return match action {
        Action::Exit {
            code,
            stderr,
            ..
        } => (code, stderr),
        other => panic!("expected the command to stop, got {other:?}"),
    };
}

/// The pool sentence a control hands in where a refusal must read no pool:
/// its text in the report would prove the pool was read.
const NO_POOL_WAS_ASKED: &str = "this control reads no pool";

/// One mount table in which nothing stands at any slot,
/// so the refusal decides the slot's state without reading this machine's mounts.
fn nothing_is_mounted() -> ScriptedMountTable {
    return ScriptedMountTable::holding(&[row(1, 0, "/", "/", "zfs", "tank/ROOT")]);
}

/// One scripted mount-intent source,
/// which answers the clone's property without this machine's ZFS device.
struct ScriptedIntent;

impl CloneIntentReads for ScriptedIntent {
    fn intent_of(
        &self,
        _clone: &str,
    ) -> Result<IntentReading, String> {
        return Ok(IntentReading::Absent);
    }
}

/// Run the command the facts and the words name,
/// with the pool a control answers instead of this machine's device,
/// and answer the run it ends in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = runTheRemoval(facts, ['worktree', 'remove', '-f', '-f', 'one']);
/// ```
fn run_the_removal(
    facts: &CopyFacts,
    words: &[OsString],
) -> ForwardedRun {
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = ScriptedIntent;
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    return run_the_removal_with(facts, words, &sources);
}

/// The same run over the slot sources a control answers,
/// so a control can script the mount table and the clone's intent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = runTheRemovalWith(facts, words, { mounts: aTableWithTheMount, intents: noIntent });
/// ```
fn run_the_removal_with(
    facts: &CopyFacts,
    words: &[OsString],
    sources: &SlotReadingSources<'_>,
) -> ForwardedRun {
    let refusal = |request: &TheSlotRemoval<'_>| {
        return the_removal_with(
            request,
            &TheRemovalsReadings {
                reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
                sources,
            },
        );
    };
    return run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        words,
        &[],
        Some(facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &refusal,
            stop_units:
                &|_about: &crate::the_background_commit_helper::ending_the_service_of_a_worktree_a_removal_took_away::worktree_removal_stops_units::WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
}

/// The report of a refused removal,
/// or the panic that says Git was let through.
fn the_refusals_report(run: ForwardedRun) -> String {
    return match run {
        ForwardedRun::Failed {
            stderr,
            code,
            ..
        } => {
            assert_eq!(
                code,
                crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
                "the refusal ends with the wrapper's own status"
            );
            stderr
        }
        other => panic!("the removal of a bound slot must be refused, got {other:?}"),
    };
}

/// What:
///  A bound slot's removal is refused behind every global option Git accepts,
///  and the slot,
///  its registration and its pointer all stand afterwards.
/// Why:
///  This is the alpha.47 pass's High finding:
///  the refusal read its operand through a reading that only served `-C` and a short list of neutral options,
///  so `-c`,
///  `--no-optional-locks`,
///  `--git-dir` and `-C <the Git directory>` sent the removal to Git,
///  whose `-f -f` deleted the registration and the slot's underlay pointer
///  while the record stood at `phase=filled`.
#[test]
fn a_bound_slots_removal_is_refused_behind_every_global_option() {
    let bound: RegisteredSlot = a_registered_slot("entry-slot-removal-spellings");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let common: String = bound.common.display().to_string();
    // The attached spelling of `--git-dir`, which Git reads the same way as the separated one.
    let git_directory: String = format!("--git-dir={common}");
    let spellings: Vec<Vec<OsString>> = vec![
        started_in(
            bound.repository.as_path(),
            &["worktree", "remove", "-f", "-f", "one"],
        ),
        started_in(
            bound.repository.as_path(),
            &[
                "-c",
                "advice.x=false",
                "worktree",
                "remove",
                "-f",
                "-f",
                "one",
            ],
        ),
        started_in(
            bound.repository.as_path(),
            &[
                "--no-optional-locks",
                "worktree",
                "remove",
                "-f",
                "-f",
                "one",
            ],
        ),
        // The neutral options the ladder's own reading always served, which the release pass's controls used.
        started_in(
            bound.repository.as_path(),
            &[
                "--no-pager",
                "--no-advice",
                "worktree",
                "remove",
                "-f",
                "-f",
                "one",
            ],
        ),
        started_in(
            bound.repository.as_path(),
            &[
                "-C",
                common.as_str(),
                "worktree",
                "remove",
                "-f",
                "-f",
                "one",
            ],
        ),
        started_in(
            bound.repository.as_path(),
            &[
                "--git-dir",
                common.as_str(),
                "worktree",
                "remove",
                "-f",
                "-f",
                "one",
            ],
        ),
        // A folder outside every worktree, which is where the pass's runs s3, s4 and u1 stood.
        started_in(
            bound.root.as_path(),
            &[
                "--git-dir",
                common.as_str(),
                "worktree",
                "remove",
                "-f",
                "-f",
                "one",
            ],
        ),
        started_in(
            bound.root.as_path(),
            &[
                "-C",
                common.as_str(),
                "worktree",
                "remove",
                "-f",
                "-f",
                "one",
            ],
        ),
        text(&[
            "-C",
            common.as_str(),
            "--git-dir",
            common.as_str(),
            "worktree",
            "remove",
            "-f",
            "-f",
            "one",
        ]),
        // The attached spelling of the same option, which Git reads the same way.
        text(&[
            git_directory.as_str(),
            "worktree",
            "remove",
            "-f",
            "-f",
            "one",
        ]),
    ];
    for words in &spellings {
        let facts: CopyFacts = settled_facts(plan_invocation(
            words.as_slice(),
            &[],
            &inputs(bound.root.as_path()),
        ));
        assert_eq!(
            facts.common_dir.as_deref(),
            Some(bound.common.as_path()),
            "the refusal reads this repository's records for {words:?}"
        );
        let stderr: String = the_refusals_report(run_the_removal(&facts, words.as_slice()));
        assert!(
            stderr.contains("a whole managed clone is bound to this slot"),
            "{words:?}: {stderr}"
        );
        assert!(
            stderr.contains("state: known unmounted clone"),
            "{words:?}: {stderr}"
        );
    }
    // Nothing Git would have deleted is gone.
    assert!(bound.slot.is_dir(), "the slot stands");
    assert!(bound.registration.is_dir(), "the registration stands");
    assert_eq!(
        std::fs::read(bound.slot.join(".git")).expect("the pointer reads"),
        bound.pointer,
        "the underlay pointer Git wrote stands"
    );
    remove(bound.root.as_path());
}

/// What:
///  A registered slot whose folder a person moved aside reaches the step that answers for a bound slot,
///  in every spelling the command may carry,
///  and Git does not run:
///  a spelling carrying no force meets the refusal of a clone unmounted from its slot,
///  and a spelling carrying a force reaches the step's own proof of the pool.
/// Why:
///  Git's own removal deletes the registration,
///  and the clone and the binding record that name it would then stand behind nothing;
///  Git's list holds the registration's path whether or not a folder stands there,
///  so the removal Git would run is that slot's removal
///  (`SPEC.md`,
///  "Removal of a ZFS worktree clone" and "Unmounted,
/// pruned and moved ZFS worktree clones").
///  The record proves a whole worktree,
///  so the slot's state is the known unmounted clone and the wrapper's own removal is what answers;
///  nothing reads whether such a clone's worktree holds changes,
///  so a removal carrying no force refuses,
///  and names the one force that passes it
///  (`SPEC.md`,
///  "and it refuses the removal of a clone unmounted from its slot";
///  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "An unforced removal of an unmounted clone refuses,
/// where no run of the removal read it while it was mounted").
///  The pool is a control's own,
///  so the forced answer says what the removal would have proved,
///  rather than removing anything.
#[test]
fn a_bound_slots_removal_whose_folder_is_gone_reaches_the_step_that_answers_for_it() {
    let bound: RegisteredSlot = a_registered_slot("entry-slot-removal-folder-gone");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let aside: PathBuf = bound.root.join("one-moved-aside");
    std::fs::rename(bound.slot.as_path(), aside.as_path()).expect("the slot's folder moves aside");
    let absolute: OsString = bound.slot.as_os_str().to_os_string();
    let bindings: PathBuf = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::binding_path(
        bound.common.as_path(),
        "one",
    );
    // The slot's own name, read the way the step reads it, so the sentence this control requires is the one that step
    //  writes for the slot the command named.
    let slot_name: String =
        slot_of(bound.slot.as_path()).expect("the slot has a name its record answers to");
    // Nothing any spelling reaches may remove the slot, its registration or its record here: the answer is made before
    //  the order that would, and every spelling is its own case of that.
    let nothing_went = |words: &[OsString]| {
        assert!(
            !bound.slot.exists(),
            "Git removed nothing, because Git never ran, for {words:?}"
        );
        assert!(
            bound.registration.is_dir(),
            "the registration stands, for {words:?}"
        );
        assert!(bindings.is_file(), "the record stands, for {words:?}");
    };
    let unforced: Vec<Vec<OsString>> = vec![
        started_in(bound.repository.as_path(), &["worktree", "remove", "one"]),
        started_in(
            bound.repository.as_path(),
            &["worktree", "remove", "../one"],
        ),
    ];
    for words in &unforced {
        let facts: CopyFacts = settled_facts(plan_invocation(
            words.as_slice(),
            &[],
            &inputs(bound.root.as_path()),
        ));
        assert_eq!(
            facts.removal_target.as_deref(),
            Some(bound.slot.as_path()),
            "the command names the slot Git's list holds, for {words:?}"
        );
        let stderr: String = the_refusals_report(run_the_removal(&facts, words.as_slice()));
        assert!(
            stderr.contains(
                format!("the clone bound to the slot `{slot_name}` is unmounted from its slot")
                    .as_str()
            ),
            "no force refuses the clone unmounted from its slot, for {words:?}: {stderr}"
        );
        assert!(
            stderr.contains("nothing reads whether its worktree holds modified or untracked files"),
            "the refusal names what it could not read, for {words:?}: {stderr}"
        );
        assert!(
            stderr.contains("one force passes this refusal"),
            "the refusal names the one force that passes it, for {words:?}: {stderr}"
        );
        nothing_went(words.as_slice());
    }
    // One force is what the refusal above names, and two are what `-f -f` counts: both reach the step's proof, which this
    //  control's pool cannot run.
    let forced: Vec<Vec<OsString>> = vec![
        started_in(
            bound.repository.as_path(),
            &["worktree", "remove", "--force", "one"],
        ),
        {
            let mut words: Vec<OsString> = started_in(
                bound.repository.as_path(),
                &["worktree", "remove", "-f", "-f"],
            );
            words.push(absolute);
            words
        },
    ];
    for words in &forced {
        let facts: CopyFacts = settled_facts(plan_invocation(
            words.as_slice(),
            &[],
            &inputs(bound.root.as_path()),
        ));
        assert_eq!(
            facts.removal_target.as_deref(),
            Some(bound.slot.as_path()),
            "the command names the slot Git's list holds, for {words:?}"
        );
        let stderr: String = the_refusals_report(run_the_removal(&facts, words.as_slice()));
        assert!(
            stderr.contains("a whole managed clone is bound to this slot"),
            "{words:?}: {stderr}"
        );
        assert!(
            stderr.contains("state: known unmounted clone"),
            "{words:?}: {stderr}"
        );
        assert!(
            stderr.contains("the removal's lineage proof could not run"),
            "the wrapper's own removal is the step that answered, for {words:?}: {stderr}"
        );
        nothing_went(words.as_slice());
    }
    remove(bound.root.as_path());
}

/// The global option no build of this wrapper reads,
/// which is the shape of an option a newer Git adds.
const A_GLOBAL_OPTION_THIS_BUILD_DOES_NOT_READ: &str = "--no-such-global-option-yet";

/// What:
///  A bound slot's removal behind a global option this build does not read is refused,
///  and the sentence names that option and the spellings the wrapper reads.
/// Why:
///  The alpha.47 pass's finding:
///  a global option a newer Git adds,
///  typed before a relative slot path,
///  left the path unread,
///  so the removal was forwarded and Git deleted the registration and the
///  underlay pointer while the record still said `phase=filled`
///  (`doc/decision/cli-git-alpha-47-release-pass-two-removal-answers.md`).
#[test]
fn a_bound_slots_removal_behind_a_global_option_this_build_does_not_read_is_refused() {
    let bound: RegisteredSlot = a_registered_slot("entry-slot-removal-unread-global");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let words: Vec<OsString> = started_in(
        bound.repository.as_path(),
        &[
            A_GLOBAL_OPTION_THIS_BUILD_DOES_NOT_READ,
            "worktree",
            "remove",
            "-f",
            "-f",
            "one",
        ],
    );
    let (code, stderr): (i32, String) = stopped(plan_invocation(
        words.as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    assert_eq!(
        code,
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
        "the refusal is the wrapper's own status: {stderr}"
    );
    assert!(
        stderr.contains(A_GLOBAL_OPTION_THIS_BUILD_DOES_NOT_READ),
        "the refusal names the option it could not read: {stderr}"
    );
    assert!(
        stderr.contains("git -C <repository> worktree remove"),
        "the refusal names the spelling the wrapper reads: {stderr}"
    );
    assert!(bound.slot.is_dir(), "nothing was removed");
    assert!(bound.registration.is_dir(), "the registration stands");
    assert_eq!(
        std::fs::read(bound.slot.join(".git")).expect("the pointer reads"),
        bound.pointer,
        "the underlay pointer Git wrote stands"
    );
    remove(bound.root.as_path());
}

/// What:
///  A removal behind a global option this build does not read,
///  with a `-C` after it,
///  is refused even in a repository with no slot records,
///  and the sentence says the wrapper cannot tell which repository the command names.
/// Why:
///  The owner's answer of 2026-11-26:
///  `git --future-option=x -C checkouts/repo worktree remove -f -f slot-one`
///  typed outside the repository stops the wrapper's reading at the option,
///  so it never learns that `-C` names the repository,
///  and was forwarded
///  (`doc/decision/cli-git-alpha-47-release-pass-two-removal-answers.md`).
#[test]
fn a_removal_behind_an_unread_global_that_names_the_repository_is_refused() {
    let unrecorded: RegisteredSlot =
        a_registered_slot("entry-slot-unread-global-then-named-repository");
    let words: Vec<OsString> = text(&[
        A_GLOBAL_OPTION_THIS_BUILD_DOES_NOT_READ,
        "-C",
        unrecorded.repository.to_str().expect("utf-8"),
        "worktree",
        "remove",
        "-f",
        "-f",
        "one",
    ]);
    let action: Action = plan_invocation(words.as_slice(), &[], &inputs(unrecorded.root.as_path()));
    let (code, stderr): (i32, String) = stopped(action);
    assert_eq!(
        code,
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
        "the refusal is the wrapper's own status: {stderr}"
    );
    assert!(
        stderr.contains(A_GLOBAL_OPTION_THIS_BUILD_DOES_NOT_READ),
        "the refusal names the option it could not read: {stderr}"
    );
    assert!(
        stderr.contains("which repository the command names"),
        "the refusal says what it could not prove: {stderr}"
    );
    assert!(
        stderr.contains("git -C <repository> worktree remove"),
        "the refusal names the spelling the wrapper reads: {stderr}"
    );
    assert!(unrecorded.slot.is_dir(), "nothing was removed");
    assert!(unrecorded.registration.is_dir(), "the registration stands");
    remove(unrecorded.root.as_path());
}

/// What:
///  A move behind a global option this build does not read,
///  with a `--git-dir` after it,
///  is refused for the same reason.
/// Why:
///  Both words carry the same answer,
///  and `--git-dir` names the repository as `-C` does,
///  so a reading that only knew `-C` would leave the move to Git.
#[test]
fn a_move_behind_an_unread_global_that_names_the_repository_is_refused() {
    let unrecorded: RegisteredSlot = a_registered_slot("entry-slot-move-unread-then-git-dir");
    let words: Vec<OsString> = text(&[
        A_GLOBAL_OPTION_THIS_BUILD_DOES_NOT_READ,
        "--git-dir",
        unrecorded.common.to_str().expect("utf-8"),
        "worktree",
        "move",
        "one",
        "../moved",
    ]);
    let action: Action = plan_invocation(words.as_slice(), &[], &inputs(unrecorded.root.as_path()));
    let (code, stderr): (i32, String) = stopped(action);
    assert_eq!(
        code,
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
        "the refusal is the wrapper's own status: {stderr}"
    );
    assert!(
        stderr.contains("git -C <repository> worktree move"),
        "the refusal names the spelling the wrapper reads: {stderr}"
    );
    assert!(unrecorded.slot.is_dir(), "nothing was moved");
    remove(unrecorded.root.as_path());
}

/// What:
///  A bound slot's move behind a global option this build does not read is refused,
///  and the sentence names that option and the spellings the wrapper reads.
/// Why:
///  Both words are fixed by the same answer:
///  a move behind an option the wrapper does not know would rename the slot
///  while the record kept the old path,
///  exactly as the removal would delete it.
#[test]
fn a_bound_slots_move_behind_a_global_option_this_build_does_not_read_is_refused() {
    let bound: RegisteredSlot = a_registered_slot("entry-slot-move-unread-global");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let words: Vec<OsString> = started_in(
        bound.repository.as_path(),
        &[
            A_GLOBAL_OPTION_THIS_BUILD_DOES_NOT_READ,
            "worktree",
            "move",
            "one",
            "../moved",
        ],
    );
    let (code, stderr): (i32, String) = stopped(plan_invocation(
        words.as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    assert_eq!(
        code,
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
        "the refusal is the wrapper's own status: {stderr}"
    );
    assert!(
        stderr.contains(A_GLOBAL_OPTION_THIS_BUILD_DOES_NOT_READ),
        "the refusal names the option it could not read: {stderr}"
    );
    assert!(
        stderr.contains("git -C <repository> worktree move"),
        "the refusal names the spelling the wrapper reads: {stderr}"
    );
    assert!(bound.slot.is_dir(), "nothing was moved");
    remove(bound.root.as_path());
}

/// What:
///  A repository that holds no slot record forwards the same command as before.
/// Why:
///  The refusal exists for the records a slot would leave behind,
///  and an ordinary repository has none,
///  so its removal and its move must cost no refusal and reach Git.
#[test]
fn a_command_behind_a_global_option_this_build_does_not_read_is_git_s_own_without_records() {
    let unrecorded: RegisteredSlot = a_registered_slot("entry-slot-unread-global-no-records");
    for word in ["remove", "move"] {
        let words: Vec<OsString> = started_in(
            unrecorded.repository.as_path(),
            &[
                A_GLOBAL_OPTION_THIS_BUILD_DOES_NOT_READ,
                "worktree",
                word,
                "one",
                "../elsewhere",
            ],
        );
        assert!(
            matches!(
                plan_invocation(words.as_slice(), &[], &inputs(unrecorded.root.as_path())),
                Action::Forward { .. }
            ),
            "a repository with no slot records forwards the {word} as before"
        );
    }
    remove(unrecorded.root.as_path());
}

/// What:
///  A removal of a bound slot whose binding record cannot be read is refused through the planner and the served run,
///  naming the record and what to repair.
/// Why:
///  The alpha.47 pass's finding 12:
///  with the record overwritten by garbage,
///  `git worktree move` refused while `git worktree remove -f -f <slot>` exited
///  0 and Git deleted the registration and the slot folder
///  (`doc/decision/cli-git-alpha-47-release-pass-two-removal-answers.md`).
///  The repair is asserted in the sentence's own words,
///  read from the constant that sentence prints,
///  because the record's own refusal is quoted inside that sentence as well and
///  a phrase typed here twice was satisfied by the quotation rather than by the removal's advice (issue 6904).
#[test]
fn a_bound_slots_removal_with_a_record_that_cannot_be_read_is_refused() {
    let answer: AnUnreadableRecordsRemoval =
        the_removal_of_a_slot_behind_an_unreadable_record("entry-slot-removal-unreadable-record");
    assert!(
        answer.stderr.contains("one.binding"),
        "the refusal names the record it could not read: {}",
        answer.stderr
    );
}

/// What:
///  One unreadable record's removal as it answered:
///  the permission bits the fixture's record carried while the removal read it,
///  and the report a person reads.
/// Why:
///  A record's mode is the crate's rule,
///  and it also chooses which refusal the removal quotes inside its one sentence,
///  so an arm that judges the mode takes these steps in the process whose file
///  creation mask it chose and reads the mode beside the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theRemovalOfASlotBehindAnUnreadableRecord('entry-slot-removal-unreadable-record');
/// expect(answer.recordMode).toBe(0o600);
/// ```
struct AnUnreadableRecordsRemoval {
    /// The permission bits the record carried while the removal read it.
    record_mode: u32,
    /// The sentence a person reads.
    stderr: String,
}

/// What:
///  One removal of a bound slot behind a record that cannot be read,
///  asserted for the record it names,
///  the removal's own advice,
///  the slot that stays and the registration that stands,
///  and answered with the record's mode and the sentence.
/// Why:
///  Two arms take this body:
///  one in the run's own process and one in a child the umask helper starts,
///  and the record's mode is what tells a record the crate's rule describes from
///  one this process's file creation mask happened to write.
/// Gotcha:
///  A body handed to `run_the_body_under_umask` makes everything it needs inside it,
///  because nothing before that call runs in the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theRemovalOfASlotBehindAnUnreadableRecord(name);
/// ```
fn the_removal_of_a_slot_behind_an_unreadable_record(name: &str) -> AnUnreadableRecordsRemoval {
    let bound: RegisteredSlot = a_registered_slot(name);
    let home: PathBuf = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(
        bound.common.as_path(),
    );
    std::fs::create_dir_all(home.as_path()).expect("the fixture home");
    let record: PathBuf = home.join("one.binding");
    std::fs::write(record.as_path(), b"not a record\n").expect("the foreign record writes");
    // What: `protect_path` sets the record's permission bits outright, and `PRIVATE_FILE_MODE` is the `0600` the
    //  crate's own rule states for a record (`making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/registration_home.rs`, "each record mode
    //  `0600`").
    // Why: `std::fs::write` takes a new file's mode from the process's file creation mask and from nothing else, so
    //  this record was `0644` where that mask is `022` and `0664` where it is `002`, and the second of those is refused
    //  by the reader's group-writable branch instead of by the record's own (issue 6904). The mask a machine carries
    //  then decides which reader refusal this control quotes, which is what its own arm below pins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(record, 0o600); // the crate's rule for a record, not the process's umask
    // ```
    protect_path(record.as_path(), PRIVATE_FILE_MODE)
        .expect("the fixture record's mode, which the crate's rule states");
    let words: Vec<OsString> = started_in(
        bound.repository.as_path(),
        &["worktree", "remove", "-f", "-f", "one"],
    );
    let facts: CopyFacts = settled_facts(plan_invocation(
        words.as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    let stderr: String = the_refusals_report(run_the_removal(&facts, words.as_slice()));
    // What: `metadata` is the record's own record, `permissions` the `Permissions` value it holds, and
    //  `mode` the permission bits inside it, which `& 0o7777` keeps to the twelve a person sets.
    // Why: the reader refuses a record another account may write, so the arm that judges the mode states the
    //  fixture's own rather than the mask its shell happened to carry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bits = statSync(record).mode & 0o7777;
    // ```
    let record_mode: u32 = std::fs::metadata(record.as_path())
        .expect("the fixture record stands")
        .permissions()
        .mode()
        & 0o7777;
    assert!(
        stderr.contains("one.binding"),
        "the refusal names the record it could not read: {stderr}"
    );
    assert!(stderr.contains("cannot be read"), "{stderr}");
    assert!(
        stderr.contains(THE_WAY_FORWARD_FOR_A_RECORD_THAT_CANNOT_BE_READ),
        "the refusal names what to repair, in the sentence's own words: {stderr}"
    );
    assert!(bound.slot.is_dir(), "nothing was removed");
    assert!(bound.registration.is_dir(), "the registration stands");
    remove(bound.root.as_path());
    return AnUnreadableRecordsRemoval {
        record_mode,
        stderr,
    };
}

/// What:
///  The record one fixture writes carries the mode the crate's rule states,
///  and the removal still answers the removal's own advice,
///  in a child started under a file creation mask of `002`.
/// Why:
///  A new file's mode is the process's file creation mask and nothing else:
///  one fixture wrote `0644` under a mask of `022`,
///  and `0664` under one of `002`,
///  so the second of those takes the reader's group-writable refusal instead of the record's own
///  (`making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/record_publication.rs`).
///  A record's mode is the crate's own rule,
///  `0600` (`making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/registration_home.rs`),
///  so the fixture states it rather than leaving it to the mask its machine carries (issue 6904).
#[test]
fn the_unreadable_records_mode_is_the_one_the_crate_states_under_a_group_write_mask() {
    run_the_body_under_umask(
        module_path!(),
        "the_unreadable_records_mode_is_the_one_the_crate_states_under_a_group_write_mask",
        0o002,
        || {
            let answer: AnUnreadableRecordsRemoval =
                the_removal_of_a_slot_behind_an_unreadable_record(
                    "entry-slot-removal-unreadable-record-group-write-mask",
                );
            assert_eq!(
                answer.record_mode, PRIVATE_FILE_MODE,
                "the fixture's record carries the mode the crate's rule states, whatever mask the fixture runs under, and its mode is {:04o}: {}",
                answer.record_mode, answer.stderr
            );
            assert!(
                answer
                    .stderr
                    .contains(THE_WAY_FORWARD_FOR_A_RECORD_THAT_CANNOT_BE_READ),
                "the record's own refusal answers under this mask as it does under any other, so the sentence keeps the removal's advice: {}",
                answer.stderr
            );
        },
    );
}

/// What:
///  A removal of a slot with no binding record and a mount at its path is
///  refused through the planner and the served run,
///  naming that mount,
///  and no pool is read.
/// Why:
///  The owner's answer of 2026-11-26 refuses the removal where no record proves what a slot holds:
///  Git's own removal would delete the registration and the underlay folder while
///  the mount at the slot may hold a managed clone's files.
#[test]
fn a_removal_of_a_slot_with_a_mount_and_no_record_is_refused() {
    let unrecorded: RegisteredSlot = a_registered_slot("entry-slot-mount-with-no-record");
    // A repository the route has served holds its record folder, and this slot has no record in it.
    publish_under(
        unrecorded.common.as_path(),
        &record_naming(
            Phase::Filled,
            unrecorded.root.join("two").as_path(),
            unrecorded.registration.as_path(),
            Some(unrecorded.pointer.clone()),
        ),
        "two",
    );
    let slot: String = unrecorded.slot.display().to_string();
    let mounts: ScriptedMountTable = ScriptedMountTable::holding(&[
        row(1, 0, "/", "/", "zfs", "tank/ROOT"),
        row(50, 1, "/", slot.as_str(), "zfs", "tank/some-other-dataset"),
    ]);
    let intents: ScriptedIntent = ScriptedIntent;
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let words: Vec<OsString> = started_in(
        unrecorded.repository.as_path(),
        &["worktree", "remove", "-f", "-f", "one"],
    );
    let facts: CopyFacts = settled_facts(plan_invocation(
        words.as_slice(),
        &[],
        &inputs(unrecorded.root.as_path()),
    ));
    let stderr: String =
        the_refusals_report(run_the_removal_with(&facts, words.as_slice(), &sources));
    assert!(
        stderr.contains("tank/some-other-dataset"),
        "the refusal names the mount no record explains: {stderr}"
    );
    assert!(
        !stderr.contains(NO_POOL_WAS_ASKED),
        "the refusal reads no pool: {stderr}"
    );
    assert!(unrecorded.slot.is_dir(), "nothing was removed");
    assert!(unrecorded.registration.is_dir(), "the registration stands");
    remove(unrecorded.root.as_path());
}

/// What:
///  A removal of a path whose slot name holds a record naming another path is
///  refused through the planner and the served run,
///  naming both paths.
/// Why:
///  The owner's answer of 2026-11-26 refuses a removal no record proves,
///  and a record keyed by this name for another path proves nothing about the worktree the command names.
#[test]
fn a_removal_whose_record_names_another_path_is_refused() {
    let bound: RegisteredSlot = a_registered_slot("entry-slot-record-of-another-path");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let elsewhere: PathBuf = bound.root.join("elsewhere").join("one");
    std::fs::create_dir_all(elsewhere.as_path()).expect("the plain folder");
    let plain: PathBuf =
        std::fs::canonicalize(elsewhere.as_path()).expect("canonical plain folder");
    let words: Vec<OsString> = started_in(
        bound.repository.as_path(),
        &[
            "worktree",
            "remove",
            "-f",
            "-f",
            plain.to_str().expect("utf-8"),
        ],
    );
    let facts: CopyFacts = settled_facts(plan_invocation(
        words.as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    assert_eq!(
        facts.removal_target.as_deref(),
        Some(plain.as_path()),
        "the planner reads the operand the command names"
    );
    let stderr: String = the_refusals_report(run_the_removal(&facts, words.as_slice()));
    assert!(
        stderr.contains("not this slot's record")
            && stderr.contains(bound.slot.to_str().expect("utf-8")),
        "the refusal names the path the record holds: {stderr}"
    );
    assert!(plain.is_dir(), "nothing was removed");
    assert!(bound.slot.is_dir(), "the bound slot stands");
    remove(bound.root.as_path());
}

/// What:
///  A removal of a filled slot at a moment the mount table cannot be read is
///  refused through the planner and the served run,
///  naming the reader's reason.
/// Why:
///  The owner's answer of 2026-11-26:
///  with the clone mounted and the mount table unreadable,
///  Git would delete inside the clone
///  (the alpha.47 pass's finding 12).
#[test]
fn a_removal_at_an_unreadable_mount_table_is_refused() {
    let bound: RegisteredSlot = a_registered_slot("entry-slot-unreadable-mount-table");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let mounts: ScriptedMountTable =
        ScriptedMountTable::unreadable("the table is too large to read");
    let intents: ScriptedIntent = ScriptedIntent;
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let words: Vec<OsString> = started_in(
        bound.repository.as_path(),
        &["worktree", "remove", "-f", "-f", "one"],
    );
    let facts: CopyFacts = settled_facts(plan_invocation(
        words.as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    let stderr: String =
        the_refusals_report(run_the_removal_with(&facts, words.as_slice(), &sources));
    assert!(
        stderr.contains("the mount table could not be read")
            && stderr.contains("the table is too large to read"),
        "the refusal names the reader's reason: {stderr}"
    );
    assert!(bound.slot.is_dir(), "nothing was removed");
    assert!(bound.registration.is_dir(), "the registration stands");
    remove(bound.root.as_path());
}

/// What:
///  A bound slot's move is refused behind a `-c` option.
/// Why:
///  The move refusal read its source through the same gated reading,
///  so `git -c core.x=y worktree move -f -f one ../moved` moved the slot while its record kept naming the old path.
#[test]
fn a_bound_slots_move_is_refused_behind_a_config_option() {
    let bound: RegisteredSlot = a_registered_slot("entry-slot-move-spellings");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let (code, stderr): (i32, String) = stopped(plan_invocation(
        started_in(
            bound.repository.as_path(),
            &[
                "-c", "core.x=y", "worktree", "move", "-f", "-f", "one", "../moved",
            ],
        )
        .as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    assert_eq!(
        code,
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
        "the refusal is the wrapper's own status: {stderr}"
    );
    assert!(
        stderr.contains("`git worktree move` is refused"),
        "a bound slot's move is refused: {stderr}"
    );
    assert!(bound.slot.is_dir(), "nothing was moved");
    remove(bound.root.as_path());
}

/// What:
///  A prune started inside the repository's Git directory restores a deleted pointer before Git runs,
///  so Git keeps the managed registration.
/// Why:
///  The alpha.47 pass's run u1:
///  `git -C <repository>/.git worktree prune` reached no pass,
///  because a command that stands in a Git directory has no worktree identity,
///  and Git dropped the registration the record is the only key to.
#[test]
fn a_prune_started_in_the_git_directory_restores_the_pointer() {
    let bound: RegisteredSlot = a_registered_slot("entry-slot-prune-spellings");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    std::fs::remove_file(bound.slot.join(".git"))
        .expect("the pointer goes, as an account's delete leaves it");
    let words: Vec<OsString> = text(&[
        "-C",
        bound.common.to_str().expect("utf-8"),
        "worktree",
        "prune",
    ]);
    let action: Action = plan_invocation(words.as_slice(), &[], &inputs(bound.root.as_path()));
    assert!(
        matches!(action, Action::Forward { .. }),
        "the pass lets the prune run: {action:?}"
    );
    assert_eq!(
        std::fs::read(bound.slot.join(".git")).expect("the pointer the pass wrote back"),
        bound.pointer
    );
    // Git itself keeps the registration once the pointer is there, which is what the pass exists for.
    let run: ForwardedRun = run_forwarded_git(
        Path::new(REAL_GIT),
        words.as_slice(),
        isolated_overlay().as_slice(),
        None,
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(run, ForwardedRun::Ran(0), "the prune itself ends well");
    assert!(
        bound.registration.is_dir(),
        "the registration the record names stands"
    );
    remove(bound.root.as_path());
}

/// What:
///  The repair report reaches a command line started inside the repository's Git directory,
///  and one naming no path prints nothing.
/// Why:
///  The slot glue a command meets reads the move,
///  the repair and the prune words in one place,
///  so a change that drops the repair report from that place would leave every control of the report itself green.
#[test]
fn a_repair_report_reaches_the_command_line() {
    let bound: RegisteredSlot = a_registered_slot("entry-slot-repair-report");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    std::fs::remove_file(bound.slot.join(".git")).expect("the pointer goes");
    let action: Action = plan_invocation(
        text(&[
            "-C",
            bound.common.to_str().expect("utf-8"),
            "worktree",
            "repair",
            "one",
        ])
        .as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    );
    match action {
        Action::Forward {
            stderr,
            ..
        } => assert!(
            stderr.contains("link: damaged, and the registration stands"),
            "the report a repair prints before Git runs: {stderr}"
        ),
        other => panic!("a repair is Git's own command: {other:?}"),
    }
    remove(bound.root.as_path());
}

/// What:
///  A command started inside a Git directory whose repository holds no record is forwarded unchanged,
///  and one whose records name no slot it removes is carried out by Git.
/// Why:
///  Every forwarded command meets the slot glue,
///  and the ordinary removal in such a directory must still be Git's own,
///  with no refusal and no report;
///  the run that carries a named removal out forwards it once the refusal answered nothing,
///  which is what the second half shows by taking the worktree away.
#[test]
fn a_removal_that_names_no_bound_slot_is_git_s_own() {
    let unrecorded: RegisteredSlot = a_registered_slot("entry-slot-plain-in-git-directory");
    let words: Vec<OsString> = text(&[
        "-C",
        unrecorded.common.to_str().expect("utf-8"),
        "worktree",
        "remove",
        "-f",
        "one",
    ]);
    assert_eq!(
        plan_invocation(words.as_slice(), &[], &inputs(unrecorded.root.as_path())),
        // A removal no copy run carries is run as a child, so that what Git leaves of the folder can be deleted.
        Action::ForwardRemoval {
            real_git: PathBuf::from(REAL_GIT),
            arguments: words.clone(),
            overlay: invocation_overlay(&[], Path::new(REAL_GIT)),
            common_dir: unrecorded.common.clone(),
            target: unrecorded.root.join("one"),
            stderr: String::new(),
        },
        "a repository with no record settles nothing"
    );
    remove(unrecorded.root.as_path());
    // A repository whose record binds another slot: the removal names this worktree, so the run it ends in is settled,
    // and Git takes the worktree once the refusal has nothing to say about it.
    let bound: RegisteredSlot = a_registered_slot("entry-slot-plain-beside-a-record");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let plain: PathBuf = bound.root.join("elsewhere").join("two");
    std::fs::create_dir_all(bound.root.join("elsewhere")).expect("elsewhere");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        bound.repository.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            plain.to_str().expect("utf-8"),
            "HEAD",
        ],
    );
    let removal: Vec<OsString> = text(&[
        "-C",
        bound.common.to_str().expect("utf-8"),
        "worktree",
        "remove",
        "-f",
        "two",
    ]);
    let facts: CopyFacts = settled_facts(plan_invocation(
        removal.as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    assert_eq!(
        run_the_removal(&facts, removal.as_slice()),
        ForwardedRun::Ran(0),
        "the removal Git was asked for ends well"
    );
    assert!(!plain.exists(), "Git removed the worktree it was told to");
    assert!(bound.slot.is_dir(), "the bound slot stands");
    remove(bound.root.as_path());
}

/// The command line as the wrapper resolved it,
/// with `subcommand_index` at the `worktree` word the global options stand in front of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = { arguments: words, subcommandIndex: words.indexOf('worktree') };
/// ```
fn move_command(words: &[&str]) -> ResolvedCommand {
    let arguments: Vec<OsString> = text(words);
    let index: usize = arguments
        .iter()
        .position(|word| return word.as_encoded_bytes() == b"worktree")
        .expect("the move's own word stands in the line");
    return ResolvedCommand {
        arguments,
        subcommand_index: index,
        subcommand: Some(OsString::from("worktree")),
        route: crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::Route::Direct,
        shell_command: None,
        missing_word: false,
    };
}

/// What:
///  The move refusal reads the slot behind a global option that changes nothing about where the operand lies.
/// Why:
///  A `-c` or `--no-optional-locks` option must not hide the slot from the refusal,
///  and the move glue is where that reading lives.
#[test]
fn the_move_refusal_reads_the_slot_behind_a_global_option() {
    let bound: RegisteredSlot = a_registered_slot("entry-slot-move-glue");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    for words in [
        &["worktree", "move", "one", "../moved"][..],
        &["-c", "core.x=y", "worktree", "move", "one", "../moved"][..],
        &[
            "--no-optional-locks",
            "worktree",
            "move",
            "-f",
            "one",
            "../moved",
        ][..],
    ] {
        let ending = crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::move_refusal_of(
            &move_command(words),
            Some(bound.common.as_path()),
            Some(bound.repository.as_path()),
            "",
        );
        assert!(
            ending.is_some(),
            "the slot's own move is refused for {words:?}"
        );
    }
    remove(bound.root.as_path());
}

/// What:
///  A record folder the route made and left holding no record refuses nothing,
///  and the same command is refused once one record is filed in it.
/// Why:
///  The unknown-global refusal protects a slot that has a record,
/// and `SPEC.md` says it applies "while the repository holds slot records":
///  a folder that holds none endangers no slot,
/// so the command is Git's own there,
/// and the second arm proves the folder alone was not what refused it.
#[test]
fn a_record_folder_that_holds_no_record_refuses_nothing_behind_an_unread_global() {
    let unrecorded: RegisteredSlot =
        a_registered_slot("entry-slot-unread-global-empty-record-folder");
    let home: PathBuf = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(
        unrecorded.common.as_path(),
    );
    std::fs::create_dir_all(home.as_path()).expect("the fixture home");
    let words: Vec<OsString> = started_in(
        unrecorded.repository.as_path(),
        &[
            A_GLOBAL_OPTION_THIS_BUILD_DOES_NOT_READ,
            "worktree",
            "remove",
            "-f",
            "-f",
            "one",
        ],
    );
    let action: Action = plan_invocation(words.as_slice(), &[], &inputs(unrecorded.root.as_path()));
    assert!(
        matches!(action, Action::Forward { .. }),
        "a record folder holding no record forwards the removal as before: {action:?}"
    );
    publish_under(
        unrecorded.common.as_path(),
        &record_naming(
            Phase::Filled,
            unrecorded.slot.as_path(),
            unrecorded.registration.as_path(),
            Some(unrecorded.pointer.clone()),
        ),
        "one",
    );
    let (code, stderr): (i32, String) = stopped(plan_invocation(
        words.as_slice(),
        &[],
        &inputs(unrecorded.root.as_path()),
    ));
    assert_eq!(
        code,
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
        "the same folder with one record refuses the removal: {stderr}"
    );
    assert!(
        stderr.contains(A_GLOBAL_OPTION_THIS_BUILD_DOES_NOT_READ),
        "the refusal names the option it could not read: {stderr}"
    );
    assert!(unrecorded.slot.is_dir(), "nothing was removed");
    remove(unrecorded.root.as_path());
}

/// What:
///  A `--` before the command word is refused in words that say what it is,
///  not as a global option this wrapper does not read.
/// Why:
///  `--` is the separator a command's own options use before their operands,
///  and Git 2.56.1 answers it with `unknown option: --` before its command word (`/usr/bin/git -- worktree list`,
/// exit 129),
/// so calling it a global option named something else.
#[test]
fn a_double_dash_before_the_command_word_is_refused_as_the_separator_git_refuses() {
    let bound: RegisteredSlot = a_registered_slot("entry-slot-double-dash");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let words: Vec<OsString> = started_in(
        bound.repository.as_path(),
        &["--", "worktree", "remove", "-f", "-f", "one"],
    );
    let (code, stderr): (i32, String) = stopped(plan_invocation(
        words.as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    assert_eq!(
        code,
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
        "the removal is refused: {stderr}"
    );
    assert!(
        stderr.contains("not a global option"),
        "the sentence says what `--` is: {stderr}"
    );
    assert!(
        stderr.contains("unknown option: --"),
        "and what Git answers it with: {stderr}"
    );
    assert!(
        !stderr.contains("`--` is a global option this wrapper does not read"),
        "and no longer calls it an unread global: {stderr}"
    );
    assert!(bound.slot.is_dir(), "nothing was removed");
    remove(bound.root.as_path());
}

/// One fixture repository with a bound slot whose record is readable,
/// the record every shell-alias control below is refused for.
fn a_bound_slot_for_a_shell_alias(name: &str) -> RegisteredSlot {
    let bound: RegisteredSlot = a_registered_slot(name);
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    return bound;
}

/// What:
///  A bound slot's removal is refused behind every shell-alias spelling the release pass named:
///  on the command line,
/// in a configuration file,
/// with a bare `!git`,
/// and through a plain alias that chains to a shell alias.
/// Why:
///  The pass's Medium 1:
///  `git -c 'alias.x=!git worktree remove' x -f -f <slot>` deleted the
///  registration in alpha.47 and alpha.48 while the plain-alias spelling was refused,
/// because the planner read the alias's own name as the command word.
///  The direct spelling's refusal is beside the alias spellings as the control
///  that the refusal itself is what the fixture produces.
#[test]
fn a_bound_slots_removal_is_refused_behind_every_shell_alias() {
    let bound: RegisteredSlot = a_bound_slot_for_a_shell_alias("entry-slot-removal-shell-aliases");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        bound.repository.as_path(),
        &["config", "alias.filed", "!git worktree remove"],
    );
    let spellings: Vec<(PathBuf, Vec<OsString>)> = vec![
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.cmdline=!git worktree remove",
                    "cmdline",
                    "-f",
                    "-f",
                    "one",
                ],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.bare=!git",
                    "bare",
                    "worktree",
                    "remove",
                    "-f",
                    "-f",
                    "one",
                ],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.outer=inner",
                    "-c",
                    "alias.inner=!git worktree remove",
                    "outer",
                    "-f",
                    "-f",
                    "one",
                ],
            ),
        ),
        // The alias in a configuration file, which the lookup reads with the command started in the
        //  repository; `-C` puts the policy's effective working directory at that same repository.
        (
            bound.repository.clone(),
            started_in(bound.repository.as_path(), &["filed", "-f", "-f", "one"]),
        ),
        // The direct spelling, whose refusal the alias spellings must reach.
        (
            bound.repository.clone(),
            started_in(
                bound.repository.as_path(),
                &["worktree", "remove", "-f", "-f", "one"],
            ),
        ),
        // A blank between `!` and `git` is one separator to the shell, so `! git` runs `git`.
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.spaced=! git worktree remove",
                    "spaced",
                    "-f",
                    "-f",
                    "one",
                ],
            ),
        ),
        // A TAB separates the words of a shell command as a space does.
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.tabbed=!git\tworktree remove",
                    "tabbed",
                    "-f",
                    "-f",
                    "one",
                ],
            ),
        ),
        // A value of `!git` alone leaves the command to the caller's own words, which may begin with a global.
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.bare=!git",
                    "bare",
                    "--no-pager",
                    "worktree",
                    "remove",
                    "-f",
                    "-f",
                    "one",
                ],
            ),
        ),
        // The shell alias that names another shell alias: Git starts a second shell, and that one runs the command.
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.doubleshell=!git inner",
                    "-c",
                    "alias.inner=!git worktree remove",
                    "doubleshell",
                    "-f",
                    "-f",
                    "one",
                ],
            ),
        ),
        // A chain of ordinary aliases as long as the reading follows.
        (bound.root.clone(), {
            let mut chained: Vec<OsString> = started_in(bound.repository.as_path(), &[]);
            chained.extend(a_chain_of_aliases(
                MAX_ALIAS_EXPANSIONS,
                "worktree remove",
                &["-f", "-f", "one"],
            ));
            chained
        }),
    ];
    for (start, words) in &spellings {
        let facts: CopyFacts = settled_facts(plan_invocation(
            words.as_slice(),
            &[],
            &inputs(start.as_path()),
        ));
        assert_eq!(
            facts.common_dir.as_deref(),
            Some(bound.common.as_path()),
            "the refusal reads this repository's records for {words:?}"
        );
        let stderr: String = the_refusals_report(run_the_removal(&facts, words.as_slice()));
        assert!(
            stderr.contains("a whole managed clone is bound to this slot"),
            "{words:?}: {stderr}"
        );
        assert!(bound.slot.is_dir(), "{words:?}: nothing was removed");
    }
    remove(bound.root.as_path());
}

/// What:
///  A bound slot's move is refused behind every shell-alias spelling,
///  and the direct spelling is refused beside them.
/// Why:
///  The move is the other command the owner's answer names,
/// and a shell alias
///  that read its own name left the slot to Git,
/// which renamed it while the record kept the old path.
#[test]
fn a_bound_slots_move_is_refused_behind_every_shell_alias() {
    let bound: RegisteredSlot = a_bound_slot_for_a_shell_alias("entry-slot-move-shell-aliases");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        bound.repository.as_path(),
        &["config", "alias.filed", "!git worktree move"],
    );
    let spellings: Vec<(PathBuf, Vec<OsString>)> = vec![
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.cmdline=!git worktree move",
                    "cmdline",
                    "one",
                    "../moved",
                ],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.bare=!git",
                    "bare",
                    "worktree",
                    "move",
                    "one",
                    "../moved",
                ],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.outer=inner",
                    "-c",
                    "alias.inner=!git worktree move",
                    "outer",
                    "one",
                    "../moved",
                ],
            ),
        ),
        (
            bound.repository.clone(),
            started_in(bound.repository.as_path(), &["filed", "one", "../moved"]),
        ),
        (
            bound.repository.clone(),
            started_in(
                bound.repository.as_path(),
                &["worktree", "move", "one", "../moved"],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.spaced=! git worktree move",
                    "spaced",
                    "one",
                    "../moved",
                ],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.tabbed=!git\tworktree move",
                    "tabbed",
                    "one",
                    "../moved",
                ],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.bare=!git",
                    "bare",
                    "--no-pager",
                    "worktree",
                    "move",
                    "one",
                    "../moved",
                ],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.doubleshell=!git inner",
                    "-c",
                    "alias.inner=!git worktree move",
                    "doubleshell",
                    "one",
                    "../moved",
                ],
            ),
        ),
        (bound.root.clone(), {
            let mut chained: Vec<OsString> = started_in(bound.repository.as_path(), &[]);
            chained.extend(a_chain_of_aliases(
                MAX_ALIAS_EXPANSIONS,
                "worktree move",
                &["one", "../moved"],
            ));
            chained
        }),
    ];
    for (start, words) in &spellings {
        let (code, stderr): (i32, String) = stopped(plan_invocation(
            words.as_slice(),
            &[],
            &inputs(start.as_path()),
        ));
        assert_eq!(
            code,
            crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
            "the move is refused for {words:?}: {stderr}"
        );
        assert!(
            stderr.contains("`git worktree move` is refused"),
            "{words:?}: {stderr}"
        );
        assert!(bound.slot.is_dir(), "{words:?}: nothing was moved");
    }
    remove(bound.root.as_path());
}

/// What:
///  A prune behind every shell-alias spelling restores the deleted pointer
///  before Git runs,
/// as the direct spelling does,
///  so Git keeps the registration.
/// Why:
///  The prune pass reads the command word to run at all,
///  and reading the alias's own name left the pointer gone,
///  after which Git dropped the registration the record is the only key to.
#[test]
fn a_prune_behind_every_shell_alias_restores_the_pointer() {
    let bound: RegisteredSlot = a_bound_slot_for_a_shell_alias("entry-slot-prune-shell-aliases");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        bound.repository.as_path(),
        &["config", "alias.filed", "!git worktree prune"],
    );
    let spellings: Vec<(PathBuf, Vec<OsString>)> = vec![
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &["-c", "alias.cmdline=!git worktree prune", "cmdline"],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &["-c", "alias.bare=!git", "bare", "worktree", "prune"],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.outer=inner",
                    "-c",
                    "alias.inner=!git worktree prune",
                    "outer",
                ],
            ),
        ),
        (
            bound.repository.clone(),
            started_in(bound.repository.as_path(), &["filed"]),
        ),
        (
            bound.repository.clone(),
            started_in(bound.repository.as_path(), &["worktree", "prune"]),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &["-c", "alias.spaced=! git worktree prune", "spaced"],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &["-c", "alias.tabbed=!git\tworktree prune", "tabbed"],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.bare=!git",
                    "bare",
                    "--no-pager",
                    "worktree",
                    "prune",
                ],
            ),
        ),
        (
            bound.root.clone(),
            started_in(
                bound.repository.as_path(),
                &[
                    "-c",
                    "alias.doubleshell=!git inner",
                    "-c",
                    "alias.inner=!git worktree prune",
                    "doubleshell",
                ],
            ),
        ),
        (bound.root.clone(), {
            let mut chained: Vec<OsString> = started_in(bound.repository.as_path(), &[]);
            chained.extend(a_chain_of_aliases(
                MAX_ALIAS_EXPANSIONS,
                "worktree prune",
                &[],
            ));
            chained
        }),
    ];
    for (start, words) in &spellings {
        std::fs::remove_file(bound.slot.join(".git")).expect("the pointer goes");
        let action: Action = plan_invocation(words.as_slice(), &[], &inputs(start.as_path()));
        assert!(
            matches!(action, Action::Forward { .. }),
            "the pass lets the prune run for {words:?}: {action:?}"
        );
        assert_eq!(
            std::fs::read(bound.slot.join(".git")).expect("the pointer the pass wrote back"),
            bound.pointer,
            "{words:?}: the pointer stands again before Git runs"
        );
    }
    remove(bound.root.as_path());
}

/// What:
///  The three slot commands behind a shell alias held in `GIT_CONFIG_*`
///  reach the same refusal and the same pass as the direct spellings.
/// Why:
///  The release pass's `alias-env-shell` deleted the registration while `alias-env-plain` was refused;
///  `GIT_CONFIG_*` is one environment of the whole process,
///  so this control runs its body in a child whose environment holds the three
///  aliases and nothing of this run's other tests.
#[test]
fn a_bound_slots_slot_commands_behind_an_alias_in_the_environment_are_refused() {
    let control: &str =
        "a_bound_slots_slot_commands_behind_an_alias_in_the_environment_are_refused";
    let environment: [(&str, &std::ffi::OsStr); 7] = [
        ("GIT_CONFIG_COUNT", std::ffi::OsStr::new("3")),
        ("GIT_CONFIG_KEY_0", std::ffi::OsStr::new("alias.envremove")),
        (
            "GIT_CONFIG_VALUE_0",
            std::ffi::OsStr::new("!git worktree remove"),
        ),
        ("GIT_CONFIG_KEY_1", std::ffi::OsStr::new("alias.envmove")),
        (
            "GIT_CONFIG_VALUE_1",
            std::ffi::OsStr::new("!git worktree move"),
        ),
        ("GIT_CONFIG_KEY_2", std::ffi::OsStr::new("alias.envprune")),
        (
            "GIT_CONFIG_VALUE_2",
            std::ffi::OsStr::new("!git worktree prune"),
        ),
    ];
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own(
        module_path!(),
        control,
        environment.as_slice(),
        &[],
        || {
            // What: The child holds the aliases in its process environment for the Git it starts, and the
            //  planning is handed the same list so the wrapper's lock-pid overlay counts them and adds its own
            //  entry after them.
            // Why: An overlay built from an empty list sets `GIT_CONFIG_COUNT` to one, and the aliases the
            //  process environment holds are then past the count Git reads.
            let aliases: Vec<(OsString, OsString)> = environment
                .iter()
                .map(|(name, value)| {
                    return (OsString::from(name), value.to_os_string());
                })
                .collect();
            let bound: RegisteredSlot = a_bound_slot_for_a_shell_alias(
                "entry-slot-shell-alias-environment",
            );
            let removal: Vec<OsString> = started_in(
                bound.repository.as_path(),
                &["envremove", "-f", "-f", "one"],
            );
            let facts: CopyFacts = settled_facts(plan_invocation(
                removal.as_slice(),
                aliases.as_slice(),
                &inputs(bound.root.as_path()),
            ));
            let stderr: String = the_refusals_report(run_the_removal(&facts, removal.as_slice()));
            assert!(
                stderr.contains("a whole managed clone is bound to this slot"),
                "the environment alias's removal is refused: {stderr}"
            );
            let moved: Vec<OsString> = started_in(
                bound.repository.as_path(),
                &["envmove", "one", "../moved"],
            );
            let (code, move_stderr): (i32, String) = stopped(plan_invocation(
                moved.as_slice(),
                aliases.as_slice(),
                &inputs(bound.root.as_path()),
            ));
            assert_eq!(
                code,
                crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
                "the environment alias's move is refused: {move_stderr}"
            );
            assert!(
                move_stderr.contains("`git worktree move` is refused"),
                "{move_stderr}"
            );
            std::fs::remove_file(bound.slot.join(".git")).expect("the pointer goes");
            let pruned: Vec<OsString> =
                started_in(bound.repository.as_path(), &["envprune"]);
            let action: Action = plan_invocation(
                pruned.as_slice(),
                aliases.as_slice(),
                &inputs(bound.root.as_path()),
            );
            assert!(
                matches!(action, Action::Forward { .. }),
                "the environment alias's prune pass runs: {action:?}"
            );
            assert_eq!(
                std::fs::read(bound.slot.join(".git")).expect("the pointer the pass wrote back"),
                bound.pointer
            );
            assert!(bound.slot.is_dir(), "nothing was removed");
            remove(bound.root.as_path());
        },
    );
}

/// What:
///  A shell alias the wrapper cannot read is left to Git,
///  as the guard and `SPEC.md` leave it.
/// Why:
///  `!sh -c '...'` quotes the command,
/// so no reading of the alias value can know what the shell runs;
///  the release pass measured that it deletes the slot,
/// and the proposal under `doc/planning/` asks the owner whether that should change.
///  This control pins the boundary the release keeps so a later change is a decision and not an accident.
#[test]
fn a_shell_alias_the_wrapper_cannot_read_is_left_to_git() {
    let bound: RegisteredSlot = a_bound_slot_for_a_shell_alias("entry-slot-shell-alias-unread");
    let words: Vec<OsString> = started_in(
        bound.repository.as_path(),
        &[
            "-c",
            "alias.quoted=!sh -c 'git worktree remove -f -f one'",
            "quoted",
        ],
    );
    let action: Action = plan_invocation(words.as_slice(), &[], &inputs(bound.root.as_path()));
    assert!(
        matches!(action, Action::Forward { .. }),
        "a shell alias the wrapper cannot read reaches Git unchanged: {action:?}"
    );
    assert!(bound.slot.is_dir(), "the planning removed nothing");
    remove(bound.root.as_path());
}

/// The `-c` value whose shell runs one `git worktree remove`,
///  which the reading follows.
const ALIAS_REMOVES: &str = "alias.rmwt=!git worktree remove";

/// The `-c` value whose shell runs one `git worktree move`,
///  which the reading follows.
const ALIAS_MOVES: &str = "alias.mvwt=!git worktree move";

/// The `-c` value whose shell runs one `git worktree prune`,
///  which the reading follows.
const ALIAS_PRUNES: &str = "alias.prwt=!git worktree prune";

/// What:
///  One `rev-parse` answer as the top of the working tree and the prefix Git ran in.
/// Why:
///  A shell alias's shell prints those two lines from where Git put it,
///  so a control reads the directory from Git rather than from a second reading of Git's rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [top, prefix] = output.trimEnd().split('\n');
/// ```
fn where_the_alias_ran(output: &Output) -> (String, String) {
    let said: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let mut lines = said.lines();
    let top: String = lines.next().unwrap_or_default().to_string();
    let prefix: String = lines.next().unwrap_or_default().to_string();
    return (top, prefix);
}

/// What:
///  A subdirectory of a fixture repository,
///  made so a control can start a command below the top of the working tree.
/// Why:
///  The directory a `!` alias's shell runs in is the top,
///  so a control needs a start whose own directory differs from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sub = mkdir(repository + '/sub');
/// ```
fn a_subdirectory_of(repository: &Path) -> PathBuf {
    let sub: PathBuf = repository.join("sub");
    std::fs::create_dir_all(sub.as_path()).expect("the repository's subdirectory");
    return sub;
}

/// What:
///  Real Git runs the shell of a `!` alias at the top of the working tree,
///  both for a caller below the top and for a caller outside the repository who named a directory inside it with `-C`.
/// Why:
///  The controls after this one say the slot refusals read a shell alias's operand from that directory;
///  this control measures the directory with Git's own answer,
///  so no refusal rests on a second reading of Git's rules.
///  A repository Git found by walking up to it is the case that changes directory
///  (`SPEC.md`,
///  the guard's passage),
///  and both spellings here are that case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cwd `<root>/sub`, git -c 'alias.where=!git rev-parse --show-toplevel --show-prefix' where
/// //   => ['<root>', ''];
/// // cwd `<root>`, git -C `<root>/sub` -c ... where => ['<root>', '']
/// ```
#[test]
fn a_shell_alias_runs_at_the_top_of_the_working_tree() {
    let root: PathBuf = fixture("slot-refusals-alias-directory");
    let repository: PathBuf = repository(root.as_path(), "repository");
    let sub: PathBuf = a_subdirectory_of(repository.as_path());
    let asks_the_top: &str = "alias.where=!git rev-parse --show-toplevel --show-prefix";
    let inside: Output =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
            sub.as_path(),
            &["-c", asks_the_top, "where"],
        );
    assert_eq!(
        where_the_alias_ran(&inside),
        (repository.display().to_string(), String::new()),
        "a caller below the top gets the top"
    );
    let outside: Output =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
            root.as_path(),
            &[
                "-C",
                sub.to_str().expect("the fixture's path is UTF-8"),
                "-c",
                asks_the_top,
                "where",
            ],
        );
    assert_eq!(
        where_the_alias_ran(&outside),
        (repository.display().to_string(), String::new()),
        "a caller outside the repository who named a directory inside it gets the top"
    );
    remove(root.as_path());
}

/// What:
///  A bound slot's removal is refused behind a shell alias whose operand is not the end of the slot's registered path,
///  read from the top of the working tree where Git runs the alias's command,
///  and the direct spelling of that same operand from that same directory is refused beside it.
/// Why:
///  alpha.49's finding M1:
///  `git -C repo -c 'alias.rmwt=!git worktree remove --force' rmwt ../one`,
///  typed outside the repository,
///  removed a bound slot's registration with no refusal,
///  because the command inside the alias's shell was read with the caller's `-C`
///  dropped and its operand looked for under the directory the wrapper was started in,
///  while Git looked for it under the top.
///  Every operand here is a path rather than the slot's last name,
///  so the registry's own match reads none of them and the start directory alone decides which worktree is named.
///  The caller stands outside the fixture and names where it stands with `-C`,
///  because a control never moves its own process,
///  and because the wrapper's own `require-root` policy refuses a command whose
///  directory is below the top before any slot refusal runs
///  (`a_command_below_the_top_is_refused_before_the_slot_reading`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cwd `<root>`, `-C <root>/repository` alias `rmwt ../one` => refused, as the direct spelling is
/// ```
#[test]
fn a_bound_slots_removal_reads_its_operand_where_git_runs_the_alias() {
    let bound: RegisteredSlot =
        a_bound_slot_for_a_shell_alias("entry-slot-removal-alias-directory");
    // The slot's own name, read the way the step reads it, so the sentence this control requires is the one that step
    //  writes for the slot the operand named.
    let slot_name: String =
        slot_of(bound.slot.as_path()).expect("the slot has a name its record answers to");
    // The two alias spellings carry no force, so each meets the refusal a clone unmounted from its slot gets, which
    //  names the slot the operand reached.
    let unforced: Vec<Vec<OsString>> = vec![
        // The caller named the top with `-C`, and the alias's own command carries none of that `-C`.
        started_in(
            bound.repository.as_path(),
            &["-c", ALIAS_REMOVES, "rmwt", "../one"],
        ),
        // The same, written with a `.` step so no registered path ends with the operand.
        started_in(
            bound.repository.as_path(),
            &["-c", ALIAS_REMOVES, "rmwt", "./../one"],
        ),
    ];
    for words in &unforced {
        let stderr: String = the_refusal_of_the_removal(words.as_slice(), &bound);
        assert!(
            stderr.contains(
                format!("the clone bound to the slot `{slot_name}` is unmounted from its slot")
                    .as_str()
            ),
            "{words:?} reaches the refusal of the clone unmounted from the slot it names: {stderr}"
        );
        assert!(
            stderr.contains("one force passes this refusal"),
            "the refusal names the one force that passes it, for {words:?}: {stderr}"
        );
        assert!(bound.slot.is_dir(), "{words:?}: nothing was removed");
    }
    // The direct spelling of the same operand from the directory Git runs a direct command in, carrying the two forces
    //  that reach the step's own proof of the pool this control answers.
    let forced: Vec<OsString> = started_in(
        bound.repository.as_path(),
        &["worktree", "remove", "-f", "-f", "../one"],
    );
    let stderr: String = the_refusal_of_the_removal(forced.as_slice(), &bound);
    assert!(
        stderr.contains("a whole managed clone is bound to this slot"),
        "{forced:?}: {stderr}"
    );
    assert!(
        stderr.contains("the removal's lineage proof could not run"),
        "the wrapper's own removal is the step that answered, for {forced:?}: {stderr}"
    );
    assert!(bound.slot.is_dir(), "{forced:?}: nothing was removed");
    remove(bound.root.as_path());
}

/// What:
///  A command whose directory is below the top of its repository is refused by
///  the wrapper's own `require-root` policy,
///  before the slot refusals read anything,
///  so a control cannot show the subdirectory spelling of a shell alias's operand.
/// Why:
///  This names the limit of the control above rather than leaving a reader to
///  think the subdirectory spelling was measured and refused by the slot rule:
///  it is refused earlier,
///  by a policy that says nothing about slots,
///  and a person who bypasses that policy is the one the slot refusal protects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cwd `<root>`, `-C <root>/repository/sub` worktree remove -f -f ../../one
/// //   => require-root/not-at-root
/// ```
#[test]
fn a_command_below_the_top_is_refused_before_the_slot_reading() {
    let bound: RegisteredSlot = a_bound_slot_for_a_shell_alias("entry-slot-alias-below-the-top");
    let sub: PathBuf = a_subdirectory_of(bound.repository.as_path());
    let words: Vec<OsString> = started_in(sub.as_path(), &["-c", ALIAS_REMOVES, "rmwt", "../one"]);
    let (code, stderr): (i32, String) = stopped(plan_invocation(
        words.as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    assert_eq!(code, 1, "the policy's own status: {stderr}");
    assert!(
        stderr.contains("require-root/not-at-root"),
        "the directory below the top is what stops it: {stderr}"
    );
    assert!(bound.slot.is_dir(), "nothing was removed");
    remove(bound.root.as_path());
}

/// What:
///  One way a command typed below the top of its repository gets past the wrapper's own `require-root` rule.
/// Why:
///  The rule refuses such a command before any slot refusal runs,
///  so a control of the slot refusal below the top has to put the rule out of the way first,
///  and each way it is out of the way is a spelling of its own:
///  the settings key at `off`,
///  the settings key at `warn`
///  (`config_parse_value_tests.rs`),
///  and the wrapper's own `--no-enforce-require-root`.
///  Both keys are read where the engine asks whether a policy applies
///  (`policy_engine::policy_applies`),
///  and the flag is the escape that same decision reads
///  (`wrapper_controls::is_escaped`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PastTheRootRule = 'off' | 'warn' | 'flag';
/// ```
#[derive(Clone, Copy, Debug)]
enum PastTheRootRule {
    /// `policies.require-root` reads `off`,
    /// so the engine never asks the rule.
    Off,
    /// `policies.require-root` reads `warn`,
    /// so the finding prints and the command goes on to the slot refusal.
    Warn,
    /// The caller writes `--no-enforce-require-root` before the command word.
    Flag,
}

impl PastTheRootRule {
    /// What:
    ///  The settings document that turns the rule down,
    ///  or nothing where the caller's own words do it.
    /// Why:
    ///  Where the rule keeps the severity that refuses,
    ///  the fixture has no settings file,
    ///  as an ordinary repository has none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const document = rule === 'flag' ? undefined : `{ "policies": { "require-root": "${rule}" } }`;
    /// ```
    fn settings_document(self) -> Option<&'static str> {
        return match self {
            Self::Off => Some(r#"{ "policies": { "require-root": "off" } }"#),
            Self::Warn => Some(r#"{ "policies": { "require-root": "warn" } }"#),
            Self::Flag => None,
        };
    }

    /// The wrapper's own words a control writes before the alias word,
    /// which the wrapper strips before Git sees them.
    fn wrapper_words(self) -> &'static [&'static str] {
        return match self {
            Self::Off | Self::Warn => &[],
            Self::Flag => &["--no-enforce-require-root"],
        };
    }
}

/// What:
///  One fixture repository whose bound slot is watched from below its top,
///  and the subdirectory a control types the command in.
/// Why:
///  The command is typed in a directory below the top rather than at it,
///  because that is the case the root rule refuses and the alias's directory differs from the caller's;
///  the settings file goes at the repository's top,
///  where the loader finds it.
fn a_bound_slot_watched_from_below(
    name: &str,
    rule: PastTheRootRule,
) -> (RegisteredSlot, PathBuf) {
    let bound: RegisteredSlot = a_bound_slot_for_a_shell_alias(name);
    if let Some(document) = rule.settings_document() {
        std::fs::write(bound.repository.join(CONFIG_FILE_NAME), document)
            .expect("the fixture's settings file");
    }
    let sub: PathBuf = a_subdirectory_of(bound.repository.as_path());
    return (bound, sub);
}

/// What:
///  The words a person types below the top:
///  the directory below the top the fixture is reached by,
///  the way past the root rule,
///  and then the shell alias that names the slot command.
/// Why:
///  A control never changes this process's directory,
///  and every fact the policies read is a Git query run in this process's own
///  directory with the caller's globals replayed (`git_facts` takes no directory),
///  so `-C <the directory below the top>` is the one spelling that puts the whole planning in the fixture.
///  The flag is a global option,
///  so it stands before the alias word as the caller's own options do;
///  the settings ways write no word at all.
fn typed_below_the_top(
    sub: &Path,
    rule: PastTheRootRule,
    then: &[&str],
) -> Vec<OsString> {
    let mut words: Vec<OsString> = vec![OsString::from("-C"), sub.as_os_str().to_os_string()];
    words.extend(text(rule.wrapper_words()));
    words.extend(text(then));
    return words;
}

/// What:
///  The words the root rule says about a command typed in `typed_in`,
///  written by the parts that make them.
/// Why:
///  A control that asserts what another part prints reads it from that part,
///  never from a copy written by hand:
///  `resolve_require_root` makes the finding's message and `render_policy_events` makes the line,
///  so this control cannot pass on a wording the rule no longer uses.
///  At `off` and behind the flag the engine never asks the rule,
///  so the rule says nothing at all.
fn the_root_rules_words(
    rule: PastTheRootRule,
    bound: &RegisteredSlot,
    typed_in: &Path,
) -> String {
    let RequireRootVerdict::NotAtRoot(violation) = resolve_require_root(&RequireRootFacts {
        effective_directory: typed_in.to_path_buf(),
        repository_root: Some(bound.repository.clone()),
    }) else {
        panic!(
            "{} is below the top, so the rule has a finding",
            typed_in.display()
        );
    };
    return match rule {
        PastTheRootRule::Warn => render_policy_events(
            0,
            &[
                PolicyEvent::Finding(FindingEvent {
                    trigger: Trigger::PreForward,
                    policy: PolicyId::RequireRoot,
                    severity: Severity::Warn,
                    code: NOT_AT_ROOT_CODE,
                    message: violation.message,
                    path: None,
                    location: None,
                    fix_available: false,
                    commit_correction: None,
                }),
                PolicyEvent::WarnUnsafe {
                    trigger: Trigger::PreForward,
                    policy: PolicyId::RequireRoot,
                },
            ],
        ),
        PastTheRootRule::Off | PastTheRootRule::Flag => String::new(),
    };
}

/// What:
///  A bound slot's removal typed below the top behind a shell alias is refused
///  when `rule` lets the command past the wrapper's root rule,
///  and the refusal names the slot the operand reached.
/// Why:
///  The root rule refuses this command before any slot refusal runs
///  (`a_command_below_the_top_is_refused_before_the_slot_reading`),
///  so the slot refusal below the top has no control while the rule is at the severity that refuses.
///  The operand is `../one`,
///  which names the slot only from the top of the working tree,
///  where Git runs the alias's shell;
///  read from the directory the person typed it in it names `<repository>/one`,
///  which is no worktree and holds no record,
///  so a planning handed the typed directory settles no removal at all.
///  The words carry no force,
///  so the answer is the refusal a clone unmounted from its slot gets,
///  and the slot it names is the one the reading proved
///  (`SPEC.md`,
///  "and it refuses the removal of a clone unmounted from its slot").
fn a_removals_refusal_is_reached_below_the_top(
    name: &str,
    rule: PastTheRootRule,
) {
    let (bound, sub): (RegisteredSlot, PathBuf) = a_bound_slot_watched_from_below(name, rule);
    let words: Vec<OsString> = typed_below_the_top(
        sub.as_path(),
        rule,
        &["-c", ALIAS_REMOVES, "rmwt", "../one"],
    );
    let action: Action = plan_invocation(words.as_slice(), &[], &inputs(bound.root.as_path()));
    let (facts, said_first): (CopyFacts, String) = match action {
        Action::ForwardSettled {
            copy: Some(copy),
            stderr,
            ..
        } => (*copy, stderr),
        other => panic!(
            "a removal below the top must reach the slot refusal with {rule:?} letting it past \
             the wrapper's root rule, got {other:?}"
        ),
    };
    let slot_as_read: PathBuf =
        std::fs::canonicalize(bound.slot.as_path()).expect("the slot's path reads");
    assert_eq!(
        facts.removal_target.as_deref(),
        Some(slot_as_read.as_path()),
        "with {rule:?} the refusal reads the slot from the top for {words:?}"
    );
    assert_eq!(
        said_first,
        the_root_rules_words(rule, &bound, sub.as_path()),
        "what the root rule says before the refusal for {rule:?}"
    );
    // The slot's own name, read the way the step reads it, so the sentence below is the one that step writes for the slot
    //  the reading proved.
    let slot_name: String =
        slot_of(bound.slot.as_path()).expect("the slot has a name its record answers to");
    let stderr: String = the_refusals_report(run_the_removal(&facts, words.as_slice()));
    assert!(
        stderr.contains(
            format!("the clone bound to the slot `{slot_name}` is unmounted from its slot")
                .as_str()
        ),
        "the refusal names the slot the reading proved for {rule:?}: {stderr}"
    );
    assert!(
        stderr.contains("nothing reads whether its worktree holds modified or untracked files"),
        "the refusal names what it could not read for {rule:?}: {stderr}"
    );
    assert!(
        stderr.contains("one force passes this refusal"),
        "the refusal names the one force that passes it for {rule:?}: {stderr}"
    );
    assert!(bound.slot.is_dir(), "{rule:?}: nothing was removed");
    remove(bound.root.as_path());
}

/// A bound slot's removal below the top is refused with the root rule off.
#[test]
fn below_the_top_behind_a_shell_alias_a_removal_is_refused_with_the_root_rule_off() {
    a_removals_refusal_is_reached_below_the_top(
        "entry-slot-below-top-removal-rule-off",
        PastTheRootRule::Off,
    );
}

/// A bound slot's removal below the top is refused with the root rule at warn,
/// and the rule's finding and its warn-unsafe line print before the refusal.
#[test]
fn below_the_top_behind_a_shell_alias_a_removal_is_refused_with_the_root_rule_at_warn() {
    a_removals_refusal_is_reached_below_the_top(
        "entry-slot-below-top-removal-rule-warn",
        PastTheRootRule::Warn,
    );
}

/// A bound slot's removal below the top is refused behind the wrapper's own flag,
/// which says nothing before the refusal.
#[test]
fn below_the_top_behind_a_shell_alias_a_removal_is_refused_behind_the_wrappers_flag() {
    a_removals_refusal_is_reached_below_the_top(
        "entry-slot-below-top-removal-rule-flag",
        PastTheRootRule::Flag,
    );
}

/// What:
///  A bound slot's move typed below the top behind a shell alias is refused
///  when `rule` lets the command past the wrapper's root rule,
///  and the refusal is the sentence the producer writes for the slot itself.
/// Why:
///  The move's source operand is resolved against the directory Git runs the command in,
///  which for a shell alias is the top of the working tree;
///  the refusal sentence names the slot and the clone its record binds and never the source path,
///  so the control builds the sentence the producer makes for the slot and
///  requires the planner's refusal to end with it.
///  A planning handed the typed directory resolves `<repository>/one`,
///  which is no worktree,
///  and the move is left to Git.
fn a_moves_refusal_is_reached_below_the_top(
    name: &str,
    rule: PastTheRootRule,
) {
    let (bound, sub): (RegisteredSlot, PathBuf) = a_bound_slot_watched_from_below(name, rule);
    let words: Vec<OsString> = typed_below_the_top(
        sub.as_path(),
        rule,
        &["-c", ALIAS_MOVES, "mvwt", "../one", "../moved"],
    );
    let (code, stderr): (i32, String) = stopped(plan_invocation(
        words.as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    assert_eq!(
        code,
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
        "the move below the top is refused with {rule:?} letting it past the root rule: {stderr}"
    );
    let slot_as_read: PathBuf =
        std::fs::canonicalize(bound.slot.as_path()).expect("the slot's path reads");
    let Some(the_slots_own) =
        refuse_move_of_a_bound_slot(bound.common.as_path(), slot_as_read.as_path())
    else {
        panic!(
            "the slot at {} is bound, so its move is refused",
            slot_as_read.display()
        );
    };
    assert!(
        stderr.ends_with(format!("{}\n", the_slots_own.sentence).as_str()),
        "the refusal is the sentence for the slot read from the top for {rule:?}: {stderr}"
    );
    assert!(
        stderr.contains(CLONE_DATASET),
        "the refusal names the clone the slot's record binds for {rule:?}: {stderr}"
    );
    assert!(
        stderr.starts_with(the_root_rules_words(rule, &bound, sub.as_path()).as_str()),
        "the refusal carries what the root rule printed before it for {rule:?}, as a removal's does: {stderr}"
    );
    assert!(bound.slot.is_dir(), "{rule:?}: nothing was moved");
    remove(bound.root.as_path());
}

/// A bound slot's move below the top is refused with the root rule off.
#[test]
fn below_the_top_behind_a_shell_alias_a_move_is_refused_with_the_root_rule_off() {
    a_moves_refusal_is_reached_below_the_top(
        "entry-slot-below-top-move-rule-off",
        PastTheRootRule::Off,
    );
}

/// A bound slot's move below the top is refused with the root rule at warn.
#[test]
fn below_the_top_behind_a_shell_alias_a_move_is_refused_with_the_root_rule_at_warn() {
    a_moves_refusal_is_reached_below_the_top(
        "entry-slot-below-top-move-rule-warn",
        PastTheRootRule::Warn,
    );
}

/// A bound slot's move below the top is refused behind the wrapper's own flag.
#[test]
fn below_the_top_behind_a_shell_alias_a_move_is_refused_behind_the_wrappers_flag() {
    a_moves_refusal_is_reached_below_the_top(
        "entry-slot-below-top-move-rule-flag",
        PastTheRootRule::Flag,
    );
}

/// What:
///  A bound slot's prune typed below the top behind a shell alias is refused,
///  and the refusal carries what the root rule printed before it.
/// Why:
///  The prune's refusal was built beside the lines the pass had already written,
///  so a person told by the rule at `warn` read the prune's own report alone;
///  the pass writes those lines into the same standard error the refusal ends in now
///  (#6624).
///  A link stands where the pointer was,
/// so the pass refuses instead of writing it back,
///  which is the arm that has something to print.
fn a_prunes_refusal_is_reached_below_the_top(
    name: &str,
    rule: PastTheRootRule,
) {
    let (bound, sub): (RegisteredSlot, PathBuf) = a_bound_slot_watched_from_below(name, rule);
    std::fs::remove_file(bound.slot.join(".git")).expect("the pointer goes");
    std::os::unix::fs::symlink(bound.root.join("elsewhere"), bound.slot.join(".git"))
        .expect("a link stands where the pointer was");
    let words: Vec<OsString> =
        typed_below_the_top(sub.as_path(), rule, &["-c", ALIAS_PRUNES, "prwt"]);
    let (code, stderr): (i32, String) = stopped(plan_invocation(
        words.as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    assert_eq!(
        code,
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
        "the prune below the top is refused with {rule:?} letting it past the root rule: {stderr}"
    );
    assert!(
        stderr.starts_with(the_root_rules_words(rule, &bound, sub.as_path()).as_str()),
        "the refusal carries what the root rule printed before it for {rule:?}: {stderr}"
    );
    assert!(
        stderr.contains("nothing was pruned"),
        "the refusal is the pass's own report for {rule:?}: {stderr}"
    );
    std::fs::remove_file(bound.slot.join(".git")).expect("the planted link goes");
    remove(bound.root.as_path());
}

/// A bound slot's prune below the top is refused at warn,
/// and the rule's finding and its warn-unsafe line print before the refusal.
#[test]
fn below_the_top_behind_a_shell_alias_a_prune_is_refused_with_the_root_rule_at_warn() {
    a_prunes_refusal_is_reached_below_the_top(
        "entry-slot-below-top-prune-rule-warn",
        PastTheRootRule::Warn,
    );
}
///  read from the top of the working tree where Git runs the alias's command.
/// Why:
///  `parse_move_source` resolves its source with the removal's own operand rule
///  (`worktree_remove_registry::path_git_picks_for_operand` first,
///  then `start.join(operand)`),
///  so the move has the removal's gap and the removal's answer:
///  an operand that is not the end of the registered path is read from the directory Git runs the command in,
///  which for a `!` alias is the top of the working tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cwd `<root>`, `-C <root>/repository` alias `mvwt ./../one ../moved` => refused
/// ```
#[test]
fn a_bound_slots_move_reads_its_operand_where_git_runs_the_alias() {
    let bound: RegisteredSlot = a_bound_slot_for_a_shell_alias("entry-slot-move-alias-directory");
    let spellings: Vec<Vec<OsString>> = vec![
        started_in(
            bound.repository.as_path(),
            &["-c", ALIAS_MOVES, "mvwt", "../one", "../moved"],
        ),
        started_in(
            bound.repository.as_path(),
            &["-c", ALIAS_MOVES, "mvwt", "./../one", "../moved"],
        ),
        // The direct spelling of the same source from the directory Git runs it in.
        started_in(
            bound.repository.as_path(),
            &["worktree", "move", "../one", "../moved"],
        ),
    ];
    for words in &spellings {
        let (code, stderr): (i32, String) = stopped(plan_invocation(
            words.as_slice(),
            &[],
            &inputs(bound.root.as_path()),
        ));
        assert_eq!(
            code,
            crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
            "the move is refused for {words:?}: {stderr}"
        );
        assert!(
            stderr.contains("`git worktree move` is refused"),
            "{words:?}: {stderr}"
        );
        assert!(bound.slot.is_dir(), "{words:?}: nothing was moved");
    }
    remove(bound.root.as_path());
}

/// What:
///  A prune behind a shell alias restores the pointer,
///  because the prune's own rule reads no operand and so no directory.
/// Why:
///  The removal and the move resolve an operand against where Git runs it,
///  and the prune's pass reads only the command word and the common directory
///  (`entry_zfs_slot_commands::before_a_prune`).
///  The reader the three share is the same,
///  so this control shows that fixing the two operand rules changes nothing about the third.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cwd `<root>`, `-C <root>/repository` alias `prwt` => the pointer stands again before Git runs
/// ```
#[test]
fn a_prune_behind_a_shell_alias_restores_the_pointer() {
    let bound: RegisteredSlot = a_bound_slot_for_a_shell_alias("entry-slot-prune-alias-directory");
    let words: Vec<OsString> =
        started_in(bound.repository.as_path(), &["-c", ALIAS_PRUNES, "prwt"]);
    std::fs::remove_file(bound.slot.join(".git")).expect("the pointer goes");
    let action: Action = plan_invocation(words.as_slice(), &[], &inputs(bound.root.as_path()));
    assert!(
        matches!(action, Action::Forward { .. }),
        "the pass lets the prune run: {action:?}"
    );
    assert_eq!(
        std::fs::read(bound.slot.join(".git")).expect("the pointer the pass wrote back"),
        bound.pointer,
        "the pointer stands again before Git runs"
    );
    remove(bound.root.as_path());
}

/// What:
///  A bound slot's removal behind a chain of aliases one link longer than the reading follows is left to Git,
///  exactly as an alias whose value the wrapper cannot read is,
///  and no refusal is read from the words the reading stopped on.
/// Why:
///  The chain stopped one link before its end,
///  so its words are not the command Git runs;
///  the reading says so (`Route::Unread`),
///  and what the wrapper does with a command it cannot read is the open choice of
///  `doc/planning/cli-git-slot-refusals-and-shell-aliases-they-cannot-read.md`,
///  whose option C is to leave it to Git.
///  This control pins that a shape left unread reaches Git unchanged and gains no refusal of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = aChainOfAliases(MAX_ALIAS_EXPANSIONS + 1, 'worktree remove', ['-f', '-f', 'one']);
/// expect(planInvocation(words)).toEqual({ kind: 'forward' });
/// ```
#[test]
fn a_removal_behind_a_chain_past_the_reading_is_left_to_git() {
    let bound: RegisteredSlot =
        a_bound_slot_for_a_shell_alias("entry-slot-removal-chain-past-the-reading");
    let mut chained: Vec<OsString> = started_in(bound.repository.as_path(), &[]);
    chained.extend(a_chain_of_aliases(
        MAX_ALIAS_EXPANSIONS + 1,
        "worktree remove",
        &["-f", "-f", "one"],
    ));
    let action: Action = plan_invocation(chained.as_slice(), &[], &inputs(bound.root.as_path()));
    assert!(
        matches!(action, Action::Forward { .. }),
        "a chain the reading cannot follow reaches Git unchanged: {action:?}"
    );
    assert!(bound.slot.is_dir(), "the planning removed nothing");
    remove(bound.root.as_path());
}

/// What:
///  A bare `!git worktree remove`,
/// `move` and `prune` whose caller's words name another repository read that repository's records,
///  not the ones beside the caller.
/// Why:
///  The alpha.50 review's M1 argued by the same construction that the slot refusals take the
///  records from `common_dir` of the caller's location while the operand is read with the nested `-C`:
///  a caller in a repository that holds no record could let a bound slot in another repository be removed,
///  and a caller beside a record could refuse a worktree no record binds.
///  The caller's repository holds a plain registered worktree named `one` and no binding record;
///  the repository its words name holds the bound slot of that same name.
///  Before the change the planning read the caller's common directory for every arm,
///  so the removal was forwarded and the prune restored nothing.
#[test]
fn a_slot_command_behind_a_shell_alias_reads_the_records_of_the_repository_its_words_name() {
    let caller: RegisteredSlot = a_registered_slot("entry-slot-alias-other-repository-caller");
    let bound: RegisteredSlot =
        a_bound_slot_for_a_shell_alias("entry-slot-alias-other-repository-bound");
    let named: String = bound.repository.to_str().expect("utf-8").to_string();
    let removal: Vec<OsString> = started_in(
        caller.repository.as_path(),
        &[
            "-c",
            "alias.rmwt=!git",
            "rmwt",
            "-C",
            named.as_str(),
            "worktree",
            "remove",
            "-f",
            "-f",
            "one",
        ],
    );
    let facts: CopyFacts = settled_facts(plan_invocation(
        removal.as_slice(),
        &[],
        &inputs(caller.root.as_path()),
    ));
    assert_eq!(
        facts.common_dir.as_deref(),
        Some(bound.common.as_path()),
        "the removal reads the records of the repository its words name"
    );
    let slot_as_read: PathBuf =
        std::fs::canonicalize(bound.slot.as_path()).expect("the slot's path reads");
    assert_eq!(
        facts.removal_target.as_deref(),
        Some(slot_as_read.as_path()),
        "the removal reads the slot of the repository its words name"
    );
    let stderr: String = the_refusals_report(run_the_removal(&facts, removal.as_slice()));
    assert!(
        stderr.contains("a whole managed clone is bound to this slot"),
        "the removal of that slot is refused: {stderr}"
    );
    // The move reads the same repository's records.
    let moved: Vec<OsString> = started_in(
        caller.repository.as_path(),
        &[
            "-c",
            "alias.mvwt=!git",
            "mvwt",
            "-C",
            named.as_str(),
            "worktree",
            "move",
            "one",
            "../moved",
        ],
    );
    let (code, move_stderr): (i32, String) = stopped(plan_invocation(
        moved.as_slice(),
        &[],
        &inputs(caller.root.as_path()),
    ));
    assert_eq!(
        code,
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
        "the move of that slot is refused: {move_stderr}"
    );
    assert!(
        move_stderr.contains("`git worktree move` is refused"),
        "{move_stderr}"
    );
    // The prune's pass restores that repository's pointer, which nothing else would write back.
    std::fs::remove_file(bound.slot.join(".git")).expect("the pointer goes");
    let pruned: Vec<OsString> = started_in(
        caller.repository.as_path(),
        &[
            "-c",
            "alias.prwt=!git",
            "prwt",
            "-C",
            named.as_str(),
            "worktree",
            "prune",
        ],
    );
    let action: Action = plan_invocation(pruned.as_slice(), &[], &inputs(caller.root.as_path()));
    match action {
        Action::Forward {
            stderr: notices,
            ..
        } => assert!(
            notices.contains("restored the pointer"),
            "the prune's pass wrote that repository's pointer: {notices}"
        ),
        other => panic!("the prune is forwarded after its pass: {other:?}"),
    }
    assert_eq!(
        std::fs::read(bound.slot.join(".git")).expect("the pointer the pass wrote back"),
        bound.pointer,
        "the pointer of the repository the words name stands again"
    );
    assert!(bound.slot.is_dir(), "nothing was removed");
    remove(caller.root.as_path());
    remove(bound.root.as_path());
}

/// What:
///  A real Git stand-in whose answer to "where does this alias's shell run" never comes,
///  and which runs the real Git for every other question.
/// Why:
///  `alias_run_directory` answers nothing when Git cannot be asked,
///  and a step that outlasts its bound is one way to reach that state from a control:
///  the stand-in hangs on that one question,
///  and the bound the control hands its body makes the wrapper end it and answer nothing.
///  Every other question,
/// the alias's own configuration read included,
/// reaches the real Git,
///  so the alias is read and only the directory is missing.
fn a_git_that_never_answers_where_an_alias_runs(root: &Path) {
    let shim: PathBuf = root.join("git");
    let script: String = format!(
        "#!/bin/sh\ncase \"$*\" in\n  *--is-bare-repository*) ;;\n  *--show-prefix*) exec /usr/bin/sleep 60 ;;\nesac\nexec {REAL_GIT} \"$@\"\n"
    );
    executable(shim.as_path(), script.as_bytes());
}

/// What:
///  A bound slot's removal behind a `!` alias whose shell's directory Git never answered is refused,
///  with words that say what could not be read.
/// Why:
///  The alpha.50 review's L2:
///  `alias_run_directory` answers nothing,
///  the slot's start is then nothing,
///  and the removal is forwarded with no refusal read at all,
///  so a bound slot's registration goes.
///  The owner's answers of 2026-11-26 refuse every slot command the wrapper cannot prove safe
///  (`doc/decision/cli-git-alpha-47-release-pass-two-removal-answers.md`),
///  and this pick is the coordinating session's reading of them,
/// open to the owner's veto.
///  The child bound is a fact of the whole process,
/// so this control runs its body in a child whose environment sets it,
/// and the stand-in's own sleep ends by itself if the wrapper ever fails to.
#[test]
fn a_slot_command_the_wrapper_could_not_place_is_refused_at_the_command() {
    let control: &str = "a_slot_command_the_wrapper_could_not_place_is_refused_at_the_command";
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own(
        module_path!(),
        control,
        &[(
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::kinds_of_git_step::CHILD_WAIT_VARIABLE,
            std::ffi::OsStr::new("4"),
        )],
        &[],
        || {
            let bound: RegisteredSlot =
                a_bound_slot_for_a_shell_alias("entry-slot-alias-unplaced-directory");
            a_git_that_never_answers_where_an_alias_runs(bound.root.as_path());
            let mut resolution: ResolutionInputs = inputs(bound.root.as_path());
            // `PATH` holds directories, and the stand-in is the `git` in the fixture's own.
            resolution.path = bound.root.as_os_str().to_os_string();
            let words: Vec<OsString> = started_in(
                bound.repository.as_path(),
                &["-c", ALIAS_REMOVES, "rmwt", "-f", "-f", "one"],
            );
            let (code, stderr): (i32, String) = stopped(plan_invocation(
                words.as_slice(),
                &[],
                &resolution,
            ));
            assert_eq!(
                code,
                crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
                "a removal nothing could place is refused: {stderr}"
            );
            assert!(
                stderr.contains("could not be asked where that alias's shell runs"),
                "the refusal says what could not be read: {stderr}"
            );
            assert!(
                stderr.contains("git -C <repository> worktree remove"),
                "the refusal names the spelling the wrapper reads: {stderr}"
            );
            assert!(bound.slot.is_dir(), "nothing was removed");
            remove(bound.root.as_path());
        },
    );
}

/// What:
///  One fixture bare repository with one real registration of one slot beside it,
///  made the way an add makes one:
///  a commit in a clone source,
///  a bare clone of it,
///  and `git worktree add` from that bare repository.
/// Why:
///  Issue 6625 names a bare repository as a shape no control stood in.
///  Its records live in the bare repository's own directory,
///  which Git names as that repository's common directory although no worktree of it is named that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bare = aBoundSlotInABareRepository('name'); // repository, common, slot, registration, pointer
/// ```
fn a_bound_slot_in_a_bare_repository(name: &str) -> RegisteredSlot {
    let root: PathBuf = fixture(name);
    // The repository the bare one is cloned from holds the commit `worktree add` needs.
    let source: PathBuf = repository(root.as_path(), "source");
    let bare: PathBuf = root.join("bare.git");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        root.as_path(),
        &[
            "clone",
            "--bare",
            "--quiet",
            source.to_str().expect("the fixture's path is UTF-8"),
            bare.to_str().expect("the fixture's path is UTF-8"),
        ],
    );
    let slot: PathBuf = root.join("one");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        bare.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            slot.to_str().expect("the fixture's path is UTF-8"),
            "HEAD",
        ],
    );
    // `.expect(...)` unwraps the read or panics with this sentence, which is the control's own failure to see.
    let pointer: Vec<u8> = std::fs::read(slot.join(".git")).expect("the pointer Git wrote reads");
    let registration: PathBuf = bare.join("worktrees").join("one");
    return RegisteredSlot {
        root,
        repository: bare.clone(),
        common: bare,
        slot,
        registration,
        pointer,
    };
}

/// One bare fixture whose slot a readable binding record binds,
///  which is the state every refusal below is about.
fn a_bare_slot_bound_to_a_clone(name: &str) -> RegisteredSlot {
    let bound: RegisteredSlot = a_bound_slot_in_a_bare_repository(name);
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    return bound;
}

/// What:
///  One fixture whose bound slot stands in a shape no worktree names,
///  as the fixture maker that builds it.
/// Why:
///  The Git directory of a repository and a bare repository differ only in which directory holds the records,
///  so one control body serves both and each maker says how its repository is made.
type ASlotApartFromATop = fn(&str) -> RegisteredSlot;

/// What:
///  One way a control types a slot command apart from the top of a worktree.
/// Why:
///  The two spellings reach the command by different readings:
///  the direct one runs in the directory the caller's options reach,
///  and the alias one runs in the shell Git starts,
///  whose directory is a second question Git answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TypedApartFromATop = 'direct' | 'behind-a-shell-alias';
/// ```
#[derive(Clone, Copy, Debug)]
enum TypedApartFromATop {
    /// The command as Git receives it.
    Direct,
    /// The command the shell of a `!` alias runs.
    BehindAShellAlias,
}

/// What:
///  The words one slot command is typed with in `typed_in`,
///  apart from the top of a worktree:
///  the command's own words for the direct spelling,
///  and the `-c` value that names the command for the alias spelling.
///  `command` and `operands` borrow the command's words and the words after it.
/// Why:
///  The two spellings must name the same worktree from the directory Git runs the command in,
///  so only the directory reading can change which worktree is named.
///  A `!` alias's value already holds the command
///  (`alias.rmwt=!git worktree remove`),
///  and Git appends the caller's own words after it,
///  so the alias spelling adds the operands alone and never the command twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = typedApartFromATop(typedIn, 'behind-a-shell-alias', ['worktree', 'remove'], alias, 'rmwt', ['-f', '-f', operand]);
/// ```
fn typed_apart_from_a_top(
    typed_in: &Path,
    typed: TypedApartFromATop,
    command: &[&str],
    alias: &str,
    alias_name: &str,
    operands: &[&str],
) -> Vec<OsString> {
    // `mut` lets each spelling build its own words before the operands are added.
    let mut words: Vec<&str> = Vec::new();
    match typed {
        TypedApartFromATop::Direct => words.extend(command),
        TypedApartFromATop::BehindAShellAlias => {
            words.push("-c");
            words.push(alias);
            words.push(alias_name);
        }
    }
    words.extend(operands);
    return started_in(typed_in, words.as_slice());
}

/// What:
///  The operand a command typed in `typed_in` names the fixture's slot by:
///  one `..` for each folder `typed_in` stands below `root`,
/// then the slot's name.
/// Why:
///  A relative operand is what makes the start directory decide which worktree is named,
///  and a path that ends in `../one` is no suffix of the slot's registered path,
///  so Git's own match by the last components of a registered path picks nothing
///  and the directory alone decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const operand = theSlotsPathFrom(typedIn, root); // '../../one' for a Git directory
/// ```
fn the_slots_path_from(
    typed_in: &Path,
    root: &Path,
    last_name: &str,
) -> String {
    let below: &Path = typed_in
        .strip_prefix(root)
        .expect("the typed directory stands under the fixture root");
    // `String::new()` is an empty owned string, which the loop below appends steps to.
    let mut operand: String = String::new();
    for _ in below.components() {
        operand.push_str("../");
    }
    operand.push_str(last_name);
    return operand;
}

/// What:
///  The report of the removal of the fixture's bound slot,
///  read from the words a control hands it.
/// Why:
///  The planning and the settled run both have to agree that the slot is named,
///  so a control reads the plan first and then the refusal the run prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = theRefusalOfTheRemoval(words, bound); // the report a person reads
/// ```
fn the_refusal_of_the_removal(
    words: &[OsString],
    bound: &RegisteredSlot,
) -> String {
    let facts: CopyFacts =
        settled_facts(plan_invocation(words, &[], &inputs(bound.root.as_path())));
    assert_eq!(
        facts.common_dir.as_deref(),
        Some(bound.common.as_path()),
        "the refusal reads the records of the repository the command stands in for {words:?}"
    );
    // `.expect(...)` unwraps the canonical path or fails with this sentence.
    let slot_as_read: PathBuf =
        std::fs::canonicalize(bound.slot.as_path()).expect("the slot's path reads");
    assert_eq!(
        facts.removal_target.as_deref(),
        Some(slot_as_read.as_path()),
        "the reading names the bound slot for {words:?}"
    );
    return the_refusals_report(run_the_removal(&facts, words));
}

/// What:
///  The refusal one removal typed at the top of the slot's own worktree gets,
///  which is the answer every spelling below must reach.
/// Why:
///  A shape's refusal is the same refusal only when the same words come out of it,
///  so the control reads the words rather than a sentence of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expected = theRemovalRefusalAtTheTop(bound);
/// ```
fn the_removal_refusal_at_the_top(bound: &RegisteredSlot) -> String {
    let words: Vec<OsString> = started_in(
        bound.slot.as_path(),
        &["worktree", "remove", "-f", "-f", "../one"],
    );
    return the_refusal_of_the_removal(words.as_slice(), bound);
}

/// What:
///  The stop one move answers with,
/// as the status and the report a person reads.
/// Why:
///  The move's refusal ends the command rather than settling a run around Git,
///  so its two answers come from the planning itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [code, reported] = theStopOfTheMove(words, bound);
/// ```
fn the_stop_of_the_move(
    words: &[OsString],
    bound: &RegisteredSlot,
) -> (i32, String) {
    return stopped(plan_invocation(words, &[], &inputs(bound.root.as_path())));
}

/// What:
///  A bound slot's removal typed in a Git directory or in a bare repository is
///  refused with the words the same removal gets at the top of the slot's own worktree.
/// Why:
///  Issue 6625:
/// no control stood in either shape,
///  and the plant that reddened the controls below the top of a worktree changes nothing here,
///  because the reading those shapes need is the records' own directory rather
///  than a top of a working tree.
///  Every operand here is a path rather than the slot's last name,
///  so the registry's own match reads none of them and the directory alone decides which worktree is named.
fn a_removals_refusal_is_reached_apart_from_a_top(
    name: &str,
    make: ASlotApartFromATop,
    typed: TypedApartFromATop,
) {
    let bound: RegisteredSlot = make(name);
    let typed_in: PathBuf = bound.common.clone();
    let operand: String = the_slots_path_from(typed_in.as_path(), bound.root.as_path(), "one");
    let words: Vec<OsString> = typed_apart_from_a_top(
        typed_in.as_path(),
        typed,
        &["worktree", "remove"],
        ALIAS_REMOVES,
        "rmwt",
        &["-f", "-f", operand.as_str()],
    );
    let expected: String = the_removal_refusal_at_the_top(&bound);
    let report: String = the_refusal_of_the_removal(words.as_slice(), &bound);
    assert_eq!(
        report,
        expected,
        "the removal typed in {} is refused with the words the top gets, tried as {typed:?}",
        typed_in.display()
    );
    assert!(
        report.contains("a whole managed clone is bound to this slot"),
        "the refusal names the slot's clone: {report}"
    );
    assert!(bound.slot.is_dir(), "nothing was removed");
    assert!(bound.registration.is_dir(), "the registration stands");
    remove(bound.root.as_path());
}

/// What:
///  A bound slot's move typed in a Git directory or in a bare repository is
///  refused with the words the same move gets at the top of the slot's own worktree.
/// Why:
///  The move's source operand is resolved against the directory Git runs the command in,
///  so the two shapes reach the refusal only when the records' directory and the source's directory are both read.
fn a_moves_refusal_is_reached_apart_from_a_top(
    name: &str,
    make: ASlotApartFromATop,
    typed: TypedApartFromATop,
) {
    let bound: RegisteredSlot = make(name);
    let typed_in: PathBuf = bound.common.clone();
    let operand: String = the_slots_path_from(typed_in.as_path(), bound.root.as_path(), "one");
    let elsewhere: String = the_slots_path_from(typed_in.as_path(), bound.root.as_path(), "moved");
    let words: Vec<OsString> = typed_apart_from_a_top(
        typed_in.as_path(),
        typed,
        &["worktree", "move"],
        ALIAS_MOVES,
        "mvwt",
        &[operand.as_str(), elsewhere.as_str()],
    );
    let at_the_top: Vec<OsString> = started_in(
        bound.slot.as_path(),
        &["worktree", "move", "../one", "../moved"],
    );
    let expected: (i32, String) = the_stop_of_the_move(at_the_top.as_slice(), &bound);
    let reported: (i32, String) = the_stop_of_the_move(words.as_slice(), &bound);
    assert_eq!(
        reported,
        expected,
        "the move typed in {} is refused with the words the top gets, tried as {typed:?}",
        typed_in.display()
    );
    assert_eq!(
        reported.0,
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
        "the refusal is the wrapper's own status: {}",
        reported.1
    );
    assert!(
        reported.1.contains("`git worktree move` is refused"),
        "the move's own sentence: {}",
        reported.1
    );
    assert!(bound.slot.is_dir(), "nothing was moved");
    remove(bound.root.as_path());
}

/// What:
///  A link stands where the slot's pointer was,
///  which is the state the prune's pass cannot restore and therefore refuses.
/// Why:
///  A deleted pointer is put back from the record and the prune goes on,
///  so only a pointer nothing restores stops it before Git runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unlink(slot + '/.git'); symlink(root + '/elsewhere', slot + '/.git');
/// ```
fn a_link_stands_where_the_pointer_was(bound: &RegisteredSlot) {
    let at: PathBuf = bound.slot.join(".git");
    // `if ... .is_ok()` removes whatever stands there, so a second call plants the same state again.
    if std::fs::symlink_metadata(at.as_path()).is_ok() {
        std::fs::remove_file(at.as_path()).expect("the pointer or the link goes");
    }
    std::os::unix::fs::symlink(bound.root.join("elsewhere"), at.as_path())
        .expect("a link stands where the pointer was");
}

/// What:
///  A bound slot's prune typed in a Git directory or in a bare repository is refused,
///  with the pass's own report,
///  and nothing was written.
/// Why:
///  The prune's pass reads the records of the repository the command names and no operand,
///  so a prune typed in either shape reads that repository's records.
///  The same prune typed at the top of the slot's own worktree cannot stand beside these two as a comparison:
///  a pointer that no longer resolves to its registration is exactly what makes
///  the slot's own directory stop being a worktree,
///  so the top of that worktree cannot be stood in while the plant is in place
///  (measured 2026-11-27:
///  `-C <slot> worktree prune` with a link at the pointer resolves no repository at all and is forwarded).
///  Both spellings in the shape must therefore agree with each other.
fn a_prunes_refusal_is_reached_apart_from_a_top(
    name: &str,
    make: ASlotApartFromATop,
    typed: TypedApartFromATop,
) {
    let bound: RegisteredSlot = make(name);
    let typed_in: PathBuf = bound.common.clone();
    a_link_stands_where_the_pointer_was(&bound);
    let words: Vec<OsString> = typed_apart_from_a_top(
        typed_in.as_path(),
        typed,
        &["worktree", "prune"],
        ALIAS_PRUNES,
        "prwt",
        &[],
    );
    // The other spelling of the same command in the same shape, which must answer the same.
    let other: TypedApartFromATop = match typed {
        TypedApartFromATop::Direct => TypedApartFromATop::BehindAShellAlias,
        TypedApartFromATop::BehindAShellAlias => TypedApartFromATop::Direct,
    };
    let others_words: Vec<OsString> = typed_apart_from_a_top(
        typed_in.as_path(),
        other,
        &["worktree", "prune"],
        ALIAS_PRUNES,
        "prwt",
        &[],
    );
    let refused: (i32, String) = the_stop_of_the_move(words.as_slice(), &bound);
    assert_eq!(
        refused.0,
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::REFUSAL_STATUS,
        "the prune typed in {} is refused as {typed:?}: {}",
        typed_in.display(),
        refused.1
    );
    assert!(
        refused.1.contains("nothing was pruned"),
        "the pass's own report: {}",
        refused.1
    );
    assert_eq!(
        refused,
        the_stop_of_the_move(others_words.as_slice(), &bound),
        "the other spelling of the same prune in the same shape answers the same"
    );
    assert!(
        std::fs::symlink_metadata(bound.slot.join(".git"))
            .expect("the pointer's name reads")
            .file_type()
            .is_symlink(),
        "the refusal wrote nothing, so the planted link still stands"
    );
    assert!(bound.registration.is_dir(), "the registration stands");
    remove(bound.root.as_path());
}

/// A removal typed in a repository's Git directory is refused as at the top.
#[test]
fn a_removal_in_a_git_directory_is_refused_as_at_the_top() {
    a_removals_refusal_is_reached_apart_from_a_top(
        "entry-slot-git-directory-removal",
        a_bound_slot_for_a_shell_alias,
        TypedApartFromATop::Direct,
    );
}

/// A removal behind a shell alias in a repository's Git directory is refused as at the top.
#[test]
fn a_removal_behind_a_shell_alias_in_a_git_directory_is_refused_as_at_the_top() {
    a_removals_refusal_is_reached_apart_from_a_top(
        "entry-slot-git-directory-removal-alias",
        a_bound_slot_for_a_shell_alias,
        TypedApartFromATop::BehindAShellAlias,
    );
}

/// A move typed in a repository's Git directory is refused as at the top.
#[test]
fn a_move_in_a_git_directory_is_refused_as_at_the_top() {
    a_moves_refusal_is_reached_apart_from_a_top(
        "entry-slot-git-directory-move",
        a_bound_slot_for_a_shell_alias,
        TypedApartFromATop::Direct,
    );
}

/// A move behind a shell alias in a repository's Git directory is refused as at the top.
#[test]
fn a_move_behind_a_shell_alias_in_a_git_directory_is_refused_as_at_the_top() {
    a_moves_refusal_is_reached_apart_from_a_top(
        "entry-slot-git-directory-move-alias",
        a_bound_slot_for_a_shell_alias,
        TypedApartFromATop::BehindAShellAlias,
    );
}

/// A prune typed in a repository's Git directory is refused.
#[test]
fn a_prune_in_a_git_directory_is_refused() {
    a_prunes_refusal_is_reached_apart_from_a_top(
        "entry-slot-git-directory-prune",
        a_bound_slot_for_a_shell_alias,
        TypedApartFromATop::Direct,
    );
}

/// A prune behind a shell alias in a repository's Git directory is refused.
#[test]
fn a_prune_behind_a_shell_alias_in_a_git_directory_is_refused() {
    a_prunes_refusal_is_reached_apart_from_a_top(
        "entry-slot-git-directory-prune-alias",
        a_bound_slot_for_a_shell_alias,
        TypedApartFromATop::BehindAShellAlias,
    );
}

/// A removal typed in a bare repository is refused as at the top.
#[test]
fn a_removal_in_a_bare_repository_is_refused_as_at_the_top() {
    a_removals_refusal_is_reached_apart_from_a_top(
        "entry-slot-bare-removal",
        a_bare_slot_bound_to_a_clone,
        TypedApartFromATop::Direct,
    );
}

/// A removal behind a shell alias in a bare repository is refused as at the top.
#[test]
fn a_removal_behind_a_shell_alias_in_a_bare_repository_is_refused_as_at_the_top() {
    a_removals_refusal_is_reached_apart_from_a_top(
        "entry-slot-bare-removal-alias",
        a_bare_slot_bound_to_a_clone,
        TypedApartFromATop::BehindAShellAlias,
    );
}

/// A move typed in a bare repository is refused as at the top.
#[test]
fn a_move_in_a_bare_repository_is_refused_as_at_the_top() {
    a_moves_refusal_is_reached_apart_from_a_top(
        "entry-slot-bare-move",
        a_bare_slot_bound_to_a_clone,
        TypedApartFromATop::Direct,
    );
}

/// A move behind a shell alias in a bare repository is refused as at the top.
#[test]
fn a_move_behind_a_shell_alias_in_a_bare_repository_is_refused_as_at_the_top() {
    a_moves_refusal_is_reached_apart_from_a_top(
        "entry-slot-bare-move-alias",
        a_bare_slot_bound_to_a_clone,
        TypedApartFromATop::BehindAShellAlias,
    );
}

/// A prune typed in a bare repository is refused.
#[test]
fn a_prune_in_a_bare_repository_is_refused() {
    a_prunes_refusal_is_reached_apart_from_a_top(
        "entry-slot-bare-prune",
        a_bare_slot_bound_to_a_clone,
        TypedApartFromATop::Direct,
    );
}

/// A prune behind a shell alias in a bare repository is refused.
#[test]
fn a_prune_behind_a_shell_alias_in_a_bare_repository_is_refused() {
    a_prunes_refusal_is_reached_apart_from_a_top(
        "entry-slot-bare-prune-alias",
        a_bare_slot_bound_to_a_clone,
        TypedApartFromATop::BehindAShellAlias,
    );
}

/// What:
///  A bound slot's removal behind a `!` alias whose caller named the repository before the alias name
///  reads that repository's records and is refused,
///  though the alias's own words name another directory.
/// Why:
///  Issue 6641's first class,
///  on the slot refusals:
///  `git --git-dir=<repository>/.git g -C <another repository> worktree remove -f -f one`
///  runs its nested Git with the caller's Git directory and the other directory's files,
///  so it deletes the bound slot's registration out of the repository the caller named.
///  A reading that dropped the options before the alias name asked the other directory's repository,
///  found no records there and forwarded the removal;
///  the round that fixed the guard argued this row from `entry.rs:376` and
///  `the_refusals_report` below is where it is run.
///  The row without those options is beside it as the control that the difference is the option and not the alias.
#[test]
fn a_bound_slots_removal_behind_a_place_the_caller_named_before_the_alias_is_refused() {
    let bound: RegisteredSlot =
        a_bound_slot_for_a_shell_alias("entry-slot-removal-place-before-the-alias");
    let elsewhere: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(
        bound.root.as_path(),
        "elsewhere",
    );
    let the_git_directory: &str = bound.common.to_str().expect("the fixture's path is UTF-8");
    let the_other_place: &str = elsewhere.to_str().expect("the fixture's path is UTF-8");
    // The words the finding names: the repository before the alias, another directory after it.
    let words: Vec<OsString> = text(&[
        "-c",
        "alias.prealias=!git",
        "--git-dir",
        the_git_directory,
        "prealias",
        "-C",
        the_other_place,
        "worktree",
        "remove",
        "-f",
        "-f",
        "one",
    ]);
    let facts: CopyFacts = settled_facts(plan_invocation(
        words.as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    assert_eq!(
        facts.common_dir.as_deref(),
        Some(bound.common.as_path()),
        "the refusal reads the records of the repository the caller named"
    );
    let stderr: String = the_refusals_report(run_the_removal(&facts, words.as_slice()));
    assert!(
        stderr.contains("a whole managed clone is bound to this slot"),
        "{words:?}: {stderr}"
    );
    // The direct spelling of the same words is refused as well.
    let directly: Vec<OsString> = text(&[
        "--git-dir",
        the_git_directory,
        "-C",
        the_other_place,
        "worktree",
        "remove",
        "-f",
        "-f",
        "one",
    ]);
    let direct_facts: CopyFacts = settled_facts(plan_invocation(
        directly.as_slice(),
        &[],
        &inputs(bound.root.as_path()),
    ));
    assert_eq!(
        direct_facts.common_dir.as_deref(),
        Some(bound.common.as_path()),
        "the direct spelling reads the same repository"
    );
    // Without the option before the alias name the words name the other repository alone, which holds no record.
    let without_the_option: Vec<OsString> = text(&[
        "-c",
        "alias.prealias=!git",
        "prealias",
        "-C",
        the_other_place,
        "worktree",
        "remove",
        "-f",
        "-f",
        "one",
    ]);
    assert!(
        matches!(
            plan_invocation(
                without_the_option.as_slice(),
                &[],
                &inputs(bound.root.as_path()),
            ),
            Action::Forward { .. }
        ),
        "the other repository holds no record, so that spelling is forwarded: this is the row the option changes"
    );
    assert!(bound.slot.is_dir(), "nothing was removed");
    remove(bound.root.as_path());
}
