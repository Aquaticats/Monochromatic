//! What:
//!  Guest controls for the new origin-snapshot order when it cannot go that way
//!  or is killed on it:
//!  a root half without the request,
//!  one that refuses it and one that never answers,
//!  giving up beside a foreign clone and snapshot of the same names,
//!  a kill at each new step and the same add again,
//!  and the private path the capture records as its source.
//! Why:
//!  The new order writes a snapshot,
//!  a clone property and a capture read from a root-owned mount before the proof,
//!  so the fallback and the resume after a kill are real pool and mount operations no unit control can prove.
//!  Every arm runs only inside the throwaway ZFS guest,
//!  and every other machine prints one SKIP line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (!process.env.CLI_GIT_ZFS_ADD_GUEST) return;
//! assertGoodWorktree(await addWithOldRootHalf());
//! ```

#![cfg(target_os = "linux")]

use super::{
    Fixture,
    INSTALLED_ROOT_HALF_FOLDER,
    INSTALLED_ROOT_HALF_NAME,
    NEXT_COMMAND,
    ORIGIN_SNAPSHOT_MOUNTS_FOLDER,
    ORIGIN_SNAPSHOT_RECEIPTS_FOLDER,
    ORIGIN_SNAPSHOT_REQUEST_PROPERTY,
    POLL,
    PROOF_RETRY_BASE,
    WAIT,
    assert_ignored_node_modules_usable,
    assert_last_line_says_what_the_worktree_has,
    guest,
    output_of_the_started_child,
    spawn_owned,
    the_child_has_ended_without_reaping,
    this_boot,
    wait_for_the_capture_hold_serving_the_handler,
    wait_for_waiting_change,
    write_ignored_node_modules,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::read_capture;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountOperation,
    parse_mount_intent,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptOutcome,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::BindingRecord;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::Phase;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::cell::RefCell;
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
};
use std::rc::Rc;

/// The help text of release `0.6.1-alpha.146`,
/// copied from that release's
/// `package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/handler_mode_words.rs`
/// `usage` (it has no origin-snapshot-mount-request row).
const OLD_ROOT_HALF_HELP: &str = "usage: <file> monochromatic-git-policy-cli zfs-root <mode>
  boot-reconcile       reconcile clone mounts after boot; the boot unit's ExecStart
  start-probe          run the start probe's arms and write this boot's result
  shutdown-unmount     unmounts the mounts this boot verified: readiness withdrawn first, no durable intent changed; the gate's ExecStopPost
  holder-scan --dataset <name> [--nonce <32 hex digits>]
                       report which mount namespaces hold that clone, and every read the scan could not complete
  adopt-worktree-parent --checkout <path> --device <count> --inode <count>
                       record an administrator-identified replacement .claude/worktrees folder
  record-checkout --checkout <path> [--replace <the kernel's guid, which the refusal prints>]
                       record this checkout's path, dataset, GUID, container and pool for the route;
                       `--replace`, given the GUID the kernel shows now, replaces a record whose GUID
                       a legitimate restore changed
  mount-path-descendant --dataset <name>
                       mount one nested dataset at its own mountpoint, under the recorded checkout
  write-boot-units --checkout <path> [--print] [--replace]
                       write the route's boot and shutdown units at the paths systemd reads, or `--print`
                       the same texts and write nothing; `--replace` writes this build's text over a file
                       another writer left. It loads, enables and installs nothing: the manager's own re-read
                       of the unit files it holds, enabling the gate, and the root-owned file's install are
                       the person's acts, and this mode writes files and runs no other program
  --help               print this text
  --version            print this build's version
Every mode with a word is reached through the words `<file> monochromatic-git-policy-cli zfs-root <mode>`,
with `<file>` the root-owned file.
Plan step 19's setup installs `<file>` as /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets
and links it as history_event-mount_git_worktree_clone_datasets for ZED; no release installs it yet.
ZED starts /etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets with no argument,
and that start runs the clone-mount sweep, which has no mode word.
The modes that make requests open /dev/zfs through this repository's binding, never a CDDL library and never the zfs program.";

/// A root half at the installed path whose `--help` is release `0.6.1-alpha.146`'s,
/// restored to this build's wrapper when dropped.
struct OldRootHalf {
    wrapper: PathBuf,
}

impl Drop for OldRootHalf {
    fn drop(&mut self) {
        let link: PathBuf =
            PathBuf::from(INSTALLED_ROOT_HALF_FOLDER).join(INSTALLED_ROOT_HALF_NAME);
        let _stale: std::io::Result<()> = std::fs::remove_file(link.as_path());
        let _restored: std::io::Result<()> =
            std::os::unix::fs::symlink(&self.wrapper, link.as_path());
    }
}

/// Put the `0.6.1-alpha.146` help text at the installed root half's path.
fn root_half_without_the_request(fixture: &Fixture) -> OldRootHalf {
    let link: PathBuf = PathBuf::from(INSTALLED_ROOT_HALF_FOLDER).join(INSTALLED_ROOT_HALF_NAME);
    let _stale: std::io::Result<()> = std::fs::remove_file(link.as_path());
    let script: String =
        format!("#!/bin/sh\ncat <<'ROOTHELP'\n{OLD_ROOT_HALF_HELP}\nROOTHELP\nexit 0\n");
    std::fs::write(link.as_path(), script.as_bytes()).expect("the old root half is written");
    std::fs::set_permissions(link.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the old root half's mode");
    return OldRootHalf {
        wrapper: fixture.wrapper.clone(),
    };
}

/// File one receipt answering the add's origin snapshot mount request.
fn publish_origin_receipt(
    request: &str,
    outcome: ReceiptOutcome,
    said: Option<&str>,
) {
    let fields: Vec<&str> = request.split('|').collect();
    assert!(
        fields.len() == 9,
        "the request grammar has nine fields: {request}"
    );
    let nonce: RequestNonce =
        RequestNonce::parse(fields[1]).expect("the request's nonce is canonical");
    let dataset: DatasetGuid =
        DatasetGuid::parse(fields[3]).expect("the request's clone GUID is canonical");
    let receipts: ReceiptsFolder =
        ReceiptsFolder::at(PathBuf::from(ORIGIN_SNAPSHOT_RECEIPTS_FOLDER), 0);
    let receipt: CloneMountReceipt = CloneMountReceipt {
        dataset,
        operation: MountOperation::Mount,
        nonce,
        outcome,
        mount: None,
        failed_step: Some(String::from("test-stand-in")),
        errno: None,
        said: said.map(String::from),
        boot: this_boot(),
        time: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso_never_the_same_twice(),
    };
    receipts
        .prepare()
        .expect("the origin snapshot receipts folder is made");
    receipts
        .publish(&receipt)
        .expect("the origin snapshot receipt is filed");
}

/// Serve the clone's own mount and unmount requests without answering any origin snapshot request.
fn serve_clone_mount_step(
    fixture: &Fixture,
    name: &str,
) {
    let clone: String = fixture.clone(name);
    let slot: PathBuf = fixture.slot(name);
    if !fixture.dataset_stands(clone.as_str()) || !slot.is_dir() {
        return;
    }
    let intent: String = fixture.intent_value(clone.as_str());
    if intent.ends_with(":mount") && !fixture.mounted_at(slot.as_path()) {
        let mut mount: Command = Command::new("/usr/bin/mount");
        mount.args([
            "-t",
            "zfs",
            "-o",
            "nosuid,nodev",
            clone.as_str(),
            slot.to_str().expect("a text path"),
        ]);
        let _mounted: Output = output_of_within_bound(&mut mount, super::COMMAND_CEILING)
            .expect("the clone mount runs and answers within the arm's ceiling");
        return;
    }
    if intent.ends_with(":unmount") {
        if fixture.mounted_at(slot.as_path()) {
            let mut unmount: Command = Command::new("/usr/bin/umount");
            unmount.arg(slot.as_path());
            let unmounted: Output = output_of_within_bound(&mut unmount, super::COMMAND_CEILING)
                .expect("the clone unmount runs and answers within the arm's ceiling");
            assert!(
                unmounted.status.success(),
                "the clone at {} cannot be unmounted: {}",
                slot.display(),
                String::from_utf8_lossy(unmounted.stderr.as_slice())
            );
        }
        let parsed =
            parse_mount_intent(intent.as_str()).expect("the unmount intent is the route's own");
        let nonce: RequestNonce = parsed.nonce;
        let Some(guid) = fixture.guid_if_it_stands(clone.as_str()) else {
            return;
        };
        let dataset: DatasetGuid =
            DatasetGuid::parse(guid.as_str()).expect("the clone's GUID is canonical");
        let receipts: ReceiptsFolder =
            ReceiptsFolder::at(PathBuf::from(ORIGIN_SNAPSHOT_RECEIPTS_FOLDER), 0);
        let receipt: CloneMountReceipt = CloneMountReceipt {
            dataset,
            operation: MountOperation::Unmount,
            nonce,
            outcome: ReceiptOutcome::Done,
            mount: None,
            failed_step: None,
            errno: None,
            said: None,
            boot: this_boot(),
            time: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso_never_the_same_twice(),
        };
        receipts
            .publish(&receipt)
            .expect("the unmount receipt is filed");
    }
}

/// Run one add while serving only the clone's own requests,
/// calling `on_request` once when the origin snapshot request first appears.
fn run_add_answering_origin_with(
    fixture: &Fixture,
    name: &str,
    on_request: &mut dyn FnMut(&str),
) -> Output {
    let mut command: Command = fixture.add_command(name, None);
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let started: std::time::Instant = std::time::Instant::now();
    let mut answered: bool = false;
    while started.elapsed() < WAIT {
        if the_child_has_ended_without_reaping(&child) {
            break;
        }
        let clone: String = fixture.clone(name);
        if !answered && fixture.dataset_stands(clone.as_str()) {
            let request: String =
                fixture.zfs_value(ORIGIN_SNAPSHOT_REQUEST_PROPERTY, clone.as_str());
            if request.starts_with("v1|") {
                answered = true;
                on_request(request.as_str());
            }
        }
        serve_clone_mount_step(fixture, name);
        std::thread::sleep(POLL);
    }
    return output_of_the_started_child(child);
}

/// Require the slot to hold a filled,
/// clean worktree and answer its record.
fn assert_good_worktree(
    fixture: &Fixture,
    name: &str,
) -> BindingRecord {
    let record: BindingRecord = fixture.binding(name).expect("the add's binding");
    assert_eq!(record.phase, Phase::Filled, "the add filled its clone");
    assert!(
        fixture.slot(name).join(".git").is_file(),
        "the slot holds the worktree pointer"
    );
    assert_eq!(fixture.porcelain(name), "", "the worktree is clean");
    assert!(
        fixture.dataset_stands(fixture.clone(name).as_str()),
        "the worktree's clone stands"
    );
    assert!(
        fixture.snapshot_stands(record.origin_snapshot.as_str()),
        "the worktree's origin snapshot stands"
    );
    return record;
}

/// Assert exactly one line of the output names the fallback and says why.
fn assert_one_fallback_line(
    said: &str,
    needle: &str,
) {
    let matching: Vec<&str> = said
        .lines()
        .filter(|line| return line.contains(needle))
        .collect();
    assert_eq!(
        matching.len(),
        1,
        "the add prints exactly one line saying it went back to today's order ({needle}): {said}"
    );
}

/// No mount table row for this add's snapshot mount remains.
fn assert_no_origin_snapshot_mount(nonce: &str) {
    let table: String = std::fs::read_to_string("/proc/self/mountinfo").expect("the mount table");
    let prefix: String = format!("{ORIGIN_SNAPSHOT_MOUNTS_FOLDER}/{nonce}/");
    let left: Vec<&str> = table
        .lines()
        .filter(|line| {
            return line
                .split(' ')
                .nth(4)
                .is_some_and(|point| return point.starts_with(prefix.as_str()));
        })
        .collect();
    assert!(
        left.is_empty(),
        "no origin snapshot mount is left over: {left:?}"
    );
}

/// A root half without the origin snapshot mount request ends in today's order,
/// prints exactly one line saying so,
/// and leaves a good worktree.
#[test]
fn a_root_half_without_the_request_ends_in_todays_order_and_says_so() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("old-root-half"));
    let name: &str = "old-root-half";
    fixture.clear_the_slot(name);
    let _old = root_half_without_the_request(&fixture);
    // What: with an old root half the capture is taken before any snapshot or clone exists.
    // Why:  asking its help only after making both would make and destroy a needless snapshot and clone.
    let release: PathBuf = PathBuf::from("/root/zfs-add-old-roots-ask-release");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut command: Command = fixture.add_command(name, None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "capture")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the old-root add starts");
    let started: std::time::Instant = std::time::Instant::now();
    loop {
        let waiting: String =
            std::fs::read_to_string(release.with_extension("waiting")).unwrap_or_default();
        if !waiting.is_empty() {
            break;
        }
        assert!(
            !the_child_has_ended_without_reaping(&child),
            "the old-root add ended before its capture hold"
        );
        assert!(
            started.elapsed() < WAIT,
            "the old-root add reached its capture hold"
        );
        std::thread::sleep(POLL);
    }
    let held_record: BindingRecord = fixture.binding(name).expect("the held add's binding");
    assert!(
        !fixture.snapshot_stands(held_record.origin_snapshot.as_str()),
        "the old root half is asked before a snapshot is made"
    );
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "the old root half is asked before a clone is made"
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    let started_serving: std::time::Instant = std::time::Instant::now();
    while started_serving.elapsed() < WAIT {
        if the_child_has_ended_without_reaping(&child) {
            break;
        }
        serve_clone_mount_step(&fixture, name);
        std::thread::sleep(POLL);
    }
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add with the old root half ends in a good worktree: {said}"
    );
    assert_one_fallback_line(said.as_str(), "the older way");
    assert!(
        said.contains("does not know the origin snapshot mount request"),
        "the line says what was tried: {said}"
    );
    assert!(
        said.contains("the capture is taken before the snapshot"),
        "the line says what the older way is: {said}"
    );
    assert!(
        !said.contains("did not answer the origin snapshot mount request"),
        "the add did not wait for a root half that cannot answer: {said}"
    );
    let record: BindingRecord = assert_good_worktree(&fixture, name);
    assert_no_origin_snapshot_mount(record.nonce.as_str());
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// A root half that refuses the origin snapshot mount request sends the add back to today's order:
/// one line,
/// a good worktree,
/// and the refused attempt's clone and snapshot gone.
#[test]
fn a_root_half_that_refuses_the_request_ends_in_todays_order_and_destroys_only_its_own() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("refusing-root-half"));
    let name: &str = "refusing-root-half";
    fixture.clear_the_slot(name);
    let _ignored = write_ignored_node_modules(&fixture);
    let old_snapshot = Rc::new(RefCell::new(None));
    let old_clone = Rc::new(RefCell::new(None));
    let seen_snapshot = Rc::clone(&old_snapshot);
    let seen_clone = Rc::clone(&old_clone);
    let output: Output = run_add_answering_origin_with(&fixture, name, &mut |request| {
        let record: BindingRecord = fixture.binding(name).expect("the request left a binding");
        *seen_snapshot.borrow_mut() = record.origin_snapshot_guid;
        *seen_clone.borrow_mut() = record.clone_guid;
        publish_origin_receipt(
            request,
            ReceiptOutcome::Refused,
            Some("the test root half refuses the origin snapshot mount"),
        );
    });
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add with a refusing root half ends in a good worktree: {said}"
    );
    assert_one_fallback_line(said.as_str(), "the older way");
    assert!(
        said.contains("the root half refused the origin snapshot mount request"),
        "the line names the root half's refusal: {said}"
    );
    let record: BindingRecord = assert_good_worktree(&fixture, name);
    assert_ignored_node_modules_usable(&fixture, name, said.as_str());
    assert_ne!(
        *old_snapshot.borrow(),
        record.origin_snapshot_guid,
        "the given-up attempt's snapshot was destroyed and today's order made its own"
    );
    assert_ne!(
        *old_clone.borrow(),
        record.clone_guid,
        "the given-up attempt's clone was destroyed and today's order made its own"
    );
    assert_no_origin_snapshot_mount(record.nonce.as_str());
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// A root half that never answers finishes with Git's own checkout,
/// leaving the attempted clone and snapshot to the commit service,
/// which removes both together when nobody wrote into the clone.
#[test]
fn a_root_half_that_never_answers_finishes_with_gits_own_checkout_and_leaves_the_clone_to_the_service()
 {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("silent-root-half"));
    let name: &str = "silent-root-half";
    fixture.clear_the_slot(name);
    let _ignored = write_ignored_node_modules(&fixture);
    let old_snapshot_name = Rc::new(RefCell::new(String::new()));
    let old_clone = Rc::new(RefCell::new(None));
    let seen_snapshot_name = Rc::clone(&old_snapshot_name);
    let seen_clone = Rc::clone(&old_clone);
    let output: Output = run_add_answering_origin_with(&fixture, name, &mut |_request| {
        let record: BindingRecord = fixture.binding(name).expect("the request left a binding");
        *seen_snapshot_name.borrow_mut() = record.origin_snapshot.clone();
        *seen_clone.borrow_mut() = record.clone_guid;
    });
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add with a silent root half still gives a worktree: {said}"
    );
    assert!(
        said.contains("takes longer") && said.contains("commit service"),
        "one line says why it took longer and what is left for the service: {said}"
    );
    assert!(
        fixture.slot(name).join(".git").is_file(),
        "Git's own checkout made the worktree pointer"
    );
    assert_eq!(fixture.porcelain(name), "", "the worktree is clean");
    let snapshot_name: String = old_snapshot_name.borrow().clone();
    let clone_name: String = fixture.clone(name);
    let started: std::time::Instant = std::time::Instant::now();
    let both_stood_at_the_look: bool = loop {
        let snapshot_stands: bool = fixture.snapshot_stands(snapshot_name.as_str());
        let clone_stands: bool = fixture.dataset_stands(clone_name.as_str());
        if snapshot_stands != clone_stands {
            assert!(
                started.elapsed() < WAIT,
                "the unanswered attempt's snapshot and clone went apart: snapshot_stands={snapshot_stands} clone_stands={clone_stands}"
            );
            std::thread::sleep(POLL);
            continue;
        }
        if !snapshot_stands {
            println!(
                "SILENT-ROOT-HALF snapshot_stands={snapshot_stands} clone_stands={clone_stands} stderr={said}"
            );
            break false;
        }
        // What: the clone's own guid, read while it still answers; the commit service may destroy it at any moment.
        // Why:  a clone that went between the listing and this read is the commit service's ending, which the test accepts once the snapshot goes too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = zfsGetGuid(clone);
        // if (!answer.ok) continue;
        // ```
        let guid_output: Output =
            fixture.zfs(&["get", "-H", "-o", "value", "guid", clone_name.as_str()]);
        if !guid_output.status.success() {
            assert!(
                started.elapsed() < WAIT,
                "the unanswered attempt's snapshot and clone stay together or the commit service removes both: snapshot_stands={snapshot_stands} clone_stands={clone_stands} guid_refusal={}",
                String::from_utf8_lossy(guid_output.stderr.as_slice())
            );
            std::thread::sleep(POLL);
            continue;
        }
        let live_guid: String = String::from_utf8_lossy(guid_output.stdout.as_slice())
            .trim()
            .to_string();
        println!(
            "SILENT-ROOT-HALF snapshot_stands={snapshot_stands} clone_stands={clone_stands} stderr={said}"
        );
        assert_eq!(
            Some(live_guid),
            old_clone
                .borrow()
                .map(|guid| return guid.file_name().to_string()),
            "the clone that stands is the unanswered attempt's own"
        );
        break true;
    };
    assert!(
        said.contains("commit service"),
        "the add says the attempt is left to the commit service: {said}"
    );
    assert_ignored_node_modules_usable(&fixture, name, said.as_str());
    assert_last_line_says_what_the_worktree_has(said.as_str());
    if both_stood_at_the_look {
        assert!(
            said.contains("asked the commit service to look through"),
            "the attempt still standing is one the commit service was asked to look through: {said}"
        );
    }
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// Giving up beside a foreign clone and snapshot of the same names destroys neither,
/// leaves both standing with their own identities,
/// and says so.
#[test]
fn giving_up_keeps_a_foreign_clone_and_snapshot_of_the_same_names_and_says_so() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("foreign-identity"));
    let name: &str = "foreign-identity";
    fixture.clear_the_slot(name);
    let foreign = Rc::new(RefCell::new((
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    )));
    let seen = Rc::clone(&foreign);
    let output: Output = run_add_answering_origin_with(&fixture, name, &mut |request| {
        let record: BindingRecord = fixture.binding(name).expect("the request left a binding");
        let clone: String = fixture.clone(name);
        fixture.zfs_ok(&["destroy", clone.as_str()]);
        fixture.zfs_ok(&["destroy", record.origin_snapshot.as_str()]);
        fixture.zfs_ok(&["snapshot", record.origin_snapshot.as_str()]);
        fixture.zfs_ok(&["clone", record.origin_snapshot.as_str(), clone.as_str()]);
        let snapshot_guid: String = fixture.zfs_value("guid", record.origin_snapshot.as_str());
        let snapshot_txg: String = fixture.zfs_value("createtxg", record.origin_snapshot.as_str());
        let clone_guid: String = fixture.zfs_value("guid", clone.as_str());
        let clone_txg: String = fixture.zfs_value("createtxg", clone.as_str());
        *seen.borrow_mut() = (snapshot_guid, snapshot_txg, clone_guid, clone_txg);
        publish_origin_receipt(
            request,
            ReceiptOutcome::Refused,
            Some("the test root half refuses the origin snapshot mount"),
        );
    });
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        !output.status.success(),
        "the add refuses to destroy a foreign clone or snapshot: {said}"
    );
    assert!(
        said.contains("answers GUID") && said.contains("so nothing destroys it"),
        "the add says the live object has another identity and stays: {said}"
    );
    let record: BindingRecord = fixture
        .binding(name)
        .expect("the record stands after the refusal");
    let (snapshot_guid, snapshot_txg, clone_guid, clone_txg) = foreign.borrow().clone();
    assert!(
        fixture.snapshot_stands(record.origin_snapshot.as_str()),
        "the foreign snapshot of the same name stays"
    );
    assert!(
        fixture.dataset_stands(fixture.clone(name).as_str()),
        "the foreign clone of the same name stays"
    );
    assert_eq!(
        fixture.zfs_value("guid", record.origin_snapshot.as_str()),
        snapshot_guid,
        "the foreign snapshot keeps its GUID"
    );
    assert_eq!(
        fixture.zfs_value("createtxg", record.origin_snapshot.as_str()),
        snapshot_txg,
        "the foreign snapshot keeps its creation transaction"
    );
    assert_eq!(
        fixture.zfs_value("guid", fixture.clone(name).as_str()),
        clone_guid,
        "the foreign clone keeps its GUID"
    );
    assert_eq!(
        fixture.zfs_value("createtxg", fixture.clone(name).as_str()),
        clone_txg,
        "the foreign clone keeps its creation transaction"
    );
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// A resumed add at phase mounted without its capture refuses and keeps the worktree's file.
#[test]
fn a_resumed_add_without_a_capture_refuses_and_keeps_the_worktree_file() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("mounted-no-capture"));
    let name: &str = "mounted-no-capture";
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let mut command: Command = fixture.add_command(name, Some("capture-removed"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the switch killed the add after the exchange removed its capture"
    );
    let slot: PathBuf = fixture.slot(name);
    let written: PathBuf = slot.join("kept-work.txt");
    std::fs::write(written.as_path(), b"written after the exchange\n").expect("work file");
    let mut unmount_command: Command = Command::new("/usr/bin/umount");
    unmount_command.arg(slot.as_path());
    let unmount: Output = output_of_within_bound(&mut unmount_command, super::COMMAND_CEILING)
        .expect("the clone unmount runs and answers within the arm's ceiling");
    assert!(
        unmount.status.success(),
        "the clone is unmounted before the resumed add: {}",
        String::from_utf8_lossy(unmount.stderr.as_slice())
    );
    let _old = root_half_without_the_request(&fixture);
    let resumed: Output = fixture.run_add_while_nothing_mounts(name);
    let said: String = String::from_utf8_lossy(resumed.stderr.as_slice()).into_owned();
    assert!(
        !resumed.status.success(),
        "the resumed add refuses instead of destroying the exchanged clone: {said}"
    );
    assert!(
        said.contains("already whole") && said.contains("mount --types zfs"),
        "the refusal says that the worktree is whole and how to reach it again: {said}"
    );
    // The add left the clone unmounted, so the control mounts it before it reads the person's file.
    super::claims_and_kept::mount_the_clone(&fixture, slot.as_path(), fixture.clone(name).as_str());
    assert_eq!(
        std::fs::read(written.as_path()).expect("the work file stays"),
        b"written after the exchange\n",
        "the resumed add destroyed no file the person wrote"
    );
    assert!(
        fixture.dataset_stands(fixture.clone(name).as_str()),
        "the exchanged clone still stands"
    );
    let _ = std::fs::remove_file(written.as_path());
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// A capture refused from the snapshot goes today's way and reads the live checkout after it is mended.
#[test]
fn a_capture_refused_from_the_snapshot_takes_todays_order_after_the_file_is_mended() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("capture-refused-mended"));
    let name: &str = "capture-refused-mended";
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let release: PathBuf = PathBuf::from("/root/zfs-add-capture-refused-release");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut command: Command = fixture.add_command(name, None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "before-snapshot")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let _held: String =
        wait_for_the_capture_hold_serving_the_handler(&fixture, &child, release.as_path());
    let tracked: PathBuf = fixture.root.join(super::PROOF_RETRY_FILE);
    std::fs::remove_file(tracked.as_path())
        .expect("the tracked file is removed to become a folder");
    std::fs::create_dir(tracked.as_path()).expect("a folder stands where the tracked file was");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let first: Output = output_of_the_started_child(child);
    assert!(
        !first.status.success(),
        "the capture from the broken snapshot refuses: {}",
        String::from_utf8_lossy(first.stderr.as_slice())
    );
    std::fs::remove_dir(tracked.as_path()).expect("the folder goes for the mended file");
    std::fs::write(tracked.as_path(), PROOF_RETRY_BASE).expect("the tracked file is mended");
    std::fs::set_permissions(tracked.as_path(), std::fs::Permissions::from_mode(0o644))
        .expect("the mended file's mode");
    let resumed: Output = fixture.run_add_with_the_real_handler(name);
    let said: String = String::from_utf8_lossy(resumed.stderr.as_slice()).into_owned();
    assert!(
        resumed.status.success(),
        "after mending, the add takes today's order and ends in a good worktree: {said}"
    );
    let _record: BindingRecord = assert_good_worktree(&fixture, name);
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// A kill at each new step followed by the same add ends in a good worktree,
/// and after the worktree is removed no mount,
/// clone or snapshot is left over.
#[test]
fn a_kill_at_each_new_step_then_the_same_add_leaves_a_good_worktree_and_no_leftover() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let restore = fixture.shared_restore(None);
    fixture.prepare_the_real_handler();
    let steps: [&str; 10] = [
        "snapshot",
        "snapshot-taken",
        "clone-made",
        "clone",
        "clone-inventory",
        "origin-snapshot-mount-request",
        "origin-snapshot-mounted",
        "capture-half-written",
        "origin-snapshot-unmount-request",
        "proof",
    ];
    for step in steps {
        let name: String = format!("kill-new-{step}");
        restore.watch(name.as_str());
        fixture.clear_the_slot(name.as_str());
        let mut command: Command = fixture.add_command(name.as_str(), Some(step));
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        fixture.serve_the_real_handler_until_end_at_stop(&child, name.as_str(), step);
        let killed: Output = output_of_the_started_child(child);
        assert_eq!(
            killed.status.signal(),
            Some(libc::SIGKILL),
            "the switch killed the add at {step}: {}",
            String::from_utf8_lossy(killed.stderr.as_slice())
        );
        let resumed: Output = fixture.run_add_with_the_real_handler(name.as_str());
        let said: String = String::from_utf8_lossy(resumed.stderr.as_slice()).into_owned();
        assert!(
            resumed.status.success(),
            "the same add after the {step} kill ends in a good worktree: {said}"
        );
        let record: BindingRecord = assert_good_worktree(&fixture, name.as_str());
        // What: serve the next event-driven sweep, which takes away any snapshot mount the add left until then.
        // Why:  the mount may stand only until that sweep, and no mount may remain when the worktree is removed later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fixture.runTheRealHandler();
        // assertNoOriginSnapshotMount(record.nonce);
        // ```
        fixture.run_the_real_handler();
        assert_no_origin_snapshot_mount(record.nonce.as_str());
        fixture.clear_the_slot(name.as_str());
        assert!(
            !fixture.dataset_stands(fixture.clone(name.as_str()).as_str()),
            "no clone is left over after the {step} arm"
        );
        assert!(
            !fixture.snapshot_stands(record.origin_snapshot.as_str()),
            "no origin snapshot is left over after the {step} arm"
        );
        assert!(
            !fixture.mounted_at(fixture.slot(name.as_str()).as_path()),
            "no clone mount is left over after the {step} arm"
        );
        restore.forget();
    }
}

/// Run one add whose origin request the test root half refuses,
/// optionally stopping after `stop`,
/// and serve only the clone's own mount requests.
fn run_add_with_refused_origin(
    fixture: &Fixture,
    name: &str,
    stop: Option<&str>,
) -> Output {
    let mut command: Command = fixture.add_command(name, stop);
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let started: std::time::Instant = std::time::Instant::now();
    let mut answered: bool = false;
    while started.elapsed() < WAIT {
        if the_child_has_ended_without_reaping(&child) {
            break;
        }
        let clone: String = fixture.clone(name);
        if !answered && fixture.dataset_stands(clone.as_str()) {
            let request: String =
                fixture.zfs_value(ORIGIN_SNAPSHOT_REQUEST_PROPERTY, clone.as_str());
            if request.starts_with("v1|") {
                answered = true;
                publish_origin_receipt(
                    request.as_str(),
                    ReceiptOutcome::Refused,
                    Some("the test root half refuses the origin snapshot mount"),
                );
            }
        }
        serve_clone_mount_step(fixture, name);
        std::thread::sleep(POLL);
    }
    return output_of_the_started_child(child);
}

/// Remove one slot through the built wrapper while the real handler serves it,
/// and assert the removal adds no clone,
/// snapshot or mount left behind.
fn remove_and_assert_nothing_left(
    fixture: &Fixture,
    name: &str,
    snapshot: &str,
) {
    let mut removal: Command = fixture.remove_command(name);
    let removal_child: Child = spawn_owned(&mut removal).expect("the removal starts");
    fixture.serve_the_real_handler_until_end(&removal_child);
    let removed: Output = output_of_the_started_child(removal_child);
    let said: String = format!(
        "{}{}",
        String::from_utf8_lossy(removed.stdout.as_slice()),
        String::from_utf8_lossy(removed.stderr.as_slice())
    );
    assert!(removed.status.success(), "the removal succeeds: {said}");
    assert!(
        !fixture.snapshot_stands(snapshot),
        "no origin snapshot is left: {said}"
    );
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "no clone is left: {said}"
    );
    assert!(
        !fixture.mounted_at(fixture.slot(name).as_path()),
        "no mount is left: {said}"
    );
}

/// A snapshot destroy refused by a hold on the origin snapshot leaves a record every later command reads,
/// and after the hold is released the next add and the removal finish with nothing left.
#[test]
fn a_refused_snapshot_destroy_on_the_way_back_leaves_a_record_the_next_add_and_remove_finish() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("way-back-hold"));
    let name: &str = "way-back-hold";
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let first: Output = run_add_answering_origin_with(&fixture, name, &mut |request| {
        let record: BindingRecord = fixture.binding(name).expect("the request left a binding");
        fixture.zfs_ok(&["hold", "way-back-test", record.origin_snapshot.as_str()]);
        publish_origin_receipt(
            request,
            ReceiptOutcome::Refused,
            Some("the test root half refuses the origin snapshot mount"),
        );
    });
    let first_said: String = String::from_utf8_lossy(first.stderr.as_slice()).into_owned();
    assert!(
        !first.status.success(),
        "the held snapshot refuses its destroy: {first_said}"
    );
    let record: BindingRecord = fixture
        .binding(name)
        .expect("the paused way back wrote a record the parser reads");
    fixture.zfs_ok(&["release", "way-back-test", record.origin_snapshot.as_str()]);
    let resumed: Output = fixture.run_add_with_the_real_handler(name);
    let resumed_said: String = String::from_utf8_lossy(resumed.stderr.as_slice()).into_owned();
    assert!(
        resumed.status.success(),
        "the same add after the hold is released finishes: {resumed_said}"
    );
    let finished: BindingRecord = assert_good_worktree(&fixture, name);
    remove_and_assert_nothing_left(&fixture, name, finished.origin_snapshot.as_str());
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// A kill at each stop of the way back leaves a state the same add and the removal finish,
/// with no clone,
/// snapshot or mount left over.
#[test]
fn a_kill_at_each_way_back_stop_then_the_same_add_and_remove_leave_nothing() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let restore = fixture.shared_restore(None);
    fixture.prepare_the_real_handler();
    let steps: [&str; 4] = [
        "way-back-clone-destroyed",
        "way-back-clone-forgotten",
        "way-back-snapshot-destroyed",
        "way-back-snapshot-forgotten",
    ];
    for step in steps {
        let name: String = format!("way-back-kill-{step}");
        restore.watch(name.as_str());
        fixture.clear_the_slot(name.as_str());
        let killed: Output = run_add_with_refused_origin(&fixture, name.as_str(), Some(step));
        assert_eq!(
            killed.status.signal(),
            Some(libc::SIGKILL),
            "the switch killed the add at {step}: {}",
            String::from_utf8_lossy(killed.stderr.as_slice())
        );
        let _record: BindingRecord = fixture
            .binding(name.as_str())
            .expect("the record after the kill is one the parser reads");
        // The mark an earlier cut-off add of this slot left, which a resumed add takes away too.
        let mark: PathBuf = fixture.home().join(format!("{name}.swept"));
        std::fs::write(mark.as_path(), b"swept\n").expect("an old mark");
        let resumed: Output = fixture.run_add_with_the_real_handler(name.as_str());
        let said: String = String::from_utf8_lossy(resumed.stderr.as_slice()).into_owned();
        assert!(
            resumed.status.success(),
            "the same add after the {step} kill ends in a good worktree: {said}"
        );
        assert!(
            !mark.exists(),
            "the resumed add cleared the slot's old mark"
        );
        let finished: BindingRecord = assert_good_worktree(&fixture, name.as_str());
        remove_and_assert_nothing_left(&fixture, name.as_str(), finished.origin_snapshot.as_str());
        fixture.clear_the_slot(name.as_str());
        restore.forget();
    }
}

/// A kill at the set-aside checkout stop of the silent-root way leaves a settling record
/// whose same add finishes with Git's own checkout,
/// and the removal then succeeds.
#[test]
fn a_kill_after_the_silent_root_checkout_then_the_same_add_and_remove_finish() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("silent-kill-checkout"));
    let name: &str = "silent-kill-checkout";
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let mut command: Command = fixture.add_command(name, Some("leaving-clone-checked-out"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let started: std::time::Instant = std::time::Instant::now();
    while started.elapsed() < WAIT {
        if the_child_has_ended_without_reaping(&child) {
            break;
        }
        serve_clone_mount_step(&fixture, name);
        std::thread::sleep(POLL);
    }
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the switch killed the add after Git's checkout: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    let record: BindingRecord = fixture
        .binding(name)
        .expect("the settling record is one the parser reads");
    assert_eq!(record.phase, Phase::Settling, "the record names settling");
    let resumed: Output = fixture.run_add_with_the_real_handler(name);
    let said: String = String::from_utf8_lossy(resumed.stderr.as_slice()).into_owned();
    assert!(
        resumed.status.success(),
        "the same add after the set-aside checkout kill finishes: {said}"
    );
    assert!(
        fixture.slot(name).join(".git").is_file(),
        "Git's own checkout made the worktree pointer"
    );
    assert_eq!(fixture.porcelain(name), "", "the worktree is clean");
    assert!(
        fixture.binding(name).is_none(),
        "Git's own checkout left no clone binding"
    );
    let mut removal: Command = fixture.remove_command(name);
    let removal_child: Child = spawn_owned(&mut removal).expect("the removal starts");
    fixture.serve_the_real_handler_until_end(&removal_child);
    let removed: Output = output_of_the_started_child(removal_child);
    assert!(
        removed.status.success(),
        "the removal after the set-aside checkout finishes: {}{}",
        String::from_utf8_lossy(removed.stdout.as_slice()),
        String::from_utf8_lossy(removed.stderr.as_slice())
    );
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// The capture taken from the new order records the origin snapshot's private mount path as its source.
#[test]
fn the_capture_records_the_origin_snapshots_private_path_as_its_source() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("capture-source"));
    let name: &str = "capture-source";
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let release: PathBuf = PathBuf::from("/root/zfs-add-old-roots-capture-source-release");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut command: Command = fixture.add_command(name, None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "capture")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let _held: String =
        wait_for_the_capture_hold_serving_the_handler(&fixture, &child, release.as_path());
    let record: BindingRecord = fixture.binding(name).expect("the held add's binding");
    let capture = read_capture(fixture.home().as_path(), name)
        .expect("the capture reads")
        .expect("the capture stands while the add is held after it");
    let expected: String = PathBuf::from(ORIGIN_SNAPSHOT_MOUNTS_FOLDER)
        .join(record.nonce.as_str())
        .join("snapshot")
        .display()
        .to_string();
    assert_eq!(
        String::from_utf8(capture.source.clone()).expect("the source is text"),
        expected,
        "the capture records the snapshot's private mount path as its source"
    );
    assert_ne!(
        String::from_utf8(capture.source.clone()).expect("the source is text"),
        fixture.root.display().to_string(),
        "the capture's source is the snapshot mount and not the live checkout"
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add whose capture source was read ends in a good worktree: {said}"
    );
    let finished: BindingRecord = assert_good_worktree(&fixture, name);
    // What: serve the next event-driven sweep before removal, as real use does.
    // Why:  the add may leave its unmount request until that sweep, and a standing snapshot mount would keep the origin snapshot busy when the worktree is removed later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fixture.runTheRealHandler(); assertNoOriginSnapshotMount(finished.nonce);
    // ```
    fixture.run_the_real_handler();
    assert_no_origin_snapshot_mount(finished.nonce.as_str());
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// Removing a worktree after an add that read its facts from the snapshot leaves no snapshot mount holding the origin snapshot busy.
#[test]
fn a_worktree_removed_after_the_add_destroys_its_origin_snapshot_with_no_mount_holding_it_busy() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("removal-after-snapshot-facts"));
    let name: &str = "removal-after-snapshot-facts";
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let mut command: Command = fixture.add_command(name, None);
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add that read its facts from the snapshot ended in a good worktree: {said}"
    );
    let record: BindingRecord = assert_good_worktree(&fixture, name);
    // What: serve the next sweep so any snapshot mount the add left until then is taken away before removal.
    // Why:  a mount of the origin snapshot would make the removal's destroy of that snapshot fail busy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fixture.runTheRealHandler(); assertNoOriginSnapshotMount(record.nonce);
    // ```
    fixture.run_the_real_handler();
    assert_no_origin_snapshot_mount(record.nonce.as_str());
    let mut removal: Command = fixture.remove_command(name);
    let removal_child: Child = spawn_owned(&mut removal).expect("the removal starts");
    fixture.serve_the_real_handler_until_end(&removal_child);
    let removed: Output = output_of_the_started_child(removal_child);
    let removed_said: String = format!(
        "{}{}",
        String::from_utf8_lossy(removed.stdout.as_slice()),
        String::from_utf8_lossy(removed.stderr.as_slice())
    );
    assert!(
        removed.status.success(),
        "the worktree removal after the snapshot-facts add succeeds: {removed_said}"
    );
    assert!(
        !fixture.snapshot_stands(record.origin_snapshot.as_str()),
        "the removal destroyed the origin snapshot without a mount holding it busy: {removed_said}"
    );
    assert_no_origin_snapshot_mount(record.nonce.as_str());
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// What:
///  A kill at the snapshot followed by one `git status`,
///  the service's try by its event,
///  the same add again and a removal ends with nothing left.
/// Why:
///  The rollback destroyed the origin snapshot and then refused on the standing registration,
///  and the same add kept the old inventory beside its new snapshot,
///  so the worktree could never be removed.
#[test]
fn a_kill_at_the_snapshot_settled_by_the_service_then_added_and_removed_ends_clean() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    let name: &str = "kill-at-snapshot-service";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let mut command: Command = fixture.add_command(name, Some("snapshot"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the switch killed the add at the snapshot: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    let killed_record: BindingRecord = fixture.binding(name).expect("the killed add's binding");
    assert_eq!(
        killed_record.phase,
        Phase::Snapshotted,
        "the kill left the record at snapshotted"
    );
    assert!(
        fixture.snapshot_stands(killed_record.origin_snapshot.as_str()),
        "the kill left the origin snapshot standing"
    );
    assert!(
        fixture
            .home()
            .join(format!("{name}.origin-inventory"))
            .is_file(),
        "the kill left the old origin inventory standing"
    );
    fixture.select_recovery_program();
    let listed: Output = fixture.run_wrapper_at_with_handler(fixture.root.as_path(), NEXT_COMMAND);
    assert!(
        listed.status.success(),
        "one git worktree list in the main checkout succeeds: {}",
        String::from_utf8_lossy(listed.stderr.as_slice())
    );
    fixture.serve_the_real_handler_until("the service's try", &|| {
        let attempt: String = fixture.the_try_of(name);
        return attempt.contains("state=done") || attempt.contains("state=stays");
    });
    assert!(
        fixture.the_try_of(name).contains("state=done"),
        "the service's try finished: {}",
        fixture.the_try_of(name)
    );
    let resumed: Output = fixture.run_add_with_the_real_handler(name);
    let said: String = String::from_utf8_lossy(resumed.stderr.as_slice()).into_owned();
    assert!(
        resumed.status.success(),
        "the same add after the service's try ends in a worktree: {said}"
    );
    let finished: BindingRecord = assert_good_worktree(&fixture, name);
    remove_and_assert_nothing_left(&fixture, name, finished.origin_snapshot.as_str());
    assert!(
        fixture.binding(name).is_none(),
        "the removal closed the add's binding"
    );
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// What:
///  The state release alpha.147's rollback left:
///  the record and old origin inventory stand while the origin snapshot is gone,
///  then the same add again and the removal end with nothing left.
/// Why:
///  A record alpha.147 left must not keep the old inventory beside the new snapshot,
///  because the removal proof compares that inventory with the record's new GUID.
#[test]
fn a_record_as_alpha_147_left_it_is_added_again_and_removed_clean() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "record-as-alpha-147";
    let _old_root_half = root_half_without_the_request(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let mut command: Command = fixture.add_command(name, Some("snapshot"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the switch killed the add at the snapshot: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    let old_record: BindingRecord = fixture.binding(name).expect("the killed add's binding");
    assert_eq!(old_record.phase, Phase::Snapshotted);
    // What: alpha.147's rollback destroyed the origin snapshot and then refused on the registration.
    // Why:  the record and the old origin inventory stay while the snapshot is gone, as release alpha.147 left them.
    fixture.zfs_ok(&["destroy", old_record.origin_snapshot.as_str()]);
    assert!(!fixture.snapshot_stands(old_record.origin_snapshot.as_str()));
    assert!(
        fixture
            .home()
            .join(format!("{name}.origin-inventory"))
            .is_file(),
        "the old origin inventory stands before the same add"
    );
    let resumed: Output = fixture.run_add_with_the_real_handler(name);
    let said: String = String::from_utf8_lossy(resumed.stderr.as_slice()).into_owned();
    assert!(
        resumed.status.success(),
        "the same add after alpha.147's state ends in a worktree: {said}"
    );
    let finished: BindingRecord = assert_good_worktree(&fixture, name);
    assert_ne!(
        finished.origin_snapshot_guid, old_record.origin_snapshot_guid,
        "the same add took a new origin snapshot"
    );
    remove_and_assert_nothing_left(&fixture, name, finished.origin_snapshot.as_str());
    assert!(
        fixture.binding(name).is_none(),
        "the removal closed the add's binding"
    );
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// What:
///  Stop one retry settle between its write of `snapshotted` without clone fields
///  and its write of `registered`.
/// Why:
///  Both the add-again and the removal controls start from this exact state,
///  whose record the parser reads and whose next write used to refuse.
fn leave_a_retry_settle_stopped_between_its_writes(
    fixture: &Fixture,
    name: &str,
) -> BindingRecord {
    let release: PathBuf = PathBuf::from(format!("/root/zfs-add-retry-stop-{name}-release"));
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let mut first: Command = fixture.add_command(name, None);
    first
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "capture")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let mut child: Child = spawn_owned(&mut first).expect("the held add starts");
    let _held: String =
        wait_for_the_capture_hold_serving_the_handler(fixture, &child, release.as_path());
    let _killed: std::io::Result<()> = child.kill();
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the control killed the held add before its snapshot: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    fixture.save_and_commit_the_proof_retry_file(
        format!("written for {name}\n").as_bytes(),
        format!("write for {name}").as_str(),
    );
    // A service of an earlier test lives on for hours and settles a stopped add when it looks,
    // which would take the record this helper reads after the stop.
    fixture.retire_the_services_of_this_guest();
    let mut second: Command = fixture.add_command(name, Some("retry-clone-forgotten"));
    let resumed_child: Child = spawn_owned(&mut second).expect("the resumed add starts");
    fixture.serve_the_real_handler_until_end(&resumed_child);
    let stopped: Output = output_of_the_started_child(resumed_child);
    assert_eq!(
        stopped.status.signal(),
        Some(libc::SIGKILL),
        "the switch stopped the add between the retry writes: {}",
        String::from_utf8_lossy(stopped.stderr.as_slice())
    );
    let record: BindingRecord = fixture.binding(name).expect("the stopped add's binding");
    assert_eq!(
        record.phase,
        Phase::Snapshotted,
        "the stop left the record at snapshotted"
    );
    assert!(
        record.clone_guid.is_none(),
        "the stop left no clone fields in the record"
    );
    assert!(
        record.origin_snapshot_guid.is_some(),
        "the stop left the origin snapshot named"
    );
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "the retry settle destroyed the clone before its write of snapshotted"
    );
    assert!(
        fixture.snapshot_stands(record.origin_snapshot.as_str()),
        "the origin snapshot stands before its destroy"
    );
    let marker: String = std::fs::read_to_string(fixture.home().join(format!("{name}.settle")))
        .expect("the retry settle marker stands");
    assert!(
        marker.contains("next=retry"),
        "the settle marker names the retry: {marker}"
    );
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    return record;
}

/// What:
///  A retry settle stopped between its writes is finished by the same add,
///  which ends with a whole worktree.
/// Why:
///  The next add used to write `settling` without a clone GUID and be refused every time.
#[test]
fn a_retry_settle_stopped_between_its_writes_is_finished_by_the_next_add() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "retry-stop-next-add";
    let _old_root_half = root_half_without_the_request(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    let _stopped: BindingRecord = leave_a_retry_settle_stopped_between_its_writes(&fixture, name);
    let resumed: Output = fixture.run_add_with_the_real_handler(name);
    let said: String = String::from_utf8_lossy(resumed.stderr.as_slice()).into_owned();
    assert!(
        resumed.status.success(),
        "the same add after the stopped retry settle finishes: {said}"
    );
    let finished: BindingRecord = assert_good_worktree(&fixture, name);
    assert_eq!(finished.phase, Phase::Filled);
    remove_and_assert_nothing_left(&fixture, name, finished.origin_snapshot.as_str());
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
    _restore.forget();
}

/// What:
///  A retry settle stopped between its writes is cleared by `git worktree remove`,
///  leaving no snapshot,
///  clone,
///  mount,
///  record or registration behind.
/// Why:
///  The refusal beside the stopped settle names this removal,
///  and it used to go to plain Git,
///  which refuses the add's locked registration with one force.
#[test]
fn a_retry_settle_stopped_between_its_writes_is_removed_by_git_worktree_remove() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "retry-stop-remove";
    let _old_root_half = root_half_without_the_request(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    let stopped: BindingRecord = leave_a_retry_settle_stopped_between_its_writes(&fixture, name);
    remove_and_assert_nothing_left(&fixture, name, stopped.origin_snapshot.as_str());
    assert!(
        fixture.binding(name).is_none(),
        "the removal closed the add's binding"
    );
    assert!(
        !fixture.common().join("worktrees").join(name).exists(),
        "the removal cleared the add's registration"
    );
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
    _restore.forget();
}

/// Run one real Git command in a slot and answer its standard output.
fn git_in_slot(
    fixture: &Fixture,
    slot: &Path,
    arguments: &[&str],
) -> String {
    let mut command: Command = Command::new("/usr/bin/git");
    command
        .current_dir(slot)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", fixture.home_folder())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .args(arguments);
    let output: Output = output_of_within_bound(&mut command, super::COMMAND_CEILING)
        .expect("the slot's Git command runs within the arm's ceiling");
    assert!(
        output.status.success(),
        "git {arguments:?} in {} was refused ({:?}): stdout `{}`, stderr `{}`",
        slot.display(),
        output.status.code(),
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}

/// Make the four kinds of a person's work in one checked-out slot and answer its new HEAD.
fn make_person_work_in_a_checked_out_slot(
    fixture: &Fixture,
    slot: &Path,
) -> String {
    std::fs::write(slot.join(".gitignore"), b".claude/\n# committed in slot\n")
        .expect("the committed edit");
    git_in_slot(fixture, slot, &["add", "--", ".gitignore"]);
    git_in_slot(
        fixture,
        slot,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "--message=person",
            "--",
            ".gitignore",
        ],
    );
    let head: String = git_in_slot(fixture, slot, &["rev-parse", "HEAD"]);
    std::fs::write(slot.join("plain.txt"), b"staged in slot\n").expect("the staged edit");
    git_in_slot(fixture, slot, &["add", "--", "plain.txt"]);
    std::fs::write(slot.join("second.txt"), b"edited in slot\n").expect("the edited file");
    std::fs::write(slot.join("note.txt"), b"untracked in slot\n").expect("the untracked file");
    return head.trim().to_string();
}

/// Assert every kind of the person's work is still in the checked-out slot.
fn assert_person_work_is_kept(
    fixture: &Fixture,
    slot: &Path,
    head: &str,
) {
    assert_eq!(
        std::fs::read(slot.join(".gitignore")).expect("the committed file stays"),
        b".claude/\n# committed in slot\n"
    );
    assert_eq!(
        std::fs::read(slot.join("plain.txt")).expect("the staged file stays"),
        b"staged in slot\n"
    );
    assert_eq!(
        std::fs::read(slot.join("second.txt")).expect("the edited file stays"),
        b"edited in slot\n"
    );
    assert_eq!(
        std::fs::read(slot.join("note.txt")).expect("the untracked file stays"),
        b"untracked in slot\n"
    );
    assert_eq!(
        git_in_slot(fixture, slot, &["rev-parse", "HEAD"]).trim(),
        head,
        "the commit stays"
    );
    let status: String = git_in_slot(fixture, slot, &["status", "--porcelain"]);
    assert!(status.contains("M  plain.txt"), "the stage stays: {status}");
    assert!(status.contains(" M second.txt"), "the edit stays: {status}");
    assert!(
        status.contains("?? note.txt"),
        "the untracked file stays: {status}"
    );
}

/// What:
///  The second add after a kill at the leaving-clone checkout keeps a person's edited,
///  staged,
///  committed and untracked work,
///  succeeds,
///  and removes the add's records.
/// Why:
///  Git's checkout wrote the index before the kill,
///  so the slot is a worktree a person used;
///  running the checkout again would reset the edits and staged state.
#[test]
fn the_same_add_after_the_leaving_clone_checkout_keeps_person_work() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("leaving-checkout-keeps-work"));
    let name: &str = "leaving-checkout-keeps-work";
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let mut command: Command = fixture.add_command(name, Some("leaving-clone-checked-out"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let started: std::time::Instant = std::time::Instant::now();
    while started.elapsed() < WAIT {
        if the_child_has_ended_without_reaping(&child) {
            break;
        }
        serve_clone_mount_step(&fixture, name);
        std::thread::sleep(POLL);
    }
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the switch killed the add after Git's checkout: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    let registration: PathBuf = fixture.common().join("worktrees").join(name);
    assert!(
        registration.join("index").is_file(),
        "Git's checkout wrote the index before the kill"
    );
    let head: String = make_person_work_in_a_checked_out_slot(&fixture, slot.as_path());
    let resumed: Output = fixture.run_add_with_the_real_handler(name);
    let said: String = String::from_utf8_lossy(resumed.stderr.as_slice()).into_owned();
    assert!(
        resumed.status.success(),
        "the same add after the leaving-clone checkout kill succeeds: {said}"
    );
    assert_person_work_is_kept(&fixture, slot.as_path(), head.as_str());
    assert!(
        fixture.binding(name).is_none(),
        "the add's binding is removed"
    );
    assert!(
        !fixture.home().join(format!("{name}.settle")).exists(),
        "the add's settle marker is removed"
    );
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// What:
///  The second add after a kill at leaving-clone-set-aside keeps a file at a tracked path,
///  completes the folder without overwriting it,
///  and removes the add's records.
/// Why:
///  No index means the checkout never ran,
///  so the file is a person's and must not be written over;
///  the safe finish writes the index and creates only the missing tracked files.
#[test]
fn the_same_add_after_leaving_clone_set_aside_keeps_a_person_file_and_completes_the_folder() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("leaving-set-aside-refuses-file"));
    let name: &str = "leaving-set-aside-refuses-file";
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let mut command: Command = fixture.add_command(name, Some("leaving-clone-set-aside"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let started: std::time::Instant = std::time::Instant::now();
    while started.elapsed() < WAIT {
        if the_child_has_ended_without_reaping(&child) {
            break;
        }
        serve_clone_mount_step(&fixture, name);
        std::thread::sleep(POLL);
    }
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the switch killed the add before Git's checkout: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    let registration: PathBuf = fixture.common().join("worktrees").join(name);
    assert!(
        !registration.join("index").exists(),
        "Git's checkout had not written an index"
    );
    let person_file: PathBuf = slot.join("plain.txt");
    std::fs::write(person_file.as_path(), b"written by a person\n")
        .expect("the person's file at a tracked path");
    let completed: Output = fixture.run_add_with_the_real_handler(name);
    let completed_said: String = String::from_utf8_lossy(completed.stderr.as_slice()).into_owned();
    assert!(
        completed.status.success(),
        "the same add keeps the person's file and completes the folder: {completed_said}"
    );
    assert_eq!(
        std::fs::read(person_file.as_path()).expect("the person's file stays"),
        b"written by a person\n"
    );
    assert_eq!(
        std::fs::read(slot.join("second.txt")).expect("the missing tracked file is created"),
        b"second\n"
    );
    assert!(
        registration.join("index").is_file(),
        "the checkout wrote the index"
    );
    assert!(
        completed_said.contains("entries already stood in the folder and were left unchanged"),
        "the add says the standing entries were left unchanged: {completed_said}"
    );
    assert!(
        fixture.binding(name).is_none(),
        "the add's binding is removed once the checkout finished"
    );
    fixture.clear_the_slot(name);
    _restore.forget();
}

/// What:
///  The second add after a kill at the ordinary proof fallback's checkout keeps a person's work,
///  succeeds,
///  and removes the add's records.
/// Why:
///  The ordinary proof fallback also ends with Git's own checkout,
///  and the same index rule must keep its worktree in use.
#[test]
fn the_same_add_after_the_proof_fallback_checkout_keeps_person_work() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "fallback-checkout-keeps-work";
    let _old_root_half = fixture.root_half_without_the_request();
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.prepare_repeated_capture(name);
    let release: PathBuf = PathBuf::from("/root/zfs-add-fallback-checkout-keeps-work-release");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut command: Command = fixture.add_command(name, None);
    command
        .env(
            "CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP",
            "capture,fallback-checked-out",
        )
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str())
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_CONSUME", "1");
    let mut child: Child = spawn_owned(&mut command).expect("the add starts");
    let first: String = wait_for_waiting_change(&fixture, &child, release.as_path(), "");
    fixture.save_and_commit_the_proof_retry_file(
        b"written on the first attempt\n",
        "write on attempt one",
    );
    std::fs::write(release.as_path(), b"release\n")
        .expect("the control releases the first attempt");
    let second: String =
        wait_for_waiting_change(&fixture, &child, release.as_path(), first.as_str());
    fixture.save_and_commit_the_proof_retry_file(
        b"written on the second attempt\n",
        "write on attempt two",
    );
    std::fs::write(release.as_path(), b"release\n")
        .expect("the control releases the second attempt");
    let _at_fallback: String =
        wait_for_waiting_change(&fixture, &child, release.as_path(), second.as_str());
    child
        .kill()
        .expect("the held add is killed at the fallback stop");
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the control killed the add after the proof fallback's checkout: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    let registration: PathBuf = fixture.common().join("worktrees").join(name);
    assert!(
        registration.join("index").is_file(),
        "the proof fallback's checkout wrote the index before the kill"
    );
    let head: String = make_person_work_in_a_checked_out_slot(&fixture, slot.as_path());
    let resumed: Output = fixture.run_add_with_the_real_handler(name);
    let said: String = String::from_utf8_lossy(resumed.stderr.as_slice()).into_owned();
    assert!(
        resumed.status.success(),
        "the same add after the proof fallback checkout kill succeeds: {said}"
    );
    assert_person_work_is_kept(&fixture, slot.as_path(), head.as_str());
    assert!(
        fixture.binding(name).is_none(),
        "the add's binding is removed"
    );
    assert!(
        !fixture.home().join(format!("{name}.settle")).exists(),
        "the add's settle marker is removed"
    );
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
    fixture.write_the_cache_pin();
    _restore.forget();
}

/// What:
///  The second add after a kill at the ordinary proof fallback before its checkout keeps a file at a tracked path,
///  completes the folder without overwriting it,
///  and removes the add's records.
/// Why:
///  The ordinary proof fallback also finishes a slot whose clone is gone,
///  and must not write over work a person put there while no index stood.
#[test]
fn the_same_add_after_the_proof_fallback_before_checkout_keeps_a_person_file_and_completes_the_folder()
 {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "fallback-before-checkout-refuses-file";
    let _old_root_half = fixture.root_half_without_the_request();
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.prepare_repeated_capture(name);
    let release: PathBuf = PathBuf::from("/root/zfs-add-fallback-before-checkout-release");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut command: Command = fixture.add_command(name, None);
    command
        .env(
            "CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP",
            "capture,fallback-before-checkout",
        )
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str())
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_CONSUME", "1");
    let mut child: Child = spawn_owned(&mut command).expect("the add starts");
    let first: String = wait_for_waiting_change(&fixture, &child, release.as_path(), "");
    fixture.save_and_commit_the_proof_retry_file(
        b"written on the first attempt\n",
        "write on attempt one",
    );
    std::fs::write(release.as_path(), b"release\n")
        .expect("the control releases the first attempt");
    let second: String =
        wait_for_waiting_change(&fixture, &child, release.as_path(), first.as_str());
    fixture.save_and_commit_the_proof_retry_file(
        b"written on the second attempt\n",
        "write on attempt two",
    );
    std::fs::write(release.as_path(), b"release\n")
        .expect("the control releases the second attempt");
    let _at_fallback: String =
        wait_for_waiting_change(&fixture, &child, release.as_path(), second.as_str());
    child
        .kill()
        .expect("the held add is killed at the fallback stop");
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the control killed the add before the proof fallback's checkout: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    let registration: PathBuf = fixture.common().join("worktrees").join(name);
    assert!(
        !registration.join("index").exists(),
        "the proof fallback's checkout had not written an index"
    );
    let person_file: PathBuf = slot.join("plain.txt");
    std::fs::write(person_file.as_path(), b"written by a person\n")
        .expect("the person's file at a tracked path");
    let completed: Output = fixture.run_add_with_the_real_handler(name);
    let completed_said: String = String::from_utf8_lossy(completed.stderr.as_slice()).into_owned();
    assert!(
        completed.status.success(),
        "the same add keeps the person's file and completes the folder: {completed_said}"
    );
    assert_eq!(
        std::fs::read(person_file.as_path()).expect("the person's file stays"),
        b"written by a person\n"
    );
    assert_eq!(
        std::fs::read(slot.join("second.txt")).expect("the missing tracked file is created"),
        b"second\n"
    );
    assert!(
        registration.join("index").is_file(),
        "the checkout wrote the index"
    );
    assert!(
        completed_said.contains("entries already stood in the folder and were left unchanged"),
        "the add says the standing entries were left unchanged: {completed_said}"
    );
    assert!(
        fixture.binding(name).is_none(),
        "the add's binding is removed once the checkout finished"
    );
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
    fixture.write_the_cache_pin();
    _restore.forget();
}

/// Remove a blocker file where the root half must make its folders,
/// so the next arm starts clean.
struct FolderBlocker {
    path: PathBuf,
}

impl Drop for FolderBlocker {
    fn drop(&mut self) {
        let _removed: std::io::Result<()> = std::fs::remove_file(self.path.as_path());
    }
}

/// A root half that cannot make its new folders files the refusal where the add reads it,
/// so the add stops in today's order at once and prints the failed path and AppArmor's rules.
#[test]
fn a_root_half_that_cannot_make_its_folders_files_the_refusal_and_the_add_stops_at_once() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("folder-refusal"));
    let name: &str = "folder-refusal";
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let blocked: PathBuf = PathBuf::from(ORIGIN_SNAPSHOT_MOUNTS_FOLDER);
    if let Ok(metadata) = std::fs::symlink_metadata(blocked.as_path()) {
        if metadata.is_dir() {
            std::fs::remove_dir_all(blocked.as_path())
                .expect("the old origin snapshots folder is removed");
        } else {
            std::fs::remove_file(blocked.as_path()).expect("the old blocker file is removed");
        }
    }
    if let Some(parent) = blocked.parent() {
        std::fs::create_dir_all(parent).expect("the sweep base folder is made");
    }
    std::fs::write(blocked.as_path(), b"not a folder\n")
        .expect("the blocker stands where the folder goes");
    let _blocker: FolderBlocker = FolderBlocker {
        path: blocked.clone(),
    };
    let started: std::time::Instant = std::time::Instant::now();
    let output: Output = fixture.run_add_with_the_real_handler(name);
    let elapsed: std::time::Duration = started.elapsed();
    let said: String = format!(
        "{}{}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(
        output.status.success(),
        "the add finishes in today's order: {said}"
    );
    assert!(
        elapsed < std::time::Duration::from_secs(15),
        "the add stops at once and does not wait twenty seconds for an absent answer ({} ms): {said}",
        elapsed.as_millis()
    );
    assert!(
        said.contains("the root half refused the origin snapshot mount request"),
        "the add's line names the refusal: {said}"
    );
    assert!(
        said.contains(blocked.to_str().expect("a text path")),
        "the add's line names the path that could not be made: {said}"
    );
    assert!(
        said.contains("AppArmor"),
        "the add's line names AppArmor's local rules as one thing to look at: {said}"
    );
    let _record: BindingRecord = assert_good_worktree(&fixture, name);
    drop(_blocker);
    fixture.clear_the_slot(name);
    _restore.forget();
}
