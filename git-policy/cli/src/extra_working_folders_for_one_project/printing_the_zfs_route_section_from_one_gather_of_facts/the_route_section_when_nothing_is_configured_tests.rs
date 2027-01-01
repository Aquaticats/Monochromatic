//! What:
//!  The two arms of the `doctor` route section that nothing pinned before:
//!  every line a person reads on a ZFS host,
//!  where nothing of the route is configured,
//!  and the one line a gather that could not name the route's layout answers,
//!  with that gather's own reason in it.
//! Why:
//!  This workstation's state today is the first arm,
//!  and the merge that printed the section pinned neither arm
//!  (`2a0a2933ec`'s message names "the line a host meets that has a ZFS checkout
//!  and no route configuration" as pinned by no control and no run),
//!  so a person read a page nobody had ever compared with the words it prints.
//!  Both controls take the package's own seams:
//!  a fixture's places and a scripted pool for the gather,
//!  and the facts as a value for the section,
//!  so neither reads this machine's `/dev/zfs`,
//!  `/run`,
//!  store or configuration file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theRouteSection(theGatherOfAMachineNothingConfigures())).toBe(THE_SECTION);
//! expect(theOneLineOfARefusedGather(refusal)).toContain(refusal.why);
//! ```

/// The pool a control scripts,
/// whose every answer this file states rather than reads.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::a_scripted_pool_for_each_control::AScriptedPool;
/// One fixture of the places and readers a control gathers over,
/// and the table a control removes the layout from.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::one_fixtures_places_and_readers::{
    AStatedEntry,
    TheFixturesReaders,
    a_table_naming_no_checkout_dataset,
    the_underlays_own,
};
/// The value the whole gather answers,
/// the refusal it answers instead,
/// and the reads a control hands in.
use crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_machines_route_facts::{
    MachineFactsRefusal,
    MachineRouteFacts,
    TheMachinesReads,
    the_machines_route_facts,
};
/// The section itself,
/// its marker,
/// and the one line a refused gather answers.
use super::{
    ROUTE_SECTION_MARKER,
    the_one_line_of_a_refused_gather,
    the_route_section,
};
/// The escape systemd spells the checkout's mount unit with,
/// which one plan path carries.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_names::mount_unit_name;
/// The clone dataset's name,
/// which is the one dataset a machine with no clone has none of.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::CHECKOUT;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::CLONE_DATASET;
/// The device's state and the layout gate's answer,
/// which this file states for a machine nothing configured.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_machine_prerequisites::{
    AbiFacts,
    DeviceState,
};
/// What one dataset's read answered,
/// which the scripted pool's table holds.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
/// A mount table whose text a control writes,
/// which is the reader the layout takes in place of this machine's own.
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
/// One dataset's facts,
/// which the entry of that table carries.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::CloneObjectFacts;
/// A borrowed path,
/// which the fixture's own root is handed in as.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The one word this control writes where the fixture's own folder stands,
///  because that folder's name holds this test process's number.
/// Why:
///  The section names every place it read,
///  and a folder whose name moves between runs cannot be written into a text,
///  so a control cannot compare it whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIXTURE = '<the fixture>';
/// ```
const THE_FIXTURE: &str = "<the fixture>";

/// What:
///  The whole section a person reads on a ZFS host,
///  where nothing of the route is configured,
///  word for word,
///  one entry per line.
/// Why:
///  The lines are the report,
///  so a sentence that changed under a person's eyes,
///  a check dropped from the list,
///  or a line reordered is a change this control refuses.
///  The text was taken from a run of this control on a rented machine and
///  copied here by a script that read the run's own failure,
///  with places for the fixture's folder,
///  the account running the control and the GUID its pool answers with.
///  All remaining values come from the fixture and the design.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SECTION = 'git monochromatic-git-policy-cli doctor: zfs route: …\nzfs: device: finding: …\n…';
/// ```
const THE_SECTION: &str = concat!(
    "git monochromatic-git-policy-cli doctor: zfs route: the checks below were answered from one gather of this machine's facts\n",
    "zfs: device: finding: device: <the fixture>/dev/zfs is not there, so no pool read can run on this machine\n",
    "zfs: abi: unknown: the layout gate ran no comparison (the layout gate compared nothing, because this machine's ZFS module is not loaded), so the module's declaration is unproved\n",
    "zfs: pool: pass: pool zpcachyos answers with GUID <pool GUID>\n",
    "zfs: checkout-dataset: finding: mountpoint: `zpcachyos/ROOT/cos/home/monochromatic-git-checkout`: `mountpoint` is `<checkout>`, and the checkout is mounted at <the fixture>/checkout\n",
    "zfs: checkout-snapdir: pass: `zpcachyos/ROOT/cos/home/monochromatic-git-checkout`'s `snapdir` is `disabled`, so the kernel refuses a snapshot directory's name on the checkout dataset, whose `.zfs/snapshot` an account browsing the checkout meets\n",
    "zfs: container-dataset: pass: `zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets` carries the properties its role requires\n",
    "zfs: container-snapdir: pass: `zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets`'s `snapdir` is `disabled`, so the kernel refuses a snapshot directory's name on the clone container, whose value every clone below it inherits, so this one setting is what hides each clone's `.zfs/snapshot` as well\n",
    "zfs: key: pass: every key is loaded (0 encrypted dataset(s) read)\n",
    "zfs: clone-properties: pass: 0 clone(s) carry `mountpoint=legacy`, `setuid=off` and `devices=off`\n",
    "zfs: checkout-mount: pass: `zpcachyos/ROOT/cos/home/monochromatic-git-checkout` is mounted at <the fixture>/checkout (mount id 40) and this caller's table holds it\n",
    "zfs: checkout-propagation: finding: propagation: the checkout's mount is not shared (private), and the route needs its unmount to reach the copies other namespaces hold; make it shared with `mount --make-shared <the fixture>/checkout` after the mount is made\n",
    "zfs: nested-reachability: pass: 0 dataset(s) mounted under the checkout path are reachable through its mount\n",
    "zfs: parent-identity: pass: the live `.claude/worktrees` folder is the one the store recorded\n",
    "zfs: slot-identity: unknown: slot `one`'s record could not be read: the store folder at <the fixture>/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities is not under root control: its owner is user <fixture account> and not root, so the account that owns it could rewrite the identities this route compares against. Nothing is attached or adopted on an identity this account could rewrite. Ways forward: run the repository's setup as root, which makes the store folder and its records root's own with no group or other write bit; or restore the administrator's copy of the folder and of its permissions.\n",
    "zfs: store-entries: pass: the store lists 2 entries: 2 record(s) (1 slot(s) and the parent's record)\n",
    "zfs: staging-forms: pass: no known staging form is in the store\n",
    "zfs: unknown-dot-entry: pass: every dot entry is `.parent` or one of the two known staging forms\n",
    "zfs: delegation: finding: grant: 9 decided permission(s) are not granted to the account: `snapshot` on `zpcachyos/ROOT/cos/home/monochromatic-git-checkout` (zfs allow -l -u <fixture account> snapshot zpcachyos/ROOT/cos/home/monochromatic-git-checkout); `clone` on `zpcachyos/ROOT/cos/home/monochromatic-git-checkout` (zfs allow -d -u <fixture account> clone zpcachyos/ROOT/cos/home/monochromatic-git-checkout); `mount` on `zpcachyos/ROOT/cos/home/monochromatic-git-checkout` (zfs allow -d -u <fixture account> mount zpcachyos/ROOT/cos/home/monochromatic-git-checkout); `destroy` on `zpcachyos/ROOT/cos/home/monochromatic-git-checkout` (zfs allow -d -u <fixture account> destroy zpcachyos/ROOT/cos/home/monochromatic-git-checkout); `create` on `zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets` (zfs allow -l -u <fixture account> create zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets); `mount` on `zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets` (zfs allow -l -u <fixture account> mount zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets); `mount` on `zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets` (zfs allow -d -u <fixture account> mount zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets); `userprop` on `zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets` (zfs allow -d -u <fixture account> userprop zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets); `destroy` on `zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets` (zfs allow -d -u <fixture account> destroy zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets)\n",
    "zfs: handler-installation: finding: installation: <the fixture>/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets is not installed, and the route attaches nothing without it\n",
    "zfs: root-modes: pass: the one executable answers all 5 root modes this route needs\n",
    "zfs: handler-configuration: finding: owner: <the fixture>/etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc is owned by user <fixture account>, and a configuration only root writes steers a root program\n",
    "zfs: handler-folders: finding: owner: <the fixture>/run/git-worktree-clone-mount-readiness is owned by user <fixture account>, and only root writes the state a waiting caller reads\n",
    "zfs: zed-wiring: finding: unit: <the fixture>/lib/systemd/system/zfs-zed.service is not installed, so no ZFS event reaches the handler's zedlet\n",
    "zfs: readiness: finding: readiness: no readiness record answers this boot (no readiness record is filed at <the fixture>/run/git-worktree-clone-mount-readiness/result, so no boot's readiness is proved), so a caller waits for nothing; the handler writes it on its first qualifying run\n",
    "    Sweep records under <the fixture>/run/git-worktree-clone-mount-sweeps\n",
    "    No run claim is recorded.\n",
    "    another-pass-is-due is absent.\n",
    "    No pass-budget window is recorded.\n",
    "    This build allows 1000 ms of completed sweep time per 60 s window. An unanswered request can still run. A running pass finishes.\n",
    "zfs: unresolved-requests: pass: 0 clone request(s) are each answered by a receipt of this boot\n",
    "zfs: origin-snapshot-mount: pass: no origin snapshot mount stands\n",
    "zfs: staging-folder: pass: no staging folder stands under <the fixture>/home/.cache\n",
    "zfs: staging-bind-propagation: pass: no staging bind is live\n",
    "zfs: staging-claims: pass: no staging claim stands under <the fixture>/checkout/.git/monochromatic-git-policy-cli-worktree-copy/staging\n",
    "zfs: settling-clones: pass: no clone of this repository has been settling longer than a pass of the commit service takes (12 min 30 s)\n",
    "zfs: cancel-command: pass: the cancel command is built: `usage: git monochromatic-git-policy-cli cancel-worktree-removal <slot>`. `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` proves the slot, the clone and the removal's records under the clone's removal claim, settles what the removal's destruction plan already destroyed, and asks the handler for one `mount` request that puts the clone back at its slot; it destroys nothing, forces no unmount, ends no holder, and refuses where the clone's head is gone or a destroy outcome is unknown\n",
    "zfs: boot-protection: finding: immutable: the checkout's covered entry does not carry the immutable attribute. An account with write access to the parent may be able to replace it while the checkout is unmounted. Nothing was attached or changed. Ways forward: during maintenance, set `checkout` to the absolute checkout path. With the checkout unmounted and the parent secured against changes, verify the empty directory and its owner against the migration backup. As root, run `chattr +i \"$checkout\"` on the verified entry. Follow the protection step in `doc/runbook/zfs-checkout-migration-and-boot-setup.md` and verify again after each reimport, restore or rollback. A snapshot taken before setup can lack the flag. The reading was: device 2049 inode 42 owner <fixture account> mode 040755 immutable false attributes-reported true same-device-as-parent true.\n",
    "zfs: service-unit: finding: installed-file: /etc/systemd/system/reconcile-git-worktree-clone-mounts.service is not installed, so nothing runs there at boot; the correction is the file this build's plan writes there, which a setup run installs from the same plan, and this check writes nothing; /etc/systemd/system/reconcile-git-worktree-clone-mounts.service.d/zz-checkout-stop-failure-mode.conf is not installed, so nothing runs there at boot; the correction is the file this build's plan writes there, which a setup run installs from the same plan, and this check writes nothing; /etc/systemd/system/zfs-mount.service.d/reconcile-git-worktree-clone-mounts-after-checkout.conf is not installed, so nothing runs there at boot; the correction is the file this build's plan writes there, which a setup run installs from the same plan, and this check writes nothing; /etc/systemd/system/checkout-propagation.service is not installed, so nothing runs there at boot; the correction is the file this build's plan writes there, which a setup run installs from the same plan, and this check writes nothing; /etc/systemd/system/<the fixture>-checkout.mount.d/10-upholds-propagation.conf is not installed, so nothing runs there at boot; the correction is the file this build's plan writes there, which a setup run installs from the same plan, and this check writes nothing\n",
    "zfs: checkout-record: finding: <the fixture>/var/lib/monochromatic-git-policy-cli/git-worktree-clone-checkout.json: no record stands there, so the boot's nested-dataset unit refuses with `no-recorded-checkout` and no nested dataset is mounted at boot; record this checkout as root with `/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets monochromatic-git-policy-cli zfs-root record-checkout --checkout <the fixture>/checkout`\n",
    "zfs: backup-coverage: unknown: No saved kopia-snapshot-all.service in ~/.config/systemd/user. Inspect the unit files with `systemctl --user cat kopia-snapshot-all.service` and the schedule with `systemctl --user status kopia-snapshot-all.timer`. From the checkout root, use the job's Kopia account and repository to run `kopia --no-auto-maintenance policy show . --json` and `kopia --no-auto-maintenance snapshot list --all`. Check manual scheduling, exclusions, .kopiaignore and files.oneFileSystem. Verify the saved paths and restore the checkout and its configuration in isolation with origins still pinned.\n",
    "zfs: sanoid: unknown: <the fixture>/etc/sanoid/sanoid.conf could not be read (No such file or directory (os error 2))\n",
    "git monochromatic-git-policy-cli doctor: zfs route: no managed worktree bindings were found in the checkout\n",
);

/// What:
///  One scripted pool of a machine where nothing of the route is configured:
///  the device is not there,
///  the layout gate compared nothing,
///  the pool and the checkout and the container read,
///  and no clone hangs below the container.
/// Why:
///  The device's absence is what a ZFS host answers,
///  whose ZFS module is not loaded,
///  and a value that kept the healthy device and gate,
///  so it would print a report of a machine that is ready.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = aMachineWhereTheRouteIsNotConfigured(); // device absent, gate unreadable, no clone
/// ```
fn a_machine_where_the_route_is_not_configured() -> AScriptedPool {
    // What:     `AScriptedPool::a_healthy_machine` names every dataset the design's layout holds, which is the set this value keeps all of but the clone.
    // Why:      A control states the facts it judges and leaves the rest as one machine gives them.
    let healthy: AScriptedPool = AScriptedPool::a_healthy_machine();
    let AScriptedPool {
        pool_guid,
        datasets,
        grants,
        ..
    } = healthy;
    // What:     `kept` is the pool's dataset table without the one clone.
    // Why:      A machine with no managed clone answers no clone's read, and the container's listing is empty below.
    let mut kept: Vec<(String, Reading<CloneObjectFacts>)> = Vec::new();
    for (name, reading) in datasets {
        if name == CLONE_DATASET {
            continue;
        }
        kept.push((name, reading));
    }
    // What:     `AScriptedPool` is the seam the gather asks the kernel through, so one value states the device, the gate, every dataset and the listing.
    // Why:      No control of this crate opens `/dev/zfs`, and the scripted pool is the seam the folder documents for exactly that.
    return AScriptedPool {
        pool_guid,
        device: DeviceState::Absent,
        abi: AbiFacts::Unreadable {
            why: String::from(
                "the layout gate compared nothing, because this machine's ZFS module is not loaded",
            ),
        },
        datasets: kept,
        children: Vec::new(),
        grants,
    };
}

/// What:
///  One fixture's facts of a ZFS host where nothing of the route is configured,
///  gathered the way `doctor` gathers them,
///  from the fixture's places and the scripted pool above.
/// Why:
///  The section is built from a gathered value,
///  so a control hands the gather the same shape the release hands it,
///  and reads the section from what it answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = gather({ places, pool, store, readiness, receipts });
/// ```
fn the_gather_of_a_machine_nothing_configures(
    fixture: &TheFixturesReaders,
    pool: AScriptedPool,
) -> MachineRouteFacts {
    // What:     `store` is the fixture's own store folder, opened the way the grammar opens one a control reads.
    // Why:      The route opens the live store under root control, and a fixture's folder is this account's.
    let store: Result<SlotIdentityStore, StoreRefusal> = fixture.store();
    // What:     `mounts` is the table this fixture wrote, as the reader the layout takes.
    // Why:      The layout's reader is a seam now, and a control hands the table it wrote rather than this machine's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounts = fixture.theTableItWrote();
    // ```
    let mounts: ScriptedMountTable = fixture.the_table_it_wrote();
    // What:     the entry at the fixture's checkout path, stated as the underlay's own, which the boot protection's
    //           line reads.
    // Why:      This control pins the whole section's words, so the entry answers from facts a control states rather
    //           than from this machine's path.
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
        pool: &pool,
        mounts: &mounts,
        entry: &entry,
        store: store.as_ref(),
        readiness: &fixture.readiness,
        receipts: &fixture.receipts,
    };
    return the_machines_route_facts(reads).expect("the fixture names the route's layout");
}

/// What:
///  On a ZFS host where nothing of the route is configured,
///  a person reads the marker,
///  one line per check,
///  and the result of listing an empty checkout,
///  and every one of those lines is the text this build prints today.
/// Why:
///  This is what a person reads on a machine whose route was never set up,
///  so the words must say what is missing rather than what works,
///  and a line that changed without this control changing,
///  would reach a person first.
///  On reading it a person sets the route up:
///  install the root-owned executable and the zedlet,
///  write the handler's configuration and make it root's,
///  load the pool's key,
///  grant the account the delegation the lines name,
///  install and enable ZED's unit,
///  and add a clone;
///  every line that says a finding or an unknown names the file,
///  the grant or the read that stands in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRouteSection(theGatherOfAMachineNothingConfigures(fixture)).replace(root, THE_FIXTURE)).toBe(THE_SECTION);
/// ```
#[test]
fn the_section_says_what_a_machine_where_nothing_of_the_route_is_configured_has() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("unconfigured-route-section");
    let pool: AScriptedPool = a_machine_where_the_route_is_not_configured();
    let Reading::Read(pool_guid) = pool.pool_guid else {
        panic!("the fixture must answer the pool identity check");
    };
    let facts: MachineRouteFacts = the_gather_of_a_machine_nothing_configures(&fixture, pool);
    let section: String = the_route_section(&facts);
    // What:     the fixture's own folder, which is where every place the section names hangs.
    // Why:      A line names the file it read, and this control compares the rest of the words.
    let root: &Path = fixture.checkout.parent().expect("the fixture's own root");
    // What:     the fixture root escaped the way systemd spells a unit name, which one plan path carries.
    // Why:      The propagation drop-in sits under the checkout's mount unit, whose name escapes every `/` to `-` and every dash to `\x2d`, so the plain folder never appears there.
    let escaped: String = mount_unit_name(root).trim_end_matches(".mount").to_string();
    // What:     `replace` puts the one word where the folder that moves between runs stood.
    // Why:      The comparison is the words, not this run's process number.
    let stated: String = section
        .replace(escaped.as_str(), THE_FIXTURE)
        .replace(root.to_string_lossy().as_ref(), THE_FIXTURE);
    let expected = THE_SECTION
        .replace("<checkout>", CHECKOUT)
        .replace("<pool GUID>", &pool_guid.to_string())
        .replace("<fixture account>", &this_account().to_string());
    assert_eq!(stated, expected);
}

/// What:
///  A gather that cannot name the route's layout answers one line,
///  naming the file and the cause,
///  and nothing else.
/// Why:
///  A person must read which file was missing or unreadable,
///  and what settles it,
///  and a second line about a check would be a report of names nobody read;
///  the reason is the gather's own sentence,
///  so the line cannot drift from the refusal a person meets elsewhere.
///  The table this control hands names no dataset the design's leaf name matches,
///  so the design's fallback finds nothing in it either:
///  the file is gone and the table names no checkout,
///  which is the one state that has no layout to name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = gather(readsWithNoConfiguration).unwrapErr();
/// const line = theOneLineOfARefusedGather(refusal);
/// expect(line.split('\n')).toHaveLength(2); // the line, and the empty tail after its newline
/// expect(line).toContain(refusal.why);
/// ```
#[test]
fn a_layout_the_gather_cannot_name_is_one_line_naming_the_file_and_the_cause() {
    let fixture: TheFixturesReaders =
        TheFixturesReaders::made("unconfigured-route-section-refusal");
    // What:     the configuration file's own path, which the refusal must name.
    // Why:      A person acts on the file, so the control reads the name it must find from the place rather than writing it.
    let configuration: std::path::PathBuf = fixture.places.configuration.clone();
    std::fs::remove_file(configuration.as_path()).expect("the configuration goes");
    let pool: AScriptedPool = a_machine_where_the_route_is_not_configured();
    let store: Result<SlotIdentityStore, StoreRefusal> = fixture.store();
    // What:     `mounts` is a table this control wrote, holding a root dataset and a tmpfs and no checkout dataset.
    // Why:      The fallback finds the checkout by a dataset's last name component, so a table naming the design's
    //           checkout would answer a layout where this control requires the refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounts = aTableNamingNoCheckoutDataset();
    // ```
    let mounts: ScriptedMountTable = a_table_naming_no_checkout_dataset();
    // What:     the entry at the fixture's checkout path, stated as the underlay's own.
    // Why:      The gather reads the entry before it answers the refusal, and a stated entry keeps this control off
    //           this machine's path.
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
        pool: &pool,
        mounts: &mounts,
        entry: &entry,
        store: store.as_ref(),
        readiness: &fixture.readiness,
        receipts: &fixture.receipts,
    };
    let Err(refusal): Result<MachineRouteFacts, MachineFactsRefusal> =
        the_machines_route_facts(reads)
    else {
        panic!("a gather with no configuration file answered a report");
    };
    // What:     `line` is the whole answer the refused arm of the section prints.
    // Why:      A control judges the text `doctor` writes rather than the refusal the section is built from.
    let line: String = the_one_line_of_a_refused_gather(&refusal);
    assert!(
        line.starts_with(ROUTE_SECTION_MARKER),
        "the line carries the section's marker: {line}"
    );
    assert!(
        line.contains(refusal.why.as_str()),
        "the line carries the gather's own reason: {line}"
    );
    assert!(
        line.contains(configuration.display().to_string().as_str()),
        "the reason names the file a person writes: {line}"
    );
    // What:     `lines` counts the rows the answer prints, which is one row and the empty tail after its own newline.
    // Why:      A second row would be the report of a check nobody could answer.
    let lines: Vec<&str> = line.lines().collect();
    assert_eq!(lines.len(), 1, "{line}");
}
