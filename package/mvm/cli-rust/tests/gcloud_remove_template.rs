//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend gcloud remove-template <name>`,
//!     against a small stateful HTTP stand-in for Compute Engine,
//!     comparing both programs' streams and exit status byte for byte,
//!     the requests each sent and the disks left.
//! Why:
//!     The Rust program removes a kept template disk or a leftover disk over HTTPS without starting Node,
//!     refuses a disk a machine holds or a live run locks,
//!     and hands over before any change when the sign-in cannot be read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-remove-template.test.ts: start a local HTTP stand-in, run both programs with one environment and compare.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in server and symbolic links are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts;
/// the shared helpers use it.
#[allow(dead_code)]
mod file_sink_off;
/// Declares the shared stand-in server and sandbox helpers.
#[allow(dead_code)]
mod gcloud_remove_template_support;

/// Import the shared helpers.
use gcloud_remove_template_support::{
    BIN,
    DeleteAction,
    SECOND_ZONE,
    Sandbox,
    TRAP_NODE_STATUS,
    TestServer,
    WorldSeed,
    ZONE,
    check_both,
    check_both_prepared,
    check_both_with,
    count_requests,
    empty_seed,
    has_disk,
    labelled_disk,
    labelled_instance,
    make_sandbox,
    program_command,
    start_server,
    template_disk,
};
/// Import the filesystem calls the lock cases use.
use std::fs;
/// Import the Unix symbolic link call that plants a live lock.
use std::os::unix::fs::symlink;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Write the lock link a live local run of one name would hold.
/// What:
///     `fn write_live_lock(sandbox, name)` links `<home>/.local/share/mvm/run-commit-locks/<name>.lock`
///     to the owner text of this test process,
///     which is alive in this PID namespace.
///     Its sibling is today's `acquireRunCommitLock`.
/// Why:
///     Both programs must refuse to remove a leftover disk while a live run holds its lock.
fn write_live_lock(
    sandbox: &Sandbox,
    name: &str,
) {
    let directory: PathBuf = sandbox
        .home
        .join(".local")
        .join("share")
        .join("mvm")
        .join("run-commit-locks");
    fs::create_dir_all(directory.as_path()).expect("the lock folder must be creatable");
    let stat: String =
        fs::read_to_string("/proc/self/stat").expect("this process's stat must be readable");
    let close: usize = stat
        .rfind(')')
        .expect("the stat line carries a process name");
    let start: String = stat[close + 2..]
        .split_whitespace()
        .nth(19)
        .expect("the stat line carries a start tick")
        .to_owned();
    let namespace: String = fs::read_link("/proc/self/ns/pid")
        .map(|link| {
            return link.to_string_lossy().into_owned();
        })
        .unwrap_or_default();
    let suffix: String = if namespace.is_empty() {
        String::new()
    } else {
        format!("@ns={namespace}")
    };
    let owner: String = format!(
        "mvm-run-commit-lock pid={} start={start} token=fixtureholder{suffix}",
        std::process::id()
    );
    symlink(
        owner.as_str(),
        directory.join(format!("{name}.lock")).as_path(),
    )
    .expect("the lock link must be creatable");
}

/// List the names left in a sandbox's run-commit lock folder.
/// What:
///     `fn lock_entries(sandbox) -> Vec<String>` reads the lock folder's file names.
///     Its sibling is today's lock link path under the vendor folder.
/// Why:
///     A removal must release the lock it held once it ends.
fn lock_entries(sandbox: &Sandbox) -> Vec<String> {
    let directory: PathBuf = sandbox
        .home
        .join(".local")
        .join("share")
        .join("mvm")
        .join("run-commit-locks");
    let entries = match fs::read_dir(directory.as_path()) {
        Ok(found) => found,
        Err(_) => return Vec::new(),
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        let item = entry.expect("a lock folder entry must be readable");
        names.push(item.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    return names;
}

/// One kept template disk is removed and today's line is printed.
#[test]
fn removes_the_kept_template_disk_and_says_what_it_removed() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks
        .push(template_disk("mvm-wt-keep", ZONE, "wt-keep"));
    let compared = check_both(
        "one kept template disk",
        &["remove-template", "wt-keep"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(0));
    assert!(!has_disk(&compared.rust_server, ZONE, "mvm-wt-keep"));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/mvm-wt-keep"),
        1
    );
    assert_eq!(count_requests(&compared.rust_server, "POST", "/wait"), 1);
    assert_eq!(count_requests(&compared.rust_server, "GET", "/disks"), 4);
    assert_eq!(
        count_requests(&compared.rust_server, "GET", "/instances"),
        1
    );
    let stdout: String =
        String::from_utf8_lossy(compared.rust_output.stdout.as_slice()).into_owned();
    assert!(
        stdout.contains(
            "removed the Google Cloud run-commit template disk mvm-wt-keep in us-central1-a (mvm-template=wt-keep)"
        ),
        "{stdout:?}"
    );
    assert_eq!(compared.rust_output.stderr, b"");
}

/// A template disk a machine still attaches is refused and left whole.
#[test]
fn refuses_a_disk_a_living_machine_still_holds() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks
        .push(template_disk("mvm-wt-busy", ZONE, "wt-busy"));
    let mut machine = labelled_instance("mvm-wt-e1a2b3c4", ZONE);
    machine.attached_disks.push("mvm-wt-busy".to_owned());
    seed.instances.push(machine);
    let compared = check_both(
        "a template disk a machine attaches",
        &["remove-template", "wt-busy"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert!(has_disk(&compared.rust_server, ZONE, "mvm-wt-busy"));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/"),
        0
    );
    assert_eq!(count_requests(&compared.rust_server, "POST", "/wait"), 0);
    let stderr: String =
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains(
            "the run-commit template wt-busy is still used by Google Cloud machine mvm-wt-e1a2b3c4: disk mvm-wt-busy is attached to it, so nothing was removed; end that machine with `mvm --backend gcloud destroy wt-e1a2b3c4` first"
        ),
        "{stderr:?}"
    );
}

/// A disk another data folder left behind is removed as today's program removes it.
#[test]
fn removes_a_leftover_disk_another_data_folder_left() {
    let mut seed: WorldSeed = empty_seed();
    let mut disk = labelled_disk("mvm-wt-left", ZONE);
    disk.labels
        .push(("mvm-run-commit".to_owned(), "wt-left".to_owned()));
    disk.labels
        .push(("mvm-run-host".to_owned(), "ffffffffffffffff".to_owned()));
    seed.disks.push(disk);
    let compared = check_both(
        "a leftover disk another data folder made",
        &["remove-template", "wt-left"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(0));
    assert!(!has_disk(&compared.rust_server, ZONE, "mvm-wt-left"));
    assert_eq!(lock_entries(&compared.sandbox), Vec::<String>::new());
    let stdout: String =
        String::from_utf8_lossy(compared.rust_output.stdout.as_slice()).into_owned();
    assert!(
        stdout.contains(
            "removed the Google Cloud disk mvm-wt-left in us-central1-a, which a run-commit left before saving it (mvm-run-commit=wt-left)"
        ),
        "{stdout:?}"
    );
}

/// A leftover disk whose live local run holds the lock is refused and left whole.
#[test]
fn refuses_a_leftover_disk_a_live_run_locks() {
    let mut seed: WorldSeed = empty_seed();
    let mut disk = labelled_disk("mvm-wt-locked", ZONE);
    disk.labels
        .push(("mvm-run-commit".to_owned(), "wt-locked".to_owned()));
    disk.labels
        .push(("mvm-run-host".to_owned(), "ffffffffffffffff".to_owned()));
    seed.disks.push(disk);
    let compared = check_both_prepared(
        "a locked leftover disk",
        &["remove-template", "wt-locked"],
        &seed,
        ZONE,
        &[],
        &|sandbox| {
            write_live_lock(sandbox, "wt-locked");
        },
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice())
            .contains("mvm run-commit: machine wt-locked is already running another command")
    );
    assert!(has_disk(&compared.rust_server, ZONE, "mvm-wt-locked"));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/"),
        0
    );
    assert_eq!(
        lock_entries(&compared.sandbox),
        vec!["wt-locked.lock".to_owned()]
    );
}

/// Two zones holding the template name are both removed.
#[test]
fn removes_the_template_disk_in_every_zone_holding_the_name() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks.push(template_disk("mvm-wt-two", ZONE, "wt-two"));
    seed.disks
        .push(template_disk("mvm-wt-two", SECOND_ZONE, "wt-two"));
    let zones: String = format!("{ZONE},{SECOND_ZONE}");
    let compared = check_both(
        "a template name in two zones",
        &["remove-template", "wt-two"],
        &seed,
        zones.as_str(),
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(0));
    assert!(!has_disk(&compared.rust_server, ZONE, "mvm-wt-two"));
    assert!(!has_disk(&compared.rust_server, SECOND_ZONE, "mvm-wt-two"));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/mvm-wt-two"),
        2
    );
    assert_eq!(count_requests(&compared.rust_server, "POST", "/wait"), 2);
    let stdout: String =
        String::from_utf8_lossy(compared.rust_output.stdout.as_slice()).into_owned();
    assert_eq!(
        stdout
            .matches("removed the Google Cloud run-commit template disk")
            .count(),
        2
    );
}

/// A name no disk holds is refused with today's sentence and deletes nothing.
#[test]
fn refuses_when_no_disk_holds_the_name() {
    let seed: WorldSeed = empty_seed();
    let compared = check_both(
        "no disk of the name",
        &["remove-template", "wt-missing"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/"),
        0
    );
    assert_eq!(count_requests(&compared.rust_server, "GET", "/disks"), 3);
    assert_eq!(
        count_requests(&compared.rust_server, "GET", "/instances"),
        1
    );
    let stderr: String =
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains(
            "no kept run-commit template named wt-missing exists in Google Cloud; nothing was removed"
        ),
        "{stderr:?}"
    );
}

/// A disk without the template label is refused and named as an unlabelled disk.
#[test]
fn refuses_a_disk_without_the_template_label() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks.push(labelled_disk("mvm-plain", ZONE));
    let compared = check_both(
        "an unlabelled disk named as a template",
        &["remove-template", "plain"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/"),
        0
    );
    let stderr: String =
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains(
            "no kept run-commit template named plain exists in Google Cloud: a disk named mvm-plain in us-central1-a is not labelled both mvm=true and mvm-template=plain, so it is not a run-commit template mvm made; nothing was removed"
        ),
        "{stderr:?}"
    );
}

/// A name a machine holds is refused and names the destroy command instead.
#[test]
fn refuses_a_name_a_machine_holds_and_names_destroy() {
    let mut seed: WorldSeed = empty_seed();
    seed.instances.push(labelled_instance("mvm-dev", ZONE));
    let compared = check_both(
        "a machine named as a template",
        &["remove-template", "dev"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/"),
        0
    );
    let stderr: String =
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains(
            "no kept run-commit template named dev exists in Google Cloud: a machine named mvm-dev stands instead, not a run-commit template, so nothing was removed; end that machine with `mvm --backend gcloud destroy dev`"
        ),
        "{stderr:?}"
    );
}

/// A disk delete Google refuses keeps the disk and prints today's failure sentence.
#[test]
fn reports_a_disk_delete_google_refuses() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks
        .push(template_disk("mvm-wt-keep", ZONE, "wt-keep"));
    seed.delete_actions.push(DeleteAction::Fail(403));
    let compared = check_both(
        "a disk delete Google refuses",
        &["remove-template", "wt-keep"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert!(has_disk(&compared.rust_server, ZONE, "mvm-wt-keep"));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/mvm-wt-keep"),
        1
    );
    assert_eq!(count_requests(&compared.rust_server, "POST", "/wait"), 0);
    let stderr: String =
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains(
            "deleting the Google Cloud disk mvm-wt-keep in us-central1-a failed: exited 1"
        ),
        "{stderr:?}"
    );
}

/// A disk delete whose operation never ends fails at the deadline and keeps the disk.
#[test]
fn reports_a_disk_delete_whose_operation_never_ends() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks
        .push(template_disk("mvm-wt-keep", ZONE, "wt-keep"));
    seed.wait_polls = u32::MAX;
    let extra: [(&str, &str); 2] = [
        ("MVM_GCLOUD_ANSWER_WAIT_MS", "1"),
        ("MVM_GCLOUD_ANSWER_PAUSE_MS", "1"),
    ];
    let compared = check_both_with(
        "a disk delete whose operation never ends",
        &["remove-template", "wt-keep"],
        &seed,
        ZONE,
        &extra,
        &|_sandbox| {},
        false,
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert!(has_disk(&compared.rust_server, ZONE, "mvm-wt-keep"));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/mvm-wt-keep"),
        1
    );
    assert!(count_requests(&compared.rust_server, "POST", "/wait") > 0);
    let stderr: String =
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains(
            "deleting the Google Cloud disk mvm-wt-keep in us-central1-a failed: the gcloud command did not finish before its deadline"
        ),
        "{stderr:?}"
    );
}

/// An unreadable sign-in hands the whole call over to today's program.
#[test]
fn hands_over_when_the_sign_in_cannot_be_read() {
    let seed: WorldSeed = empty_seed();
    let server: TestServer = start_server(&seed);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-remove-signin-");
    let output = program_command(
        Path::new(BIN),
        &[],
        &["remove-template", "wt-keep"],
        &sandbox,
        "",
        ZONE,
        &[],
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(
        output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand the call over to Node when the sign-in is unreadable"
    );
    assert!(
        sandbox.node_marker.exists(),
        "the Rust program must start the trap node"
    );
    assert!(
        server
            .requests
            .lock()
            .expect("the request log must lock")
            .is_empty(),
        "no request may leave before the hand-over"
    );
}
