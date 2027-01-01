//! Controls for the preflight's own shape:
//!  it makes the delegation read once,
//!  that read answers before the claim is taken,
//!  a removal's plan that still names the clone stops the preflight after the device opens,
//!  in the stop's own words and with the command that ends the plan,
//!  a checkout whose source the fill's own restore would refuse makes the preflight decline,
//!  in one line naming the check and the paths it found,
//!  so the add takes the ladder and nothing of the route's is written,
//!  the clone container is refused before any write for each property the design does not serve,
//!  a checkout with an ordinary uncommitted change is served,
//!  a changed `.gitattributes` file and another state of the main checkout decline to the ladder,
//!  and a sparse checkout and a worktree-scope configuration still fail the add.
//!
//! Why the source's answers are driven on fixtures:
//!  the source check and the slot's parent stand before the device is opened,
//!  so a fixture decides every answer they give and no control needs a pool.
//!  The device itself comes from the source a control hands in,
//!  so a control reads every answer behind it without opening this machine's `/dev/zfs`,
//!  and the sentence it answers is how a control names the step.
//!  The plan's stop stands after the device,
//!  so its sentence is controlled in `add_plan_stop_tests.rs`,
//!  and what only the preflight can show is the source read below.
//!  The route's entry point reads this host's mount table and answers no route on
//!  any machine before plan step 19's migration,
//!  so the controls start at the preflight and,
//!  in `add_route_run_tests.rs`,
//!  at the runner that entry point calls.
//!
//! Why a source scan for the delegation read:
//!  the delegation is a raw pool request,
//!  so a control drives the preflight no further than the device source it hands in,
//!  and this crate's own idiom for the shape a release file must have is `checking_the_source_tree_against_the_rules`.
//!  The arm fails when the read is dropped from the preflight,
//!  which is the defect the read was built for.
//!
//! Why the plan's stop is driven on fixtures and read in the source:
//!  the command a person reads beside a standing plan needs the clone the pool can find,
//!  which is a request through the device the caller's source opens
//!  (`doc/decision/cli-git-zfs-step-10-reach-plan-text-grants-and-migration-timing.md`,
//!  choice 2C),
//!  so no control of this file reaches the preflight's plan stop:
//!  the device source here answers a refusal instead of a device.
//!  The sentence's own controls stand in `add_plan_stop_tests.rs`,
//!  and this file controls what only the preflight's code can show:
//!  the stop sits after the device is asked for,
//!  and what the add hands over is the stop's sentence rather than a Rust `Debug` value (issue 6450).

use super::OpenedDevice;
use super::Preflight;
use super::TheDeviceOpened;
use super::preflight_the_add;
use super::refuse_a_container_that_cannot_serve_clones;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_datasets::DatasetBuilder;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::CONTAINER_DATASET;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::{
    zfs_checks_dataset_roles::DatasetFacts,
    zfs_checks_dataset_roles::DatasetRole,
    zfs_checks_reading::Reading,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::PATIENCE;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::{
    recorded_starts,
    recording_context,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_decline::{
    Answered,
    Decline,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::RouteFacts;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{
    Command,
    Stdio,
};
use std::time::Instant;

/// What:
///  A main checkout in the shape the route serves,
///  with the add plan of the worktree it would make,
///  and nothing yet written into it.
/// Why:
///  Every control of the source's answer starts from this one checkout,
///  and what a control then puts into it decides which answer the source check gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { root, route, plan } = aCheckoutTheRouteServes('preflight-source');
/// ```
fn a_checkout_the_route_serves(name: &str) -> (PathBuf, RouteFacts, AddPlan) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the checkout's path");
    let route: RouteFacts = RouteFacts {
        source_root: repo.clone(),
        common_dir: repo.join(".git"),
        git_dir: repo.join(".git"),
        destination: repo.join(".claude").join("worktrees").join("topic"),
        slot: String::from("topic"),
        checkout_dataset: String::from("preflightfixturepool/checkouts/checkout"),
        container_dataset: String::from("preflightfixturepool/clones"),
        pool: String::from("preflightfixturepool"),
    };
    let plan: AddPlan = AddPlan {
        destination: route.destination.clone(),
        insert_at: 2,
        quiet: false,
        target: Some(OsString::from("main")),
        checks_out_a_branch: true,
    };
    return (root, route, plan);
}

/// The preflight makes the delegation read once,
/// inside itself,
/// before the runner takes the claim.
#[test]
fn the_preflight_refuses_through_the_grant_read() {
    let source: &str = include_str!("add_preflight.rs");
    let code: Vec<&str> = source
        .lines()
        .map(str::trim_start)
        .filter(|line| return !line.starts_with("//"))
        .collect();
    let joined: String = code.join("\n");
    assert_eq!(
        joined.matches("refuse_without_the_decided_grants(").count(),
        1,
        "the preflight makes the delegation read once: {joined}"
    );
    let read: usize = joined
        .find("refuse_without_the_decided_grants(")
        .expect("the read is in the preflight");
    let preflight_function: usize = joined
        .find("fn preflight_the_add(")
        .expect("the preflight is a function of this file");
    assert!(
        preflight_function < read,
        "the read sits inside the preflight's own function"
    );
    let runner: &str = include_str!(
        "../../the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run.rs"
    );
    let runner_code: Vec<&str> = runner
        .lines()
        .map(str::trim_start)
        .filter(|line| return !line.starts_with("//"))
        .collect();
    let runner_joined: String = runner_code.join("\n");
    let preflight_call: usize = runner_joined
        .find("preflight_the_add(")
        .expect("the runner calls the preflight");
    let claim_taken: usize = runner_joined
        .find("take_the_claim(")
        .expect("the runner takes the claim");
    assert!(
        preflight_call < claim_taken,
        "the runner calls the preflight before it takes the claim"
    );
}

/// What:
///  The preflight reads a standing plan after it opens the device,
///  and what it hands over is the stop's own sentence,
///  never a Rust `Debug` rendering of it.
/// Why:
///  The command the person reads beside a plan needs the clone the pool can find,
///  so the read stands after the device the caller's source is asked for
///  (`doc/planning/cli-git-zfs-step-10-open-choices.md`,
///  "What 2C costs"),
///  and no control on this file drives the preflight that far:
///  the device source here opens nothing.
///  The refusal is the whole of what the person gets,
///  so a `Debug` value there would name types instead of the removal that ends the plan (issue 6450),
///  and the stop's return type is the sentence itself,
///  which is what makes that unreachable rather than merely absent today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(source.indexOf('devices.open(')).toBeLessThan(source.indexOf('refuseWhileAPlanStands('));
/// expect(source).not.toContain('{stop:?}');
/// ```
#[test]
fn the_preflight_reads_the_plan_after_the_device_opens_with_the_stops_sentence() {
    let source: &str = include_str!("add_preflight.rs");
    let code: Vec<&str> = source
        .lines()
        .map(str::trim_start)
        .filter(|line| return !line.starts_with("//"))
        .collect();
    let joined: String = code.join("\n");
    let device_opened: usize = joined
        .find("devices.open(")
        .expect("the preflight asks the device source it was given");
    let plan_stop: usize = joined
        .find("refuse_while_a_plan_stands(")
        .expect("the preflight calls the plan's stop");
    assert!(
        device_opened < plan_stop,
        "the plan's stop follows the device it asks the pool with"
    );
    let stop_line: &str = code
        .iter()
        .find(|line| return line.contains("refuse_while_a_plan_stands("))
        .expect("the stop's own call line");
    assert!(
        stop_line.ends_with("refuse_while_a_plan_stands(route, &device)?;"),
        "the call hands over the stop's own refusal: {stop_line}"
    );
    for file in ["add_preflight.rs", "add_route_run.rs"] {
        let text: &str = match file {
            "add_preflight.rs" => source,
            _ => include_str!(
                "../../the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run.rs"
            ),
        };
        assert!(
            !text.contains("{stop:?}"),
            "`{file}` renders no plan stop with a `Debug` value (issue 6450)"
        );
    }
}

/// What:
///  The preflight opens the device through the source it was handed,
///  and the refusal is that source's own sentence.
/// Why:
///  This is the seam's control:
///  the preflight's own file names no `/dev/zfs` opener,
///  so a host control of it reaches every step behind the device by answering the open itself,
///  and a build that opened the device again would answer the gate's or the pool's
///  sentence and fail here (the alpha.47 release pass's Low 4,
///  fixed for the removal refusal by `b2ee59cff6`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = preflightTheAdd(route, plan, context, words, noDevice);
/// expect(refusal.message).toBe(NO_DEVICE);
/// ```
#[test]
fn the_preflight_opens_the_device_source_it_was_given() {
    let (root, route, plan): (PathBuf, RouteFacts, AddPlan) =
        a_checkout_the_route_serves("preflight-device-seam");
    let refusal: StepRefusal = match preflight_the_add(&route, &plan, &git_context(), &no_device())
    {
        Ok(_) => panic!(
            "this control's device source answers no device, so the route cannot serve the add"
        ),
        Err(refusal) => refusal,
    };
    assert_eq!(
        refusal.message, NO_DEVICE,
        "the preflight's refusal is the sentence of the source it was given, and it opened no device of its own"
    );
    assert!(
        !home_folder(route.common_dir.as_path()).exists(),
        "no claim, and no record, stands for a refused preflight"
    );
    assert!(!route.destination.exists(), "the slot stays empty");
    remove(root.as_path());
}

/// What:
///  The preflight's own file names no opener of the kernel's ZFS device:
///  the device is the caller's answer,
///  and nothing else.
/// Why:
///  The stand-in's sentence is half the guard.
///  A preflight that opened this machine's device beside asking the seam would pass
///  every behavioural control here and open `/dev/zfs` on each host,
///  which is the defect the seam removes,
///  so the file itself is read for an opener it may not hold.
///  The names are the three ways this crate opens the device:
///  the add's own opener,
///  the device's,
///  and the start-time gate that stands in front of both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const code = readFileSync('add_preflight.rs', 'utf8').split('\n').filter((line) => !line.trimStart().startsWith('//')).join('\n');
/// for (const banned of ['OpenedDevice::open(', 'ZfsDevice::open', 'LiveGate']) expect(code).not.toContain(banned);
/// ```
#[test]
fn the_preflights_own_file_opens_no_device() {
    let source: &str = include_str!("add_preflight.rs");
    let code: Vec<&str> = source
        .lines()
        .map(str::trim_start)
        .filter(|line| return !line.starts_with("//"))
        .collect();
    let joined: String = code.join("\n");
    for banned in ["OpenedDevice::open(", "ZfsDevice::open", "LiveGate"] {
        assert!(
            !joined.contains(banned),
            "the preflight asks the device source its caller hands in, and holds no opener of its own: `{banned}` stands in its code"
        );
    }
    assert!(
        joined.contains("devices.open("),
        "the preflight asks the device source it was given: {joined}"
    );
}

/// The sentence a control's device source answers.
/// Why:
///  It is written here and nowhere else in the crate,
///  so a refusal carrying it can only be the preflight's own read of the seam a control handed it.
const NO_DEVICE: &str =
    "this control opens no ZFS device, so this sentence is the whole answer the preflight got";

/// What:
///  A device source that opens nothing and answers the control's own sentence.
/// Why:
///  Every host control of the preflight reached `OpenedDevice::open` and opened this
///  machine's `/dev/zfs` (the alpha.47 release pass's Low 4),
///  which is what the seam removes:
///  the preflight asks this value instead,
///  and a build that reached the device again would answer with the gate's or the
///  pool's sentence and fail the controls below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noDevice: TheDeviceOpened = { open: () => { throw new Error('this control opens no ZFS device, so this sentence is the whole answer the preflight got') } };
/// ```
struct NoDevice;

impl TheDeviceOpened for NoDevice {
    fn open(&self) -> Result<OpenedDevice, String> {
        return Err(String::from(NO_DEVICE));
    }
}

/// The device source every control of this file answers with,
/// which opens nothing.
fn no_device() -> NoDevice {
    return NoDevice;
}

/// What:
///  A main checkout with one uncommitted file is a source the preflight serves:
///  the source check records the changes instead of refusing them,
///  the refusal the preflight ends with is the device source's own,
///  which stands after the source check,
///  and nothing of the route's own was written.
/// Why:
///  This is the sentence plan step 11 replaces the interim with:
///  until the verified dirty restore landed,
///  an add from a dirty main checkout took rung 3
///  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
///  lines 1858 to 1862),
///  and the route now restores the copy instead of declining it.
///  The refusal is the seam's own sentence rather than this machine's,
///  so the control holds the same answer on a host whose `/dev/zfs` opens and on the gate's container,
///  and a build that opened the device itself would answer with the gate's or the pool's sentence and fail here.
///  `StepRefusal` carries the person's words and an exit status and no step of its own,
///  so the sentence the seam wrote is how the control names the step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = sourceOrDirty(context, identity); expect(source.dirty).toBeDefined();
/// expect(preflight(dirtyCheckout).message).not.toContain('cannot be the source of a clone');
/// expect(preflight(dirtyCheckout).message).toBe(NO_DEVICE);
/// ```
#[test]
fn an_uncommitted_file_is_a_source_the_preflight_serves() {
    let (root, route, plan) = a_checkout_the_route_serves("preflight-dirty");
    std::fs::write(
        route.source_root.join("notes.txt"),
        b"one uncommitted line\n",
    )
    .expect("the uncommitted file");
    let identity: crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity =
        crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity::MainWorktree {
            common_dir: route.common_dir.clone(),
            git_dir: route.git_dir.clone(),
            worktree_root: route.source_root.clone(),
        };
    let source =
        crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::source_or_dirty(&git_context(), &identity)
            .expect("a dirty checkout is a source the route reads");
    assert!(
        source.dirty.is_some(),
        "the source check records the changes it will restore away"
    );
    let refusal: StepRefusal = match preflight_the_add(&route, &plan, &git_context(), &no_device())
    {
        Ok(_) => panic!("this fixture has no pool, so the preflight cannot prove the datasets"),
        Err(refusal) => refusal,
    };
    assert!(
        !refusal.message.contains("cannot be the source of a clone"),
        "the source check served the dirty checkout, and the preflight refused it for another reason: {}",
        refusal.message
    );
    assert_eq!(
        refusal.message, NO_DEVICE,
        "the preflight's refusal is the device source's own sentence, which stands after the source check"
    );
    assert!(
        !home_folder(route.common_dir.as_path()).exists(),
        "the claim, and the record written after it, stay unwritten"
    );
    assert!(
        !route.destination.exists(),
        "the slot stays empty before the claim"
    );
    remove(root.as_path());
}
/// What:
///  The preflight of a checkout with untracked files starts one status and no listing of them,
///  and one attributes listing only where a wholly untracked folder holds a `.gitattributes` file.
/// Why:
///  The status walks the folders once and names the untracked paths,
///  and every other question about them is answered from what it said.
///  A count of the Git processes holds this,
///  never a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(listingsOf(preflight(dirtyCheckout))).toEqual([]);
/// expect(statusesOf(preflight(dirtyCheckout))).toEqual([theSourceChecksStatus]);
/// ```
#[test]
fn the_preflight_starts_no_listing_beyond_the_source_checks_own() {
    let (root, route, plan) = a_checkout_the_route_serves("preflight-listings");
    std::fs::create_dir_all(route.source_root.join("loose/deeper")).expect("the untracked folder");
    std::fs::write(route.source_root.join("loose/deeper/file.txt"), b"one\n")
        .expect("the untracked file");
    let attributes: &str = "ls-files --others --exclude-standard -z -- :(glob)**/.gitattributes";
    for (attributes_file, expected, sentence) in [
        (false, Vec::new(), NO_DEVICE),
        (
            true,
            vec![attributes],
            "a .gitattributes file is among the uncommitted changes",
        ),
    ] {
        if attributes_file {
            std::fs::write(
                route.source_root.join("loose/deeper/.gitattributes"),
                b"* text\n",
            )
            .expect("the untracked attributes file");
        }
        let (context, log) = recording_context(root.as_path());
        let said: String = match preflight_the_add(&route, &plan, &context, &no_device()) {
            Ok(Answered::Declined(decline)) if attributes_file => decline.line(),
            Err(refusal) if !attributes_file => refusal.message,
            Ok(Answered::Declined(decline)) => {
                panic!("a clean checkout must not decline: {}", decline.line())
            }
            Ok(Answered::Served(_)) => {
                panic!("this fixture has no pool, so a served source cannot be proved")
            }
            Err(refusal) => panic!(
                "the preflight did not {} the add: {}",
                if attributes_file {
                    "decline"
                } else {
                    "refuse for the device source"
                },
                refusal.message
            ),
        };
        assert!(
            said.contains(sentence),
            "the preflight decided as expected: {said}"
        );
        let starts: Vec<String> = recorded_starts(log.as_path());
        let listings: Vec<String> = starts
            .iter()
            .filter(|start| return start.contains("ls-files"))
            .cloned()
            .collect();
        assert_eq!(listings.len(), expected.len(), "{listings:?}");
        for words in expected {
            assert!(
                listings.iter().any(|start| return start.ends_with(words)),
                "{words} is among {listings:?}"
            );
        }
        let statuses: Vec<&String> = starts
            .iter()
            .filter(|start| return start.contains(" status "))
            .collect();
        assert_eq!(
            statuses.len(),
            1,
            "the source asks Git status once: {statuses:?}"
        );
        std::fs::remove_file(log.as_path()).expect("the log of this run");
    }
    remove(root.as_path());
}

/// What:
///  Every source shape the tracked proof used to ask about starts one status and no whole-checkout listing,
///  and answers the source check as the old tracked proof and untracked scan did.
/// Why:
///  An add must ask the source once,
///  and every refusal and every sentence about a source must stay the same for the same source:
///  the control builds each named shape on a real repository,
///  compares the status check with the old source check,
///  and counts the Git starts the preflight made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const shape of shapes) expect(preflight(shape).starts.filter(isSourceScan)).toEqual([]);
/// expect(newSource(shape)).toEqual(oldSource(shape));
/// ```
#[test]
fn every_source_shape_is_asked_with_one_status_and_answers_the_same() {
    for name in [
        "clean",
        "untracked",
        "changed",
        "inode",
        "owner-group",
        "racy-same",
        "assume-unchanged",
        "skip-worktree",
        "submodule",
        "folder",
        "link",
        "trustctime-false",
        "checkstat-minimal",
        "filemode-false",
        "split-index",
    ] {
        let (root, route, plan): (PathBuf, RouteFacts, AddPlan) =
            a_checkout_with_an_aged_tracked_file(format!("preflight-shape-{name}").as_str());
        let repo: &PathBuf = &route.source_root;
        let tracked: PathBuf = repo.join("tracked.txt");
        match name {
            "clean" => {}
            "untracked" => {
                std::fs::write(repo.join("loose.txt"), b"x\n").expect("the untracked file");
            }
            "changed" => {
                std::fs::write(tracked.as_path(), b"changed\n").expect("the tracked edit");
            }
            "inode" => {
                let modified = std::fs::metadata(tracked.as_path())
                    .expect("the tracked file's metadata")
                    .modified()
                    .expect("the tracked file's time");
                let temporary: PathBuf = repo.join("tracked.tmp");
                std::fs::write(temporary.as_path(), b"first\n").expect("the copy");
                std::fs::File::options()
                    .write(true)
                    .open(temporary.as_path())
                    .expect("the copy opens")
                    .set_modified(modified)
                    .expect("the copy's time");
                std::fs::rename(temporary.as_path(), tracked.as_path()).expect("the new inode");
            }
            "owner-group" => {
                let index_path: PathBuf = repo.join(".git/index");
                let written: Vec<u8> =
                    std::fs::read(index_path.as_path()).expect("the index bytes");
                let mut index: crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::FullIndex =
                    crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::parse_full_index(written.as_slice(), 20).expect("a parsed index");
                for entry in &mut index.entries {
                    entry.stat.uid ^= 1;
                    entry.stat.gid ^= 1;
                }
                let changed: Vec<u8> =
                    crate::reading_what_git_saved_on_disk::writing_the_whole_index_file_as_git_writes_it::index_full_write::write_full_index(&index, &crate::the_background_commit_helper::landing_commits::index_reset_file_names_and_checksums::sha1_bytes, crate::reading_what_git_saved_on_disk::writing_the_whole_index_file_as_git_writes_it::index_full_write::Trailer::Hashed).expect("the rewritten index");
                std::fs::write(index_path.as_path(), changed.as_slice())
                    .expect("the changed owner and group");
            }
            "racy-same" => {
                std::fs::write(tracked.as_path(), b"first\n").expect("the same bytes anew");
                git(repo.as_path(), &["add", "--", "tracked.txt"]);
            }
            "assume-unchanged" => {
                git(
                    repo.as_path(),
                    &["update-index", "--assume-unchanged", "tracked.txt"],
                );
                std::fs::write(tracked.as_path(), b"edited\n").expect("the tracked edit");
            }
            "skip-worktree" => {
                git(
                    repo.as_path(),
                    &["update-index", "--skip-worktree", "tracked.txt"],
                );
                std::fs::write(tracked.as_path(), b"edited\n").expect("the tracked edit");
            }
            "submodule" => {
                let head: String = String::from_utf8_lossy(
                    git(repo.as_path(), &["rev-parse", "HEAD"])
                        .stdout
                        .as_slice(),
                )
                .trim()
                .to_owned();
                let gitlink: String = format!("160000,{head},sub");
                git(
                    repo.as_path(),
                    &["update-index", "--add", "--cacheinfo", gitlink.as_str()],
                );
                std::fs::create_dir(repo.join("sub")).expect("the submodule folder");
                git(
                    repo.as_path(),
                    &["commit", "--quiet", "--message=sub", "--", "sub"],
                );
            }
            "folder" => {
                std::fs::remove_file(tracked.as_path()).expect("the file goes");
                std::fs::create_dir(tracked.as_path()).expect("the folder takes its name");
                std::fs::write(tracked.join("inside.txt"), b"x\n").expect("a file in it");
            }
            "link" => {
                std::fs::remove_file(tracked.as_path()).expect("the file goes");
                std::os::unix::fs::symlink("elsewhere", tracked.as_path())
                    .expect("the link takes its name");
            }
            "trustctime-false" => {
                git(repo.as_path(), &["config", "core.trustctime", "false"]);
                std::fs::set_permissions(
                    tracked.as_path(),
                    std::os::unix::fs::PermissionsExt::from_mode(0o755),
                )
                .expect("the mode change");
                std::fs::set_permissions(
                    tracked.as_path(),
                    std::os::unix::fs::PermissionsExt::from_mode(0o644),
                )
                .expect("the mode back");
            }
            "checkstat-minimal" => {
                git(repo.as_path(), &["config", "core.checkStat", "minimal"]);
                let modified = std::fs::metadata(tracked.as_path())
                    .expect("the tracked file's metadata")
                    .modified()
                    .expect("the tracked file's time");
                let temporary: PathBuf = repo.join("tracked.tmp");
                std::fs::write(temporary.as_path(), b"first\n").expect("the copy");
                std::fs::File::options()
                    .write(true)
                    .open(temporary.as_path())
                    .expect("the copy opens")
                    .set_modified(modified)
                    .expect("the copy's time");
                std::fs::rename(temporary.as_path(), tracked.as_path()).expect("the new inode");
            }
            "filemode-false" => {
                git(repo.as_path(), &["config", "core.fileMode", "false"]);
                std::fs::set_permissions(
                    tracked.as_path(),
                    std::os::unix::fs::PermissionsExt::from_mode(0o755),
                )
                .expect("the executable bit");
            }
            "split-index" => {
                git(repo.as_path(), &["update-index", "--split-index"]);
            }
            _ => panic!("unknown shape {name}"),
        }
        let identity = crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity::MainWorktree {
            common_dir: route.common_dir.clone(),
            git_dir: route.git_dir.clone(),
            worktree_root: route.source_root.clone(),
        };
        let old_source = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::source_or_dirty(&git_context(), &identity);
        let new_source = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::source_or_dirty_with_tracked_proof(&git_context(), &identity);
        match (&old_source, &new_source) {
            (Ok(old), Ok((new, _))) => {
                let old_visible = old.dirty.clone().filter(
                    crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_changed_paths::ChangedPaths::has_changes,
                );
                let new_visible = new.dirty.clone().filter(
                    crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_changed_paths::ChangedPaths::has_changes,
                );
                assert_eq!(
                    old_visible, new_visible,
                    "{name}: the visible changes agree"
                );
                assert_eq!(old.clean, new.clean, "{name}: the proven state agrees");
            }
            (Err(old), Err(new)) => {
                assert_eq!(old.kind, new.kind, "{name}: the refusal kind agrees");
                assert_eq!(old.reason, new.reason, "{name}: the refusal reason agrees");
            }
            _ => panic!(
                "{name}: the old and new checks disagree: old {old_source:?}, new {new_source:?}"
            ),
        }
        let (context, log) = recording_context(root.as_path());
        let _ = preflight_the_add(&route, &plan, &context, &no_device());
        let starts: Vec<String> = recorded_starts(log.as_path());
        assert!(
            starts.iter().all(|start| return !start.ends_with(
                "ls-files --others --exclude-standard --directory --no-empty-directory -z"
            )),
            "{name}: no whole-checkout untracked listing: {starts:?}"
        );
        let statuses: Vec<&String> = starts
            .iter()
            .filter(|start| return start.contains(" status "))
            .collect();
        assert_eq!(
            statuses.len(),
            1,
            "{name}: the preflight asks Git status once: {statuses:?}"
        );
        std::fs::remove_file(log.as_path()).expect("the log of this run");
        remove(root.as_path());
    }
}

/// What:
///  A checkout holding an untracked Git repository of its own makes the preflight decline the whole route,
///  before the claim,
///  so nothing of the route's own is written.
/// Why:
///  The fill's `git clean --force -d` keeps such a repository and the restore's
///  proof then names it as still untracked,
///  so the restore would end after the clone and the origin snapshot were made,
///  and nothing of this release settles a failed restore at a slot
///  (`SPEC.md`,
///  "What this release does not yet do").
///  The ladder settles the same refusal in its own stage and finishes with Git's own checkout.
///  On this machine the pool's read is what stops a served source,
///  so a control that read a refusal here would pass with the defect in place;
///  what it reads instead is the preflight's own decline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(preflight(nestedRepositoryCheckout).kind).toBe('declined');
/// expect(lineOf(preflight(nestedRepositoryCheckout))).toContain('nested/ holds a Git repository of its own, which `git clean --force -d` keeps');
/// expect(existsSync(homeFolder(commonDir))).toBe(false);
/// ```
#[test]
fn an_untracked_repository_declines_the_preflight() {
    let (root, route, plan) = a_checkout_the_route_serves("preflight-nested-repository");
    let nested: PathBuf = route.source_root.join("nested");
    std::fs::create_dir(nested.as_path()).expect("the repository's directory");
    git(nested.as_path(), &["init", "--quiet"]);
    std::fs::write(nested.join("inside.txt"), b"inside\n").expect("the repository's own file");
    let answered: Answered<Preflight> =
        match preflight_the_add(&route, &plan, &git_context(), &no_device()) {
            Ok(answered) => answered,
            Err(refusal) => panic!(
                "the route fails an add from a source its own restore cannot prove: {}",
                refusal.message
            ),
        };
    // What: the decline this source earns, or a panic naming the add it served, ...
    let decline: Decline = match answered {
        Answered::Declined(decline) => decline,
        Answered::Served(_) => panic!(
            "this fixture has no pool, so a served source would have been stopped by the pool's read"
        ),
    };
    // What: the line the person reads for this decline, ...
    let line: String = decline.line();
    assert!(
        line.contains("the source the fill's own restore cannot prove"),
        "the line names the check that declined the add: {line}"
    );
    assert!(
        line.contains("nested/ holds a Git repository of its own"),
        "the line names the path the check found: {line}"
    );
    assert!(
        line.ends_with("this slot takes the reflink or ordinary Git route.\n"),
        "the line names the route the slot takes instead: {line}"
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
///  A checkout whose tracked file has become a directory makes the preflight decline the whole route,
///  before the claim.
/// Why:
///  The restore removes the files its reset cannot see as files or links,
///  and a directory cannot be removed that way,
///  so the restore would end after the clone and the origin snapshot were made,
///  with nothing of this release to settle it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(preflight(directoryAtATrackedPath).kind).toBe('declined');
/// expect(lineOf(preflight(directoryAtATrackedPath))).toContain('tracked.txt is a directory where the index records a file');
/// expect(existsSync(homeFolder(commonDir))).toBe(false);
/// ```
#[test]
fn a_directory_where_the_index_records_a_file_declines_the_preflight() {
    let (root, route, plan) = a_checkout_the_route_serves("preflight-directory-at-a-file");
    let tracked: PathBuf = route.source_root.join("tracked.txt");
    std::fs::write(tracked.as_path(), b"first\n").expect("the tracked file");
    git(route.source_root.as_path(), &["add", "--", "tracked.txt"]);
    git(
        route.source_root.as_path(),
        &["commit", "--quiet", "--message=first"],
    );
    std::fs::remove_file(tracked.as_path()).expect("the file goes");
    std::fs::create_dir(tracked.as_path()).expect("the directory takes its name");
    std::fs::write(tracked.join("inside.txt"), b"inside\n").expect("a file inside it");
    let answered: Answered<Preflight> =
        match preflight_the_add(&route, &plan, &git_context(), &no_device()) {
            Ok(answered) => answered,
            Err(refusal) => panic!(
                "the route fails an add from a source its own restore cannot prove: {}",
                refusal.message
            ),
        };
    // What: the decline this source earns, or a panic naming the add it served, ...
    let decline: Decline = match answered {
        Answered::Declined(decline) => decline,
        Answered::Served(_) => panic!(
            "this fixture has no pool, so a served source would have been stopped by the pool's read"
        ),
    };
    // What: the line the person reads for this decline, ...
    let line: String = decline.line();
    assert!(
        line.contains("tracked.txt is a directory where the index records a file"),
        "the line names the tracked path the check found: {line}"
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
///  A sparse checkout still fails the add,
///  in the source check's own sentence,
///  because that is a source no copy reproduces and not a source that is dirty.
/// Why:
///  Only a refusal about uncommitted changes makes the route decline;
///  a decline here would send the add to the ladder for a reason the ladder cannot serve either,
///  and the person would read Git's failure instead of the reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(preflight(sparseCheckout).message).toContain('the source has a sparse checkout');
/// ```
#[test]
fn a_sparse_checkout_still_refuses_the_add() {
    let (root, route, plan) = a_checkout_the_route_serves("preflight-sparse");
    let info: PathBuf = route.common_dir.join("info");
    std::fs::create_dir_all(info.as_path()).expect("the Git info folder");
    std::fs::write(info.join("sparse-checkout"), b"/*\n!/*/\n")
        .expect("the sparse-checkout patterns");
    let refusal: StepRefusal = match preflight_the_add(&route, &plan, &git_context(), &no_device())
    {
        Ok(_) => panic!("a sparse checkout is no source of a copy, so the route refuses it"),
        Err(refusal) => refusal,
    };
    assert!(
        refusal.message.contains("the source has a sparse checkout"),
        "the refusal names the sparse checkout: {}",
        refusal.message
    );
    assert!(
        !home_folder(route.common_dir.as_path()).exists(),
        "a refusal writes nothing either, so the claim is not taken"
    );
    remove(root.as_path());
}

/// What:
///  A worktree-scope configuration still fails the add,
///  because a copy reproduces the repository's configuration and not the one
///  setting Git keeps outside the files it copies.
/// Why:
///  This is the other shape the source check refuses as unsupported,
///  and only uncommitted changes may make the route decline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(preflight(worktreeScopeConfig).message).toContain('the worktree-specific configuration sets gc.auto');
/// ```
#[test]
fn a_worktree_scope_configuration_still_refuses_the_add() {
    let (root, route, plan) = a_checkout_the_route_serves("preflight-worktree-config");
    git(
        route.source_root.as_path(),
        &["config", "extensions.worktreeConfig", "true"],
    );
    std::fs::write(
        route.common_dir.join("config.worktree"),
        b"[gc]\n\tauto = 1\n",
    )
    .expect("the worktree-scope configuration");
    let refusal: StepRefusal = match preflight_the_add(&route, &plan, &git_context(), &no_device())
    {
        Ok(_) => {
            panic!("a worktree-scope configuration is no source of a copy, so the route refuses it")
        }
        Err(refusal) => refusal,
    };
    assert!(
        refusal
            .message
            .contains("the worktree-specific configuration sets gc.auto"),
        "the refusal names the setting: {}",
        refusal.message
    );
    remove(root.as_path());
}

/// What:
///  A merge left unfinished makes the route decline the add to the ladder,
///  naming the unfinished merge and the route the slot takes instead,
///  with nothing of the route's own written.
/// Why:
///  A clone of a checkout with an open merge would carry its `MERGE_HEAD` and unmerged index,
///  which the fill's restore does not prove;
///  the ladder settles its own source check and finishes the add with Git's own checkout,
///  so the add goes through without the clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const declined = preflight(midMerge);
/// expect(declined.kind).toBe('declined');
/// expect(declined.line()).toContain('MERGE_HEAD exists in');
/// ```
#[test]
fn an_unfinished_merge_declines_the_route_to_the_ladder() {
    let (root, route, plan) = a_checkout_the_route_serves("preflight-mid-merge");
    std::fs::write(
        route.common_dir.join("MERGE_HEAD"),
        b"0000000000000000000000000000000000000000\n",
    )
    .expect("the merge's mark");
    let answered: Answered<Preflight> =
        match preflight_the_add(&route, &plan, &git_context(), &no_device()) {
            Ok(answered) => answered,
            Err(refusal) => panic!(
                "an unfinished merge must decline to the ladder, not fail the add: {}",
                refusal.message
            ),
        };
    let decline: Decline = match answered {
        Answered::Declined(decline) => decline,
        Answered::Served(_) => panic!(
            "this fixture has no pool, so a served source would be stopped by the pool's read"
        ),
    };
    let line: String = decline.line();
    assert!(
        line.contains("the source has an unfinished merge"),
        "the line names the check: {line}"
    );
    assert!(
        line.contains("MERGE_HEAD exists in"),
        "the line names the unfinished merge: {line}"
    );
    assert!(
        line.ends_with("this slot takes the reflink or ordinary Git route.\n"),
        "the line names the route the slot takes instead: {line}"
    );
    assert!(
        !home_folder(route.common_dir.as_path()).exists(),
        "the claim is not taken when the route declines"
    );
    assert!(
        !route.destination.exists(),
        "the slot stays empty when the route declines"
    );
    remove(root.as_path());
}

/// What:
///  A tracked `.gitattributes` file changed in the main checkout makes the route decline the add to the ladder,
///  in one line naming the check and the route the slot takes,
///  and the change itself stays untouched.
/// Why:
///  Another session's uncommitted `.gitattributes` rules must not decide the new worktree's bytes,
///  and Git's own checkout writes the commit's bytes from the commit's attributes instead;
///  ending the add made another session's edit block everybody's worktree add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const declined = preflight(changedAttributes);
/// expect(declined.kind).toBe('declined');
/// expect(declined.line()).toContain('a .gitattributes file is among the uncommitted changes');
/// expect(readFile('.gitattributes')).toBe('*.txt text eol=lf\n');
/// ```
#[test]
fn a_changed_attributes_file_declines_the_route_to_the_ladder() {
    let (root, route, plan) = a_checkout_the_route_serves("preflight-changed-attributes");
    let attributes: PathBuf = route.source_root.join(".gitattributes");
    std::fs::write(attributes.as_path(), b"*.txt text eol=crlf\n")
        .expect("the commit's attributes");
    git(
        route.source_root.as_path(),
        &["add", "--", ".gitattributes"],
    );
    git(
        route.source_root.as_path(),
        &["commit", "--quiet", "--message=attributes"],
    );
    let changed: &[u8] = b"*.txt text eol=lf\n";
    std::fs::write(attributes.as_path(), changed).expect("the changed attributes");
    let answered: Answered<Preflight> =
        match preflight_the_add(&route, &plan, &git_context(), &no_device()) {
            Ok(answered) => answered,
            Err(refusal) => panic!(
                "a changed .gitattributes must decline to the ladder, not fail the add: {}",
                refusal.message
            ),
        };
    let decline: Decline = match answered {
        Answered::Declined(decline) => decline,
        Answered::Served(_) => panic!(
            "this fixture has no pool, so a served source would be stopped by the pool's read"
        ),
    };
    let line: String = decline.line();
    assert!(
        line.contains("the source has a changed .gitattributes"),
        "the line names the check: {line}"
    );
    assert!(
        line.contains("a .gitattributes file is among the uncommitted changes"),
        "the line names the change found: {line}"
    );
    assert!(
        line.ends_with("this slot takes the reflink or ordinary Git route.\n"),
        "the line names the route the slot takes instead: {line}"
    );
    assert!(
        !home_folder(route.common_dir.as_path()).exists(),
        "the claim is not taken when the route declines"
    );
    assert!(
        !route.destination.exists(),
        "the slot stays empty when the route declines"
    );
    assert_eq!(
        std::fs::read(attributes.as_path()).expect("the changed attributes"),
        changed,
        "the changed .gitattributes file stays untouched"
    );
    remove(root.as_path());
}

/// What:
///  An operation in progress other than a merge and an index state somebody left
///  make the route decline the add to the ladder,
///  in one line naming the check and the route the slot takes.
/// Why:
///  These belong to the checkout somebody works in,
///  not to the commit Git's own checkout writes,
///  so they block no add and the ladder finishes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const marker of ['CHERRY_PICK_HEAD', 'revert', 'skip-worktree']) expect(preflight(marker).kind).toBe('declined');
/// ```
#[test]
fn another_state_of_the_main_checkout_declines_the_route_to_the_ladder() {
    for marker in [
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "BISECT_START",
        "BISECT_LOG",
        "rebase-merge",
        "rebase-apply",
        "sequencer",
    ] {
        let (root, route, plan) = a_checkout_the_route_serves("preflight-operation-marker");
        std::fs::write(
            route.common_dir.join(marker),
            b"0000000000000000000000000000000000000000\n",
        )
        .expect("the operation's mark");
        let line: String = declined_line(&route, &plan, marker);
        assert!(
            line.contains(marker),
            "the line names the mark found: {line}"
        );
        remove(root.as_path());
    }
    for (name, arguments) in [
        (
            "skip-worktree",
            vec!["update-index", "--skip-worktree", "tracked.txt"],
        ),
        (
            "assume-unchanged",
            vec!["update-index", "--assume-unchanged", "tracked.txt"],
        ),
    ] {
        let (root, route, plan) = a_checkout_the_route_serves("preflight-index-state");
        std::fs::write(route.source_root.join("tracked.txt"), b"one\n").expect("the tracked file");
        git(route.source_root.as_path(), &["add", "--", "tracked.txt"]);
        git(
            route.source_root.as_path(),
            &["commit", "--quiet", "--message=tracked"],
        );
        git(route.source_root.as_path(), &arguments);
        let line: String = declined_line(&route, &plan, name);
        assert!(
            line.contains(name),
            "the line names the index state found: {line}"
        );
        remove(root.as_path());
    }
    let (root, route, plan) = a_checkout_the_route_serves("preflight-intent-to-add");
    std::fs::write(route.source_root.join("new.txt"), b"new\n").expect("the new file");
    git(
        route.source_root.as_path(),
        &["add", "--intent-to-add", "--", "new.txt"],
    );
    let line: String = declined_line(&route, &plan, "intent-to-add");
    assert!(
        line.contains("intent-to-add"),
        "the line names the index state found: {line}"
    );
    remove(root.as_path());
}

/// The one line a route's decline prints for `route` and `plan`,
/// requiring that it is a decline rather than a failure or a served add.
fn declined_line(
    route: &RouteFacts,
    plan: &AddPlan,
    name: &str,
) -> String {
    let answered: Answered<Preflight> =
        match preflight_the_add(route, plan, &git_context(), &no_device()) {
            Ok(answered) => answered,
            Err(refusal) => panic!(
                "{name} must decline to the ladder, not fail the add: {}",
                refusal.message
            ),
        };
    let decline: Decline = match answered {
        Answered::Declined(decline) => decline,
        Answered::Served(_) => panic!(
            "{name}: this fixture has no pool, so a served source would be stopped by the pool's read"
        ),
    };
    let line: String = decline.line();
    assert!(
        line.ends_with("this slot takes the reflink or ordinary Git route.\n"),
        "{name}: the line names the route the slot takes instead: {line}"
    );
    assert!(
        !home_folder(route.common_dir.as_path()).exists(),
        "{name}: the claim is not taken when the route declines"
    );
    assert!(
        !route.destination.exists(),
        "{name}: the slot stays empty when the route declines"
    );
    return line;
}

/// What:
///  A container the design does not serve is refused in the preflight,
///  for each of the four properties the design names,
///  before any write.
/// Why:
///  A clone inherits the container's `mountpoint`,
///  `setuid` and `devices`,
///  so a container set wrongly gives every clone below it the same fault,
///  and the design refuses it here rather than after the clone exists
///  (`doc/decision/cli-git-zfs-clone-inherits-legacy-from-the-container.md`).
///  The sentence must name the container,
///  the property and the value it needs,
///  because that is the whole of what a person acts on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const wrong of [notLegacy, canmountOn, setuidOn, devicesOn]) expect(() => refuseContainer(wrong)).toThrow(/clone container/);
/// ```
#[test]
fn a_container_the_design_does_not_serve_is_refused_before_any_write() {
    let cases: [(
        crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::CloneObjectFacts,
        &str,
        &str,
    ); 4] = [
        (
            DatasetBuilder::container()
                .mountpoint("/srv/elsewhere")
                .build(),
            "`mountpoint` is `/srv/elsewhere`",
            "the clone container must be `legacy`",
        ),
        (
            DatasetBuilder::container().canmount(1).build(),
            "`canmount` is 1",
            "the container must be off",
        ),
        (
            DatasetBuilder::container().setuid(1).build(),
            "`setuid` is 1",
            "`setuid` must be off",
        ),
        (
            DatasetBuilder::container().devices(1).build(),
            "`devices` is 1",
            "`devices` must be off",
        ),
    ];
    for (facts, found, required) in cases {
        let container: DatasetFacts =
            crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_datasets::dataset(
                DatasetRole::Container,
                facts,
            );
        let refusal: StepRefusal = refuse_a_container_that_cannot_serve_clones(&container)
            .expect_err("a container the design does not serve is refused");
        assert!(
            refusal.message.contains(CONTAINER_DATASET),
            "the container is named: {}",
            refusal.message
        );
        assert!(
            refusal.message.contains(found),
            "the property and its value are named: {}",
            refusal.message
        );
        assert!(
            refusal.message.contains(required),
            "the value the design needs is named: {}",
            refusal.message
        );
        assert!(
            refusal
                .message
                .contains("No claim, slot, Git registration, snapshot or clone was written"),
            "the sentence says where the refusal stands: {}",
            refusal.message
        );
    }
}

/// The ancestor a control's container inherits `legacy` from,
/// which is the shape a pool whose home dataset set it passes down.
const THE_ANCESTOR_DATASET: &str = "preflightfixturepool/home";

/// What:
///  A container that inherits `mountpoint=legacy` from an ancestor is refused in the preflight,
///  and the clone it would hand a clone is refused by the read after the clone request,
///  so the route's two checks of the same container agree and the refusal stands before any write.
/// Why:
///  A clone inherits the value from its own parent and OpenZFS names the nearest dataset
///  that set it,
///  so this container gives every clone `inherited from <the ancestor>` and the
///  post-clone read refuses it after the claim,
///  the slot,
///  the Git registration,
///  the snapshot and the clone were written
///  (the alpha.47 release pass's Low 6,
///  probe e13).
///  The preflight judges the container by value alone before this,
///  so it passed the one container the second check refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const container = DatasetBuilder.container().inheritsMountpointFrom(ANCESTOR).build();
/// expect(refuseContainer(container).message).toContain('must set `legacy` on itself');
/// const clone = DatasetBuilder.clone().inheritsMountpointFrom(ANCESTOR).build();
/// expect(theClonesMountpointFailure(clone, CONTAINER_DATASET)).toContain(`inherited from \`${ANCESTOR}\``);
/// ```
#[test]
fn a_container_that_inherits_legacy_is_refused_before_any_write() {
    let facts: crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::CloneObjectFacts =
        DatasetBuilder::container()
            .inherits_mountpoint_from(THE_ANCESTOR_DATASET)
            .build();
    let container: DatasetFacts =
        crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_datasets::dataset(
            DatasetRole::Container,
            facts,
        );
    let refusal: StepRefusal = refuse_a_container_that_cannot_serve_clones(&container).expect_err(
        "a container that inherits `legacy` gives each clone the ancestor's name as its source",
    );
    assert!(
        refusal.message.contains(THE_ANCESTOR_DATASET),
        "the sentence names the dataset the value comes from: {}",
        refusal.message
    );
    assert!(
        refusal.message.contains("must set `legacy` on itself"),
        "the sentence names the value the container must set itself: {}",
        refusal.message
    );
    assert!(
        refusal
            .message
            .contains("No claim, slot, Git registration, snapshot or clone was written"),
        "the sentence says where the refusal stands: {}",
        refusal.message
    );
    let clone: crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::CloneObjectFacts =
        DatasetBuilder::clone()
            .inherits_mountpoint_from(THE_ANCESTOR_DATASET)
            .build();
    let after: String =
        crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::the_clones_mountpoint_failure(
            &clone,
            CONTAINER_DATASET,
        )
        .expect("the read after the clone request refuses the clone this container gives");
    assert!(
        after.contains(THE_ANCESTOR_DATASET),
        "the post-clone read names the same ancestor: {after}"
    );
}

/// What:
///  The container the design serves passes the same check,
///  which is what keeps the refusal from passing every container.
/// Why:
///  A check that refused everything would satisfy the control above,
///  so the accepted shape is read here beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(refuseContainer(healthyContainer)).toBeUndefined();
/// ```
#[test]
fn a_container_the_design_serves_passes_the_check() {
    let container: DatasetFacts =
        crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_datasets::dataset(
            DatasetRole::Container,
            DatasetBuilder::container().build(),
        );
    assert!(
        refuse_a_container_that_cannot_serve_clones(&container).is_ok(),
        "the design's own container passes"
    );
    let unreadable: DatasetFacts = DatasetFacts {
        role: DatasetRole::Container,
        name: String::from(CONTAINER_DATASET),
        reading: Reading::Unreadable {
            why: String::from("permission denied"),
        },
    };
    let refusal: StepRefusal = refuse_a_container_that_cannot_serve_clones(&unreadable)
        .expect_err("a container this account cannot read proves nothing and is refused");
    assert!(
        refusal.message.contains("permission denied"),
        "the read's own answer is named: {}",
        refusal.message
    );
}

/// What:
///  The preflight itself judges the container,
///  inside its own function,
///  before it reads the delegation.
/// Why:
///  The check is only worth its sentence if the preflight runs it,
///  and the preflight opens the kernel's device to reach it,
///  so the shape a release file must have is read from the source,
///  as the grant read's control beside this one does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(source.match(/refuseAContainer/g)).toHaveLength(2); // the definition and one call
/// expect(source.indexOf('refuseAContainer(')).toBeLessThan(source.indexOf('refuseWithoutTheDecidedGrants('));
/// ```
#[test]
fn the_preflight_judges_the_container_before_it_reads_the_grants() {
    let source: &str = include_str!("add_preflight.rs");
    let code: Vec<&str> = source
        .lines()
        .map(str::trim_start)
        .filter(|line| return !line.starts_with("//"))
        .collect();
    let joined: String = code.join("\n");
    assert_eq!(
        joined
            .matches("refuse_a_container_that_cannot_serve_clones(")
            .count(),
        2,
        "the container check is defined once and called once: {joined}"
    );
    let preflight_function: usize = joined
        .find("fn preflight_the_add(")
        .expect("the preflight is a function of this file");
    let call: usize = preflight_function
        + joined[preflight_function..]
            .find("refuse_a_container_that_cannot_serve_clones(")
            .expect("the call is in the preflight");
    let container_read: usize = joined
        .find("facts_of(route.container_dataset.as_str())")
        .expect("the preflight reads the container's facts");
    assert!(
        container_read < call,
        "the check judges the reply the preflight read"
    );
    let grants: usize = joined
        .find("refuse_without_the_decided_grants(")
        .expect("the grant read is in the preflight");
    assert!(
        call < grants,
        "the container is judged before the delegation is read, so a wrong container is refused without a grant answer a person would have to read twice"
    );
}

/// What:
///  A container whose reply leaves `setuid` or `devices` out is refused,
///  because OpenZFS omits a property that is at its default,
///  and a property at its default is on.
/// Why:
///  The first guest arm of this round found exactly this:
///  a container the driver built without the two properties answers no entry
///  for either,
///  and the kernel's reply says nothing about them rather than saying on,
///  so a check that read an absent entry as a pass would let a container whose
///  clones mount set-user-ID and device nodes through
///  (`doc/decision/cli-git-zfs-clone-inherits-legacy-from-the-container.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reply = { mountpoint: pair('legacy'), canmount: number(0) };
/// expect(refuseContainer(factsOf(container, reply))).toMatch(/is not in the reply/);
/// ```
#[test]
fn a_container_whose_reply_leaves_a_flag_out_is_refused() {
    use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::facts_of;
    use monochromatic_zfs_request_to_openzfs_kernel_device::{
        DatasetIdentity,
        DmuObjsetStats,
        NvList,
    };
    let mut properties: NvList = NvList::new();
    let mut mountpoint: NvList = NvList::new();
    mountpoint.add_str("value", "legacy");
    mountpoint.add_str("source", CONTAINER_DATASET);
    properties.add_nvlist("mountpoint", mountpoint);
    let mut canmount: NvList = NvList::new();
    canmount.add_u64("value", 0);
    canmount.add_str("source", CONTAINER_DATASET);
    properties.add_nvlist("canmount", canmount);
    let stats: DmuObjsetStats = DmuObjsetStats {
        dds_num_clones: 0,
        dds_creation_txg: 42,
        dds_guid: 9_000_000_000_000_000_002,
        dds_type: crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_limits::FILESYSTEM_OBJECT_SET,
        dds_is_snapshot: 0,
        dds_inconsistent: 0,
        dds_redacted: 0,
        dds_origin: [0; 256],
        dds_flags: 0,
    };
    let facts: crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::CloneObjectFacts =
        facts_of(
            CONTAINER_DATASET,
            &DatasetIdentity {
                stats,
                properties,
            },
        );
    let container: DatasetFacts = DatasetFacts {
        role: DatasetRole::Container,
        name: String::from(CONTAINER_DATASET),
        reading: Reading::Read(facts),
    };
    let refusal: StepRefusal = refuse_a_container_that_cannot_serve_clones(&container).expect_err(
        "a reply that leaves `setuid` out proves nothing about the mount and is refused",
    );
    assert!(
        refusal.message.contains("`setuid` is not in the reply"),
        "the sentence names the missing property: {}",
        refusal.message
    );
    assert!(
        refusal.message.contains(CONTAINER_DATASET),
        "the sentence names the container: {}",
        refusal.message
    );
}

/// What:
///  Assert that the preflight served a source whose `index.lock` stands,
///  by reaching the device seam that follows the source check,
///  with no claim and no slot written.
/// Why:
///  Every lock control asks the same question of the preflight,
///  and the seam's own sentence is how a host control knows the source check let the source through
///  without opening this machine's `/dev/zfs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(preflight(route, plan).message).toBe(NO_DEVICE);
/// expect(existsSync(homeFolder(route.commonDir))).toBe(false);
/// expect(existsSync(route.destination)).toBe(false);
/// ```
fn the_preflight_serves_a_held_index_lock(
    route: &RouteFacts,
    plan: &AddPlan,
) {
    let refusal: StepRefusal = match preflight_the_add(route, plan, &git_context(), &no_device()) {
        Ok(_) => panic!("this fixture has no pool, so the preflight cannot prove the datasets"),
        Err(refusal) => refusal,
    };
    assert_eq!(
        refusal.message, NO_DEVICE,
        "the preflight served the source whose index.lock is held: {}",
        refusal.message
    );
}

/// What:
///  An add whose main checkout holds the commit service's marked `index.lock` is served as a dirty source,
///  with no wait and no refusal.
/// Why:
///  Issue 7120:
///  a commit landing in the checkout holds this marked lock,
///  and the wrapper refused the add's source before the restore's own proof could decide.
///  The marker is written by the service's own builder,
///  so the lock carries the shape the service writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(repo.join('.git/index.lock'), markerText(0, ownIdentity));
/// expect(preflight(route, plan).message).toBe(NO_DEVICE);
/// ```
#[test]
fn a_commit_services_marked_index_lock_is_served_as_a_dirty_source() {
    let (root, route, plan): (PathBuf, RouteFacts, AddPlan) =
        a_checkout_the_route_serves("preflight-lock-marked");
    let marker: String = crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::marker_text(
        0,
        &crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::own_identity,
    )
    .expect("this process has a marker identity");
    std::fs::write(route.common_dir.join("index.lock"), marker.as_bytes())
        .expect("the commit service's marked lock");
    the_preflight_serves_a_held_index_lock(&route, &plan);
    assert!(
        !home_folder(route.common_dir.as_path()).exists(),
        "the claim is not taken when the preflight reaches the device seam"
    );
    assert!(!route.destination.exists(), "the slot stays empty");
    remove(root.as_path());
}

/// What:
///  An add whose main checkout is held by another program's live Git `index.lock` is served as a dirty source,
///  with no wait and no refusal.
/// Why:
///  The live commit writes its whole index into `index.lock` through its editor and is still running when the add
///  reaches the preflight;
///  the lock is real Git's own and its holder is alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live = aLiveCommitInItsEditor(fixture, repo);
/// expect(existsSync(repo.join('.git/index.lock'))).toBe(true);
/// expect(preflight(route, plan).message).toBe(NO_DEVICE);
/// release(live); expect(await live.child).toBe(0);
/// ```
#[test]
fn a_live_git_holding_index_lock_is_served_as_a_dirty_source() {
    let (root, route, plan): (PathBuf, RouteFacts, AddPlan) =
        a_checkout_the_route_serves("preflight-lock-live");
    git(
        route.source_root.as_path(),
        &["config", "core.lockfilePid", "true"],
    );
    std::fs::write(route.source_root.join("tracked.txt"), b"first\n").expect("the tracked file");
    git(route.source_root.as_path(), &["add", "--", "tracked.txt"]);
    git(
        route.source_root.as_path(),
        &["commit", "--quiet", "--message=first"],
    );
    std::fs::write(route.source_root.join("tracked.txt"), b"second\n")
        .expect("the edit the live commit holds");
    let ready: PathBuf = root.join("editor-ready");
    let let_go: PathBuf = root.join("editor-let-go");
    let editor: PathBuf = root.join("editor.sh");
    executable(
        editor.as_path(),
        format!(
            "#!/bin/sh\nprintf 'the live commit\\n' > \"$1\"\ntouch '{}'\nwhile [ ! -e '{}' ]; do sleep 0.05; done\nexit 0\n",
            ready.display(),
            let_go.display()
        )
        .as_bytes(),
    );
    let mut command: Command = Command::new(REAL_GIT);
    command
        .current_dir(route.source_root.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG)
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .env("GIT_EDITOR", editor.as_path())
        .env("EDITOR", editor.as_path())
        .args(["commit", "--all", "--quiet"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let child: std::process::Child = spawn_owned(&mut command).expect("the live commit starts");
    let began: Instant = Instant::now();
    while !ready.exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "the live commit never opened its editor"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(
        route.common_dir.join("index.lock").exists(),
        "the live commit holds index.lock through its editor"
    );
    the_preflight_serves_a_held_index_lock(&route, &plan);
    std::fs::write(let_go.as_path(), b"go\n").expect("the editor finishes");
    let ended: std::process::ExitStatus =
        wait_within(child, FIXTURE_GIT_BOUND).expect("the live commit ends");
    assert!(ended.success(), "the live commit landed: {ended}");
    remove(root.as_path());
}

/// What:
///  An add over an `index.lock` whose holder has gone is served as a dirty source,
///  with no wait and no refusal.
/// Why:
///  A killed Git leaves its lock behind with no process to release it;
///  the add must not wait for a holder that cannot act,
///  and the source check now serves the whole index the killed command left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runToEnd('sh', ['-c', `printf gone > '${lock}'`]);
/// expect(existsSync(lock)).toBe(true);
/// expect(preflight(route, plan).message).toBe(NO_DEVICE);
/// ```
#[test]
fn an_index_lock_whose_holder_is_gone_is_served_as_a_dirty_source() {
    let (root, route, plan): (PathBuf, RouteFacts, AddPlan) =
        a_checkout_the_route_serves("preflight-lock-gone");
    let lock: PathBuf = route.common_dir.join("index.lock");
    let writer: PathBuf = root.join("write-lock-and-exit.sh");
    executable(
        writer.as_path(),
        b"#!/bin/sh\nprintf 'a lock left by a process that has gone\\n' > \"$1\"\nexit 0\n",
    );
    let mut write_lock: Command = Command::new(writer.as_path());
    write_lock.arg(lock.as_path());
    let writer_child: std::process::Child =
        spawn_owned(&mut write_lock).expect("the short-lived writer runs");
    let status: std::process::ExitStatus =
        wait_within(writer_child, FIXTURE_GIT_BOUND).expect("the short-lived writer ends");
    assert!(
        status.success(),
        "the writer left the lock and ended: {status}"
    );
    assert!(lock.exists(), "the lock the ended writer left stands");
    the_preflight_serves_a_held_index_lock(&route, &plan);
    remove(root.as_path());
}

/// What:
///  A main checkout with one tracked file whose recorded time is older than the index.
/// Why:
///  The tracked proof can vouch for a file only when the index's second is later than the file's,
///  so a control that needs a source with an untracked path and a passed tracked proof ages the file first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { root, route, plan } = aCheckoutWithAnAgedTrackedFile('preflight-aged');
/// ```
fn a_checkout_with_an_aged_tracked_file(name: &str) -> (PathBuf, RouteFacts, AddPlan) {
    let (root, route, plan): (PathBuf, RouteFacts, AddPlan) = a_checkout_the_route_serves(name);
    let tracked: PathBuf = route.source_root.join("tracked.txt");
    std::fs::write(tracked.as_path(), b"first\n").expect("the tracked file");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age(tracked.as_path());
    git(route.source_root.as_path(), &["add", "--", "tracked.txt"]);
    git(
        route.source_root.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    return (root, route, plan);
}

/// What:
///  Put both question counts of this thread back to zero before a control runs one preflight.
/// Why:
///  A control reads the counts of the questions its own preflight asked,
///  and another test on the same thread must not leave its calls in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// dirtySourceCalls = 0; directoryQuestionCalls = 0;
/// ```
fn reset_the_preflight_question_counts() {
    crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean::DIRTY_SOURCE_CALLS.with(|count| count.set(0));
    crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_source_the_restore_cannot_prove::DIRECTORY_QUESTION_CALLS.with(|count| count.set(0));
}

/// What:
///  How many times this thread called `dirty_source`.
/// Why:
///  A control asserts this count instead of a duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dirtySourceCalls = () => dirtySourceCallCount;
/// ```
fn dirty_source_calls() -> usize {
    return crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean::DIRTY_SOURCE_CALLS.with(|count| return count.get());
}

/// What:
///  How many times this thread asked whether a tracked path holds a directory.
/// Why:
///  A control asserts this count instead of a duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directoryQuestionCalls = () => directoryQuestionCallCount;
/// ```
fn directory_question_calls() -> usize {
    return crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_source_the_restore_cannot_prove::DIRECTORY_QUESTION_CALLS
        .with(|count| return count.get());
}

/// What:
///  A source whose only fault is an untracked path reuses the state its tracked proof read.
/// Why:
///  The tracked proof already passed every entry of the index and stat of every tracked file,
///  so asking `dirty_source` for a second reading of the state and asking whether a tracked path is a directory
///  are both questions whose answers the same add holds a moment earlier.
///  A control that reads either count is red before the reuse exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile('loose.txt', 'x'); expect(preflight().message).toBe(NO_DEVICE);
/// expect(dirtySourceCalls()).toBe(0); expect(directoryQuestionCalls()).toBe(0);
/// ```
#[test]
fn an_untracked_only_source_reuses_its_tracked_proof() {
    let (root, route, plan): (PathBuf, RouteFacts, AddPlan) =
        a_checkout_with_an_aged_tracked_file("preflight-untracked-reuses-proof");
    std::fs::write(route.source_root.join("loose.txt"), b"x\n").expect("the untracked file");
    reset_the_preflight_question_counts();
    let refusal: StepRefusal = match preflight_the_add(&route, &plan, &git_context(), &no_device())
    {
        Ok(_) => panic!("the fixture reaches the device seam only"),
        Err(refusal) => refusal,
    };
    assert_eq!(
        refusal.message, NO_DEVICE,
        "the untracked path is a source the preflight serves"
    );
    assert_eq!(
        dirty_source_calls(),
        0,
        "the untracked-only source reuses the tracked proof instead of reading its state afresh"
    );
    assert_eq!(
        directory_question_calls(),
        0,
        "the passed tracked proof already answered that no tracked path holds a directory"
    );
    remove(root.as_path());
}

/// What:
///  A tracked change reads the state once through the status check and asks whether a tracked path holds a directory.
/// Why:
///  The status check reads the index once and does not call `dirty_source` again,
///  and the directory question runs on the tracked paths that status named.
///  A control that skipped the directory question for every changed source is red here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile('tracked.txt', 'changed'); expect(preflight().message).toBe(NO_DEVICE);
/// expect(dirtySourceCalls()).toBe(0); expect(directoryQuestionCalls()).toBe(1);
/// ```
#[test]
fn a_tracked_change_asks_for_a_directory_after_one_state_read() {
    let (root, route, plan): (PathBuf, RouteFacts, AddPlan) =
        a_checkout_with_an_aged_tracked_file("preflight-tracked-change-keeps-questions");
    std::fs::write(route.source_root.join("tracked.txt"), b"changed\n").expect("the tracked edit");
    reset_the_preflight_question_counts();
    let refusal: StepRefusal = match preflight_the_add(&route, &plan, &git_context(), &no_device())
    {
        Ok(_) => panic!("the fixture reaches the device seam only"),
        Err(refusal) => refusal,
    };
    assert_eq!(
        refusal.message, NO_DEVICE,
        "an ordinary tracked change is a source the preflight serves"
    );
    assert_eq!(
        dirty_source_calls(),
        0,
        "the status check reads the state once and never calls dirty_source"
    );
    assert_eq!(
        directory_question_calls(),
        1,
        "a tracked change still asks whether a tracked path holds a directory"
    );
    remove(root.as_path());
}

/// What:
///  A directory where the index records a file is still a decline beside an untracked path.
/// Why:
///  The directory reason stands first in the restore's reasons,
///  and an untracked path alone must not let the reuse drop it.
///  A control that skipped the directory question for every dirty source is red here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync('tracked.txt'); mkdirSync('tracked.txt'); writeFile('loose.txt', 'x');
/// expect(preflight().kind).toBe('declined'); expect(line).toContain('tracked.txt is a directory');
/// expect(directoryQuestionCalls()).toBe(1);
/// ```
#[test]
fn a_directory_at_a_tracked_path_is_named_beside_an_untracked_path() {
    let (root, route, plan): (PathBuf, RouteFacts, AddPlan) =
        a_checkout_with_an_aged_tracked_file("preflight-directory-beside-untracked");
    let tracked: PathBuf = route.source_root.join("tracked.txt");
    std::fs::remove_file(tracked.as_path()).expect("the file goes");
    std::fs::create_dir(tracked.as_path()).expect("the directory takes its name");
    std::fs::write(tracked.join("inside.txt"), b"inside\n").expect("a file inside it");
    std::fs::write(route.source_root.join("loose.txt"), b"x\n").expect("the untracked file");
    reset_the_preflight_question_counts();
    let answered: Answered<Preflight> =
        match preflight_the_add(&route, &plan, &git_context(), &no_device()) {
            Ok(answered) => answered,
            Err(refusal) => panic!(
                "the route declines this source rather than failing the add: {}",
                refusal.message
            ),
        };
    let decline: Decline = match answered {
        Answered::Declined(decline) => decline,
        Answered::Served(_) => panic!("the fixture reaches no served route"),
    };
    let line: String = decline.line();
    assert!(
        line.contains("tracked.txt is a directory where the index records a file"),
        "the directory reason survives beside the untracked path: {line}"
    );
    assert_eq!(
        directory_question_calls(),
        1,
        "a tracked refusal still asks the directory question"
    );
    remove(root.as_path());
}
