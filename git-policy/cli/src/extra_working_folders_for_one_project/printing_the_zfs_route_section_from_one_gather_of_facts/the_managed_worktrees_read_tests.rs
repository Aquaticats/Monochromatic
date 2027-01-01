//! Controls for the owed-destruction line the worktree listing adds for a plan whose binding is already gone.
use super::{
    OwedDestructionReads,
    owed_destruction_notes,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::holder_report::{
    AProvenHolder,
    TheHoldersOfOneClone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_retention_checks::AccountingFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_clone::accounting;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::Path;

/// One scripted answer for the owed line's size and holders.
struct ScriptedOwedReads {
    accounting: Reading<AccountingFacts>,
    scan: Result<TheHoldersOfOneClone, String>,
}

impl OwedDestructionReads for ScriptedOwedReads {
    fn accounting_of(
        &self,
        _dataset: &str,
    ) -> Reading<AccountingFacts> {
        return self.accounting.clone();
    }

    fn holder_scan_of(
        &self,
        _dataset: &str,
        _clone_guid: DatasetGuid,
        _plan: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan,
    ) -> Result<TheHoldersOfOneClone, String> {
        return self.scan.clone();
    }
}

#[test]
fn an_owed_plan_without_a_binding_still_earns_a_doctor_line() {
    let root = fixture("doctor-owed-plan-listing");
    let checkout = root.join("checkout");
    let common = checkout.join(".git");
    std::fs::create_dir_all(common.as_path()).expect("the fixture common directory");
    let mut plan = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fixtures::sample_plan();
    plan.head = HeadWord::Owed;
    let folder = PlanFolder::open_or_create(common.as_path()).expect("the fixture plan folder");
    let published = folder.publish(&plan).expect("the fixture plan publishes");
    assert!(published.exists());
    let pid = std::process::id();
    let reads = ScriptedOwedReads {
        accounting: Reading::Read(accounting(plan.facts.clone_dataset.as_str(), 4096)),
        scan: Ok(TheHoldersOfOneClone {
            holders: vec![AProvenHolder {
                namespace: String::from("mnt:[4026532001]"),
                task: pid,
                mount_point: std::path::PathBuf::from("/srv/steam-copy"),
            }],
            own_mounts: Vec::new(),
            own_namespace: None,
            incomplete: Vec::new(),
        }),
    };
    let notes: Vec<String> = owed_destruction_notes(checkout.as_path(), common.as_path(), &reads);
    let line: &str = notes
        .first()
        .expect("the owed plan earns one line without a binding");
    for wanted in [
        plan.facts.clone_dataset.as_str(),
        "4096",
        "mnt:[4026532001]",
        "/srv/steam-copy",
        plan.facts.started.as_str(),
        &format!("process {pid}"),
    ] {
        assert!(
            line.contains(wanted),
            "the owed line names `{wanted}`: {line}"
        );
    }
    assert!(
        line.contains("waits for"),
        "the owed line says what it waits for: {line}"
    );
    let _: &Path = checkout.as_path();
}
