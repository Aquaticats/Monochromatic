//! What:
//!  One control's fixture:
//!  a folder of its own that holds every place this machine's route facts are
//!  read from,
//!  the layout's configuration,
//!  the caller's mount table,
//!  this boot's identifier,
//!  the identity store with the parent's and one slot's record,
//!  the readiness and results folders,
//!  and the account's cache.
//!  It also answers the text of the mount table it wrote,
//!  as the reader a control hands the gather.
//!  The layout's reader therefore takes a table a control wrote,
//!  rather than this machine's.
//! Why:
//!  Every read of a machine fact is a read of a place,
//!  so one fixture that writes each place at the design's own state lets a
//!  control gather the whole route and read what each check answered
//!  without this machine's `/proc`,
//!  store,
//!  cache or `/dev/zfs`
//!  (`the_route_places::TheRoutePlaces::under`).
//!  The store's and the receipts' readers carry the owner term their folder
//!  must answer,
//!  and a fixture's folder belongs to the account running the control,
//!  so the readers are made at that account rather than at root.
//!  The two records are published through the release's own writer,
//!  so a record a check reads is the record a writer makes.
//!  Never part of the release executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = TheFixturesReaders.made('the-gather');
//! const gathered = the_machines_route_facts({ places: fixture.places, pool: AScriptedPool.a_healthy_machine(), store: fixture.store(), readiness: fixture.readiness, receipts: fixture.receipts });
//! ```

/// What:
///  The four places and the two readers a control gathers over.
use super::the_route_places::TheRoutePlaces;
/// The facts every unit text of the plan is built from,
/// which this fixture's checkout and a control's key unit fill.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_facts::CheckoutBootFacts;
/// One file of the plan,
/// which this fixture writes at its install path.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_facts::InstalledUnitFile;
/// The plan a setup run writes,
/// which this fixture writes under its own unit folder.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_install_plan::install_plan;
/// The folder systemd reads a unit from,
/// which the plan's paths hang under.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_names::SYSTEM_UNIT_DIRECTORY;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_boot_and_sanoid::THE_RECORDED_GUID;
/// One mount row in the kernel's grammar,
/// which the route's own test facts already build.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_mounts_and_staging_folder::mount_row;
/// The names the design's layout fixes.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::{
    CHECKOUT_DATASET,
    CONTAINER_DATASET,
    LIVE_BOOT,
    POOL,
};
/// A mount table whose text a control writes,
/// which is the reader a control hands a gather.
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_table::ScriptedMountTable;
/// One fixture folder of the run's own,
/// removed when the test thread ends.
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_with_prefix;
/// The facts of a checkout's covered entry,
/// and the reading of one.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_read::{
    CoveredEntryFacts,
    EntryReadRefusal,
    EntryReader,
};
/// The account this process runs as,
/// which is the one the store's and the receipts' owners are compared with.
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_grants::this_account;
/// The release's own writers of the parent's and one slot's record.
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_identity_store_publication::{
    publish_parent_identity,
    publish_slot_identity,
};
/// The store folder a control reads through the grammar's own open,
/// and the refusal of one that could not be opened.
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    CloneFolderIdentity,
    SlotIdentityStore,
    StoreRefusal,
};
/// The root-owned program every unit line starts.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::ROOT_MODE_INSTALL_PATH;
/// The version of the record's own format,
/// which the document a control writes carries.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::record_checkout_mode_record::RECORD_VERSION;
/// The handler's reader of the readiness record.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::ReadinessFile;
/// The folder the handler files its receipts in.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::ReceiptsFolder;
/// The owner and mode bits a fixture's own files carry.
use std::os::unix::fs::PermissionsExt;
/// A borrowed path,
/// and the owned ones this fixture keeps.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One file of the boot setup's plan as a control knows it:
///  the path systemd reads it at,
///  which the report prints,
///  and the path this fixture wrote,
///  which a control changes.
/// Why:
///  A finding names the install path a person edits,
///  while the bytes a control writes stand under the fixture's own root,
///  and one value keeps the two from being mistaken for each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheInstalledFile = { installedAt: string; writtenAt: string };
/// ```
pub(crate) struct TheInstalledFile {
    /// The path under the unit folder the plan names,
    /// which is what the report prints and a person edits.
    pub installed_at: PathBuf,
    /// The path this fixture wrote,
    /// which a control removes or rewrites.
    pub written_at: PathBuf,
}

/// The slot this fixture records,
/// which is the one managed clone below the container.
pub(crate) const THE_SLOT: &str = "one";

/// The mode a fixture's file is written with,
/// which is a file this account alone writes and every reader may read.
const FILE_MODE: u32 = 0o644;

/// The mode a fixture's folder is made with.
const FOLDER_MODE: u32 = 0o755;

/// What:
///  One control's fixture:
///  its root,
///  the places under it,
///  the account's cache,
///  the checkout whose `.claude/worktrees` the walks reach,
///  and the two readers whose owner terms are the account's.
/// Why:
///  A control gathers with the places and the readers together,
///  so one value hands all of them over and no control writes a place of its
///  own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFixturesReaders = { places; checkout; readiness; receipts };
/// ```
pub(crate) struct TheFixturesReaders {
    /// Every place under the fixture's root.
    pub places: TheRoutePlaces,
    /// The checkout the layout names,
    /// whose `.claude/worktrees` folder the walks reach.
    pub checkout: PathBuf,
    /// The handler's reader of the readiness record.
    pub readiness: ReadinessFile,
    /// The folder the handler files its receipts in.
    pub receipts: ReceiptsFolder,
}

/// What:
///  The text of the caller's mount table a fixture writes:
///  the root on a dataset,
///  the checkout on the design's checkout dataset at the fixture's path,
///  a tmpfs on `/run`,
///  and the account's cache on a dataset of its own.
/// Why:
///  The writer and the reader a control hands the gather must be one text,
///  or a control would prove rows its own file does not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theMountTableText = (checkout: string, cache: string): string => [row(1, 0, '/', '/', 'zfs', 'zpcachyos/ROOT/cos/root'), row(40, 1, '/', checkout, 'zfs', CHECKOUT_DATASET), row(41, 1, '/', '/run', 'tmpfs', 'tmpfs'), row(42, 1, '/', cache, 'zfs', 'zpcachyos/nosnap/user-cache')].join('\n');
/// ```
fn the_mount_table_text(
    checkout: &Path,
    cache: &Path,
) -> String {
    return [
        mount_row(1, 0, "/", "/", "zfs", "zpcachyos/ROOT/cos/root", ""),
        mount_row(
            40,
            1,
            "/",
            checkout.display().to_string().as_str(),
            "zfs",
            CHECKOUT_DATASET,
            "",
        ),
        mount_row(41, 1, "/", "/run", "tmpfs", "tmpfs", ""),
        mount_row(
            42,
            1,
            "/",
            cache.display().to_string().as_str(),
            "zfs",
            "zpcachyos/nosnap/user-cache",
            "",
        ),
    ]
    .join("\n");
}

impl TheFixturesReaders {
    /// What:
    ///  One fixture at the design's own state,
    ///  written into a folder of this call's own.
    /// Why:
    ///  Every place is a file or a folder a control may then change,
    ///  and the two records are published through the release's writer,
    ///  so the gathering code reads what a writer of this crate makes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fixture = TheFixturesReaders.made('the-gather');
    /// ```
    pub(crate) fn made(name: &str) -> Self {
        // systemd spells each dash as `\x2d` in the mount unit derived from the whole checkout path.
        // The encrypted and unencrypted controls both reached 258 bytes for one drop-in directory here.
        // Keep each case recognizable while leaving the shared helper in charge of process and call isolation.
        let label: String = name.replace('-', "_");
        let root: PathBuf = fixture_with_prefix("doctor", label.as_str());
        let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
        let checkout: PathBuf = root.join("checkout");
        let cache: PathBuf = places.the_cache_or_why().expect("a fixture names a home");
        for folder in [
            checkout.as_path(),
            checkout.join(".claude/worktrees").as_path(),
            checkout.join(".claude/worktrees").join(THE_SLOT).as_path(),
            places.readiness.as_path(),
            places.results.as_path(),
            cache.as_path(),
            places.store.as_path(),
            places
                .zedlet
                .parent()
                .expect("the zedlet's folder")
                .to_path_buf()
                .as_path(),
        ] {
            make_folder(folder);
        }
        let account: u32 = this_account();
        let readiness: ReadinessFile = ReadinessFile::at(places.readiness.clone(), account);
        let receipts: ReceiptsFolder = ReceiptsFolder::at(places.results.clone(), account);
        let fixture: TheFixturesReaders = TheFixturesReaders {
            places,
            checkout,
            readiness,
            receipts,
        };
        fixture.write_the_layout();
        fixture.write_the_mount_table();
        fixture.write_the_boot_identity();
        fixture.record_the_identities();
        return fixture;
    }

    /// What:
    ///  Every file of the boot setup's plan written at its install path,
    ///  under this fixture's own unit folder,
    ///  so a control reads a machine whose setup run wrote the plan.
    /// Why:
    ///  The boot setup's check judges the bytes at each install path.
    ///  It compares them with the text this build's plan writes there,
    ///  so a control that judges a file standing as planned must write it.
    ///  A control's own text would prove nothing about that comparison.
    ///  The unit folder is the fixture's,
    ///  so no control writes under `/etc/systemd/system`.
    ///  Each answer names both paths:
    ///  the path systemd reads,
    ///  which the report prints,
    ///  and the path this fixture wrote,
    ///  which a control changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.installThePlan(null); // [{ installedAt: '/etc/systemd/system/…', writtenAt: '<fixture>/etc/systemd/system/…' }, …]
    /// ```
    pub(crate) fn install_the_plan(
        &self,
        key_unit: Option<&str>,
    ) -> Vec<TheInstalledFile> {
        // What:     the facts every text of the plan is built from, which are this fixture's checkout and the key unit the caller states.
        // Why:      A control that judges a machine with a key-loading unit must install the plan a machine with one gets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const facts = { checkout: fixture.checkout, rootFile: '/usr/libexec/…', keyUnit: keyUnit };
        // ```
        let facts: CheckoutBootFacts = CheckoutBootFacts {
            checkout: self.checkout.clone(),
            root_file: PathBuf::from(ROOT_MODE_INSTALL_PATH),
            key_unit: key_unit.map(|name| return String::from(name)),
        };
        // What:     the plan's files, each with the path systemd reads it at and the whole text written there.
        // Why:      One plan value is what a setup run writes, so a control installs exactly what that run installs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const plan = installPlan(facts, []);
        // ```
        let plan: Vec<InstalledUnitFile> =
            install_plan(&facts, &[]).expect("the fixture's checkout builds the plan");
        // What:     the files this call wrote, in the plan's own order.
        // Why:      A control names the file it changes on the fixture's side and reads the path the report names on the other.
        let mut written: Vec<TheInstalledFile> = Vec::with_capacity(plan.len());
        for file in plan {
            // What:         the file's path under this fixture's unit folder, keeping the plan's own components after `/etc/systemd/system`.
            // Why:          The check reads the place, and the plan names the path systemd reads; the only difference must be the fixture's root.
            let relative: &Path = file
                .path
                .strip_prefix(SYSTEM_UNIT_DIRECTORY)
                .expect("the plan writes under the unit folder");
            let target: PathBuf = self.places.system_unit_directory.join(relative);
            write_file(target.as_path(), file.text.as_str());
            written.push(TheInstalledFile {
                installed_at: file.path,
                written_at: target,
            });
        }
        return written;
    }

    /// What:
    ///  The record a recording run writes,
    ///  at the path the route's boot gate reads it from.
    /// Why:
    ///  the gather reads that file through the release's own reader,
    ///  and the reader refuses a file whose shape it does not know,
    ///  so a control writes the document the record's own writer builds and
    ///  the control beside it proves the reader accepts it.
    ///  The document stands in for that writer's output:
    ///  the writer is private to the handler's folder,
    ///  and its text is `record_checkout_mode_record_file.rs`'s `write_record`,
    ///  the `serde_json::json!` object of the six fields below.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.writeTheRecord(); // { checkout: fixture.checkout, container: CONTAINER_DATASET, dataset: CHECKOUT_DATASET, guid: THE_RECORDED_GUID, pool: 'zpcachyos', version: 1 }
    /// ```
    pub(crate) fn write_the_record(&self) -> PathBuf {
        // What:     the record's own document, written by hand in the shape its writer builds.
        // Why:      The reader parses this text, so a control that changes one field judges one field.
        let document: String = format!(
            "{{\n  \"checkout\": \"{}\",\n  \"container\": \"{CONTAINER_DATASET}\",\n  \"dataset\": \"{CHECKOUT_DATASET}\",\n  \"guid\": \"{THE_RECORDED_GUID}\",\n  \"pool\": \"{POOL}\",\n  \"version\": {RECORD_VERSION}\n}}\n",
            self.checkout.display()
        );
        write_file(self.places.checkout_record.as_path(), document.as_str());
        return self.places.checkout_record.clone();
    }

    /// What:
    ///  The store folder,
    ///  opened the way the grammar opens one a control reads,
    ///  and the refusal of a folder that could not be opened.
    /// Why:
    ///  The route opens the store under root control and a fixture's folder is
    ///  the account's,
    ///  so a control opens it through the open that checks no control term,
    ///  and the same reading code then answers a record's facts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const store = fixture.store(); // SlotIdentityStore | StoreRefusal
    /// ```
    pub(crate) fn store(&self) -> Result<SlotIdentityStore, StoreRefusal> {
        return SlotIdentityStore::open(self.places.store.as_path());
    }

    /// What:
    ///  The configuration that names this fixture's three layout facts.
    /// Why:
    ///  The layout is read from the file the handler installs,
    ///  so a control's names must arrive through that file rather than through
    ///  a constant of the gather.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.writeTheLayout(); // { cloneMounts: { checkout, parent, checkoutDataset } }
    /// ```
    pub(crate) fn write_the_layout(&self) -> PathBuf {
        let document: String = format!(
            "{{\n  \"cloneMounts\": {{\n    \"checkout\": \"{}\",\n    \"parent\": \"{CONTAINER_DATASET}\",\n    \"checkoutDataset\": \"{CHECKOUT_DATASET}\"\n  }}\n}}\n",
            self.checkout.display()
        );
        write_file(self.places.configuration.as_path(), document.as_str());
        return self.places.configuration.clone();
    }

    /// What:
    ///  The mount table this fixture wrote,
    ///  as the reader a control hands the gather.
    /// Why:
    ///  The layout's reader is a seam,
    ///  and the rows the checks read are the ones the writer named,
    ///  so the reader holds the text the fixture's own file holds,
    ///  rather than reading this machine's table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const mounts = fixture.theTableItWrote(); // ScriptedMountTable over the text the file holds
    /// ```
    pub(crate) fn the_table_it_wrote(&self) -> ScriptedMountTable {
        let cache: PathBuf = self
            .places
            .the_cache_or_why()
            .expect("a fixture names a home");
        return ScriptedMountTable::text(
            the_mount_table_text(self.checkout.as_path(), cache.as_path()).as_str(),
        );
    }

    /// What:
    ///  The caller's mount table with the checkout mounted at the fixture's
    ///  path and the cache under it.
    /// Why:
    ///  The mount checks compare the table's rows with the layout's path and
    ///  dataset,
    ///  so a fixture's table must name the same two and one private row for
    ///  each.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.writeTheMountTable(); // rows for /, checkout, /run, cache
    /// ```
    pub(crate) fn write_the_mount_table(&self) -> PathBuf {
        let cache: PathBuf = self
            .places
            .the_cache_or_why()
            .expect("a fixture names a home");
        write_file(
            self.places.mount_table.as_path(),
            the_mount_table_text(self.checkout.as_path(), cache.as_path()).as_str(),
        );
        return self.places.mount_table.clone();
    }

    /// What:
    ///  This boot's identifier,
    ///  as the kernel would write it.
    /// Why:
    ///  The readiness record and every receipt are judged against the boot the
    ///  kernel names,
    ///  so a fixture must write the file the gather reads rather than state a
    ///  string the gather never sees.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.writeTheBootIdentity(); // '4c4c…\n'
    /// ```
    pub(crate) fn write_the_boot_identity(&self) -> PathBuf {
        write_file(
            self.places.boot_identity.as_path(),
            format!("{LIVE_BOOT}\n").as_str(),
        );
        return self.places.boot_identity.clone();
    }

    /// What:
    ///  The checkout's `.claude/worktrees` folder,
    ///  which the parent's walk and every slot's walk start at.
    /// Why:
    ///  A control that adds a slot folder or changes one writes it here,
    ///  so the walk reaches the folder the control made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const worktrees = fixture.worktrees(); // `${root}/checkout/.claude/worktrees`
    /// ```
    pub(crate) fn worktrees(&self) -> PathBuf {
        return self.checkout.join(".claude").join("worktrees");
    }

    /// What:
    ///  The repository's common Git directory,
    ///  which is the checkout's own `.git`.
    /// Why:
    ///  The route's staging claims hang under the common directory beside the
    ///  copy journal,
    ///  so a control that states a claim writes it here and the gather reads
    ///  the repository the fixture's checkout is.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const common = fixture.common(); // `${root}/checkout/.git`
    /// ```
    pub(crate) fn common(&self) -> PathBuf {
        return self.checkout.join(".git");
    }

    /// What:
    ///  The parent's record and one slot's record,
    ///  captured from the fixture's own folders.
    /// Why:
    ///  The identity checks compare records with live folders,
    ///  and a record a control wrote by hand would prove only that the reader
    ///  parses it,
    ///  so the records are the ones the release's writer publishes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.recordTheIdentities(); // .parent and one, each captured from its folder
    /// ```
    pub(crate) fn record_the_identities(&self) {
        let parent: PathBuf = self.worktrees();
        let slot: PathBuf = parent.join(THE_SLOT);
        let parent_identity: CloneFolderIdentity =
            capture(parent.as_path()).expect("the parent folder's identity");
        publish_parent_identity(
            self.places.store.as_path(),
            &parent_identity,
            &parent_identity,
        )
        .expect("the parent's record");
        let slot_identity: CloneFolderIdentity =
            capture(slot.as_path()).expect("the slot folder's identity");
        publish_slot_identity(
            self.places.store.as_path(),
            THE_SLOT,
            &slot_identity,
            &parent_identity,
        )
        .expect("the slot's record");
    }
}

/// What:
///  A mount table of a machine with no checkout dataset:
///  the root on a dataset and a tmpfs on `/run`,
///  and no row that names one.
/// Why:
///  A control states a machine that hangs together:
///  an entry that is the underlay's own sits on its parent's device,
///  which no row of a table mounts over,
///  so a control that states such an entry hands this table rather than the fixture's own.
///  A control that removes the configuration file must state every place the fallback looks at too,
///  and the fallback finds a checkout by the design's leaf name alone;
///  a table naming one would answer a layout where the control requires the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mounts = aTableNamingNoCheckoutDataset(); // ScriptedMountTable.holding([row(1, 0, '/', '/', 'zfs', 'zpcachyos/ROOT/cos/root'), row(41, 1, '/', '/run', 'tmpfs', 'tmpfs')])
/// ```
pub(crate) fn a_table_naming_no_checkout_dataset() -> ScriptedMountTable {
    return ScriptedMountTable::holding(&[
        mount_row(1, 0, "/", "/", "zfs", "zpcachyos/ROOT/cos/root", ""),
        mount_row(41, 1, "/", "/run", "tmpfs", "tmpfs", ""),
    ]);
}

/// What:
///  The device a stated entry sits on,
///  which is its parent's device too.
/// Why:
///  The verdict reads the two devices of one machine and compares them,
///  so a stated entry needs a number on each side.
///  The number stands for no program's output:
///  it is a made-up device a control states,
///  because no `statx(2)` runs for a stated entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PARENT_S_DEVICE = 2049;
/// ```
const THE_PARENT_S_DEVICE: u64 = 2049;

/// What:
///  The inode a stated entry answers,
///  which stands for no program's output either.
/// Why:
///  A report prints the inode it read,
///  so a stated entry needs one number a control can name in a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ENTRY_S_INODE = 42;
/// ```
const THE_ENTRY_S_INODE: u64 = 42;

/// What:
///  The mode of a stated entry that is a folder every account may read and one account may write.
/// Why:
///  The verdict refuses an entry that is no directory before it reads anything else,
///  so a stated folder needs the bits a folder carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FOLDER_MODE = 0o040755;
/// ```
const THE_FOLDER_MODE: u32 = 0o040755;

/// What:
///  The facts of a machine's underlay entry:
///  a folder on its parent's device,
///  owned by the account a control names,
///  whose filesystem reports the immutable attribute and whose flag is clear.
/// Why:
///  The uncovered entry is the state a control starts from,
///  and each other state is one field away from it,
///  so a control writes the difference it judges and nothing else.
///  A machine whose entry is the underlay's own has no mount at the checkout path,
///  which `a_table_naming_no_checkout_dataset` states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theUnderlaysOwn(account); // { device: 2049, inode: 42, owner: account, mode: 0o040755, directory: true, immutable: false, attributesReported: true, sameDeviceAsParent: true }
/// ```
pub(crate) fn the_underlays_own(owner: u32) -> CoveredEntryFacts {
    return CoveredEntryFacts {
        device: THE_PARENT_S_DEVICE,
        inode: THE_ENTRY_S_INODE,
        owner,
        mode: THE_FOLDER_MODE,
        directory: true,
        immutable: false,
        attributes_reported: true,
        same_device_as_parent: true,
    };
}

/// What:
///  A machine's own answer about the entry at a checkout path,
///  stated rather than read:
///  the facts a control makes up,
///  or the refusal a path answers.
/// Why:
///  The release reads the entry with `statx(2)`,
///  which a control cannot make answer another way,
///  so a control states the shape and the gather is driven with it.
///  The number the read is asked about is not used:
///  one answer serves every path a control hands,
///  because the control states the answer for its own fixture's checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = AStatedEntry.stating(theUnderlaysOwn(account));
/// ```
pub(crate) struct AStatedEntry {
    /// What the kernel answered about the entry and its parent,
    /// or the refusal one read answered.
    answer: Result<CoveredEntryFacts, EntryReadRefusal>,
}

impl AStatedEntry {
    /// What:
    ///  A reader that answers one stated shape of facts.
    /// Why:
    ///  A control judges the verdict from the facts it names,
    ///  so the two travel together as one value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const entry = AStatedEntry.stating(facts);
    /// ```
    pub(crate) fn stating(facts: CoveredEntryFacts) -> Self {
        // What:     the success variant of `Result`, wrapping the facts a control stated.
        // Why:      The answer the reader gives is one `Result`, and this states the half that read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = { kind: 'facts', facts };
        // ```
        let answer: Result<CoveredEntryFacts, EntryReadRefusal> = Ok(facts);
        return AStatedEntry {
            answer,
        };
    }

    /// What:
    ///  A reader that answers one stated refusal.
    /// Why:
    ///  A path the kernel refuses is a state the report answers unknown,
    ///  and a control states it rather than breaking a path of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const entry = AStatedEntry.refusing(refusal);
    /// ```
    pub(crate) fn refusing(refusal: EntryReadRefusal) -> Self {
        // What:     the failure variant of `Result`, wrapping the refusal a control stated.
        // Why:      The check answers the read's own words for this half, so the control hands exactly those.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = { kind: 'refusal', refusal };
        // ```
        let answer: Result<CoveredEntryFacts, EntryReadRefusal> = Err(refusal);
        return AStatedEntry {
            answer,
        };
    }
}

impl EntryReader for AStatedEntry {
    /// The stated facts or refusal,
    /// for any path the caller names.
    fn read(
        &self,
        _path: &Path,
    ) -> Result<CoveredEntryFacts, EntryReadRefusal> {
        // What:     `clone` hands over a second copy of the answer the control stated.
        // Why:      The caller owns what it is handed, and the reader may be asked more than once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return structuredClone(this.answer);
        // ```
        return self.answer.clone();
    }
}

/// What:
///  One folder's identity,
///  read through an open descriptor as the route reads it.
/// Why:
///  The record must hold the identity the walk will read,
///  and the identity is read from the folder's own descriptor rather than from
///  a path looked at twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = capture(folder); // { device, inode, owner, mode, acls }
/// ```
pub(crate) fn capture(folder: &Path) -> std::io::Result<CloneFolderIdentity> {
    let opened: std::fs::File = std::fs::File::open(folder)?;
    return CloneFolderIdentity::capture(&opened);
}

/// What:
///  Make a folder with the mode this fixture's folders carry,
///  and its parents.
/// Why:
///  The store's and the receipts' readers judge a folder's mode,
///  so a fixture's folder is made with the one mode the design names rather
///  than the account's umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// makeFolder('/root/…/run'); // mkdir -p -m 0755
/// ```
pub(crate) fn make_folder(folder: &Path) {
    std::fs::create_dir_all(folder).expect("a fixture folder");
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(FOLDER_MODE))
        .expect("a fixture folder's mode");
}

/// What:
///  Write one file with the mode a fixture's files carry.
/// Why:
///  A configuration the account alone may write and a table every account may
///  read are the two shapes the reads judge,
///  and the umask would leave the mode to the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile('/root/…/boot_id', '4c4c…\n', { mode: 0o644 });
/// ```
pub(crate) fn write_file(
    path: &Path,
    text: &str,
) {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).expect("a fixture file's folder");
    }
    std::fs::write(path, text.as_bytes()).expect("a fixture file");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(FILE_MODE))
        .expect("a fixture file's mode");
}
