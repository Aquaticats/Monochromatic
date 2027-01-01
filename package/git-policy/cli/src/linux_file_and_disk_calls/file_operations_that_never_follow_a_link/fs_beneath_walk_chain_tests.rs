//! Controls for the walk down a chain of names and for the hop that may end on a mount:
//! a chain keeps one handle per folder,
//! a link or a boundary at any hop stops the walk there,
//! and the last hop crosses a mount that a walk refusing the crossing would stop at.

use super::*;
/// What:
///  `output_of_within_bound` runs a command this control built to its end under a ceiling of this crate's own and answers
///  its status and captured streams
///  (the siblings a reader might expect:
///  `Command::output`,
///  which waits for ever;
///  `real_git_within`,
///  which is for a query of real Git).
/// Why:
///  The probe below asks whether this host lets an unprivileged process make a mount namespace,
///  so a probe that never answers is the host refusing and has a path of the file's own rather than a panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputOfWithinBound } from '../process/captured-child-run-to-its-end.ts'
/// ```
#[cfg(target_os = "linux")]
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    identity_at,
    identity_of,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_mount_facts::mount_id_of;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
/// What:
///  `CHILD_TEST_DEADLINE` is the crate's own bound on how long a child of a control may run before the control counts it
///  as a child that did not end (sibling a reader might expect:
///  the harness's five minutes,
///  which is the harness's bound and not the crate's).
/// Why:
///  The `unshare` probe is a child of this control,
///  so the deadline the crate gives a test child is the one it takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHILD_TEST_DEADLINE } from '../testing/child-test-process.ts'
/// ```
#[cfg(target_os = "linux")]
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::standing_slot_mounts::MountedSlot;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// The root of a walk for a fixture directory,
/// by its canonical path.
fn open_directory(path: &Path) -> std::io::Result<File> {
    return open_root(std::fs::canonicalize(path)?.as_path());
}

/// What:
///  A chain of directories is opened one component at a time,
///  each handle keeps naming its own folder,
///  and a link planted at any component stops the walk there.
/// Why:
///  The chain is what proves a parent folder's identity and holds the target folder,
///  so a walk that kept only the last handle would let a rename between two lookups pass unseen.
#[test]
fn a_chain_keeps_a_handle_per_folder_and_stops_at_a_link() {
    let root: PathBuf = fixture("beneath-chain");
    std::fs::create_dir_all(root.join("one/two/three")).expect("tree");
    std::fs::create_dir_all(root.join("elsewhere/two")).expect("elsewhere");
    let held: File = open_directory(root.as_path()).expect("root");
    let names: Vec<OsString> = [
        OsString::from("one"),
        OsString::from("two"),
        OsString::from("three"),
    ]
    .to_vec();
    let chain: Vec<File> = open_chain_beneath(&held, &names).expect("chain");
    assert_eq!(chain.len(), names.len(), "one handle per component");
    let mut named_path: PathBuf = root.clone();
    for (name, handle) in ["one", "two", "three"].iter().zip(chain.iter()) {
        named_path = named_path.join(name);
        let named: std::fs::Metadata = std::fs::metadata(&named_path).expect("named");
        let walked: std::fs::Metadata = handle.metadata().expect("walked");
        assert_eq!(
            (walked.dev(), walked.ino()),
            (named.dev(), named.ino()),
            "{}",
            named_path.display()
        );
    }
    // The first handle still names the folder it was opened on after the folder moves.
    std::fs::rename(root.join("one"), root.join("moved-one")).expect("rename");
    assert_eq!(
        identity_of(&chain[0]).expect("identity"),
        identity_at(&held, OsStr::new("moved-one")).expect("moved")
    );
    assert!(
        open_chain_beneath(&held, &[OsString::from("one"), OsString::from("two")]).is_err(),
        "the old name is gone"
    );
    // A link at the second component is refused, and the refusal names its position.
    std::os::unix::fs::symlink(
        root.join("elsewhere/two"),
        root.join("moved-one/two-linked"),
    )
    .expect("link");
    let refused: ChainRefusal = open_chain_beneath(
        &held,
        &[OsString::from("moved-one"), OsString::from("two-linked")],
    )
    .expect_err("link in the way");
    assert!(
        matches!(
            refused,
            ChainRefusal::Link {
                step: 1,
                ..
            }
        ),
        "{refused:?}"
    );
    let empty: Vec<OsString> = Vec::new();
    assert!(
        open_chain_beneath(&held, &empty)
            .expect("nothing to walk")
            .is_empty()
    );
    remove(root.as_path());
}

/// What:
///  The deepest-handle walk answers the same folder the chain ends on,
///  and refuses a link at any hop as the chain does.
/// Why:
///  Both answers come from one loop,
///  so a rule that changed in one of them would change the other.
#[test]
fn the_deepest_handle_is_the_chain_s_end_and_the_same_hop_stops_both() {
    let root: PathBuf = fixture("beneath-deepest");
    std::fs::create_dir_all(root.join("one/two")).expect("tree");
    let held: File = open_directory(root.as_path()).expect("root");
    let names: Vec<OsString> = [OsString::from("one"), OsString::from("two")].to_vec();
    let deepest: File = open_directory_beneath(&held, &names).expect("the deepest folder");
    let chain: Vec<File> = open_chain_beneath(&held, &names).expect("the chain");
    assert_eq!(
        identity_of(&deepest).expect("deepest"),
        identity_of(&chain[1]).expect("chain end")
    );
    assert_eq!(
        identity_of(&open_directory_beneath(&held, &[]).expect("the root itself")).expect("root"),
        identity_of(&held).expect("held")
    );
    std::os::unix::fs::symlink(root.join("one"), root.join("linked")).expect("link");
    assert!(
        open_directory_beneath(&held, &[OsString::from("linked")]).is_err(),
        "a link at the first hop"
    );
    assert!(
        open_chain_beneath(&held, &[OsString::from("linked")]).is_err(),
        "and the chain refuses it too"
    );
    remove(root.as_path());
}

/// What:
///  The last hop of a walk crosses a mount that the walk's own open refuses there.
/// Why:
///  Reading the mount a previous attach put at a slot needs the mounted root,
///  while every folder above the slot must still be the walked ones:
///  the walk refuses a mount anywhere else,
///  and a hop that stopped crossing the slot would refuse every attached clone.
#[test]
fn the_last_hop_crosses_a_mount_that_the_walk_refuses() {
    let root: PathBuf = fixture("beneath-mount-hop");
    std::fs::create_dir_all(root.join("real/inner")).expect("tree");
    std::fs::create_dir_all(root.join("elsewhere")).expect("elsewhere");
    std::os::unix::fs::symlink(root.join("elsewhere"), root.join("real/linked")).expect("link");
    let held: File = open_directory(root.join("real").as_path()).expect("root");
    let inner: File = open_directory_at_a_mount(&held, OsStr::new("inner"))
        .expect("a plain folder is opened as before");
    assert_eq!(
        identity_of(&inner).expect("identity"),
        identity_at(&held, OsStr::new("inner")).expect("named")
    );
    assert!(
        open_directory_at_a_mount(&held, OsStr::new("linked")).is_err(),
        "a link is refused at the last hop too"
    );
    assert!(
        open_directory_at_a_mount(&held, OsStr::new("../real")).is_err(),
        "a name with a slash is no component"
    );
    remove(root.as_path());
}

/// Environment variable that makes the control below run its inner half,
/// inside a mount namespace of its own.
#[cfg(target_os = "linux")]
const MOUNT_SIDE_VARIABLE: &str = "FS_BENEATH_WALK_CHAIN_MOUNT_SIDE";

/// The variable a run sets to state that this host lets no unprivileged process mount in a namespace,
/// which is the one acknowledgement that lets this control skip instead of failing.
///
/// Why:
///  A control that quietly returns passes a run in which it never ran,
///  and this one is the only proof that the last hop really crosses a mount;
///  the repository's btrfs controls fail unless the run acknowledges the missing capability,
///  and this is the same rule.
#[cfg(target_os = "linux")]
const NO_MOUNT_NAMESPACES_ACKNOWLEDGED_VARIABLE: &str = "CLI_GIT_TEST_NO_MOUNT_NAMESPACES";

/// What:
///  The path this control takes when this host lets no unprivileged process make a mount namespace,
///  said either as the probe's own refused status or as the bound running out before the probe answered:
///  it fails unless the run acknowledged that this host has none,
///  and prints the line that says the control did not run.
/// Why:
///  A control that quietly returns passes a run in which it never ran,
///  so the acknowledgement is what lets it skip,
///  and a probe that never answers is this host's refusal and not the control's failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noMountNamespaceOnThisHost(said: string): void {
///   const acknowledged = Boolean(process.env.CLI_GIT_TEST_NO_MOUNT_NAMESPACES);
///   assert(acknowledged, `this control needs a mount namespace of its own ...: ${said}`);
///   console.error(`MOUNT NAMESPACE CONTROL NOT RUN: ... (${said})`);
/// }
/// ```
#[cfg(target_os = "linux")]
fn no_mount_namespace_on_this_host(said: &str) {
    let acknowledged: bool = std::env::var_os(NO_MOUNT_NAMESPACES_ACKNOWLEDGED_VARIABLE)
        .is_some_and(|value| {
            return !value.is_empty();
        });
    assert!(
        acknowledged,
        "this control needs a mount namespace of its own, and this host lets no unprivileged process make one: {said}; set {NO_MOUNT_NAMESPACES_ACKNOWLEDGED_VARIABLE}=1 to state that this host has none"
    );
    eprintln!(
        "MOUNT NAMESPACE CONTROL NOT RUN: the_last_hop_crosses_a_real_mount_in_a_namespace_of_its_own ({said})"
    );
}

/// What:
///  With a filesystem mounted on one folder below the held one,
///  the walk's own open refuses that hop with `EXDEV` while the mount-crossing open reaches the mounted root,
///  and the mount is on another device than the folder above it.
/// Why:
///  This is the positive control of the crossing:
///  the host's fixture root holds no mount point,
///  so before this control the same assertions passed with `RESOLVE_NO_XDEV` put back,
///  which would have refused every clone the attach had just mounted.
///  A mount needs a mount namespace,
///  so the inner half runs under `unshare` in a private namespace,
///  and the control fails unless the run states that the host lets no unprivileged process mount.
#[cfg(target_os = "linux")]
#[test]
fn the_last_hop_crosses_a_real_mount_in_a_namespace_of_its_own() {
    if std::env::var_os(MOUNT_SIDE_VARIABLE).is_none() {
        // What: `probe_command` is the `unshare ... mount --version` question this control asks, built first so the
        //  bounded run can take it by reference.
        // Why:  `Command::output` waits for ever, and a builder chain cannot be handed to the bounded run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const probeCommand = new Command('unshare').args(['--user', '--map-root-user', '--mount', '--propagation', 'private', '--', 'mount', '--version']);
        // ```
        let mut probe_command: std::process::Command = std::process::Command::new("unshare");
        probe_command.args([
            "--user",
            "--map-root-user",
            "--mount",
            "--propagation",
            "private",
            "--",
            "mount",
            "--version",
        ]);
        // What: `output_of_within_bound` runs that probe under `CHILD_TEST_DEADLINE`, and a wait that ends at the bound is
        //  read as this host refusing the namespace rather than as a failed control.
        // Why:  a probe that never answers must take this file's own refused-probe path (the acknowledgement and the skip)
        //  instead of holding the suite or panicking.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const asked = outputOfWithinBound(probeCommand, CHILD_TEST_DEADLINE);
        // if (!asked.ok) { noMountNamespaceOnThisHost(`${asked.error}`); return; }
        // ```
        let asked: std::io::Result<std::process::Output> =
            output_of_within_bound(&mut probe_command, CHILD_TEST_DEADLINE);
        let probe: std::process::Output = match asked {
            Ok(output) => output,
            Err(error) => {
                let said: String = error.to_string();
                no_mount_namespace_on_this_host(said.as_str());
                return;
            }
        };
        if !probe.status.success() {
            let said: String = String::from_utf8_lossy(probe.stderr.as_slice())
                .trim()
                .to_string();
            no_mount_namespace_on_this_host(said.as_str());
            return;
        }
        // The inner half is this test binary in a mount namespace of its own, and its pass is this control's assertion.
        let environment: [(&str, &std::ffi::OsStr); 1] =
            [(MOUNT_SIDE_VARIABLE, std::ffi::OsStr::new("1"))];
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: "linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_walk_chain::tests::the_last_hop_crosses_a_real_mount_in_a_namespace_of_its_own",
            environment: environment.as_slice(),
            running_program: Some(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ProgramRunningTheTest {
                program: "unshare",
                arguments_before_the_test_binary: &[
                    "--user",
                    "--map-root-user",
                    "--mount",
                    "--propagation",
                    "private",
                ],
            }),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        });
        return;
    }
    let root: PathBuf = fixture("beneath-mount-real");
    std::fs::create_dir_all(root.join("real/mounted")).expect("the folder a mount is put on");
    let mounted: MountedSlot = MountedSlot::at(root.join("real/mounted").as_path());
    let held: File = open_directory(root.join("real").as_path()).expect("root");
    let plain: std::io::Error = open_directory_at(&held, OsStr::new("mounted"))
        .expect_err("the walk refuses the mount point");
    assert_eq!(
        plain.raw_os_error(),
        Some(libc::EXDEV),
        "the resolution refuses to cross a mount: {plain}"
    );
    let crossed: File = open_directory_at_a_mount(&held, OsStr::new("mounted"))
        .expect("the last hop crosses the mount");
    assert_ne!(
        device_of(&crossed).expect("device"),
        device_of(&held).expect("device"),
        "the crossed folder is on the mounted filesystem"
    );
    assert_eq!(
        mount_id_of(&crossed).expect("mount"),
        mounted.id(),
        "the crossed handle is on the mount this control made"
    );
    // Every hop above the last is still the walked one: the chain refuses the same mount point.
    assert!(
        open_chain_beneath(&held, &[OsString::from("mounted")]).is_err(),
        "a chain never crosses a mount, whatever hop it is at"
    );
    drop(mounted);
    remove(root.as_path());
}
