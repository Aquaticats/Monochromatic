//! What:
//!  The controls of the boot setup's read:
//!  a machine whose setup run wrote the plan and passes,
//!  a file beside the gate that differs and one that is absent,
//!  a machine with a key-loading unit and one with none,
//!  and a dataset under the checkout with its own `canmount` value.
//! Why:
//!  The read is what makes `doctor`'s `service-unit` line answer at all,
//!  so every fact it gathers is shown from one machine the control made:
//!  a fixture's places for each install path,
//!  and a scripted pool for the kernel's answers.
//!  The control drives the same gather `doctor` calls
//!  (`crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_machines_route_facts::the_machines_route_facts`).
//!  No control here opens `/dev/zfs` or reads `/etc/systemd/system`:
//!  the device is a scripted pool's answer,
//!  and the unit folder is the fixture's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = TheFixturesReaders.made('the-boot-setup'); fixture.installThePlan(null);
//! const line = theServiceUnitLine(theGatherOf(fixture, AScriptedPool.aHealthyMachine()));
//! expect(line).toContain('zfs: service-unit: pass: ');
//! ```

/// The pool a control scripts,
/// which answers the kernel's questions without a device.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::a_scripted_pool_for_each_control::AScriptedPool;
/// The fixture whose places every install path is read under,
/// and the two paths each of its installed files is known by.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::one_fixtures_places_and_readers::{
    AStatedEntry,
    TheFixturesReaders,
    TheInstalledFile,
    the_underlays_own,
};
/// The gather `doctor` drives,
/// the value it answers,
/// and the reads a control hands in.
use crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_machines_route_facts::{
    MachineRouteFacts,
    TheMachinesReads,
    the_machines_route_facts,
};
/// The section a person reads,
/// whose service-unit line is this file's subject.
use crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_route_section::the_route_section;
/// The gate's install path,
/// the provider it wants,
/// the two bounds,
/// the key-loading unit's name,
/// and the folder a unit's path hangs under.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_names::{
    BOOT_GATE_UNIT_PATH,
    GATE_START_BOUND,
    GATE_STOP_BOUND,
    PROVIDER_UNIT_NAME,
    key_load_unit_name,
};
/// The dataset facts builder every control of this crate reads,
/// so a scripted pool answers the kernel's own shape.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_datasets::DatasetBuilder;
/// The design's pool and checkout dataset,
/// which the fixture's own layout names.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::{
    CHECKOUT_DATASET,
    POOL,
};
/// The two `canmount` values the owner's answer V4 decides between.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_limits::{
    CANMOUNT_NOAUTO,
    CANMOUNT_ON,
};
/// What one dataset's read answered,
/// which the scripted pool's table holds.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
/// A mount table whose text a control wrote,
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
/// which two controls state as the kernel really answers them.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::{
    CloneObjectFacts,
    PropertyValue,
};
/// One borrowed path,
/// which a planned file's own name is compared through.
use std::path::{
    Path,
    PathBuf,
};

/// The prefix every line of the route's section carries with its check's name,
/// so a control finds the one line it judges.
const THE_CHECK_LINE: &str = "zfs: service-unit: ";

/// The dataset a control hangs under the checkout,
/// which is the shape this machine's own route had.
const A_DATASET_UNDER_THE_CHECKOUT: &str = "zpcachyos/nosnap/vm-builder-output";

/// What the `keystatus` value means for a key that is loaded.
/// Why:
///  a dataset whose key was unavailable would be a different finding,
///  and this file judges the boot setup's line alone.
const KEY_LOADED: u64 = 0;

/// What:
///  The pool of a machine whose checkout dataset is not encrypted,
///  as OpenZFS answers it:
///  neither `encryption` nor `encryptionroot` stands in the reply.
/// Why:
///  the read names a key-loading unit from an encryption root the reply gives,
///  and the fixture's own builder writes a root beside `encryption=off`,
///  which the kernel does not.
///  A control that took that shape for an encrypted dataset would install a
///  gate the read plans with key lines and then compare a gate without them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = aPoolWhoseCheckoutIsNotEncrypted(); // encryption and encryptionRoot both absent
/// ```
fn a_pool_whose_checkout_is_not_encrypted() -> AScriptedPool {
    // What:     the checkout dataset's facts, with both encryption properties taken away.
    // Why:      That is the reply this crate's guest got for an unencrypted dataset.
    let mut facts: CloneObjectFacts = DatasetBuilder::checkout().build();
    facts.encryption = PropertyValue::Absent;
    facts.encryption_root = PropertyValue::Absent;
    return AScriptedPool::a_healthy_machine().answering(CHECKOUT_DATASET, Reading::Read(facts));
}

/// What:
///  The pool of a machine whose checkout dataset answers `encryption=off`
///  and names no encryption root.
/// Why:
///  the fixture's own builder states the cipher as text,
///  and this control states the root's absence beside it,
///  which is the second shape an unencrypted dataset may answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = aPoolWhoseCheckoutSaysEncryptionIsOff(); // encryption 'off', encryptionRoot absent
/// ```
fn a_pool_whose_checkout_says_encryption_is_off() -> AScriptedPool {
    // What:     the checkout dataset's facts with the cipher stated and no root.
    // Why:      A root that stands beside it would make the read name a unit this control requires it not to name.
    let mut facts: CloneObjectFacts = DatasetBuilder::checkout().build();
    facts.encryption_root = PropertyValue::Absent;
    return AScriptedPool::a_healthy_machine().answering(CHECKOUT_DATASET, Reading::Read(facts));
}

/// What:
///  One fixture with the plan written under its own unit folder,
///  the scripted pool the gather reads the kernel through,
///  and the files that were written.
/// Why:
///  Every control but the one about absent files needs the plan installed,
///  and the fixture writes the plan's own text.
///  A control that wrote a text of its own would prove nothing.
///  The key unit is the caller's,
///  so a control states the unit its pool's checkout dataset names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const machine = aMachineWithThePlan('the-boot-setup', aPoolWhoseCheckoutIsNotEncrypted(), null);
/// ```
fn a_machine_with_the_plan(
    name: &str,
    pool: AScriptedPool,
    key_unit: Option<&str>,
) -> (TheFixturesReaders, AScriptedPool, Vec<TheInstalledFile>) {
    // What:     the fixture's places, readers and checkout, at the design's own state.
    // Why:      Every place the gather reads comes from this value, so no read lands on this machine.
    let mut fixture = TheFixturesReaders::made(name);
    fixture.places.key_units =
        super::super::the_route_places::KeyUnitFiles::Fixture(Ok(key_unit.map(String::from)));
    // What:     the plan's files written at the fixture's install paths.
    // Why:      A control that changes one file takes it from this list rather than spelling a path of its own.
    let installed: Vec<TheInstalledFile> = fixture.install_the_plan(key_unit);
    return (fixture, pool, installed);
}

/// What:
///  The `service-unit` line of the section the release's own gather answers,
///  gathered from one fixture's places and one scripted pool.
/// Why:
///  A person reads this line.
///  A control that read the gather's value would judge words nobody prints.
///  A failed read's unknown stands where a check's own line would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theServiceUnitLine(theGatherOf(fixture, pool)); // 'zfs: service-unit: pass: …'
/// ```
fn the_service_unit_line(
    fixture: &TheFixturesReaders,
    pool: &AScriptedPool,
) -> String {
    // What:     the fixture's own mount table, as the reader the gather takes.
    // Why:      The layout's reader is a seam, so a control hands the table it wrote rather than this machine's mounts.
    let mounts: ScriptedMountTable = fixture.the_table_it_wrote();
    // What:     the fixture's store folder, opened the way a control reads one.
    // Why:      The route opens the live store under root control, and a fixture's folder belongs to this account.
    let store: Result<SlotIdentityStore, StoreRefusal> = fixture.store();
    // What:     the entry at the fixture's checkout path, stated as the underlay's own, which the boot protection's
    //           line reads.
    // Why:      The kernel's read needs no root and no mount, and this control is about the boot setup's line, so a
    //           stated entry keeps the machine one a control wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = AStatedEntry.stating(theUnderlaysOwn(thisAccount()));
    // ```
    let entry: AStatedEntry = AStatedEntry::stating(the_underlays_own(this_account()));
    // What:     the reads the gather takes: the fixture's places and readers beside the scripted pool.
    // Why:      One value states every seam, so no read of this control reaches this machine's pool, store or mounts.
    let common: PathBuf = fixture.common();
    let reads: TheMachinesReads<'_> = TheMachinesReads {
        places: &fixture.places,
        common: common.as_path(),
        pool,
        mounts: &mounts,
        entry: &entry,
        store: store.as_ref(),
        readiness: &fixture.readiness,
        receipts: &fixture.receipts,
    };
    // What:     the machine's facts, which the fixture's configuration names a layout for.
    // Why:      A control drives the same entry `doctor` drives, so a fact read two ways would show here.
    let gathered: MachineRouteFacts =
        the_machines_route_facts(reads).expect("the fixture names the route's layout");
    // What:     the whole section the gather answers, which the line is taken from.
    // Why:      The line borrows the text, and a temporary would be freed before this control reads it.
    let section: String = the_route_section(&gathered);
    // What:     the one line of the section that answers this check, found by its own name.
    // Why:      The section prints one line per check, and this control judges this one.
    let line: Option<&str> = section
        .lines()
        .find(|one| return one.starts_with(THE_CHECK_LINE));
    return String::from(line.unwrap_or("<the section printed no service-unit line>"));
}

/// What:
///  The one file of the plan this control is about:
///  every planned file but the gate,
///  which has controls of its own.
/// Why:
///  The gate's own text is read by the provider and bound checks.
///  A file beside it is what proves the read compares every planned file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const beside = installed.find((one) => one.installedAt !== BOOT_GATE_UNIT_PATH);
/// ```
fn a_file_beside_the_gate(installed: &[TheInstalledFile]) -> &TheInstalledFile {
    // What:     the gate's own file name, which the plan's paths carry under different folders.
    // Why:      The fixture's path and the plan's path differ by the root alone, so the name is what tells the gate apart.
    let gate: Option<&std::ffi::OsStr> = Path::new(BOOT_GATE_UNIT_PATH).file_name();
    return installed
        .iter()
        .find(|one| return one.installed_at.file_name() != gate)
        .expect("the plan writes a file beside the gate");
}

/// What:
///  A machine whose setup run installed the plan passes,
///  and its line names the provider,
///  both bounds and the gate's own path.
/// Why:
///  This is the answer the page's last steps promise a person.
///  A line that printed none of these would leave the comparison to a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theServiceUnitLine(...)).toContain('zfs: service-unit: pass: ');
/// ```
#[test]
fn a_gate_standing_as_the_plan_writes_it_passes() {
    let (fixture, pool, _installed): (TheFixturesReaders, AScriptedPool, Vec<TheInstalledFile>) =
        a_machine_with_the_plan(
            "boot-setup-gate-stands",
            a_pool_whose_checkout_is_not_encrypted(),
            None,
        );
    let line: String = the_service_unit_line(&fixture, &pool);
    assert!(line.starts_with("zfs: service-unit: pass: "), "{line}");
    for word in [
        BOOT_GATE_UNIT_PATH,
        PROVIDER_UNIT_NAME,
        GATE_START_BOUND,
        GATE_STOP_BOUND,
    ] {
        assert!(line.contains(word), "{word} is in {line}");
    }
}

/// What:
///  The line names every file the plan writes,
///  so a person reads which paths were compared.
/// Why:
///  The owner's V7 answer asks for the installed file's identity.
///  A file the line did not name could differ with no reader knowing which one was meant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const file of installed) expect(line).toContain(file.installedAt);
/// ```
#[test]
fn the_pass_names_every_file_the_plan_writes() {
    let (fixture, pool, installed): (TheFixturesReaders, AScriptedPool, Vec<TheInstalledFile>) =
        a_machine_with_the_plan(
            "boot-setup-every-file-named",
            a_pool_whose_checkout_is_not_encrypted(),
            None,
        );
    let line: String = the_service_unit_line(&fixture, &pool);
    assert!(line.starts_with("zfs: service-unit: pass: "), "{line}");
    for file in &installed {
        let path: String = file.installed_at.display().to_string();
        assert!(line.contains(path.as_str()), "{path} is in {line}");
    }
}

/// What:
///  A file beside the gate whose bytes another writer left is a finding.
///  The finding names the path and the line the two texts differ at.
/// Why:
///  A gate an older release or a hand edit wrote runs lines this build did not decide.
///  The finding must therefore send a person to that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(beside.writtenAt, '[Service]\nTimeoutStopFailureMode=abort\n');
/// expect(line).toContain('differs from the text this build writes');
/// ```
#[test]
fn a_file_beside_the_gate_that_differs_is_a_finding() {
    let (fixture, pool, installed): (TheFixturesReaders, AScriptedPool, Vec<TheInstalledFile>) =
        a_machine_with_the_plan(
            "boot-setup-file-differs",
            a_pool_whose_checkout_is_not_encrypted(),
            None,
        );
    // What:     the one file beside the gate this control rewrites.
    // Why:      The gate's own text is judged by the provider and bound checks, so a drop-in proves the file comparison.
    let beside: &TheInstalledFile = a_file_beside_the_gate(installed.as_slice());
    std::fs::write(
        beside.written_at.as_path(),
        b"[Service]\nTimeoutStopFailureMode=abort\n",
    )
    .expect("the fixture's file");
    let line: String = the_service_unit_line(&fixture, &pool);
    assert!(line.starts_with("zfs: service-unit: finding: "), "{line}");
    let path: String = beside.installed_at.display().to_string();
    assert!(line.contains(path.as_str()), "{line}");
    assert!(
        line.contains("differs from the text this build writes"),
        "{line}"
    );
}

/// What:
///  A planned file nothing stands at is a finding that names the path,
///  because nothing runs there at boot.
/// Why:
///  The setup run is a person's act and may not have run.
///  The line therefore says which file is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(beside.writtenAt);
/// expect(line).toContain('is not installed');
/// ```
#[test]
fn a_file_beside_the_gate_that_is_absent_is_a_finding() {
    let (fixture, pool, installed): (TheFixturesReaders, AScriptedPool, Vec<TheInstalledFile>) =
        a_machine_with_the_plan(
            "boot-setup-file-absent",
            a_pool_whose_checkout_is_not_encrypted(),
            None,
        );
    // What:     the one file beside the gate this control removes.
    // Why:      A planned file standing absent is the state a setup run that never ran leaves.
    let beside: &TheInstalledFile = a_file_beside_the_gate(installed.as_slice());
    std::fs::remove_file(beside.written_at.as_path()).expect("the fixture's file goes");
    let line: String = the_service_unit_line(&fixture, &pool);
    assert!(line.starts_with("zfs: service-unit: finding: "), "{line}");
    let path: String = beside.installed_at.display().to_string();
    assert!(line.contains(path.as_str()), "{line}");
    assert!(line.contains("is not installed"), "{line}");
}

/// What:
///  A machine whose checkout dataset is encrypted names the generator's key-loading unit.
///  The gate it compares is the plan a machine with that unit gets.
/// Why:
///  A gate that names no key unit can run before the key is loaded.
///  The plan and the file must therefore be about one machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const key = keyLoadUnitName(CHECKOUT_DATASET);
/// const pool = AScriptedPool.aHealthyMachine().answering(CHECKOUT_DATASET, { kind: 'read', value: DatasetBuilder.checkout().encrypted(0).build() });
/// expect(line).toContain(`${key} exists and the gate requires it`);
/// ```
#[test]
fn a_machine_with_a_key_loading_unit_names_it() {
    // What:     the unit name the design gives a checkout dataset's own encryption root.
    // Why:      The expected name comes from the build's own naming rule, so a control and the read cannot spell it twice.
    let key: String = key_load_unit_name(CHECKOUT_DATASET);
    // What:     the pool of a machine whose checkout is encrypted and whose key is loaded.
    // Why:      The reply this builder makes names the checkout dataset as its own encryption root, so that dataset names the unit.
    let scripted: AScriptedPool = AScriptedPool::a_healthy_machine().answering(
        CHECKOUT_DATASET,
        Reading::Read(DatasetBuilder::checkout().encrypted(KEY_LOADED).build()),
    );
    let (fixture, pool, _installed): (TheFixturesReaders, AScriptedPool, Vec<TheInstalledFile>) =
        a_machine_with_the_plan("boot-setup-key-unit", scripted, Some(key.as_str()));
    let line: String = the_service_unit_line(&fixture, &pool);
    assert!(line.starts_with("zfs: service-unit: pass: "), "{line}");
    assert!(line.contains(key.as_str()), "{key} is in {line}");
    assert!(line.contains("exists and the gate requires it"), "{line}");
}

/// What:
///  Run the check on the gate the installer writes when a key service is available.
/// Why:
///  Installing a service later leaves the same file on disk.
///  Reinstalling that file would leave the ordering problem in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(serviceUnitLine(gateWithoutDependencies, installedLoader)).toContain("finding: key-unit:");
/// ```
#[test]
fn a_loader_installed_after_the_gate_needs_key_ordering() {
    let key: String = key_load_unit_name(CHECKOUT_DATASET);
    let scripted: AScriptedPool = AScriptedPool::a_healthy_machine().answering(
        CHECKOUT_DATASET,
        Reading::Read(DatasetBuilder::checkout().encrypted(KEY_LOADED).build()),
    );
    let (mut fixture, pool, _installed) =
        a_machine_with_the_plan("boot-setup-loader-after-gate", scripted, None);
    fixture.places.key_units =
        super::super::the_route_places::KeyUnitFiles::Fixture(Ok(Some(key.clone())));
    let line = the_service_unit_line(&fixture, &pool);
    assert!(
        line.starts_with("zfs: service-unit: finding: key-unit:"),
        "{line}"
    );
    assert!(line.contains(key.as_str()), "{line}");
    assert!(
        line.contains("Requires=") && line.contains("After="),
        "{line}"
    );
    assert!(line.contains("write-boot-units"), "{line}");
    assert!(!line.contains("differs from the text"), "{line}");
}

/// What:
///  The loader's presence does not excuse a change to another line of its gate.
/// Why:
///  The template names a working dependency.
///  Accepting a partial match could miss a changed command or a lost bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(serviceUnitLine(modifiedGate, installedLoader)).toContain("finding: installed-file:");
/// ```
#[test]
fn a_changed_gate_that_names_the_key_still_fails_the_file_check() {
    let key: String = key_load_unit_name(CHECKOUT_DATASET);
    let scripted: AScriptedPool = AScriptedPool::a_healthy_machine().answering(
        CHECKOUT_DATASET,
        Reading::Read(DatasetBuilder::checkout().encrypted(KEY_LOADED).build()),
    );
    let (fixture, pool, installed) =
        a_machine_with_the_plan("boot-setup-extra-line", scripted, Some(key.as_str()));
    let gate = installed
        .iter()
        .find(|file| return file.installed_at == Path::new(BOOT_GATE_UNIT_PATH))
        .expect("the plan installs the gate");
    let mut changed =
        std::fs::read_to_string(&gate.written_at).expect("the fixture's installed gate");
    changed.push_str("# extra line\n");
    std::fs::write(&gate.written_at, changed).expect("the changed gate");
    let line = the_service_unit_line(&fixture, &pool);
    assert!(
        line.starts_with("zfs: service-unit: finding: installed-file:"),
        "{line}"
    );
    assert!(line.contains(BOOT_GATE_UNIT_PATH), "{line}");
}

/// What:
///  A checkout can be encrypted even though systemd has no per-dataset key service.
/// Why:
///  The guest loaded the key before the gate.
///  The doctor diagnosed a locally edited gate immediately after the real installer wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(serviceUnitLine(encryptedCheckout, noProvider)).toContain("has no key-loading unit");
/// ```
#[test]
fn an_encryption_root_without_a_key_service_accepts_the_installed_plan() {
    let scripted = AScriptedPool::a_healthy_machine().answering(
        CHECKOUT_DATASET,
        Reading::Read(DatasetBuilder::checkout().encrypted(KEY_LOADED).build()),
    );
    let (fixture, pool, _installed) =
        a_machine_with_the_plan("boot-setup-loaded-key-no-unit", scripted, None);
    let line = the_service_unit_line(&fixture, &pool);
    assert!(line.starts_with("zfs: service-unit: pass: "), "{line}");
    assert!(line.contains("has no key-loading unit"), "{line}");
    assert!(line.contains("load the key"), "{line}");
}

/// What:
///  An unreadable manager leaves the service check unknown.
/// Why:
///  The gate without a key dependency is correct only if the manager confirms the loader is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(serviceUnitLine(encryptedCheckout, unavailableBus)).toContain("unknown");
/// ```
#[test]
fn an_unreadable_key_service_lookup_does_not_claim_the_unit_is_absent() {
    let scripted = AScriptedPool::a_healthy_machine().answering(
        CHECKOUT_DATASET,
        Reading::Read(DatasetBuilder::checkout().encrypted(KEY_LOADED).build()),
    );
    let (mut fixture, pool, _installed) =
        a_machine_with_the_plan("boot-setup-key-manager-unreadable", scripted, None);
    let failure = "the fixture could not read the manager";
    fixture.places.key_units =
        super::super::the_route_places::KeyUnitFiles::Fixture(Err(String::from(failure)));
    let line = the_service_unit_line(&fixture, &pool);
    assert!(line.starts_with("zfs: service-unit: unknown: "), "{line}");
    assert!(line.contains(failure), "{line}");
}

/// What:
///  A machine whose checkout dataset is not encrypted has no key-loading unit.
///  Its pass says so rather than naming a unit from another machine.
/// Why:
///  A gate naming a unit no boot installs stays inactive with no journal line at all.
///  A line that invented one would report a gate that never runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(line).toContain('has no key-loading unit');
/// ```
#[test]
fn a_machine_with_no_key_loading_unit_says_so() {
    let (fixture, pool, _installed): (TheFixturesReaders, AScriptedPool, Vec<TheInstalledFile>) =
        a_machine_with_the_plan(
            "boot-setup-no-key-unit",
            a_pool_whose_checkout_says_encryption_is_off(),
            None,
        );
    let line: String = the_service_unit_line(&fixture, &pool);
    assert!(line.starts_with("zfs: service-unit: pass: "), "{line}");
    assert!(line.contains("has no key-loading unit"), "{line}");
}

/// What:
///  A reply that names neither `encryption` nor `encryptionroot` reads as a machine with no key-loading unit.
/// Why:
///  that is the reply OpenZFS gives an unencrypted dataset,
///  which the guest of this round showed:
///  its `key` line counted the two datasets as encrypted because neither property was there at all.
///  A read that treated that shape as unproved would answer unknown on every machine that encrypts nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = DatasetBuilder.checkout().build();
/// facts.encryption = { kind: 'absent' }; facts.encryptionRoot = { kind: 'absent' };
/// expect(line).toContain('has no key-loading unit');
/// ```
#[test]
fn a_reply_that_names_no_encryption_root_reads_as_no_key_unit() {
    // What:     the checkout dataset's facts as an unencrypted pool answers them, with both properties absent.
    // Why:      The fixture's own builder states `off` as text, and this control states the reply the kernel really gives.
    let mut facts: CloneObjectFacts = DatasetBuilder::checkout().build();
    facts.encryption = PropertyValue::Absent;
    facts.encryption_root = PropertyValue::Absent;
    let scripted: AScriptedPool =
        AScriptedPool::a_healthy_machine().answering(CHECKOUT_DATASET, Reading::Read(facts));
    let (fixture, pool, _installed): (TheFixturesReaders, AScriptedPool, Vec<TheInstalledFile>) =
        a_machine_with_the_plan("boot-setup-no-encryption-props", scripted, None);
    let line: String = the_service_unit_line(&fixture, &pool);
    assert!(line.starts_with("zfs: service-unit: pass: "), "{line}");
    assert!(line.contains("has no key-loading unit"), "{line}");
}

/// What:
///  A reply that names a cipher and no encryption root leaves the line unknown rather than a pass.
/// Why:
///  a dataset the kernel says is encrypted whose root cannot be named is a gate nobody can check,
///  and a pass there would report a boot the machine might not reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = DatasetBuilder.checkout().encrypted(0).build();
/// facts.encryptionRoot = { kind: 'absent' };
/// expect(line).toContain('zfs: service-unit: unknown: ');
/// ```
#[test]
fn an_encrypted_reply_without_a_root_stays_unknown() {
    // What:     the checkout dataset's facts with a cipher and no encryption root.
    // Why:      The builder's `encrypted` writes both the cipher and the root, so the root is taken away here.
    let mut facts: CloneObjectFacts = DatasetBuilder::checkout().encrypted(0).build();
    facts.encryption_root = PropertyValue::Absent;
    let scripted: AScriptedPool =
        AScriptedPool::a_healthy_machine().answering(CHECKOUT_DATASET, Reading::Read(facts));
    let (fixture, pool, _installed): (TheFixturesReaders, AScriptedPool, Vec<TheInstalledFile>) =
        a_machine_with_the_plan("boot-setup-cipher-without-root", scripted, None);
    let line: String = the_service_unit_line(&fixture, &pool);
    assert!(line.starts_with("zfs: service-unit: unknown: "), "{line}");
    assert!(line.contains("is encrypted with"), "{line}");
}

/// What:
///  A dataset mounted directly under the checkout and left `canmount=noauto` is counted and passes.
/// Why:
///  The inventory finds a dataset whose mountpoint lies inside the checkout at any depth.
///  A direct child is the shallowest one a mount can have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountpoint = `${fixture.checkout}/output`;
/// expect(line).toContain('1 dataset(s) under the checkout');
/// ```
#[test]
fn a_dataset_under_the_checkout_set_noauto_passes() {
    let (fixture, mut pool, _installed): (
        TheFixturesReaders,
        AScriptedPool,
        Vec<TheInstalledFile>,
    ) = a_machine_with_the_plan(
        "boot-setup-nested-noauto",
        a_pool_whose_checkout_is_not_encrypted(),
        None,
    );
    // What:     the mountpoint of the dataset this control hangs directly under the fixture's checkout.
    // Why:      The mountpoint is what the inventory judges, so it must name a path inside the checkout this gather's layout names.
    let mountpoint: String = fixture.checkout.join("output").display().to_string();
    pool = pool
        .answering_children(POOL, Ok(vec![String::from(A_DATASET_UNDER_THE_CHECKOUT)]))
        .answering(
            A_DATASET_UNDER_THE_CHECKOUT,
            Reading::Read(
                DatasetBuilder::healthy(A_DATASET_UNDER_THE_CHECKOUT, mountpoint.as_str())
                    .canmount(CANMOUNT_NOAUTO)
                    .build(),
            ),
        );
    let line: String = the_service_unit_line(&fixture, &pool);
    assert!(line.starts_with("zfs: service-unit: pass: "), "{line}");
    assert!(line.contains("1 dataset(s) under the checkout"), "{line}");
}

/// What:
///  A dataset under the checkout left `canmount=on` is a finding.
///  The finding names the command the owner's answer V4 decided.
/// Why:
///  `zfs mount -a` mounts that dataset before the gate proved the checkout.
///  A person must therefore read the dataset's name and the one command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(line).toContain('correction: `sudo zfs set canmount=noauto zpcachyos/nosnap/vm-builder-output`');
/// ```
#[test]
fn a_dataset_under_the_checkout_left_canmount_on_is_a_finding() {
    let (fixture, mut pool, _installed): (
        TheFixturesReaders,
        AScriptedPool,
        Vec<TheInstalledFile>,
    ) = a_machine_with_the_plan(
        "boot-setup-nested-on",
        a_pool_whose_checkout_is_not_encrypted(),
        None,
    );
    // What:     the mountpoint of the dataset, four components under the checkout, which is the shape the design names.
    // Why:      The inventory must find a dataset at any depth, and this is the depth this machine's own route had.
    let mountpoint: String = fixture
        .checkout
        .join("package/vm-builder/cli/output")
        .display()
        .to_string();
    pool = pool
        .answering_children(POOL, Ok(vec![String::from(A_DATASET_UNDER_THE_CHECKOUT)]))
        .answering(
            A_DATASET_UNDER_THE_CHECKOUT,
            Reading::Read(
                DatasetBuilder::healthy(A_DATASET_UNDER_THE_CHECKOUT, mountpoint.as_str())
                    .canmount(CANMOUNT_ON)
                    .build(),
            ),
        );
    let line: String = the_service_unit_line(&fixture, &pool);
    assert!(line.starts_with("zfs: service-unit: finding: "), "{line}");
    assert!(line.contains("is `canmount=on`"), "{line}");
    assert!(
        line.contains(
            format!("correction: `sudo zfs set canmount=noauto {A_DATASET_UNDER_THE_CHECKOUT}`")
                .as_str()
        ),
        "{line}"
    );
}
