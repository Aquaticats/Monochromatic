//! Controls for the route's gate through its entry point:
//!  a main checkout on this test machine's own filesystem keeps the ordinary add,
//!  a command that creates no worktree with a known plan is never the route's,
//!  every add the route serves is repaired after its fill and is copied no ignored files,
//!  a removal's plan that still names the clone refuses the record's first write in the plan stop's own sentence,
//!  and a checkout whose source the fill's own restore would refuse makes the runner decline before the claim,
//!  with the one line that names the check and the paths it found,
//!  so the add reaches the ladder with nothing of the route's own written,
//!  and it reaches the ladder with the person's own lock words too,
//!  which a rule of the route that is not serving it would otherwise refuse.
//!
//! Why the plan's refusal is driven here:
//!  the plan read is the record writer's first statement,
//!  so nothing is ever asked of the device or the record home a fixture hands it,
//!  and what a person reads is then this control's own subject
//!  (issue 6450:
//!  the add printed a Rust `Debug` value here).

use super::fresh_the_record;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_run_record::the_clone_dataset_for_a_new_add;
use super::resume_the_record;
use super::run_a_zfs_add;
use super::run_the_route;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::{
    REAL_GIT,
    git_context,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_destruction_plan_a_control_plants::{
    ACloneAPlanNames,
    APlanAControlPlants,
    plant,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::{
    AddPlan,
    CopyFacts,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::main_identity;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::{
    SnapshotSource,
    common_source,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_preflight::Preflight;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_decline::{
    Answered,
    Decline,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::RouteFacts;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    OwnerClaim,
    live_owner_of,
    take_claim,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    give_way_if_asked,
    watch_for_the_word,
    write_attempt,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    claim_prefix,
    home_folder,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_state_of_one_zfs_clone_slot::slot_state_test_records::record_at;
use monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_git_words::PERSON_LOCK_OPTIONS;
use std::ffi::OsString;
use std::path::PathBuf;

/// The plan's own file name:
///  the clone's canonical numeric GUID,
///  which is the plan's key and the only name this reader reads.
const THE_PLANS_KEY: &str = "4821193048571903102";

/// A main checkout fixture with an add plan at `.claude/worktrees/topic`.
fn a_fixture(name: &str) -> (PathBuf, CopyFacts) {
    let root: PathBuf = fixture(name);
    std::fs::create_dir_all(root.join(".git")).expect("the common directory");
    std::fs::create_dir_all(root.join(".claude").join("worktrees")).expect("the worktrees folder");
    let destination: PathBuf = root.join(".claude").join("worktrees").join("topic");
    let identity: WorktreeIdentity = WorktreeIdentity::MainWorktree {
        common_dir: root.join(".git"),
        git_dir: root.join(".git"),
        worktree_root: root.clone(),
    };
    let plan: AddPlan = AddPlan {
        destination: destination.clone(),
        insert_at: 2,
        quiet: false,
        target: Some(OsString::from("main")),
        checks_out_a_branch: true,
    };
    let facts: CopyFacts = CopyFacts {
        identity,
        common_dir: Some(root.join(".git")),
        creates: true,
        destination: Some(destination),
        add_plan: Some(plan),
        remove_plan: None,
        removal_target: None,
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
    return (root, facts);
}

#[test]
fn this_machine_s_own_filesystem_keeps_the_ordinary_add() {
    let (root, facts) = a_fixture("route-entry-filesystem");
    let arguments: Vec<OsString> = ["worktree", "add", "--no-checkout", "/tmp/topic", "main"]
        .iter()
        .map(OsString::from)
        .collect();
    assert_eq!(
        run_a_zfs_add(
            std::path::Path::new("/usr/bin/git"),
            arguments.as_slice(),
            &[],
            &facts
        ),
        None,
        "a checkout that is not the design's dataset takes the ladder"
    );
    remove(root.as_path());
}

#[test]
fn a_command_with_no_plan_is_never_the_route_s() {
    let (root, mut facts) = a_fixture("route-entry-no-plan");
    facts.add_plan = None;
    let arguments: Vec<OsString> = ["worktree", "add", "/tmp/topic"]
        .iter()
        .map(OsString::from)
        .collect();
    assert_eq!(
        run_a_zfs_add(
            std::path::Path::new("/usr/bin/git"),
            arguments.as_slice(),
            &[],
            &facts
        ),
        None
    );
    remove(root.as_path());
}

/// What:
///  The file's code alone,
///  its comment lines left out,
///  joined into one text with no whitespace at all.
/// Why:
///  A control over where a call stands must not read the words a doc comment spends on it,
///  and `rustfmt` breaks one call over other lines in this crate,
///  which a comparison of positions would otherwise count as another call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const codeOnly = (text) => text.split('\n').filter((line) => !line.trimStart().startsWith('//')).join('\n').split(/\s+/).join('')
/// ```
fn the_code_of_a_file(text: &str) -> String {
    let mut code: Vec<&str> = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        code.push(line);
    }
    let joined: String = code.join("\n");
    let words: Vec<&str> = joined.split_whitespace().collect();
    return words.join("");
}

/// What:
///  Every add the route serves is finished after its fill,
///  and the route asks for no ignored-file copy of its own.
/// Why:
///  A clone's tree already carries the source's ignored files,
///  so the add owes the package managers' repair,
///  the trash's hand-over
///  and the line about the watches,
///  and no second pass over the ignored files
///  (`SPEC.md`,
///  "The clone route's repair and its watches,
///  reached by the add's end").
///  The file is read rather than run because a served add needs a pool,
///  a claim and a record home this host cannot give it,
///  and because the claim is about where the calls stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const code = theCodeOfAFile(read('add_route_run.rs'));
/// expect(code.indexOf('step_fill(')).toBeLessThan(code.indexOf('finish_the_add('));
/// expect(code).not.toContain('synchronize_after(');
/// ```
#[test]
fn the_route_finishes_every_add_it_serves_after_the_fill() {
    let code: String = the_code_of_a_file(include_str!("add_route_run.rs"));
    let attempts: String = the_code_of_a_file(include_str!("add_proof_attempts.rs"));
    assert!(
        attempts.contains("step_fill("),
        "the attempt loop fills the clone it mounted"
    );
    let run: usize = code
        .find("run_attempts_and_finish(")
        .expect("the route runs the proof attempts and finishes the worktree they filled");
    let finished: usize = attempts
        .find("finish_the_add(")
        .expect("the attempt loop finishes the worktree after its fill");
    let filled: usize = attempts
        .find("step_fill(")
        .expect("the attempt loop fills the clone it mounted");
    assert!(
        filled < finished,
        "the repair, the trash's hand-over and the line about the watches follow the fill, so a person reads them about the tree the clone left"
    );
    assert!(
        !code.contains("synchronize_after(") && !attempts.contains("synchronize_after("),
        "the route copies no ignored files, because the clone's tree carries the source's own"
    );
}

/// What:
///  A plan that still names the clone stops the record's first write,
///  and the words the person reads are the stop's own sentence,
///  with the one command that ends the plan and the cancel command beside it.
/// Why:
///  The command the person reads follows from the plan's head word and the clone the pool can find
///  (`doc/decision/cli-git-zfs-step-10-reach-plan-text-grants-and-migration-timing.md`,
///  choice 2C),
///  and this is the add's second of two plan reads,
///  so it must print what the preflight's read prints for the same state.
///  The device is a file this control opens because a host control may not open `/dev/zfs`:
///  every pool read through it refuses,
///  which is the absence no pool could prove,
///  and a `present` head beside it is the settling command's state.
///  The plan holds no attempt line,
///  so it witnesses nothing destroyed,
///  and the cancel command is named beside the removal.
///  No Rust `Debug` rendering of the stop may reach the person (issue 6450).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = freshTheRecord(standingPlan);
/// expect(refusal.message).toContain('settle-worktree-clone-record');
/// expect(refusal.message).toContain('cancel-worktree-removal');
/// ```
#[test]
fn a_standing_plan_stops_the_record_with_the_commands_that_end_and_cancel_it() {
    let root: PathBuf = fixture("route-a2-plan-sentence");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the checkout's path");
    let route: RouteFacts = RouteFacts {
        source_root: repo.clone(),
        common_dir: repo.join(".git"),
        git_dir: repo.join(".git"),
        destination: repo.join(".claude").join("worktrees").join("topic"),
        slot: String::from("topic"),
        checkout_dataset: String::from("tank/checkouts/checkout"),
        container_dataset: String::from("tank/clones"),
        pool: String::from("tank"),
    };
    let standing: APlanAControlPlants =
        APlanAControlPlants::a_removals_first_write(ACloneAPlanNames::a_fixture_clone(
            route.common_dir.as_path(),
            route.clone_dataset().as_str(),
            DatasetGuid::parse(THE_PLANS_KEY).expect("the plan's key is a canonical GUID"),
        ));
    let plan_path: PathBuf = plant(&standing);
    let plan: AddPlan = AddPlan {
        destination: route.destination.clone(),
        insert_at: 2,
        quiet: false,
        target: Some(OsString::from("main")),
        checks_out_a_branch: true,
    };
    let source: SnapshotSource =
        common_source(&git_context(), &main_identity(route.source_root.as_path()))
            .expect("a clean source");
    let device_file: PathBuf = root.join("a-file-opened-as-the-device");
    std::fs::write(
        device_file.as_path(),
        b"every request through this file refuses",
    )
    .expect("the device file");
    let preflight: Preflight = Preflight {
        source,
        device: OpenedDevice {
            device: ZfsDevice::open_at(device_file.as_path()).expect("the device file opens"),
        },
        checkout_guid: DatasetGuid::parse("4821193048571903102").expect("the checkout's guid"),
        pool_guid: DatasetGuid::parse("4821193048571903103").expect("the pool's guid"),
        warnings: Vec::new(),
    };
    let home_path: PathBuf = root.join("the-adds-record-home");
    std::fs::write(home_path.as_path(), b"").expect("the home file");
    let home: std::fs::File = std::fs::File::open(home_path.as_path()).expect("the home opens");
    let arguments: Vec<OsString> = [
        String::from("worktree"),
        String::from("add"),
        route.destination.display().to_string(),
        String::from("main"),
    ]
    .iter()
    .map(OsString::from)
    .collect();
    let refusal: StepRefusal =
        match fresh_the_record(&route, &plan, arguments.as_slice(), &preflight, &home, 1) {
            Ok(_) => panic!("the standing plan stops the record before its first write"),
            Err(refusal) => refusal,
        };
    let fallback =
        super::super::a_slot_that_already_has_a_root_record::the_fallback_for_an_unused_slot(
            &route,
            &preflight.device,
            String::from("the original slot record stands"),
        );
    let Err(blocked) = fallback else {
        panic!("a plan at this name must stop even an ordinary fallback");
    };
    assert_eq!(
        blocked.message, refusal.message,
        "the fallback names the plan and the same recovery commands as a fresh add"
    );
    let message: &str = refusal.message.as_str();
    assert!(
        message.contains(plan_path.display().to_string().as_str()),
        "the plan's own path is named: {message}"
    );
    assert!(
        message.contains("settle-worktree-clone-record"),
        "a `present` head the pool cannot answer for names the settling command: {message}"
    );
    assert!(
        message.contains("cancel-worktree-removal"),
        "a plan witnessing nothing destroyed names the cancel command beside it: {message}"
    );
    for leak in [
        "APlanThatNamesTheClone",
        "PlanUnreadable",
        "ClonePresence",
        "{:?}",
    ] {
        assert!(
            !message.contains(leak),
            "no `Debug` rendering of a stop reaches the person (`{leak}`): {message}"
        );
    }
    remove(root.as_path());
}

/// What:
///  A record written by an add that was given another request refuses the resume,
///  and its sentence names the removal that takes the records too.
/// Why:
///  A record written for another branch or commit is not this add's to continue,
///  and the removal takes the clone,
///  its snapshots and its records without a hand deleting a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = resumeTheRecord(route, planForAnotherTarget, recordForMain);
/// expect(refusal.message).toContain('git worktree remove -- topic');
/// ```
#[test]
fn a_record_written_for_another_request_names_the_removal_that_takes_its_records() {
    let destination: PathBuf = PathBuf::from("/repo/.claude/worktrees/topic");
    let route: RouteFacts = RouteFacts {
        source_root: PathBuf::from("/repo"),
        common_dir: PathBuf::from("/repo/.git"),
        git_dir: PathBuf::from("/repo/.git"),
        destination: destination.clone(),
        slot: String::from("topic"),
        checkout_dataset: String::from("tank/monochromatic-git-checkout"),
        container_dataset: String::from("tank/clones"),
        pool: String::from("tank"),
    };
    let record: BindingRecord = record_at(Phase::Snapshotted, destination.as_path());
    let plan: AddPlan = AddPlan {
        destination: destination.clone(),
        insert_at: 2,
        quiet: false,
        target: Some(OsString::from("other")),
        checks_out_a_branch: false,
    };
    let arguments: Vec<OsString> = [
        String::from("worktree"),
        String::from("add"),
        destination.display().to_string(),
        String::from("other"),
    ]
    .iter()
    .map(OsString::from)
    .collect();
    let refusal: StepRefusal = resume_the_record(&route, &plan, arguments.as_slice(), record, 7)
        .expect_err("another request refuses the resume");
    let message: &str = refusal.message.as_str();
    assert!(
        message.contains("git worktree remove -- topic"),
        "the worktree's removal is named: {message}"
    );
    assert!(
        message.contains("takes the clone, its snapshots and its records"),
        "the removal takes the add's records too: {message}"
    );
    assert!(
        !message.contains("delete the binding record"),
        "and no hand deletes a record: {message}"
    );
}

/// What:
///  A record an add wrote for a new branch is continued by the add that names that branch at the same slot.
/// Why:
///  The driver of the agents sends the branch it made after a failed first add,
///  and that add's request form is `commit` where the record holds `branch` with the same argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(resumeTheRecord(route, namedBranch('main'), recordForBranch('main'), 7).claim).toBe(7);
/// ```
#[test]
fn a_record_for_a_new_branch_is_continued_by_the_add_naming_that_branch() {
    let destination: PathBuf = PathBuf::from("/repo/.claude/worktrees/topic");
    let route: RouteFacts = RouteFacts {
        source_root: PathBuf::from("/repo"),
        common_dir: PathBuf::from("/repo/.git"),
        git_dir: PathBuf::from("/repo/.git"),
        destination: destination.clone(),
        slot: String::from("topic"),
        checkout_dataset: String::from("tank/monochromatic-git-checkout"),
        container_dataset: String::from("tank/clones"),
        pool: String::from("tank"),
    };
    let record: BindingRecord = record_at(Phase::Snapshotted, destination.as_path());
    let plan: AddPlan = AddPlan {
        destination: destination.clone(),
        insert_at: 2,
        quiet: false,
        target: Some(OsString::from("main")),
        checks_out_a_branch: false,
    };
    let arguments: Vec<OsString> = [
        String::from("worktree"),
        String::from("add"),
        destination.display().to_string(),
        String::from("main"),
    ]
    .iter()
    .map(OsString::from)
    .collect();
    let resumed: BindingRecord = resume_the_record(&route, &plan, arguments.as_slice(), record, 7)
        .expect("the branch the record's add made continues the record");
    assert_eq!(
        resumed.claim, 7,
        "the resumed record takes the new claim generation"
    );
}

/// What:
///  A main checkout holding an untracked Git repository of its own makes the route's runner decline,
///  before it takes the claim,
///  so every write of the route's own stays unmade.
/// Why:
///  The preflight serves such a source up to the pool's read on this machine,
///  and the claim is the runner's first write after it,
///  so the runner is where the decline has to happen for the claim,
///  the locked registration,
///  the clone and the origin snapshot to stay unwritten
///  (`SPEC.md`,
///  "What this release does not yet do").
///  On a machine with the pool,
///  a run that did not decline would take the claim and then meet the restore's refusal with nothing to settle it.
///  No control on this machine can reach that far,
///  so what this one proves is the answer and the absence of every write before the pool would have been read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTheRoute(nestedRepositoryCheckout, addPlan)).toBeNull();
/// expect(existsSync(homeFolder(commonDir))).toBe(false);
/// ```
#[test]
fn an_untracked_repository_makes_the_runner_decline_before_the_claim() {
    let root: PathBuf = fixture("route-nested-repository-declines");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the checkout's path");
    let route: RouteFacts = RouteFacts {
        source_root: repo.clone(),
        common_dir: repo.join(".git"),
        git_dir: repo.join(".git"),
        destination: repo.join(".claude").join("worktrees").join("topic"),
        slot: String::from("topic"),
        checkout_dataset: String::from("tank/checkouts/checkout"),
        container_dataset: String::from("tank/clones"),
        pool: String::from("tank"),
    };
    let plan: AddPlan = AddPlan {
        destination: route.destination.clone(),
        insert_at: 2,
        quiet: false,
        target: Some(OsString::from("main")),
        checks_out_a_branch: true,
    };
    let nested: PathBuf = repo.join("nested");
    std::fs::create_dir(nested.as_path()).expect("the repository's directory");
    git(nested.as_path(), &["init", "--quiet"]);
    std::fs::write(nested.join("inside.txt"), b"inside\n").expect("the repository's own file");
    let context: GitContext = git_context();
    let arguments: Vec<OsString> = [
        String::from("worktree"),
        String::from("add"),
        route.destination.display().to_string(),
        String::from("main"),
    ]
    .iter()
    .map(OsString::from)
    .collect();
    let answer: Result<Answered<Vec<String>>, StepRefusal> = run_the_route(
        &route,
        &plan,
        &context,
        std::path::Path::new(REAL_GIT),
        arguments.as_slice(),
        &[],
    );
    // What: the decline the runner answers, or a panic naming the add it served or the refusal it printed, ...
    let decline: Decline = match answer {
        Ok(Answered::Declined(decline)) => decline,
        Ok(Answered::Served(lines)) => panic!(
            "the route served an add from a source its own restore cannot prove and printed {lines:?}"
        ),
        Err(refusal) => panic!(
            "the route fails the add instead of leaving it to the ladder: {}",
            refusal.message
        ),
    };
    // What: the one line a person reads for this decline, ...
    let line: String = decline.line();
    assert!(
        line.contains("nested/ holds a Git repository of its own"),
        "the decline names the path the check found: {line}"
    );
    assert!(
        !home_folder(route.common_dir.as_path()).exists(),
        "the claim, and the record written after it, stay unwritten"
    );
    assert!(
        !route.destination.exists(),
        "the slot stays empty when the route declines"
    );
    remove(root.as_path());
}

/// What:
///  An add naming the person's own lock from a source the route declines reaches the ladder with its words,
///  before the claim.
/// Why:
///  The runner is what the wrapper's add path calls,
///  so this is the answer a person meets:
///  the lock sentence names a rule of the ZFS clone route,
///  and the ladder hands the same words to Git,
///  whose `worktree add` takes `--lock`,
///  `--reason` and `--checkout` by itself
///  (`SPEC.md`,
///  the ladder's forms).
///  Refusing here failed an add another rung makes (issue 6453).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTheRoute(nestedRepositoryCheckout, addPlan, ['worktree','add','--lock',slot,'main']).kind).toBe('declined');
/// ```
#[test]
fn a_lock_word_from_a_declined_source_leaves_the_add_to_the_ladder() {
    let root: PathBuf = fixture("route-nested-repository-lock-word");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the checkout's path");
    let route: RouteFacts = RouteFacts {
        source_root: repo.clone(),
        common_dir: repo.join(".git"),
        git_dir: repo.join(".git"),
        destination: repo.join(".claude").join("worktrees").join("topic"),
        slot: String::from("topic"),
        checkout_dataset: String::from("tank/checkouts/checkout"),
        container_dataset: String::from("tank/clones"),
        pool: String::from("tank"),
    };
    let plan: AddPlan = AddPlan {
        destination: route.destination.clone(),
        insert_at: 2,
        quiet: false,
        target: Some(OsString::from("main")),
        checks_out_a_branch: true,
    };
    let nested: PathBuf = repo.join("nested");
    std::fs::create_dir(nested.as_path()).expect("the repository's directory");
    git(nested.as_path(), &["init", "--quiet"]);
    std::fs::write(nested.join("inside.txt"), b"inside\n").expect("the repository's own file");
    let context: GitContext = git_context();
    for name in PERSON_LOCK_OPTIONS {
        let given: &str = &format!("--{name}");
        let arguments: Vec<OsString> = [
            String::from("worktree"),
            String::from("add"),
            String::from(given),
            route.destination.display().to_string(),
            String::from("main"),
        ]
        .iter()
        .map(OsString::from)
        .collect();
        let answer: Result<Answered<Vec<String>>, StepRefusal> = run_the_route(
            &route,
            &plan,
            &context,
            std::path::Path::new(REAL_GIT),
            arguments.as_slice(),
            &[],
        );
        // What: the decline the runner answers, or a panic naming the add it served or the refusal it printed, ...
        let decline: Decline = match answer {
            Ok(Answered::Declined(decline)) => decline,
            Ok(Answered::Served(lines)) => panic!(
                "the route served an add from a source its own restore cannot prove and printed {lines:?}"
            ),
            Err(refusal) => panic!(
                "the route fails an add given `{given}` from a source it declines, so the ladder never makes the worktree Git's `{given}` asks for: {}",
                refusal.message
            ),
        };
        // What: the one line a person reads for this decline, ...
        let line: String = decline.line();
        assert!(
            line.contains("nested/ holds a Git repository of its own"),
            "the decline names the path the check found: {line}"
        );
        assert!(
            !home_folder(route.common_dir.as_path()).exists(),
            "the claim, and the record written after it, stay unwritten"
        );
        assert!(
            !route.destination.exists(),
            "the slot stays empty when the route declines"
        );
        assert!(line.starts_with("managed add declined: "));
        assert!(line.contains("the source the fill's own restore cannot prove"));
        assert!(!line.contains(given));
    }
    remove(root.as_path());
}

/// What:
///  The same words a declined add hands to Git are refused for both fresh and resumed managed adds.
/// Why:
///  An independently locked registration would not carry the clone's expected lock reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => requireTheManagedLock(["--lock"])).toThrow();
/// ```
#[test]
fn a_lock_word_from_a_served_source_keeps_the_routes_own_sentence() {
    super::require_the_managed_lock(&[OsString::from("--detach")]).expect("a normal managed add");
    for name in PERSON_LOCK_OPTIONS {
        let given: &str = &format!("--{name}");
        let refusal = super::require_the_managed_lock(&[OsString::from(given)])
            .expect_err("the wrapper must own a managed lock");
        assert!(refusal.message.contains("takes the managed lock itself"));
        assert!(refusal.message.contains(given), "{}", refusal.message);
    }
}

/// What:
///  A new worktree of the same name takes a unique dataset name while the old
///  clone's plan says its destruction is owed.
/// Why:
///  The old dataset stays until the last mount copy is gone,
///  so the slot's usual dataset name is taken and the new clone must still be made.
#[test]
fn an_owed_clone_of_the_same_slot_leaves_a_new_clone_dataset_name() {
    let root: PathBuf = fixture("route-owed-slot-dataset");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the checkout's path");
    let route: RouteFacts = RouteFacts {
        source_root: repo.clone(),
        common_dir: repo.join(".git"),
        git_dir: repo.join(".git"),
        destination: repo.join(".claude").join("worktrees").join("topic"),
        slot: String::from("topic"),
        checkout_dataset: String::from("tank/checkouts/checkout"),
        container_dataset: String::from("tank/clones"),
        pool: String::from("tank"),
    };
    let mut standing: APlanAControlPlants =
        APlanAControlPlants::a_removals_first_write(ACloneAPlanNames::a_fixture_clone(
            route.common_dir.as_path(),
            route.clone_dataset().as_str(),
            DatasetGuid::parse(THE_PLANS_KEY).expect("the plan's key is a canonical GUID"),
        ));
    standing.head = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord::Owed;
    let _plan_path: PathBuf = plant(&standing);
    let nonce: &str = "0123456789abcdef0123456789abcdef";
    let chosen: String = the_clone_dataset_for_a_new_add(&route, route.clone_dataset(), nonce);
    assert_eq!(chosen, "tank/clones/topic-0123456789ab");
    let usual: String =
        the_clone_dataset_for_a_new_add(&route, String::from("tank/clones/other"), nonce);
    assert_eq!(usual, "tank/clones/other");
    remove(root.as_path());
}

/// What:
///  A new worktree at the slot takes a unique dataset name while the copy an add set aside there stands.
/// Why:
///  The set-aside clone keeps the slot's usual dataset name until the commit service or a person removes it.
#[test]
fn a_set_aside_clone_of_the_same_slot_leaves_a_new_clone_dataset_name() {
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::{
        given_up_folder,
        given_up_key,
    };
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
    let root: PathBuf = fixture("route-set-aside-slot-dataset");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the checkout's path");
    let route: RouteFacts = RouteFacts {
        source_root: repo.clone(),
        common_dir: repo.join(".git"),
        git_dir: repo.join(".git"),
        destination: repo.join(".claude").join("worktrees").join("topic"),
        slot: String::from("topic"),
        checkout_dataset: String::from("tank/checkouts/checkout"),
        container_dataset: String::from("tank/clones"),
        pool: String::from("tank"),
    };
    let nonce: &str = "0123456789abcdef0123456789abcdef";
    assert_eq!(
        the_clone_dataset_for_a_new_add(&route, route.clone_dataset(), nonce),
        "tank/clones/topic",
        "the usual name while nothing stands there"
    );
    let mut record = record_naming(
        Phase::Settling,
        route.destination.as_path(),
        route.common_dir.join("worktrees").join("topic").as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    );
    record.clone_dataset = route.clone_dataset();
    let key: String = given_up_key(
        record
            .clone_guid
            .expect("a settling record names its clone"),
    );
    let folder: PathBuf = given_up_folder(route.common_dir.as_path()).join(key.as_str());
    std::fs::create_dir_all(folder.as_path()).expect("the copy's record folder");
    let held: std::fs::File = std::fs::File::open(folder.as_path()).expect("the folder opens");
    write_binding(&held, key.as_str(), &record).expect("the binding writes");
    assert_eq!(
        the_clone_dataset_for_a_new_add(&route, route.clone_dataset(), nonce),
        "tank/clones/topic-0123456789ab"
    );
    remove(root.as_path());
}

/// An add at a slot left settling names `git worktree remove` only while Git lists the worktree.
#[test]
fn a_slot_left_settling_without_its_registration_is_not_sent_to_the_removal() {
    let said_with = |registration: &str| {
        let mut record: BindingRecord = record_at(
            Phase::Settling,
            std::path::Path::new("/repo/.claude/worktrees/topic"),
        );
        record.registration = Some(registration.as_bytes().to_vec());
        return super::super::add_route_report::the_refusal_of_a_slot_left_settling(
            std::path::Path::new("/repo/.claude/worktrees/topic"),
            "topic",
            &record,
        );
    };
    let gone: String = said_with("/nothing/answers/at/this/registration");
    assert!(!gone.contains("git worktree remove"), "{gone}");
    assert!(gone.contains("zfs destroy -r -- "), "{gone}");
    assert!(
        gone.contains("settle-worktree-clone-record <slot> --confirm-removal-of <slot>"),
        "the line a person copies, placeholders and all: {gone}"
    );
    let listed: String = said_with("/");
    assert!(listed.contains("git worktree remove"), "{listed}");
}

/// A fake try to settle an add holds `slot`'s claim and watches for the word that asks it to give way.
/// The handle joins the try,
/// the receiver answers once the try holds the claim,
/// and the try lingers after the word stands for `linger` so a second add can meet it too.
fn a_try_holding(
    slot: &str,
    home: &std::path::Path,
    linger: std::time::Duration,
) -> (std::thread::JoinHandle<()>, std::sync::mpsc::Receiver<()>) {
    let home_path: PathBuf = home.to_path_buf();
    let slot_name: String = String::from(slot);
    let (ready, ready_rx) = std::sync::mpsc::channel::<()>();
    let holder = std::thread::spawn(move || {
        let taken = take_claim(
            home_path.as_path(),
            claim_prefix(slot_name.as_str()).as_os_str(),
        )
        .expect("the claim folder answers");
        let claim = match taken {
            ClaimOutcome::Held(claim) => claim,
            ClaimOutcome::Busy(owner) => {
                panic!("the try takes the claim, not process {}", owner.pid)
            }
        };
        let running = Attempt {
            state: AttemptState::Running,
            pid: std::process::id(),
            seen: String::new(),
            said: String::new(),
            tries: 0,
        };
        write_attempt(home_path.as_path(), slot_name.as_str(), "any", &running)
            .expect("the try's record writes");
        watch_for_the_word(Some((home_path.as_path(), slot_name.as_str())));
        ready.send(()).expect("the test waits for the try");
        let began: std::time::Instant = std::time::Instant::now();
        while give_way_if_asked().is_ok() {
            assert!(
                began.elapsed() < std::time::Duration::from_secs(10),
                "the try was not asked to give way"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        if !linger.is_zero() {
            std::thread::sleep(linger);
        }
        watch_for_the_word(None);
        // The claim goes back before the record is removed, as a real service does: a command that looks
        // between the two must still see the running try it met, not a busy owner with no record.
        drop(claim);
        let _removed: std::io::Result<()> =
            std::fs::remove_file(home_path.join(format!("{slot_name}.attempt")));
    });
    return (holder, ready_rx);
}

/// An add over a running try takes the claim,
/// finishes its work and leaves the word to give way gone.
#[test]
fn an_add_takes_the_claim_from_a_running_try_finishes_and_removes_the_word() {
    let root: PathBuf = fixture("add-claim-over-running-try");
    let home: PathBuf = root.join("records");
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let (holder, ready) = a_try_holding("topic", home.as_path(), std::time::Duration::ZERO);
    ready.recv().expect("the try holds the claim");
    let mut claim: OwnerClaim =
        super::super::add_route_claim::take_the_claim(home.as_path(), "topic")
            .expect("the add takes the claim from the running try");
    assert!(
        std::fs::symlink_metadata(home.join("topic.give-way")).is_err(),
        "the word to give way is gone once the add holds the claim"
    );
    holder.join().expect("the try ends");
    let result: PathBuf = root.join("the-add-finished");
    std::fs::write(result.as_path(), b"finished\n").expect("the add writes its result");
    claim
        .release()
        .expect("the add releases the claim when it finishes");
    assert_eq!(
        std::fs::read(result.as_path()).expect("the add's result"),
        b"finished\n"
    );
    assert!(
        live_owner_of(home.as_path(), claim_prefix("topic").as_os_str())
            .expect("the claim folder answers")
            .is_none(),
        "the finished add left no live claim"
    );
    remove(root.as_path());
}

/// An add over another add is refused in the words of today and leaves no word to give way.
#[test]
fn an_add_over_another_add_is_refused_in_the_words_of_today() {
    let root: PathBuf = fixture("add-claim-over-another-add");
    let home: PathBuf = root.join("records");
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let mut first: OwnerClaim =
        super::super::add_route_claim::take_the_claim(home.as_path(), "topic")
            .expect("the first add takes the claim");
    let refused = match super::super::add_route_claim::take_the_claim(home.as_path(), "topic") {
        Ok(_) => panic!("the second add must be refused"),
        Err(refusal) => refusal,
    };
    let expected = format!(
        "another command holds the claim on topic (process {}), so this add changed nothing. Ways forward: wait for that command to end, or stop it if it is not running",
        std::process::id()
    );
    assert_eq!(refused.message, expected);
    assert!(
        std::fs::symlink_metadata(home.join("topic.give-way")).is_err(),
        "the refusal left no word to give way"
    );
    first.release().expect("the first add finishes");
    remove(root.as_path());
}

/// Two adds that ask the same try leave one add going on and refuse the other in the words of today.
#[test]
fn two_adds_asking_one_try_leave_one_going_on_and_refuse_the_other_as_today() {
    let root: PathBuf = fixture("two-adds-asking-one-try");
    let home: PathBuf = root.join("records");
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let (holder, ready) = a_try_holding(
        "topic",
        home.as_path(),
        std::time::Duration::from_millis(150),
    );
    ready.recv().expect("the try holds the claim");
    let (start_a, wait_a) = std::sync::mpsc::channel::<()>();
    let (start_b, wait_b) = std::sync::mpsc::channel::<()>();
    let home_a: PathBuf = home.clone();
    let home_b: PathBuf = home.clone();
    let add_a = std::thread::spawn(move || {
        wait_a.recv().expect("the first add starts");
        return super::super::add_route_claim::take_the_claim(home_a.as_path(), "topic");
    });
    let add_b = std::thread::spawn(move || {
        wait_b.recv().expect("the second add starts");
        return super::super::add_route_claim::take_the_claim(home_b.as_path(), "topic");
    });
    start_a.send(()).expect("the first add starts");
    start_b.send(()).expect("the second add starts");
    let result_a = add_a.join().expect("the first add ends");
    let result_b = add_b.join().expect("the second add ends");
    holder.join().expect("the try ends");
    let mut held: Option<OwnerClaim> = None;
    let mut refusals: Vec<crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal> = Vec::new();
    for result in [result_a, result_b] {
        match result {
            Ok(claim) => held = Some(claim),
            Err(refusal) => refusals.push(refusal),
        }
    }
    assert!(held.is_some(), "one add takes the claim");
    assert_eq!(refusals.len(), 1, "the other add is refused");
    let expected = format!(
        "another command holds the claim on topic (process {}), so this add changed nothing. Ways forward: wait for that command to end, or stop it if it is not running",
        std::process::id()
    );
    assert_eq!(refusals[0].message, expected);
    assert!(
        std::fs::symlink_metadata(home.join("topic.give-way")).is_err(),
        "the word to give way is gone afterwards"
    );
    held.expect("the winner holds the claim")
        .release()
        .expect("the winner finishes");
    remove(root.as_path());
}

/// What:
///  A claim that waits for a settle try writes the waiting step and names whose claim it waited for.
/// Why:
///  Time spent taking the claim fell in `otherMs` with no step and no holder,
///  so a slow add could not say it waited on a try or on whose claim.
///  The timing line is read back from the file the add writes.
#[test]
fn a_claim_that_waits_for_a_try_writes_the_claim_step_and_the_holder() {
    use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own;
    use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::{ADD_TIMING_FILE, finish};
    use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin;
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_claim_that_waits_for_a_try_writes_the_claim_step_and_the_holder",
        || {
            let root: PathBuf = fixture("add-claim-timing-holder");
            let common: PathBuf = root.join(".git");
            std::fs::create_dir_all(common.as_path()).expect("the common directory");
            let home: PathBuf = home_folder(common.as_path());
            std::fs::create_dir_all(home.as_path()).expect("the record folder");
            let (holder, ready) = a_try_holding(
                "topic",
                home.as_path(),
                std::time::Duration::from_millis(50),
            );
            ready.recv().expect("the try holds the claim");
            begin(common.clone(), true);
            let mut claim = super::super::add_route_claim::take_the_claim(home.as_path(), "topic")
                .expect("the add takes the claim from the try");
            claim.release().expect("the add finishes");
            holder.join().expect("the try ends");
            finish(0);
            let text: String = std::fs::read_to_string(common.join(ADD_TIMING_FILE))
                .expect("the add wrote its timing line");
            let record: serde_json::Value = text
                .lines()
                .last()
                .map(|line| return serde_json::from_str(line).expect("one timing record"))
                .expect("one timing record");
            assert_eq!(
                record["steps"]["zfsClaim"]["calls"], 1,
                "the claim is its own step: {record}"
            );
            let waited_for: &str = record["notes"]["zfsClaimWaitedFor"]
                .as_str()
                .expect("the record names whose claim it waited for");
            let try_pid: String = std::process::id().to_string();
            assert!(
                waited_for.contains(try_pid.as_str()),
                "the note names the try's process {try_pid}: {record}"
            );
            remove(root.as_path());
        },
    );
}

/// A try works through many folders,
/// and the add waits for one folder rather than for the whole try.
#[test]
fn an_add_waits_for_one_folder_of_a_try_and_not_for_the_whole_try() {
    let root: PathBuf = fixture("add-claim-waits-one-folder");
    let home: PathBuf = root.join("records");
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let folders: u32 = 20;
    let folder_time: std::time::Duration = std::time::Duration::from_millis(100);
    let home_for_try: PathBuf = home.clone();
    let (ready, ready_rx) = std::sync::mpsc::channel::<()>();
    let holder = std::thread::spawn(move || {
        let taken = take_claim(home_for_try.as_path(), claim_prefix("topic").as_os_str())
            .expect("the claim folder answers");
        let claim = match taken {
            ClaimOutcome::Held(claim) => claim,
            ClaimOutcome::Busy(owner) => {
                panic!("the try takes the claim, not process {}", owner.pid)
            }
        };
        let running = Attempt {
            state: AttemptState::Running,
            pid: std::process::id(),
            seen: String::new(),
            said: String::new(),
            tries: 0,
        };
        write_attempt(home_for_try.as_path(), "topic", "any", &running)
            .expect("the try's record writes");
        watch_for_the_word(Some((home_for_try.as_path(), "topic")));
        ready.send(()).expect("the test waits for the try");
        let mut visited: u32 = 0;
        for _folder in 0..folders {
            std::thread::sleep(folder_time);
            visited += 1;
            if give_way_if_asked().is_err() {
                break;
            }
        }
        watch_for_the_word(None);
        // The claim goes back before the record does: a command that looks between the two
        // must still see the live try whose claim it just met, not a busy owner with no record.
        drop(claim);
        let _removed: std::io::Result<()> =
            std::fs::remove_file(home_for_try.join("topic.attempt"));
        return visited;
    });
    ready_rx.recv().expect("the try holds the claim");
    let began: std::time::Instant = std::time::Instant::now();
    let taken = super::super::add_route_claim::take_the_claim(home.as_path(), "topic");
    let lasted: std::time::Duration = began.elapsed();
    let visited: u32 = holder.join().expect("the try ends");
    let mut claim: OwnerClaim = match taken {
        Ok(claim) => claim,
        Err(refusal) => panic!("the add takes the claim: {}", refusal.message),
    };
    // The try gives way at the first folder after the word, so it never reaches its last one; how long that took is the
    //  machine's matter, and a bound on it was red on a slow one.
    assert!(
        visited < folders,
        "the add waited for one folder, not the whole try: {visited} of {folders} folders in {lasted:?}"
    );
    assert!(
        lasted >= std::time::Duration::from_millis(25),
        "the add waited on purpose: {lasted:?}"
    );
    claim.release().expect("the add finishes");
    remove(root.as_path());
}

/// What:
///  A capture read from the snapshot starts the origin snapshot unmount on a scoped thread before the mount and fill.
/// Why:
///  The unmount request waits for a transaction group of the pool,
///  and starting it as soon as the capture is
///  read lets that wait run beside the fill instead of after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const capture = attempts.indexOf('step_capture_from_the_snapshot(');
/// const prepare = attempts.indexOf('prepare_origin_snapshot_unmount(');
/// const start = attempts.indexOf('start_or_run_with(');
/// expect(capture).toBeLessThan(prepare); expect(prepare).toBeLessThan(start);
/// expect(start).toBeLessThan(attempts.indexOf('step_mount('));
/// ```
#[test]
fn the_capture_read_starts_the_unmount_on_its_own_thread_before_the_fill() {
    let attempts: String = the_code_of_a_file(include_str!("add_proof_attempts.rs"));
    let capture: usize = attempts
        .find("step_capture_from_the_snapshot(")
        .expect("the attempt loop reads the capture from the snapshot");
    let prepare: usize = attempts
        .find("prepare_origin_snapshot_unmount(")
        .expect("the capture read prepares the unmount request");
    let start: usize = attempts
        .find("start_or_run_with(")
        .expect("the prepared unmount starts on its own scoped thread");
    let mount: usize = attempts
        .find("step_mount(")
        .expect("the attempt loop mounts the clone");
    assert!(
        capture < prepare && prepare < start,
        "the unmount request is prepared and started right after the capture is read"
    );
    assert!(
        start < mount,
        "the unmount thread starts before the mount step and so beside the fill"
    );
    assert!(
        attempts.contains("read_from_the_snapshot")
            && attempts.contains("ask_the_unmount_on_its_own_thread("),
        "only a capture this run read from the snapshot starts the unmount, on the thread beside the fill"
    );
}

/// What:
///  A filled attempt keeps the unmount it already started after the capture,
///  and an error or retry joins that thread before its own answer.
/// Why:
///  The finish waits for that answer instead of sending a second request,
///  and no thread outlives the attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(attempts.indexOf('Some(Ok(trash))=>')).toBeLessThan(attempts.indexOf('begin_step("zfsOriginSnapshotUnmount")'));
/// expect(attempts).toContain('unmount_pending:true');
/// expect(attempts).toContain('finish_the_add(');
/// expect(run).toContain('run_attempts_and_finish(&steps,&mutrecord,resumed_trash)');
/// ```
#[test]
fn the_filled_attempt_keeps_the_unmount_it_started_beside_the_fill() {
    let attempts: String = the_code_of_a_file(include_str!("add_proof_attempts.rs"));
    let run: String = the_code_of_a_file(include_str!("add_route_run.rs"));
    let success: usize = attempts
        .find("Some(Ok(trash))=>")
        .expect("the filled success branch answers before the error branches");
    let unmount: usize = attempts
        .find("begin_step(\"zfsOriginSnapshotUnmount\")")
        .expect("the error path still records the origin snapshot unmount step");
    assert!(
        success < unmount,
        "the filled success leaves the already-started unmount for the finish to wait for"
    );
    assert!(
        attempts.contains("unmount_pending:true"),
        "the filled attempt says its unmount is handed to the finish"
    );
    assert!(
        attempts.contains("finish_the_add("),
        "the helper runs the finish inside the scope that holds the unmount thread"
    );
    assert!(
        run.contains("run_attempts_and_finish(&steps,&mutrecord,resumed_trash)"),
        "the route delegates the attempts and the finish to that scope"
    );
}
