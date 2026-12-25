//! What:
//!  Every fact plan step 18's `doctor` checks read of this machine,
//!  gathered once from the live system:
//!  the device,
//!  the layout gate,
//!  the pool and its datasets,
//!  the caller's mount table,
//!  the identity store and the identities it records,
//!  the delegation,
//!  the handler's installed paths,
//!  its readiness record,
//!  this boot,
//!  each clone's request and receipt,
//!  the staging folder,
//!  the staging binds,
//!  and the repository's staging claims with the record beside each claim's folder.
//!  Each managed slot supplies the same binding,
//!  registration and removal checks
//!  as the report's single-clone controls.
//! Why:
//!  `route_checks` takes one `RouteFacts` value and answers every check from it,
//!  so the facts are gathered once here and never re-read between two checks
//!  (`crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks`;
//!  plan step 18,
//!  "What it builds").
//!  A fact nobody could read does not stop the report:
//!  the facts that were read still answer their checks,
//!  and each check a failed read leaves unproved answers unknown in `unread` with the read's own reason,
//!  so one unreadable folder costs its own checks and no other.
//!  The route's own layout is the exception:
//!  without the checkout's path and the two datasets' names no route fact can be named at all,
//!  so the gather answers the refusal instead of a value whose names a check would print as the machine's own.
//!  Nothing here writes anything:
//!  the two staging forms a killed writer left are plan step 18's removal and a later round's call,
//!  and this report only names them.
//!  The repository's common Git directory is the caller's,
//!  which `doctor` already read from Git,
//!  so the claims beside the copy journal are read at the place the repository names and no path here is guessed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const gathered = the_machines_route_facts({ places, common, pool, mounts, store, readiness, receipts }); // { route, unread } | { why }
//! const report = routeChecks(gathered.route);
//! ```

/// The lines that need nobody,
/// by their text.
use std::collections::BTreeMap;
/// The slots whose records account for a missing folder.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::identity_checks::RecordsLeft;
/// This boot's identifier.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_boot_identity_read::the_live_boot;
/// The boot setup's facts,
/// gathered from this machine's places and pool.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_boot_setup_read::{
    TheBootSetupRead,
    the_boot_setup_read,
};
/// The checkout record the route's boot gate reads,
/// read at its own path.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_checkout_record_read::the_checkout_record;
/// Each clone's request and the receipt that answers it.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_clone_requests_read::the_request_facts;
/// The checkout's covered entry,
/// read with `statx(2)` and the account the folder above it is on.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_covered_entry_read::{
    TheCoveredEntryRead,
    the_covered_entry_read,
};
/// The checkout,
/// the container and every clone below it.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_datasets_read::{
    the_dataset_facts,
    the_pool_inventory,
};
/// The delegation over the two datasets.
use super::the_delegation_read::the_delegation_facts;
/// The device,
/// the gate and the pool.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_device_the_gate_and_the_pool::{
    the_device_facts,
    the_pool_facts,
};
/// The cancel command's own word and usage line.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_cancel_command_read::the_cancel_command;
/// Read the stored Kopia service and its mount check without asking the manager.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_saved_backup_job::the_saved_backup_job;
/// The snapshot check against the measured pool tree.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_sanoid_coverage_read::the_sanoid_coverage_read;
/// The handler's installed paths and ZED's wiring.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_handler_paths_read::{
    TheHandlerPaths,
    the_handler_paths_read,
};
/// The kernel's answers and the release's own.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_machines_pool_answers::{
    TheLivePool,
    TheMachinesPool,
};
/// The caller's mount table.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_mount_table_read::the_mount_facts;
/// The latest readiness record.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_readiness_record_read::the_readiness_facts;
/// This build's allowance and the evidence gathered from the handler's own records.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::{
    pass_budget::ACTIVE_LIMIT,
    sweeps_folder::SweepsFolder,
    sweep_progress_report::sweep_progress,
};
/// The three names the route's layout holds,
/// read from the handler's configuration.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_route_layout::the_routes_layout;
/// The places every path of this gather is named by.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_route_places::TheRoutePlaces;
/// The staging folders under the account's cache.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_staging_folders_read::the_staging_facts;
/// The repository's staging claims and the record beside each claim's folder.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_staging_claims_read::the_staging_claims;
/// The store,
/// the parent identity and each slot's identity.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_store_and_the_identities::{
    TheStoreAndTheIdentities,
    TheStoreReadInput,
    the_store_and_the_identities,
};
/// The unknown a failed read answers.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_unknown_a_failed_read_answers::the_unknown_of;
/// What the covered entry answered,
/// and the account it must belong to.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::boot_protection_checks::BootProtectionFacts;
/// One check's stable name,
/// and the report line a check answers.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckReport,
};
/// One clone's request and the receipt that answers it.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_unresolved_requests::RequestFacts;
/// One dataset's role and what its read answered.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::DatasetFacts;
/// The checkout record the route's boot gate reads,
/// as one read of its own path answered it.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::checkout_record_checks::CheckoutRecordFacts;
/// The per-slot observations the account can read,
/// and what the listing they came from answered.
/// The settling clones and the pool reads their room is asked through.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::settling_clone_gathering::gather_settling_clones;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_live_reads::LiveCloneFactsReads;
use super::the_managed_worktrees_read::{
    WorktreesRead,
    the_worktrees_read,
};
/// The inputs of the report's route checks.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks::RouteFacts;
/// One live staging bind.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_folder_checks::StagingBind;
/// The staging binds the caller's rows hold,
/// read from the cache's own name.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_folder_checks::staging_binds;
/// The repository's staging claims,
/// which the report's claim check answers from.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_claim_checks::StagingClaimFacts;
/// The store folder the route reads under root control,
/// and the refusal of one that could not be opened.
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    SlotIdentityStore,
    StoreRefusal,
};
/// The handler's own reader of the readiness record.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::ReadinessFile;
/// The folder the handler files its receipts in.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::ReceiptsFolder;
/// The kernel's read of the checkout's covered entry and of its parent,
/// which the release makes and a control states.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_read::{
    EntryReader,
    LiveEntryReader,
};
/// The account this report is about,
/// which is the one the kernel judges a delegation against.
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_grants::this_account;
/// The account the folder above the checkout is on,
/// which the covered entry must belong to.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_covered_entry::the_required_owner;
/// Why the account the folder above the checkout is on could not be read.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_probe_refusals::ProbeRefusal;
/// Where the rows of the mount table come from,
/// which this machine answers with its own table,
/// and the reader this machine's own table is.
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::{
    LiveMountedDatasets,
    MountedDatasets,
};
/// The checkout's path,
/// which the entry is read at.
use std::path::Path;

/// What:
///  Distinguish a complete empty inventory from lists that stayed empty after a failed read.
/// Why:
///  A clone can lack a binding and an unfinished add can lack a readable request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return complete && !bindings.length && !requests.length && !datasets.some(isClone);
/// ```
fn empty_clone_inventory(
    datasets: &[DatasetFacts],
    worktrees: &WorktreesRead,
    requests: &[RequestFacts],
    unread: &[CheckReport],
) -> bool {
    // Stop on the first reason a receipt could be needed.
    if worktrees.incomplete || !worktrees.clones.is_empty() || !requests.is_empty() {
        return false;
    }
    for dataset in datasets.iter() {
        if dataset.check() == Check::CloneProperties {
            return false;
        }
    }
    for report in unread.iter() {
        if matches!(
            report.check,
            Check::CloneProperties | Check::UnresolvedRequests
        ) {
            return false;
        }
    }
    return true;
}

/// What:
///  This machine's route facts,
///  including one group per binding,
///  and one unknown per check a failed read left unproved.
/// Why:
///  The checks read the facts,
///  and a read the machine refused has no fact to read,
///  so the unknowns travel beside the facts rather than as a value a check would print as a pass.
///  A report prints each of these lines in place of the line `route_checks` answers for the same check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MachineRouteFacts = { route: RouteFacts; unread: CheckReport[]; sweepProgress: string[]; cloneListing: string[] };
/// ```
pub struct MachineRouteFacts {
    /// The machine's facts,
    /// with the managed clones the account could name.
    pub route: RouteFacts,
    /// One unknown per check whose read this machine refused,
    /// in report order.
    pub unread: Vec<CheckReport>,
    /// Whether every read that could find a clone that asks answered,
    /// and none found one,
    /// which is the state an absent results folder is explained in.
    pub(crate) empty_inventory: bool,
    /// Sweep observations never change a check's verdict.
    pub(crate) sweep_progress: Vec<String>,
    /// Observations about the listing,
    /// including registrations without bindings.
    pub(crate) clone_listing: Vec<String>,
    /// The lines of `clone_listing` that need nobody,
    /// each with the words a short report counts it under.
    pub(crate) listing_that_needs_nobody: BTreeMap<String, &'static str>,
    /// The slots whose records account for a folder that is missing.
    pub(crate) records_left: RecordsLeft,
}

/// What:
///  Why the machine's route facts could not be gathered at all.
/// Why:
///  Without the route's own layout no dataset,
///  pool,
///  mount or delegation fact can be named,
///  so the report says which file it could not read and what settles that
///  rather than checking the route against names it invented.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MachineFactsRefusal extends Error { message: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MachineFactsRefusal {
    /// The sentence the report prints.
    pub why: String,
}

/// What:
///  Everything one gather reads through:
///  where the paths are,
///  the repository's common Git directory,
///  the kernel's answers,
///  the table the layout's datasets are found in,
///  the kernel's read of the checkout's covered entry,
///  the store the route opened,
///  the readiness record's own reader and the receipts' folder.
/// Why:
///  A store,
///  a readiness record and a receipt each carry the owner term their folder must answer,
///  so the caller opens them and this bundle keeps one place for the parts a control replaces:
///  a fixture's folder,
///  a scripted pool and a table a control wrote in place of this machine's.
///  The common directory is the caller's because `doctor` reads it from Git once,
///  and the claims are the one staged form that hangs under the repository rather than under the account's cache.
///  The layout's reader is one of those parts:
///  a file that names no dataset is read against it,
///  and a control that removes the file must not read this machine's mounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheMachinesReads = { places, pool, mounts, entry, store, readiness, receipts };
/// ```
pub(crate) struct TheMachinesReads<'a> {
    /// The places every path of this gather is named by.
    pub places: &'a TheRoutePlaces,
    /// The repository's common Git directory,
    /// where the staging claims beside the copy journal live.
    pub common: &'a Path,
    /// The kernel's answers,
    /// which a control scripts.
    pub pool: &'a dyn TheMachinesPool,
    /// The datasets a mount table holds,
    /// which the layout's reader takes and a control writes.
    pub mounts: &'a dyn MountedDatasets,
    /// The kernel's answers about the checkout path and its parent,
    /// which a control states and the release reads.
    pub entry: &'a dyn EntryReader,
    /// The identity store folder,
    /// or the refusal of one that could not be opened.
    pub store: Result<&'a SlotIdentityStore, &'a StoreRefusal>,
    /// The handler's reader of the latest readiness record.
    pub readiness: &'a ReadinessFile,
    /// The folder the handler files its receipts in.
    pub receipts: &'a ReceiptsFolder,
}

/// What:
///  This machine's route facts,
///  gathered once from the places and readers a caller hands in.
/// Why:
///  One body reads every fact in the design's order,
///  so a control drives the same code with a fixture's places and a scripted pool,
///  and a check that reads one fact cannot see a second version of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gathered = the_machines_route_facts({ places, pool, mounts, entry, store, readiness, receipts });
/// ```
pub(crate) fn the_machines_route_facts(
    reads: TheMachinesReads<'_>
) -> Result<MachineRouteFacts, MachineFactsRefusal> {
    let layout = match the_routes_layout(reads.places, reads.mounts) {
        Ok(layout) => layout,
        Err(why) => {
            return Err(MachineFactsRefusal {
                why,
            });
        }
    };
    let places: &TheRoutePlaces = reads.places;
    let pool: &dyn TheMachinesPool = reads.pool;
    let mut unread: Vec<CheckReport> = Vec::new();
    let device = the_device_facts(places, pool);
    let abi: crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_machine_prerequisites::AbiFacts =
        pool.the_layouts_verdict();
    let pool_facts = the_pool_facts(&layout, pool);
    let datasets = the_dataset_facts(&layout, pool, &mut unread);
    let mounts = the_mount_facts(places, &layout, &mut unread);
    let staging_binds: Vec<StagingBind> = the_binds(places, &mounts.rows, &mut unread);
    let store: TheStoreAndTheIdentities = the_store_and_the_identities(TheStoreReadInput {
        places,
        layout: &layout,
        store: reads.store,
        unread: &mut unread,
    });
    let handler: TheHandlerPaths = the_handler_paths_read(places, &mut unread);
    let readiness: crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_readiness::ReadinessFacts =
        the_readiness_facts(reads.readiness);
    let live_boot: String = the_live_boot(places, &mut unread);
    let requests = the_request_facts(datasets.as_slice(), reads.receipts, &mut unread);
    let account: u32 = this_account();
    let staging: crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_folder_checks::StagingFolderFacts =
        the_staging_facts(places, account, &mounts.rows);
    // What:     the repository's staging claims, read from the common directory the caller holds, and the record
    //           beside each claim's folder under the account's cache.
    // Why:      A claim is what proves a removal made a staged folder, and the report prints what it finds without
    //           settling or removing one.
    let staging_claims: StagingClaimFacts = the_staging_claims(reads.common, places);
    let delegation = the_delegation_facts(&layout, pool, &mut unread);
    // What:     the pool walk shared by the boot plan and Sanoid.
    // Why:      Both checks need the same dataset list, and a truncated walk proves neither.
    let (settings, tree) = match the_pool_inventory(
        pool,
        layout.checkout.as_path(),
        layout.checkout_dataset.as_str(),
    ) {
        Ok(inventory) => (Ok(inventory.nested), inventory.tree),
        Err(why) => (Err(why.clone()), Err(why)),
    };
    let boot_setup = the_boot_setup_read(TheBootSetupRead {
        places,
        settings,
        checkout: layout.checkout.as_path(),
        datasets: datasets.as_slice(),
        unread: &mut unread,
    });
    let boot_protection =
        the_protection_of_the_covered_entry(layout.checkout.as_path(), reads.entry, &mut unread);
    let cancel_command = the_cancel_command();
    let backup = the_saved_backup_job(places, &mounts.rows);
    let worktrees = the_worktrees_read(&mounts, places.the_cache_or_why());
    let sanoid = the_sanoid_coverage_read(places, &mounts.rows, tree);
    // What:     the one record the route's boot gate reads, read at the path the places name.
    // Why:      A boot with no such record mounts no nested dataset, and the report answers that state from the gate's own reader.
    let checkout_record: CheckoutRecordFacts =
        the_checkout_record(places, layout.checkout.as_path());
    // Take this decision while the individual read errors are still available.
    let empty_inventory = empty_clone_inventory(
        datasets.as_slice(),
        &worktrees,
        requests.as_slice(),
        unread.as_slice(),
    );
    unread.sort_by_key(check_of_report);
    unread.dedup_by_key(check_of_report_mut);
    let sweeps = SweepsFolder::at(places.sweeps.clone(), places.route_file_owner);
    return Ok(MachineRouteFacts {
        empty_inventory,
        sweep_progress: sweep_progress(&sweeps, ACTIVE_LIMIT),
        clone_listing: worktrees.notes,
        listing_that_needs_nobody: worktrees.need_nobody,
        records_left: worktrees.records_left,
        route: RouteFacts {
            device,
            abi,
            pool: pool_facts,
            datasets,
            mounts,
            parent_identity: store.parent_identity,
            slots: store.slots,
            store: store.store,
            delegation,
            installation: handler.installation,
            configuration: handler.configuration,
            folders: handler.folders,
            wiring: handler.wiring,
            readiness,
            live_boot,
            requests,
            staging,
            staging_claims,
            staging_binds,
            clones: worktrees.clones,
            boot_protection,
            boot_setup,
            checkout_record,
            cancel_command,
            backup,
            sanoid,
            // The records are read at the repository's own place, and the pool only when one of them is settling.
            settling: gather_settling_clones(
                reads.common,
                std::time::SystemTime::now(),
                LiveCloneFactsReads::open,
            ),
        },
        unread,
    });
}

/// What:
///  The checkout's covered entry as the boot's own check judges it,
///  read at the checkout path the layout named,
///  and compared with the account the folder above it is on.
/// Why:
///  The line promised to a person is the underlay entry's own verdict
///  (`package/git-policy/cli/SPEC.md`,
///  "The ZFS route's checks"),
///  and the account is the folder above the checkout's rather than this process's:
///  `the_required_owner` is the boot's own answer to that question,
///  and a run as root would otherwise report a correctly owned entry as another account's.
///  A folder nobody could read answers the check's unknown from inside the read,
///  so no account is guessed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const protection = theProtectionOfTheCoveredEntry(checkout, entry, unread);
/// ```
fn the_protection_of_the_covered_entry(
    checkout: &Path,
    entry: &dyn EntryReader,
    unread: &mut Vec<CheckReport>,
) -> BootProtectionFacts {
    // What:     the account the folder holding the checkout is on, or that read's refusal.
    // Why:      It is the one account the verdict may compare the entry against, and the read names the folder and the
    //           kernel's reason when it refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const account = theRequiredOwner(checkout);
    // ```
    let account: Result<u32, ProbeRefusal> = the_required_owner(checkout);
    // What:     the two halves as the facts the boot protection's check takes.
    // Why:      One call reads the entry and the account, and a refusal of the account leaves its unknown in `unread`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theCoveredEntryRead({ checkout, entry, account, unread });
    // ```
    return the_covered_entry_read(TheCoveredEntryRead {
        checkout,
        entry,
        account,
        unread,
    });
}

/// What:
///  Every live staging bind the caller's rows hold,
///  or the unknown the staging bind's check answers when the account's cache cannot be named.
/// Why:
///  A bind is found by the name of the folder it stands on,
///  and a machine whose cache has no name has no folder to look under,
///  so the check answers unknown rather than the pass an empty list gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const binds = theBinds(places, rows, unread); // [{ mountPoint, source, sharing }]
/// ```
fn the_binds(
    places: &TheRoutePlaces,
    rows: &[crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts],
    unread: &mut Vec<CheckReport>,
) -> Vec<StagingBind> {
    let cache: std::path::PathBuf = match places.the_cache_or_why() {
        Ok(held) => held,
        Err(why) => {
            unread.push(the_unknown_of(Check::StagingBindPropagation, why.as_str()));
            return Vec::new();
        }
    };
    return staging_binds(rows, cache.as_path());
}

/// What:
///  This machine's route facts,
///  gathered from the paths the release installs at and the pool this machine answers with.
/// Why:
///  This is the one entry a report calls:
///  it names the live places,
///  opens the store folder the route reads under root control,
///  and hands the live pool to the gather,
///  beside this process's own mount table and the readers.
///  `doctor` calls this through `the_route_section`,
///  once per run,
///  and prints one line per check from what it answers.
///
/// # Errors
/// The route's own layout could not be named,
/// so no dataset,
/// pool,
/// mount or delegation fact could be read,
/// and the sentence names the configuration file and the cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gathered = gatherTheMachineRouteFacts(common);
/// ```
pub fn gather_the_machine_route_facts(
    common: &Path
) -> Result<MachineRouteFacts, MachineFactsRefusal> {
    let places: TheRoutePlaces = TheRoutePlaces::live();
    let pool: TheLivePool = TheLivePool::at(&places);
    // What:     `mounts` is the release's reader of this process's own mount table, `LiveMountedDatasets`, a unit
    //           value that holds nothing and reads `/proc/self/mountinfo` when it is asked.
    // Why:      The layout's reader is a seam a control replaces; the release answers with the table its process is in,
    //           so a machine set up by the design's own dataset names still needs no configuration file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounts = new LiveMountedDatasets();
    // ```
    let mounts: LiveMountedDatasets = LiveMountedDatasets;
    // What:     `entry` is the release's own read of the checkout path and of its parent, a unit value that holds
    //           nothing and calls `statx(2)` twice when it is asked.
    // Why:      The read needs no root and opens no file, so the report answers from the kernel rather than from a
    //           stand-in, and a control hands its own answer in the same place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = new LiveEntryReader();
    // ```
    let entry: LiveEntryReader = LiveEntryReader;
    let store: Result<SlotIdentityStore, StoreRefusal> =
        SlotIdentityStore::open_under_root_control(places.store.as_path());
    let readiness: ReadinessFile = ReadinessFile::live();
    let receipts: ReceiptsFolder = ReceiptsFolder::live();
    // What:     `as_ref` makes one `Result` of two borrows, so the opened store and its refusal are lent to the
    //           gather while both values stay here.
    // Why:      The store is opened once and read many times, so the gather never opens a second descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = store; // the same value, borrowed
    // ```
    let held: Result<&SlotIdentityStore, &StoreRefusal> = store.as_ref();
    return the_machines_route_facts(TheMachinesReads {
        places: &places,
        common,
        pool: &pool,
        mounts: &mounts,
        entry: &entry,
        store: held,
        readiness: &readiness,
        receipts: &receipts,
    });
}

/// What:
///  The check one report belongs to.
/// Why:
///  `sort_by_key` and `dedup_by_key` ask a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkOfReport(report: CheckReport): Check { return report.check; }
/// ```
fn check_of_report(report: &CheckReport) -> Check {
    return report.check;
}

/// What:
///  The check one report belongs to,
///  read through a mutable borrow.
/// Why:
///  `dedup_by_key` hands its key function a mutable report and the sort hand function takes a shared one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkOfReportMut(report: CheckReport): Check { return report.check; }
/// ```
fn check_of_report_mut(report: &mut CheckReport) -> Check {
    return report.check;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_machines_route_facts_tests.rs"]
mod tests;
