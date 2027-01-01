//! Controls for what root believes about an unmounted clone from the account's own destruction plan:
//! a private plan of this clone answers done,
//! while another account's file,
//! a link,
//! a widened mode,
//! a wrong GUID or identity and a mounted clone answer nothing.

use super::{
    a_plan_answers_done_when_mounted_nowhere,
    a_plan_proves_this_clone_for_root,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fixtures::sample_facts;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_check::VerifiedClone;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};
use std::path::{
    Path,
    PathBuf,
};

const DATASET: &str = "pool/clones/one";
const GUID: u64 = 7_828_944_690_444_299_989;
const SLOT: &str = "one";

struct APlanFixture {
    checkout: PathBuf,
    common: PathBuf,
    slot: PathBuf,
    owner: u32,
    verified: VerifiedClone,
}

fn a_plan_fixture(name: &str) -> APlanFixture {
    let checkout: PathBuf = fixture(&format!("root-plan-{name}"));
    let common: PathBuf = checkout.join(".git");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    let slot: PathBuf = checkout.join(".claude").join("worktrees").join(SLOT);
    let dataset = DatasetGuid::parse(GUID.to_string().as_str()).expect("canonical GUID");
    let owner: u32 = std::fs::metadata(checkout.as_path())
        .expect("the checkout's metadata")
        .uid();
    return APlanFixture {
        checkout,
        common,
        slot,
        owner,
        verified: VerifiedClone {
            slot: String::from(SLOT),
            dataset,
            dataset_name: String::from(DATASET),
        },
    };
}

fn plant_a_plan(
    fixture: &APlanFixture,
    clone_guid: DatasetGuid,
    clone_dataset: &str,
    target: &Path,
) -> PathBuf {
    let mut facts = sample_facts();
    facts.clone_guid = clone_guid;
    facts.clone_dataset = String::from(clone_dataset);
    facts.target = target.to_path_buf();
    let plan: DestructionPlan = DestructionPlan::first_write(facts, &[]);
    let folder: PlanFolder =
        PlanFolder::open_or_create(fixture.common.as_path()).expect("the plan folder opens");
    return folder.publish(&plan).expect("the plan publishes");
}

fn the_written_plan_path(
    fixture: &APlanFixture,
    clone_guid: DatasetGuid,
) -> PathBuf {
    return plans_folder(fixture.common.as_path()).join(clone_guid.file_name());
}

#[test]
fn a_private_plan_of_this_clone_answers_when_mounted_nowhere() {
    let fixture: APlanFixture = a_plan_fixture("accepts");
    let _plan: PathBuf = plant_a_plan(
        &fixture,
        fixture.verified.dataset,
        DATASET,
        fixture.slot.as_path(),
    );
    assert!(
        a_plan_proves_this_clone_for_root(
            fixture.checkout.as_path(),
            fixture.owner,
            &fixture.verified,
            fixture.slot.as_path(),
        ),
        "root reads a private plan of this account that names this clone's dataset, GUID and slot"
    );
    assert!(
        a_plan_answers_done_when_mounted_nowhere(
            fixture.checkout.as_path(),
            fixture.owner,
            &fixture.verified,
            fixture.slot.as_path(),
            true,
        ),
        "a plan answers done when the clone is mounted nowhere"
    );
    assert!(
        !a_plan_answers_done_when_mounted_nowhere(
            fixture.checkout.as_path(),
            fixture.owner,
            &fixture.verified,
            fixture.slot.as_path(),
            false,
        ),
        "a plan never answers done while the clone is mounted anywhere"
    );
    remove(fixture.checkout.as_path());
}

#[test]
fn another_accounts_plan_file_is_refused_and_a_widened_mode_too() {
    let fixture: APlanFixture = a_plan_fixture("hostile-owner-mode");
    let plan: PathBuf = plant_a_plan(
        &fixture,
        fixture.verified.dataset,
        DATASET,
        fixture.slot.as_path(),
    );
    assert!(
        !a_plan_proves_this_clone_for_root(
            fixture.checkout.as_path(),
            fixture.owner.wrapping_add(1),
            &fixture.verified,
            fixture.slot.as_path(),
        ),
        "a plan file owned by another account than root expects proves nothing"
    );
    std::fs::set_permissions(plan.as_path(), std::fs::Permissions::from_mode(0o644))
        .expect("the plan's mode is widened");
    assert!(
        !a_plan_proves_this_clone_for_root(
            fixture.checkout.as_path(),
            fixture.owner,
            &fixture.verified,
            fixture.slot.as_path(),
        ),
        "a plan file whose mode is wider than 0600 proves nothing"
    );
    remove(fixture.checkout.as_path());
}

#[test]
fn a_link_under_the_plans_name_is_refused() {
    let fixture: APlanFixture = a_plan_fixture("hostile-link");
    let plan: PathBuf = plant_a_plan(
        &fixture,
        fixture.verified.dataset,
        DATASET,
        fixture.slot.as_path(),
    );
    let target: PathBuf = plans_folder(fixture.common.as_path()).join("elsewhere");
    std::fs::rename(plan.as_path(), target.as_path()).expect("the plan moves aside");
    std::os::unix::fs::symlink(target.as_path(), plan.as_path()).expect("the link is planted");
    assert!(
        !a_plan_proves_this_clone_for_root(
            fixture.checkout.as_path(),
            fixture.owner,
            &fixture.verified,
            fixture.slot.as_path(),
        ),
        "root follows no link at the plan's name"
    );
    remove(fixture.checkout.as_path());
}

#[test]
fn a_wrong_guid_dataset_or_slot_is_refused() {
    let fixture: APlanFixture = a_plan_fixture("hostile-identity");
    let other_guid = DatasetGuid::parse((GUID + 1).to_string().as_str()).expect("canonical GUID");
    let _other_clone: PathBuf = plant_a_plan(&fixture, other_guid, DATASET, fixture.slot.as_path());
    assert!(
        !a_plan_proves_this_clone_for_root(
            fixture.checkout.as_path(),
            fixture.owner,
            &fixture.verified,
            fixture.slot.as_path(),
        ),
        "a plan filed under another clone's GUID proves nothing for this clone"
    );
    let plan: PathBuf = plant_a_plan(
        &fixture,
        fixture.verified.dataset,
        DATASET,
        fixture.slot.as_path(),
    );
    let text: String = std::fs::read_to_string(plan.as_path()).expect("the plan reads");
    let from: String = format!("cloneGuid={}\n", fixture.verified.dataset.file_name());
    let to: String = format!("cloneGuid={}\n", other_guid.file_name());
    let changed: String = text.replacen(from.as_str(), to.as_str(), 1);
    assert_ne!(changed, text, "the plan's GUID line changes");
    std::fs::write(plan.as_path(), changed.as_bytes()).expect("the changed plan writes");
    std::fs::set_permissions(plan.as_path(), std::fs::Permissions::from_mode(0o600))
        .expect("the changed plan keeps the private mode");
    assert!(
        !a_plan_proves_this_clone_for_root(
            fixture.checkout.as_path(),
            fixture.owner,
            &fixture.verified,
            fixture.slot.as_path(),
        ),
        "a plan whose own GUID line disagrees with its name proves nothing"
    );
    let _wrong_dataset: PathBuf = plant_a_plan(
        &fixture,
        fixture.verified.dataset,
        "pool/clones/another",
        fixture.slot.as_path(),
    );
    assert!(
        !a_plan_proves_this_clone_for_root(
            fixture.checkout.as_path(),
            fixture.owner,
            &fixture.verified,
            fixture.slot.as_path(),
        ),
        "a plan naming another dataset proves nothing for this clone"
    );
    let _wrong_slot: PathBuf = plant_a_plan(
        &fixture,
        fixture.verified.dataset,
        DATASET,
        fixture
            .checkout
            .join(".claude")
            .join("worktrees")
            .join("two")
            .as_path(),
    );
    assert!(
        !a_plan_proves_this_clone_for_root(
            fixture.checkout.as_path(),
            fixture.owner,
            &fixture.verified,
            fixture.slot.as_path(),
        ),
        "a plan naming another slot proves nothing for this clone"
    );
    assert_eq!(
        the_written_plan_path(&fixture, fixture.verified.dataset).parent(),
        Some(plans_folder(fixture.common.as_path()).as_path()),
        "the planted plans stand in the plan folder"
    );
    remove(fixture.checkout.as_path());
}
