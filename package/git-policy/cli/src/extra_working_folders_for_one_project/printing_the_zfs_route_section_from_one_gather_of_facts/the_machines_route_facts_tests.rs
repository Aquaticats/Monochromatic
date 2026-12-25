//! What:
//!  The controls of the whole gather:
//!  a machine at the design's own state,
//!  one read that failed,
//!  a layout the gather cannot name,
//!  and the clone group the sibling round fills.
//! Why:
//!  The gather is one body that reads every fact in the design's order,
//!  so a control must show that every fact arrives,
//!  that one failed read costs its own checks and no other,
//!  and that a machine whose layout cannot be named answers the sentence instead of a report about names nobody read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const gathered = the_machines_route_facts({ places, pool, mounts, store, readiness, receipts });
//! expect(gathered.unread).toEqual([]);
//! ```

/// The pool a control scripts.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::a_scripted_pool_for_each_control::AScriptedPool;
/// One fixture of the whole route,
/// and the table a control removes the layout from.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::one_fixtures_places_and_readers::{
    AStatedEntry,
    TheFixturesReaders,
    THE_SLOT,
    a_table_naming_no_checkout_dataset,
    the_underlays_own,
};
/// Real Git and wrapper file names in a disposable checkout.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::common_directory_in;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{binding_name, home_folder};
/// The section `doctor` prints from one gather,
/// which a control builds from the fixture's own gather.
use super::super::the_route_section;
/// The value the whole gather answers,
/// its refusal,
/// and the section a control reads it through.
use super::{
    MachineFactsRefusal,
    MachineRouteFacts,
    TheMachinesReads,
    empty_clone_inventory,
    the_machines_route_facts,
};
/// The gate's install path,
/// which the boot setup's finding names.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_names::BOOT_GATE_UNIT_PATH;
/// One check's stable name,
/// and its report line.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckOutcome,
    CheckReport,
};
/// One dataset's role,
/// its name and what its read answered.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::{
    DatasetFacts,
    DatasetRole,
};
/// What one dataset's read answered.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
/// The healthy route's one managed clone,
/// and its one request that asks.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts::healthy_route_facts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_clone::healthy_clone;
/// A clone listing and what the reads behind it answered,
/// which a control states rather than reads.
use super::super::the_managed_worktrees_read::WorktreesRead;
/// The checks over the facts this gather reads.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks::route_checks;
/// The names the design's layout fixes.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_boot_and_sanoid::THE_RECORDED_GUID;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_mounts_and_staging_folder::mount_row;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::{
    CHECKOUT_DATASET,
    CLONE_DATASET,
    CONTAINER_DATASET,
    LIVE_BOOT,
    STAGING_PREFIX,
};
/// A mount table whose text a control writes,
/// which is the reader a fixture writes its own table into.
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_table::ScriptedMountTable;
/// The account this process runs as,
/// which the fixture's folders belong to.
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_grants::this_account;
/// The store folder a control opened,
/// and the refusal of one that could not be.
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    SlotIdentityStore,
    StoreRefusal,
};
/// Where the rows of the table a control hands come from,
/// which is the seam the layout's reader takes.
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::MountedDatasets;
/// The repository's staging claim and the staged-folder record beside its folder,
/// which the production path reads.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::StagedFolderRecord;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::{
    CLAIM_FOLDER,
    StagingClaim,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::{
    staging_claim_name,
    staging_folder_name,
    staging_record_name,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_folder_checks::STAGING_FOLDER_MODE;
/// The owner and mode bits the staged folder and its files are written with,
/// and the folder identity the metadata reports.
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};
/// The owned path a fixture's common Git directory is kept in.
use std::path::PathBuf;

/// What:
///  One gather over one fixture,
///  one scripted pool,
///  and one mount table.
/// Why:
///  `mounts` is the table the layout's reader is handed,
///  behind the `MountedDatasets` interface:
///  `&dyn MountedDatasets` is a reference to any reader of a mount table.
///  A configuration file that names every fact never asks it,
///  and a file that is gone is read against it,
///  so no control of this folder reaches this machine's own mounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gathered(fixture: TheFixturesReaders, pool: AScriptedPool, mounts: MountedDatasets)
/// ```
fn gathered(
    fixture: &TheFixturesReaders,
    pool: &AScriptedPool,
    mounts: &dyn MountedDatasets,
) -> Result<MachineRouteFacts, MachineFactsRefusal> {
    let store: Result<SlotIdentityStore, StoreRefusal> = fixture.store();
    // What:     the entry at the fixture's checkout path, stated as the underlay's own, which the boot protection's
    //           line reads.
    // Why:      This control lists the checks a fixture cannot prove, so the entry answers from facts a control states
    //           rather than from this machine's path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = AStatedEntry.stating(theUnderlaysOwn(thisAccount()));
    // ```
    let entry: AStatedEntry = AStatedEntry::stating(the_underlays_own(this_account()));
    let common: PathBuf = fixture.common();
    let reads: TheMachinesReads<'_> = TheMachinesReads {
        places: &fixture.places,
        common: common.as_path(),
        pool,
        mounts,
        entry: &entry,
        store: store.as_ref(),
        readiness: &fixture.readiness,
        receipts: &fixture.receipts,
    };
    return the_machines_route_facts(reads);
}

/// What:
///  A machine at the design's state gives every machine fact from its own read,
///  and only the checks a fixture cannot prove are reported as unknown.
/// Why:
///  The report prints these facts under the checks' own names,
///  so one fact left at a placeholder would answer a check nobody could explain.
///  The slot's walk opens the store under root control,
///  which a fixture's folder cannot answer,
///  so that one check answers unknown here and the guest arm proves its pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(gathered.unread).toEqual([]);
/// expect(gathered.route.pool.pool).toBe('zpcachyos');
/// ```
#[test]
fn a_machine_at_the_design_s_state_answers_every_fact_and_no_unknown() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("gather-healthy");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    // What:     `mounts` is the fixture's own table, the text its file holds, as the reader the layout takes.
    // Why:      The gather reads the layout against the table it is handed, and a control hands the one it wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounts = fixture.theTableItWrote();
    // ```
    let mounts: ScriptedMountTable = fixture.the_table_it_wrote();
    let facts: MachineRouteFacts =
        gathered(&fixture, &pool, &mounts).expect("a machine at the design's state");
    assert!(facts.unread.is_empty(), "{:?}", facts.unread);
    assert_eq!(facts.route.device.path, fixture.places.device);
    assert_eq!(facts.route.pool.pool, "zpcachyos");
    assert_eq!(facts.route.datasets.len(), 3);
    assert_eq!(facts.route.datasets[2].name, CLONE_DATASET);
    assert_eq!(facts.route.mounts.rows.len(), 4);
    assert_eq!(facts.route.store.slots.len(), 1);
    assert_eq!(facts.route.slots.len(), 1);
    assert_eq!(facts.route.live_boot, LIVE_BOOT);
    assert_eq!(facts.route.requests.len(), 1);
    assert_eq!(facts.route.requests[0].clone, CLONE_DATASET);
    assert_eq!(facts.route.requests[0].intent, None);
    assert_eq!(facts.route.delegation.checkout_dataset, CHECKOUT_DATASET);
    assert_eq!(facts.route.delegation.container_dataset, CONTAINER_DATASET);
    let reports: Vec<CheckReport> = route_checks(&facts.route);
    let unknown: Vec<Check> = reports
        .iter()
        .filter(|report| return report.unknown())
        .map(|report| return report.check)
        .collect();
    // The fixture has no Sanoid file. The backup restore arm is still unmeasured,
    // and the slot's walk refuses a store a fixture cannot put under root
    // control; the cancel command's line passes on the build's own grammar, the covered entry's line answers the entry
    // this control stated (a folder on its parent's device whose flag is clear), the boot setup's line answers the plan
    // this fixture's unit folder does not hold, and every other check answers from its own fact.
    assert_eq!(
        unknown,
        vec![Check::SlotIdentity, Check::BackupCoverage, Check::Sanoid,]
    );
    // What:     the covered entry's line, which this control reads beside the others it counts.
    // Why:      A stated entry whose flag is clear is a finding rather than an unknown, and that is the change this
    //           round made to the line: the gather reads the checkout path now, so the entry is no later step's to read.
    let protection: &CheckReport = reports
        .iter()
        .find(|report| return report.check == Check::BootProtection)
        .expect("the section prints the covered entry's line");
    assert!(
        protection
            .line()
            .contains("zfs: boot-protection: finding: immutable: "),
        "{}",
        protection.line()
    );
    // What:     the boot setup's line, which this control reads beside the others it counts.
    // Why:      A machine whose unit folder holds no plan is a finding rather than an unknown, and that is the change
    //           this round made to the line. The finding names the install path systemd reads, so a person knows which
    //           file to write.
    let setup: &CheckReport = reports
        .iter()
        .find(|report| return report.check == Check::ServiceUnit)
        .expect("the section prints the boot setup's line");
    assert!(
        setup
            .line()
            .contains("zfs: service-unit: finding: installed-file: "),
        "{}",
        setup.line()
    );
    assert!(
        setup.line().contains(BOOT_GATE_UNIT_PATH),
        "{}",
        setup.line()
    );
}

/// What:
///  A mount table nobody could read answers the four checks that read a row,
///  and every other check still answers from its own facts.
/// Why:
///  One unreadable file must cost its own checks and no other,
///  which is what a partial read is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(gathered.unread.map((r) => r.check)).toEqual(['checkout-mount', 'checkout-propagation', 'nested-reachability', 'staging-bind-propagation']);
/// ```
#[test]
fn one_failed_read_answers_its_own_checks_and_no_other() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("gather-partial");
    // The table's text is taken before the file goes, because the reader a control hands holds that text rather
    // than the file.
    let mounts: ScriptedMountTable = fixture.the_table_it_wrote();
    std::fs::remove_file(fixture.places.mount_table.as_path()).expect("the table goes");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    let facts: MachineRouteFacts =
        gathered(&fixture, &pool, &mounts).expect("the rest of the machine still reads");
    assert_eq!(
        facts
            .unread
            .iter()
            .map(|report| return report.check)
            .collect::<Vec<Check>>(),
        vec![
            Check::CheckoutMount,
            Check::CheckoutPropagation,
            Check::NestedReachability,
            Check::StagingBindPropagation,
        ]
    );
    assert_eq!(facts.route.datasets.len(), 3);
    assert_eq!(facts.route.store.slots.len(), 1);
}

/// What:
///  A layout the gather cannot name answers the refusal naming the file,
///  and no value at all.
/// Why:
///  Without the checkout's path and the two datasets no route fact can be named,
///  and a report over invented names would send a person to the wrong datasets.
///  The configuration file is the fixture's own read,
///  and the table a control hands names no dataset the design's leaf name matches,
///  so the design's fallback finds nothing there either:
///  this is a machine where neither the file nor the table names a checkout,
///  and every place the fallback looks is a value a control wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theMachinesRouteFacts(reads)).toMatchObject({ why: expect.stringContaining('could not be named') });
/// ```
#[test]
fn a_layout_the_gather_cannot_name_answers_the_refusal() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("gather-no-layout");
    std::fs::remove_file(fixture.places.configuration.as_path()).expect("the configuration goes");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    // What:     `mounts` is a table this control wrote, holding a root dataset and a tmpfs and no checkout dataset.
    // Why:      The fallback finds the checkout by a dataset's last name component, so a table naming the design's
    //           checkout would answer a layout where this control requires the refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounts = aTableNamingNoCheckoutDataset();
    // ```
    let mounts: ScriptedMountTable = a_table_naming_no_checkout_dataset();
    let refusal: MachineFactsRefusal = gathered(&fixture, &pool, &mounts)
        .err()
        .expect("a layout nobody named is a refusal");
    assert!(
        refusal
            .why
            .contains(fixture.places.configuration.display().to_string().as_str()),
        "{}",
        refusal.why
    );
    assert!(
        refusal.why.contains("could not be named"),
        "{}",
        refusal.why
    );
}

/// An account's slot identity can outlive a clone.
/// A complete pair of Git pointers without a binding or clone mount is an ordinary worktree.
#[test]
fn the_live_report_recognizes_an_ordinary_registration_without_a_clone() {
    let fixture = TheFixturesReaders::made("gather-ordinary");
    let common = common_directory_in(&fixture.checkout);
    let slot = fixture.worktrees().join(THE_SLOT);
    let registration = common.join("worktrees").join("ordinary");
    std::fs::create_dir_all(&registration).expect("the registration");
    let pointer = slot.join(".git");
    std::fs::write(registration.join("commondir"), "../..\n").expect("the common directory");
    std::fs::write(
        registration.join("gitdir"),
        format!("{}\n", pointer.display()),
    )
    .expect("the reverse pointer");
    std::fs::write(&pointer, format!("gitdir: {}\n", registration.display()))
        .expect("the forward pointer");
    let pool = AScriptedPool::a_healthy_machine();
    let mounts = fixture.the_table_it_wrote();
    let facts = gathered(&fixture, &pool, &mounts).expect("the machine's facts");
    assert!(facts.route.clones.is_empty());
    let section = the_route_section(&facts);
    assert!(
        section.contains(&format!("ordinary Git worktree `{THE_SLOT}`")),
        "{section}"
    );
    assert!(!section.contains("zfs: clone-state:"), "{section}");
    // Git's --relative-paths anchors each pointer at the folder that holds it.
    std::fs::write(
        registration.join("gitdir"),
        format!("../../../.claude/worktrees/{THE_SLOT}/.git\n"),
    )
    .expect("a relative reverse pointer");
    std::fs::write(&pointer, "gitdir: ../../../.git/worktrees/ordinary\n")
        .expect("a relative forward pointer");
    let relative = the_route_section(&gathered(&fixture, &pool, &mounts).expect("relative paths"));
    assert!(
        relative.contains(&format!("ordinary Git worktree `{THE_SLOT}`")),
        "{relative}"
    );
    std::fs::write(&pointer, "gitdir: elsewhere\n").expect("change only the worktree pointer");
    let changed =
        the_route_section(&gathered(&fixture, &pool, &mounts).expect("the changed facts"));
    assert!(!changed.contains("ordinary Git worktree"), "{changed}");
    assert!(
        changed.contains("registration without a binding"),
        "{changed}"
    );
}

/// A failed listing does not prove an empty list and must not hide unrelated checks.
#[test]
fn the_live_report_distinguishes_an_unreadable_binding_folder_from_no_bindings() {
    let fixture = TheFixturesReaders::made("gather-unreadable-home");
    let common = common_directory_in(&fixture.checkout);
    let home = home_folder(&common);
    let pool = AScriptedPool::a_healthy_machine();
    let mounts = fixture.the_table_it_wrote();
    let before = the_route_section(&gathered(&fixture, &pool, &mounts).expect("the empty reading"));
    assert!(before.contains("no managed worktree bindings"), "{before}");
    std::fs::create_dir_all(home.parent().expect("the binding parent")).expect("the parent");
    std::fs::write(&home, "not a folder").expect("an unreadable listing");
    let after =
        the_route_section(&gathered(&fixture, &pool, &mounts).expect("the remaining checks"));
    assert!(after.contains("clone records: unknown:"), "{after}");
    assert!(after.contains(home.to_string_lossy().as_ref()), "{after}");
    assert!(!after.contains("no managed worktree bindings"), "{after}");
    assert!(after.contains("zfs: backup-coverage:"), "{after}");
}

/// The layout can name a dataset even when this process cannot see its live mount.
/// Files in a bare mount point must never supply the checkout's clone evidence.
#[test]
fn an_unproven_checkout_mount_keeps_underlying_records_out_of_doctor() {
    let fixture = TheFixturesReaders::made("gather-covered-slot");
    let common = common_directory_in(&fixture.checkout);
    let home = home_folder(&common);
    std::fs::create_dir_all(&home).expect("the covered folder");
    let binding = home.join(binding_name(THE_SLOT));
    std::fs::write(&binding, "covered bytes").expect("a file underneath the mount");
    let pool = AScriptedPool::a_healthy_machine();
    let mounts = fixture.the_table_it_wrote();
    let active = std::fs::read(&fixture.places.mount_table).expect("the live rows");
    std::fs::write(&fixture.places.mount_table, []).expect("hide only the live rows");
    let empty = gathered(&fixture, &pool, &mounts).expect("the named layout");
    let report = the_route_section(&empty);
    assert!(empty.route.clones.is_empty(), "{report}");
    assert!(report.contains("clone records: unknown:"), "{report}");
    assert!(!report.contains("no managed worktree bindings"), "{report}");
    std::fs::write(&fixture.places.mount_table, &active).expect("reveal the checkout");
    let mounted = gathered(&fixture, &pool, &mounts).expect("the visible layout");
    assert_eq!(mounted.route.clones.len(), 1);
    assert!(the_route_section(&mounted).contains(&binding_name(THE_SLOT)));
    assert_eq!(
        std::fs::read(&binding).expect("still present"),
        b"covered bytes"
    );
}

/// A removal moves the clone onto the private bind under the cache.
/// The clone's permissions and contents describe the mount covering the folder.
#[test]
fn a_staged_clone_hides_the_folders_permissions_and_entries() {
    let fixture = TheFixturesReaders::made("gather-staged-clone");
    let pool = AScriptedPool::a_healthy_machine();
    let mounts = fixture.the_table_it_wrote();
    let cache = fixture
        .places
        .the_cache_or_why()
        .expect("the fixture's cache");
    let name = format!("{STAGING_PREFIX}{THE_RECORDED_GUID}");
    let stage = cache.join(&name);
    std::fs::create_dir(&stage).expect("the visible clone root");
    let content = stage.join("file-from-the-clone");
    std::fs::write(&content, b"visible").expect("a tracked file");
    let table = &fixture.places.mount_table;
    let original = std::fs::read_to_string(table).expect("the mounts under the clone");
    let bare = gathered(&fixture, &pool, &mounts).expect("an uncovered folder");
    assert!(the_route_section(&bare).contains("staging-folder: finding:"));
    let parent = bare
        .route
        .mounts
        .rows
        .iter()
        .find(|row| return row.mount_point == cache)
        .expect("the cache has its own dataset");
    let cache_id = u32::try_from(parent.mount_id).expect("a fixture mount id");
    let bind_id = cache_id + 1;
    let clone_id = bind_id + 1;
    let point = stage.to_str().expect("a fixture path");
    let bind = mount_row(
        bind_id,
        cache_id,
        &format!("/{name}"),
        point,
        "zfs",
        &parent.source,
        "",
    );
    let clone = mount_row(clone_id, bind_id, "/", point, "zfs", CLONE_DATASET, "");
    std::fs::write(table, format!("{original}\n{bind}")).expect("the private bind alone");
    let visible = gathered(&fixture, &pool, &mounts).expect("only a self-bind");
    assert!(the_route_section(&visible).contains("staging-folder: finding:"));
    let other = mount_row(
        bind_id,
        cache_id,
        &format!("/elsewhere/{name}"),
        point,
        "zfs",
        &parent.source,
        "",
    );
    let direct = mount_row(clone_id, cache_id, "/", point, "zfs", CLONE_DATASET, "");
    for rows in [
        format!("{clone}\n{bind}"),
        format!("{bind}\n{clone}"),
        direct,
        other,
    ] {
        std::fs::write(table, format!("{original}\n{rows}")).expect("both mount rows");
        let facts = gathered(&fixture, &pool, &mounts).expect("the clone covering the bind");
        let report = the_route_section(&facts);
        let folder = report
            .lines()
            .find(|line| return line.starts_with("zfs: staging-folder:"))
            .expect("the staging folder verdict");
        assert!(
            folder.contains("unknown:") && folder.contains(point),
            "a covering mount hides the folder: {folder}"
        );
        assert!(
            report.contains("staging-bind-propagation: pass:"),
            "{report}"
        );
        assert!(!report.contains("bind their own folder"), "{report}");
    }
    assert_eq!(std::fs::read(content).expect("still mounted"), b"visible");
}

/// A damaged file has to reach the report even when no dataset can be named.
#[test]
fn the_live_report_identifies_a_damaged_binding_by_its_slot() {
    let fixture = TheFixturesReaders::made("gather-broken-binding");
    let common = common_directory_in(&fixture.checkout);
    let home = home_folder(&common);
    std::fs::create_dir_all(&home).expect("the binding folder");
    let binding = home.join(binding_name(THE_SLOT));
    let bytes = b"a partial write";
    std::fs::write(&binding, bytes).expect("the partial record");
    let pool = AScriptedPool::a_healthy_machine();
    let mounts = fixture.the_table_it_wrote();
    let facts = gathered(&fixture, &pool, &mounts).expect("the remaining checks");
    let section = the_route_section(&facts);
    // The guest read an incomplete file as an early add with no registration,
    // no origin and no removal plan. Its GUID was unavailable even for a plan lookup.
    for check in [
        Check::CloneState,
        Check::Registration,
        Check::ManagedLock,
        Check::BindingRecord,
        Check::RemovalPlan,
        Check::CloneSnapshots,
        Check::CloneOrigin,
        Check::CloneRetention,
        Check::BlockedRemoval,
        Check::Holders,
    ] {
        let prefix = format!("zfs: {}: unknown:", check.name());
        let row = section
            .lines()
            .find(|line| return line.starts_with(&prefix));
        assert!(
            row.is_some_and(|line| return line.contains(&binding_name(THE_SLOT))),
            "{prefix} must name the unreadable file in {section}"
        );
    }
    assert!(
        !section.contains("no managed worktree bindings"),
        "{section}"
    );
    assert_eq!(std::fs::read(&binding).expect("the original bytes"), bytes);
}

/// What:
///  Taking the checkout record away changes exactly the record's own line of the section `doctor` prints.
/// Why:
///  the guest run of 2026-12-04 removed that record and the section did not change by a byte,
///  so the report said nothing of the file the boot's nested-dataset unit reads,
///  the unit that refuses with `no-recorded-checkout` where no record stands,
///  which `package/git-policy/cli/doc/doctor-s-route-report-on-the-checkout-the-pages-migration-made-2026-12-04.md`,
///  section `the-record-is-taken-away`,
///  states as "did not change by a byte".
///  Every other line must stay where it is,
///  so a person reads a record's absence rather than a report that moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const present = theRouteSection(gathered(fixtureTheRecordStandsIn));
/// const away = theRouteSection(gathered(fixtureWithoutItsRecord));
/// expect(differingLines(present, away).length).toBe(1);
/// ```
#[test]
fn taking_the_checkout_record_away_changes_exactly_its_own_line() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("gather-record-taken-away");
    fixture.write_the_record();
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    let mounts: ScriptedMountTable = fixture.the_table_it_wrote();
    // What:     the section the report prints while the record stands.
    // Why:      It is the arm a machine whose recording run ran shows, and this control needs both arms of the one file.
    let present: String = the_route_section(
        &gathered(&fixture, &pool, &mounts).expect("a machine whose record stands"),
    );
    std::fs::remove_file(fixture.places.checkout_record.as_path()).expect("the record goes");
    // What:     the section the report prints once the record is gone.
    // Why:      A boot with no record mounts no nested dataset, so this is the state the line exists to name.
    let away: String = the_route_section(
        &gathered(&fixture, &pool, &mounts).expect("a machine whose record was taken away"),
    );
    // What:     the two sections' rows, which a person reads one line at a time.
    // Why:      Comparing them row by row names the one line that moved instead of the whole block.
    let present_lines: Vec<&str> = present.lines().collect();
    let away_lines: Vec<&str> = away.lines().collect();
    assert_eq!(
        present_lines.len(),
        away_lines.len(),
        "the two sections print the same number of lines:\n{present}\n---\n{away}"
    );
    // What:     the rows that differ, paired as the two sections print them.
    // Why:      The control's whole claim is that exactly one such pair stands.
    let differing: Vec<(&str, &str)> = present_lines
        .iter()
        .zip(away_lines.iter())
        .filter(|(stands, gone)| return stands != gone)
        .map(|(stands, gone)| return (*stands, *gone))
        .collect();
    assert_eq!(
        differing.len(),
        1,
        "the two sections differ in exactly the record's line:\n{present}\n---\n{away}"
    );
    let (stands, gone): (&str, &str) = differing[0];
    assert!(
        stands.starts_with("zfs: checkout-record: pass: "),
        "{stands}"
    );
    assert!(
        gone.starts_with("zfs: checkout-record: finding: "),
        "{gone}"
    );
    assert!(gone.contains("no record stands there"), "{gone}");
}

/// What:
///  A missing Sanoid file leaves its own name and the failed read in the report the caller receives.
/// Why:
///  An unconditional unknown also passes a count of unknown checks.
///  Only a reason from this fixture can prove the gather looked at its file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await doctor(withoutSanoidConf())).toContain('/etc/sanoid/sanoid.conf');
/// ```
#[test]
fn the_sanoid_report_names_the_configuration_that_could_not_be_read() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("gather-without-sanoid-conf");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    let mounts: ScriptedMountTable = fixture.the_table_it_wrote();
    let facts: MachineRouteFacts =
        gathered(&fixture, &pool, &mounts).expect("the missing Sanoid file leaves a report");
    let reports: Vec<CheckReport> = route_checks(&facts.route);
    let coverage: &CheckReport = reports
        .iter()
        .find(|report| return report.check == Check::Sanoid)
        .expect("the report includes Sanoid");
    assert!(coverage.unknown(), "{}", coverage.line());
    assert!(
        coverage.line().contains("/etc/sanoid/sanoid.conf"),
        "{}",
        coverage.line()
    );
    assert!(
        coverage.line().contains("could not be read"),
        "{}",
        coverage.line()
    );
}

/// The GUID one control's staged forms carry.
const THE_CLAIM_S_GUID: &str = "1837462836473829";

/// The intent nonce the fixture's claim and its record carry.
const THE_CLAIM_S_NONCE: &str = "9f2c41d7b0a34e6c8f5d1a2b3c4d5e6f";

/// What:
///  The repository's staging claim and the record beside its staged folder reach
///  the report's own row through the release's gather,
///  and the claim,
///  the folder and the record stand exactly as the fixture wrote them after it.
/// Why:
///  The design has `doctor` read the claims and the staged-folder records and settle none
///  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
///  "The staging claim").
///  A row that only passed would prove no claim was read,
///  and a control that read the files itself would prove nothing about the release's own reader,
///  so this one writes a claim through the claim's own text,
///  gathers,
///  and finds the row that names it.
///  Every byte is read again after the gather,
///  which is what shows the report changed nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = TheFixturesReaders.made('staging-claims-production-path');
/// writeClaim(fixture.common(), claim); writeFolderAndRecord(cache, guid);
/// const reports = routeChecks(gather(fixture).route);
/// expect(reports.find((r) => r.check === 'staging-claims').line()).toContain(`${guid}.staged`);
/// expect(readClaim(fixture.common(), guid)).toBe(claim.encode());
/// ```
#[test]
fn the_staging_claims_row_reads_the_repository_s_claim_and_changes_nothing() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("staging-claims-production-path");
    let cache: std::path::PathBuf = fixture
        .places
        .the_cache_or_why()
        .expect("a fixture names a home");
    let guid: DatasetGuid = DatasetGuid::parse(THE_CLAIM_S_GUID).expect("the fixture GUID");
    let staged_folder: std::path::PathBuf = cache.join(staging_folder_name(guid));
    std::fs::create_dir_all(staged_folder.as_path()).expect("the staged folder");
    std::fs::set_permissions(
        staged_folder.as_path(),
        std::fs::Permissions::from_mode(STAGING_FOLDER_MODE),
    )
    .expect("the staged folder's mode");
    let opened: std::fs::File =
        std::fs::File::open(staged_folder.as_path()).expect("the staged folder's descriptor");
    let identity: StagedFolderIdentity =
        StagedFolderIdentity::of(&opened).expect("the staged folder's identity");
    let claim: StagingClaim = StagingClaim {
        guid,
        nonce: String::from(THE_CLAIM_S_NONCE),
        owner: String::from("a-removal"),
        attempt: Some(String::from("00112233445566778899aabbccddeeff")),
        attempt_ended: false,
        identity,
    };
    let claim_path: std::path::PathBuf = fixture
        .common()
        .join(CLAIM_FOLDER)
        .join(staging_claim_name(guid));
    std::fs::create_dir_all(claim_path.parent().expect("the claim folder"))
        .expect("the claim folder");
    std::fs::write(claim_path.as_path(), claim.encode().as_bytes()).expect("the claim");
    let record: StagedFolderRecord = StagedFolderRecord {
        component: staging_folder_name(guid),
        dataset: String::from(CLONE_DATASET),
        guid,
        identity,
        handle_type: 1,
        handle: vec![0xab, 0xcd],
        nonce: String::from(THE_CLAIM_S_NONCE),
        namespace_device: 1,
        namespace_inode: 2,
        boot: String::from(LIVE_BOOT),
    };
    let record_path: std::path::PathBuf = cache.join(staging_record_name(guid));
    std::fs::write(record_path.as_path(), record.encode().as_bytes()).expect("the record");
    // What:     the folder's identity before the gather, which the one after must equal.
    // Why:      A report that replaced the folder would leave another inode under the same name.
    let before: std::fs::Metadata = std::fs::metadata(staged_folder.as_path()).expect("the folder");
    let pool: AScriptedPool = AScriptedPool::a_healthy_machine();
    let mounts: ScriptedMountTable = fixture.the_table_it_wrote();
    let facts: MachineRouteFacts = gathered(&fixture, &pool, &mounts)
        .expect("the claims leave the rest of the machine readable");
    let reports: Vec<CheckReport> = route_checks(&facts.route);
    let claims: &CheckReport = reports
        .iter()
        .find(|report| return report.check == Check::StagingClaims)
        .expect("the report prints the staging claims' row");
    assert!(claims.passed(), "{}", claims.line());
    assert!(
        claims.line().contains("staging-claims: pass: "),
        "{}",
        claims.line()
    );
    assert!(
        claims.line().contains(
            claim_path
                .file_name()
                .expect("the claim's name")
                .to_string_lossy()
                .as_ref()
        ),
        "{}",
        claims.line()
    );
    // The pass is the folder's own proof: a claim whose staged folder the listing
    // does not hold answers a finding, so a pass here means the folder was matched.
    assert!(
        claims.line().contains(cache.to_string_lossy().as_ref()),
        "{}",
        claims.line()
    );
    assert!(claims.line().contains(CLONE_DATASET), "{}", claims.line());
    assert!(
        claims.line().contains("nothing here settles one"),
        "{}",
        claims.line()
    );
    assert_eq!(
        std::fs::read(claim_path.as_path()).expect("the claim after the gather"),
        claim.encode().as_bytes(),
        "the gather rewrote the claim"
    );
    assert_eq!(
        std::fs::read(record_path.as_path()).expect("the record after the gather"),
        record.encode().as_bytes(),
        "the gather rewrote the record"
    );
    let after: std::fs::Metadata =
        std::fs::metadata(staged_folder.as_path()).expect("the folder after the gather");
    assert_eq!(
        (after.dev(), after.ino()),
        (before.dev(), before.ino()),
        "the gather replaced the staged folder"
    );
    assert!(
        std::fs::read_dir(staged_folder.as_path())
            .expect("the folder's entries after the gather")
            .next()
            .is_none(),
        "the gather wrote an entry into the staged folder"
    );

    // A reboot can renumber the live mount while leaving the folder and
    // both records unchanged. Simulate the old number in both saved copies.
    let mut previous = identity;
    previous.device = identity.device.wrapping_add(1);
    let previous_claim = StagingClaim {
        identity: previous,
        ..claim
    };
    let previous_record = StagedFolderRecord {
        identity: previous,
        ..record
    };
    std::fs::write(&claim_path, previous_claim.encode())
        .expect("the claim from before the device change");
    std::fs::write(&record_path, previous_record.encode())
        .expect("the corresponding handler record");
    let refreshed = gathered(&fixture, &pool, &mounts)
        .expect("the same checkout after the mount number changes");
    let answer = route_checks(&refreshed.route)
        .into_iter()
        .find(|report| return report.check == Check::StagingClaims)
        .expect("the report still names the staging claim");
    let detail = answer.line();
    assert!(answer.passed(), "{detail}");
    assert!(detail.contains("1 staging claim(s)"), "{detail}");
    assert!(detail.contains("nothing here settles one"), "{detail}");
    assert_eq!(
        std::fs::read(&record_path).expect("the record remains"),
        previous_record.encode().as_bytes()
    );
    assert_eq!(
        std::fs::read(&claim_path).expect("the claim remains"),
        previous_claim.encode().as_bytes()
    );
}

/// What:
///  One clone dataset row the pool lists and no read of which answered,
///  which is what a clone without a binding leaves.
/// Why:
///  The row is the fact a control needs,
///  and a read that found no dataset needs no object facts at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aCloneRow = (): DatasetFacts => ({ role: { kind: 'clone' }, name: CLONE_DATASET, reading: { kind: 'missing', why: 'the pool lists no such dataset' } });
/// ```
fn a_clone_row() -> DatasetFacts {
    return DatasetFacts {
        role: DatasetRole::Clone,
        name: String::from(CLONE_DATASET),
        reading: Reading::Missing {
            why: String::from("the pool lists no such dataset"),
        },
    };
}

/// What:
///  A clone listing the account read whole and found empty.
/// Why:
///  Every control below states this listing,
///  so the two that refuse it name only that change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aCompleteEmptyListing = (): WorktreesRead => ({ clones: [], notes: [], incomplete: false });
/// ```
fn a_complete_empty_listing() -> WorktreesRead {
    return WorktreesRead {
        need_nobody: Default::default(),
        records_left: Default::default(),
        clones: Vec::new(),
        notes: Vec::new(),
        incomplete: false,
    };
}

/// A route with no clone in any list proves nothing may ask for a receipt.
#[test]
fn a_route_with_no_clone_proves_nothing_may_ask() {
    assert!(empty_clone_inventory(
        &[],
        &a_complete_empty_listing(),
        &[],
        &[]
    ));
}

/// A clone dataset whose binding is missing is still a clone that may ask.
#[test]
fn a_clone_dataset_without_a_binding_is_a_clone() {
    assert!(!empty_clone_inventory(
        &[a_clone_row()],
        &a_complete_empty_listing(),
        &[],
        &[]
    ));
}

/// A managed clone is a clone that may ask later.
#[test]
fn a_managed_clone_is_a_clone() {
    let listing: WorktreesRead = WorktreesRead {
        clones: vec![healthy_clone()],
        ..a_complete_empty_listing()
    };
    assert!(!empty_clone_inventory(&[], &listing, &[], &[]));
}

/// A refused binding read leaves a listing that proves nothing,
/// so the empty clone set it left keeps the explanation out.
#[test]
fn a_refused_binding_read_keeps_the_explanation_out() {
    let listing: WorktreesRead = WorktreesRead {
        incomplete: true,
        ..a_complete_empty_listing()
    };
    assert!(!empty_clone_inventory(&[], &listing, &[], &[]));
}

/// A gathered request that asks is what the handler files a receipt for.
#[test]
fn a_request_that_asks_is_a_clone_that_may_ask() {
    let requests = healthy_route_facts().requests;
    assert!(!empty_clone_inventory(
        &[],
        &a_complete_empty_listing(),
        &requests,
        &[]
    ));
}

/// A clone or request read the machine refused proves nothing,
/// so the empty list it left keeps the explanation out.
#[test]
fn a_refused_clone_read_keeps_the_explanation_out() {
    for check in [Check::CloneProperties, Check::UnresolvedRequests] {
        let refused: CheckReport = CheckReport::new(
            check,
            CheckOutcome::Unknown {
                reason: String::from("the container's children could not be listed"),
            },
        );
        assert!(
            !empty_clone_inventory(&[], &a_complete_empty_listing(), &[], &[refused]),
            "{check:?}"
        );
    }
}
