//! What:
//!  Exercise the pool walk,
//!  the Sanoid file read and the store lookup in the same report,
//!  using only a fixture's files and scripted devices.
//! Why:
//!  A comparison of hand-built coverage facts cannot catch the gather skipping the file,
//!  dropping a marker or guessing the store's holder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const machine = snapshotMachine();
//! expect(machine.read().outcome.kind).toBe('pass');
//! ```

/// The reader under test and the configured path relative to home.
use super::{
    store_path_text,
    the_sanoid_coverage_read_with,
};
/// A fixture's pool responses.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::a_scripted_pool_for_each_control::AScriptedPool;
/// This control's own files and directories.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::one_fixtures_places_and_readers::{
    TheFixturesReaders,
    make_folder,
    write_file,
};
/// The walk used by the report.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_datasets_read::the_pool_inventory;
/// The visible mount table the store lookup reads.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MountFacts,
    parse_mount_table,
};
/// The expected verdict for named checks.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::CheckOutcome;
/// Dataset properties in the kernel's reply shape.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_datasets::{
    DatasetBuilder,
    add_number_property,
    add_property,
};
/// One mount row from the same fixture builder as the checkout.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_mounts_and_staging_folder::mount_row;
/// The names of the checkout and the pool the walk starts at.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::{
    CHECKOUT_DATASET,
    POOL,
};
/// The boot setting that must survive an unreadable snapshot marker.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_limits::CANMOUNT_OFF;
/// An operating system path can hold a name that is not text.
use std::os::unix::ffi::OsStrExt;
/// The outcome and the correction lines the person sees.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::sanoid_report::SanoidReport;
/// One scripted reply.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
/// The snapshot marker an exclusion must carry.
use crate::the_doctor_report_of_your_setup::what_the_coverage_check_compares_and_the_corrections_it_writes::coverage_words::{
    AUTO_SNAPSHOT_OFF,
    AUTO_SNAPSHOT_PROPERTY,
};
/// The project's sections,
/// including all the exclusion names.
use crate::the_doctor_report_of_your_setup::what_the_coverage_check_compares_and_the_corrections_it_writes::{
    ExclusionMount,
    RECURSIVE_ROOT,
    decided_coverage,
    generated_text,
};
/// The properties carried by the raw pool response.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::{CloneObjectFacts, PropertyValue};
/// A fixture makes its own store and a link to it.
use std::path::PathBuf;
/// The writer of executable fixture stand-ins.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
/// The borrowed operating-system text the question takes.
use std::ffi::OsStr;

/// What:
///  One checkout,
///  a separate home dataset with a store and the pool replies the report's walk needs.
/// Why:
///  A control can change one of the file,
///  mount and pool answers without changing anything a concurrent report reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SnapshotMachine = { fixture; pool; store; mounts };
/// ```
struct SnapshotMachine {
    /// The fixture owns all paths the report can read.
    fixture: TheFixturesReaders,
    /// The pool replies include the snapshot markers.
    pool: AScriptedPool,
    /// The actual store inside the fixture.
    store: PathBuf,
    /// The mount visible from this caller.
    mounts: Vec<MountFacts>,
    /// The stand-in chromapm that answers the package store question.
    bin: PathBuf,
}

impl SnapshotMachine {
    /// What:
    ///  Make one machine with every section and marker the decision names.
    /// Why:
    ///  A real directory and its own mount table keep the positive control
    ///  sensitive to a missed file read or a wrong store lookup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const machine = SnapshotMachine.made('coverage');
    /// ```
    fn made(label: &str) -> Self {
        let fixture: TheFixturesReaders = TheFixturesReaders::made(label);
        let home = fixture
            .places
            .home
            .as_ref()
            .expect("the fixture has a home");
        // What:     a made-up store folder inside the fixture home, with a space in its name so the answer's percent-encoding is read.
        // Why:      The doctor must take this folder from chromapm and not from a path spelled in the wrapper.
        let store: PathBuf = home.join("fixture store");
        make_folder(&store);
        // What:     the stand-in chromapm in its own folder beside the fixture checkout.
        // Why:      The control hands its search path in, so no process environment changes.
        let root: PathBuf = fixture
            .checkout
            .parent()
            .expect("the fixture checkout has a root")
            .to_path_buf();
        let bin: PathBuf = root.join("chromapm-bin");
        make_folder(&bin);
        // What:     a stand-in that records its arguments and prints the made-up answer built like `render_cache_folders`.
        // Why:      It is a stand-in for this control, and no claim about a real chromapm rests on it.
        const STAND_IN: &str = "#!/bin/sh\n: > \"$(dirname \"$0\")/args\"\nfor arg in \"$@\"; do printf '%s\\n' \"$arg\" >> \"$(dirname \"$0\")/args\"; done\nexec cat \"$(dirname \"$0\")/answer\"\n";
        executable(bin.join("chromapm").as_path(), STAND_IN.as_bytes());
        write_file(
            bin.join("answer").as_path(),
            answer_with_store(store.as_path()).as_str(),
        );
        let path: &str = home.to_str().expect("the fixture home is text");
        let row: String = mount_row(1, 0, "/", path, "zfs", RECURSIVE_ROOT, "");
        let mounts: Vec<MountFacts> = parse_mount_table(row.as_bytes());
        let mut pool = AScriptedPool::a_healthy_machine().answering(
            RECURSIVE_ROOT,
            Reading::Read(DatasetBuilder::healthy(RECURSIVE_ROOT, path).build()),
        );
        let mut names: Vec<String> = vec![String::from(RECURSIVE_ROOT)];
        let decision = decided_coverage();
        write_file(&fixture.places.sanoid, &generated_text(&decision));
        for exclusion in decision.exclusions {
            let name: &str = exclusion.dataset.as_str();
            let mountpoint: PathBuf = match exclusion.mount {
                ExclusionMount::Path => home.join(name),
                ExclusionMount::Unmounted => PathBuf::from("none"),
            };
            let mut facts: CloneObjectFacts = DatasetBuilder::healthy(
                name,
                mountpoint.to_str().expect("the fixture path is text"),
            )
            .build();
            add_property(
                &mut facts.properties,
                AUTO_SNAPSHOT_PROPERTY,
                name,
                AUTO_SNAPSHOT_OFF,
            );
            pool = pool.answering(name, Reading::Read(facts));
            names.push(String::from(name));
        }
        return SnapshotMachine {
            fixture,
            pool: pool.answering_children(POOL, Ok(names)),
            store,
            mounts,
            bin,
        };
    }

    /// What:
    ///  Read the machine through the same walk and comparison as the gather.
    /// Why:
    ///  An unreadable pool stays unreadable all the way to the printed result.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const report = machine.read();
    /// ```
    fn read(&self) -> SanoidReport {
        return self.read_with_search_path(Some(self.bin.as_os_str()));
    }

    /// What:
    ///  Read the machine through the same walk with an explicit chromapm search path.
    /// Why:
    ///  A control can remove or replace the stand-in without changing the process environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const report = machine.readWithSearchPath(bin);
    /// ```
    fn read_with_search_path(
        &self,
        search_path: Option<&OsStr>,
    ) -> SanoidReport {
        let tree = the_pool_inventory(&self.pool, &self.fixture.checkout, CHECKOUT_DATASET)
            .and_then(|inventory| return inventory.tree);
        // What:     the fixture's checkout is where the question runs, and the fixture's own folder is its start directory.
        // Why:      A control hands both in, so it neither reads nor changes this process's directory.
        let start_directory: Result<PathBuf, String> = Ok(self.fixture.checkout.clone());
        return the_sanoid_coverage_read_with(
            &self.fixture.places,
            self.fixture.checkout.as_path(),
            &self.mounts,
            tree,
            search_path,
            &start_directory,
        );
    }

    /// What:
    ///  Require an unknown naming the failed measurement,
    ///  with no correction.
    /// Why:
    ///  A correction based on a guessed holder can tell a person to change the wrong dataset.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// machine.expectUnknown('mount table');
    /// ```
    fn expect_unknown(
        &self,
        words: &str,
    ) {
        let report: SanoidReport = self.read();
        let CheckOutcome::Unknown {
            reason,
        } = report.outcome
        else {
            panic!(
                "expected an unknown about {words}, got {:?}",
                report.outcome
            );
        };
        assert!(reason.contains(words), "{reason}");
        assert!(report.lines.is_empty(), "{:?}", report.lines);
    }
}

/// What:
///  Percent-encode a path the way `render_cache_folders` of chromapm builds its answer line.
/// Why:
///  The stand-in answer keeps the producer's shape,
///  so the doctor's decoder is exercised.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encoded = percentEncodePath(path);
/// ```
fn percent_encoded_path(path: &std::path::Path) -> String {
    let mut encoded: String = String::new();
    for byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(byte) {
            encoded.push(char::from(*byte));
        } else {
            encoded.push_str(format!("%{:02X}", byte).as_str());
        }
    }
    return encoded;
}

/// What:
///  A made-up `cache-folders` answer naming other folders and the fixture store.
/// Why:
///  Only the line whose kind is `store` names the folder whose snapshot coverage the doctor checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = `uv\tcache\t/fixture/uv-cache\npnpm\tstore\t${encoded}\n`;
/// ```
fn answer_with_store(store: &std::path::Path) -> String {
    return format!(
        "uv\tcache\t/fixture/uv-cache\ncargo\tbuild\t/fixture/cargo-build\npnpm\tstore\t{}\n",
        percent_encoded_path(store)
    );
}

/// What:
///  The reason of an unknown answer,
///  or a panic with the answer that was not unknown.
/// Why:
///  Every missing answer leaves the store coverage out in one unknown line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = unknownReason(report);
/// ```
fn unknown_reason(report: SanoidReport) -> String {
    let CheckOutcome::Unknown {
        reason,
    } = report.outcome
    else {
        panic!("expected an unknown, got {:?}", report.outcome);
    };
    assert!(report.lines.is_empty(), "{:?}", report.lines);
    return reason;
}

/// What:
///  The doctor takes the store folder from chromapm's answer and passes the checkout folder.
/// Why:
///  No store path is spelled in the wrapper,
///  and the stand-in answer's made-up path reaches the comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(machine.read().outcome.detail).toContain(machine.store);
/// expect(askedArgs).toEqual(['cache-folders', '--folder', machine.fixture.checkout]);
/// ```
#[test]
fn the_store_path_comes_from_chromapm_cache_folders() {
    let machine = SnapshotMachine::made("coverage-chromapm-answer");
    let report = machine.read();
    let CheckOutcome::Pass {
        detail,
    } = report.outcome
    else {
        panic!("the made-up answer must let the check pass: {report:?}");
    };
    assert!(
        detail.contains(machine.store.to_str().expect("a text path")),
        "{detail}"
    );
    let asked: String = std::fs::read_to_string(machine.bin.join("args"))
        .expect("the stand-in recorded its arguments");
    let arguments: Vec<&str> = asked.lines().collect();
    assert_eq!(
        arguments,
        vec![
            "cache-folders",
            "--folder",
            machine
                .fixture
                .checkout
                .to_str()
                .expect("the fixture checkout is text")
        ]
    );
}

/// What:
///  With no chromapm in reach the store coverage is left out in one line naming chromapm.
/// Why:
///  The other checks still run when the program that answers the store question is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(unknownReason(machine.readWithSearchPath(emptyBin))).toContain('chromapm');
/// ```
#[test]
fn an_absent_chromapm_leaves_the_store_coverage_out_in_one_line() {
    let machine = SnapshotMachine::made("coverage-chromapm-absent");
    let empty: PathBuf = machine.fixture.checkout.join("empty-bin");
    make_folder(&empty);
    let reason: String = unknown_reason(machine.read_with_search_path(Some(empty.as_os_str())));
    assert!(!reason.contains('\n'), "{reason}");
    assert!(reason.contains("chromapm"), "{reason}");
}

/// What:
///  An old chromapm that does not know `cache-folders` leaves the coverage out in one line.
/// Why:
///  Its clap parser refuses the unknown subcommand with status 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(unknownReason(machine.read())).toContain('too old');
/// ```
#[test]
fn an_old_chromapm_leaves_the_store_coverage_out_in_one_line() {
    let machine = SnapshotMachine::made("coverage-chromapm-old");
    executable(
        machine.bin.join("chromapm").as_path(),
        b"#!/bin/sh\necho \"error: unrecognized subcommand 'cache-folders'\" >&2\nexit 2\n",
    );
    let reason: String = unknown_reason(machine.read());
    assert!(!reason.contains('\n'), "{reason}");
    assert!(reason.contains("too old"), "{reason}");
}

/// What:
///  A failing chromapm leaves the coverage out in one line naming its reason.
/// Why:
///  The person reads chromapm's own refusal and the doctor keeps its other checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = unknownReason(machine.read());
/// expect(reason).toContain('chromapm cache-folders:');
/// ```
#[test]
fn a_failing_chromapm_leaves_the_store_coverage_out_in_one_line() {
    let machine = SnapshotMachine::made("coverage-chromapm-error");
    executable(
        machine.bin.join("chromapm").as_path(),
        b"#!/bin/sh\necho 'chromapm cache-folders: cannot read the workspace file /x: No such file or directory' >&2\nexit 1\n",
    );
    let reason: String = unknown_reason(machine.read());
    assert!(!reason.contains('\n'), "{reason}");
    assert!(reason.contains("chromapm cache-folders:"), "{reason}");
    assert!(
        reason.contains("cannot read the workspace file"),
        "{reason}"
    );
}

/// What:
///  A malformed,
///  empty-store,
///  two-store or bad-percent answer leaves the coverage out in one line.
/// Why:
///  A broken answer must not be read as a store placement the doctor did not prove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const answer of brokenAnswers) expect(unknownReason(machine.read())).toContain('cache-folders');
/// ```
#[test]
fn a_broken_answer_leaves_the_store_coverage_out_in_one_line() {
    let machine = SnapshotMachine::made("coverage-chromapm-broken");
    let answer: PathBuf = machine.bin.join("answer");
    for broken in [
        "pnpm\tstore\n",
        "uv\tcache\t/fixture/uv-cache\n",
        "pnpm\tstore\t/fixture/one\npnpm\tstore\t/fixture/two\n",
        "pnpm\tstore\t/fixture/bad%2\n",
        "pnpm\tstore\t/fixture/bad%2G\n",
    ] {
        write_file(answer.as_path(), broken);
        let reason: String = unknown_reason(machine.read());
        assert!(!reason.contains('\n'), "{reason}");
        assert!(reason.contains("cache-folders"), "{reason}");
    }
}

/// What:
///  Exercise a healthy machine and remove the very sections it read.
/// Why:
///  The transition proves the comparison uses the file and reports the correction for this path without writing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(machine.read().outcome.kind).toBe('pass');
/// machine.writeConfig('');
/// expect(machine.read().outcome.kind).toBe('finding');
/// ```
#[test]
fn the_sanoid_file_and_pool_change_the_report_and_leave_the_file_alone() {
    let machine = SnapshotMachine::made("coverage-configuration");
    let report = machine.read();
    let CheckOutcome::Pass {
        detail,
    } = report.outcome
    else {
        panic!("the decided tree and configuration must pass: {report:?}");
    };
    assert!(detail.contains(RECURSIVE_ROOT), "{detail}");
    assert!(
        detail.contains(machine.store.to_str().expect("a text path")),
        "{detail}"
    );
    let path = &machine.fixture.places.sanoid;
    write_file(path, "");
    let changed = machine.read();
    assert!(
        matches!(changed.outcome, CheckOutcome::Finding { .. }),
        "{changed:?}"
    );
    assert!(
        changed.lines.iter().any(|line| {
            return line.contains("correction:")
                && line.contains(path.to_str().expect("a text path"))
                && line.contains(RECURSIVE_ROOT);
        }),
        "{:?}",
        changed.lines
    );
    assert!(
        std::fs::read(path)
            .expect("the empty file remains")
            .is_empty()
    );
}

/// What:
///  Refuse to infer a holder from a directory prefix when the visible mount disagrees,
///  belongs to another filesystem or was never read.
/// Why:
///  A directory under home need not be part of home's snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// machine.mounts[0].source = 'other';
/// machine.expectUnknown('other');
/// ```
#[test]
fn the_sanoid_store_holder_must_agree_with_the_visible_mount() {
    let mut machine = SnapshotMachine::made("coverage-mount");
    machine.mounts[0].source = String::from("another/pool");
    machine.expect_unknown("another/pool");
    machine.mounts[0].filesystem_type = String::from("tmpfs");
    machine.expect_unknown("tmpfs");
    machine.mounts.clear();
    machine.expect_unknown("mount table");
}

/// What:
///  Resolve a linked store,
///  then lose the target and the account's home.
/// Why:
///  A name under home must not stand in for the target of a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlink(otherFolder, machine.store);
/// machine.expectUnknown('mount table');
/// ```
#[test]
fn the_sanoid_store_follows_links_and_requires_a_real_directory() {
    let mut machine = SnapshotMachine::made("coverage-link");
    let elsewhere = machine.fixture.checkout.join("relocated");
    std::fs::rename(&machine.store, &elsewhere).expect("move the fixture store");
    std::os::unix::fs::symlink(&elsewhere, &machine.store).expect("link to the fixture store");
    machine.expect_unknown("mount table");
    std::fs::remove_dir(&elsewhere).expect("leave a dangling store link");
    machine.expect_unknown("could not be resolved");
    write_file(&elsewhere, "plain file");
    machine.expect_unknown("directory");
    machine.fixture.places.home = None;
    machine.expect_unknown("home");
}

/// What:
///  A broken walk and a different pool leave no correction to apply.
/// Why:
///  The decision names just one host's datasets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// machine.failListing('listing refused');
/// machine.expectUnknown('listing refused');
/// ```
#[test]
fn the_sanoid_check_does_not_prescribe_settings_for_a_partial_or_foreign_tree() {
    let mut machine = SnapshotMachine::made("coverage-tree");
    let refused = "listing refused by the pool";
    machine.pool = machine
        .pool
        .answering_children(POOL, Err(String::from(refused)));
    machine.expect_unknown(refused);
    machine.pool = AScriptedPool::a_healthy_machine();
    machine.expect_unknown(RECURSIVE_ROOT);
}

/// What:
///  A malformed marker on the pool root leaves boot settings on a child visible.
/// Why:
///  The boot check needs every dataset even after snapshot coverage becomes unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { tree, nested } = inspectPoolWithBadMarker();
/// assert(tree.error.includes(markerName) && nested.some(setting => setting.dataset === child));
/// ```
#[test]
fn an_unreadable_snapshot_marker_keeps_the_boot_settings_of_later_datasets() {
    let mut machine = SnapshotMachine::made("coverage-marker");
    let path = machine.fixture.checkout.join("nested");
    let child = format!("{CHECKOUT_DATASET}/nested");
    let nested = DatasetBuilder::healthy(&child, path.to_str().expect("the fixture path is text"))
        .canmount(CANMOUNT_OFF)
        .build();
    machine.pool = machine
        .pool
        .answering(&child, Reading::Read(nested))
        .answering_children(RECURSIVE_ROOT, Ok(vec![child.clone()]));
    let mut numeric = DatasetBuilder::healthy(POOL, "none").build();
    add_number_property(
        &mut numeric.properties,
        AUTO_SNAPSHOT_PROPERTY,
        POOL,
        u64::from(false),
    );
    let mut malformed = DatasetBuilder::healthy(POOL, "none").build();
    malformed
        .properties
        .add_str(AUTO_SNAPSHOT_PROPERTY, AUTO_SNAPSHOT_OFF);
    for facts in [numeric, malformed] {
        machine.pool = machine.pool.answering(POOL, Reading::Read(facts));
        let inventory =
            the_pool_inventory(&machine.pool, &machine.fixture.checkout, CHECKOUT_DATASET)
                .expect("a malformed snapshot marker leaves the boot check usable");
        let [setting] = inventory.nested.as_slice() else {
            panic!("the walk missed the nested dataset {child}");
        };
        assert_eq!(setting.dataset, child);
        assert_eq!(setting.canmount, PropertyValue::Number(CANMOUNT_OFF));
        machine.expect_unknown(AUTO_SNAPSHOT_PROPERTY);
    }
}

/// What:
///  The plain file check refuses a link even when it resolves to the decided configuration.
/// Why:
///  Reading its target would report on a different file from the one the check names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// machine.linkConfigurationToOtherFile();
/// machine.expectUnknown('sanoid.conf');
/// ```
#[test]
fn a_symlink_in_place_of_the_sanoid_configuration_is_not_read() {
    let machine = SnapshotMachine::made("coverage-config-link");
    let path = &machine.fixture.places.sanoid;
    let elsewhere = path.with_extension("elsewhere");
    std::fs::rename(path, &elsewhere).expect("move the fixture configuration");
    std::os::unix::fs::symlink(&elsewhere, path).expect("link to the moved configuration");
    machine.expect_unknown("sanoid.conf");
}

/// What:
///  A resolved store path with a non-text component cannot be compared.
/// Why:
///  A replacement character must never select another dataset's mount point.
///  The path is a value here because a ZFS dataset with utf8only enabled
///  refuses to create that name before the check can read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.throws(() => storePathText(nonTextPath), /UTF-8/);
/// ```
#[test]
fn the_sanoid_comparison_never_substitutes_text_for_a_store_path() {
    let path = PathBuf::from("/fixture/store").join(std::ffi::OsStr::from_bytes(&[u8::MAX]));
    let reason = store_path_text(&path).expect_err("the comparison needs a text path");
    assert!(reason.contains("UTF-8"), "{reason}");
    assert!(reason.contains("fixture/store"), "{reason}");
}
